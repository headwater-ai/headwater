// SPDX-License-Identifier: Apache-2.0
//! A Document-origin check: the sections a kind's contract requires.
//!
//! [The check layer](../../../../docs/spec/check-layer.md#the-five-origins-of-a-check)
//! lists the section contract beside voice among the Document-origin examples,
//! and this one is generated the way a Shape check is. Nothing here names a
//! kind or a heading: the set comes from
//! [`crate::shape::Shape::required_sections`], which reads `sections.require`
//! and `sections.require_when` along the `is_a` chain, and a section owed
//! under a condition is held only where
//! [`crate::shape::Shape::sections_owed`] says the document's values owe it.
//!
//! # Why a mis-parsed heading is the failure this rule is measured by
//!
//! [The check layer](../../../../docs/spec/check-layer.md#the-correctness-roots) uses
//! this rule as its example of a silent pass: "a mis-parsed heading lets a
//! section contract hold with no finding anywhere". The headings come from the
//! CommonMark parse rather than from a scan for `#`, so a `# Decision` inside a
//! fenced block satisfies nothing, and a setext heading over `-----` satisfies
//! what it says.
//!
//! # A contract is about a heading, not about a level
//!
//! `sections: {require: [Context, Decision, Consequences]}` names three
//! headings and no depth. So the match is on the text of any heading at any
//! level, case-insensitively, and a document that writes `## Decision` where a
//! sibling writes `### Decision` satisfies the same contract. The meta-schema
//! declares no level, and a rule that assumed one would report a document that
//! obeys every declaration a taxonomy made.
//!
//! # Severity, and the fix it does not offer
//!
//! An error, on the terms [`crate::facet_required`] states: a required section
//! is either there or it is not, and no judgment decides which. What judgment
//! decides is the *content*, and that is why no patch comes with the finding.
//! [The check layer](../../../../docs/spec/check-layer.md#fixability) names this case
//! among the ones a fix may never be offered for: "to rewrite a section to
//! satisfy a contract" is not mechanical, and an empty heading inserted to
//! silence a check is worse than the finding.

use crate::finding::{Finding, Severity};
use crate::instance::Outcome;
use crate::scope::{DocumentCheck, DocumentView};
use crate::shape::Shape;
use headwater_doc::body::Body;

pub const RULE: &str = "section.required.missing";

/// The check, generated from the section contracts.
pub struct Sections {
    /// Each kind, and every section a document of it can owe.
    owed: Vec<(String, Vec<Owed>)>,
}

/// One section of a kind's contract, and the condition under which it is
/// owed: `None` when it is owed whatever the document states.
pub(crate) type Owed = (String, Option<Vec<(String, String)>>);

/// Each section of `kind`'s contract, with the condition
/// [`Shape::section_condition`] gives it. What [`Sections`] and
/// [`crate::placeholder`] store at generation, so each document is held to
/// [`Shape::sections_owed`] without the shape in hand.
pub(crate) fn contract_of(shape: &Shape, kind: &str) -> Vec<Owed> {
    shape
        .required_sections(kind)
        .into_iter()
        .map(|section| {
            let condition = shape.section_condition(kind, &section).map(<[_]>::to_vec);
            (section, condition)
        })
        .collect()
}

/// The sections of a contract that a document with `front` owes: each one
/// with no condition, and each one whose condition holds on `front`. The same
/// answer as [`Shape::sections_owed`], over what [`contract_of`] stored.
pub(crate) fn owed_at(contract: &[Owed], front: &headwater_yaml::Mapping) -> Vec<String> {
    contract
        .iter()
        .filter(|(_, condition)| {
            condition
                .as_deref()
                .is_none_or(|condition| crate::shape::condition_holds(condition, front))
        })
        .map(|(section, _)| section.clone())
        .collect()
}

impl Sections {
    /// The generation step, in full.
    pub fn over(shape: &Shape) -> Self {
        Sections {
            owed: shape
                .kinds
                .iter()
                .map(|kind| (kind.name.clone(), contract_of(shape, &kind.name)))
                .filter(|(_, sections)| !sections.is_empty())
                .collect(),
        }
    }

    fn owed_by(&self, kind: &str) -> &[Owed] {
        self.owed
            .iter()
            .find(|(known, _)| known == kind)
            .map(|(_, sections)| sections.as_slice())
            .unwrap_or_default()
    }
}

