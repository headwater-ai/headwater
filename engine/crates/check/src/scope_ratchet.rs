// SPDX-License-Identifier: Apache-2.0
//! A change that adds a file inside the governed scope, or leaves one there
//! with no `governance` edge, and no edge reaches the file (#1573).
//!
//! A corpus declares its governed scope as `anchors.<kind>.scope`, and
//! `taxonomy audit` counts, per pattern, the entries a `governance` edge
//! reaches. That figure is a reading and not a bar: nothing failed when it
//! went down. This rule is the bar, and the baseline it holds a change to is
//! the change itself.
//!
//! # The baseline is the change, so nothing is stored
//!
//! A ratchet needs a figure to compare against. A floor committed per pattern
//! is a corpus-wide fold that every branch rewrites, and
//! [HW-DR-0049](../../../../docs/decisions/0049-a-corpus-wide-fold-is-derived-and-never-stored.md)
//! rules that such a fold is derived and never stored. A figure computed on
//! the base branch is an input that [the check layer](../../../../docs/spec/check-layer.md) keeps out of a check. The change
//! already names what it adds, so the rule reads that: a path the manifest
//! names on an `added` line, inside a scope pattern, that no `governance`
//! edge onto the pattern's anchor kind matches, is new debt. A file that
//! already stood ungoverned is old debt, and an edit to it is not reported. A
//! corpus parks old debt in the `adoption` block of its lock, and this rule
//! does not reach it.
//!
//! # A removal is new debt too
//!
//! A change can lower the governed count without adding a file: it drops or
//! narrows a `governs` entry, or it deletes the document that held one. The
//! change names each document it carries, and the manifest supplies the
//! version that stood before it. So the rule reads the governance entries of
//! each prior version, of a document a row still holds
//! ([`crate::change::Change::committed`]) and of one that left
//! ([`crate::change::Change::departed`]). It takes every target written in
//! the declared direction onto an anchor kind that declares a scope, matches
//! it against the entries that kind's scope admits now, and reports each
//! entry it matched that no edge reaches now. The prior entry is read by
//! [`headwater_graph::edges::declared_targets`], the reader the graph build
//! calls, and matched lexically by the pattern language the resolver uses,
//! so no resolver runs over a version that is not in the tree. A prior target
//! that opens with `{root}` is filled from the corpus roots the current edges
//! were bound under, and then normalized, as the resolver reads a current
//! target ([HW-DR-0074](../../../../docs/decisions/0074-a-code-path-anchor-is-a-pattern-over-the-tree-and-it-binds-when-the-pattern-matches-at-least-one-entry.md),
//! #2497). A file the
//! change deletes is in no scope now, so it is never a candidate. A file that
//! stood ungoverned and that no prior entry reached is old debt still. A path
//! the change adds is the added half's finding, and it is reported once.
//!
//! This half reads [`CorpusView::scope`] for a path that the read set does
//! not name. The key still moves with every input it decides on: the prior
//! digests are in it (`scope::over_corpus` writes them), and in CI a file
//! added or deleted under a pattern is a manifest line. The commit gate
//! builds its manifest with `--tracked-only`, and the scope walk still reads
//! an untracked file that git does not ignore. So at the commit gate an
//! untracked file that a narrowed prior entry reached can be reported. That
//! is stated rather than excluded: the file stands in the scope with no edge,
//! which is the finding.
//!
//! It also reads [`CorpusView::roots`]. Roots with identifiers are in the key
//! on a line of their own, because two identifiers can change places and move
//! no document (#2842). No key line names roots without them, on the terms of
//! the current edges, which the resolvers filled from the same roots. A root
//! names the folder the census walks, so a root that moves a document moves its
//! path in the read set. A root moved to a folder that holds every document of
//! the old one moves no path, and then neither half of the rule is keyed on it.
//!
//! # A change to the scope itself is not read
//!
//! A new or wider pattern under `anchors.<kind>.scope` admits files that
//! already stood, and some of them can have no edge. The rule does not report
//! them. A wider scope adds no code and lowers no governed count, `taxonomy
//! audit` reports the edit, and a gate on it would make a wider scope cost a
//! backfill in the same change, which pushes a corpus to keep its scope
//! narrow. The question reopens when an adopter reports a scope edit that hid
//! new debt.
//!
//! # An edit is not an addition, and the bind keeps them apart
//!
//! A source file has no census row in a corpus that walks only its documents.
//! An `added` line and a `prior` line for such a path both bind to no row,
//! and a source file's prior bytes are no document, so the two once bound to
//! one shape. [`crate::change::Change::added`] reads the line's verb, which
//! the bind now keeps, so an edit to one of the files that already stood
//! ungoverned is never read as an addition.
//!
//! # One reach test
//!
//! [`headwater_graph::scope::governed`] is the test `taxonomy audit` counts
//! with. The rule calls the same function for both halves, so the figure and
//! the rule cannot disagree about whether one path is governed.
//!
//! The test is per scope entry (#2459). An entry may list the kinds whose
//! edges satisfy it, as `reached_by`, and then an edge counts toward it only
//! where its source document's kind descends from a listed kind. A path is
//! governed when any entry that admits it is satisfied, as the audit total
//! counts it (#1649), so an entry with no list over the same files still
//! governs them. A corpus that wants the strict reading does not declare both.
//!
//! The removal half applies the same list to a prior entry. A prior entry
//! counts toward a listed scope entry only where the prior document's kind is
//! admitted, so narrowing a standard's `governs` over a file that no listed
//! kind reached is no finding: under the list the file stood ungoverned
//! before the change too. The prior version is classified with the taxonomy,
//! from its path and its prior front matter, which is how a deleted document
//! with no census row is classified too. A prior version the taxonomy cannot
//! classify counts toward every entry, as every prior entry did before kind
//! lists.
//!
//! # The severity is a warning, and posture decides whether it blocks
//!
//! The remedy is a rewrite: write a `governs` edge from the document that
//! states what the file does, or narrow the scope. Neither is mechanical, so
//! the finding is a warning and carries no patch. A control at `posture:
//! blocking` makes a strict run fail on it (#2015), and that is how a corpus
//! turns the ratchet on. The standard package ships the control advisory.

