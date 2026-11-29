// SPDX-License-Identifier: Apache-2.0
//! One rule over the shape of the provenance block: the block is a mapping,
//! each member is one of the seven the engine states, and each value is of
//! the kind the engine states for its member.
//!
//! [Authoring and lifecycle](../../../../docs/spec/authoring-and-lifecycle.md#provenance-is-recorded-not-assumed)
//! lists the seven members, and says that "the provenance block is the
//! exception, and its shape belongs to the engine". Before this rule no check
//! read the block as a whole. Each rule that reads it reads one member by its
//! name, so a block with `warant: accepted` was read by none of them: both
//! warrant rules took it for a block that declares no warrant, and a strict
//! run passed it at exit 0
//! ([HW-OBL-0030](../../../../docs/obligations/0030-the-provenance-block-belongs-to-the-engine-and-nothing-states.md)).
//!
//! # The set is the engine's, so no taxonomy generates this rule
//!
//! The rule follows [`crate::warrant`]. The members are
//! [`headwater_doc::PROVENANCE_MEMBERS`], the two that take a list are
//! [`headwater_doc::PROVENANCE_LISTS`], and one template instantiates over
//! every typed document.
//!
//! # Three defects under one name
//!
//! A block that is not a mapping, a member outside the set, and a member of
//! another kind are one defect seen from three places: the block does not
//! have the shape the engine reads. Each finding names the member, so an
//! author does not need a second rule name to tell them apart.
//!
//! # What the rule does not read
//!
//! It reads the kind of a value and never the value. A warrant outside the
//! closed set is [`crate::warrant::VALUE`]'s. A member with a null value is
//! not reported, so `warrant:` with nothing after it stays the absent warrant
//! that [HW-OBL-0125](../../../../docs/obligations/0125-nine-documents-state-a-warrant-outside-the-closed-set-and-only-a-person-can-set-the-value.md)
//! holds. A document with no `provenance` key, or a key with no value, skips
//! with a reason, as the warrant rules do. The Requires column of the
//! `asserted` row, which asks for `drafted_by` and `activity`, is not read: the
//! scaffolder that writes every new `asserted` document knows neither
//! ([HW-OBL-0274](../../../../docs/obligations/0274-the-asserted-row-requires-drafted-by-and-activity-and-the-scaffolder-knows-neither.md)).
//! A generated document is not read, because
//! [`crate::scope::over_documents`] makes no instance over one.
//!
//! # An error, and no fix
//!
//! A misspelled member is a fact that no reader takes, and the document then
//! says less than its author meant. The remedy is a choice between a typo and
//! an intent, which only the author can make, so no finding carries a patch.

use crate::finding::{at, Finding, Severity};
use crate::instance::Outcome;
use crate::scope::{DocumentCheck, DocumentView};
use headwater_doc::{PROVENANCE, PROVENANCE_LISTS, PROVENANCE_MEMBERS};
use headwater_yaml::core_schema::as_null;
use headwater_yaml::{Span, Value};

/// A provenance block that does not have the shape the engine states.
pub const RULE: &str = "provenance.shape.invalid";

/// The skip reason for a document that writes no provenance block.
///
/// It names no identifier of this repository, because an adopter's report
/// carries it too.
const ABSENT: &str = "this document writes no provenance block, and an absent block has no shape \
                      to read";

/// The seven members as a message quotes them.
fn listed() -> String {
    PROVENANCE_MEMBERS
        .iter()
        .map(|member| format!("`{member}`"))
        .collect::<Vec<_>>()
        .join(", ")
}

/// Whether a value is a scalar, null included.
fn scalar(value: &Value) -> bool {
    value.as_scalar().is_some()
}

/// Whether a value is a null scalar. A null member is a scalar too, so only
/// the block itself asks this.
fn null(value: &Value) -> bool {
    value.as_scalar().is_some_and(as_null)
}

/// The check. It carries nothing: the set is the engine's.
pub struct ProvenanceShape;

impl DocumentCheck for ProvenanceShape {
    const RULE: &'static str = self::RULE;
    /// The first edition. See [`crate::scope::DocumentCheck::VERSION`].
    ///
    /// Raise the rule version when a rule's behavior changes.
    const VERSION: u32 = 1;

    fn evaluate(&self, view: &DocumentView<'_>) -> Outcome {
        let Some(block) = view.facets().get(PROVENANCE) else {
            return Outcome::Skipped(ABSENT.to_string());
        };
        if null(&block.value) {
            return Outcome::Skipped(ABSENT.to_string());
        }
        let path = view.path();
        let finding = |span: Span, message: String, remediation: String| {
            let (line, column) = at(Some(span));
            Finding {
                rule: self::RULE,
                severity: Severity::Error,
                obligation: None,
                path: path.to_string(),
                line,
                column,
                message,
                remediation,
                patch: None,
            }
        };

        let Some(members) = block.value.as_map() else {
            return Outcome::failed_with(finding(
                block.span,
                format!(
                    "the provenance block is {}, and authoring and lifecycle states it as a mapping \
                     of the members {}",
                    block.value.kind_name(),
                    listed()
                ),
                format!(
                    "write `{PROVENANCE}` in {path} as a mapping, with `warrant` and the other \
                     members it needs each on a line of its own"
                ),
            ));
        };

        let mut findings = Vec::new();
        for entry in members {
            let member = entry.key.value.as_str();
            if !PROVENANCE_MEMBERS.contains(&member) {
                findings.push(finding(
                    entry.key.span,
                    format!(
                        "the provenance block names `{member}`, and authoring and lifecycle closes \
                         the block at {}: no rule reads a member outside the set",
                        listed()
                    ),
                    format!(
                        "correct the spelling of `{PROVENANCE}.{member}` in {path} to one of {}, \
                         or remove it",
                        listed()
                    ),
                ));
                continue;
            }
            let value = &entry.value.value;
            if scalar(value) {
                continue;
            }
            let list = PROVENANCE_LISTS.contains(&member);
            let wanted = match list {
                true => "a scalar or a sequence of scalars",
                false => "a scalar",
            };
            let (span, written) = match (list, value) {
                (true, Value::Seq(items)) => match items.iter().find(|item| !scalar(&item.value)) {
                    Some(item) => (
                        item.span,
                        format!("a sequence that holds {}", item.value.kind_name()),
                    ),
                    None => continue,
                },
                _ => (entry.value.span, value.kind_name().to_string()),
            };
            findings.push(finding(
                span,
                format!(
                    "the provenance member `{member}` is {written}, and authoring and lifecycle \
                     states it as {wanted}"
                ),
                format!("write `{PROVENANCE}.{member}` in {path} as {wanted}"),
            ));
        }
        Outcome::failed(findings)
    }
}
