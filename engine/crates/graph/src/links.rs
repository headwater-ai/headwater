// SPDX-License-Identifier: Apache-2.0
//! Prose links, bound to what they point at. None of them is an edge.
//!
//! [Q4](../../../../docs/spec/decisions.md#q4--relation-storage) cut the
//! annotated prose link, and [the conceptual model](../../../../docs/spec/conceptual-model.md#prose-links-are-not-relations)
//! states what is left: "The engine extracts every prose link of each
//! classified document and checks that it resolves. No syntax promotes one
//! into a relation." So this module resolves, and it produces no edge whatever
//! a link points at.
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
//! # A query string is not part of a filename, and a leading `/` is the repository root
//!
//! A destination is `path`, then `?query`, then `#fragment`, in that order and
//! in every reader. So a query string comes off before the path is bound, and a
//! file whose name really does hold a `?` is spelled `%3F` — which the reading
//! above already binds, because that is what a percent escape is for.
//!
//! A destination that opens with `/` is written from the root of a site, and
//! with no site declared this engine reads that root as the root of the
//! repository. It used to join the citing document's directory in front of it
//! and then let the empty first segment fall away, which doubled that
//! directory and reported a path nobody had written. That is the judgment this
//! module already states above: a rule that stops a commit refuses only where
//! no plausible reading of the path exists, the repository root is a plausible
//! reading of `/`, and a doubled prefix is a reading no author meant. Where
//! nothing stands at the root either, the report names the destination as the
//! author wrote it, separator and all, rather than the root-relative path this
//! reading produced.
//!
//! # A declared site reads a link as its builder does
//!
//! `corpus.sites` declares how a site builder reads one directory
//! ([HW-DR-0179](../../../../docs/decisions/0179-a-team-declares-how-its-site-reads-links-and-anchors-one-directory-at-a-time.md)).
//! The site that holds the citing document decides how its paths are read.
//! Under it, a leading `/` is the site root and replaces the repository root,
//! so under `root: docs` the destination `/docs/guide/x.md` is broken, as it
//! is on the site. Where the site declares a `page_extension`, each reading
//! tries the page form first and the path as written second: `<path>/index`
//! and the extension for a path that ends in `/`, the extension in place of
//! `.html`, and the extension added to any other path that does not already
//! end in it. The page form comes first because `guide.md` can stand beside a
//! directory `guide/`, and the directory would otherwise bind and leave the
//! fragment unread. A miss is named as it is with no site.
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
use headwater_doc::address::{leaves, percent_decoded, split_fragment};
use headwater_doc::LinkForm;
use headwater_resolve::sites::{self, Site};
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
    /// The reference definition the destination is written in, for a link
    /// that takes it from one. See [`headwater_doc::body::Link::definition`].
    pub definition: Option<Span>,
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