use crate::finding::{at, Finding, Severity};
use crate::instance::Outcome;
use crate::scope::{CorpusCheck, CorpusView};
use crate::Shape;
use headwater_census::shelves::Taxonomy;
use headwater_graph::declarations::{Declarations, Direction};
use headwater_graph::scope::{Reach, Unit};
use headwater_meta::pattern::Pattern;
use std::collections::{BTreeMap, BTreeSet};

pub const RULE: &str = "relation.scope.ungoverned";

/// The check. It carries the relation declarations because the reach test
/// reads which relations are of the `governance` family, and the name of the
/// relations block because the removal half reads that block of a prior
/// version. It carries the taxonomy, to classify a prior version, and the
/// shape, to test a kind against a scope entry's list (#2459).
pub struct Ungoverned<'a> {
    declarations: &'a Declarations,
    relations_facet: &'a str,
    taxonomy: &'a Taxonomy,
    shape: &'a Shape,
}

impl<'a> Ungoverned<'a> {
    pub fn over(
        declarations: &'a Declarations,
        relations_facet: &'a str,
        taxonomy: &'a Taxonomy,
        shape: &'a Shape,
    ) -> Self {
        Ungoverned {
            declarations,
            relations_facet,
            taxonomy,
            shape,
        }
    }

    /// Whether a document of `kind` satisfies a scope entry that lists
    /// `listed`: the kind descends from it, itself included, as a relation
    /// endpoint resolves.
    fn admits(&self) -> impl Fn(&str, &str) -> bool + '_ {
        |kind, listed| self.shape.descends_from(kind, listed)
    }

    /// The patterns that admit `path`, where no governance edge that
    /// satisfies one of them reaches it, and `None` where the path is in no
    /// scope or such an edge reaches it. `reached` holds the reach of each
    /// entry of `scope`, in the same order. A path that one entry admits and
    /// a satisfying edge reaches is governed, as the audit counts it.
    pub(crate) fn ungoverned<'s>(
        path: &str,
        scope: &'s [Reach],
        reached: &[BTreeSet<&str>],
    ) -> Option<Vec<&'s Reach>> {
        let admitting: Vec<(&Reach, &BTreeSet<&str>)> = scope
            .iter()
            .zip(reached)
            .filter(|(reach, _)| {
                reach
                    .entries
                    .binary_search_by(|entry| entry.as_str().cmp(path))
                    .is_ok()
            })
            .collect();
        if admitting.is_empty() {
            return None;
        }
        let governed = admitting.iter().any(|(_, set)| set.contains(path));
        (!governed).then(|| admitting.into_iter().map(|(reach, _)| reach).collect())
    }

    /// The unit of `path` and the entry that marks it, where an entry that
    /// admits the path declares a marker and a folder of that marker stands
    /// above it (#2460). Where two such entries name two units, the deeper
    /// unit wins, and of two entries that name one unit the first does.
    /// `units` holds the units of each entry of `scope`, in the same order.
    pub(crate) fn unit_of<'s, 'u>(
        path: &str,
        scope: &'s [Reach],
        units: &'u [BTreeMap<String, Unit<'s>>],
    ) -> Option<(&'u Unit<'s>, &'s Reach)> {
        let mut found: Option<(&'u Unit<'s>, &'s Reach)> = None;
        for (reach, units) in scope.iter().zip(units) {
            let admits = reach
                .entries
                .binary_search_by(|entry| entry.as_str().cmp(path))
                .is_ok();
            let Some(unit) = admits
                .then(|| reach.unit_of(path))
                .flatten()
                .and_then(|folder| units.get(&folder))
            else {
                continue;
            };
            if found.is_none_or(|(best, _)| unit.depth() > best.depth()) {
                found = Some((unit, reach));
            }
        }
        found
    }

    /// Each in-scope entry that a governance target of a prior version
    /// matched, with the documents whose prior version matched it.
    ///
    /// A target is read only where it was written in the declared direction
    /// onto an anchor kind that declares a scope. A target that does not
    /// normalize matches nothing: the commit that wrote it already failed a
    /// relation rule.
    fn reached_before<'v>(
        &self,
        view: &CorpusView<'v>,
        scope: &'v [Reach],
    ) -> BTreeMap<&'v str, BTreeSet<&'v str>> {
        let priors = view
            .committed()
            .iter()
            .map(|entry| (entry.path, entry.facets))
            .chain(
                view.departed()
                    .iter()
                    .map(|entry| (entry.path, entry.facets)),
            );
        let roots = view.roots().unwrap_or_default();
        let mut candidates: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
        let admits = self.admits();
        for (document, facets) in priors {
            // The prior version's own kind. A version the taxonomy cannot
            // classify counts toward every entry, as before kind lists.
            let kind = headwater_census::resolve::resolve(document, facets, self.taxonomy)
                .kind()
                .map(str::to_string);
            let declared = headwater_graph::edges::declared_targets(
                facets,
                self.relations_facet,
                self.declarations,
            );
            for entry in declared {
                if entry.direction != Direction::AsDeclared
                    || entry.relation.family.as_deref() != Some("governance")
                {
                    continue;
                }
                for raw in &entry.raws {
                    // `{root}` first, from the roots the current edges were
                    // bound under, and then the normal form, as the resolver
                    // reads a current target (HW-DR-0074, #2497). A `{root}`
                    // that is misplaced, or that stands for several roots, and
                    // a `{root:<id>}` that names no root, match nothing. A
                    // `{consumer}` comes off in the same call (HW-DR-0210).
                    let Ok((filled, _)) = headwater_graph::anchors::fill_target(raw, roots) else {
                        continue;
                    };
                    let Ok(normalized) = headwater_graph::anchors::normalize(&filled) else {
                        continue;
                    };
                    let pattern = Pattern::new(&normalized);
                    for reach in scope.iter().filter(|reach| {
                        entry.relation.to.contains(&reach.anchor_kind)
                            && kind
                                .as_deref()
                                .is_none_or(|kind| reach.admits(kind, &admits))
                    }) {
                        for path in reach.entries.iter().filter(|path| pattern.matches(path)) {
                            candidates
                                .entry(path.as_str())
                                .or_default()
                                .insert(document);
                        }
                    }
                }
            }
        }
        candidates
    }
}

