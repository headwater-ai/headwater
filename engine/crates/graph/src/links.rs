// SPDX-License-Identifier: Apache-2.0
//! Prose links, bound to what they point at. None of them is an edge.
//!
//! [Q4](../../../../docs/spec/decisions.md#q4--relation-storage) cut the
//! annotated prose link, and [the conceptual model](../../../../docs/spec/conceptual-model.md#prose-links-are-not-relations)
//! states what is left: "The engine extracts every prose link and checks that
//! it resolves. No syntax promotes one into a relation." So this module
//! resolves, and it produces no edge whatever a link points at.
//!
//! # A quoted link belongs to another author
//!
//! `Link::quoted` marks a link inside a block quote. A quoted citation is
//! evidence of what a source said, not a claim this document makes. Binding one
//! would attribute a reference to the wrong document, and the advisory check
//! that Q4 promises — a prose link to a corpus document with no declared
//! relation — would then tell an author to declare a relation on somebody
//! else's sentence. Quoted links are counted and never bound.
//!
//! # A destination is a path, and it is bound as one
//!
//! Every link in this corpus is a relative path with a fragment. Q4 makes an
//! edge target an identifier and never a path, so a link cannot become an edge
//! by resolving: it resolves to a *document*, and the identifier of that
//! document is what a later check compares against the declared edges.
//!
//! # A destination is read twice, and one file may wear two spellings
//!
//! `%20` is how CommonMark writes a space inside a path, so a corpus holding
//! `Design Notes.md` cites it as `Design%20Notes.md`, and a binder that read
//! only the bytes the author typed would call that file missing. A binder that
//! decoded first would have the same defect facing the other way, because a
//! file named `a%20file.md` on a disk is legal and nothing decodes it. So a
//! destination is bound when *either* reading finds a file, and it is broken
//! only when neither does. `link.path.unresolved` is an error that stops a
//! commit, and a rule that stops a commit refuses only where no plausible
//! reading of the path exists.
//!
//! # A query string is not part of a filename, and a leading `/` is the corpus root
//!
//! A destination is `path`, then `?query`, then `#fragment`, in that order and
//! in every reader. So a query string comes off before the path is bound, and a
//! file whose name really does hold a `?` is spelled `%3F` — which the reading
//! above already binds, because that is what a percent escape is for.
//!
//! A destination that opens with `/` is written from the root of a site, and
//! this engine reads that root as the root of the corpus. It used to join the
//! citing document's directory in front of it and then let the empty first
//! segment fall away, which doubled that directory and reported a path nobody
//! had written. That is the judgment this module already states above: a rule
//! that stops a commit refuses only where no plausible reading of the path
//! exists, the corpus root is a plausible reading of `/`, and a doubled prefix
//! is a reading no author meant. Where nothing stands at the root either, the
//! report names the destination as the author wrote it, separator and all,
//! rather than the root-relative path this reading produced.
//!
//! # The fragment is kept and not resolved
//!
//! Whether `#q4--relation-storage` names a heading of the target is a Document
//! check ([#57](https://github.com/headwater-ai/headwater/issues/57)), and the
//! parser already hands over every heading it would read. This module keeps the
//! fragment on the record and stops there, because a graph build that started
//! checking headings would be the check layer with no scope declaration.

use crate::anchors::normalize;
use crate::index::Index;
use headwater_doc::LinkForm;
use headwater_yaml::Span;
use std::path::Path;

/// One prose link of one document, and what it points at.
#[derive(Clone, Debug)]
pub struct Link {
    pub source_path: String,
    /// The destination as the author wrote it.
    pub destination: String,
    /// The part after `#`, kept for the check that reads it.
    pub fragment: Option<String>,
    /// The link text with its markup removed, an inline code span included.
    pub text: String,
    /// The link text, trimmed, when it is exactly the identifier of a document
    /// the index holds, and nothing otherwise. The index answers whether text
    /// is an identifier, so no check carries a second pattern for the schemes.
    pub names: Option<String>,
    /// The identifier of the document that wrote the link, when it has one.
    /// A link into the same document reaches this identifier, and the binding
    /// carries none for that case.
    pub source_id: Option<String>,
    pub form: LinkForm,
    pub span: Span,
    pub binding: Binding,
}

/// The two identifiers `link.identifier.mismatch` compares on one link, and
/// the path of the document the link reaches.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Named<'a> {
    /// The identifier the link text names.
    pub named: &'a str,
    /// The path of the document the link reaches.
    pub path: &'a str,
    /// The identifier of that document.
    pub reached: &'a str,
}

