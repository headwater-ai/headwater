// SPDX-License-Identifier: Apache-2.0
//! One rule over the members of the provenance block that a document owes:
//! an owed member that is absent is reported, once for each member.
//!
//! [Authoring and lifecycle](../../../../docs/spec/authoring-and-lifecycle.md#evidence-has-three-honest-states-not-two)
//! states that `reconstructed` requires the sources it was reconstructed
//! from, and the member that carries them is `reconstructed_from`. Before this
//! rule no check read that member, so a document that wrote `reconstructed`
//! and named no source passed a strict run at exit 0
//! ([#2376](https://github.com/headwater-ai/headwater/issues/2376)).
//!
//! # Two causes, one rule
//!
//! A member is owed for one of two causes, and each gives one finding:
//!
//! 1. `evidence_basis: reconstructed` owes `reconstructed_from`.
//! 2. A kind that declares `provenance: {require: [evidence_basis]}`, or that
//!    inherits the declaration, owes `evidence_basis`. A document of such a
//!    kind with no provenance block at all is reported too, at line 1.
//!
//! Both are one defect seen from two places: a value the declaration requires
//! is not there. So they share a name, and each finding names the member.
//!
//! # What absent means
//!
//! No key, a null value, or a string with nothing in it. A member of another
//! kind, such as a mapping, is [`crate::provenance_shape`]'s, and is not
//! reported twice. A block that is not a mapping is that rule's too.
//!
//! # What the rule does not read
//!
//! The *by whom* half of the row is not read: `drafted_by` stays recommended
//! ([HW-DR-0118](../../../../docs/decisions/0118-headwater-new-records-drafted-by-from-an-override-or-the-git-identity-and-the-asserted-row-recommends-it.md)).
//! A value of `evidence_basis` outside the three honest states is not read
//! either. The rule does not decide whether a named source is the right one,
//! because only the author knows that.
//!
//! # An error, and no fix
//!
//! A value the declaration requires is absent, which is the second ground of
//! [HW-DR-0142](../../../../docs/decisions/0142-an-error-stands-on-a-mechanical-remedy-or-on-a-value-the-declaration-requires-or-admits.md),
//! on the terms of `warrant.acceptance.unpaired`, where `accepted` owes
//! `accepted_by`. The engine does not know the sources or the basis, so no
//! finding carries a patch, and `headwater new` writes neither member.

use crate::finding::{Finding, Severity};
use crate::instance::Outcome;
use crate::scope::{DocumentCheck, DocumentView};
use crate::shape::Shape;
use headwater_doc::{EVIDENCE_BASIS, PROVENANCE, RECONSTRUCTED_FROM};
use headwater_yaml::core_schema::as_null;
use headwater_yaml::{Mapping, Span, Value};

/// An owed member of the provenance block that is absent.
pub const RULE: &str = "provenance.member.missing";

/// The value of `evidence_basis` that owes `reconstructed_from`.
pub const RECONSTRUCTED: &str = "reconstructed";

/// The skip reason for a document that owes nothing because it writes no
/// block and its kind requires no member.
const ABSENT: &str = "this document writes no provenance block, and its kind requires no member \
                      of one";

/// The skip reason for a block that is not a mapping, which
/// `provenance.shape.invalid` reports.
const NOT_A_MAPPING: &str = "the provenance block is not a mapping, so it has no member to read";

/// The check. It carries the shape, for the requirement a kind declares.
pub struct ProvenanceMember<'a> {
    shape: &'a Shape,
}

impl<'a> ProvenanceMember<'a> {
    pub fn over(shape: &'a Shape) -> Self {
        ProvenanceMember { shape }
    }
}

/// What one member of the block holds.
enum Held<'a> {
    /// No key, a null, or a blank string.
    Absent,
    /// A scalar with text in it.
    Value(&'a str),
    /// Anything else, which is the shape rule's.
    OtherKind,
}

fn held<'a>(members: &'a Mapping, name: &str) -> Held<'a> {
    let Some(node) = members.get(name) else {
        return Held::Absent;
    };
    match node.value.as_scalar() {
        Some(scalar) if as_null(scalar) || scalar.text.trim().is_empty() => Held::Absent,
        Some(scalar) => Held::Value(scalar.text.as_str()),
        None => Held::OtherKind,
    }
}

/// Whether a value is a null scalar.
fn null(value: &Value) -> bool {
    value.as_scalar().is_some_and(as_null)
}

impl DocumentCheck for ProvenanceMember<'_> {
    const RULE: &'static str = self::RULE;
    /// The first edition. See [`crate::scope::DocumentCheck::VERSION`].
    ///
    /// Raise the rule version when a rule's behavior changes.
    const VERSION: u32 = 1;

    fn evaluate(&self, view: &DocumentView<'_>) -> Outcome {
        let path = view.path();
        let required = self.shape.required_provenance(view.kind());
        let finding = |at: Option<Span>, message: String, remediation: String| {
            let (line, column) = match at {
                Some(span) => (span.start.line, span.start.col),
                None => (1, 1),
            };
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
        let owed_by_kind = |at: Option<Span>, member: &str| {
            finding(
                at,
                format!(
                    "a `{}` owes `{PROVENANCE}.{member}`, because its kind requires it, and this \
                     document does not write one",
                    view.kind()
                ),
                format!(
                    "write `{PROVENANCE}.{member}` in {path} as `evidenced`, `reconstructed` or \
                     `unevidenced`, whichever is true of what this document rests on"
                ),
            )
        };

        let block = view.facets().entry(PROVENANCE);
        let members = match block {
            None => None,
            Some(entry) if null(&entry.value.value) => None,
            Some(entry) => match entry.value.value.as_map() {
                Some(members) => Some((entry, members)),
                None => return Outcome::Skipped(NOT_A_MAPPING.to_string()),
            },
        };
        let Some((entry, members)) = members else {
            if required.is_empty() {
                return Outcome::Skipped(ABSENT.to_string());
            }
            // No block at all, and the kind owes a member of one. The finding
            // anchors at the provenance key where there is one, and at line 1
            // where there is none.
            let at = block.map(|entry| entry.key.span);
            return Outcome::failed(
                required
                    .iter()
                    .map(|member| owed_by_kind(at, member))
                    .collect(),
            );
        };

        let mut findings = Vec::new();
        for member in &required {
            if matches!(held(members, member), Held::Absent) {
                findings.push(owed_by_kind(Some(entry.key.span), member));
            }
        }
        if let Held::Value(RECONSTRUCTED) = held(members, EVIDENCE_BASIS) {
            if matches!(held(members, RECONSTRUCTED_FROM), Held::Absent) {
                let at = members.entry(EVIDENCE_BASIS).map(|entry| entry.key.span);
                findings.push(finding(
                    at,
                    format!(
                        "this document claims `{EVIDENCE_BASIS}: {RECONSTRUCTED}` and names no \
                         source: authoring and lifecycle states that `{RECONSTRUCTED}` requires \
                         `{RECONSTRUCTED_FROM}`"
                    ),
                    format!(
                        "write `{PROVENANCE}.{RECONSTRUCTED_FROM}` in {path} with the sources the \
                         document was reconstructed from, in the words the document already \
                         uses for them, or change `{EVIDENCE_BASIS}` to the value that is true"
                    ),
                ));
            }
        }
        Outcome::failed(findings)
    }
}
