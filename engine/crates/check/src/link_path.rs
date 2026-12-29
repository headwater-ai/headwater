// SPDX-License-Identifier: Apache-2.0
//! A Graph-origin check at corpus grain: a prose link resolves to a file of the
//! repository.
//!
//! # The fact was already derived, and nothing read it
//!
//! [`headwater_graph::links`] binds every prose link of every document the
//! census read, and [`headwater_graph::links::Binding::is_broken`] is its own
//! word for a link that resolved to nothing. The graph build has always
//! reported those: the report prints the count, and beside it the citing
//! document, the line, the column and the path that is not there. What it has
//! never printed is a rule name, and no rule read the set, so a corpus whose
//! every citation of one document died when that document was renamed passed
//! `check --strict` at exit 0.
//!
//! So this rule computes nothing. It takes the set the build already produced
//! and turns each member into a [`Finding`]. A second reading of the links here
//! would be a second definition of what a prose link is, and the build's is the
//! one the report already prints.
//!
//! # This is the path half, and [`crate::fragment`] is neither half of it
//!
//! [`crate::fragment`] selects a link whose destination begins with `#`, which
//! is a link into the document that wrote it. Its population is by construction
//! links whose path resolves, because there is no path. This rule's population
//! is links whose path does **not** resolve. The two sets are disjoint, and a
//! destination that carries both a path and a fragment — `../spec/glossary.md#relation`
//! — belongs to this rule when the path is gone and to neither when it is not.
//! Whether a fragment names a heading of *another* document is a third
//! question, and
//! [HW-OBL-0077](../../../../docs/obligations/0077-a-fragment-on-a-path-needs-a-grain-that-no-scope-supplies.md)
//! records that it needs a grain no scope of this engine supplies. Nothing here
//! reads a fragment.
//!
//! # Why the corpus grain, and why it is not a document rule
//!
//! A dead link is written in one document, and the temptation is to report it
//! at that document's grain. The verdict is not a function of that document's
//! bytes. `../glossary.md` is a defect exactly when no file stands at that
//! path, so the input is the corpus, and a document-scoped instance would key
//! on the citing file alone: rename the target and the citing file is
//! untouched, so its key would not move and a cached pass would outlive the
//! rename that made it false. That is [`crate::duplicate`]'s argument, and it
//! reaches the same grain for the same reason — the defect is a relation
//! between two files, and no one file holds it.
//!
//! One instance, and its findings name the citing document each time, so an
//! author still reads the defect at the line they wrote.
//!
//! # What the key covers
//!
//! A corpus-scoped instance reads every row of the census that carries a
//! document, and that is what makes the common case sound. A link into
//! `docs/` whose target is deleted loses a row from the read set, and a link
//! into `docs/` whose missing target is created gains one, so neither
//! direction can survive on a cached verdict.
//!
//! A target that is **not** a typed document is the case the read set does not
//! reach: a file outside the corpus root, and an untyped or excluded file
//! inside it. `binding_of` answers for both by asking the tree whether the file
//! exists, and no row of the read set carries that answer. So the binding of
//! every link joins the key instead, as the `links` line that
//! [`crate::scope::over_corpus`] writes for each rule that declares
//! `NEEDS_LINKS`. Creating or deleting one of those files moves the binding,
//! and the binding moves the key, so a warm run gives the verdict a cold one
//! gives (#2454).
//!
//! # Severity, and the two messages
//!
//! Error, on the ground [`crate::fragment`] and [`crate::target`] already
//! stand on: both are reference-class rules, both declare a control whose
//! posture is advisory, and both emit [`Severity::Error`], because a reference
//! that resolves to nothing costs the reader the thing it was written to
//! reach and no count in any report shows the loss.
//!
//! [`headwater_graph::links::Binding::is_broken`] is two bindings and they are
//! two different repairs. `Missing` is a path that normalized and nothing is
//! there, and the repair is to repoint the link or restore the file.
//! `Unnormalizable` is a destination that will not become a repository path at
//! all — `../../..` climbing out above the root — and the repair is to rewrite
//! the destination. One message each, so a reader is not told to look for a
//! file that was never namable.
//!
//! # The patch, and the one piece of evidence it rests on
//!
//! A link that a folder move killed carries [`Patch::Destination`], and no
//! other dead link does. The evidence is the identifier claim store, through
//! [`crate::moved`], and nothing else: a basename search is not total, because
//! a dead link to a deleted `x/README.md` would go to whichever README is
//! left, and a similarity score is not a proof (#2383).
//!
//! A move kills two links, and both are read:
//!
//! - **The target moved.** A reading of the destination is a path P that the
//!   store proves moved to Q. The link names Q.
//! - **The citing document moved** to another depth. It stands at the Q of
//!   some P, so the destination is read again from the directory of P. A file
//!   that stands at that reading, or the place the store proves it moved to,
//!   is the target.
//!
//! The readings are the ones [`headwater_graph::links::readings`] gives, the
//! paths the bind looked for a file at, so no path is computed a second way.
//! One distinct target gives a patch. Two, or none, give nothing. The
//! generated index of a shelf has no claim, and the claims of every record
//! beside it prove its move together (#2526). A link to any other file that no
//! claim names, such as a README somebody wrote, has no evidence, and it keeps
//! its finding with no patch.
//!
//! **What is written.** [`headwater_graph::links::redirected`] changes the
//! directory part of the destination and keeps the last segment and the
//! fragment byte for byte, in the author's form. It offers nothing for a
//! destination with a query. The new destination is
//! then bound with [`headwater_graph::links::binding`], and the patch is
//! offered only where it binds to exactly the target. A link in a generated
//! file, an autolink and a mail address carry no patch. A quoted link and an
//! image are never bound, so they have no finding to carry one. **A link that
//! still resolves after a move, to some other file, has no finding**, and this
//! rule can not see it.
//!
//! Each patch names the claims its new destination rests on, so that
//! `check --fix` does not re-point a claim while a link that rests on it is
//! refused or held back by `--path`. After a claim names Q, nothing says where
//! P went. A dead link can rest on a move and still get no patch: two targets,
//! a query, or a rewrite that fails the self-check. [`Paths::unpatched`] names
//! those links and their claims, and the claims wait for them too (#2526).