impl Link {
    /// The identifier this link's text names and the identifier its path
    /// reaches, when it has both. A link into the same document reaches the
    /// document that wrote it, so it reaches that document's own identifier.
    ///
    /// This is the one statement of the population `link.identifier.mismatch`
    /// compares. The rule reads it, and [`crate::Graph::identifier_link_count`]
    /// counts it, so the count a run prints is the population the rule read
    /// (#1347).
    pub fn named(&self) -> Option<Named<'_>> {
        let named = self.names.as_deref()?;
        let (path, reached) = match &self.binding {
            Binding::Corpus {
                path,
                id: Some(reached),
                ..
            } => (path.as_str(), reached.as_str()),
            Binding::SameDocument => (self.source_path.as_str(), self.source_id.as_deref()?),
            _ => return None,
        };
        Some(Named {
            named,
            path,
            reached,
        })
    }
}

/// What a prose link resolved to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Binding {
    /// A file the census walked. `class` is the census's own word for it, so a
    /// link into an excluded directory reads as excluded rather than as broken.
    Corpus {
        path: String,
        class: &'static str,
        id: Option<String>,
    },
    /// A file of the repository that no census row covers, because it lies
    /// outside the corpus root. `CLAUDE.md` and `tools/ste-lint.py` are this.
    Repository { path: String },
    /// The path normalizes and nothing is there. A defect in this link.
    Missing { path: String },
    /// The destination will not normalize into a repository path.
    Unnormalizable { why: String },
    /// A fragment with no path: a link inside this document.
    SameDocument,
    /// A URL or a mail address. Reaching it is a network call, and a check
    /// never makes one ([the vision and scope](../../../../docs/spec/vision-and-scope.md#non-negotiables)).
    External,
}

impl std::fmt::Display for Binding {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Binding::Corpus { path, class, .. } => write!(f, "{path} ({class})"),
            Binding::Repository { path } => write!(f, "{path}, outside the corpus root"),
            Binding::Missing { path } => write!(f, "no `{path}` in the repository"),
            Binding::Unnormalizable { why } => write!(f, "{why}"),
            Binding::SameDocument => write!(f, "this document"),
            Binding::External => write!(f, "an address outside the repository"),
        }
    }
}

impl Binding {
    /// Whether this binding is a defect in the link.
    pub fn is_broken(&self) -> bool {
        matches!(
            self,
            Binding::Missing { .. } | Binding::Unnormalizable { .. }
        )
    }
}

/// How many links were skipped, and why. Counted so that a corpus cannot lose
/// links to a rule nobody sees.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Skipped {
    /// Inside a block quote, so another author wrote them.
    pub quoted: usize,
    /// An image is a reference to an asset rather than to a document. The
    /// binding rules above are about documents, and #57 owns whichever check
    /// reads an image path.
    pub images: usize,
}

/// Bind every prose link of every document the census read.
///
/// Every document, and not only the typed ones. A link in an untyped file still
/// points somewhere, and the file is in the corpus: leaving it out would make
/// the link report quietly smaller than the census.
pub fn bind(
    census: &headwater_census::census::Census,
    index: &Index,
    base: &Path,
) -> (Vec<Link>, Skipped) {
    let mut links = Vec::new();
    let mut skipped = Skipped::default();
    // Only an identifier of this corpus is a name a link text can mismatch.
    // An `id` that another tool owns, such as a site generator's `index`, is
    // left out (HW-DR-0166). What a link reached is still read unfiltered.
    let identifiers: std::collections::HashSet<&str> = index
        .paths
        .iter()
        .filter(|entry| entry.counts)
        .filter_map(|entry| entry.id.as_deref())
        .collect();

    for row in &census.rows {
        let Some(document) = &row.document else {
            continue;
        };
        let source_id = index.by_path(&row.path).and_then(|entry| entry.id.clone());
        for link in &document.body.links {
            if link.quoted {
                skipped.quoted += 1;
                continue;
            }
            if link.image {
                skipped.images += 1;
                continue;
            }
            let (path, fragment) = split_fragment(&link.destination);
            let trimmed = link.text.trim();
            let names = identifiers.contains(trimmed).then(|| trimmed.to_string());
            links.push(Link {
                source_path: row.path.clone(),
                destination: link.destination.clone(),
                fragment,
                text: link.text.clone(),
                names,
                source_id: source_id.clone(),
                form: link.form,
                span: link.span,
                binding: binding_of(&row.path, path, link.form, index, base),
            });
        }
    }

    (links, skipped)
}

