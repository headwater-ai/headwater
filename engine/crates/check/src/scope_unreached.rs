// SPDX-License-Identifier: Apache-2.0
//! `relation.scope.unreached`: a part of a governed scope that no governance
//! edge reaches, read on every run and not only across a change (#2460).
//!
//! [HW-DR-0175](../../../../docs/decisions/0175-a-governed-scope-entry-may-name-a-folder-marker-and-a-folder-that-nothing-reaches-is-one-finding-and-one-debt.md)
//! rules the reading. [`crate::scope_ratchet`] reads what a change adds to the
//! gap or takes from it, so a run with no change reports no gap, and a gap
//! that stood before the change is never a finding. This rule reads the gap
//! as it stands, so a corpus can see it and `headwater infer` can record it as
//! debt that one pair holds.
//!
//! **The grain.** Under a scope entry that declares a `marker`, the rule
//! reports each unit that nothing reaches, once, at the unit's folder: a
//! module of forty files is one finding and one debt pair. A unit that an
//! edge reaches in part gives no finding, because a team that specified a
//! module and left one file out has a narrower gap than this rule names.
//! Under an entry with no marker, and for a file that no marked folder stands
//! above, the rule reports each ungoverned file. A path that two entries
//! admit is one finding. The per-file test and the unit of a file are the
//! ones the ratchet reads, so the two rules cannot disagree on what is
//! reached.
//!
//! **Opt-in.** The rule runs only where a control of the lock names it
//! ([`crate::OPT_IN`], HW-DR-0148). Every adopting corpus with a governed
//! scope has a gap, and an engine upgrade alone must not report it.
//!
//! **Debt.** A finding's path is the unit's folder or the file, so a pair
//! `{path, rule}` in the `adoption` block of the lock holds it, as it holds
//! any finding, and `headwater infer` proposes that pair where the control
//! blocks.
//!
//! **Uncached.** The verdict reads files outside the corpus, which no read
//! set holds, for the reason [`crate::scope_unmatched`] gives. So the rule
//! creates no instance and enters the findings list on every run.

use crate::finding::{at, Finding, Severity};
use crate::scope::Scope;
use crate::scope_ratchet::{folder_glob, patterns_of, Ungoverned};
use crate::shape::Shape;
use headwater_graph::declarations::Declarations;
use headwater_graph::scope::{governed, Reach, Unit};
use headwater_graph::Graph;
use std::collections::{BTreeMap, BTreeSet};

pub const RULE: &str = "relation.scope.unreached";

/// The grain of [`RULE`]: a reading of the tree against the corpus, so it
/// creates no instance and accounts nothing against the census.
pub const SCOPE: Scope = Scope::taxonomy();

/// Which edition of [`findings`] reached a verdict.
///
/// Raise the rule version when a rule's behavior changes.
pub const VERSION: u32 = 1;

/// Empty: the rule has no instance to export a verdict on.
pub const EXPORTABLE_AS: crate::scope::ExportTargets = &[];

/// One warning for each unit of a marked entry that nothing reaches, and one
/// for each ungoverned file that no unit holds.
pub fn findings(graph: &Graph, declarations: &Declarations, shape: &Shape) -> Vec<Finding> {
    let scope: &[Reach] = &graph.scope;
    let admits = |kind: &str, listed: &str| shape.descends_from(kind, listed);
    let reached: Vec<BTreeSet<&str>> = scope
        .iter()
        .map(|reach| governed(&graph.edges, declarations, reach, admits))
        .collect();
    let is_governed = |path: &str| Ungoverned::ungoverned(path, scope, &reached).is_none();
    let units: Vec<BTreeMap<String, Unit<'_>>> = scope
        .iter()
        .map(|reach| {
            reach
                .units(is_governed)
                .into_iter()
                .map(|unit| (unit.path.clone(), unit))
                .collect()
        })
        .collect();
    // Every path of every entry, once, so a path two entries admit is read once.
    let paths: BTreeSet<&str> = scope
        .iter()
        .flat_map(|reach| reach.entries.iter().map(String::as_str))
        .collect();
    let mut unreached: BTreeMap<&str, (&Unit<'_>, &Reach)> = BTreeMap::new();
    let mut findings = Vec::new();
    let (line, column) = at(None);
    for path in paths {
        let Some(admitting) = Ungoverned::ungoverned(path, scope, &reached) else {
            continue;
        };
        match Ungoverned::unit_of(path, scope, &units) {
            Some((unit, reach)) => {
                if !unit.reached {
                    unreached.entry(unit.path.as_str()).or_insert((unit, reach));
                }
            }
            None => {
                let patterns = patterns_of(&admitting);
                findings.push(Finding {
                    rule: RULE,
                    severity: Severity::Warn,
                    obligation: None,
                    path: path.to_string(),
                    line,
                    column,
                    message: format!(
                        "`{path}` is a file that the governed scope {patterns} admits, and no \
                         governance edge reaches it"
                    ),
                    remediation: format!(
                        "Add a `governs` entry that names `{path}`, or a pattern that matches it, \
                         to the document that states what it does. Where the gap is known, \
                         `headwater infer --owner <name> --write` records it as debt. If the \
                         file is outside what the corpus means to govern, narrow the scope \
                         pattern instead"
                    ),
                    patch: None,
                });
            }
        }
    }
    for (folder, (unit, reach)) in unreached {
        let patterns = patterns_of(&[reach]);
        let files = match unit.files.len() {
            1 => "1 file".to_string(),
            more => format!("{more} files"),
        };
        findings.push(Finding {
            rule: RULE,
            severity: Severity::Warn,
            obligation: None,
            path: folder.to_string(),
            line,
            column,
            message: format!(
                "The folder `{folder}` holds `{marker}` and {files} that the governed scope \
                 {patterns} admits, and no governance edge reaches any file of it",
                marker = unit.marker
            ),
            remediation: format!(
                "Add a `governs` entry that names `{glob}`, or a pattern that matches a file of \
                 it, to the document that states what the folder does. Where the gap is known, \
                 `headwater infer --owner <name> --write` records the folder as one debt pair. \
                 If the folder is outside what the corpus means to govern, narrow the scope \
                 pattern instead",
                glob = folder_glob(folder)
            ),
            patch: None,
        });
    }
    // The runner orders every finding by path (`finding::sorted`).
    findings
}
