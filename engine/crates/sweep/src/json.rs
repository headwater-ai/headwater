// SPDX-License-Identifier: Apache-2.0
//! One sweep in the finding shape [the assurance model](../../../../docs/spec/assurance-model.md) declares, with the two members a
//! sweep adds.
//!
//! [The assurance model](../../../../docs/spec/assurance-model.md#findings): "Every
//! finding, from every mechanism, has one shape." This is that shape, written
//! by the mechanism that is not a check. `headwater_adapter::json` writes the
//! same members for a run of the checks, and the two are deliberately separate
//! functions over separate types: a `Run` cannot hold a sweep finding, because
//! `headwater-check` cannot name this crate.
//!
//! # The two members a sweep adds, and why they are not on the shared shape
//!
//! `provenance` is `agent` on every finding here and on none there, so it is a
//! constant of the mechanism rather than a field of a finding. `evidence` is
//! the part [the assurance model](../../../../docs/spec/assurance-model.md)'s third constraint requires of a sweep and of nothing else.
//! A consumer that merges the two documents reads both members, which is why
//! they are written per finding rather than once at the top.
//!
//! # What a consumer may not do with this
//!
//! Count the findings and fail a build on the number. The set is a sample: a
//! second run of the same sweep returns a different one, and an empty document
//! is what a model that was never asked produces. The `sample` member says so
//! in the artifact, so a consumer that reads only these bytes still meets the
//! warning.

use crate::intake::{Readings, Report, Verdict};
use crate::record::Record;
use crate::PROVENANCE;
use headwater_yaml::json::Json;

/// The version of this document's own shape.
///
/// `1.1` added `path` to [`finding`]'s `proposal` member, which names the
/// document that would carry the front matter. A reader of a `1.0` document has
/// only `from`, and resolving that identifier to a path needs the graph the
/// reader does not hold. A `1.1` document that carries a proposal carries the
/// path, so the absence of the member is a statement about the producer rather
/// than about the proposal.
///
/// `1.2` added `owed`, which carries the second half of a `reciprocal:
/// required` pair. It is `null` for every relation that requires one end, so a
/// reader tells the two apart. A `1.1` producer wrote one half of a required
/// pair and named the other nowhere, so a consumer that applied a `1.1`
/// proposal to a corpus produced one that `relation.reciprocity.missing`
/// refuses.
///
/// `1.3` added `readings`, the confirmed and the refused readings of a document
/// against the code it governs (#2021). It is `null` for a file that carries
/// no `readings:` key, so a reader tells a file of findings from a file whose
/// every reading was refused.
///
/// `1.4` added the two records a set of readings proposes (#2021). Each
/// confirmed reading carries `owner` and `obligation`, and `readings` carries
/// `evidence`. Each is `null` where the report proposes nothing, so a reader
/// tells a reading that agrees from a lock that declares no obligation kind
/// only by the verdict, which the same object carries.
pub const VERSION: &str = "1.4";

pub fn render(report: &Report) -> String {
    document(report).render_pretty()
}

fn document(report: &Report) -> Json {
    let mut members = vec![
        ("version", Json::string(VERSION)),
        ("tool", Json::string("headwater")),
        ("mechanism", Json::string("sweep")),
        ("provenance", Json::string(PROVENANCE)),
        (
            "sample",
            Json::string(
                "a sample of one agent's reading, not a run over a rule set. Absence is not \
                 evidence, and no exit status reads this document.",
            ),
        ),
        (
            "slice",
            Json::object([
                ("under", Json::string(&report.slice)),
                ("documents", number(report.extent)),
                ("corpus", number(report.corpus)),
            ]),
        ),
        (
            "counts",
            Json::object([
                ("read", number(report.read)),
                ("carried", number(report.verified.len())),
                ("refused", number(report.rejected.len())),
            ]),
        ),
    ];
    if let Some(refusal) = &report.refusal {
        members.push(("refusal", Json::string(refusal.to_string())));
    }
    members.push((
        "findings",
        Json::Array(report.verified.iter().map(finding).collect()),
    ));
    members.push((
        "refused",
        Json::Array(
            report
                .rejected
                .iter()
                .map(|rejected| {
                    Json::object([
                        ("at", number(rejected.at)),
                        ("line", number(rejected.line)),
                        ("reason", Json::string(rejected.reason.to_string())),
                    ])
                })
                .collect(),
        ),
    ));
    members.push((
        "readings",
        match &report.readings {
            None => Json::Raw("null".into()),
            Some(readings) => self::readings(readings),
        },
    ));
    Json::Object(
        members
            .into_iter()
            .map(|(key, value)| (key.to_string(), value))
            .collect(),
    )
}

fn optional(value: Option<&str>) -> Json {
    match value {
        Some(value) => Json::string(value),
        None => Json::Raw("null".into()),
    }
}

fn evidence(found: &crate::intake::Evidence) -> Json {
    Json::object([
        ("path", Json::string(&found.path)),
        ("line", number(found.line)),
        ("quote", Json::string(&found.quote)),
    ])
}

