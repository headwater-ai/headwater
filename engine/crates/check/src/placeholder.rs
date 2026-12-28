// SPDX-License-Identifier: Apache-2.0
//! A Document-origin check: the text the scaffolder writes for a person to
//! replace, still in the document.
//!
//! `headwater new` and the MCP `new` tool write a document that passes every
//! other rule, because the headings a kind requires are there and every facet
//! carries a value. Where the scaffolder cannot determine the content, it
//! writes a prompt instead: [`SECTION_PROMPT`] under each heading, and
//! [`SCENT_PROMPT`] or [`facet_prompt`] as a facet value. Before this rule, a
//! document that still held those prompts passed `headwater check --strict`
//! with no finding that named the file
//! ([HW-OBL-0113](../../../../docs/obligations/0113-every-check-passes-a-document-that-is-still-the-scaffolder-s-placeholder.md)).
//!
//! # One source for the strings
//!
//! The scaffolder reads the three prompts from this module, because the
//! scaffold crate depends on this one and not the other way round. A prompt
//! that the scaffolder writes and this rule does not know would bring back
//! the silent pass, and `headwater-scaffold`'s pipeline test asserts that the
//! rule names each prompt a scaffolded document carries.
//!
//! # What matches, and what does not
//!
//! The match is exact, so detection is total and no judgment decides it:
//!
//! - a paragraph whose whole text, trimmed, is [`SECTION_PROMPT`], and every
//!   run of which the document's own author wrote. The prompt inside a fenced
//!   block, an inline code span or a block quotation is a quotation of the
//!   prompt. A paragraph that goes on after the prompt, such as
//!   `TODO write this section. The pool holds eight connections.`, is a
//!   section somebody started to write. A list item or a heading that reads
//!   the prompt is not where the scaffolder writes it. None of these is
//!   reported.
//! - a top-level scalar facet whose value is [`SCENT_PROMPT`], or is
//!   [`facet_prompt`] of its own key.
//!
//! The neighbor rule that this one is not is "a paragraph that starts with
//! `TODO`". An authored `TODO: pick the pool size before launch.` is an
//! author's note, and this rule does not read it.
//!
//! # A required section with nothing under its heading
//!
//! A person who deletes the prompt and writes nothing in its place leaves a
//! section that is as unwritten as one that still holds the prompt, and before
//! the second edition of this rule that document passed with no finding (#2373).
//! So the rule also names each top-level heading that names a section the kind
//! requires, at the document's own values where `sections.require_when` owes
//! the section only in one state, matched by [`crate::sections::required_headings`], the one copy of
//! the comparison that `section.required.missing` makes, when its range holds
//! nothing:
//!
//! - The range runs from the heading to the next top-level heading of the same
//!   level or a higher one, or to the end of the body.
//! - It holds nothing when every block in it is a top-level heading or raw HTML
//!   whose whole text is HTML comments, such as a `headwater allow` directive.
//!   Any other block is content: a paragraph, a list item, a table cell, a code
//!   block, and a quotation, whose remedy is not "write the section". A link or
//!   an image outside the headings is content too, such as an image with no
//!   alternative text.
//! - So a section that holds only sub-headings, each with text below it, has
//!   content and gives no finding. A section that holds only sub-headings and
//!   no text anywhere in its range is empty, and gives one finding at the
//!   required heading.
//! - A section that still holds the prompt has a paragraph, so only the prompt
//!   finding names it, and nothing is reported twice.
//!
//! The finding is the same warning with no patch, for the reason the next
//! section gives. An authored `TODO` under a heading is still content.
//!
//! The empty section is a finding of this rule, not of a rule of its own,
//! because the defect is the one this rule names: the section is unwritten,
//! and the remedy is to write it. Reopen that question when an adopter needs
//! an empty section at a different posture from a leftover prompt, because the
//! two would then need separate rules and separate controls.
//!
//! # Every lifecycle state, `draft` included
//!
//! The measured case in HW-OBL-0113 is a draft that the MCP `new` tool wrote.
//! A rule that skipped `draft` would skip the case it exists for.
//!
//! # A warning, with no fix
//!
//! [The check layer](../../../../docs/spec/check-layer.md#fixability) makes a defect
//! an error when its remedy is mechanical. The remedy here is to write the
//! section or the summary, and that is a rewrite, so the finding is advisory.
//! [`crate::sections`] reads the opposite way, and the difference is the
//! remedy and not the detection: a missing heading is an error because adding
//! it is the one repair, and the content under it is a person's to write. An
//! adopter who wants a placeholder to fail a strict run binds this rule with a
//! control whose posture is blocking.

