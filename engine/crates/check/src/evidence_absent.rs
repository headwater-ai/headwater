// SPDX-License-Identifier: Apache-2.0
//! A Graph-origin check: a document that claims `evidence_basis: evidenced`
//! has at least one resolving edge of the evidence family at the end that
//! makes the claim.
//!
//! # The gap this closes
//!
//! [Authoring and lifecycle](../../../../docs/spec/authoring-and-lifecycle.md#evidence-has-three-honest-states-not-two)
//! states what `evidenced` requires: a resolving edge of the evidence family.
//! [`crate::basis`] reads the edge a document has, and reports one whose
//! target nobody read. No rule read the edge a document does not have, so a
//! document that claimed `evidenced` and pointed at nothing passed every check
//! ([#2376](https://github.com/headwater-ai/headwater/issues/2376)).
//!
//! # Why the grain is a neighbourhood
//!
//! The defect is an edge nobody declared, so there is no edge instance to
//! hold it. The unit is the document that owes the edge, and the input is
//! that document and the edges one relation away from it, which is
//! [`crate::participation`]'s reason for the same grain.
//!
//! # Which end makes the claim
//!
//! The family is the meta-schema's, and which relations belong to it is the
//! taxonomy's. Which end of a relation is the evidence is the relation's own
//! declaration, `evidence_at`, as [`crate::basis`] reads it. The other end is
//! the claimant. So an edge supports a document only when the document sits at
//! the claimant end: an obligation that an evaluation `discharges` is
//! supported, and the evaluation is not. A specification that cites an
//! evaluation does not support the evaluation either. Either half may be the
//! one that is written, because the graph resolves both to one relation and
//! one direction. No relation name is written here.
//!
//! # What counts, and what does not
//!
//! - An edge onto a document counts, whatever the target's warrant.
//!   [`crate::basis`] reports an `asserted` target, and one defect gets one
//!   finding.
//! - An edge onto a bound anchor counts.
//! - An edge whose target is unbound does not count. It is a dead pointer,
//!   and `relation.target.unresolved` reports it as well.
//! - An edge whose target the source withheld under a declared export filter
//!   is never a defect. Where it is the only edge that could satisfy the
//!   claim, the instance skips with a reason rather than passing or failing.
//! - A link in the prose is not an edge, and is not read.
//!
//! # Where the rule makes no instance
//!
//! A kind that no evidence relation admits at its claimant end cannot owe an
//! evidence edge, so it gets no instance. A taxonomy that declares no evidence
//! relation therefore gets no instance at all, and a corpus without the
//! evidence bundle meets no new finding.
//!
//! # A warning, and no fix
//!
//! The rule stands on neither ground of
//! [HW-DR-0142](../../../../docs/decisions/0142-an-error-stands-on-a-mechanical-remedy-or-on-a-value-the-declaration-requires-or-admits.md).
//! The author picks among three repairs: declare the edge, write
//! `reconstructed` and its sources, or write `unevidenced`. And `evidenced` is
//! an admitted value, so the question is whether the claim is true, which a
//! rule that reads edges and never prose cannot answer. An adopter that wants
//! a gate sets the control to `posture: blocking`.

use crate::basis::{CLAIMED, FAMILY};
use crate::finding::{at, Finding, Severity};
use crate::instance::Outcome;
use crate::scope::{End, NeighbourhoodCheck, NeighbourhoodView};
use crate::shape::Shape;
use headwater_doc::{EVIDENCE_BASIS, PROVENANCE};
use headwater_graph::declarations::Relation;
use headwater_graph::Declarations;

pub const RULE: &str = "warrant.evidence.absent";

/// The skip reason where a withheld edge is the only one that could satisfy
/// the claim. It names no identifier of this repository, because an adopter's
/// report carries it too.
const WITHHELD: &str = "the only evidence edge at the end that makes the claim has a target the \
                        source withheld under a declared export filter, and a withheld target is \
                        never a defect";

/// The check. It carries the relations of the evidence family, which the
/// taxonomy declares and this rule does not name one by one.
pub struct EvidenceAbsent<'a> {
    evidential: Vec<&'a Relation>,
    shape: &'a Shape,
}

