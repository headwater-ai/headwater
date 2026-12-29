// SPDX-License-Identifier: Apache-2.0
//! A Shape-origin check, generated from the shelves that bind a facet.
//!
//! A shelf path can bind a facet to one of its segments:
//! `docs/contexts/{context}/contracts/**` says that the folder under
//! `contexts/` is the value of `context` for every document below it
//! ([`headwater_meta::pattern`] states the form).
//! [HW-DR-0139](../../../../docs/decisions/0139-a-bound-facet-takes-its-value-from-its-folder.md)
//! decides what the binding asks of a document, and it reverses the ruling on
//! #2101 that this rule enforced before. The folder supplies the value. A
//! document that states none is complete, because the census fills the
//! folder's value in, and every reader (`check`, `query`, `explain`,
//! `generate` and the JSON export) reads the filled value through
//! [`headwater_census::census::Row::facets`]. So no reader gets a different
//! answer from `check`, which was the reason #2101 gave for asking the author
//! to state the value.
//!
//! What is left for this rule is a stated value that differs from the folder:
//!
//! - On a strict binding, which is every binding a shelf does not name in
//!   `overridable`, a differing value is an error. Two truths disagree, and
//!   the folder is the one the reader sees first.
//! - On a binding the shelf names in `overridable`, the stated value is the
//!   resolved value, and there is no finding.
//!
//! A stated value that equals the folder is a restatement, and it is
//! [`crate::placement`]'s, which reports what placement already states.
//!
//! # The corpus root is a second place
//!
//! A facet can take its value from the corpus root of the document
//! ([HW-DR-0207](../../../../docs/decisions/0207-a-root-shelf-path-stands-for-each-corpus-root.md)).
//! A stated value that is not the identifier of that root is the same
//! disagreement, so this rule reports it. No shelf names such a facet
//! `overridable`, because no shelf binds it.
//!
//! # What instantiates
//!
//! Only the kinds that a bound shelf can carry, so a taxonomy that binds no
//! facet gets no instance at all, and this repository is one. A document of
//! such a kind on a shelf that binds nothing is skipped with a reason, as
//! [`crate::placement`] skips its heterogeneous half. A facet that takes its
//! value from the corpus root reaches every shelf, so every kind that a shelf
//! carries instantiates.
//!
//! # Which shelf
//!
//! The shelf comes from [`headwater_census::resolve::shelf_for`] over the path,
//! not from [`DocumentView::placed_on`]. That one answers only for a
//! homogeneous shelf, and a heterogeneous shelf can bind a facet too.
//!
//! # What it reads
//!
//! [`DocumentView::facets`], the front matter as stated, and never
//! [`DocumentView::resolved`]: a value the folder supplied always agrees with
//! the folder, and this rule is about what the file says.
//!
//! # No patch
//!
//! A disagreement has two remedies, moving the file or removing the value, and
//! which one is right is a judgment. So the finding names both and writes
//! neither.

use crate::finding::{at, Finding, Severity};
use crate::instance::Outcome;
use crate::scope::{DocumentCheck, DocumentView};
use headwater_census::resolve::{shelf_for, states, ShelfMatch};
use headwater_census::shelves::{CorpusRoot, ShelfBody, Taxonomy};
use std::collections::BTreeSet;

pub const RULE: &str = "shelf.bound_facet.disagrees";

const UNBOUND: &str =
    "the document is on a shelf that binds no facet, so its folder states no value";

const UNROOTED: &str =
    "the document is under no corpus root and on a shelf that binds no facet, so its place \
     states no value";

const OFF_SHELF: &str = "no one shelf claims the document's path, so no folder states a value";

/// The check, generated from the shelf declarations.
pub struct BoundFacet {
    /// Every shelf of the taxonomy, bound or not, because the shelf that wins
    /// a path can be one that binds nothing.
    shelves: Taxonomy,
    /// Every kind that a shelf which binds a facet can carry, and every kind on
    /// a shelf where a facet takes its value from the corpus root. The
    /// instances.
    kinds: BTreeSet<String>,
}

impl BoundFacet {
    /// The generation step, in full.
    pub fn over(taxonomy: &Taxonomy) -> Self {
        let mut kinds = BTreeSet::new();
        for shelf in &taxonomy.shelves {
            if shelf.path.binds().is_empty() && taxonomy.root_facets.is_empty() {
                continue;
            }
            match &shelf.body {
                ShelfBody::Homogeneous { kind } => {
                    kinds.insert(kind.clone());
                }
                ShelfBody::Heterogeneous { kinds: carried, .. } => {
                    kinds.extend(carried.iter().cloned());
                }
            }
        }
        BoundFacet {
            shelves: Taxonomy {
                shelves: taxonomy.shelves.clone(),
                kinds: Vec::new(),
                root_facets: taxonomy.root_facets.clone(),
            },
            kinds,
        }
    }
}

