// SPDX-License-Identifier: Apache-2.0
//! Whether a document is in force, and what stands in its place (#2775).
//!
//! A pointer to a replaced document that says nothing of it sends an agent to
//! a ruling that no longer holds. So every pointer carries this one reading,
//! and each surface that prints a pointer prints the same words for it.
//!
//! # No name is known here
//!
//! The state is read through [`StateFacet`], which folds the `role` of each
//! value and never its name. The replacement is read through
//! `on_target.set_state`, where the state it sets is not a live one and not
//! the initial one, and never through the name `supersedes` or the
//! `succession` family: `overrides` is in that family, and it leaves the
//! document it overrides in force. A taxonomy that renames every state and
//! every relation is read unchanged.
//!
//! # An edge that has landed is enough
//!
//! The successor is written first, and `headwater check --fix` writes the
//! state onto the old document after it. Between the two, the old document
//! still states a live state. It is replaced there too, so a landed edge alone
//! makes [`Lifecycle::live`] false.

use crate::{Document, Surface};
use headwater_check::lifecycle_state::{Standing, StateFacet, Stood};
use headwater_check::paint::visible;
use headwater_graph::declarations::{Direction, Governs};
use headwater_graph::Target;
use std::collections::{BTreeMap, BTreeSet, HashMap};

/// The document that replaced another one, as a reader is told of it.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Successor {
    pub path: String,
    pub id: Option<String>,
    /// Whether the successor is in force. It is false only where the chain has
    /// no live end, and then nothing stands in the place of the old document.
    pub live: bool,
}

/// Where a document stands in its lifecycle. The default is a document that
/// states no state and that nothing replaced, and it carries no mark.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Lifecycle {
    /// The state, as the document writes it. `None` where the document states
    /// none, and where the facet does not admit the value: that value is a
    /// finding of `facet.value.not_permitted`, and not a state.
    pub state: Option<String>,
    /// What the taxonomy makes of `state`, and `None` where that is `None`.
    pub standing: Option<Standing>,
    /// What replaced the document, in path order. A chain names its live end.
    pub replaced_by: Vec<Successor>,
}

impl Lifecycle {
    /// Whether a reader may rely on the document: nothing replaced it, and it
    /// states no state other than a live one.
    pub fn live(&self) -> bool {
        self.replaced_by.is_empty() && matches!(self.standing, None | Some(Standing::Live))
    }

    /// Whether the document is kept as a record alone: something replaced it,
    /// or its state is a terminal one. A draft is not live and not retired.
    pub fn retired(&self) -> bool {
        !self.replaced_by.is_empty() || self.standing == Some(Standing::Terminal)
    }

    /// The state and the replacement in words, and `None` for a live document.
    ///
    /// The words read [`Lifecycle::live`], the state and the replacement, and
    /// nothing else. Those are the three members of the JSON document, so the
    /// hooks compose the same words from it (`hw_lifecycle_mark` in `lib.sh`).
    /// Every value goes through `visible`, as [`crate::Pointer::render`] says.
    pub fn said(&self) -> Option<String> {
        if self.live() {
            return None;
        }
        let state = match &self.state {
            Some(state) => format!("{}: ", visible(state)),
            None => String::new(),
        };
        if self.replaced_by.is_empty() {
            return Some(format!("{state}not live, and nothing replaced it"));
        }
        let named: Vec<String> = self
            .replaced_by
            .iter()
            .map(|successor| {
                let path = visible(&successor.path);
                let named = match &successor.id {
                    Some(id) => format!("{}, {path}", visible(id)),
                    None => path.into_owned(),
                };
                match successor.live {
                    true => named,
                    false => format!("{named}, not in force"),
                }
            })
            .collect();
        Some(format!("{state}replaced by {}", named.join("; ")))
    }
}

/// The live ends that each replaced document reaches, keyed by its path.
pub(crate) type Replaced = BTreeMap<String, Vec<Successor>>;