use crate::claim::Claims;
use crate::finding::{Finding, Severity};
use crate::instance::Outcome;
use crate::moved::Moves;
use crate::patch::Patch;
use crate::scope::{CorpusCheck, CorpusView};
use crate::shape::Shape;
use headwater_census::shelves::{Shelf, Taxonomy};
use headwater_doc::LinkForm;
use headwater_graph::index::Index;
use headwater_graph::links::{binding, readings, redirected, Binding, Link};
use headwater_resolve::sites::Site;
use std::collections::HashSet;
use std::path::Path;

pub const RULE: &str = "link.path.unresolved";

/// A run whose scope did not admit the links has nothing to read, and it says
/// so rather than passing. [`crate::duplicate`]'s `NO_REPORT`, at the same
/// grain and for the same reason.
const NO_LINKS: &str = "the view carries no bound prose links for this corpus";

/// The check. It reads no declaration of its own for the finding, on
/// [`crate::fragment`]'s terms: no member of the taxonomy language turns
/// prose-link resolution on or off, because
/// [the conceptual model](../../../../docs/spec/conceptual-model.md#prose-links-are-not-relations)
/// makes it a property of a corpus rather than of a kind. The schemes and the
/// shelves are for the patch alone, which [`crate::moved`] proves.
pub struct Paths<'a> {
    index: &'a Index,
    /// The directory the corpus was read from, for the self-check of a
    /// rewritten destination.
    base: &'a Path,
    /// Each kind that declares an identifier scheme, and that scheme.
    schemes: Vec<(String, String)>,
    shelves: Vec<Shelf>,
    /// The sites the graph bound the links under, so that a patch reads a
    /// destination as the bind read it (HW-DR-0179).
    sites: &'a [Site],
}

/// A dead link that rests on a proven move and carries no patch, so that only
/// a person can repair it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unpatched {
    /// The document that writes the link, and the line it writes it on.
    pub path: String,
    pub line: usize,
    /// The destination, as the author wrote it.
    pub destination: String,
    /// The claim files whose moves say where the link should lead, sorted.
    pub claims: Vec<String>,
}

