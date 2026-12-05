// SPDX-License-Identifier: Apache-2.0
//! The records a set of readings proposes, and nothing that writes one.
//!
//! # Two records, from the two needs of the adopter trial (#2021)
//!
//! A confirmed reading that disagrees with its code proposes one obligation
//! record, with the owner the reading names. The confirmed readings of one
//! return file propose one evidence record, which lists each of them with the
//! edge, both revisions, the verdict and the sentence. That second record is
//! the "accuracy audit" of [the assurance model](../../../../docs/spec/assurance-model.md#accuracy-audit):
//! an evidence record with its own kind, so that a reading is addressable
//! after the return file is gone. The return file itself stays out of the
//! corpus, as HW-DR-0076 rules.
//!
//! # A kind is found by its purpose, and never by its name
//!
//! An adopter's lock names its kinds, and this crate cannot know them. So the
//! obligation record is of a kind that serves the purpose `obligation`, and
//! the evidence record is of a kind that serves `evidence`. A kind that has no
//! identifier scheme is passed over, because `headwater new` cannot mint an
//! identifier for it. Where more than one kind is left, the first by name is
//! the one proposed, and the rest are named so that a reader can choose
//! another. The order is the order of the names because nothing else in a lock
//! ranks two kinds of one purpose.
//!
//! # A proposal is a command and some text, and the person runs both
//!
//! `headwater new` mints the identifier, stamps the dates and the provenance,
//! and opens the record at the initial state of its regime. This crate does
//! none of that. It prints the command, with the title and the summary, and a
//! `--facet` option for each required facet that has a closed set of values
//! and no role, with the values to choose from, because no reading can choose
//! one. Then it prints the front matter lines that `new` cannot write, which
//! is the `owner` when the taxonomy declares that facet, and the text of the
//! sections it can fill. A person who runs the command and pastes the text
//! accepts the record, which is the act HW-OBL-0108 says an agent never
//! performs on its own work.

use crate::intake::{Reading, Readings, Verdict};
use headwater_check::Shape;

/// The purpose whose kind an obligation record is written in.
pub const OBLIGATION: &str = "obligation";

/// The purpose whose kind an evidence record is written in.
pub const EVIDENCE: &str = "evidence";

/// The facet that names who answers for a record.
pub const OWNER: &str = "owner";

/// One record a report proposes. It is text for a person, and nothing writes
/// it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Record {
    /// The kind the record is proposed in.
    pub kind: String,
    /// The other kinds that serve the same purpose and have an identifier
    /// scheme, by name.
    pub others: Vec<String>,
    pub title: String,
    pub summary: String,
    /// Each required facet with a closed set and no role, and its values.
    pub choices: Vec<(String, Vec<String>)>,
    /// Front matter that `headwater new` does not write.
    pub front: Vec<(String, String)>,
    /// Each section the report can fill, as a heading and its text.
    pub sections: Vec<(String, String)>,
}

impl Record {
    /// The `headwater new` command line that writes this record.
    pub fn command(&self) -> String {
        let mut out = format!(
            "headwater new {} --title {} --summary {}",
            shell_word(&self.kind),
            shell_word(&self.title),
            shell_word(&self.summary)
        );
        for (facet, values) in &self.choices {
            out.push_str(" --facet ");
            out.push_str(&shell_word(&format!("{facet}=<{}>", values.join("|"))));
        }
        out
    }
}

/// The kind a record of a purpose is proposed in, and the other candidates.
///
/// `None` when no kind with an identifier scheme serves the purpose.
pub fn kind_for(shape: &Shape, purpose: &str) -> Option<(String, Vec<String>)> {
    let mut kinds: Vec<&str> = shape
        .kinds
        .iter()
        .map(|kind| kind.name.as_str())
        .filter(|kind| {
            shape
                .purpose_of(kind)
                .is_some_and(|served| served.name == purpose)
                && shape.identifier_scheme_of(kind).is_some()
        })
        .collect();
    kinds.sort_unstable();
    kinds.dedup();
    let (first, rest) = kinds.split_first()?;
    Some((
        first.to_string(),
        rest.iter().map(|kind| kind.to_string()).collect(),
    ))
}

/// The required facets of a kind that a reader has to choose a value for.
///
/// A facet in a role is one that `headwater new` fills, and a facet with no
/// closed set is one this report cannot name values for, so neither is here.
fn choices(shape: &Shape, kind: &str) -> Vec<(String, Vec<String>)> {
    shape
        .required_facets(kind)
        .into_iter()
        .filter_map(|name| {
            let facet = shape.facet(&name)?;
            if facet.role.is_some() {
                return None;
            }
            let values: Vec<String> = shape
                .admitted_values(kind, &name)?
                .into_iter()
                .map(str::to_string)
                .collect();
            (!values.is_empty()).then_some((name, values))
        })
        .collect()
}

