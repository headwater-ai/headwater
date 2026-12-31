// SPDX-License-Identifier: Apache-2.0
//! A Graph-origin check: a document that stands at the state a succession
//! relation sets on what it replaces has a document named as its replacement.
//!
//! # The gap this closes
//!
//! [`crate::state_not_set_by_edge`] reads an edge and asks for the state. No
//! rule read the state and asked for the edge, so a document at `superseded`
//! that no edge reached passed every check, and every surface that an agent
//! reads said that nothing replaced it
//! ([#2404](https://github.com/headwater-ai/headwater/issues/2404)).
//!
//! # Which states count
//!
//! No state and no relation is named here. A state counts for a kind when a
//! declared relation is in the `succession` family, retires its target
//! ([`StateFacet::retires`]), sets that state, and admits the kind at its
//! `to` end. A state that no such relation sets, as `deprecated` in
//! `headwater/standard`, says that the document was withdrawn, and it owes no
//! successor.
//!
//! The family is part of the condition here and not in [`StateFacet::retires`].
//! An adopter can declare a governance relation that sets `deprecated`, and a
//! document can also reach that state with no edge.
//!
//! # What satisfies it
//!
//! An edge of any relation that retires its target, from another document,
//! with this document at the target end. Either half may be the one that is
//! written. A successor at the initial state counts, because a replacement is
//! named. That the edge sets another state than this one is
//! `lifecycle.state.not_set_by_edge`'s finding.
//!
//! # What the rule leaves to another rule
//!
//! A document can write the inverse name and still have no edge that this
//! view holds. The target can be unresolved, withheld, in another corpus or
//! the document itself, and the key can stand outside the relations block.
//! In each case the author named something, and the rule that owns that defect
//! reports it, so the instance skips with a reason. A key with a null value or
//! an empty list names nothing and does not skip.
//!
//! # Why the grain is a neighbourhood
//!
//! The defect is an edge nobody declared, so there is no edge instance to
//! hold it. That is [`crate::evidence_absent`]'s reason for the same grain.
//!
//! # A warning, and no fix
//!
//! The author picks among repairs: name the successor, record that there is
//! none, or write another state. So the rule stands on neither ground of
//! [HW-DR-0142](../../../../docs/decisions/0142-an-error-stands-on-a-mechanical-remedy-or-on-a-value-the-declaration-requires-or-admits.md),
//! and nothing is written.

use crate::finding::{at, Finding, Severity};
use crate::instance::Outcome;
use crate::lifecycle_state::{Standing, StateFacet, Stood};
use crate::scope::{End, NeighbourhoodCheck, NeighbourhoodView};
use crate::shape::Shape;
use headwater_graph::declarations::{Direction, Relation};
use headwater_graph::Declarations;
use headwater_yaml::{Mapping, Value};

pub const RULE: &str = "lifecycle.successor.absent";

/// The relation family whose target is replaced by its source. It is a closed
/// word of the meta-schema.
const FAMILY: &str = "succession";

/// The skip reason where a withheld edge is the only one that could name the
/// replacement.
const WITHHELD: &str = "the only edge that names a replacement has a target the source withheld \
                        under a declared export filter, and a withheld target is never a defect";

/// The check. It carries the declarations, because which relations retire a
/// document and which states they set are declared rather than known.
pub struct SuccessorAbsent<'a> {
    shape: &'a Shape,
    declarations: &'a Declarations,
    facet: StateFacet,
    /// The key the graph reads edges from.
    block: String,
    /// The facet that carries the identifier.
    identifier: String,
}

impl<'a> SuccessorAbsent<'a> {
    pub fn over(
        shape: &'a Shape,
        declarations: &'a Declarations,
        block: &str,
        identifier: &str,
    ) -> Self {
        SuccessorAbsent {
            shape,
            declarations,
            facet: StateFacet::of(shape),
            block: block.to_string(),
            identifier: identifier.to_string(),
        }
    }

