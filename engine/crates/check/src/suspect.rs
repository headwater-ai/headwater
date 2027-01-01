// SPDX-License-Identifier: Apache-2.0
//! A Graph-origin check: an edge names its target at the revision the edge was
//! verified against.
//!
//! # The gap this closes
//!
//! [Distribution and federation](../../../../docs/spec/distribution-and-federation.md#upstream-awareness)
//! states the rule: "A snapshot pin reports drift on each affected edge, and
//! not only on the pin. A snapshot carries the upstream identity and revision
//! of every item in it, so an advance says which items changed. Every edge into
//! a changed item is then a finding until a person re-verifies it. Requirements
//! practice reached the same mechanism and calls such an edge *suspect*."
//!
//! Everything that sentence needs was already written down and nothing read it
//! together. The importer records `verified_revision` on every edge it writes,
//! and the snapshot records the revision each item is at now. This rule is the
//! comparison, and it is the whole computation.
//!
//! # A `governs` edge ages on the same comparison
//!
//! #946 fixed a hook, and six documents that govern it stayed wrong with no
//! report, because this rule read only a relation an importer writes and the
//! `source-tree` resolver answered no revision. The governs evaluation's
//! "Aging" section is the design: an edge records a digest of what it reached,
//! and a later run compares it against the bytes that are there now.
//! [`headwater_graph::anchors::tree_revision`] is that digest, so the rule
//! below needed no second comparison, only a wider denominator and the
//! message a working tree is owed rather than a snapshot's.
//!
//! # The report is at the origin
//!
//! A proposal against the whole snapshot names a file, and this names the
//! document whose author can act, at the entry of the `relations:` block that
//! carries the edge. That is [the assurance model](../../../../docs/spec/assurance-model.md#absence-is-a-finding-class-of-its-own)'s
//! report-at-the-origin rule, and it is why the drift report is a check-layer
//! output rather than a verb of its own.
//!
//! # What it cannot read, and what that forced
//!
//! `headwater-import` depends on this crate, so this crate can never read a
//! snapshot. The revision therefore has to reach the rule off the graph, which
//! is why `headwater_graph::anchors::Binding::Resolved` and
//! `headwater_graph::Target::Anchor` carry one. That is the same change
//! [#160](https://github.com/headwater-ai/headwater/issues/160) demands of the
//! cache key: `Target::resolution()` is the derived `Debug`, so a revision the
//! type carries is a revision the key names, and a cached verdict about an edge
//! cannot survive the advance that falsifies it.
//!
//! # The denominator
//!
//! Every relation the taxonomy declares with `created_by: import`, and every
//! relation whose `to` names an anchor kind. The first set is the edges an
//! importer writes a `verified_revision` onto. The second is the edges whose
//! target a resolver can state a revision for, which is `governs` in the
//! standard package and every relation a corpus declares onto a `code_path`.
//! A relation outside both reaches only documents, and a document target holds
//! no revision, so an instance over one would report a denominator of edges
//! that could never be suspect. A relation inside the second set can still
//! admit a document as well, and the instances over those edges are skipped
//! (see below). Declaration-driven, so a new relation produces
//! its instances with no code here, which is the property [`crate::target`]
//! states as its own.
//!
//! The instance exists for an edge that is not suspect as well as for one that
//! is. A rule whose instances are only its findings reports a count that reads
//! as its own denominator.
//!
//! # The three silences, and the reports an edge with no digest gets
//!
//! An edge with no recorded revision passes, with one exception below. A
//! person who types an entry by hand records nothing to compare, and every
//! `governs` entry this corpus held when the rule widened was such an entry.
//!
//! An edge whose resolver offered no revision passes. A snapshot and the
//! source tree offer one. Every other resolver has no such notion. A rule must
//! not invent a comparison a resolver did not offer.
//!
//! **A literal that names a directory is reported, not passed.** The source
//! tree takes no digest of one (see
//! [`headwater_graph::anchors::tree_revision`]), so the edge could never go
//! suspect, and an author who wrote it would not learn that from a silence.
//! The rule reports it at `Info` on every run, and names `<literal>/**` as
//! the remedy. It offers no patch, because that remedy widens what the edge
//! reaches ([HW-OBL-0104](../../../../docs/obligations/0104-a-governs-edge-reaches-the-path-it-names-and-nothing.md)).
//! A list member that names a directory is reported the same way, in one
//! finding per entry that names each such member, because one directory
//! member leaves the whole list without a digest (#1104).
//!
//! **An edge that reaches only named pipes, sockets or devices is reported
//! too.** The source tree never opens one (#1269), so such an edge has no
//! digest and could never go suspect either. The rule reports it at `Info`,
//! and names the regular files the document governs as the remedy, or the
//! removal of the entry (#1333). It names no `/**`, because `/**` after such a
//! path names nothing. An edge over its own document and a pipe is such an
//! edge, because the digest leaves the document out, and its report says so
//! (#2982). An edge whose entries hold another regular file beside a pipe
//! has a digest over the regular files, and the count a moved digest reports
//! is the count of those files.
//!
//! A target that is not an anchor passes, and a document target is skipped
//! with its reason. A document holds no revision, and an unbound target is
//! [`crate::target`]'s. The skip is there because instantiation is per
//! relation, so a relation that admits both a document and an anchor has an
//! instance over each of its document edges, and a pass there would count an
//! edge that could never be suspect.
//!
//! **The exception is an unrecorded edge on a document the change
//! re-verified.** The change states that its author has just re-read the
//! document (see below), and the rule reports at `Info` with a patch that
//! records the digest the edge reaches now. Only where the relation declares
//! `verified_revision`, because [the taxonomy model](../../../../docs/spec/taxonomy-model.md) makes an attribute the relation does
//! not declare a finding. That patch is the one way a digest is recorded
//! without typing it.
//!
//! # When a fix is offered, and why the change decides it
//!
//! A patch that writes `verified_revision` records a verification. So it is
//! offered only where the run's change states that one happened. Each edge
//! carries its own `verified_revision`, so the statement is about one edge,
//! and a suspect edge is offered the patch in one of two ways (#1520):
//!
//! - The change re-verified the document that declares the edge, and it names
//!   the edge's target. The document is re-verified when the change names it
//!   in a `verified` line, adds it, or moves its freshness facet
//!   (`last_verified` in the standard package) to a later date than it held
//!   before. A facet that moved to an earlier date states nothing: a base
//!   revision ahead of the working tree shows a document whose facet only
//!   the base moved forward that way, and nobody re-read it (#2530).
//!   The target is named when an `added` or a `prior` line names the target
//!   as the entry writes it, or a path that a pattern of the target matches.
//!   That path may be a file the change deleted.
//! - A `verified\t<document>\t<target>` line names the edge. That states the
//!   re-reading of this one edge, whatever the change says about the rest of
//!   the document.
//!
//! On any other edge the finding carries its remedy as prose and no patch,
//! because `headwater check --fix` would then record a verification nobody
//! performed.
//!
//! A list target takes the patch under the same two gates as a single one.
//! The patch carries the list's members, and the splice finds the entry
//! member for member and writes it back in the mapping form, so a bare
//! `- [a, b]` becomes `- to: [a, b]` with the stamp beside it (#2016). Where
//! the relation declares no `verified_revision`, no patch is offered, and the
//! remedy of a moved digest says so rather than naming a `--fix` that writes
//! nothing. An unrecorded edge that a `verified` line names under such a
//! relation is reported at `Info` with the same reason, because that line
//! asked for a stamp (#1674).
//!
//! # The baseline stamp, which records no reading
//!
//! `headwater check --baseline` is the one route to a stamp with no stated
//! reading (#2016). The owner ruled on 2026-11-22 that a corpus may take a
//! first digest on every edge at once, if that stamp stays distinguishable
//! from one that records a reading. So in a run that asks for it, each edge
//! that recorded no digest, that is declared in place, whose resolver is
//! `source-tree` and states a digest, and whose relation declares both
//! `verified_revision` and `verified_as`, is reported at `Info` with a patch
//! that writes the digest and `verified_as: baseline`. An edge that the
//! change states was re-read takes the reading stamp under the gates above
//! instead, with no marker. Where the relation declares `verified_revision`
//! and not `verified_as`, the finding has no patch and says why. The request
//! is a line of the cache key beside the change's statements.
//!
//! The marker stays on the edge until a reading replaces the stamp. A reading
//! stamp leaves out `verified_as`, so a re-read edge loses it, and a moved
//! digest on an edge that still carries it says that the recorded digest was
//! a baseline that records no reading. The reading stamp replaces the
//! baseline whether or not the digest moved, under the gate of a moved
//! digest: a `verified` line that names the edge, or a re-verified document
//! whose change names the target. A re-verified document alone gives an
//! unrecorded edge its first digest and leaves a baseline marked, because the
//! marker comes off only on a claim that a person read this edge (#2076).
//!
//! Before #1259 the clock decided: a document whose freshness facet was at or
//! after the run's date was stamped. That stamped every document that any
//! merge of the day had re-verified, whatever the change in hand had read, and
//! the same tree was fixable on one date and not on the next. The target alone
//! does not decide either. A change that edits a governed file makes every
//! edge onto it suspect, and a stamp on those edges is the unread stamp this
//! rule exists to refuse. So the target counts only on a document the change
//! re-verified.
//!
//! The declarer alone does not decide either, since #1520. A moved
//! `last_verified` stamped every suspect edge of the document, and so HW-PD-0020
//! was stamped onto a `ci.yml` its author never re-read (#1484). The edge line
//! covers the one honest case that the target misses: an author who re-reads a
//! document whose edge went suspect in an earlier change, and whose change
//! carries the document and not the target.
//!
//! The `Info` patch over an unrecorded edge keeps the document gate, or an
//! edge line. It records the first digest of an edge that never had one, and
//! re-stamps nothing that was suspect, and an added document's edges are the
//! common source of it: its author wrote every entry.
//!
//! The `verified` line is the route for a second change on one day (#1376).
//! The first change of the day set the facet to today, so the second cannot
//! move it, and before this line the author had no way to state the
//! re-reading. Any edit to the declaring document does not count as one,
//! because a typo fixed a month later would then stamp edges that nobody
//! re-read.
//!
//! The patch is a [`crate::Patch::Half`] with
//! the edge's attributes, which `headwater_scaffold::write::splice` writes
//! over the entry that names the target and reads back. It turns a bare entry
//! into the mapping form, and keeps every other attribute the entry had. An
//! entry with an attribute that is not a scalar gets no patch, because the
//! splice writes scalar attributes only.
//!
//! The remedy follows the patch. Where the splice can write the entry, the
//! remedy names `headwater check --fix --change`, whether or not this run's
//! change stated the re-reading, because that is the route that records it.
//! Where the splice cannot, the remedy names the hand edit and the digest to
//! copy, and says why `--fix` does not apply. Before #1631 every moved digest
//! named `--fix`, and on a list target that command wrote nothing.
//!
//! # A run with a change says whether this change is the one that moved it
//!
//! A moved digest reads the same in a commit hook whose change edits the
//! governed file and in one whose change edits something else, and the two
//! ask for different acts. In the first the author just edited what the edge
//! reaches, and re-reading the document is part of this change. In the second
//! the digest moved in an earlier change that nobody re-read against, and the
//! route to a stamp is `--verified-edge`, because this change carries nothing
//! the pattern matches ([the `headwater change` contract](../../../../docs/interfaces/headwater-change.md)).
//! So where the run carries a change, the message ends with which case it is,
//! and the remedy names the route that fits. A run with no change says
//! neither, because it has nothing to compare against. The manifest already
//! names every changed path, documents and not (the `target` half of what the
//! change states about an edge), so the engine runs no version control command
//! to learn it.