use crate::finding::{at, Finding, Severity};
use crate::instance::Outcome;
use crate::scope::{DocumentCheck, DocumentView};
use crate::shape::Shape;
use headwater_doc::body::{BlockKind, Body, Ownership};

pub const RULE: &str = "scaffold.placeholder.unwritten";

/// The text the scaffolder writes under each heading it adds.
pub const SECTION_PROMPT: &str = "TODO write this section.";

/// The value the scaffolder writes for a facet whose role is `scent`, when
/// nothing determines it.
pub const SCENT_PROMPT: &str =
    "TODO one sentence: what a reader learns here, which is what routing reads";

/// The value the scaffolder writes for any other facet it cannot determine.
pub fn facet_prompt(facet: &str) -> String {
    format!("TODO {facet}")
}

/// The check, generated from the kinds a scaffolder can write a prompt into.
///
/// The scaffolder writes a prompt under each heading a kind requires and into
/// each facet a kind requires that nothing determines, and nowhere else. So a
/// kind that requires neither a section nor a facet has no instance, on the
/// accounting [`crate::facet_required`] states: an instance that could only
/// ever pass counts a document as checked by a rule that had nothing to check.
/// The match itself reads every top-level facet and every paragraph, because
/// a prompt an author copied into a facet the kind does not require is still
/// a prompt.
pub struct Placeholder {
    /// Each kind the rule instantiates, and the sections its contract names
    /// with the condition of each. The sections a document owes at its own
    /// values are the headings whose range the empty-section reading reads.
    kinds: Vec<(String, Vec<crate::sections::Owed>)>,
}

impl Placeholder {
    /// The generation step, in full.
    pub fn over(shape: &Shape) -> Self {
        Placeholder {
            kinds: shape
                .kinds
                .iter()
                .filter(|kind| {
                    !shape.required_sections(&kind.name).is_empty()
                        || !shape.required_facets(&kind.name).is_empty()
                })
                .map(|kind| {
                    (
                        kind.name.clone(),
                        crate::sections::contract_of(shape, &kind.name),
                    )
                })
                .collect(),
        }
    }
}

impl DocumentCheck for Placeholder {
    const RULE: &'static str = self::RULE;
    /// The second edition, and this one also names a required section with
    /// nothing under its heading (#2373), so it reports a document that the
    /// first edition passed. Edition 3 reads only the sections the document
    /// owes at its own values, so an empty heading of a section that
    /// `sections.require_when` owes in another state is not named (#2374,
    /// HW-DR-0182). Edition 4 finds a required heading by its title, as
    /// edition 4 of `section.required.missing` does, so it names an empty
    /// `## Context <!-- note -->` that edition 3 did not read (#2535).
    ///
    /// **Edition five, on 2026-12-28 ([#2817](https://github.com/headwater-ai/headwater/issues/2817)).**
    /// The body scan reads a footnote as blocks of the page, so what stands in a section and which headings a page has can both change.
    /// The document, the lock and the rule are all unchanged, so a warm cache from the previous engine would serve the old verdict.
    /// No recorded corpus of `tests/editions.rs` holds a footnote, so this number alone holds the change (HW-OBL-0074).
    ///
    /// Raise the rule version when a rule's behavior changes.
    const VERSION: u32 = 5;
    /// The section prompt is in the body.
    const NEEDS_BODY: bool = true;

    fn instantiates(&self, kind: &str) -> bool {
        self.kinds.iter().any(|(known, _)| known == kind)
    }

