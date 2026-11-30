// SPDX-License-Identifier: Apache-2.0
//! A Graph-origin check: an instance of a relation whose declared
//! `invalid_when` condition holds at both ends.
//!
//! # The gap this closes
//!
//! [The taxonomy model](../../../../docs/spec/taxonomy-model.md) declares
//! `invalid_when: {both: {status: current}}` on `conflicts_with`, and lists
//! "two `current` decisions joined by `conflicts_with`" as an incoherent corpus
//! state that a check reports. The declaration existed and no rule read it:
//! `headwater_resolve` counted the facet as read for the relevance canon, and
//! a corpus with two live, contradictory decisions checked clean
//! ([HW-OBL-0042](../../../../docs/obligations/0042-a-declared-invalid-when-reaches-no-check-and-two-live.md),
//! [#1491](https://github.com/headwater-ai/headwater/issues/1491)).
//!
//! # The condition is read, and nothing is known
//!
//! [`headwater_graph::declarations::Relation::invalid_when`] carries the
//! `(facet, value)` pairs of `invalid_when.both`. The rule forms an instance
//! only for a relation that declares one, so the declaration gates it and the
//! relation's name does not. It reads the facet the condition names, and never
//! the literal `status` or the facet that carries the state role: a taxonomy
//! that names another facet is read unchanged. The condition holds where
//! **every** pair holds at **both** ends. A facet one end does not declare is a
//! condition that does not hold there, and that is a pass.
//!
//! **A list holds when it contains the value.** An end that writes
//! `status: [current]` holds `status: current`, and an end that writes
//! `[draft, superseded]` does not. A mapping holds nothing. The other reading,
//! that a list never holds, was measured and refused (#1542): no other rule
//! reports a list-valued state facet, so two live decisions joined by
//! `conflicts_with` that wrote their status as a list checked clean, which is
//! the state HW-OBL-0042 discharged.
//!
//! The meta-schema admits `both` alone, with a `gap:` comment that [the taxonomy model](../../../../docs/spec/taxonomy-model.md)
//! states no other form. This rule reads `both` alone and widens nothing.
//!
//! # One finding per declared entry
//!
//! The unit is [`EdgeUnit::Pair`], the Q4 triple. `conflicts_with` is
//! `reciprocal: symmetric` and declares no inverse, so `A conflicts_with B`
//! written in A and `B conflicts_with A` written in B are two triples and two
//! instances. Each instance reports on the file that wrote its entry, so a
//! conflict both ends declare gives two findings and a one-sided one gives
//! one. That is deliberate: each author learns of the conflict in their own
//! file, and an instance does not read the other triple to de-duplicate
//! against it. Its read set reaches past the two ends only for the settlement
//! below, and the other triple is not a settlement.
//!
//! A relation that declares an inverse groups both halves into one instance.
//! That instance reports once, on the declared half where the source end wrote
//! one, and on the inverse half where only the target end did.
//!
//! # A pair that a live winner settles is quiet
//!
//! The owner ruled on #1541 (2026-11-30): "Silence when resolved." A held pair
//! passes when a third document, the winner, meets three conditions. It is at
//! the source end of an edge of a `succession`-family relation whose target is
//! one end, through either half. It stands at a state whose role is `live`,
//! read through [`StateFacet`]. And it is the other end, or it links the other
//! end by any relation in either direction. [The taxonomy model](../../../../docs/spec/taxonomy-model.md)
//! and [the assurance model](../../../../docs/spec/assurance-model.md) already
//! named the override as the whole remedy, so the engine moved to match them.
//!
//! The relation is read by family and never by name, so a taxonomy that
//! renames `overrides` is read unchanged. `supersedes` is also `succession`,
//! and counting it costs nothing: a superseded end already fails the
//! condition. A taxonomy with no state facet has no live winner, and its pairs
//! still warn. **The `scope` of the override is not read.** Any scope settles
//! the pair, and so does none, because this engine cannot compare a free-text
//! scope with a conflict and the ruling draws no line on scope. A winner whose
//! state is a list is not read as live, which is the conservative reading.
//!
//! **The winner is a third document, so it is in the read set.** An instance
//! declares [`EdgeCheck::NEEDS_END_NEIGHBOURS`] and selects each succession
//! neighbour of an end, so the winner's digest keys the verdict. A winner that
//! arrives or leaves changes the members of the read set, and an edit to it
//! changes a digest there. Without that, a warm cache served the silence it
//! recorded after the winner was deleted or superseded. The edge from the
//! winner to the other end is declared in one of the two, and both are read.
//!
//! # The severity is advisory, and the finding carries no patch
//!
//! The remedy is a judgment.
//! [Q18](../../../../docs/spec/decisions.md#q18--recording-adjudicated-disagreements)
//! rules that a human settles a live disagreement by writing a decision that
//! `overrides` or `supersedes` one side, and which side loses is not a thing
//! this engine can derive. A finding whose remedy is a rewrite is advisory in
//! this repository's rule, so the severity is a warning.
//!
//! The remediation names only the edits that clear the finding and end there.
//! One is an end moved off the condition. One is a settlement, named only where
//! the taxonomy declares a `succession` relation that writes no state onto its
//! target and a live state for the winner to stand at: the remedy names that
//! relation as the taxonomy declares it. The last is the entry removed, where
//! the two documents no longer conflict.
//!
//! **Where the condition names the facet in the `state` role, the remedy moves
//! that facet by supersession alone.** The facet is read by role, through
//! [`StateFacet`], and not as the literal `status`. [The taxonomy model](../../../../docs/spec/taxonomy-model.md)'s condition is
//! `status: current`, so the states left to move to are a terminal one and the
//! initial one. The initial one is not an exit: a live document joined to a
//! document at the initial state is `lifecycle.dependency.on_initial`'s
//! finding, and that rule's remedy is to promote the draft, which restores this
//! finding (#1542). So the remedy names no changed state facet and no initial
//! value. A facet of the condition without the state role is still named as a
//! facet to change at one end.

