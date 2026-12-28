// SPDX-License-Identifier: Apache-2.0
//! The marked files at a path no declaration of the taxonomy can write
//! (HW-OBL-0038).
//!
//! # What this answers, and what it leaves to `--check`
//!
//! [The `headwater generate` contract](../../../../docs/interfaces/headwater-generate.md)
//! says a marked file that no declaration writes is an error, and
//! `headwater generate --check` reports it as orphaned. That test needs the
//! plan, and the plan renders every output. A corpus whose gate runs
//! `headwater check` alone never builds it, so one marker line removed a
//! document from every check and the gate passed.
//!
//! This module answers the half of the orphan test that the declarations
//! decide, and it renders nothing. A path is **claimed** when some declaration
//! of the taxonomy names it: its output with every placeholder expanded, or its
//! output as written. A marked file at a path no declaration claims is an
//! orphan on every run, because no run of `generate` can write it. That covers
//! the two causes the contract names: a declaration that was removed or
//! repointed, and a marker written by hand at an ordinary path.
//!
//! One more thing claims a path: an entry of the `delivered` block of the
//! consumer declaration, whose package is installed (#2557). The file there is
//! one that another repository generated, and `generate` accepts it, so this
//! module does not report it. [`crate::delivered`] holds the rest of the
//! statement, which needs the plan.
//!
//! The other half stays with `generate --check`: a marked file at a path that
//! a declaration claims, but that this run declined or produced no output for.
//! Telling those apart needs the rendered bytes (a probe result whose body
//! does not hold its identity, an agent rule past its budget), so no answer
//! narrower than the plan is exact there.
//!
//! # Why the plan is not built here
//!
//! On this repository a warm `headwater check --strict` measured about 0.5 s
//! of CPU and `headwater generate --check` about 3.4 s (2026-11-28). A rule
//! that built the plan on every run would cost a warm check about seven times
//! what it costs now, against the targets that
//! [the engine architecture](../../../../docs/spec/engine-architecture.md)
//! states for a warm check and a commit hook. This reads the declarations, the
//! census and the shelves, which a check run already holds.
//!
//! # Soundness
//!
//! The one property that makes a second derivation of the output paths safe is
//! that it never reports a file `generate` writes: every path a plan writes,
//! and every path at which a plan declines, is claimed. The fixtures of this
//! crate hold that over every corpus they plan over (`tests/fixtures.rs`). So
//! for this one question the claim set takes the place of the rule that one
//! test says which files are documents.
//!
//! Each placeholder expands over the values its emitter can reach:
//!
//! - `{shelf}` over the shelves of the declaration, exactly as the shelf index,
//!   the shelf sections and the relation view expand it, through
//!   `shelf_index::directory_of`. A wildcard would let a second
//!   declaration with the same pattern claim the index of a shelf whose own
//!   declaration was removed.
//! - `{run}` over the file stem of every committed transcript the census
//!   classifies, which is the set the probe result emitter grades.
//! - `{name}` over the file stem of every document on the declaration's
//!   shelves. The emitter writes one rule for each of those that governs a
//!   path, so this is a superset of what it can write, which errs toward
//!   claiming a path rather than reporting it. Each path is placed as the
//!   emitter places it, at the top level for a root in a subfolder
//!   (HW-DR-0128).
//!
//! Every other kind writes its output as written, and so does
//! [`crate::descriptor::PATH`]. A `graph_export` declared `committed: false`
//! claims its output too: a local copy that `headwater export` wrote there is
//! not an orphan.

use crate::{agent_rules, probe_result, shelf_index, shelf_of, Kind, Projections};
use headwater_census::census::{Census, Outcome};
use headwater_query::Surface;
use std::collections::BTreeSet;

/// One marked file at a path no declaration can write.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Unclaimed {
    pub path: String,
    /// The projection kind the marker names, where it names one.
    pub kind: Option<String>,
}

/// Every path a declaration of `projections`, or the engine itself, can write,
/// and every path that the consumer declaration states another repository
/// delivered a generated file to.
pub fn claimed(
    surface: &Surface<'_>,
    census: &Census,
    projections: &Projections,
) -> BTreeSet<String> {
    let mut claimed = BTreeSet::from([crate::descriptor::PATH.to_string()]);
    let shelves = &surface.taxonomy().shelves;
    let folders = |name: &str| -> Vec<String> {
        shelves
            .iter()
            .find(|shelf| shelf.name == name)
            .map(shelf_index::folders_of)
            .unwrap_or_default()
    };
    for declaration in &projections.declared {
        let output = &declaration.output;
        // The output as written. It is the path a declaration with no
        // placeholder writes, and the path at which one with a placeholder
        // declines when it cannot expand it.
        claimed.insert(output.clone());
        match declaration.kind {
            Kind::ShelfIndex | Kind::ShelfSections => {
                let wanted: Vec<&str> = match declaration.shelves.is_empty() {
                    true => shelves.iter().map(|shelf| shelf.name.as_str()).collect(),
                    false => declaration.shelves.iter().map(String::as_str).collect(),
                };
                claimed.extend(
                    wanted
                        .into_iter()
                        .flat_map(folders)
                        .map(|at| shelf_index::placed(output, &at)),
                );
            }
            // A view covers exactly one shelf in one folder, and writes
            // nothing otherwise.
            Kind::RelationView => {
                if let [shelf] = declaration.shelves.as_slice() {
                    if let [at] = folders(shelf).as_slice() {
                        claimed.insert(shelf_index::placed(output, at));
                    }
                }
            }
            Kind::ProbeResult => claimed.extend(
                census
                    .rows
                    .iter()
                    .filter(|row| {
                        matches!(&row.outcome, Outcome::Typed { kind, .. }
                            if kind == probe_result::TRANSCRIPT)
                    })
                    .map(|row| output.replace(probe_result::RUN, &probe_result::stem(&row.path))),
            ),
            Kind::AgentRules => claimed.extend(
                surface
                    .documents()
                    .into_iter()
                    .filter(|document| {
                        declaration.shelves.is_empty()
                            || shelf_of(document.path, surface)
                                .is_some_and(|shelf| declaration.shelves.contains(&shelf.name))
                    })
                    // A source that cannot fill the output claims no path
                    // (HW-DR-0171).
                    .filter_map(|document| {
                        agent_rules::filled(output, document.path, document.id)
                            .ok()
                            .map(|expanded| {
                                agent_rules::placed(&expanded, &projections.prefix).path
                            })
                    }),
            ),
            _ => {}
        }
    }
    // A file that the declaration states another repository delivered, by a
    // package that is installed, is one that `generate` does not report as an
    // orphan (#2557). An entry whose package is not installed claims nothing,
    // because `generate` refuses it and its file is an orphan there.
    claimed.extend(
        projections
            .delivered
            .iter()
            .filter(|entry| entry.installed)
            .map(|entry| entry.path.clone()),
    );
    claimed
}

/// The marked files the census found at a path no declaration can write, in
/// census order.
///
/// A subset of [`crate::Plan::orphaned`] on every tree, and equal to it where
/// no declaration that names a path declined it. See the module documentation
/// for the half this leaves to `generate --check`.
pub fn unclaimed(
    surface: &Surface<'_>,
    census: &Census,
    projections: &Projections,
) -> Vec<Unclaimed> {
    let claimed = claimed(surface, census, projections);
    census
        .rows
        .iter()
        .filter_map(|row| match &row.outcome {
            Outcome::Generated { projection, .. } if !claimed.contains(&row.path) => {
                Some(Unclaimed {
                    path: row.path.clone(),
                    kind: projection.clone(),
                })
            }
            _ => None,
        })
        .collect()
}