impl DocumentCheck for BoundFacet {
    const RULE: &'static str = self::RULE;
    /// Which edition of this rule reached a verdict ([`crate::cache`]).
    ///
    /// Raise the rule version when a rule's behavior changes.
    /// Version 2 is HW-DR-0139: an absent value is no finding, and a value
    /// that differs on an `overridable` binding is the resolved value.
    /// Version 3 reads the corpus root as a second place that gives a value
    /// (HW-DR-0207).
    const VERSION: u32 = 3;

    fn instantiates(&self, kind: &str) -> bool {
        self.kinds.contains(kind)
    }

    fn evaluate(&self, view: &DocumentView<'_>) -> Outcome {
        let ShelfMatch::Matched { shelf, .. } = shelf_for(view.path(), &self.shelves) else {
            return Outcome::Skipped(OFF_SHELF.to_string());
        };
        let bindings = shelf.path.bindings(view.path()).unwrap_or_default();
        let roots = &self.shelves.root_facets;
        let given: Vec<_> = roots
            .iter()
            .filter_map(|facet| Some((facet.name.as_str(), facet.root_of(view.path())?)))
            .collect();
        if bindings.is_empty() && given.is_empty() {
            let why = if roots.is_empty() { UNBOUND } else { UNROOTED };
            return Outcome::Skipped(why.to_string());
        }
        let name = &shelf.name;
        let mut findings = Vec::new();
        for (facet, root) in given {
            let Some(entry) = view.facets().entry(facet) else {
                continue;
            };
            if states(&entry.value.value, &root.id) {
                continue;
            }
            // Another identifier names a root to move the document to, and any
            // other value names none.
            let other = entry.value.value.as_scalar().and_then(|scalar| {
                let named = |other: &&CorpusRoot| states(&entry.value.value, &other.id);
                let roots = roots.iter().find(|declared| declared.name == facet)?;
                let other = roots.roots.iter().find(named)?;
                Some(format!(
                    ", or move the document under `{}`, the corpus root `{}`",
                    other.path, scalar.text
                ))
            });
            let (line, column) = at(Some(entry.key.span));
            findings.push(Finding {
                rule: self::RULE,
                severity: Severity::Error,
                obligation: None,
                path: view.path().to_string(),
                line,
                column,
                message: format!(
                    "the corpus root `{}` gives `{facet}: {}`, and this document declares {}",
                    root.path,
                    root.id,
                    declared(facet, &entry.value.value)
                ),
                remediation: format!(
                    "remove `{facet}` from the front matter of {}, so the corpus root supplies \
                     `{}`{}",
                    view.path(),
                    root.id,
                    other.unwrap_or_default()
                ),
                patch: None,
            });
        }
        for (facet, folder) in &bindings {
            // An overridable binding takes the stated value, so no stated
            // value disagrees with it.
            if shelf.overridable.contains(facet) {
                continue;
            }
            // An absent value is no finding: the folder supplies it
            // (HW-DR-0139).
            let Some(entry) = view.facets().entry(facet) else {
                continue;
            };
            let value = entry.value.value.as_scalar();
            if value.map(|scalar| scalar.text.as_str()) == Some(folder.as_str()) {
                continue;
            }
            // A folder name is a scalar. A null, a sequence or a
            // mapping names no folder to move the document under, so
            // the one remedy is the value the folder gives.
            let elsewhere = match value {
                Some(scalar) if !headwater_yaml::core_schema::as_null(scalar) => format!(
                    ", or move the document under the folder for `{}`",
                    scalar.text
                ),
                _ => String::new(),
            };
            let stated = declared(facet, &entry.value.value);
            let (line, column) = at(Some(entry.key.span));
            findings.push(Finding {
                rule: self::RULE,
                severity: Severity::Error,
                obligation: None,
                path: view.path().to_string(),
                line,
                column,
                message: format!(
                    "`{name}` binds `{facet}` to the folder `{folder}`, \
                     and this document declares {stated}"
                ),
                remediation: format!(
                    "remove `{facet}` from the front matter of {}, \
                     so the folder supplies `{folder}`{elsewhere}",
                    view.path()
                ),
                patch: None,
            });
        }
        Outcome::failed(findings)
    }
}

/// How a finding names the value that a document declares for `facet`.
fn declared(facet: &str, value: &headwater_yaml::Value) -> String {
    match value.as_scalar() {
        Some(scalar) if headwater_yaml::core_schema::as_null(scalar) => {
            format!("a null `{facet}`")
        }
        Some(scalar) => format!("`{facet}: {}`", scalar.text),
        None => format!("`{facet}` as {}", value.kind_name()),
    }
}