/// Bind every prose link of every classified document.
///
/// A classified document is a `typed` census row, which is the set the
/// coverage line counts as classified ([HW-DR-0177](../../../../docs/decisions/0177-a-rule-reads-the-links-and-the-directives-of-a-classified-document-only.md)).
/// No link of an untyped file is bound, with or without front matter, and no
/// link of a generated file. Before #1983 every row with a parsed body was a
/// source, so an untyped file had its links read when it had front matter and
/// not when it had none, and the coverage line said `0 checked` for both. The
/// owner ruled on 2026-12-14 that only a classified document is read, and
/// accepted the cost: a broken link in an unclassified file goes unreported.
/// `headwater survey` reads those, and the census controls make the file
/// itself a finding.
///
/// The filter is on the sources alone. `index` holds every row, so a link to
/// an untyped file, to a file that is not Markdown or to a file outside the
/// root binds as before. One filter here moves the three link rules, their
/// `compared` counts, the links line of the cache key and the graph section
/// together.
pub fn bind(
    census: &headwater_census::census::Census,
    index: &Index,
    base: &Path,
    sites: &[Site],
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
        if !matches!(row.outcome, headwater_census::census::Outcome::Typed { .. }) {
            continue;
        }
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
                definition: link.definition,
                binding: binding_of(&row.path, path, link.form, index, base, sites),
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
    sites: &[Site],
) -> Binding {
    if destination.is_empty() {
        return Binding::SameDocument;
    }
    if leaves(destination, form) {
        return Binding::External;
    }
    let site = sites::of(sites, source_path);

    // The destination as the author wrote it, first and unchanged.
    for path in forms(source_path, destination, site) {
        if let Some(binding) = standing_at(&path, index, base) {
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
        for path in forms(source_path, &decoded, site) {
            if let Some(binding) = standing_at(&path, index, base) {
                return binding;
            }
        }
    }
    match normalize(&joined(source_path, destination, site)) {
        // The reading the author wrote is the one the report names, because
        // that is the string they will look for in their own document. A
        // site-absolute destination keeps its separator for that reason: the
        // repository root, or a declared site root, is this engine's reading
        // of `/`, and a report that printed the reading would send the author
        // looking for a string that their document does not hold. No page
        // extension is added to the name, for the same reason.
        Ok(path) => Binding::Missing {
            path: match destination.starts_with('/') {
                true => destination.to_string(),
                false => path,
            },
        },
        Err(why) => Binding::Unnormalizable { why },
    }
}

/// The repository paths one reading of a destination names, in the order the
/// bind tries them, each normalized, and none that will not normalize.
///
/// With no site, or a site with no `page_extension`, that is the one path the
/// destination joins to. Under a site with a `page_extension`, the page form
/// comes first and the path as written second (HW-DR-0179): `<path>/index`
/// and the extension for a destination that ends in `/`, which is tested on
/// the destination because [`normalize`] drops the slash; the extension in
/// place of `.html`; the path alone where it already ends in the extension;
/// and the extension added to any other path.
fn forms(source_path: &str, destination: &str, site: Option<&Site>) -> Vec<String> {
    let joined = joined(source_path, destination, site);
    let raw: Vec<String> = match site.and_then(|site| site.page_extension.as_deref()) {
        None => vec![joined],
        Some(extension) if destination.ends_with('/') => {
            let page = match joined.is_empty() || joined.ends_with('/') {
                true => format!("{joined}index{extension}"),
                false => format!("{joined}/index{extension}"),
            };
            vec![page, joined]
        }
        Some(extension) => match joined.strip_suffix(".html") {
            Some(stem) => vec![format!("{stem}{extension}"), joined],
            None if joined.ends_with(extension) => vec![joined],
            None => vec![format!("{joined}{extension}"), joined],
        },
    };
    let mut out: Vec<String> = Vec::with_capacity(raw.len());
    for path in raw.iter().filter_map(|raw| normalize(raw).ok()) {
        if !out.contains(&path) {
            out.push(path);
        }
    }
    out
}

/// A destination joined to the directory of the document that wrote it.
///
/// Relative to the directory of the document that wrote it, which is how a
/// reader's browser resolves it and therefore what the author meant — and
/// relative to the root of the repository where the author opened it with a
/// separator, or to the root of the site that holds the document where one is
/// declared, which is how the same browser resolves that one. The join is
/// read off the destination rather than decided once, because a percent
/// escape can spell either separator and the second reading has to get the
/// same treatment as the first.
fn joined(source_path: &str, destination: &str, site: Option<&Site>) -> String {
    let directory = source_path
        .rsplit_once('/')
        .map(|(head, _)| head)
        .unwrap_or("");
    match destination.starts_with('/') {
        true => {
            let rest = destination.trim_start_matches('/');
            match site.map(|site| site.root.as_str()) {
                Some(root) if !root.is_empty() => format!("{root}/{rest}"),
                _ => rest.to_string(),
            }
        }
        false => match directory.is_empty() {
            true => destination.to_string(),
            false => format!("{directory}/{destination}"),
        },
    }
}

/// What a destination written in the document at `source_path` binds to, read
/// as [`bind`] reads one: the fragment set aside, then the destination as
/// written, then as percent-decoded.
///
/// This is the self-check of a rewritten destination: `check --fix` offers a
/// new destination only where this binds it to the file it meant (#2383).
pub fn binding(
    source_path: &str,
    destination: &str,
    form: LinkForm,
    index: &Index,
    base: &Path,
    sites: &[Site],
) -> Binding {
    let (path, _) = split_fragment(destination);
    binding_of(source_path, path, form, index, base, sites)
}

/// Every repository path a destination names, in the order [`bind`] tries
/// them: as written, then as percent-decoded, and under a site with a page
/// extension each page form before the path it comes from. Nothing for a
/// destination that leaves the repository, names the document that writes it,
/// or will not normalize.
///
/// These are the readings `binding_of` looked for a file at. A dead link is
/// dead at each of them, and `check --fix` asks the claim store about each one
/// rather than computing a path a second way (#2383).
pub fn readings(
    source_path: &str,
    destination: &str,
    form: LinkForm,
    sites: &[Site],
) -> Vec<String> {
    let (path, _) = split_fragment(destination);
    if path.is_empty() || leaves(path, form) {
        return Vec::new();
    }
    let site = sites::of(sites, source_path);
    let mut out = forms(source_path, path, site);
    if let Some(decoded) = percent_decoded(path) {
        for read in forms(source_path, &decoded, site) {
            if !out.contains(&read) {
                out.push(read);
            }
        }
    }
    out
}

/// The destination `written`, rewritten so that a document at `source_path`
/// reaches `target`, and nothing where the rewrite would need a judgment.
///
/// **Only the directory part changes.** The last segment, a query and the
/// fragment stay byte for byte, so an escape such as `%20`, a `#decision` and
/// an extensionless page all survive. The caller passes a `target` whose file
/// name the last segment already names, because a move that keeps the file
/// name is the only move the claim store proves. The author's form is kept: a
/// relative destination stays relative, a leading `./` stays where the new
/// path does not climb with `../`, and a destination rooted at `/` stays
/// rooted there: at the repository root, or at the root of the site that
/// holds `source_path`, and nothing where `target` lies outside that site.
///
/// Nothing is offered where the last segment is empty, `.` or `..`, where the
/// path carries a query, or where a new directory segment holds a character a
/// destination would have to escape: white space, a parenthesis, `<`, `>`,
/// `%`, `?`, `#` or a backslash. A self-check then binds the result with
/// [`binding`].
pub fn redirected(
    source_path: &str,
    written: &str,
    target: &str,
    sites: &[Site],
) -> Option<String> {
    let (path, suffix) = match written.find('#') {
        Some(at) => written.split_at(at),
        None => (written, ""),
    };
    if path.contains('?') {
        return None;
    }
    let last = path.rsplit('/').next().unwrap_or(path);
    if last.is_empty() || last == "." || last == ".." {
        return None;
    }
    let target_directory = target.rsplit_once('/').map(|(head, _)| head).unwrap_or("");
    // A control character has no spelling a reader would accept. Every other
    // character that would end or bend a destination is percent-encoded, so a
    // record moved into `a b/` still gets its link, and the self-check of the
    // caller reads it back decoded (#2383).
    if target_directory.chars().any(char::is_control) {
        return None;
    }
    let directory = match path.starts_with('/') {
        true => match sites::of(sites, source_path).map(|site| site.root.as_str()) {
            Some(root) if !root.is_empty() => {
                let within = match target_directory.strip_prefix(root) {
                    Some("") => "",
                    Some(rest) => rest.strip_prefix('/')?,
                    None => return None,
                };
                format!("/{within}/")
            }
            _ => format!("/{target_directory}/"),
        },
        false => {
            let source_directory = source_path
                .rsplit_once('/')
                .map(|(head, _)| head)
                .unwrap_or("");
            let relative = relative(source_directory, target_directory);
            match (relative.is_empty(), relative.starts_with("..")) {
                (true, _) if path.starts_with("./") => "./".to_string(),
                (true, _) => String::new(),
                (false, true) => format!("{relative}/"),
                (false, false) if path.starts_with("./") => format!("./{relative}/"),
                (false, false) => format!("{relative}/"),
            }
        }
    };
    let directory = match directory.as_str() {
        "//" => "/".to_string(),
        _ => directory,
    };
    let directory: String = directory
        .chars()
        .map(|c| match c {
            ' ' | '(' | ')' | '<' | '>' | '%' | '?' | '#' | '\\' => format!("%{:02X}", c as u32),
            c if c.is_whitespace() => c
                .to_string()
                .bytes()
                .map(|byte| format!("%{byte:02X}"))
                .collect(),
            c => c.to_string(),
        })
        .collect();
    Some(format!("{directory}{last}{suffix}"))
}

/// The path from one directory of the repository to another, as segments
/// joined by `/`, and empty where the two are one directory.
fn relative(from: &str, to: &str) -> String {
    let from: Vec<&str> = from.split('/').filter(|part| !part.is_empty()).collect();
    let to: Vec<&str> = to.split('/').filter(|part| !part.is_empty()).collect();
    let common = from
        .iter()
        .zip(&to)
        .take_while(|(one, other)| one == other)
        .count();
    let mut parts: Vec<&str> = vec![".."; from.len() - common];
    parts.extend_from_slice(&to[common..]);
    parts.join("/")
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

#[cfg(test)]
mod tests {
    use super::*;

    /// An address in angle brackets is mail, and the parser hands it over with
    /// no `mailto:`, so no scheme says so. The form does: `<a@b.c>` leaves the
    /// repository, and before #2395 it was read as a file and reported as
    /// `link.path.unresolved`.
    #[test]
    fn an_email_in_angle_brackets_binds_as_external() {
        let index = Index::default();
        let base = Path::new("/nonexistent-headwater-base");
        assert!(matches!(
            binding_of("docs/a.md", "a@b.c", LinkForm::Email, &index, base, &[]),
            Binding::External
        ));
        // The same text in an inline link is a path the author wrote, and a
        // missing one.
        assert!(matches!(
            binding_of("docs/a.md", "a@b.c", LinkForm::Inline, &index, base, &[]),
            Binding::Missing { .. }
        ));
    }

    /// A rewrite changes the directory part of a destination and nothing else,
    /// and keeps the form the author wrote it in (#2383).
    #[test]
    fn a_redirected_destination_keeps_its_form() {
        let cases = [
            // A target that moved one level down, cited from beside it.
            (
                "docs/d/a.md",
                "0001-one.md",
                "docs/d/old/0001-one.md",
                Some("old/0001-one.md"),
            ),
            (
                "docs/d/a.md",
                "./0001-one.md",
                "docs/d/old/0001-one.md",
                Some("./old/0001-one.md"),
            ),
            (
                "docs/d/a.md",
                "0001-one.md#context",
                "docs/d/old/0001-one.md",
                Some("old/0001-one.md#context"),
            ),
            (
                "docs/d/a.md",
                "/docs/d/0001-one.md",
                "docs/d/old/0001-one.md",
                Some("/docs/d/old/0001-one.md"),
            ),
            (
                "docs/d/a.md",
                "/0001-one.md",
                "0001-one.md",
                Some("/0001-one.md"),
            ),
            // A citing document that moved one level down, reaching back out.
            (
                "docs/d/old/a.md",
                "../../README.md",
                "README.md",
                Some("../../../README.md"),
            ),
            ("docs/d/old/a.md", "./b.md", "docs/d/b.md", Some("../b.md")),
            ("docs/d/a.md", "../d/old/b.md", "docs/d/b.md", Some("b.md")),
            ("docs/d/a.md", "./old/b.md", "docs/d/b.md", Some("./b.md")),
            // The last segment is kept as written, an escape included.
            (
                "docs/d/a.md",
                "Design%20Notes.md",
                "docs/e/Design Notes.md",
                Some("../e/Design%20Notes.md"),
            ),
            // A new directory that needs an escape gets it percent-encoded.
            (
                "docs/d/a.md",
                "b.md",
                "docs/my dir/b.md",
                Some("../my%20dir/b.md"),
            ),
            (
                "docs/d/a.md",
                "b.md",
                "docs/x(1)/b.md",
                Some("../x%281%29/b.md"),
            ),
            // A control character, a query, and an empty last segment give
            // nothing.
            ("docs/d/a.md", "b.md", "docs/x\u{7}/b.md", None),
            ("docs/d/a.md", "b.md?x=1", "docs/e/b.md", None),
            ("docs/d/a.md", "e/", "docs/e/index.md", None),
            ("docs/d/a.md", "..", "docs/index.md", None),
        ];
        for (source, written, target, expected) in cases {
            assert_eq!(
                redirected(source, written, target, &[]).as_deref(),
                expected,
                "{written} from {source} to {target}"
            );
        }
    }

    /// The readings of a destination are the paths `binding_of` tried, the
    /// written one first and the decoded one second, once each.
    #[test]
    fn a_destination_reads_as_written_and_as_decoded() {
        assert_eq!(
            readings("docs/d/a.md", "Design%20Notes.md#x", LinkForm::Inline, &[]),
            ["docs/d/Design%20Notes.md", "docs/d/Design Notes.md"]
        );
        assert_eq!(
            readings("docs/d/a.md", "../b.md", LinkForm::Inline, &[]),
            ["docs/b.md"]
        );
        assert!(readings("docs/d/a.md", "#x", LinkForm::Inline, &[]).is_empty());
        assert!(readings(
            "docs/d/a.md",
            "https://a.example/b.md",
            LinkForm::Inline,
            &[]
        )
        .is_empty());
    }

    fn docs_site(extension: Option<&str>) -> Vec<Site> {
        vec![Site {
            written: "docs".to_string(),
            root: "docs".to_string(),
            page_extension: extension.map(str::to_string),
            anchors: headwater_doc::address::AnchorRule::Vitepress,
        }]
    }

    /// Under a site with a page extension, `check --fix` asks the claim store
    /// about each page form before the path as written, as the bind tries them
    /// (HW-DR-0179). A document under no site keeps the two readings above.
    #[test]
    fn a_site_gives_each_reading_its_page_form_first() {
        let site = docs_site(Some(".md"));
        assert_eq!(
            readings("docs/a.md", "/guide/features#x", LinkForm::Inline, &site),
            ["docs/guide/features.md", "docs/guide/features"]
        );
        assert_eq!(
            readings("docs/a.md", "/guide/features.html", LinkForm::Inline, &site),
            ["docs/guide/features.md", "docs/guide/features.html"]
        );
        assert_eq!(
            readings("docs/a.md", "/guide/", LinkForm::Inline, &site),
            ["docs/guide/index.md", "docs/guide"]
        );
        assert_eq!(
            readings("docs/g/a.md", "./b.md", LinkForm::Inline, &site),
            ["docs/g/b.md"]
        );
        assert_eq!(
            readings("docs/a.md", "/A%20B", LinkForm::Inline, &site),
            ["docs/A%20B.md", "docs/A%20B", "docs/A B.md", "docs/A B"]
        );
        assert_eq!(
            readings("other/a.md", "/guide/features", LinkForm::Inline, &site),
            ["guide/features"]
        );
        assert_eq!(
            readings(
                "docs/a.md",
                "/guide/features",
                LinkForm::Inline,
                &docs_site(None)
            ),
            ["docs/guide/features"]
        );
    }

    /// A rooted destination is rewritten from the root of the site that holds
    /// the citing document, and nothing is offered for a target outside it.
    #[test]
    fn a_rooted_destination_is_redirected_from_the_site_root() {
        let site = docs_site(Some(".md"));
        assert_eq!(
            redirected(
                "docs/a.md",
                "/guide/features#x",
                "docs/handbook/features.md",
                &site
            )
            .as_deref(),
            Some("/handbook/features#x")
        );
        assert_eq!(
            redirected("docs/a.md", "/features.html", "docs/features.md", &site).as_deref(),
            Some("/features.html")
        );
        assert_eq!(
            redirected(
                "docs/a.md",
                "/guide/features",
                "elsewhere/features.md",
                &site
            ),
            None
        );
        assert_eq!(
            redirected("docs/a.md", "/guide/features", "docsx/features.md", &site),
            None
        );
        assert_eq!(
            redirected(
                "other/a.md",
                "/guide/features",
                "docs/handbook/features.md",
                &site
            )
            .as_deref(),
            Some("/docs/handbook/features")
        );
        assert_eq!(
            redirected(
                "docs/g/a.md",
                "./features",
                "docs/handbook/features.md",
                &site
            )
            .as_deref(),
            Some("../handbook/features")
        );
    }
}