impl<'a> Paths<'a> {
    pub fn over(
        shape: &Shape,
        taxonomy: &Taxonomy,
        index: &'a Index,
        base: &'a Path,
        sites: &'a [Site],
    ) -> Self {
        let mut schemes: Vec<(String, String)> = shape
            .kinds
            .iter()
            .filter_map(|kind| {
                let scheme = shape.identifier_scheme_of(&kind.name)?;
                Some((kind.name.clone(), scheme.name.clone()))
            })
            .collect();
        schemes.sort();
        Paths {
            index,
            base,
            schemes,
            shelves: taxonomy.shelves.clone(),
            sites,
        }
    }

    /// Each link of `links` that a finding of this rule names with no patch
    /// and that rests on a move the store proves.
    ///
    /// `check --fix` asks, because a claim that moves past such a link takes
    /// the one record of where the link should lead with it. `findings` are
    /// the ones the report carries, so a suppressed link and one an adoption
    /// task holds are not here: their author asked for the text to stand.
    pub fn unpatched(
        &self,
        links: &[Link],
        claims: &Claims,
        findings: &[Finding],
    ) -> Vec<Unpatched> {
        let dead: HashSet<(&str, usize, usize)> = findings
            .iter()
            .filter(|finding| finding.rule == self::RULE && finding.patch.is_none())
            .map(|finding| (finding.path.as_str(), finding.line, finding.column))
            .collect();
        if dead.is_empty() {
            return Vec::new();
        }
        let moves = Moves::over(claims, self.index, &self.schemes, &self.shelves);
        links
            .iter()
            .filter(|link| {
                let at = link.span.start;
                link.binding.is_broken()
                    && dead.contains(&(link.source_path.as_str(), at.line, at.col))
            })
            .filter_map(|link| {
                let mut claims: Vec<String> = self
                    .targets(link, &moves)
                    .into_iter()
                    .flat_map(|(_, claims)| claims)
                    .collect();
                claims.sort();
                claims.dedup();
                (!claims.is_empty()).then(|| Unpatched {
                    path: link.source_path.clone(),
                    line: link.span.start.line,
                    destination: link.destination.clone(),
                    claims,
                })
            })
            .collect()
    }

    /// The patch for one dead link, and nothing where the store proves no
    /// move or the rewrite needs a judgment. See the module comment.
    fn patch(&self, link: &Link, moves: &Moves) -> Option<Patch> {
        if !matches!(link.binding, Binding::Missing { .. }) {
            return None;
        }
        let (start, end) = match link.form {
            LinkForm::Inline => (link.span.start.offset, link.span.end.offset),
            LinkForm::Reference | LinkForm::Collapsed | LinkForm::Shortcut => {
                let definition = link.definition?;
                (definition.start.offset, definition.end.offset)
            }
            LinkForm::Autolink | LinkForm::Email => return None,
        };
        let source = link.source_path.as_str();
        if self
            .index
            .by_path(source)
            .is_some_and(|entry| entry.class == "generated")
        {
            return None;
        }
        let [(target, mut claims)] = <[_; 1]>::try_from(self.targets(link, moves)).ok()?;
        let to = redirected(source, &link.destination, &target, self.sites)?;
        // The self-check: the new destination binds to the target, read as
        // the bind reads every link.
        match binding(source, &to, link.form, self.index, self.base, self.sites) {
            Binding::Corpus { path, .. } | Binding::Repository { path } if path == target => {}
            _ => return None,
        }
        claims.sort();
        Some(Patch::Destination {
            path: source.to_string(),
            start,
            end,
            from: link.destination.clone(),
            to,
            claims,
        })
    }