use crate::finding::{at, Finding, Severity};
use crate::instance::Outcome;
use crate::lifecycle_state::{Standing, StateFacet};
use crate::scope::{EdgeCheck, EdgeUnit, EdgeView, End, EndNeighbour, Neighbour};
use crate::shape::Shape;
use headwater_graph::declarations::Relation;
use headwater_graph::Declarations;
use headwater_yaml::Mapping;

pub const RULE: &str = "relation.pair.invalid";

/// The group carried no half at all, which the instantiation never produces.
/// Recorded rather than panicked on, for [`crate::target`]'s reason.
const NO_HALF: &str = "the entry carries no declared half";

/// The far end is not a document. `EdgeUnit::Pair` never groups one, so this is
/// unreachable rather than tolerated.
const NO_PAIR: &str = "this edge has no second document to read";

/// The family whose edges record which of two documents prevails. One of the
/// six that [the taxonomy model](../../../../docs/spec/taxonomy-model.md)
/// names, read as written.
const SUCCESSION: &str = "succession";

/// The check. It carries the relations that declare a condition.
pub struct InvalidPair<'a> {
    /// Every relation that declares `invalid_when.both`. Empty for a taxonomy
    /// that declares none, and then this rule generates no instance at all.
    conditioned: Vec<&'a Relation>,
    /// The name of the facet in the `state` role, read by role and never as
    /// the literal `status`. In the remedy it decides what supersession moves.
    state: Option<String>,
    /// The facet in the `state` role with the role of each value, which is how
    /// the verdict asks whether a winner is live.
    lifecycle: StateFacet,
    /// The name of every relation of the `succession` family. An edge of one
    /// of them reaching an end of a held pair from a live document that also
    /// links the other end settles the pair. Read by family and never by
    /// name, so a taxonomy that renames `overrides` is read unchanged.
    succession: Vec<&'a str>,
    /// The succession relation the remedy names: the first one that writes
    /// no state onto its target, which is the override. A relation that does
    /// write one, such as `supersedes`, is already the remedy's "supersede
    /// it". Nothing where the taxonomy declares no such relation, and then the
    /// remedy names no settlement.
    settles: Option<&'a str>,
}

impl<'a> InvalidPair<'a> {
    pub fn over(declarations: &'a Declarations, shape: &Shape) -> Self {
        let lifecycle = StateFacet::of(shape);
        let succession = declarations
            .relations
            .iter()
            .filter(|relation| relation.family.as_deref() == Some(SUCCESSION))
            .collect::<Vec<_>>();
        InvalidPair {
            conditioned: declarations
                .relations
                .iter()
                .filter(|relation| !relation.invalid_when.is_empty())
                .collect(),
            state: lifecycle.name.clone(),
            settles: succession
                .iter()
                .find(|relation| relation.sets_target_state.is_none())
                .map(|relation| relation.name.as_str()),
            succession: succession
                .iter()
                .map(|relation| relation.name.as_str())
                .collect(),
            lifecycle,
        }
    }