use crate::change::Prior;
use crate::finding::{at, Finding, Severity};
use crate::instance::Outcome;
use crate::scope::{EdgeCheck, EdgeUnit, EdgeView};
use crate::shape::Shape;
use crate::Patch;
use headwater_graph::declarations::Relation;
use headwater_graph::edges::{BASELINE, VERIFIED_AS, VERIFIED_REVISION};
use headwater_graph::{Declarations, Direction, Edge, Target};

pub const RULE: &str = "relation.target.suspect";

/// A group with no half at all, which the instantiation never produces. As
/// [`crate::target`]: recorded rather than panicked on.
const NO_HALF: &str = "the entry carries no declared half";

/// Why an instance over an edge onto a document decides nothing.
const DOCUMENT_TARGET: &str =
    "the target is a document, which holds no revision for an edge to be verified against";

/// The resolver whose revision is a digest of working-tree bytes.
const SOURCE_TREE: &str = "source-tree";

/// The check, generated from the relation declarations that can carry a
/// revision.
pub struct Suspect<'a> {
    /// Every relation whose `created_by` is `import`, and every relation whose
    /// `to` names an anchor kind. See the module comment.
    declared: Vec<&'a Relation>,
    /// The facet that carries the freshness role, which says when a person
    /// last re-read the document. Nothing where the taxonomy declares none,
    /// and then no fix is ever offered.
    freshness: Option<&'a str>,
}

impl<'a> Suspect<'a> {
    pub fn over(declarations: &'a Declarations, shape: &'a Shape) -> Self {
        Suspect {
            declared: revisable(declarations),
            freshness: freshness_facet(shape),
        }
    }
}