/// Whether the taxonomy declares the `owner` facet and the kind does not
/// forbid it.
fn takes_owner(shape: &Shape, kind: &str) -> bool {
    shape.facet(OWNER).is_some()
        && !shape
            .ancestry(kind)
            .iter()
            .any(|step| step.forbid.iter().any(|name| name == OWNER))
}

/// The obligation record a confirmed reading proposes: one for a reading that
/// disagrees and names an owner, and none for any other.
///
/// `id` is the identifier of the document, which names it in the title where
/// it has one, because a path makes a file name too long to read.
pub fn obligation(shape: &Shape, reading: &Reading, id: Option<&str>) -> Option<Record> {
    if reading.verdict != Verdict::Disagrees {
        return None;
    }
    let owner = reading.owner.as_deref()?;
    let (kind, others) = kind_for(shape, OBLIGATION)?;
    let mut context = format!(
        "A reading of `{}` against `{}`, which the document governs, found that the two \
         disagree. The reading was made at document revision `{}` and at target revision \
         `{}`. The sentence is at line {} of the document:\n\n> {}\n",
        reading.document,
        reading.target,
        reading.document_revision,
        reading.target_revision,
        reading.sentence.line,
        one_line(&reading.sentence.quote)
    );
    if let Some(code) = &reading.code {
        context.push_str(&format!(
            "\nThe excerpt is at line {} of `{}`:\n\n",
            code.line, code.path
        ));
        for line in code.quote.lines() {
            context.push_str(&format!("    {line}\n"));
        }
    }
    context.push_str(
        "\n`headwater sweep report` confirmed the edge, both revisions and the sentence. It \
         did not confirm the verdict, because an agent made the reading.\n",
    );
    let obligation = format!(
        "The owner, {owner}, owes one change: make the sentence true of the code, or make the \
         code do what the sentence says. A person reads both ends before this record is \
         current.\n"
    );
    let front = match takes_owner(shape, &kind) {
        true => vec![(OWNER.to_string(), owner.to_string())],
        false => Vec::new(),
    };
    Some(Record {
        choices: choices(shape, &kind),
        title: format!(
            "{} disagrees with the code at {}",
            id.unwrap_or(&reading.document),
            reading.target
        ),
        summary: format!(
            "A reading found a sentence of {} that is not true of {}, and {owner} owns the \
             repair.",
            reading.document, reading.target
        ),
        kind,
        others,
        front,
        sections: vec![
            ("Context".to_string(), context),
            ("Obligation".to_string(), obligation),
        ],
    })
}

/// The one evidence record the confirmed readings of a file propose, and none
/// for a file with no confirmed reading.
pub fn evidence(shape: &Shape, readings: &Readings, slice: &str) -> Option<Record> {
    if readings.confirmed.is_empty() {
        return None;
    }
    let (kind, others) = kind_for(shape, EVIDENCE)?;
    let seed = readings.seed.as_deref().unwrap_or("none named");
    let short = seed
        .strip_prefix("sha256:")
        .map(|hex| hex.chars().take(12).collect::<String>())
        .unwrap_or_else(|| seed.to_string());
    let mut body = format!(
        "`headwater sweep report` confirmed the edge, both revisions and the sentence of each \
         reading below. It did not confirm a verdict, because an agent made each reading. The \
         briefing used the seed `{seed}` and the depth `{}`, over the slice `{slice}`.\n\n",
        readings.depth.as_deref().unwrap_or("none named")
    );
    for reading in &readings.confirmed {
        body.push_str(&format!(
            "- `{}` governs `{}`: {}. Document revision `{}`, target revision `{}`. The \
             sentence at line {}: \"{}\"",
            reading.document,
            reading.target,
            reading.verdict.name(),
            reading.document_revision,
            reading.target_revision,
            reading.sentence.line,
            one_line(&reading.sentence.quote)
        ));
        if let Some(owner) = &reading.owner {
            body.push_str(&format!(" The owner is {owner}."));
        }
        body.push('\n');
    }
    Some(Record {
        choices: choices(shape, &kind),
        title: format!("Readings of documents against their code, seed {short}"),
        summary: format!(
            "Of {} confirmed readings in the slice {slice}, {} agree, {} disagree and {} cannot \
             tell.",
            readings.confirmed.len(),
            readings.count(Verdict::Agrees),
            readings.count(Verdict::Disagrees),
            readings.count(Verdict::CannotTell)
        ),
        kind,
        others,
        front: Vec::new(),
        sections: vec![("Readings".to_string(), body)],
    })
}

/// A text as one line, with every run of whitespace one space.
fn one_line(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// A text as one word of a POSIX shell command line.
///
/// Plain where every character is safe, and single-quoted everywhere else,
/// with each single quote written as `'\''`. A title holds spaces and may hold
/// a quote, and a command line a person copies has to read back as the text
/// this report means.
pub fn shell_word(text: &str) -> String {
    let plain = !text.is_empty()
        && text
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "-_./=:@%+,".contains(c));
    if plain {
        return text.to_string();
    }
    format!("'{}'", text.replace('\'', "'\\''"))
}