    /// The live values of the state facet as an author writes them,
    /// "`status: current`", joined by "or". Nothing where the taxonomy
    /// declares no state facet or no live value, and then no document can
    /// settle a pair.
    fn live(&self) -> Option<String> {
        let name = self.state.as_deref()?;
        let values = self
            .lifecycle
            .values
            .iter()
            .filter(|value| self.lifecycle.standing(&value.value) == Standing::Live)
            .map(|value| format!("`{name}: {}`", value.value))
            .collect::<Vec<_>>();
        (!values.is_empty()).then(|| values.join(" or "))
    }

    /// Whether `winner` settles the pair whose other end is at `other`: it
    /// stands at a live state, and it is that other end or links it by any
    /// relation in either direction. See the module comment.
    fn settles_pair(&self, winner: &EndNeighbour<'_>, other: &str) -> bool {
        let live = self.state.as_deref().is_some_and(|name| {
            winner
                .facets
                .and_then(|facets| facets.get(name))
                .and_then(|value| value.value.as_scalar())
                .is_some_and(|scalar| self.lifecycle.standing(&scalar.text) == Standing::Live)
        });
        live && (winner.neighbour.path == other
            || winner
                .neighbours
                .iter()
                .any(|neighbour| neighbour.path == other))
    }

    /// The edits that clear the finding and end there. See the module comment
    /// for why a changed state facet is not one of them. `(written, file)` is
    /// the entry the reported file holds: the relation's name as its author
    /// wrote it, which is the inverse on an inverse half, and that file.
    fn remedy(
        &self,
        relation: &Relation,
        condition: &str,
        (source, target): (&str, &str),
        (written, file): (&str, &str),
    ) -> String {
        let stated = relation
            .invalid_when
            .iter()
            .any(|(facet, _)| Some(facet.as_str()) == self.state.as_deref());
        let others = relation
            .invalid_when
            .iter()
            .filter(|(facet, _)| Some(facet.as_str()) != self.state.as_deref())
            .map(|(facet, _)| format!("`{facet}`"))
            .collect::<Vec<_>>()
            .join(" and ");
        let moves = match (stated, others.is_empty()) {
            (true, true) => "supersede it".to_string(),
            (true, false) => format!("supersede it, or change {others} at one end"),
            (false, _) => {
                format!("change {others} at one end, or supersede it where that changes {others}")
            }
        };
        // The settlement, only where this taxonomy declares a relation to
        // write it with and a live state for the winner to stand at.
        let settle = match (self.settles, self.live()) {
            (Some(relation), Some(live)) => format!(
                ". Or settle it with a document at {live} that `{relation}` the one that does \
                 not stand and links the one that does"
            ),
            _ => String::new(),
        };
        format!(
            "decide which of {source} and {target} stands and move the other off {condition}: \
             {moves}{settle}. If the two no longer conflict, remove the `{written}` entry from \
             {file}"
        )
    }
}

/// Whether one end holds `wanted` for a facet. A scalar holds when its text is
/// `wanted`, and a list holds when one of its scalar items is. An absent facet
/// and a mapping do not hold. See the module comment for why a list is read.
fn holds(facets: &Mapping, facet: &str, wanted: &str) -> bool {
    let Some(value) = facets.get(facet) else {
        return false;
    };
    if let Some(scalar) = value.value.as_scalar() {
        return scalar.text == wanted;
    }
    value.value.as_seq().is_some_and(|items| {
        items
            .iter()
            .filter_map(|item| item.value.as_scalar())
            .any(|scalar| scalar.text == wanted)
    })
}

/// The condition as an author reads it: "`status: current`", and the pairs
/// joined by "and".
fn condition(relation: &Relation) -> String {
    relation
        .invalid_when
        .iter()
        .map(|(facet, value)| format!("`{facet}: {value}`"))
        .collect::<Vec<_>>()
        .join(" and ")
}