/// Every relation whose `created_by` is `import`, and every relation whose
/// `to` names an anchor kind: the relations that can carry a revision. This
/// rule and [`crate::body_changed`] instantiate over the same set (#2020).
pub(crate) fn revisable(declarations: &Declarations) -> Vec<&Relation> {
    declarations
        .relations
        .iter()
        .filter(|relation| {
            relation.created_by.as_deref() == Some("import")
                || relation
                    .to
                    .iter()
                    .any(|kind| declarations.anchor(kind).is_some())
        })
        .collect()
}

/// The facet that carries the freshness role, and nothing where the taxonomy
/// declares none.
pub(crate) fn freshness_facet(shape: &Shape) -> Option<&str> {
    shape
        .facet_in_role("freshness")
        .map(|facet| facet.name.as_str())
}

/// Whether the run's change states that the document that declared this
/// edge was re-verified: the change names it in a `verified` line, adds
/// it, or moves its freshness facet, named by `freshness`, to a later date
/// than the prior version held, or gives it a value where the prior version
/// had none. No change, a change that does not carry the document, a prior
/// version this engine could not read, and a facet that moved to an earlier
/// date all state nothing (#2530). Where either value is not a date, any
/// difference counts, as it did before. See the module comment.
///
/// One function, so that this rule and [`crate::body_changed`] cannot
/// disagree about what a stated re-reading is (#2020).
pub(crate) fn re_verified(freshness: Option<&str>, view: &EdgeView<'_>) -> bool {
    // The change states it with a `verified` line, whatever the prior
    // version says. This is the route for a second change on one day,
    // whose facet already reads today and so cannot move (#1376).
    if view.declarer_verified() {
        return true;
    }
    let Some(facet) = freshness else {
        return false;
    };
    match view.declarer_prior() {
        Some(Prior::Added) => true,
        Some(Prior::Committed { facets: before, .. }) => {
            let now = view
                .declarer_facets()
                .and_then(|facets| self::freshness(facets, facet));
            now.is_some_and(|now| moved_forward(self::freshness(before, facet), now))
        }
        Some(Prior::Unchanged) | None => false,
    }
}

