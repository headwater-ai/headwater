// SPDX-License-Identifier: Apache-2.0
//! A reading stamp on an edge whose declaring document's body moved in the
//! change, with no stated re-reading (#2020).
//!
//! A `verified_revision` stamp says that a person read the document against
//! the bytes its edge reaches, at that digest. [`crate::suspect`] reports the
//! stamp when the target moves. It reads nothing of the declaring document,
//! so when the document's text moves instead, the stamp still reads as
//! verified, and the text it vouches for is no longer the text that stands.
//! A rewritten paragraph about a hook left every stamp on the hook looking
//! re-read.
//!
//! [The `headwater check` contract](../../../../docs/interfaces/headwater-check.md)
//! says that an edit to a document does not state a re-reading by itself, so
//! an edit must never stamp an edge. That sentence is about stamping. This
//! rule is the other half of it: the edit is reported, and nothing is
//! stamped, removed or rewritten. The rule carries no patch, so `--fix`
//! writes nothing for it.
//!
//! # Which edges
//!
//! The population is [`crate::suspect`]'s, from `crate::suspect::revisable`:
//! every relation onto an anchor kind and every relation an importer writes.
//! An instance decides only on the half the document declares, onto an anchor,
//! that carries a reading stamp. Each other edge passes or is skipped with the
//! reason:
//!
//! - an edge with no stamp passes, because nothing claims it was read;
//! - a baseline stamp (`verified_as: baseline`) is skipped, because it records
//!   no reading, so a body edit cannot make it less verified;
//! - an edge onto a document is skipped, as in [`crate::suspect`];
//! - an edge whose target digest moved passes, because [`crate::suspect`]
//!   reports that edge, and one edge is reported once.
//!
//! # When it reports
//!
//! The run carries a change, the change carries the document with a prior
//! version that parsed, and the body digest of that version differs from the
//! body digest now. The body digest is `headwater_doc::Document::body_digest`:
//! the body after `headwater_hash::normalized`, the front matter excluded. So
//! a front-matter edit and a white-space edit move nothing here. The `Body`
//! value is never compared, because its spans move with any edit to the block.
//!
//! The change states no re-reading of the edge. The contract names four ways
//! to state one, and any one keeps this rule silent: a `verified` line names
//! the document, the change adds the document, the freshness facet moved to a
//! later date, or a
//! `verified <document> <target>` line names this edge. The first three are
//! `crate::suspect::re_verified`, shared so that the two rules cannot
//! disagree. A change that only names the target is not a re-reading.

use crate::change::Prior;
use crate::finding::{at, Finding, Severity};
use crate::instance::Outcome;
use crate::scope::{EdgeCheck, EdgeUnit, EdgeView};
use crate::shape::Shape;
use headwater_graph::declarations::Relation;
use headwater_graph::{Declarations, Target};

pub const RULE: &str = "relation.source.body_changed";

/// A group with no declared half: an inverse half alone is not a stamp the
/// declaring document wrote.
const NO_DECLARED_HALF: &str = "the entry carries no declared half";

/// Why an instance over an edge onto a document decides nothing.
const DOCUMENT_TARGET: &str =
    "the target is a document, which holds no revision for an edge to be verified against";

/// Why an instance over a baseline stamp decides nothing.
const BASELINE_STAMP: &str = "the stamp is a baseline, which records no reading, so an edit to \
                              the document's body cannot make it less verified";

/// The check, generated from the relation declarations that can carry a
/// revision.
pub struct BodyChanged<'a> {
    declared: Vec<&'a Relation>,
    freshness: Option<&'a str>,
}

impl<'a> BodyChanged<'a> {
    pub fn over(declarations: &'a Declarations, shape: &'a Shape) -> Self {
        BodyChanged {
            declared: crate::suspect::revisable(declarations),
            freshness: crate::suspect::freshness_facet(shape),
        }
    }
}

impl EdgeCheck for BodyChanged<'_> {
    const RULE: &'static str = self::RULE;
    /// See [`crate::scope::EdgeCheck::VERSION`].
    ///
    /// 2: a freshness facet that moved to an earlier date states no re-reading,
    /// so it does not silence the report (#2530). A verdict cached at 1 over
    /// such a document passed.
    ///
    /// Raise the rule version when a rule's behavior changes.
    const VERSION: u32 = 2;
    /// The change decides, and the clock decides nothing.
    const NEEDS_CLOCK: bool = false;
    /// The prior version of the declaring document is the input this rule
    /// compares, so it has to be in the key.
    const NEEDS_DECLARER_PRIOR: bool = true;
    /// As [`crate::suspect`]: an anchor target has no far document.
    const UNIT: EdgeUnit = EdgeUnit::Entry;

    fn instantiates(&self, relation: &str) -> bool {
        self.declared.iter().any(|known| known.name == relation)
    }

    fn evaluate(&self, view: &EdgeView<'_>) -> Outcome {
        let Some(edge) = view.declared_half() else {
            return Outcome::Skipped(NO_DECLARED_HALF.to_string());
        };
        let revision = match &edge.target {
            Target::Anchor { revision, .. } => revision,
            Target::Document { .. } => return Outcome::Skipped(DOCUMENT_TARGET.to_string()),
            _ => return Outcome::Passed,
        };
        let Some(stamp) = edge.verified_revision() else {
            return Outcome::Passed;
        };
        if edge.verified_as_baseline() {
            return Outcome::Skipped(BASELINE_STAMP.to_string());
        }
        // A moved target is the drift rule's to report, and an edge with no
        // digest now has nothing a stamp could still vouch for.
        if revision.get().is_none() || edge.suspect_revisions().is_some() {
            return Outcome::Passed;
        }
        let Some(Prior::Committed {
            body_digest: before,
            ..
        }) = view.declarer_prior()
        else {
            return Outcome::Passed;
        };
        if view
            .declarer_body_digest()
            .is_none_or(|now| now == before.get())
        {
            return Outcome::Passed;
        }
        if crate::suspect::re_verified(self.freshness, view) || view.edge_verified() {
            return Outcome::Passed;
        }
        let (line, column) = at(Some(edge.span));
        Outcome::failed_with(Finding {
            rule: self::RULE,
            severity: Severity::Warn,
            obligation: None,
            path: edge.source.path.clone(),
            line,
            column,
            message: format!(
                "`{}` changed the text of its body in this change, and its `{}` entry onto `{}` \
                 still carries the reading stamp `{stamp}`, which no statement of the change \
                 renews: the stamp vouches for a reading of the text that stood before",
                edge.source.name(),
                edge.name,
                edge.raw_target
            ),
            remediation: format!(
                "re-read the document against `{target}`{facet}, or pass `--verified {path}` to \
                 `headwater change`, or pass `--verified-edge {path} {target}` to `headwater \
                 change` to state the re-reading of this edge alone",
                target = edge.raw_target,
                facet = match self.freshness {
                    Some(facet) => format!(" and move `{facet}` to today"),
                    None => String::new(),
                },
                path = edge.source.path,
            ),
            patch: None,
        })
    }
}
