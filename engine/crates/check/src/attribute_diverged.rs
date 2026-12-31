// SPDX-License-Identifier: Apache-2.0
//! A Graph-origin check, generated from a source-owned attribute on a relation
//! that declares an inverse.
//!
//! [The taxonomy model](../../../../docs/spec/taxonomy-model.md#instance-attributes-and-which-end-owns-each-one)
//! gives the value of a source-owned attribute on such a relation to the
//! source end, the document that writes the relation's own name. The inverse
//! half on the target mirrors it. So a back-link whose value differs from the
//! value its source writes states something its source does not, and this
//! rule reports it (#1721). A value on one half and none on the other is a
//! difference too.
//!
//! The case that motivates the rule is `overrides`. One losing decision can
//! carry several winners, and each winner's `scope` names the part of the
//! loser it displaces. A back-link with the wrong `scope` tells the reader of
//! the loser that a part is overridden that nobody ruled on.
//!
//! Nothing below names a relation. The instance set is every relation that
//! declares an `inverse` and at least one attribute with `owner: source`, and
//! that is not symmetric. A symmetric relation is its own inverse, and the
//! taxonomy model gives a source-owned attribute on it one value per
//! direction, so its two halves may differ and this rule never reads them.
//!
//! # Where the finding reports, and what the fix writes
//!
//! On the back-link, at the line of its entry, because that is the half that
//! is wrong. The patch replaces that entry in place
//! (`headwater_scaffold::write::splice` replaces an entry that names the same
//! target) with the source's value of each source-owned attribute, and it
//! keeps every other scalar attribute the back-link carries. The fix is
//! mechanical and total: the value is derivable from the source with no
//! judgment, which is the bar
//! [the check layer](../../../../docs/spec/check-layer.md#fixability) sets.
//!
//! The entry names the source by its `id`, so a source with a blank one gets no
//! patch. A back-link reaches such a source by a former identifier, and the
//! remediation tells the author to give the source its `id` first (#2849).
//!
//! A pair with one half is `relation.reciprocity.missing`'s, and its patch
//! writes the missing half with the value already, so this rule reads only a
//! pair with both halves.

use crate::finding::{at, Finding, Severity};
use crate::instance::Outcome;
use crate::scope::{EdgeCheck, EdgeView};
use headwater_graph::declarations::Relation;
use headwater_graph::{Declarations, Edge, Reciprocal};

pub const RULE: &str = "relation.attribute.diverged";

/// A pair of a relation that the declarations no longer hold. Unreachable,
/// because the generation step took the relation from those declarations, and
/// recorded rather than panicked on.
const NO_RELATION: &str = "no declaration holds the relation this pair declares";

/// The check, generated from the relation declarations.
pub struct AttributeDiverged<'a> {
    /// The relations that declare an inverse and a source-owned attribute,
    /// and are not symmetric. See the module comment.
    mirrored: Vec<&'a Relation>,
}

impl<'a> AttributeDiverged<'a> {
    pub fn over(declarations: &'a Declarations) -> Self {
        AttributeDiverged {
            mirrored: declarations
                .relations
                .iter()
                .filter(|relation| {
                    relation.inverse.is_some()
                        && relation.reciprocal != Reciprocal::Symmetric
                        && !relation.source_owned.is_empty()
                })
                .collect(),
        }
    }
}

impl EdgeCheck for AttributeDiverged<'_> {
    const RULE: &'static str = self::RULE;
    /// See [`crate::scope::EdgeCheck::VERSION`].
    /// 2: a pair whose source has a blank `id` carries no patch (#2849).
    /// 3: a null `id` is a blank one, where the patch wrote `~` or `null` as
    /// the target (#2862).
    ///
    /// Raise the rule version when a rule's behavior changes.
    const VERSION: u32 = 3;

    fn instantiates(&self, relation: &str) -> bool {
        self.mirrored.iter().any(|known| known.name == relation)
    }

    fn evaluate(&self, view: &EdgeView<'_>) -> Outcome {
        let (Some(source), Some(back)) = (view.declared_half(), view.inverse_half()) else {
            return Outcome::Passed;
        };
        let Some(relation) = self
            .mirrored
            .iter()
            .find(|known| known.name == source.declared)
        else {
            return Outcome::Skipped(NO_RELATION.to_string());
        };

        let diverged: Vec<&String> = relation
            .source_owned
            .iter()
            .filter(|name| source.attribute(name) != back.attribute(name))
            .collect();
        let Some(first) = diverged.first() else {
            return Outcome::Passed;
        };

        // The entry names the source, and a blank `id` names nothing.
        let blank = source.source.id.trim().is_empty();
        let values = diverged
            .iter()
            .map(|name| shown(name, source.attribute(name)))
            .collect::<Vec<_>>()
            .join(" and ");
        let remediation = if blank {
            format!(
                "give {} its `id` first, because `{}` in {} has to name it, and then write {values} on that entry",
                source.source.path, back.name, back.source.path,
            )
        } else {
            format!(
                "write {values} on the entry `{}: {}`, as `{}` does on `{}: {}`",
                back.name,
                back.raw_target,
                source.source.name(),
                source.name,
                source.raw_target,
            )
        };

        let (line, column) = at(Some(back.span));
        Outcome::failed_with(Finding {
            rule: self::RULE,
            severity: Severity::Error,
            obligation: None,
            path: back.source.path.clone(),
            line,
            column,
            message: format!(
                "`{}: {}` carries {}, and its source `{}` writes {}, so the back-link states a value its source does not",
                back.name,
                back.raw_target,
                shown(first, back.attribute(first)),
                source.source.name(),
                shown(first, source.attribute(first)),
            ),
            remediation,
            patch: (!blank).then(|| crate::Patch::Half {
                path: back.source.path.clone(),
                relation: back.name.clone(),
                id: source.source.id.clone(),
                members: None,
                attributes: restated(relation, source, back),
            }),
        })
    }
}

/// An attribute and its value as a reader sees it, or its absence.
fn shown(name: &str, value: Option<&str>) -> String {
    match value {
        Some(value) => format!("`{name}: {value:?}`"),
        None => format!("no `{name}`"),
    }
}

/// The attributes the back-link holds once the fix replaces it: the source's
/// value of each source-owned attribute, then every other scalar attribute the
/// back-link already carries, in its own order. The splice replaces the whole
/// entry, so an attribute left out here is an attribute the fix deletes.
fn restated(relation: &Relation, source: &Edge, back: &Edge) -> Vec<(String, String)> {
    let mut attributes = crate::reciprocity::mirrored(relation, source);
    attributes.extend(back.attributes.iter().filter_map(|entry| {
        let name = &entry.key.value;
        if relation.source_owned.contains(name) {
            return None;
        }
        entry
            .value
            .value
            .as_scalar()
            .map(|scalar| (name.clone(), scalar.text.clone()))
    }));
    attributes
}