impl EdgeCheck for Suspect<'_> {
    const RULE: &'static str = self::RULE;
    /// See [`crate::scope::EdgeCheck::VERSION`]. 2: the denominator
    /// widened to every relation onto an anchor kind, and the rule reads the
    /// clock (#952). 3: a literal that names a directory is reported rather
    /// than passed, so a verdict cached at 2 over such an edge is stale. 4: a
    /// list with a directory member is reported rather than passed, so a
    /// verdict cached at 3 over such an edge is stale (#1104). 5: a literal
    /// with no digest whose entry is not a directory passes rather than being
    /// reported as one, so a verdict cached at 4 over such an edge is stale.
    /// That is a socket, a device, an unreadable file or a gone entry, since a
    /// named pipe never finished at 4 (#1269).
    ///
    /// 6: the fix, and the `Info` report over an unrecorded edge, are decided
    /// by the change rather than by the clock, so a verdict cached at 5 on a
    /// document verified today is stale (#1259).
    ///
    /// 7: a moved digest over a pattern counts the regular files the digest
    /// covers rather than every entry the pattern matched, so a message
    /// cached at 6 over a set that holds a named pipe, a socket or a device
    /// states the wrong count. An edge whose entries are all such files is
    /// reported rather than passed (#1333).
    ///
    /// 8: a change can state a re-verification with a `verified` line, and a
    /// document it names is offered the fix whatever its freshness facet
    /// reads. The key holds the statement, and a verdict cached at 7 was
    /// keyed without it (#1376).
    ///
    /// 9: a re-verified document is offered the fix over a moved digest only
    /// on an edge whose target the change names, or that a
    /// `verified\t<document>\t<target>` line names. The key holds both
    /// statements, and a verdict cached at 8 stamped every edge of the
    /// document (#1520).
    ///
    /// 10: an entry that `--fix` cannot write, such as a list target, is told
    /// to set `verified_revision` by hand rather than to run `--fix`, so a
    /// verdict cached at 9 over such an entry names a command that writes
    /// nothing (#1631).
    ///
    /// 11: in a run with a change, a moved digest says whether this change
    /// names what the entry reaches or the digest moved in an earlier change,
    /// and the remedy names `--verified-edge` in the second case. The key
    /// already holds the statement and the prior, so a verdict cached at 10
    /// differs only in its text.
    ///
    /// 12: a run with `--baseline` offers a stamp marked `verified_as:
    /// baseline` on an unrecorded edge, a reading stamp drops that marker, and
    /// a moved digest on a baseline stamp says so. The key holds the request,
    /// and a verdict cached at 11 was keyed without it (#2016).
    ///
    /// 13: a stated re-reading of an edge stamped as a baseline whose digest
    /// has not moved is offered the reading stamp, which drops the marker; a
    /// verdict cached at 12 over such an edge passed with no patch (#2076).
    ///
    /// 14: each file a `source-tree` digest covers is hashed in LF form where
    /// it is text, and a stamp in the earlier form over today's bytes passes
    /// at `Info` with a patch that rewrites it (#2277). A verdict cached at 13
    /// read every CRLF file byte for byte.
    ///
    /// 15: a freshness facet that moved to an earlier date states no
    /// re-reading, so the change earns no stamp by it (#2530). A verdict
    /// cached at 14 over such a document carries the patch.
    ///
    /// 16: a `source-tree` digest leaves out the document that declares the
    /// edge, and a change that carries that document alone names no target
    /// (#2982). A verdict cached at 15 over an edge that matches its own
    /// document reports a stamp that `--fix` had just written.
    ///
    /// Raise the rule version when a rule's behavior changes.
    const VERSION: u32 = 16;
    /// The change decides the fix, and the clock decides nothing (#1259).
    const NEEDS_CLOCK: bool = false;
    /// The fix is offered only on a document the change re-verified, so the
    /// version of that document before the change is an input, and it has to
    /// be in the key.
    const NEEDS_DECLARER_PRIOR: bool = true;
    /// As [`crate::target`]: an anchor target has no far document, so there is
    /// no pair to group two halves into.
    const UNIT: EdgeUnit = EdgeUnit::Entry;

    fn instantiates(&self, relation: &str) -> bool {
        self.declared.iter().any(|known| known.name == relation)
    }

    fn evaluate(&self, view: &EdgeView<'_>) -> Outcome {
        let Some(edge) = view.declared_half().or_else(|| view.inverse_half()) else {
            return Outcome::Skipped(NO_HALF.to_string());
        };
        // The one name each message of this rule gives the declaring document.
        let id = edge.source.name();

        let (revision, resolver, patterns) = match &edge.target {
            Target::Anchor {
                revision,
                resolver,
                patterns,
                ..
            } => (revision, resolver, patterns),
            // A relation that admits a document and an anchor, `traces_to` in
            // the standard package, has an instance over each of its document
            // edges too. It is skipped with the reason rather than passed, so
            // that the count of instances this rule passed is a count of edges
            // that could have gone suspect.
            Target::Document { .. } => return Outcome::Skipped(DOCUMENT_TARGET.to_string()),
            _ => return Outcome::Passed,
        };

        // A fix writes `verified_revision`, so it is offered only where the
        // relation declares that attribute: the taxonomy model (docs/spec/taxonomy-model.md) makes an undeclared one a
        // finding, and a fix must not write what a later rule refuses.
        let declares_attribute = |name: &str| {
            self.declared
                .iter()
                .find(|known| known.name == view.relation())
                .is_some_and(|known| known.attributes.iter().any(|a| a == name))
        };
        let declares = declares_attribute(VERIFIED_REVISION);
        // A baseline stamp writes the marker beside the digest, so it is
        // offered only where the relation declares both (#2016).
        let marks = declares && declares_attribute(VERIFIED_AS);
        // A `verified` line that names this edge states its re-reading on its
        // own, whatever the change says about the rest of the document.
        let re_verified = re_verified(self.freshness, view);
        // The gate of the `Info` patch over an unrecorded edge, which records
        // a first digest and re-stamps nothing that was suspect.
        let restated = declares && (re_verified || view.edge_verified());
        // The gate of the patch over a moved digest, which re-stamps an edge
        // that was suspect: the document re-verified and its target named by
        // the change, or the edge named by a `verified` line (#1520).
        let stamped = declares && ((re_verified && view.target_named()) || view.edge_verified());
        let (line, column) = at(Some(edge.span));
        let finding = |severity, message, remediation, patch| Finding {
            rule: self::RULE,
            severity,
            obligation: None,
            path: edge.source.path.clone(),
            line,
            column,
            message,
            remediation,
            patch,
        };

        let Some(current) = revision.get() else {
            // The source tree binds a literal that names a directory and gives
            // it no digest (see `tree_revision`), so such an edge could never go
            // suspect. That is reported rather than passed, with the wildcard
            // that does carry a digest as the remedy. No patch: the remedy
            // widens what the edge reaches, which is the author's to decide.
            // An edge whose entries are all named pipes, sockets or devices
            // has no digest either, because the source tree opens none of
            // them (#1269), so it is reported too, with no `/**` remedy,
            // because `/**` after such a path names nothing (#1333). Every
            // other edge with no revision keeps its silence. A list with one
            // directory member has no digest either (#1104), and gets one
            // finding that names every such member.
            let members = directory_members(resolver, patterns);
            // The document itself is a regular file the entry names, and the
            // digest leaves it out, so the report says so (#2982).
            let reaches_own = edge.left_out().is_some_and(|own| {
                patterns
                    .iter()
                    .any(|member| member.matched.iter().any(|path| path == own))
            });
            return match (patterns.as_slice(), members.as_slice()) {
                (_, []) if resolver == SOURCE_TREE && revision.names_no_regular_file() => {
                    Outcome::failed_with(finding(
                        Severity::Info,
                        no_regular_file(id, &edge.name, &edge.raw_target, reaches_own),
                        "name the regular files the document governs, or remove this entry if it \
                         governs none"
                            .to_string(),
                        None,
                    ))
                }
                (_, []) => Outcome::Passed,
                ([_], [literal]) => Outcome::failed_with(finding(
                    Severity::Info,
                    directory(id, &edge.name, literal),
                    format!(
                        "write `{literal}/**` to govern the entries under it, which carries a \
                         digest this rule compares, or name the one file the document governs"
                    ),
                    None,
                )),
                (_, members) => Outcome::failed_with(finding(
                    Severity::Info,
                    directories(id, &edge.name, &edge.raw_target, members),
                    format!(
                        "write {} in the list to govern the entries under each directory, which \
                         carries a digest this rule compares, or name the files the document \
                         governs",
                        spoken(members.iter().map(|member| format!("`{member}/**`")))
                    ),
                    None,
                )),
            };
        };

        if edge.verified_revision().is_none() {
            // A `verified` line that names this edge asks for a stamp, and a
            // relation that declares no `verified_revision` cannot take one.
            // The line's author is told why nothing was written, where before
            // the run said only that no finding carried a patch (#1674). A
            // re-verified document alone asks for no stamp on each of its
            // edges, so it keeps its silence here.
            if !declares && view.edge_verified() && resolver == SOURCE_TREE {
                return Outcome::failed_with(finding(
                    Severity::Info,
                    unstampable(id, &edge.name, &edge.raw_target, current),
                    format!(
                        "`{}`{UNDECLARED}; declare `{VERIFIED_REVISION}` on that relation in the \
                         taxonomy to record a stamp on its edges, or leave this edge unstamped",
                        view.relation()
                    ),
                    None,
                ));
            }
            if resolver != SOURCE_TREE {
                return Outcome::Passed;
            }
            // A run that asked for a baseline stamps each unrecorded edge that
            // no statement of the change says was re-read, and marks the stamp
            // so it is never read as a reading (#2016). An edge the change
            // states was re-read takes the reading stamp below instead.
            if !restated && view.baseline() && declares {
                if !marks {
                    return Outcome::failed_with(finding(
                        Severity::Info,
                        unbaselined(id, &edge.name, &edge.raw_target, current),
                        format!(
                            "`{}` declares no `{VERIFIED_AS}`, so `headwater check --fix                              --baseline` cannot mark a stamp here as a baseline; declare                              `{VERIFIED_AS}` on that relation in the taxonomy, or record a                              reading with `--change`",
                            view.relation()
                        ),
                        None,
                    ));
                }
                let Some(patch) = baselining(edge, current) else {
                    return Outcome::Passed;
                };
                return Outcome::failed_with(finding(
                    Severity::Info,
                    unbaselined(id, &edge.name, &edge.raw_target, current),
                    format!(
                        "run `headwater check --fix --baseline` to record `{VERIFIED_REVISION}:                          {current}` and `{VERIFIED_AS}: {BASELINE}` on this entry, so that a                          later change to what it reaches is reported; the stamp records no                          reading"
                    ),
                    Some(patch),
                ));
            }
            // The one report an unrecorded edge gets. See the module comment.
            if !restated {
                return Outcome::Passed;
            }
            let Some(patch) = recording(edge, current) else {
                return Outcome::Passed;
            };
            return Outcome::failed_with(finding(
                Severity::Info,
                unrecorded(id, &edge.name, &edge.raw_target, current),
                format!(
                    "run `headwater check --fix` with the same `--change` to record \
                     `{VERIFIED_REVISION}: {current}` on this entry, so that a later change to \
                     what it reaches is reported"
                ),
                Some(patch),
            ));
        }

        // The comparison is `Edge::suspect_revisions`, which `headwater route`
        // reads too (#953), so the two surfaces name the same edges.
        let Some((verified, current)) = edge.suspect_revisions() else {
            // An unmoved digest that is a baseline still takes the reading
            // stamp when the change states this edge was re-read, so the
            // marker comes off whether or not the target moved. The gate is
            // `stamped`, the one a moved digest takes: a re-verified document
            // alone does not say that a person read this edge (#2076). A
            // snapshot edge states a digest too, and its revision is never
            // fixed here, as on the moved path, so the gate names the source
            // tree.
            if !(edge.verified_as_baseline() && stamped && resolver == SOURCE_TREE) {
                // A stamp in the form an engine before #2277 wrote, over
                // today's bytes: the read-compatibly rule passes it, reports
                // it at `Info`, and the next `--fix` rewrites it.
                let legacy = edge.legacy_stamp().filter(|_| resolver == SOURCE_TREE);
                let Some((recorded, current)) = legacy else {
                    return Outcome::Passed;
                };
                let Some(patch) = reforming(edge, current) else {
                    return Outcome::Passed;
                };
                return Outcome::failed_with(finding(
                    Severity::Info,
                    legacy_form(id, &edge.name, &edge.raw_target, recorded, current),
                    format!(
                        "run `headwater check --fix` to record `{VERIFIED_REVISION}: {current}`, \
                         the same content in the current form; the rewrite records no reading"
                    ),
                    Some(patch),
                ));
            }
            let Some(patch) = recording(edge, current) else {
                return Outcome::Passed;
            };
            return Outcome::failed_with(finding(
                Severity::Info,
                baseline_reread(id, &edge.name, &edge.raw_target, current),
                format!(
                    "run `headwater check --fix` with the same `--change` to record \
                     `{VERIFIED_REVISION}: {current}` on this entry as a reading, which removes \
                     `{VERIFIED_AS}: {BASELINE}`"
                ),
                Some(patch),
            ));
        };

        let reached: usize = {
            let mut union: Vec<&String> = patterns.iter().flat_map(|p| p.matched.iter()).collect();
            union.sort();
            union.dedup();
            union.len()
        };
        let literal = patterns.len() == 1
            && patterns[0].matched.len() == 1
            && patterns[0].matched[0] == patterns[0].pattern;

        // The patch `--fix` would write, which exists only where the splice
        // can find the entry by one scalar `to`. The remedy follows it rather
        // than whether this run stamped the edge, so that an entry `--fix` can
        // never write is never told to run it (#1631).
        let recorded = match resolver == SOURCE_TREE {
            true => recording(edge, current),
            false => None,
        };
        // What the run's change says about the entries this edge reaches.
        // A run with no change states nothing, and so does one whose prior
        // version of the document did not open and that names nothing: the
        // two key alike, and they read alike.
        let carried = view.declarer_prior().is_some()
            || view.declarer_verified()
            || view.target_named()
            || view.edge_verified();
        let under = match (carried, view.target_named()) {
            (false, _) => Under::NoChange,
            (true, true) => Under::Named,
            (true, false) => Under::Unnamed,
        };
        let (message, remediation) = match resolver.as_str() {
            SOURCE_TREE => (
                moved(
                    id,
                    &edge.name,
                    &edge.raw_target,
                    verified,
                    current,
                    match literal {
                        true => Reach::One,
                        // The entries the digest covers, which leaves out a
                        // named pipe, a socket or a device it matched (#1333).
                        false => Reach::Set(revision.covered().unwrap_or(reached)),
                    },
                    under,
                ) + match edge.verified_as_baseline() {
                    // A baseline stamp recorded no reading, so the reader is
                    // told the digest it moved from was never read (#2016).
                    true => BASELINE_MOVED,
                    false => "",
                },
                match (declares, &recorded) {
                    // `--fix` cannot write an attribute the relation does
                    // not declare, so this remedy names the reason and not
                    // `--fix`, where before it named a command that wrote
                    // nothing (#1674).
                    (false, _) => undeclared(current, view.relation()),
                    (true, Some(_)) => reread(current, under),
                    (true, None) => by_hand(current, unwritable(edge)),
                },
            ),
            _ => (
                message(id, &edge.name, &edge.raw_target, verified, current),
                remediation(current),
            ),
        };
        // A snapshot's revision is never fixed here: see `remediation`. A
        // source-tree digest is, on an edge the change states was re-read,
        // because then the verification the patch records is one the author
        // stated. A re-verified document alone does not state it (#1520).
        let patch = match stamped {
            true => recorded,
            false => None,
        };
        Outcome::failed_with(finding(Severity::Warn, message, remediation, patch))
    }
}