/// Reads [`Replaced`] off the edges, once for a surface.
///
/// [`Surface::pointer`] runs for every candidate of a route and for every
/// document of a `generate`, so a walk of the edges inside it is the cost that
/// #2664 removed.
pub(crate) fn replaced(surface: &Surface<'_>) -> Replaced {
    let set: Vec<_> = surface
        .graph
        .edges
        .iter()
        .filter(|edge| {
            surface
                .relations
                .named(&edge.declared)
                .is_some_and(|named| {
                    named
                        .relation
                        .sets_target_state
                        .as_deref()
                        .is_some_and(|state| retires(&surface.state, state))
                        && named.relation.governs() == Governs::Source
                })
        })
        .collect();
    if set.is_empty() {
        return Replaced::new();
    }
    let documents = surface.documents();
    let by_path: HashMap<&str, &Document<'_>> = documents
        .iter()
        .map(|document| (document.path, document))
        .collect();

    let mut direct: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    for edge in set {
        let Target::Document { path: target, .. } = &edge.target else {
            continue;
        };
        let (governing, retired) = match edge.direction {
            Direction::AsDeclared => (edge.source.path.as_str(), target.as_str()),
            Direction::Inverse => (target.as_str(), edge.source.path.as_str()),
        };
        let landed = by_path
            .get(governing)
            .is_some_and(|document| initial(&surface.state, document).is_none());
        if landed && governing != retired {
            direct.entry(retired).or_default().insert(governing);
        }
    }

    direct
        .iter()
        .map(|(retired, successors)| {
            let live: BTreeSet<&str> = ends(&direct, retired)
                .into_iter()
                .filter(|end| {
                    by_path.get(end).is_some_and(|document| {
                        matches!(
                            stands(&surface.state, document),
                            None | Some((_, Standing::Live))
                        )
                    })
                })
                .collect();
            let named = if live.is_empty() { successors } else { &live };
            let named = named
                .iter()
                .map(|path| Successor {
                    path: path.to_string(),
                    live: !live.is_empty(),
                    id: by_path
                        .get(path)
                        .and_then(|document| document.id.map(str::to_string)),
                })
                .collect();
            (retired.to_string(), named)
        })
        .collect()
}

/// The documents that a chain of replacements from `retired` ends at: each one
/// that it reaches and that nothing replaced. A cycle has no end, and the walk
/// visits each document once, so it stops.
fn ends<'p>(direct: &BTreeMap<&'p str, BTreeSet<&'p str>>, retired: &'p str) -> Vec<&'p str> {
    let mut seen = BTreeSet::from([retired]);
    let mut open = vec![retired];
    let mut found = Vec::new();
    while let Some(at) = open.pop() {
        match direct.get(at) {
            Some(next) => open.extend(next.iter().copied().filter(|path| seen.insert(path))),
            None => found.push(at),
        }
    }
    found
}

/// Whether an edge that sets its target to `state` takes the target out of
/// force. A relation can also set a live state, as one that ratifies its target
/// does, or the initial one, and neither replaces the target.
fn retires(facet: &StateFacet, state: &str) -> bool {
    !matches!(facet.standing(state), Standing::Live | Standing::Initial)
}

/// The state a document stands at, and what the taxonomy makes of it. `None`
/// where it states none, or one that the facet does not admit.
pub(crate) fn stands<'d>(
    facet: &StateFacet,
    document: &Document<'d>,
) -> Option<(&'d str, Standing)> {
    match facet.stood(document.facets) {
        Stood::At(state) => Some((state, facet.standing(state))),
        Stood::Undeclared | Stood::NotAState(_) => None,
    }
}

/// The initial state a governing end stands at, where it stands at one. Such
/// an end retires nothing yet (HW-DR-0086), so an edge from it has not landed.
/// [`Surface`] reads this for `explain` and [`replaced`] for the mark, so the
/// two agree on which edges have landed.
pub(crate) fn initial<'d>(facet: &StateFacet, document: &Document<'d>) -> Option<&'d str> {
    stands(facet, document)
        .and_then(|(state, standing)| (standing == Standing::Initial).then_some(state))
}
