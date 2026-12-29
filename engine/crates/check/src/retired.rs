// SPDX-License-Identifier: Apache-2.0
//! A Document-origin check: the terms a language regime retired.
//!
//! # This rule is a closed decision, implemented
//!
//! [Q21](../../../../docs/spec/decisions.md) settled where a retirement
//! lives: "It belongs to the language regime and never to a voice regime, and
//! the reason is scope. A voice regime binds per kind, and its `narrative`
//! value exempts a kind entirely. A retired term is retired in a proposal as
//! much as in a specification."
//!
//! [The taxonomy model](../../../../docs/spec/taxonomy-model.md#the-language-regime-carries-the-terms-that-the-corpus-retired)
//! states the shape and the reason for it: "A judgment that a corpus no longer
//! uses a term is a promise about the text, on the same terms as a spelling
//! lexicon. Today that judgment exists only as prose and a diff, so no
//! mechanism inherits it. `retired_terms` is where it becomes data."
//!
//! # The replacement decides the posture, and [the taxonomy model](../../../../docs/spec/taxonomy-model.md) decides that
//!
//! "With one, the fix is a substitution, which meets the mechanical-and-total
//! bar of [the check layer](../../../../docs/spec/check-layer.md#fixability), and the
//! check offers a patch. Without one, the finding carries remediation prose and
//! no patch. A retired term is the usual case for the first shape. A retired
//! *framing* is the usual case for the second, and no lexicon repairs it for
//! the author."
//!
//! So severity here is read off the entry rather than fixed by the rule. An
//! entry with a replacement is an error, because the remediation is a
//! substitution. An entry without one is advisory, because the remediation is a
//! rewrite. Neither is a judgment this file makes about a particular word.
//!
//! # The words that exempt an occurrence
//!
//! An entry can carry `not_after`, a list of words. `very` is filler in `very
//! long` and says which one in `the very page`, so the shipped entry carries
//! `not_after: [the]`. The rule reads every occurrence in a sentence and
//! reports the first one that no such word is directly before.
//!
//! # The list this rule moved
//!
//! `CLAUDE.md` carried the stock-phrase list in prose and `tools/ste-lint.py`
//! carried it as ten regular expressions. This repository's overlay now carries
//! it as data, which is the whole of what the move buys: a house that retires
//! one more phrase edits its taxonomy and no code.
//!
//! # What it reads
//!
//! [`headwater_doc::Sentence::prose`] and nothing else, which is the text the
//! parser says this author wrote as prose, without its web and mail addresses.
//! A term inside a code span or a block quote is somebody else's word, and
//! [authoring and lifecycle](../../../../docs/spec/authoring-and-lifecycle.md#what-a-lexical-rule-gets-wrong-and-where-posture-comes-from)
//! puts both outside a lexical rule by construction.

use crate::finding::{Finding, Severity};
use crate::instance::Outcome;
use crate::scope::{DocumentCheck, DocumentView, OutsideCheck};
use crate::shape::{LanguageRegime, Shape};

pub const RULE: &str = "language.retired_term.used";

/// The check, generated from the language regimes and the kinds that bind them.
pub struct Retired {
    bound: Vec<Bound>,
    /// One binding per regime that lists paths outside the corpus root, with
    /// an empty `kind`.
    outside: Vec<Bound>,
    /// The facet in the `scent` role, resolved once from the shape. A retired
    /// term is retired wherever this document's author wrote it, and
    /// [`crate::frontmatter`] states why the population is a role.
    scent: Option<String>,
}

struct Bound {
    kind: String,
    regime: String,
    /// The sections that the kind can require. A heading that names one is the
    /// text of the contract, so this rule does not read it. Empty for a path
    /// outside the corpus root, which has no kind.
    sections: Vec<String>,
    terms: Vec<Term>,
}

#[derive(Clone)]
struct Term {
    /// Matched in lower case, at word boundaries.
    term: String,
    reason: String,
    replacement: Option<String>,
    /// In lower case, as the text it is compared with is.
    not_after: Vec<String>,
}