    /// Every succession relation that retires a document of this kind.
    fn counted(&self, kind: &str) -> Vec<&'a Relation> {
        self.declarations
            .relations
            .iter()
            .filter(|relation| {
                relation.family.as_deref() == Some(FAMILY)
                    && self.facet.retires(relation)
                    && relation
                        .to
                        .iter()
                        .any(|named| self.shape.descends_from(kind, named))
            })
            .collect()
    }

    /// Whether an edge of this relation type, with the center at this end,
    /// names a replacement of the center.
    fn replaces(&self, relation: &str, end: End) -> bool {
        end == End::Target
            && self
                .declarations
                .relations
                .iter()
                .any(|known| known.name == relation && self.facet.retires(known))
    }

    /// The keys of `map` that name a replacement under an inverse name and
    /// carry a value.
    fn written<'m>(&'m self, map: &'m Mapping) -> impl Iterator<Item = &'m str> {
        map.iter()
            .filter(|entry| {
                self.declarations
                    .named(&entry.key.value)
                    .is_some_and(|named| {
                        named.direction == Direction::Inverse && self.facet.retires(named.relation)
                    })
                    && names_something(&entry.value.value)
            })
            .map(|entry| entry.key.value.as_str())
    }

    /// The terminal states of this kind's regime that no relation sets. A
    /// document that nothing replaced can stand at one of them.
    fn withdrawn(&self, kind: &str) -> Vec<String> {
        let Some(regime) = self.shape.lifecycle_of(kind) else {
            return Vec::new();
        };
        regime
            .states()
            .into_iter()
            .filter(|state| {
                regime.terminal(state)
                    && self.facet.standing(state) == Standing::Terminal
                    && !self
                        .declarations
                        .relations
                        .iter()
                        .any(|relation| relation.sets_target_state.as_deref() == Some(state))
            })
            .map(|state| format!("`{state}`"))
            .collect()
    }
}

/// Whether a relation entry names a target at all. A null and an empty list
/// declare no edge. A quoted empty string is text that the author wrote, and
/// `relation.target.unresolved` reports it, as the graph reads it (#1902).
fn names_something(value: &Value) -> bool {
    match value {
        Value::Scalar(scalar) => !headwater_yaml::core_schema::as_null(scalar),
        Value::Seq(items) => items.iter().any(|item| names_something(&item.value)),
        Value::Map(_) => true,
    }
}

