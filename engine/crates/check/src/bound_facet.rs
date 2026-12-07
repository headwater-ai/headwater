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
//! # What instantiates
//!
//! Only the kinds that a bound shelf can carry, so a taxonomy that binds no
//! facet gets no instance at all, and this repository is one. A document of
//! such a kind on a shelf that binds nothing is skipped with a reason, as
//! [`crate::placement`] skips its heterogeneous half.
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
use headwater_census::resolve::{shelf_for, ShelfMatch};
use headwater_census::shelves::{ShelfBody, Taxonomy};
use std::collections::BTreeSet;

pub const RULE: &str = "shelf.bound_facet.disagrees";

const UNBOUND: &str =
    "the document is on a shelf that binds no facet, so its folder states no value";

const OFF_SHELF: &str = "no one shelf claims the document's path, so no folder states a value";

/// The check, generated from the shelf declarations.
pub struct BoundFacet {
    /// Every shelf of the taxonomy, bound or not, because the shelf that wins
    /// a path can be one that binds nothing.
    shelves: Taxonomy,
    /// Every kind a bound shelf can carry. The instances.
    kinds: BTreeSet<String>,
}

impl BoundFacet {
    /// The generation step, in full.
    pub fn over(taxonomy: &Taxonomy) -> Self {
        let mut kinds = BTreeSet::new();
        for shelf in &taxonomy.shelves {
            if shelf.pattern.bound().is_empty() {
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
    const VERSION: u32 = 2;

    fn instantiates(&self, kind: &str) -> bool {
        self.kinds.contains(kind)
    }

    fn evaluate(&self, view: &DocumentView<'_>) -> Outcome {
        let ShelfMatch::Matched { shelf, .. } = shelf_for(view.path(), &self.shelves) else {
            return Outcome::Skipped(OFF_SHELF.to_string());
        };
        let bindings = shelf.pattern.bindings(view.path()).unwrap_or_default();
        if bindings.is_empty() {
            return Outcome::Skipped(UNBOUND.to_string());
        }
        let name = &shelf.name;
        let mut findings = Vec::new();
        for (facet, folder) in &bindings {
            // An overridable binding takes the stated value, so no stated
            // value disagrees with it.
            if shelf.overridable.contains(facet) {
                continue;
            }
            match view.facets().entry(facet) {
                Some(entry) => {
                    let value = entry.value.value.as_scalar();
                    if value.map(|scalar| scalar.text.as_str()) == Some(folder.as_str()) {
                        continue;
                    }
                    // A folder name is a scalar. A null, a sequence or a
                    // mapping names no folder to move the document under, so
                    // the one remedy is the value the folder gives.
                    let (stated, elsewhere) = match value {
                        Some(scalar) if headwater_yaml::core_schema::as_null(scalar) => {
                            (format!("a null `{facet}`"), String::new())
                        }
                        Some(scalar) => (
                            format!("`{facet}: {}`", scalar.text),
                            format!(
                                ", or move the document under the folder for `{}`",
                                scalar.text
                            ),
                        ),
                        None => (
                            format!("`{facet}` as {}", entry.value.value.kind_name()),
                            String::new(),
                        ),
                    };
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
                // The folder supplies the value (HW-DR-0139).
                None => {}
            }
        }
        Outcome::failed(findings)
    }
}