impl Term {
    /// Whether `text`, in lower case, writes this term where no word of
    /// `not_after` exempts it, and whether it also writes it where one does.
    ///
    /// Every occurrence is read and not the first alone, because `the very
    /// page is very long` writes an exempt one before a reported one.
    fn occurrences(&self, text: &str) -> Occurrences {
        let mut found = Occurrences::default();
        let mut from = 0;
        while let Some(offset) = crate::voice::word_at(&text[from..], &self.term) {
            // `word_at` reads a slice, and a slice has no character before
            // its start. Every slice here starts at the end of a whole word,
            // where the next character is not part of one, so the boundary it
            // finds is the boundary of the text.
            let at = from + offset;
            if self.exempt(&text[..at]) {
                found.exempt = true;
            } else if found.reported.is_none() {
                found.reported = Some(at);
            }
            from = at + self.term.len();
        }
        found
    }

    /// Whether one word of `not_after` ends `before`, with one white-space
    /// character between it and the term.
    ///
    /// One and not several: a code span or a quotation between the two leaves
    /// the authored text with a space from each side of it, and the word is
    /// then not directly before the term.
    fn exempt(&self, before: &str) -> bool {
        let Some(before) = before.strip_suffix(char::is_whitespace) else {
            return false;
        };
        self.not_after.iter().any(|word| {
            before.strip_suffix(word.as_str()).is_some_and(|rest| {
                !word.is_empty() && !rest.chars().next_back().is_some_and(crate::voice::is_word)
            })
        })
    }
}

/// What one sentence holds of one term.
#[derive(Debug, Default, PartialEq, Eq)]
struct Occurrences {
    /// The byte offset of the first occurrence that is a finding.
    reported: Option<usize>,
    /// Whether a word of `not_after` exempted an occurrence.
    exempt: bool,
}

impl Retired {
    /// The generation step, in full.
    ///
    /// A regime that retires nothing generates no instance. That is the same
    /// absence [`crate::voice`] reports for a regime that forbids nothing: an
    /// instance over one would count a document as checked by a rule with
    /// nothing to check, and [the check layer](../../../../docs/spec/check-layer.md)
    /// makes coverage mean the opposite of that.
    ///
    /// A regime that lists paths outside the corpus root binds those paths on
    /// the same terms (HW-DR-0084 clause 4), in a second list keyed on the
    /// regime. See [`crate::scope::over_outside_root`].
    pub fn over(shape: &Shape) -> Self {
        let bound = shape
            .kinds
            .iter()
            .filter_map(|kind| {
                let sections = shape.required_sections(&kind.name);
                bind(&kind.name, shape.language_of(&kind.name)?, sections)
            })
            .collect();
        let outside = shape
            .language
            .iter()
            .filter(|regime| !regime.outside_root.is_empty())
            .filter_map(|regime| bind("", regime, Vec::new()))
            .collect();
        Retired {
            bound,
            outside,
            scent: crate::frontmatter::scent_facet(shape),
        }
    }

    fn bound_to(&self, kind: &str) -> Option<&Bound> {
        self.bound.iter().find(|bound| bound.kind == kind)
    }

    /// Each regime that a kind or a path outside the corpus root binds, with
    /// the number of distinct terms it retires, in name order and each once
    /// (#1492). A regime that retires nothing binds nothing, so it is not here.
    pub fn pattern_sets(&self) -> Vec<(String, usize)> {
        let mut sets = std::collections::BTreeMap::new();
        for bound in self.bound.iter().chain(&self.outside) {
            sets.entry(bound.regime.clone()).or_insert_with(|| {
                bound
                    .terms
                    .iter()
                    .map(|term| term.term.as_str())
                    .collect::<std::collections::BTreeSet<_>>()
                    .len()
            });
        }
        sets.into_iter().collect()
    }

    /// The binding a view is read under: its regime for a path outside the
    /// corpus root, and its kind for every other document.
    fn bound_for(&self, view: &DocumentView<'_>) -> Option<&Bound> {
        match view.outside_regime() {
            Some(regime) => self.outside.iter().find(|bound| bound.regime == regime),
            None => self.bound_to(view.kind()),
        }
    }
}

/// The message of a finding of this rule. [`named`] reads it back, and the two
/// are beside each other so that neither moves alone.
fn message(regime: &str, term: &str, subject: &str, reason: &str) -> String {
    format!("`{regime}` retires `{term}`, and {subject} writes it: {reason}")
}