impl DocumentCheck for Sections {
    const RULE: &'static str = self::RULE;
    /// The second edition, and this one reads a heading that ends in an
    /// explicit id by its text without the marker as well (HW-DR-0167), so it
    /// passes a document that the first edition reported. Edition 3 reads
    /// `sections.require_when`: a section owed under a condition is reported
    /// only where the condition holds on [`DocumentView::resolved`], so a
    /// value a bound folder supplies counts (#2374, HW-DR-0182). Edition 4
    /// reads the title of a heading, which is its text without inline HTML
    /// such as a comment, and compares a run of white space as one space. So
    /// it passes `## Context <!-- note -->`, which edition 3 reported (#2535).
    ///
    /// **Edition five, on 2026-12-28 ([#2817](https://github.com/headwater-ai/headwater/issues/2817)).**
    /// The body scan reads a footnote as blocks of the page, so what stands in a section and which headings a page has can both change.
    /// The document, the lock and the rule are all unchanged, so a warm cache from the previous engine would serve the old verdict.
    /// No recorded corpus of `tests/editions.rs` holds a footnote, so this number alone holds the change (HW-OBL-0074).
    ///
    /// Raise the rule version when a rule's behavior changes.
    const VERSION: u32 = 5;
    /// The headings are in the body, so the body is declared.
    const NEEDS_BODY: bool = true;

    /// A kind whose contract requires no section generates no instance, on the
    /// accounting [`crate::facet_required`] states.
    fn instantiates(&self, kind: &str) -> bool {
        !self.owed_by(kind).is_empty()
    }

    fn evaluate(&self, view: &DocumentView<'_>) -> Outcome {
        let Some(body) = view.body() else {
            return Outcome::Passed;
        };
        let kind = view.kind();
        let owed = owed_at(self.owed_by(kind), view.resolved());
        let findings = absent_from_body(body, &owed)
            .into_iter()
            .map(|section| Finding {
                rule: self::RULE,
                severity: Severity::Error,
                obligation: None,
                path: view.path().to_string(),
                // A heading that is absent has no line, the way a facet that is
                // absent has none. The document is the context.
                line: 0,
                column: 0,
                message: format!(
                    "`{kind}` requires the section `{section}`, and no heading of this document says so"
                ),
                remediation: format!(
                    "add a `{section}` heading to {}, with the content the kind is for",
                    view.path()
                ),
                patch: None,
            })
            .collect();
        Outcome::failed(findings)
    }
}

/// The sections a contract requires that a parsed body does not carry, in the
/// order the contract states them.
///
/// The one copy of the match. `evaluate` above asks it of a document the census
/// classified `Typed`, and
/// [`headwater_generate`](https://docs.rs/headwater-generate) asks it of a body
/// an emitter composed, before that body becomes a file. A generated document
/// reaches no document-scoped rule, so the emitter is the only reader it has;
/// two copies of this comparison would let the two readers disagree about what
/// a heading satisfies.
pub fn absent_from_body(body: &Body, required: &[String]) -> Vec<String> {
    let headings: Vec<String> = body
        .headings()
        .filter(|heading| heading.opens_section().is_some())
        .flat_map(names_of)
        .collect();
    required
        .iter()
        .filter(|section| !headings.contains(&normalized(section)))
        .cloned()
        .collect()
}

/// Each heading of a body that names a section a contract requires: the index
/// of its block in `body.blocks`, and the section it names, in document order.
///
/// The other side of [`absent_from_body`], and the same comparison:
/// [`crate::placeholder`] asks it for the range under each required heading,
/// and a heading that satisfies `section.required.missing` is the one whose
/// content that rule reads.
pub fn required_headings<'a>(body: &Body, required: &'a [String]) -> Vec<(usize, &'a str)> {
    body.blocks
        .iter()
        .enumerate()
        .filter(|(_, block)| block.opens_section().is_some())
        .filter_map(|(index, heading)| {
            let names = names_of(heading);
            required
                .iter()
                .find(|section| names.contains(&normalized(section)))
                .map(|section| (index, section.as_str()))
        })
        .collect()
}

/// The sentences of a body, without the heading of each section that
/// `required` names.
///
/// The text of such a heading is the taxonomy's and not the author's, so a
/// rule about which words an author writes passes over it (HW-DR-0206).
/// [`crate::language`] and [`crate::retired`] both read this list, and what it
/// leaves out is what [`required_headings`] finds: every heading that
/// satisfies `section.required.missing`, and no other. `required` is what
/// [`Shape::required_sections`] gives, so a section that the document does not
/// owe at its present values is in it too: a status change must not make a
/// heading wrong.
pub(crate) fn sentences_outside_contract(
    body: &Body,
    required: &[String],
) -> Vec<headwater_doc::Sentence> {
    let contract: Vec<_> = required_headings(body, required)
        .into_iter()
        .map(|(index, _)| body.blocks[index].span)
        .collect();
    let mut sentences = body.sentences();
    sentences.retain(|sentence| {
        let at = sentence.span.start.offset;
        !contract
            .iter()
            .any(|heading| (heading.start.offset..heading.end.offset).contains(&at))
    });
    sentences
}