    /// Each file a reading of one dead link reaches through a proven move,
    /// with the claims that move rests on.
    fn targets(&self, link: &Link, moves: &Moves) -> Vec<(String, Vec<String>)> {
        let source = link.source_path.as_str();
        // Each target a reading gives, with the claims it rests on.
        let mut targets: Vec<(String, Vec<String>)> = Vec::new();
        let mut take = |target: &str, claims: Vec<String>| match targets
            .iter_mut()
            .find(|(known, _)| known == target)
        {
            Some((_, known)) => {
                for claim in claims {
                    if !known.contains(&claim) {
                        known.push(claim);
                    }
                }
            }
            None => targets.push((target.to_string(), claims)),
        };
        // The target moved.
        for reading in readings(source, &link.destination, link.form, self.sites) {
            if let Some(moved) = moves.led(&reading) {
                take(&moved.to, moved.claims.clone());
            }
        }
        // The citing document moved, and the destination is read from where
        // it stood.
        if let Some(before) = moves.moved_from(source) {
            let own = moves
                .moved(before)
                .map(|moved| moved.claims.clone())
                .unwrap_or_default();
            // Under a site with a page extension a reading has a page form and
            // the path as written, and both can stand: `guide.md` beside a
            // directory `guide/`. The bind took the first that stood, so the
            // patch takes the first reading that stands or moved, and the two
            // are not an ambiguity (HW-DR-0179). With no such site the
            // readings are read as they always were.
            let first = headwater_resolve::sites::of(self.sites, before)
                .is_some_and(|site| site.page_extension.is_some());
            for reading in readings(before, &link.destination, link.form, self.sites) {
                let stands =
                    self.index.by_path(&reading).is_some() || self.base.join(&reading).exists();
                if stands {
                    take(&reading, own.clone());
                } else if let Some(moved) = moves.led(&reading) {
                    let mut claims = own.clone();
                    claims.extend(moved.claims.iter().cloned());
                    take(&moved.to, claims);
                } else {
                    continue;
                }
                if first {
                    break;
                }
            }
        }
        targets
    }
}

impl CorpusCheck for Paths<'_> {
    const RULE: &'static str = self::RULE;
    /// The second edition, and this one reads a mail address in angle
    /// brackets as one that leaves the repository (#2395), so it passes links
    /// that the first edition reported as missing files. A warm cache holding
    /// an edition-1 verdict would serve those findings forever.
    ///
    /// The third edition carries [`Patch::Destination`] on a link that a
    /// folder move killed, and it reads the claim store for that, so the
    /// store joins its key (#2383).
    ///
    /// The fourth edition reads the links of a classified document only
    /// (#1983, HW-DR-0177). It no longer reports a broken link in an untyped
    /// file with front matter, so an edition-3 verdict in a warm cache would
    /// serve that finding forever.
    ///
    /// The fifth edition patches a link to the generated index of a moved
    /// shelf (#2526). An edition-4 verdict in a warm cache would carry that
    /// finding with no patch forever.
    ///
    /// **Edition six, on 2026-12-28 ([#2817](https://github.com/headwater-ai/headwater/issues/2817)).**
    /// The body scan reads a footnote as text, so a marker is not a link and a link inside a footnote is one.
    /// The document, the lock and the rule are all unchanged, so a warm cache from the previous engine would serve the old verdict.
    /// No recorded corpus of `tests/editions.rs` holds a footnote, so this number alone holds the change (HW-OBL-0074).
    ///
    /// Raise the rule version when a rule's behavior changes.
    const VERSION: u32 = 6;
    const NEEDS_LINKS: bool = true;
    const NEEDS_CLAIMS: bool = true;

    fn evaluate(&self, view: &CorpusView<'_>) -> Outcome {
        let Some(links) = view.links() else {
            return Outcome::Skipped(NO_LINKS.to_string());
        };
        // A run whose scope did not admit the store still reports every dead
        // link, with no patch, because the store is the patch's evidence and
        // not the finding's.
        let moves = match view.claims() {
            Some(claims) => Moves::over(claims, self.index, &self.schemes, &self.shelves),
            None => Moves::default(),
        };
        Outcome::failed(
            links
                .iter()
                .filter_map(|link| finding(link, self.patch(link, &moves)))
                .collect(),
        )
    }
}