/// Each member of a `source-tree` anchor that is one literal pattern, matched
/// only itself, got no digest from the resolver, and is a directory, which
/// [`headwater_graph::anchors::tree_revision`] refuses to digest. One such
/// member leaves a list with no digest over its union too. A literal that
/// names a named pipe, a socket or a device also gets no digest, because the
/// resolver never opens one (#1269), but it is not a directory, and `/**`
/// after it names nothing, so it is not a member here. The rule reports that
/// edge with its own finding instead (#1333). Empty for every other resolver,
/// and for an anchor with no such member.
fn directory_members<'e>(
    resolver: &str,
    patterns: &'e [headwater_graph::edges::PatternMember],
) -> Vec<&'e str> {
    if resolver != SOURCE_TREE {
        return Vec::new();
    }
    patterns
        .iter()
        .filter(|member| {
            member.revision.get().is_none()
                && member.matched.len() == 1
                && member.matched[0] == member.pattern
                && member.revision.names_a_directory()
        })
        .map(|member| member.pattern.as_str())
        .collect()
}

fn directory(id: &str, name: &str, literal: &str) -> String {
    format!(
        "`{id}` declares `{name}: {literal}`, and `{literal}` names a directory, which the source \
         tree takes no digest of, so this edge never goes suspect when what it governs changes"
    )
}

/// An edge over entries none of which is a regular file, in the terms of the
/// document that declares it. `reaches_own` is whether the entry also reaches
/// that document, which is a regular file the digest leaves out (#2982).
fn no_regular_file(id: &str, name: &str, raw: &str, reaches_own: bool) -> String {
    let own = match reaches_own {
        true => " but this document, which the digest leaves out, and beside it only",
        false => ", only",
    };
    format!(
        "`{id}` declares `{name}: {raw}`, and `{raw}` names no regular file{own} a named \
         pipe, a socket or a device, which the source tree never opens, so this edge never goes \
         suspect when what it governs changes"
    )
}

/// [`directory`] for a list: the declaration as written, and each member that
/// names a directory.
fn directories(id: &str, name: &str, raw: &str, members: &[&str]) -> String {
    let verb = match members {
        [_] => "names",
        _ => "each name",
    };
    format!(
        "`{id}` declares `{name}: {raw}`, and {} {verb} a directory, which the source tree takes \
         no digest of, so this edge never goes suspect when what it governs changes",
        spoken(members.iter().map(|member| format!("`{member}`")))
    )
}