impl EdgeCheck for InvalidPair<'_> {
    const RULE: &'static str = self::RULE;
    /// See [`crate::scope::EdgeCheck::VERSION`].
    ///
    /// Raise the rule version when a rule's behavior changes.
    const VERSION: u32 = 3;
    /// A document that settles the pair is a third document, so its digest
    /// has to be in the read set that keys the instance. See the module
    /// comment.
    const NEEDS_END_NEIGHBOURS: bool = true;
    /// The Q4 pair. See the module comment: both ends have to be documents,
    /// because the rule reads a facet at each of them.
    const UNIT: EdgeUnit = EdgeUnit::Pair;

    fn instantiates(&self, relation: &str) -> bool {
        self.conditioned.iter().any(|known| known.name == relation)
    }

    /// A document at the source end of a succession edge whose target is the
    /// end, through either half. Nothing else, so a taxonomy that declares no
    /// succession relation reads no neighbour at all.
    fn reads_neighbour(&self, neighbour: &Neighbour<'_>) -> bool {
        neighbour.end == End::Target && self.succession.contains(&neighbour.relation)
    }

    fn evaluate(&self, view: &EdgeView<'_>) -> Outcome {
        // The declared half when a document wrote it, because a finding anchors
        // at the entry an author is looking at.
        let Some(half) = view.declared_half().or_else(|| view.inverse_half()) else {
            return Outcome::Skipped(NO_HALF.to_string());
        };
        let Some(relation) = self
            .conditioned
            .iter()
            .find(|known| known.name == view.relation())
        else {
            return Outcome::Skipped(NO_PAIR.to_string());
        };
        let Some((source, target)) = view.ends() else {
            return Outcome::Skipped(NO_PAIR.to_string());
        };
        let (Some(source_facets), Some(target_facets)) = (source.facets(), target.facets()) else {
            return Outcome::Skipped(
                "the census parsed no document at one end of this edge, so there is no facet to \
                 read there"
                    .to_string(),
            );
        };

        let held = relation.invalid_when.iter().all(|(facet, wanted)| {
            holds(source_facets, facet, wanted) && holds(target_facets, facet, wanted)
        });
        if !held {
            return Outcome::Passed;
        }
        // A live document that prevails over one end and links the other has
        // settled the pair (#1541).
        let settled = view.end_neighbours().iter().any(|winner| {
            let (end, other) = match winner.at {
                End::Source => (source.path, target.path),
                End::Target => (target.path, source.path),
            };
            // A document that prevails over itself settles nothing.
            winner.neighbour.path != end && self.settles_pair(winner, other)
        });
        if settled {
            return Outcome::Passed;
        }

        let condition = condition(relation);
        let (line, column) = at(Some(half.span));
        Outcome::failed_with(Finding {
            rule: self::RULE,
            severity: Severity::Warn,
            obligation: None,
            path: half.source.path.clone(),
            line,
            column,
            message: format!(
                "`{}` declares `{}` to `{}`, and both ends hold {condition}: the taxonomy declares \
                 an instance of this relation invalid when both ends hold that, so the corpus \
                 states two things that cannot both stand",
                source.id, relation.name, target.id
            ),
            remediation: self.remedy(
                relation,
                &condition,
                (source.path, target.path),
                (&half.name, &half.source.path),
            ),
            // No patch. Which side loses is a judgment only an author can
            // make (Q18).
            patch: None,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A taxonomy whose state facet is `phase`, not `status`, so a remedy that
    /// knew the state facet by its name in [the taxonomy model](../../../../docs/spec/taxonomy-model.md) reads it as an ordinary facet
    /// and offers to change it.
    const RENAMED: &str = "\
facets:
  phase:
    role: state
    values:
      - {value: proposed, role: initial}
      - {value: adopted,  role: live}
      - {value: replaced, role: terminal-retained}
relations:
  conflicts_with:
    family: association
    from: [decision]
    to:   [decision]
    reciprocal: symmetric
    invalid_when: {both: {phase: adopted}}
    created_by: author
";

    #[test]
    fn the_state_facet_is_read_by_its_role_and_not_its_name() {
        let root = headwater_yaml::load(RENAMED).expect("the source loads");
        let root = root.value.as_map().expect("a mapping");
        let shape = Shape::read(root).expect("the shape reads");
        let declarations = Declarations::read(root).expect("the declarations read");
        let rule = InvalidPair::over(&declarations, &shape);
        let relation = rule.conditioned[0];
        let remedy = rule.remedy(
            relation,
            &condition(relation),
            ("a.md", "b.md"),
            ("conflicts_with", "a.md"),
        );
        assert!(
            remedy.contains("off `phase: adopted`: supersede it. "),
            "{remedy}"
        );
        assert!(!remedy.contains("change `phase`"), "{remedy}");
        assert!(!remedy.contains("proposed"), "{remedy}");
        assert!(
            remedy.contains("remove the `conflicts_with` entry from a.md"),
            "{remedy}"
        );
    }
}