    fn evaluate(&self, view: &DocumentView<'_>) -> Outcome {
        let path = view.path();
        let mut findings: Vec<Finding> = view
            .facets()
            .iter()
            .filter(|entry| {
                entry.value.value.as_scalar().is_some_and(|scalar| {
                    scalar.text == SCENT_PROMPT || scalar.text == facet_prompt(&entry.key.value)
                })
            })
            .map(|entry| {
                let facet = &entry.key.value;
                let (line, column) = at(Some(entry.value.span));
                Finding {
                    rule: self::RULE,
                    severity: Severity::Warn,
                    obligation: None,
                    path: path.to_string(),
                    line,
                    column,
                    message: format!(
                        "`{facet}` still holds the prompt the scaffolder wrote for a person to replace"
                    ),
                    remediation: format!("write the value of `{facet}` into {path}"),
                    patch: None,
                }
            })
            .collect();
        if let Some(body) = view.body() {
            findings.extend(
                // One test of ownership covers both exclusions: a run inside a
                // block quotation is `Quoted` and a run in a code block or a
                // code span is `Code`, so the parser decides each of them once.
                body.blocks
                    .iter()
                    .filter(|block| block.kind == BlockKind::Paragraph)
                    .filter(|block| {
                        block
                            .runs
                            .iter()
                            .all(|run| run.ownership == Ownership::Authored)
                    })
                    .filter(|block| block.text().trim() == SECTION_PROMPT)
                    .map(|block| {
                        let (line, column) = at(Some(block.span));
                        Finding {
                            rule: self::RULE,
                            severity: Severity::Warn,
                            obligation: None,
                            path: path.to_string(),
                            line,
                            column,
                            message: format!(
                                "this section still reads `{SECTION_PROMPT}`, the prompt the scaffolder wrote for a person to replace"
                            ),
                            remediation: format!(
                                "write the section in {path}, in place of the prompt"
                            ),
                            patch: None,
                        }
                    }),
            );
            let kind = view.kind();
            let contract = self
                .kinds
                .iter()
                .find(|(known, _)| known == kind)
                .map(|(_, sections)| sections.as_slice())
                .unwrap_or_default();
            let required = crate::sections::owed_at(contract, view.resolved());
            findings.extend(empty_sections(body, &required).into_iter().map(
                |(index, section)| {
                    let (line, column) = at(Some(body.blocks[index].span));
                    Finding {
                        rule: self::RULE,
                        severity: Severity::Warn,
                        obligation: None,
                        path: path.to_string(),
                        line,
                        column,
                        message: format!(
                            "the section `{section}` that `{kind}` requires has nothing under its heading"
                        ),
                        remediation: format!(
                            "write the section `{section}` in {path}, under its heading"
                        ),
                        patch: None,
                    }
                },
            ));
        }
        Outcome::failed(findings)
    }
}

/// Each required heading whose range holds nothing, as the module doc states
/// it: the index of the heading's block, and the section it names.
///
/// The scanner keeps no block that holds no text, so an image with no
/// alternative text reaches `body.links` and not `body.blocks`. A link or an
/// image in the range, outside every heading in it, is content too.
fn empty_sections<'a>(body: &Body, required: &'a [String]) -> Vec<(usize, &'a str)> {
    crate::sections::required_headings(body, required)
        .into_iter()
        .filter(|(index, _)| {
            let heading = &body.blocks[*index];
            let Some(level) = heading.level() else {
                return false;
            };
            let mut html = String::new();
            let mut headings = vec![heading.span];
            let mut end = usize::MAX;
            for block in &body.blocks[index + 1..] {
                if let Some(next) = block.opens_section() {
                    if next <= level {
                        end = block.span.start.offset;
                        break;
                    }
                    headings.push(block.span);
                    continue;
                }
                match block.kind {
                    BlockKind::Html => html.push_str(&block.text()),
                    _ => return false,
                }
            }
            let linked = body.links.iter().any(|link| {
                let at = link.span.start.offset;
                at > heading.span.start.offset
                    && at < end
                    && !headings
                        .iter()
                        .any(|span| span.start.offset <= at && at < span.end.offset)
            });
            !linked && comments_only(&html)
        })
        .collect()
}

/// Whether raw HTML is nothing but comments and white space. An unclosed
/// comment counts as content, because the parser hides everything after it,
/// so the rule cannot tell what the section holds.
fn comments_only(html: &str) -> bool {
    let mut rest = html.trim_start();
    while !rest.is_empty() {
        let Some(open) = rest.strip_prefix("<!--") else {
            return false;
        };
        let Some(close) = open.find("-->") else {
            return false;
        };
        rest = open[close + 3..].trim_start();
    }
    true
}

#[cfg(test)]
mod tests {
    use super::empty_sections;

    /// A heading in a footnote ends no section, so what stands before the next
    /// heading of the page is content of the section above it (#2817).
    #[test]
    fn a_heading_in_a_footnote_ends_no_section() {
        let empty = |source: &str| {
            let body = headwater_doc::body::scan(source, source, 0);
            empty_sections(&body, &["Context".to_string()]).len()
        };
        assert_eq!(empty("## Context\n\n[^1]: ## Aside\n\n## Next\n"), 0);
        assert_eq!(empty("## Context\n\n## Aside\n\n## Next\n"), 1);
    }
}