/// The regime and the term that the message of a finding of this rule names,
/// and nothing for a message [`message`] did not write. The saturation count
/// reads it, for the reason [`crate::voice::named`] gives (#1492).
pub fn named(message: &str) -> Option<(&str, &str)> {
    let (regime, rest) = message.strip_prefix('`')?.split_once("` retires `")?;
    let (term, _) = rest.split_once("`, and ")?;
    Some((regime, term))
}

/// One binding of the rule to a regime, and nothing for a regime that retires
/// nothing.
fn bind(kind: &str, regime: &LanguageRegime, sections: Vec<String>) -> Option<Bound> {
    if regime.retired_terms.is_empty() {
        return None;
    }
    Some(Bound {
        kind: kind.to_string(),
        regime: regime.name.clone(),
        sections,
        terms: regime
            .retired_terms
            .iter()
            .map(|entry| Term {
                term: entry.term.to_lowercase(),
                reason: entry.reason.clone(),
                replacement: entry.replacement.clone(),
                not_after: entry
                    .not_after
                    .iter()
                    .map(|word| word.to_lowercase())
                    .collect(),
            })
            .collect(),
    })
}

impl OutsideCheck for Retired {
    fn binds_regime(&self, regime: &str) -> bool {
        self.outside.iter().any(|bound| bound.regime == regime)
    }
}

impl DocumentCheck for Retired {
    const RULE: &'static str = self::RULE;
    /// Edition two widens the population to the facet in the `scent` role. The
    /// list itself is data, so a taxonomy that retires one more term does not
    /// raise this: the resolved taxonomy is already part of what the cache keys
    /// on. The population is not data, and a warm cache would serve edition
    /// one's verdict over every document this rule already read.
    ///
    /// **Edition three, on 2026-09-11.** #783 moved the inline quotation out of
    /// this rule's population. The parse now marks a quotation inside a
    /// sentence as another author's, so `Sentence::authored` drops it and this
    /// rule never receives it. No pattern here moved, and that is exactly why
    /// the number has to: the document, the lock and the rule are all
    /// unchanged, so a warm cache from the previous engine would serve the old
    /// verdict on every document that quotes anybody and the change would read
    /// as working while it did nothing.
    ///
    /// **Edition four, on 2026-09-26 ([#1151](https://github.com/headwater-ai/headwater/issues/1151)).**
    /// The splitter in `headwater-doc` now opens a sentence at a name whose
    /// shape says it is a name, such as `n8n` or `macOS`, and at an issue
    /// reference such as `#791`. Before, each of these merged into the sentence
    /// before it. This rule locates each finding by the sentence that holds it, so the position of a finding in the second sentence of a merged pair moves. No pattern here moved, and the document, the lock and
    /// the rule are all unchanged, so a warm cache from the previous engine
    /// would serve the merged verdict and the fix would read as working while
    /// it did nothing.
    ///
    /// **Edition five, on 2026-09-27 ([#1228](https://github.com/headwater-ai/headwater/issues/1228)).**
    /// The splitter in `headwater-doc` now holds `U.S.C.` as an abbreviation,
    /// so `12 U.S.C. 101.` stays one sentence. It also retires the miss of
    /// [#1218](https://github.com/headwater-ai/headwater/issues/1218), which
    /// added `U.S.`, `U.K.`, `a.m.`, `p.m.` and `Ph.D.` and raised no edition.
    /// This rule locates each finding by the sentence that holds it, so the position of a finding after the citation moves. The document, the lock and the rule are all unchanged, so a warm
    /// cache from the previous engine would serve the split verdict. The
    /// `Sentence boundaries` paragraph of `fixtures/check/spec/07-prose-defects.md`
    /// holds each dotted entry, so `tests/editions.rs` fails the next
    /// splitter change that moves one of them and leaves this number alone.
    ///
    /// **Edition six, on 2026-09-28 ([#1262](https://github.com/headwater-ai/headwater/issues/1262)).**
    /// An abbreviation in the splitter in `headwater-doc` now matches prose letters only.
    /// Before, the last letters of a code span such as `--no` or `etc` and the period after it read as `no.` or `etc.`, and the sentence after it merged into it.
    /// This rule locates each finding by the sentence that holds it, so the position of a finding in the second sentence of the pair moves. The document, the lock and the rule are all unchanged, so a warm
    /// cache from the previous engine would serve the merged verdict. The
    /// `Sentence boundaries` paragraph of `fixtures/check/spec/07-prose-defects.md`
    /// ends a sentence on the code spans `no` and `--no`. The pair after `no` is past the length limit only while merged, and the sentence after `--no` writes a retired term and a future, so `tests/editions.rs` holds this change for all three rules.
    ///
    /// **Edition seven, on 2026-12-18 ([#2441](https://github.com/headwater-ai/headwater/issues/2441)).**
    /// The body scan in `headwater-doc` now skips one byte order mark at byte 0 of a file with no front matter.
    /// Before, the block on line 1 of such a file read as a paragraph, and a closing fence there opened a code block that ran to the end of the file, so this rule read a term in code as prose and missed a term in the prose after it.
    /// Only a path outside the corpus root that a language regime lists reaches this rule with no front matter. The file, the lock and the rule are all unchanged, so a warm cache from the previous engine would serve the old verdict.
    /// No recorded corpus of `tests/editions.rs` holds such a file, so this number alone holds the change (HW-OBL-0074).
    ///
    /// **Edition eight, on 2026-12-26 ([#2633](https://github.com/headwater-ai/headwater/issues/2633)).**
    /// An entry can carry `not_after`, and an occurrence directly after one of those words is not reported.
    /// A lock can hold the member before the engine that reads it does, because a reader of a lock ignores a member it does not know. An older engine would then have written the finding for `the very` into the cache under edition seven, and a warm cache would serve it.
    ///
    /// **Edition nine, on 2026-12-28 ([#2843](https://github.com/headwater-ai/headwater/issues/2843)).**
    /// The heading of a section that the kind can require is the text of the contract, and this rule passes over it (HW-DR-0206).
    /// Before, an author had no text that satisfied both this rule and `section.required.missing`, and `check --fix` broke the contract. The document, the lock and the declared rule are all unchanged, so a warm cache from the previous engine would serve the old finding.
    /// No recorded corpus of `tests/editions.rs` holds such a heading, so this number alone holds the change (HW-OBL-0074).
    ///
    /// **Edition ten, on 2026-12-29 ([#2861](https://github.com/headwater-ai/headwater/issues/2861)).**
    /// This rule passes over a web or mail address and no longer reads its letters as words (`Sentence::prose`).
    /// The document, the lock and the declared rule are all unchanged, so a warm cache from the previous engine would serve the finding on the address.
    /// No recorded corpus of `tests/editions.rs` holds an address, so this number alone holds the change (HW-OBL-0074).
    ///
    /// **Edition eleven, on 2026-12-29 ([#2817](https://github.com/headwater-ai/headwater/issues/2817)).**
    /// The body scan reads a footnote as text, so this rule reads the words of a note that it did not see before.
    /// The document, the lock and the rule are all unchanged, so a warm cache from the previous engine would serve the old verdict.
    /// No recorded corpus of `tests/editions.rs` holds a footnote, so this number alone holds the change (HW-OBL-0074).
    ///
    /// Raise the rule version when a rule's behavior changes.
    const VERSION: u32 = 11;
    const NEEDS_BODY: bool = true;