/// `a`, `a and b`, or `a, b and c`.
fn spoken(items: impl Iterator<Item = String>) -> String {
    let items: Vec<String> = items.collect();
    match items.split_last() {
        None => String::new(),
        Some((last, [])) => last.clone(),
        Some((last, rest)) => format!("{} and {last}", rest.join(", ")),
    }
}

/// The patch that records `current` on the entry that declared `edge`, and
/// nothing where the splice could not find that entry in the document that
/// holds it or could not carry an attribute the entry already has.
///
/// A list target carries its members, as the author wrote them and in the
/// author's order, so the splice finds the entry member for member. The
/// joined `raw_target` cannot be the identity, because a member may hold a
/// comma itself (#1092). Before #2016 a list got no patch here, so no route
/// ever stamped one.
///
/// The stamp records a reading, so it leaves out a `verified_as` the entry
/// carries: an edge that a change re-reads after a baseline stamp loses the
/// marker (#2016).
fn recording(edge: &Edge, current: &str) -> Option<Patch> {
    stamping(edge, &[(VERIFIED_REVISION, current)])
}

/// The patch that records `current` on the entry that declared `edge` as a
/// baseline, with `verified_as: baseline` beside it, and nothing where
/// [`recording`] would have nothing (#2016).
fn baselining(edge: &Edge, current: &str) -> Option<Patch> {
    stamping(
        edge,
        &[(VERIFIED_REVISION, current), (VERIFIED_AS, BASELINE)],
    )
}

/// The patch that rewrites a stamp in the earlier digest form to `current`,
/// and keeps `verified_as: baseline` where the entry has it, because the
/// rewrite records no reading (#2277).
fn reforming(edge: &Edge, current: &str) -> Option<Patch> {
    match edge.verified_as_baseline() {
        true => baselining(edge, current),
        false => recording(edge, current),
    }
}

/// The patch both stamps share: every other scalar attribute of the entry,
/// then `stamp`. A `verified_revision` or a `verified_as` the entry carries is
/// replaced by what `stamp` names, or dropped where `stamp` names none.
fn stamping(edge: &Edge, stamp: &[(&str, &str)]) -> Option<Patch> {
    if edge.direction != Direction::AsDeclared {
        return None;
    }
    let Target::Anchor { .. } = &edge.target else {
        return None;
    };
    let members = (edge.raw_targets.len() > 1).then(|| edge.raw_targets.clone());
    let mut attributes = Vec::with_capacity(edge.attributes.len() + stamp.len());
    for entry in &edge.attributes {
        if entry.key.value == VERIFIED_REVISION || entry.key.value == VERIFIED_AS {
            continue;
        }
        let scalar = entry.value.value.as_scalar()?;
        attributes.push((entry.key.value.clone(), scalar.text.clone()));
    }
    for (key, value) in stamp {
        attributes.push(((*key).to_string(), (*value).to_string()));
    }
    Some(Patch::Half {
        path: edge.source.path.clone(),
        relation: edge.name.clone(),
        id: edge.raw_target.clone(),
        members,
        attributes,
    })
}

/// How many entries a moved source-tree anchor reaches, and whether that is a
/// count of changed entries.
#[derive(Clone, Copy)]
enum Reach {
    /// A literal path: one entry, so the one that changed.
    One,
    /// A pattern or a list: this many regular files under the digest now, and
    /// the digest does not say how many of them changed. A named pipe, a
    /// socket or a device the pattern matched is not counted (#1333).
    Set(usize),
}

/// What the run's change says about the entries a moved source-tree anchor
/// reaches. See the module comment.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Under {
    /// The run carries no change, so nothing is known about which change
    /// moved the digest.
    NoChange,
    /// An `added` or a `prior` line of the change names an entry the anchor
    /// reaches, so this change edits what the edge reaches.
    Named,
    /// The change names nothing the anchor reaches, so the digest moved in an
    /// earlier change, and this one carries no file for a stamp to ride on.
    Unnamed,
}

/// The clause a moved digest ends with where the edge carries
/// `verified_as: baseline` (#2016).
const BASELINE_MOVED: &str = ". The recorded digest is a baseline, written by `headwater check \
                              --fix --baseline`, and it records no reading of what the entry \
                              reaches";

/// A moved digest, in the terms of the document that declares the edge.
fn moved(
    id: &str,
    name: &str,
    raw: &str,
    verified: &str,
    current: &str,
    reach: Reach,
    under: Under,
) -> String {
    let mut text = match reach {
        Reach::One => format!(
            "`{id}` declares `{name}: {raw}`, which was verified against content `{verified}`, \
             and the 1 entry it reaches has changed since: it now reads `{current}`"
        ),
        Reach::Set(count) => format!(
            "`{id}` declares `{name}: {raw}`, which was verified against content `{verified}`, \
             and the {count} regular {files} it covers now read `{current}`; the digest covers \
             the set, so how many of them changed is not recorded",
            files = match count {
                1 => "file",
                _ => "files",
            }
        ),
    };
    let what = match reach {
        Reach::One => "the entry",
        Reach::Set(_) => "a file it covers",
    };
    match under {
        Under::NoChange => {}
        Under::Named => text.push_str(&format!(". This change names {what}")),
        Under::Unnamed => text.push_str(&format!(
            ". This change names no {}, so the digest moved in an earlier change",
            match reach {
                Reach::One => "entry it reaches",
                Reach::Set(_) => "file it covers",
            }
        )),
    }
    text
}

/// What to do about a moved digest. The route to a stamp depends on whether
/// this change carries what the entry reaches: where it does, re-verifying
/// the document is enough, and where it does not, only an edge line states
/// the re-reading, because each edge carries its own stamp (#1520).
fn reread(current: &str, under: Under) -> String {
    match under {
        Under::Unnamed => format!(
            "re-read what the entry reaches and correct this document where it no longer holds; \
             then write the change with `headwater change <base> <dir> --verified-edge <this \
             document> <this entry>`, and run `headwater check --fix --change <dir>/manifest`, \
             which records `{VERIFIED_REVISION}: {current}` on this entry; a moved \
             `last_verified` alone stamps nothing here, because this change carries no file the \
             digest covers"
        ),
        Under::NoChange | Under::Named => format!(
            "re-read what the entry reaches and correct this document where it no longer holds; \
             then set its `last_verified` to today, write the change with `headwater change \
             <base> <dir>`, and run `headwater check --fix --change <dir>/manifest`, which \
             records `{VERIFIED_REVISION}: {current}` on this entry; where `last_verified` \
             already reads today, pass `--verified <this document>` to `headwater change` instead"
        ),
    }
}