/// Each document, as a code span, joined with commas.
fn listed(documents: &BTreeSet<&str>) -> String {
    documents
        .iter()
        .map(|document| format!("`{document}`"))
        .collect::<Vec<_>>()
        .join(", ")
}

/// The pattern that matches every file under a unit's folder.
pub(crate) fn folder_glob(folder: &str) -> String {
    match folder {
        "." => "**".to_string(),
        folder => format!("{folder}/**"),
    }
}

pub(crate) fn patterns_of(admitting: &[&Reach]) -> String {
    admitting
        .iter()
        .map(|reach| format!("`{}`", reach.pattern))
        .collect::<Vec<_>>()
        .join(", ")
}

impl CorpusCheck for Ungoverned<'_> {
    const RULE: &'static str = self::RULE;
    /// The second edition: the rule reads the prior version of each document
    /// the change carries, and reports a file the change left with no
    /// governance edge. A verdict cached by the first edition over a change
    /// that narrowed a document did not read that prior.
    ///
    /// The third edition reads a scope entry's `reached_by` list (#2459): an
    /// edge, or a prior entry, counts toward a listed entry only where its
    /// document's kind is admitted. A verdict cached by the second edition
    /// counted an edge from any kind.
    ///
    /// The fourth edition reads a scope entry's `marker` (#2460): under it, a
    /// folder that nothing reaches is one finding and not one per file, and a
    /// file added to such a folder that stood before the change is old debt.
    /// A verdict cached by the third edition read every file alone.
    ///
    /// The fifth edition fills the `{root}` of a prior governance target from
    /// the corpus roots before it normalizes it, as the resolver fills a
    /// current one (#2497). A verdict cached by the fourth edition read a
    /// prior `{root}` target as a literal folder, so it matched nothing.
    ///
    /// The sixth edition reads a prior `{root:<id>}` target from the root that
    /// has that identifier (#2842, HW-DR-0207). A verdict cached by the fifth
    /// edition read it as a literal folder.
    ///
    /// The seventh edition reads a prior target that opens with `{consumer}`
    /// without that mark (#2988, HW-DR-0210). A verdict cached by the sixth
    /// edition read it as a literal folder.
    ///
    /// Raise the rule version when a rule's behavior changes.
    const VERSION: u32 = 7;
    /// The paths the change adds, and the prior version of each document it
    /// carries. A run with no change has neither, and the runner skips the
    /// instance with the reason [the check layer](../../../../docs/spec/check-layer.md) fixes.
    const NEEDS_PRIOR: bool = true;
    /// The edges, for the reach test, and the scope the graph build walked.
    const NEEDS_GRAPH: bool = true;

    fn evaluate(&self, view: &CorpusView<'_>) -> Outcome {
        let (Some(edges), Some(scope)) = (view.edges(), view.scope()) else {
            return Outcome::Passed;
        };
        // The reach of each scope entry, once, rather than one walk of every
        // edge for each path. Per entry and not per anchor kind, because an
        // entry's list decides which edges satisfy it (#2459).
        let reached: Vec<BTreeSet<&str>> = scope
            .iter()
            .map(|reach| {
                headwater_graph::scope::governed(edges, self.declarations, reach, self.admits())
            })
            .collect();
        // The units of each entry that declares a marker, once, with the one
        // per-file test of this rule deciding whether a unit is reached
        // (#2460).
        let governed = |path: &str| Self::ungoverned(path, scope, &reached).is_none();
        let units: Vec<BTreeMap<String, Unit<'_>>> = scope
            .iter()
            .map(|reach| {
                reach
                    .units(governed)
                    .into_iter()
                    .map(|unit| (unit.path.clone(), unit))
                    .collect()
            })
            .collect();
        let unit_of = |path: &str| Self::unit_of(path, scope, &units);
        let added: BTreeSet<&str> = view.added().iter().copied().collect();
        let mut findings = Vec::new();
        let (line, column) = at(None);
        // A unit that nothing reaches and whose marker the change adds, with
        // the entry that marks it and the count of files the change added there.
        let mut new_units: BTreeMap<&str, (&Unit<'_>, &Reach, usize)> = BTreeMap::new();
        for path in view.added() {
            let Some(admitting) = Self::ungoverned(path, scope, &reached) else {
                continue;
            };
            if let Some((unit, reach)) = unit_of(path).filter(|(unit, _)| !unit.reached) {
                // A unit that stood before the change with nothing reaching it
                // is old debt at unit grain, as a file that stood ungoverned
                // is at file grain: no finding.
                if added.contains(unit.marker_file().as_str()) {
                    new_units
                        .entry(unit.path.as_str())
                        .or_insert((unit, reach, 0))
                        .2 += 1;
                }
                continue;
            }
            let patterns = patterns_of(&admitting);
            findings.push(Finding {
                rule: RULE,
                severity: Severity::Warn,
                obligation: None,
                path: (*path).to_string(),
                line,
                column,
                message: format!(
                    "This change adds `{path}`, which the governed scope {patterns} admits, and \
                     no governance edge reaches it"
                ),
                remediation: format!(
                    "Add a `governs` entry that names `{path}`, or a pattern that matches it, to \
                     the document that states what it does. If the file is outside what the \
                     corpus means to govern, narrow the scope pattern instead"
                ),
                patch: None,
            });
        }
        for (unit, reach, count) in new_units.values() {
            let folder = &unit.path;
            let patterns = patterns_of(&[reach]);
            let files = match count {
                1 => "1 file".to_string(),
                more => format!("{more} files"),
            };
            findings.push(Finding {
                rule: RULE,
                severity: Severity::Warn,
                obligation: None,
                path: folder.clone(),
                line,
                column,
                message: format!(
                    "This change adds the folder `{folder}`, which holds `{marker}`, with \
                     {files} that the governed scope {patterns} admits, and no governance edge \
                     reaches any file of it",
                    marker = unit.marker
                ),
                remediation: format!(
                    "Add a `governs` entry that names `{glob}`, or a pattern that matches a file \
                     of it, to the document that states what the folder does. If the folder is \
                     outside what the corpus means to govern, narrow the scope pattern instead",
                    glob = folder_glob(folder)
                ),
                patch: None,
            });
        }
        // The removal half. A path the change adds did not stand before it,
        // and the loop above has already reported it if no edge reaches it.
        let mut lost_units: BTreeMap<&str, (&Unit<'_>, &Reach, BTreeSet<&str>)> = BTreeMap::new();
        for (path, documents) in self.reached_before(view, scope) {
            if added.contains(path) {
                continue;
            }
            let Some(admitting) = Self::ungoverned(path, scope, &reached) else {
                continue;
            };
            if let Some((unit, reach)) = unit_of(path).filter(|(unit, _)| !unit.reached) {
                if !new_units.contains_key(unit.path.as_str()) {
                    lost_units
                        .entry(unit.path.as_str())
                        .or_insert((unit, reach, BTreeSet::new()))
                        .2
                        .extend(documents);
                }
                continue;
            }
            let patterns = patterns_of(&admitting);
            let documents = listed(&documents);
            findings.push(Finding {
                rule: RULE,
                severity: Severity::Warn,
                obligation: None,
                path: path.to_string(),
                line,
                column,
                message: format!(
                    "This change leaves `{path}`, which the governed scope {patterns} admits, \
                     with no governance edge: {documents} reached it before the change"
                ),
                remediation: format!(
                    "Restore a `governs` entry that names `{path}`, or a pattern that matches \
                     it, in the document that states what it does. If the file is outside what \
                     the corpus means to govern, narrow the scope pattern instead"
                ),
                patch: None,
            });
        }
        for (unit, reach, documents) in lost_units.values() {
            let folder = &unit.path;
            let patterns = patterns_of(&[reach]);
            let documents = listed(documents);
            findings.push(Finding {
                rule: RULE,
                severity: Severity::Warn,
                obligation: None,
                path: folder.clone(),
                line,
                column,
                message: format!(
                    "This change leaves the folder `{folder}`, which holds `{marker}` and which \
                     the governed scope {patterns} admits, with no governance edge onto any file \
                     of it: {documents} reached it before the change",
                    marker = unit.marker
                ),
                remediation: format!(
                    "Restore a `governs` entry that names `{glob}`, or a pattern that matches a \
                     file of it, in the document that states what the folder does. If the \
                     folder is outside what the corpus means to govern, narrow the scope pattern \
                     instead",
                    glob = folder_glob(folder)
                ),
                patch: None,
            });
        }
        Outcome::failed(findings)
    }
}