    fn instantiates(&self, kind: &str) -> bool {
        self.bound_to(kind).is_some()
    }

    fn evaluate(&self, view: &DocumentView<'_>) -> Outcome {
        let Some(bound) = self.bound_for(view) else {
            return Outcome::Passed;
        };
        let body = view.body();
        let scent = self
            .scent
            .as_deref()
            .and_then(|facet| crate::frontmatter::Scent::of(view, facet));

        let mut findings = Vec::new();
        let prose = body
            .into_iter()
            .flat_map(|body| {
                crate::sections::sentences_outside_contract(body, &bound.sections)
                    .into_iter()
                    .map(move |s| (s, Some(body)))
            })
            .chain(
                scent
                    .iter()
                    .flat_map(|scent| scent.sentences.iter().cloned().map(|s| (s, None))),
            );
        for (sentence, in_body) in prose {
            // Where the finding points, and what it calls the text it read.
            // Front matter anchors at the start of the value the author wrote,
            // for the reason `crate::frontmatter` states.
            let (line, column, subject) = match (in_body, &scent) {
                (Some(_), _) => (
                    sentence.span.start.line,
                    sentence.span.start.col,
                    "this sentence".to_string(),
                ),
                (None, Some(scent)) => (
                    scent.span.start.line,
                    scent.span.start.col,
                    format!("the `{}` facet", scent.facet),
                ),
                // Unreachable: a sentence outside the body comes from the scent.
                (None, None) => (0, 0, "this sentence".to_string()),
            };
            let text = sentence.prose.to_lowercase();
            for term in &bound.terms {
                let occurrences = term.occurrences(&text);
                let Some(at) = occurrences.reported else {
                    continue;
                };
                // The term as the author wrote it, which is what a patch has to
                // replace and what decides the case the replacement takes. The
                // match above was over the lowered text, so an offset into it
                // is an offset into the prose exactly when lowering
                // moved no byte. It does move one for a handful of characters
                // outside this corpus, and a patch is the irreversible half, so
                // the guard is a length rather than an assumption.
                let written = match text.len() == sentence.prose.len() {
                    false => None,
                    true => sentence
                        .prose
                        .get(at..at + term.term.len())
                        .map(str::to_string),
                };
                // A sentence of front matter reaches no patch shape at all. The
                // one this rule places replaces a byte range of a body, and
                // HW-OBL-0103 records that nothing of this engine edits a
                // mapping. A sentence that also holds an exempt occurrence reaches
                // none either: `substitution` finds the word again by itself, and
                // the first one it finds can be the exempt one.
                let patch = match (&written, &term.replacement, in_body) {
                    (Some(written), Some(replacement), Some(body)) if !occurrences.exempt => {
                        crate::patch::substitution(
                            view.path(),
                            body,
                            &sentence,
                            written,
                            &crate::patch::matching_case(written, replacement),
                        )
                    }
                    _ => None,
                };
                findings.push(Finding {
                    rule: self::RULE,
                    severity: match term.replacement {
                        Some(_) => Severity::Error,
                        None => Severity::Warn,
                    },
                    obligation: None,
                    path: view.path().to_string(),
                    line,
                    column,
                    message: message(&bound.regime, &term.term, &subject, &term.reason),
                    remediation: match (&term.replacement, in_body) {
                        (Some(replacement), Some(_)) => format!("write `{replacement}`"),
                        (Some(replacement), None) => format!(
                            "write `{replacement}`, by hand: no patch of this engine edits front matter"
                        ),
                        (None, _) => format!("rewrite the sentence without `{}`", term.term),
                    },
                    // The taxonomy model (docs/spec/taxonomy-model.md) decides this, and it is the one place in the engine
                    // where a taxonomy entry rather than a rule says whether the
                    // fix is mechanical. An entry with a replacement whose term
                    // this engine cannot place in the source carries the same
                    // remediation prose and no patch.
                    patch,
                });
            }
        }
        findings.sort_by_key(|finding| (finding.line, finding.column));
        Outcome::failed(findings)
    }
}