fn binding_of(
    source_path: &str,
    destination: &str,
    form: LinkForm,
    index: &Index,
    base: &Path,
) -> Binding {
    let _ = form;
    if destination.is_empty() {
        return Binding::SameDocument;
    }
    if is_external(destination) {
        return Binding::External;
    }

    // Relative to the directory of the document that wrote it, which is how a
    // reader's browser resolves it and therefore what the author meant — and
    // relative to the root of the corpus where the author opened it with a
    // separator, which is how the same browser resolves that one. The join is
    // read off the destination rather than decided once, because a percent
    // escape can spell either separator and the second reading has to get the
    // same treatment as the first.
    let directory = source_path
        .rsplit_once('/')
        .map(|(head, _)| head)
        .unwrap_or("");
    let join = |destination: &str| match destination.starts_with('/') {
        true => destination.trim_start_matches('/').to_string(),
        false => match directory.is_empty() {
            true => destination.to_string(),
            false => format!("{directory}/{destination}"),
        },
    };

    // The destination as the author wrote it, first and unchanged.
    let written = normalize(&join(destination));
    if let Ok(path) = &written {
        if let Some(binding) = standing_at(path, index, base) {
            return binding;
        }
    }
    // And the destination read as an escaped one, second. `%20` is how
    // CommonMark spells a space inside a path, so a corpus holding `Design
    // Notes.md` writes `Design%20Notes.md` and means one file under two
    // spellings. Decoding instead of this would be the same defect facing the
    // other way, because a file named `a%20file.md` on a disk is legal and
    // nothing decodes it. So a destination is bound when either reading finds
    // a file, and it is broken only when neither does.
    if let Some(decoded) = percent_decoded(destination) {
        if let Ok(path) = normalize(&join(&decoded)) {
            if let Some(binding) = standing_at(&path, index, base) {
                return binding;
            }
        }
    }
    match written {
        // The reading the author wrote is the one the report names, because
        // that is the string they will look for in their own document. A
        // site-absolute destination keeps its separator for that reason: the
        // corpus root is this engine's reading of `/`, and a report that
        // printed the reading would send the author looking for a string that
        // their document does not hold.
        Ok(path) => Binding::Missing {
            path: match destination.starts_with('/') {
                true => destination.to_string(),
                false => path,
            },
        },
        Err(why) => Binding::Unnormalizable { why },
    }
}

/// What stands at one repository path, or nothing where no file does.
fn standing_at(path: &str, index: &Index, base: &Path) -> Option<Binding> {
    if let Some(entry) = index.by_path(path) {
        return Some(Binding::Corpus {
            path: path.to_string(),
            class: entry.class,
            id: entry.id.clone(),
        });
    }
    if base.join(path).exists() {
        return Some(Binding::Repository {
            path: path.to_string(),
        });
    }
    None
}

/// A destination with every `%XX` escape turned back into the byte it spells,
/// or nothing where the destination carries no escape and nothing where the
/// bytes are not text.
///
/// Written here rather than taken off a registry. This is the one place in the
/// engine that reads an escape, the rule is two hexadecimal digits, and a
/// dependency added for it reaches every corpus that vendors this engine.
fn percent_decoded(destination: &str) -> Option<String> {
    if !destination.contains('%') {
        return None;
    }
    let raw = destination.as_bytes();
    let mut bytes = Vec::with_capacity(raw.len());
    let mut at = 0;
    while at < raw.len() {
        match (raw[at], raw.get(at + 1), raw.get(at + 2)) {
            (b'%', Some(high), Some(low)) => match (digit(*high), digit(*low)) {
                (Some(high), Some(low)) => {
                    bytes.push((high << 4) | low);
                    at += 3;
                }
                // A `%` that two hexadecimal digits do not follow is a literal
                // one, which is what a filesystem calls it too.
                _ => {
                    bytes.push(b'%');
                    at += 1;
                }
            },
            _ => {
                bytes.push(raw[at]);
                at += 1;
            }
        }
    }
    // Bytes that are not text name no file this engine can open, and a
    // destination that decoded to itself is one reading rather than two.
    let decoded = String::from_utf8(bytes).ok()?;
    match decoded == destination {
        true => None,
        false => Some(decoded),
    }
}