/// One finding per broken link, and nothing for a link that resolved.
fn finding(link: &Link, patch: Option<Patch>) -> Option<Finding> {
    let (message, remediation) = match &link.binding {
        Binding::Missing { path } => (
            format!(
                "`{}` names no file of this repository: nothing stands at `{path}`",
                link.destination
            ),
            format!(
                "point it at a file that exists, or restore `{path}`. A document that moved keeps \
                 its identifier, so `headwater explain` finds where it went"
            ),
        ),
        Binding::Unnormalizable { why } => (
            format!(
                "`{}` does not name a path of this repository at all: {why}",
                link.destination
            ),
            "rewrite the destination as a path relative to the document that writes it, or as an \
             absolute address with a scheme"
                .to_string(),
        ),
        _ => return None,
    };
    Some(Finding {
        rule: self::RULE,
        severity: Severity::Error,
        obligation: None,
        path: link.source_path.clone(),
        line: link.span.start.line,
        column: link.span.start.col,
        message,
        remediation,
        // See the module comment: only where the claim store proves a move.
        patch,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use headwater_doc::LinkForm;
    use headwater_yaml::{Position, Span};

    fn span(line: usize, col: usize) -> Span {
        Span {
            start: Position {
                line,
                col,
                offset: 0,
            },
            end: Position {
                line,
                col: col + 1,
                offset: 1,
            },
        }
    }

    /// The rule over an empty index, which proves no move, so every finding
    /// it gives carries no patch.
    fn bare(index: &Index) -> Paths<'_> {
        Paths {
            index,
            base: Path::new("/nonexistent-headwater-base"),
            schemes: Vec::new(),
            shelves: Vec::new(),
            sites: &[],
        }
    }

    fn link(destination: &str, binding: Binding) -> Link {
        Link {
            source_path: "docs/spec/conceptual-model.md".to_string(),
            destination: destination.to_string(),
            fragment: None,
            text: String::new(),
            names: None,
            source_id: None,
            form: LinkForm::Inline,
            span: span(30, 5),
            definition: None,
            binding,
        }
    }

    /// The finding is written at the line and column of the link, in the
    /// document that wrote it, and it names the path that is not there.
    #[test]
    fn a_missing_target_is_an_error_at_the_citing_line() {
        let found = finding(
            &link(
                "glossary-moved.md",
                Binding::Missing {
                    path: "docs/spec/glossary-moved.md".to_string(),
                },
            ),
            None,
        )
        .expect("a finding");
        assert_eq!(found.rule, self::RULE);
        assert_eq!(found.severity, Severity::Error);
        assert_eq!(found.path, "docs/spec/conceptual-model.md");
        assert_eq!(found.line, 30);
        assert_eq!(found.column, 5);
        assert!(found.message.contains("glossary-moved.md"), "{found:#?}");
        assert!(
            found.message.contains("docs/spec/glossary-moved.md"),
            "{found:#?}"
        );
        assert!(!found.fixable(), "{found:#?}");
    }

    /// A destination that will not become a repository path is a different
    /// repair, so it is a different sentence. A reader told to restore a file
    /// would look for one that was never namable.
    #[test]
    fn an_unnormalizable_destination_says_something_else() {
        let found = finding(
            &link(
                "../../../../outside.md",
                Binding::Unnormalizable {
                    why: "climbs above the repository root".to_string(),
                },
            ),
            None,
        )
        .expect("a finding");
        assert_eq!(found.severity, Severity::Error);
        assert!(
            found.message.contains("climbs above the repository root"),
            "{found:#?}"
        );
        assert!(!found.remediation.contains("restore"), "{found:#?}");
    }

    /// Every binding that resolved is nothing to this rule, the four of them
    /// enumerated rather than sampled: a link into the corpus, a link to a file
    /// outside it, a same-document fragment, and an address with a scheme.
    #[test]
    fn a_link_that_resolved_is_not_this_rule() {
        for binding in [
            Binding::Corpus {
                path: "docs/spec/glossary.md".to_string(),
                class: "typed",
                id: None,
            },
            Binding::Repository {
                path: "CLAUDE.md".to_string(),
            },
            Binding::SameDocument,
            Binding::External,
        ] {
            assert!(finding(&link("x", binding), None).is_none());
        }
    }

    /// A view that carries no links skips with the reason, rather than passing.
    /// A rule that returned `Passed` there would report a corpus it never read
    /// as clean.
    #[test]
    fn a_view_with_no_links_skips_rather_than_passes() {
        let view = CorpusView::only_links(None);
        assert!(
            matches!(bare(&Index::default()).evaluate(&view), Outcome::Skipped(why) if why == NO_LINKS)
        );
    }

    /// The whole set, and one finding per broken member of it.
    #[test]
    fn the_broken_links_of_the_view_become_the_findings() {
        let links = vec![
            link(
                "glossary-moved.md",
                Binding::Missing {
                    path: "docs/spec/glossary-moved.md".to_string(),
                },
            ),
            link("https://example.com", Binding::External),
            link(
                "../../../../outside.md",
                Binding::Unnormalizable {
                    why: "climbs above the repository root".to_string(),
                },
            ),
        ];
        let view = CorpusView::only_links(Some(&links));
        let Outcome::Failed(found) = bare(&Index::default()).evaluate(&view) else {
            panic!("two broken links are two findings");
        };
        assert_eq!(found.len(), 2, "{found:#?}");
    }

    /// A corpus whose links all resolve passes, which is what lets this rule be
    /// an error at all.
    #[test]
    fn a_corpus_with_no_broken_link_passes() {
        let links = vec![link("https://example.com", Binding::External)];
        let view = CorpusView::only_links(Some(&links));
        assert!(matches!(
            bare(&Index::default()).evaluate(&view),
            Outcome::Passed
        ));
    }

    fn typed(path: &str, id: &str) -> headwater_graph::index::PathEntry {
        headwater_graph::index::PathEntry {
            path: path.to_string(),
            class: "typed",
            id: Some(id.to_string()),
            kind: Some("decision".to_string()),
            counts: true,
        }
    }

    fn untyped(path: &str) -> headwater_graph::index::PathEntry {
        headwater_graph::index::PathEntry {
            path: path.to_string(),
            class: "untyped",
            id: None,
            kind: None,
            counts: false,
        }
    }

    fn claims(pairs: &[(&str, &str)]) -> crate::claim::Claims {
        crate::claim::Claims::of(
            pairs
                .iter()
                .map(|(id, claimant)| crate::claim::Claim {
                    scheme: "decision_id".to_string(),
                    id: id.to_string(),
                    claimant: claimant.to_string(),
                    special: false,
                })
                .collect(),
        )
    }

    /// The patch [`Paths::patch`] offers for one dead inline link of
    /// `source`, over this index, store and base.
    fn patched(
        index: &Index,
        store: &crate::claim::Claims,
        base: &Path,
        source: &str,
        destination: &str,
    ) -> Option<String> {
        let paths = Paths {
            index,
            base,
            schemes: vec![("decision".to_string(), "decision_id".to_string())],
            shelves: Vec::new(),
            sites: &[],
        };
        let moves = Moves::over(store, index, &paths.schemes, &paths.shelves);
        let mut dead = link(
            destination,
            Binding::Missing {
                path: "unused".to_string(),
            },
        );
        dead.source_path = source.to_string();
        match paths.patch(&dead, &moves)? {
            Patch::Destination { to, .. } => Some(to),
            other => panic!("not a destination: {other:?}"),
        }
    }

    /// A scratch base that removes itself, so a failed test leaves no tree
    /// behind (#2164). One label per test, so parallel tests never share one.
    struct Scratch(std::path::PathBuf);

    impl std::ops::Deref for Scratch {
        type Target = Path;
        fn deref(&self) -> &Path {
            &self.0
        }
    }

    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn scratch(label: &str) -> Scratch {
        let at = std::env::temp_dir().join(format!(
            "headwater-link-path-{}-{label}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&at);
        std::fs::create_dir_all(&at).expect("the scratch base");
        Scratch(at)
    }

    /// The self-check. A destination the store proves moved is rewritten
    /// only where the new destination binds to the target. Here the decoded
    /// reading reaches the moved record, and a file whose name is the
    /// escape itself stands at the written reading of the new destination,
    /// so the rewrite would reach that file, and no patch is offered (#2383).
    #[test]
    fn a_rewrite_that_binds_to_another_file_is_not_offered() {
        let index = Index {
            paths: vec![
                typed("docs/d/old/a b.md", "D-1"),
                typed("docs/d/c.md", "D-3"),
            ],
            ..Index::default()
        };
        let store = claims(&[("D-1", "docs/d/a b.md"), ("D-3", "docs/d/c.md")]);
        let base = scratch("self-check");
        assert_eq!(
            patched(&index, &store, &base, "docs/d/c.md", "a%20b.md").as_deref(),
            Some("old/a%20b.md"),
            "with nothing in the way the rewrite is offered"
        );
        std::fs::create_dir_all(base.join("docs/d/old")).expect("the directory");
        std::fs::write(base.join("docs/d/old/a%20b.md"), "x").expect("the shadow");
        assert_eq!(
            patched(&index, &store, &base, "docs/d/c.md", "a%20b.md"),
            None,
            "a file at the written reading takes the new destination"
        );
    }

    /// A record moved into a directory whose name needs an escape still gets
    /// its link, so the claim never moves past a link it leaves dead. The
    /// space is percent-encoded, and the self-check reads it back decoded.
    #[test]
    fn a_move_into_a_directory_with_a_space_is_patched_encoded() {
        let index = Index {
            paths: vec![
                typed("docs/d/my dir/x.md", "D-1"),
                typed("docs/d/c.md", "D-3"),
            ],
            ..Index::default()
        };
        let store = claims(&[("D-1", "docs/d/x.md"), ("D-3", "docs/d/c.md")]);
        let base = scratch("space");
        assert_eq!(
            patched(&index, &store, &base, "docs/d/c.md", "x.md").as_deref(),
            Some("my%20dir/x.md")
        );
    }

    /// Two readings that give two files give no patch. The citing record
    /// moved, so `x.md` read from where it stood reaches a file that stands
    /// there, and read from where it stands now reaches a record the store
    /// proves moved. Either could be what the author meant.
    #[test]
    fn two_readings_that_give_two_targets_give_no_patch() {
        let base = scratch("two-readings");
        let store = claims(&[("D-1", "docs/d/old/x.md"), ("D-3", "docs/d/c.md")]);
        let both = Index {
            paths: vec![
                typed("docs/d/old/sub/x.md", "D-1"),
                typed("docs/d/old/c.md", "D-3"),
                untyped("docs/d/x.md"),
            ],
            ..Index::default()
        };
        assert_eq!(
            patched(&both, &store, &base, "docs/d/old/c.md", "x.md"),
            None
        );
        let one = Index {
            paths: vec![
                typed("docs/d/old/sub/x.md", "D-1"),
                typed("docs/d/old/c.md", "D-3"),
            ],
            ..Index::default()
        };
        assert_eq!(
            patched(&one, &store, &base, "docs/d/old/c.md", "x.md").as_deref(),
            Some("sub/x.md")
        );
    }

    /// A link in a generated file is the emitter's to write, so it carries no
    /// patch however the store proves the move.
    #[test]
    fn a_link_in_a_generated_file_carries_no_patch() {
        let base = scratch("generated");
        let store = claims(&[("D-1", "docs/d/x.md")]);
        let mut generated = untyped("docs/d/index.md");
        generated.class = "generated";
        let index = Index {
            paths: vec![typed("docs/d/old/x.md", "D-1"), generated],
            ..Index::default()
        };
        assert_eq!(
            patched(&index, &store, &base, "docs/d/index.md", "x.md"),
            None
        );
        let index = Index {
            paths: vec![typed("docs/d/old/x.md", "D-1"), untyped("docs/d/index.md")],
            ..Index::default()
        };
        assert_eq!(
            patched(&index, &store, &base, "docs/d/index.md", "x.md").as_deref(),
            Some("old/x.md")
        );
    }

    /// The links [`Paths::unpatched`] names, by destination and claims. Each
    /// rests on a move and gets no patch, for its own reason, and a dead link
    /// that rests on no move is not among them.
    #[test]
    fn a_dead_link_with_no_patch_names_the_claims_it_rests_on() {
        let base = scratch("unpatched");
        let store = claims(&[
            ("D-1", "docs/d/old/x.md"),
            ("D-3", "docs/d/a/b/c.md"),
            ("D-4", "docs/d/four.md"),
        ]);
        let index = Index {
            paths: vec![
                typed("docs/d/old/sub/x.md", "D-1"),
                typed("docs/d/old/c.md", "D-3"),
                typed("docs/d/four.md", "D-4"),
                untyped("docs/d/a/b/x.md"),
                untyped("README.md"),
            ],
            ..Index::default()
        };
        let paths = Paths {
            schemes: vec![("decision".to_string(), "decision_id".to_string())],
            base: &base,
            ..bare(&index)
        };
        let at = |source: &str, destination: &str, line: usize, broken: Binding| {
            let mut dead = link(destination, broken);
            dead.source_path = source.to_string();
            dead.span = span(line, 5);
            dead
        };
        let missing = || Binding::Missing {
            path: "unused".to_string(),
        };
        let links = vec![
            // Two targets: one through each move.
            at("docs/d/old/c.md", "x.md", 1, missing()),
            // The citing record moved up, so the destination climbs out.
            at(
                "docs/d/old/c.md",
                "../../../../README.md",
                2,
                Binding::Unnormalizable {
                    why: "climbs above the repository root".to_string(),
                },
            ),
            // A query, from a record that did not move.
            at("docs/d/four.md", "old/x.md?plain=1", 3, missing()),
            // No reading of it reaches a move.
            at("docs/d/four.md", "gone.md", 4, missing()),
            // It gets a patch, so the patch carries its claims.
            at("docs/d/four.md", "old/x.md", 5, missing()),
            // The report does not carry it.
            at("docs/d/four.md", "old/x.md?plain=2", 6, missing()),
        ];
        let moves = Moves::over(&store, &index, &paths.schemes, &paths.shelves);
        let mut findings: Vec<Finding> = links
            .iter()
            .filter(|link| link.span.start.line != 6)
            .filter_map(|link| finding(link, paths.patch(link, &moves)))
            .collect();
        // A finding of another rule at the place of the patched link.
        findings.push(Finding {
            rule: "link.identifier.mismatch",
            patch: None,
            ..findings
                .iter()
                .find(|finding| finding.line == 5)
                .expect("the patched link has a finding")
                .clone()
        });
        let claim = |id: &str| format!(".headwater/ids/decision_id/{id}");
        let found: Vec<(usize, Vec<String>)> = paths
            .unpatched(&links, &store, &findings)
            .into_iter()
            .map(|link| (link.line, link.claims))
            .collect();
        assert_eq!(
            found,
            vec![
                (1, vec![claim("D-1"), claim("D-3")]),
                (2, vec![claim("D-3")]),
                (3, vec![claim("D-1")]),
            ]
        );
    }

    /// A citing record that moved on its own shelf reads the index of the
    /// other moved shelf from where it stood, and the patch rests on its own
    /// claim beside the claims of that shelf.
    #[test]
    fn a_moved_record_follows_the_index_of_a_moved_shelf() {
        let base = scratch("moved-index");
        let mut readme = untyped("docs/adr/README.md");
        readme.class = "generated";
        let index = Index {
            paths: vec![
                typed("docs/adr/x.md", "D-1"),
                typed("docs/r/deep/c.md", "D-3"),
                readme,
            ],
            ..Index::default()
        };
        let shelf = |path: &str| Shelf {
            name: path.to_string(),
            title: None,
            path: headwater_census::shelves::ShelfPath::one(path),
            layout: None,
            overridable: Vec::new(),
            comment: None,
            body: headwater_census::shelves::ShelfBody::Homogeneous {
                kind: "decision".to_string(),
            },
            span: Span::default(),
        };
        let paths = Paths {
            schemes: vec![("decision".to_string(), "decision_id".to_string())],
            shelves: vec![shelf("docs/adr/**"), shelf("docs/r/**")],
            base: &base,
            ..bare(&index)
        };
        let store = claims(&[("D-1", "docs/decisions/x.md"), ("D-3", "docs/r/c.md")]);
        let moves = Moves::over(&store, &index, &paths.schemes, &paths.shelves);
        let mut dead = link(
            "../decisions/README.md",
            Binding::Missing {
                path: "unused".to_string(),
            },
        );
        dead.source_path = "docs/r/deep/c.md".to_string();
        let Some(Patch::Destination { to, claims, .. }) = paths.patch(&dead, &moves) else {
            panic!("the store proves the index moved");
        };
        assert_eq!(to, "../../adr/README.md");
        assert_eq!(
            claims,
            vec![
                ".headwater/ids/decision_id/D-1".to_string(),
                ".headwater/ids/decision_id/D-3".to_string(),
            ]
        );
    }
}