/// What to do about a moved digest on an entry that `--fix` cannot write: an
/// inverse half, or an entry with an attribute that is not a scalar.
/// [`reread`] would name a command that writes nothing there, so this remedy
/// names the hand edit and the digest to copy (#1631). A list target was the
/// common case here until #2016 gave it a patch.
fn by_hand(current: &str, why: &str) -> String {
    format!(
        "re-read what the entry reaches and correct this document where it no longer holds; then \
         set `{VERIFIED_REVISION}: {current}` on this entry by hand, because `headwater check` \
         cannot write that stamp onto an entry {why}"
    )
}

/// Why [`recording`] has no patch for `edge`, as the end of the clause
/// [`by_hand`] writes.
fn unwritable(edge: &Edge) -> &'static str {
    match edge.direction != Direction::AsDeclared {
        true => "that another document declares",
        false => "with an attribute that is not a scalar",
    }
}

/// The clause that says why `--fix` writes no stamp onto an edge whose
/// relation declares no `verified_revision`, after the relation's name.
/// [The taxonomy model](../../../../docs/spec/taxonomy-model.md) makes an attribute the relation does not declare a finding, so a fix
/// must not write one (#1674).
const UNDECLARED: &str =
    " declares no `verified_revision`, so `headwater check --fix` cannot write it here";

/// What to do about a moved digest on an edge whose relation declares no
/// `verified_revision`. Before #1674 this remedy named `--fix`, and the run
/// then said only that no finding carried a patch.
fn undeclared(current: &str, relation: &str) -> String {
    format!(
        "re-read what the entry reaches and correct this document where it no longer holds; \
         `{relation}`{UNDECLARED}, so set `{VERIFIED_REVISION}: {current}` on this entry by hand, \
         or declare `{VERIFIED_REVISION}` on `{relation}` in the taxonomy"
    )
}

/// An unrecorded edge that a `verified` line names, under a relation that
/// declares no `verified_revision`.
fn unstampable(id: &str, name: &str, raw: &str, current: &str) -> String {
    format!(
        "`{id}` declares `{name}: {raw}` with no `{VERIFIED_REVISION}`, and a `verified` line \
         names this edge, so the change states it was re-read, but the content it reaches now, \
         `{current}`, cannot be recorded on it"
    )
}

/// An unrecorded edge in a run that asked for a baseline stamp (#2016).
fn unbaselined(id: &str, name: &str, raw: &str, current: &str) -> String {
    format!(
        "`{id}` declares `{name}: {raw}` with no `{VERIFIED_REVISION}`, and the run asked for a \
         baseline, so the content it reaches now, `{current}`, can be recorded as a baseline that \
         records no reading"
    )
}

/// An edge stamped as a baseline whose digest has not moved, under a change
/// that states it was re-read (#2076).
fn baseline_reread(id: &str, name: &str, raw: &str, current: &str) -> String {
    format!(
        "`{id}` declares `{name}: {raw}` with `{VERIFIED_REVISION}: {current}` recorded as a \
         baseline that records no reading, and the change states this edge was re-read, so the \
         digest can be recorded as a reading"
    )
}

/// A stamp in the earlier digest form over today's bytes (#2277).
fn legacy_form(id: &str, name: &str, raw: &str, recorded: &str, current: &str) -> String {
    format!(
        "`{id}` declares `{name}: {raw}` with `{VERIFIED_REVISION}: {recorded}`, which is the \
         digest of the content it reaches now in the earlier form, which hashed CRLF line \
         endings as they stand; this engine hashes a text file in LF form, as `{current}`"
    )
}

/// An unrecorded edge on a document the change re-verified.
fn unrecorded(id: &str, name: &str, raw: &str, current: &str) -> String {
    format!(
        "`{id}` declares `{name}: {raw}` with no `{VERIFIED_REVISION}`, and the change \
         re-verified the document, so the content it reaches now, `{current}`, can be recorded"
    )
}

/// Whether a freshness facet that reads `now` states a re-reading against the
/// value `before` of the prior version. A value where there was none does. Two
/// dates do only where `now` is the later one: an earlier date is what a base
/// revision ahead of the working tree shows for a document whose facet only
/// the base moved forward, and nobody re-read that document (#2530). Where either value is
/// not a date, any difference does, because this rule does not rule on a
/// freshness facet of another type.
fn moved_forward(before: Option<&str>, now: &str) -> bool {
    let Some(before) = before else {
        return true;
    };
    match (iso_date(before), iso_date(now)) {
        (Some(before), Some(now)) => now > before,
        _ => now != before,
    }
}

/// `YYYY-MM-DD` as a year, a month and a day that order as the dates do, or
/// nothing where the text has another shape. It does not check the calendar:
/// the comparison needs an order and no more.
fn iso_date(text: &str) -> Option<(u16, u8, u8)> {
    let bytes = text.as_bytes();
    if bytes.len() != 10 || bytes[4] != b'-' || bytes[7] != b'-' {
        return None;
    }
    let digits = |range: std::ops::Range<usize>| {
        let part = &text[range];
        part.bytes()
            .all(|byte| byte.is_ascii_digit())
            .then_some(part)
    };
    Some((
        digits(0..4)?.parse().ok()?,
        digits(5..7)?.parse().ok()?,
        digits(8..10)?.parse().ok()?,
    ))
}

/// The value of the freshness facet in one front matter, as written.
fn freshness<'m>(facets: &'m headwater_yaml::Mapping, facet: &str) -> Option<&'m str> {
    facets
        .get(facet)
        .and_then(|node| node.value.as_scalar())
        .map(|scalar| scalar.text.as_str())
}

/// What moved, in the terms of the document that declares the edge.
fn message(id: &str, name: &str, raw: &str, verified: &str, current: &str) -> String {
    format!(
        "`{id}` declares `{name}: {raw}`, which was verified at revision `{verified}` and the \
         snapshot now pins revision `{current}`"
    )
}