/// A proposed record, or `null` where the report proposes none.
fn record(record: Option<&Record>) -> Json {
    let Some(record) = record else {
        return Json::Raw("null".into());
    };
    Json::object([
        ("kind", Json::string(&record.kind)),
        (
            "others",
            Json::Array(record.others.iter().map(Json::string).collect()),
        ),
        ("title", Json::string(&record.title)),
        ("summary", Json::string(&record.summary)),
        ("command", Json::string(record.command())),
        (
            "choices",
            Json::Array(
                record
                    .choices
                    .iter()
                    .map(|(facet, values)| {
                        Json::object([
                            ("facet", Json::string(facet)),
                            (
                                "values",
                                Json::Array(values.iter().map(Json::string).collect()),
                            ),
                        ])
                    })
                    .collect(),
            ),
        ),
        (
            "front_matter",
            Json::Array(
                record
                    .front
                    .iter()
                    .map(|(key, value)| {
                        Json::object([("key", Json::string(key)), ("value", Json::string(value))])
                    })
                    .collect(),
            ),
        ),
        (
            "sections",
            Json::Array(
                record
                    .sections
                    .iter()
                    .map(|(heading, text)| {
                        Json::object([
                            ("heading", Json::string(heading)),
                            ("text", Json::string(text)),
                        ])
                    })
                    .collect(),
            ),
        ),
    ])
}

fn readings(readings: &Readings) -> Json {
    Json::object([
        ("seed", optional(readings.seed.as_deref())),
        ("depth", optional(readings.depth.as_deref())),
        (
            "counts",
            Json::object([
                ("read", number(readings.read)),
                ("confirmed", number(readings.confirmed.len())),
                ("refused", number(readings.rejected.len())),
                ("agrees", number(readings.count(Verdict::Agrees))),
                ("disagrees", number(readings.count(Verdict::Disagrees))),
                ("cannot_tell", number(readings.count(Verdict::CannotTell))),
            ]),
        ),
        (
            "confirmed",
            Json::Array(
                readings
                    .confirmed
                    .iter()
                    .map(|reading| {
                        Json::object([
                            ("document", Json::string(&reading.document)),
                            ("target", Json::string(&reading.target)),
                            (
                                "document_revision",
                                Json::string(&reading.document_revision),
                            ),
                            ("target_revision", Json::string(&reading.target_revision)),
                            ("verdict", Json::string(reading.verdict.name())),
                            ("provenance", Json::string(PROVENANCE)),
                            ("sentence", evidence(&reading.sentence)),
                            (
                                "code",
                                match &reading.code {
                                    Some(code) => evidence(code),
                                    None => Json::Raw("null".into()),
                                },
                            ),
                            ("owner", optional(reading.owner.as_deref())),
                            ("obligation", record(reading.obligation.as_ref())),
                        ])
                    })
                    .collect(),
            ),
        ),
        (
            "refused",
            Json::Array(
                readings
                    .rejected
                    .iter()
                    .map(|rejected| {
                        Json::object([
                            ("at", number(rejected.at)),
                            ("line", number(rejected.line)),
                            ("reason", Json::string(rejected.reason.to_string())),
                        ])
                    })
                    .collect(),
            ),
        ),
        ("evidence", record(readings.evidence.as_ref())),
    ])
}

fn finding(verified: &crate::intake::Verified) -> Json {
    let found = &verified.finding;
    let mut members = vec![
        ("rule", Json::string(found.rule)),
        ("class", Json::string(verified.class.name())),
        ("provenance", Json::string(PROVENANCE)),
        ("severity", Json::string(found.severity.to_string())),
        // Null rather than absent: a consumer that reads a run of the checks
        // beside this one meets the member either way, and `None` there means
        // the same thing it means here.
        ("obligation", Json::Raw("null".into())),
        ("path", Json::string(&found.path)),
        ("line", number(found.line)),
        ("column", number(found.column)),
        ("message", Json::string(&found.message)),
        ("remediation", Json::string(&found.remediation)),
        ("fixable", Json::Bool(found.fixable())),
        (
            "documents",
            Json::Array(verified.documents.iter().map(Json::string).collect()),
        ),
        (
            "evidence",
            Json::Array(
                verified
                    .evidence
                    .iter()
                    .map(|evidence| {
                        Json::object([
                            ("path", Json::string(&evidence.path)),
                            ("line", number(evidence.line)),
                            ("quote", Json::string(&evidence.quote)),
                        ])
                    })
                    .collect(),
            ),
        ),
    ];
    if let Some(proposal) = &verified.proposal {
        members.push((
            "proposal",
            Json::object([
                ("relation", Json::string(&proposal.relation)),
                ("from", Json::string(&proposal.from)),
                ("to", Json::string(&proposal.to)),
                // The document that would carry the front matter, which is the
                // one at the `from` end and never the first path the finding
                // names. The text report prints the same path on the line that
                // tells a person where to write.
                ("path", Json::string(&proposal.path)),
                // The half the far document owes, when the relation says
                // `reciprocal: required`, and `null` when it says anything
                // else. A consumer that writes the member above and stops
                // writes one half of a pair, and the check layer reports the
                // other half as an error against the document it just wrote.
                (
                    "owed",
                    match &proposal.owed {
                        Some(owed) => Json::object([
                            ("path", Json::string(&owed.path)),
                            ("relation", Json::string(&owed.relation)),
                            ("id", Json::string(&owed.id)),
                        ]),
                        None => Json::Raw("null".to_string()),
                    },
                ),
                ("declared", Json::Bool(false)),
            ]),
        ));
    }
    Json::Object(
        members
            .into_iter()
            .map(|(key, value)| (key.to_string(), value))
            .collect(),
    )
}

fn number(value: usize) -> Json {
    Json::Raw(value.to_string())
}