impl NeighbourhoodCheck for SuccessorAbsent<'_> {
    const RULE: &'static str = self::RULE;
    /// See [`crate::scope::NeighbourhoodCheck::VERSION`].
    ///
    /// 2: a document whose `id` is null is named by its path, and a document
    /// with no `id` is not offered its path to write as one (#2910).
    ///
    /// Raise the rule version when a rule's behavior changes.
    const VERSION: u32 = 2;

    fn instantiates(&self, kind: &str) -> bool {
        !self.counted(kind).is_empty()
    }

    fn evaluate(&self, view: &NeighbourhoodView<'_>) -> Outcome {
        // The resolved facets, because `explain` reads the state from them and
        // the two may not disagree about one document.
        // A value the facet does not admit is not a state, and
        // `facet.value.not_permitted` reports it.
        let Stood::At(state) = self.facet.stood(view.resolved()) else {
            return Outcome::Passed;
        };
        let counted: Vec<&Relation> = self
            .counted(view.kind())
            .into_iter()
            .filter(|relation| relation.sets_target_state.as_deref() == Some(state))
            .collect();
        if counted.is_empty() {
            return Outcome::Passed;
        }
        if self
            .shape
            .lifecycle_of(view.kind())
            .is_some_and(|regime| !regime.states().contains(&state))
        {
            return Outcome::Skipped(format!(
                "this document stands at `{state}`, which the lifecycle regime of its kind does \
                 not name, and `lifecycle.state.not_admitted` reports that"
            ));
        }

        let path = view.path();
        // An edge onto itself names no other document.
        if view.neighbours().iter().any(|neighbour| {
            neighbour.path != path && self.replaces(neighbour.relation, neighbour.end)
        }) {
            return Outcome::Passed;
        }
        if view
            .withheld()
            .iter()
            .any(|edge| self.replaces(edge.relation, edge.end))
        {
            return Outcome::Skipped(WITHHELD.to_string());
        }
        let block = &self.block;
        let inside = view
            .facets()
            .get(block)
            .and_then(|entry| entry.value.as_map())
            .and_then(|relations| self.written(relations).next());
        if let Some(name) = inside {
            return Outcome::Skipped(format!(
                "`{name}` is written under `{block}:` and reaches no other document of this \
                 corpus, and the relation rules report a target that does not resolve or that is \
                 this document"
            ));
        }
        // A key that a facet shares is that facet, as [`crate::outside_block`]
        // reads it.
        if let Some(name) = self
            .written(view.facets())
            .find(|name| self.shape.facet(name).is_none())
        {
            return Outcome::Skipped(format!(
                "`{name}` is written outside `{block}:`, and `relation.key.outside_block` reports \
                 that"
            ));
        }

        // The key of the state. Where the folder supplies the state, the
        // entry carries the span of the front-matter block, which is line 1.
        let span = self
            .facet
            .name
            .as_deref()
            .and_then(|name| view.resolved().entry(name))
            .map(|entry| entry.key.span);
        let (line, column) = at(span);
        let id = crate::identity::name_in(view.facets(), &self.identifier, path);

        let setters: Vec<String> = counted
            .iter()
            .map(|relation| format!("`{}`", relation.name))
            .collect();
        let mut remediation = links(&counted, block, path, id);
        remediation.push_str(&format!(
            ". If no document replaced it, record that in the body: `<!-- headwater \
             allow={RULE} scope=file until=<date> reason=accepted_deviation note=<why> -->`"
        ));
        let withdrawn = self.withdrawn(view.kind());
        if !withdrawn.is_empty() {
            remediation.push_str(&format!(
                ". Where the state `{state}` is not committed yet, {} can stand in its place",
                withdrawn.join(" or ")
            ));
        }
        Outcome::failed_with(Finding {
            rule: self::RULE,
            severity: Severity::Warn,
            obligation: None,
            path: path.to_string(),
            line,
            column,
            message: format!(
                "`{id}` stands at `{state}`, the state that {} sets on the document it \
                 replaces, and no document is named as its replacement",
                setters.join(" or ")
            ),
            remediation,
            patch: None,
        })
    }
}

/// How the missing link is written: the inverse in this document where a
/// relation declares one, and the relation itself in the successor where it
/// declares none.
///
/// `id` is the path where the document has no `id`. A path is no identifier to
/// write, so the advice then asks for the `id` first (#2910).
fn links(counted: &[&Relation], block: &str, path: &str, id: &str) -> String {
    let here: Vec<String> = counted
        .iter()
        .filter_map(|relation| relation.inverse.as_ref())
        .map(|inverse| format!("`{inverse}: <identifier>`"))
        .collect();
    let unnamed = id == path;
    let written = match unnamed {
        true => "<identifier>",
        false => id,
    };
    let there: Vec<String> = counted
        .iter()
        .filter(|relation| relation.inverse.is_none())
        .map(|relation| format!("`{}: {written}`", relation.name))
        .collect();
    let mut ways = Vec::new();
    if !here.is_empty() {
        ways.push(format!(
            "write {} under `{block}:` in {path}, with the identifier of the document that \
             replaced it",
            here.join(" or ")
        ));
    }
    if !there.is_empty() {
        let first = match unnamed {
            true => format!("give {path} its `id` and "),
            false => String::new(),
        };
        ways.push(format!(
            "{first}write {} under `{block}:` in the document that replaced it",
            there.join(" or ")
        ));
    }
    ways.join(", or ")
}