#[cfg(test)]
mod tests {
    use super::{Occurrences, Term};

    fn read(not_after: &[&str], text: &str) -> Occurrences {
        Term {
            term: "very".to_string(),
            reason: String::new(),
            replacement: None,
            not_after: not_after.iter().map(|word| word.to_string()).collect(),
        }
        .occurrences(text)
    }

    #[test]
    fn a_word_directly_before_the_term_exempts_that_occurrence_alone() {
        for (text, reported, exempt) in [
            ("the very page", None, true),
            ("the\nvery page", None, true),
            ("on the very page", None, true),
            ("a very long page", Some(2), false),
            ("very long", Some(0), false),
            ("the very page is very long", Some(17), true),
            ("a very long page and the very one", Some(2), true),
            ("the very, very long page", Some(10), true),
            // The word ends another word, or a character stands between.
            ("bathe very often", Some(6), false),
            ("the, very long", Some(5), false),
            // A code span or a quotation stood between the two.
            ("the  very", Some(5), false),
            ("the every page", None, false),
        ] {
            assert_eq!(
                read(&["the"], text),
                Occurrences { reported, exempt },
                "{text}"
            );
        }
    }

    #[test]
    fn a_term_with_no_such_word_is_reported_at_its_first_occurrence() {
        for not_after in [&[][..], &[""][..]] {
            assert_eq!(
                read(not_after, "the very page is very long"),
                Occurrences {
                    reported: Some(4),
                    exempt: false
                }
            );
        }
        assert_eq!(read(&["a", "the"], "the very page").reported, None);
    }
}