/// The end of a relation of the evidence family that makes the claim: the
/// end that is not the evidence.
fn claimant(relation: &Relation) -> End {
    match relation.evidence_at_source() {
        true => End::Target,
        false => End::Source,
    }
}

impl<'a> EvidenceAbsent<'a> {
    pub fn over(shape: &'a Shape, declarations: &'a Declarations) -> Self {
        EvidenceAbsent {
            evidential: declarations
                .relations
                .iter()
                .filter(|relation| relation.family.as_deref() == Some(FAMILY))
                .collect(),
            shape,
        }
    }

    /// Every relation of the family that admits this kind at its claimant
    /// end, by the kinds the relation names and the kinds they descend from.
    fn admitting(&self, kind: &str) -> Vec<&'a Relation> {
        self.evidential
            .iter()
            .copied()
            .filter(|relation| {
                let ends = match claimant(relation) {
                    End::Source => &relation.from,
                    End::Target => &relation.to,
                };
                ends.iter()
                    .any(|named| self.shape.descends_from(kind, named))
            })
            .collect()
    }

    /// Whether an edge of this relation type, with the center at this end,
    /// supports the center's claim.
    fn supports(&self, relation: &str, end: End) -> bool {
        self.evidential
            .iter()
            .any(|known| known.name == relation && claimant(known) == end)
    }
}

/// A relation as the claimant writes it: under its own name where the
/// claimant is the source, and under the inverse name where the claimant is
/// the target and the relation declares one.
fn written(relation: &Relation) -> String {
    match (claimant(relation), &relation.inverse) {
        (End::Source, _) => format!("`{}`", relation.name),
        (End::Target, Some(inverse)) => format!("`{inverse}`"),
        (End::Target, None) => format!("`{}` declared by the evidence", relation.name),
    }
}

impl NeighbourhoodCheck for EvidenceAbsent<'_> {
    const RULE: &'static str = self::RULE;
    /// The first edition. See [`crate::scope::NeighbourhoodCheck::VERSION`].
    ///
    /// Raise the rule version when a rule's behavior changes.
    const VERSION: u32 = 1;

    fn instantiates(&self, kind: &str) -> bool {
        !self.admitting(kind).is_empty()
    }

    fn evaluate(&self, view: &NeighbourhoodView<'_>) -> Outcome {
        // The claim, read through the one reader of the provenance block.
        // Every other value, and no value, owes no evidence edge.
        if headwater_doc::evidence_basis(view.facets()) != Some(CLAIMED) {
            return Outcome::Passed;
        }
        if view
            .neighbours()
            .iter()
            .any(|neighbour| self.supports(neighbour.relation, neighbour.end))
        {
            return Outcome::Passed;
        }
        if view
            .withheld()
            .iter()
            .any(|edge| self.supports(edge.relation, edge.end))
        {
            return Outcome::Skipped(WITHHELD.to_string());
        }

        let path = view.path();
        let span = view
            .facets()
            .get(PROVENANCE)
            .and_then(|block| block.value.as_map())
            .and_then(|members| members.entry(EVIDENCE_BASIS))
            .map(|entry| entry.key.span);
        let (line, column) = at(span);
        let names = self
            .admitting(view.kind())
            .into_iter()
            .map(written)
            .collect::<Vec<_>>()
            .join(", ");
        Outcome::failed_with(Finding {
            rule: self::RULE,
            severity: Severity::Warn,
            obligation: None,
            path: path.to_string(),
            line,
            column,
            message: format!(
                "this `{}` claims `{EVIDENCE_BASIS}: {CLAIMED}`, and no resolving edge of the \
                 evidence family reaches it at the end that makes the claim; its kind may \
                 declare {names}",
                view.kind()
            ),
            remediation: format!(
                "declare one of {names} in {path} to the evidence the claim rests on, or write \
                 `evidence_basis: reconstructed` with `reconstructed_from` naming its sources, or \
                 write `evidence_basis: unevidenced`"
            ),
            patch: None,
        })
    }
}