/// One hexadecimal digit, in either case.
fn digit(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

/// Split a destination into its path, its query string and its fragment.
///
/// The order is the one every reader uses: the path first, then `?query`, then
/// `#fragment`. A `#` before a `?` therefore makes the `?` part of the
/// fragment rather than the start of a query, which is why the fragment comes
/// off first and the query is looked for in what is left.
fn split_fragment(destination: &str) -> (&str, Option<String>) {
    let (before, fragment) = match destination.split_once('#') {
        Some((before, fragment)) => (before, Some(fragment.to_string())),
        None => (destination, None),
    };
    let path = match before.split_once('?') {
        Some((path, _query)) => path,
        None => before,
    };
    (path, fragment)
}

/// Whether the destination leaves the repository.
///
/// A scheme is what decides it, rather than a list of known schemes: `mailto:`,
/// `https:` and a scheme nobody has invented yet all mean the same thing here,
/// which is that no file on this disk is the target.
fn is_external(destination: &str) -> bool {
    if destination.starts_with("//") {
        return true;
    }
    let Some((scheme, _)) = destination.split_once(':') else {
        return false;
    };
    !scheme.is_empty()
        && scheme
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '+' || c == '-' || c == '.')
        && scheme.starts_with(|c: char| c.is_ascii_alphabetic())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_fragment_is_split_off_and_kept() {
        assert_eq!(
            split_fragment("09-decisions.md#q4--relation-storage"),
            ("09-decisions.md", Some("q4--relation-storage".to_string()))
        );
        assert_eq!(split_fragment("#scope"), ("", Some("scope".to_string())));
    }

    /// A query string is not part of the path, and the order decides which of
    /// `?` and `#` opens what.
    #[test]
    fn a_query_string_comes_off_the_path_in_reading_order() {
        assert_eq!(
            split_fragment("09-decisions.md?v=2"),
            ("09-decisions.md", None)
        );
        assert_eq!(
            split_fragment("09-decisions.md?v=2#q4"),
            ("09-decisions.md", Some("q4".to_string()))
        );
        // A `#` before a `?` makes the `?` part of the fragment, because the
        // fragment is last and runs to the end of the destination.
        assert_eq!(
            split_fragment("09-decisions.md#q4?v=2"),
            ("09-decisions.md", Some("q4?v=2".to_string()))
        );
        // A destination that is a query string and nothing else names this
        // document, which is what an empty path already means.
        assert_eq!(split_fragment("?v=2"), ("", None));
    }

    /// The escape is read back, and a destination that writes none is one
    /// reading rather than two.
    #[test]
    fn an_escape_is_read_back_into_the_byte_it_spells() {
        assert_eq!(
            percent_decoded("Design%20Notes.md"),
            Some("Design Notes.md".to_string())
        );
        assert_eq!(percent_decoded("a%2Fb.md"), Some("a/b.md".to_string()));
        // Either case of hexadecimal, and a character outside ASCII written as
        // the bytes of its encoding.
        assert_eq!(
            percent_decoded("caf%C3%A9.md"),
            Some("caf\u{e9}.md".to_string())
        );
        assert_eq!(percent_decoded("plain.md"), None);
        // A `%` that two hexadecimal digits do not follow is a literal one, so
        // these two destinations are one reading each.
        assert_eq!(percent_decoded("100%25.md"), Some("100%.md".to_string()));
        assert_eq!(percent_decoded("50%off.md"), None);
        assert_eq!(percent_decoded("ends-with-%"), None);
        // Bytes that are not text name no file this engine can open.
        assert_eq!(percent_decoded("%FF%FE.md"), None);
    }

    #[test]
    fn a_scheme_is_what_makes_a_destination_external() {
        assert!(is_external("https://w3id.org/headwater/"));
        assert!(is_external("mailto:security@example.com"));
        assert!(is_external("//example.com/x"));
        assert!(!is_external("09-decisions.md"));
        assert!(!is_external("../evaluations/relation-storage.md"));
        // A Windows drive letter is one character, and a one-letter scheme is
        // legal, so this is the case where the rule is a judgment call. A path
        // is the reading that a corpus of Markdown wants.
        assert!(!is_external("./c:/x"));
    }

    /// An address in angle brackets is mail, and the parser hands it over with
    /// no `mailto:`, so no scheme says so. The form does: `<a@b.c>` leaves the
    /// repository, and before #2395 it was read as a file and reported as
    /// `link.path.unresolved`.
    #[test]
    fn an_email_in_angle_brackets_binds_as_external() {
        let index = Index::default();
        let base = Path::new("/nonexistent-headwater-base");
        assert!(matches!(
            binding_of("docs/a.md", "a@b.c", LinkForm::Email, &index, base),
            Binding::External
        ));
        // The same text in an inline link is a path the author wrote, and a
        // missing one.
        assert!(matches!(
            binding_of("docs/a.md", "a@b.c", LinkForm::Inline, &index, base),
            Binding::Missing { .. }
        ));
    }
}