/// The names a heading answers to.
///
/// A heading names its section by its whole text, by the text without an
/// explicit id at its end, or by its title, which drops its inline HTML too
/// (#2535). The whole text too, because a contract that `headwater infer`
/// wrote before HW-DR-0167 can name the braces, and one it wrote before #2535
/// can name a comment.
fn names_of(heading: &headwater_doc::body::Block) -> Vec<String> {
    let mut names = vec![normalized(&heading.text())];
    names.extend(
        heading
            .explicit_id()
            .map(|explicit| normalized(&explicit.text)),
    );
    names.push(normalized(&heading.title()));
    names
}

/// The same question, asked of the whole text of a Markdown file.
///
/// The front matter is split off first, for the reason `fragment`'s anchor
/// reader states: a `---` fence read as body gives the line above it a setext
/// heading, and a heading set that is too large is a heading set that confirms a
/// contract nothing wrote. A source with no front matter is scanned whole, which
/// is what the fallback arm is for.
pub fn absent_from_source(source: &str, required: &[String]) -> Vec<String> {
    let body = match headwater_doc::split::split(source) {
        Ok(split) => headwater_doc::body::scan(source, split.body, split.body_offset),
        Err(_) => headwater_doc::body::scan(source, source, 0),
    };
    absent_from_body(&body, required)
}

/// A heading, reduced to what a contract names.
///
/// Case and surrounding space are not part of a section name, and a run of
/// white space is one space: a comment that the title drops leaves two spaces
/// where a reader sees one (#2535). Everything else is: a contract that names
/// `Decision` is not satisfied by `Decisions`, and a rule that stemmed the
/// word would decide for an author what their heading means.
fn normalized(text: &str) -> String {
    text.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

#[cfg(test)]
mod tests {
    use super::absent_from_source;

    fn absent(source: &str, required: &str) -> Vec<String> {
        absent_from_source(source, &[required.to_string()])
    }

    /// A heading that ends in an explicit id names the section of its text
    /// without the marker, and of its whole text, which a contract written
    /// before HW-DR-0167 can name (#2394).
    #[test]
    fn a_heading_with_an_explicit_id_names_its_section() {
        assert!(absent("## Setup {#install}\n", "Setup").is_empty());
        assert!(absent("## Setup <!-- #install -->\n", "Setup").is_empty());
        assert!(absent("## Setup {#install}\n", "Setup {#install}").is_empty());
        assert_eq!(absent("## Setups {#setup}\n", "Setup"), ["Setup"]);
        assert_eq!(absent("## Use `{#x}`\n", "Use"), ["Use"]);
    }

    /// A heading inside a footnote is not a section of the page, as one inside
    /// a block quote is not (#2817).
    #[test]
    fn a_heading_in_a_footnote_names_no_section() {
        let source = "A[^1].\n\n[^1]: ## Setup\n\n    Text.\n";
        assert_eq!(absent(source, "Setup"), ["Setup"]);
        let body = headwater_doc::body::scan(source, source, 0);
        assert!(super::required_headings(&body, &["Setup".to_string()]).is_empty());
    }

    /// Inline HTML in a heading is not part of its title, so a comment on a
    /// required heading leaves the section named (#2535). Each row is a
    /// heading, the section a contract requires, and whether the heading
    /// satisfies it.
    #[test]
    fn a_heading_with_inline_html_names_the_section_of_its_title() {
        let rows: &[(&str, &str, bool)] = &[
            ("## Setup <!-- note -->", "Setup", true),
            ("## <!-- note --> Setup", "Setup", true),
            // The explicit id's own text keeps the comment, so the union of the
            // two older readers misses this row.
            ("## Setup <!-- note --> {#x}", "Setup", true),
            ("## Setup <!-- note --> <!-- #x -->", "Setup", true),
            ("## Set<!-- n -->up", "Setup", true),
            ("## <b>Setup</b>", "Setup", true),
            ("## Setup <!-- headwater allow=x -->", "Setup", true),
            // The whole text still answers, for a contract that names it.
            ("## Setup <!-- note -->", "Setup <!-- note -->", true),
            // A dropped comment leaves two spaces where a reader sees one.
            ("## Release <!-- n --> notes", "Release notes", true),
            ("## Release notes", "Release   notes", true),
            // A code span is not HTML and keeps its text.
            ("## Setup `<!-- note -->`", "Setup", false),
            // The text of a comment names nothing.
            ("## Setups <!-- Setup -->", "Setup", false),
            // A marker that is not at the end is not read, so it stays text.
            ("## Setup {#x} <!-- note -->", "Setup", false),
            ("## Setup {#x} <!-- note -->", "Setup {#x}", true),
        ];
        for (heading, required, satisfied) in rows {
            let missing = absent(&format!("{heading}\n"), required);
            assert_eq!(
                missing.is_empty(),
                *satisfied,
                "`{heading}` against a required `{required}`"
            );
        }
    }
}