/// What to do about it, which is one sentence because there is one remedy.
///
/// It is a hand edit and not a re-import, and that is a choice about who looks
/// at the changed item rather than about what a splice writes.
/// `headwater_import::write::declares` reads "same target, different revision"
/// as absent on purpose, so that a moved revision keeps proposing the edge
/// rather than going quiet — silencing it there would defeat the drift report
/// this whole rule exists for. `headwater_scaffold::write::splice` then
/// replaces the one entry a target already has rather than appending beside it
/// ([#384](https://github.com/headwater-ai/headwater/issues/384)), so a
/// re-import over a moved revision now writes the correct single entry rather
/// than a second one. What it still would not do is have a person decide
/// whether the edge holds against the item as it now reads — see the `patch:
/// None` comment above this function's call site — and that decision is the
/// whole reason the remedy stays a sentence naming the field a person sets by
/// hand, not an instruction to run the import again.
fn remediation(current: &str) -> String {
    format!(
        "re-read the upstream item, and where the edge still holds set \
         `{VERIFIED_REVISION}: {current}` on this entry"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What a moved freshness facet states (#2530). The table holds each arm:
    /// a later date re-reads, an earlier date and the same date do not, a
    /// value where there was none does, and text that is not a date keeps the
    /// rule this function had before, where any difference counts.
    #[test]
    fn a_freshness_facet_states_a_re_reading_only_when_it_moves_forward() {
        for (before, now, stated) in [
            (Some("2026-11-30"), "2026-12-01", true),
            (Some("2026-12-01"), "2026-11-30", false),
            (Some("2026-12-01"), "2026-12-01", false),
            // Each field orders the comparison: the year over the month, and
            // the month over the day.
            (Some("2025-12-31"), "2026-01-01", true),
            (Some("2026-01-01"), "2025-12-31", false),
            (Some("2026-01-31"), "2026-02-01", true),
            (Some("2026-02-01"), "2026-01-31", false),
            (None, "2026-12-01", true),
            (None, "soon", true),
            // Not dates: any difference counts, in either direction.
            (Some("b"), "a", true),
            (Some("a"), "b", true),
            (Some("a"), "a", false),
            (Some("2026-12-01"), "2026-11", true),
            (Some("2026-12"), "2026-11-30", true),
            // Ten bytes with the hyphens in place and a field that is no
            // number: text, so a value that sorts lower still counts.
            (Some("2026-12-0x"), "2026-11-30", true),
            (Some("2026-1x-01"), "2026-01-01", true),
            (Some("202x-12-01"), "2026-01-01", true),
            (Some("2026+12-01"), "2026-01-01", true),
            (Some("2026-12+01"), "2026-01-01", true),
            (Some("+026-12-01"), "0025-01-01", true),
        ] {
            assert_eq!(moved_forward(before, now), stated, "{before:?} to {now:?}");
        }
    }

    /// The two sentences a reader gets, on the precedent of
    /// [`crate::target`]'s table: the fixture corpus of this crate declares no
    /// importable relation, so no case there can reach either string.
    #[test]
    fn the_finding_names_both_revisions_and_the_remedy_names_the_attribute() {
        let text = message("SPEC-FIX-one", "audited_by", "12345", "7", "8");
        assert!(text.contains("SPEC-FIX-one"), "{text}");
        assert!(text.contains("audited_by: 12345"), "{text}");
        assert!(text.contains("verified at revision `7`"), "{text}");
        assert!(text.contains("pins revision `8`"), "{text}");

        let remedy = remediation("8");
        assert!(remedy.contains("verified_revision: 8"), "{remedy}");
        // And it never names a verb that would write a second entry for one
        // target. See the comment on `remediation`.
        assert!(!remedy.contains("headwater import"), "{remedy}");
    }

    /// The message says which revision is which. A sentence that named them in
    /// the other order would send an author to re-verify against the value the
    /// edge already carries.
    #[test]
    fn the_recorded_revision_and_the_pinned_one_are_never_the_same_side() {
        let text = message("SPEC-FIX-one", "audited_by", "12345", "7", "8");
        let verified = text.find("verified at revision").expect("it is there");
        let pinned = text.find("now pins revision").expect("it is there");
        assert!(verified < pinned, "{text}");
    }

    /// The remedy for a moved digest names both routes to a stated
    /// re-verification. An author whose `last_verified` already reads today
    /// cannot take the first, and before #1376 the remedy named no other.
    #[test]
    fn the_remedy_names_the_verified_line_for_a_facet_that_reads_today() {
        let remedy = reread("sha256:new", Under::NoChange);
        assert!(
            remedy.contains("set its `last_verified` to today"),
            "{remedy}"
        );
        assert!(remedy.contains("already reads today"), "{remedy}");
        assert!(
            remedy.contains("pass `--verified <this document>` to `headwater change`"),
            "{remedy}"
        );
        assert!(remedy.contains("verified_revision: sha256:new"), "{remedy}");
    }

    /// A run with no change qualifies a moved digest with nothing. A change
    /// that names what the entry reaches says so, and one that names nothing
    /// it reaches says the digest moved earlier. The three texts differ, so a
    /// reader in a commit hook learns which act the finding asks for.
    #[test]
    fn a_moved_digest_says_whether_this_change_names_what_it_reaches() {
        let text = |under| moved("GS-FIX", "governs", "lib.sh", "a", "b", Reach::One, under);
        let plain = text(Under::NoChange);
        assert!(!plain.contains("This change"), "{plain}");
        let named = text(Under::Named);
        assert!(named.starts_with(&plain), "{named}");
        assert!(named.ends_with("This change names the entry"), "{named}");
        let unnamed = text(Under::Unnamed);
        assert!(unnamed.starts_with(&plain), "{unnamed}");
        assert!(
            unnamed.ends_with("no entry it reaches, so the digest moved in an earlier change"),
            "{unnamed}"
        );
        // Over a pattern the count is of files, and the clause says so.
        let set = moved(
            "GS-FIX",
            "governs",
            "hooks/**",
            "a",
            "b",
            Reach::Set(3),
            Under::Unnamed,
        );
        assert!(set.contains("3 regular files"), "{set}");
        assert!(
            set.ends_with("no file it covers, so the digest moved in an earlier change"),
            "{set}"
        );
    }

    /// Where this change names nothing the entry reaches, a moved
    /// `last_verified` stamps nothing (#1520), so the remedy names the edge
    /// line and never the facet. Where it does, the remedy is the one above.
    #[test]
    fn the_remedy_names_the_edge_line_where_this_change_carries_no_file_it_reaches() {
        let remedy = reread("sha256:new", Under::Unnamed);
        assert!(
            remedy.contains("--verified-edge <this document> <this entry>"),
            "{remedy}"
        );
        assert!(
            !remedy.contains("set its `last_verified` to today"),
            "{remedy}"
        );
        assert!(remedy.contains("verified_revision: sha256:new"), "{remedy}");
        assert_eq!(
            reread("sha256:new", Under::Named),
            reread("sha256:new", Under::NoChange)
        );
    }

    /// The remedy for an entry `--fix` cannot write names the hand edit, the
    /// digest to copy and the reason, and never `--fix` itself (#1631).
    #[test]
    fn the_hand_remedy_names_the_digest_and_never_the_fix() {
        let remedy = by_hand("sha256:new", "whose target is a list");
        assert!(!remedy.contains("--fix"), "{remedy}");
        assert!(remedy.contains("verified_revision: sha256:new"), "{remedy}");
        assert!(remedy.contains("by hand"), "{remedy}");
        assert!(remedy.contains("whose target is a list"), "{remedy}");
    }
}
