// SPDX-License-Identifier: Apache-2.0
//! A Document-origin check: the controlled language a kind declares.
//!
//! [The check layer](../../../../docs/spec/check-layer.md#the-five-origins-of-a-check)
//! lists normative language among the Document-origin examples, and a language
//! regime is where a taxonomy says which prose rules its documents obey.
//!
//! # The declaration this rule was written for is already committed
//!
//! `.headwater/overlay.yml` declares `regimes.language.ste_house` with
//! `controlled: ASD-STE100, profile: house`, binds it to three kinds, and says
//! in a comment what was wrong with that: "`tools/ste-lint.py` is the thing
//! that enforces it today ... the rule is in CLAUDE.md today, which is a place
//! no check can read". This rule is the place a check can read.
//!
//! # A profile the engine does not know skips, and says which one
//!
//! `language_regime` marks `controlled` a gap in the meta-schema, for a stated
//! reason: [the taxonomy model](../../../../docs/spec/taxonomy-model.md) names `none`, `ste-house` and `ste-strict`, this repository
//! writes `ASD-STE100` with a separate `profile`, and a closed set in the
//! language would refuse a committed source. So the engine matches the pairs it
//! knows, and an instance that meets any other pair **skips with a reason that
//! names it**. That keeps the gap visible per document. A regime whose
//! `controlled` is `none` generates no instance at all, because there is
//! nothing to be held to.
//!
//! # What the house profile holds prose to
//!
//! Three rules, and each one is an exact match rather than a judgment. Two of
//! the three are the reason [`headwater_doc::sentences`] exists.
//!
//! - **Sentence length**, ASD-STE100 writing rule 6.3 for descriptive text.
//!   Advisory: the remediation is a rewrite, and
//!   [The assurance model](../../../../docs/spec/assurance-model.md#where-promotion-cannot-finish)
//!   makes that permanently advisory whatever the precision turns out to be.
//! - **No contraction.** An error, because the expansion is mechanical and
//!   total, which is the bar [the check layer](../../../../docs/spec/check-layer.md#fixability)
//!   sets. A patch rides along for the endings whose expansion is one word.
//!   [`EXPANSIONS`] is that table, and the paragraph below says which endings
//!   are not in it.
//! - **No semicolon in running prose**, ASD-STE100 writing rule 8.1. Advisory,
//!   on the same bar: the remediation is to decide which clause carries the
//!   sentence, and no rewrite of that kind is mechanical. Running prose is a
//!   paragraph or a list item, and never a heading or a table cell, where a
//!   semicolon separates items rather than joins clauses.
//! - **The spelling variant the tag declares.** An error on the same terms. The
//!   tag is data and the word list is not, which is the same split as the voice
//!   patterns and is recorded in [the register of open obligations](../../../../docs/spec/open-obligations.md) as one gap rather than two.
//!
//! # Not every contraction has one expansion, and the split is per finding
//!
//! `doesn't` is `does not` and nothing else. `it's` is `it is` or `it has`, and
//! `he'd` is `he had` or `he would`. Only a reader of the sentence decides
//! those, so they fail the mechanical-and-total bar that the two above meet.
//!
//! [The check layer](../../../../docs/spec/check-layer.md#fixability) puts the bar on
//! the **fix** rather than on the rule, and [`crate::Finding`] carries the patch
//! per finding, so the split needs no second rule and no second severity. A
//! contraction in [`EXPANSIONS`] carries a patch. One outside it carries the
//! same error with remediation prose, and a person writes it out.
//!
//! # A regime exempts one check by name
//!
//! `exempt` on the regime lists the checks that it does not run, and [`Check`]
//! holds the four names (#2794, HW-DR-0201). [`runs`] is the one place that
//! decides which of the four a regime runs, so the scaffolder that reports what
//! a document answers to reads the answer this rule acts on.
//!
//! # This rule does not retire `tools/ste-lint.py`, and the PR that added it
//! says what still keeps the Python alive
//!
//! The memory note is that the lint hooks are interim scaffolding to be retired
//! into this layer rather than grown. This is the first cut of that retirement
//! and not the end of it.

use crate::finding::{Finding, Severity};
use crate::instance::Outcome;
use crate::patch::WordBound;
use crate::scope::{DocumentCheck, DocumentView, OutsideCheck};
use crate::shape::{LanguageRegime, Shape};
use headwater_doc::body::BlockKind;

pub const RULE: &str = "language.controlled.not_met";

/// The sentence length ASD-STE100 rule 6.3 allows in descriptive text.
const MAX_WORDS: usize = 25;

/// The controlled language and profile pairs this engine has rules for.
///
/// Two spellings of one thing: [the taxonomy model](../../../../docs/spec/taxonomy-model.md) writes the profile into `controlled`,
/// and this repository's overlay separates the two. Both name the house
/// profile, and neither is more correct than the other while the meta-schema
/// leaves the position a gap.
const HOUSE: [(&str, Option<&str>); 2] = [("ASD-STE100", Some("house")), ("ste-house", None)];

/// The words whose American spelling this corpus writes, by their British one.
///
/// The built-in table, read under an `en-US` tag alone. A regime adds words
/// through its `spellings` member, which [`spelling`] reads first (#1471).
/// A closed table of exact words rather than a suffix rule, because a suffix
/// rule reports `enterprise` and `precise`, and
/// [Q5](../../../../docs/spec/decisions.md#q5--voice-checking-depth) measured
/// that a lexicon of exact strings is the highest-precision shape a lexical
/// rule takes.
const SPELLINGS: [(&str, &str); 24] = [
    ("organisation", "organization"),
    ("organisations", "organizations"),
    ("organise", "organize"),
    ("organised", "organized"),
    ("organises", "organizes"),
    ("organising", "organizing"),
    ("artefact", "artifact"),
    ("artefacts", "artifacts"),
    ("behaviour", "behavior"),
    ("behaviours", "behaviors"),
    ("behavioural", "behavioral"),
    ("customise", "customize"),
    ("customised", "customized"),
    ("customises", "customizes"),
    ("customising", "customizing"),
    ("customisation", "customization"),
    ("judgement", "judgment"),
    ("judgements", "judgments"),
    ("licence", "license"),
    ("licences", "licenses"),
    ("licenced", "licensed"),
    ("catalogue", "catalog"),
    ("catalogues", "catalogs"),
    ("catalogued", "cataloged"),
];

/// The words whose `'s` this check reports as a contraction, in lower case. It
/// passes over every other `'s`. [`crate::patch::inside_an_apostrophe_word`]
/// reads this list too, with a few words that have no possessive either.
pub(crate) const S_CONTRACTIONS: [&str; 11] = [
    "it", "that", "there", "here", "what", "who", "let", "he", "she", "which", "this",
];

/// The contractions whose expansion is one outcome, in lower case.
///
/// A closed table for the reason [`SPELLINGS`] is one, and short for a second
/// reason: an entry here is a promise that no reader of the sentence has to
/// choose. `'d` and `'s` are absent because that promise is false for both.
/// `'ll` is present, because the alternative is `shall`, which no document of
/// this corpus writes and which ASD-STE100 does not admit.
const EXPANSIONS: [(&str, &str); 22] = [
    ("doesn't", "does not"),
    ("don't", "do not"),
    ("didn't", "did not"),
    ("isn't", "is not"),
    ("aren't", "are not"),
    ("wasn't", "was not"),
    ("weren't", "were not"),
    ("hasn't", "has not"),
    ("haven't", "have not"),
    ("hadn't", "had not"),
    ("won't", "will not"),
    ("can't", "cannot"),
    ("couldn't", "could not"),
    ("shouldn't", "should not"),
    ("wouldn't", "would not"),
    ("mustn't", "must not"),
    ("i'm", "I am"),
    ("i've", "I have"),
    ("we've", "we have"),
    ("they've", "they have"),
    ("we're", "we are"),
    ("they're", "they are"),
];

/// The expansion of a contraction, with the case the author wrote carried over.
///
/// The apostrophe may be the typewriter one or the typographic one, and a table
/// with both spellings of every entry would be two tables that could disagree.
fn expansion(word: &str) -> Option<String> {
    let key = word.replace('\u{2019}', "'").to_lowercase();
    let (_, expanded) = EXPANSIONS.iter().find(|(from, _)| *from == key)?;
    Some(crate::patch::matching_case(word, expanded))
}

/// Whether this rule's mechanical checks apply to a controlled language and
/// profile pair, the same predicate [`Language::over`] uses to decide which
/// regimes it binds. A caller outside this rule, such as a scaffolder
/// reporting what a document's prose answers to, reads this rather than
/// keeping a second copy of the pairs this engine knows.
pub fn known(controlled: &str, profile: Option<&str>) -> bool {
    HOUSE.iter().any(|(language, house_profile)| {
        language.eq_ignore_ascii_case(controlled) && *house_profile == profile
    })
}

/// One check of the controlled language, which a regime can exempt by name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Check {
    SentenceLength,
    Semicolon,
    Contraction,
    Spelling,
}

impl Check {
    /// Every check, in the order a report names them.
    const ALL: [Check; 4] = [
        Check::SentenceLength,
        Check::Semicolon,
        Check::Contraction,
        Check::Spelling,
    ];

    /// The name a regime writes under `exempt`, as the meta-schema closes it.
    fn name(self) -> &'static str {
        match self {
            Check::SentenceLength => "sentence_length",
            Check::Semicolon => "semicolon",
            Check::Contraction => "contraction",
            Check::Spelling => "spelling",
        }
    }

    /// What the check reads, as a report names it to a person.
    pub fn reads(self) -> &'static str {
        match self {
            Check::SentenceLength => "sentence length",
            Check::Semicolon => "a semicolon in running prose",
            Check::Contraction => "a contraction",
            Check::Spelling => "a British spelling",
        }
    }
}

/// The checks that run over prose under `regime`: every one it does not
/// exempt, where the engine knows the pair it declares. The spelling check
/// also needs a table to read, which is the built-in one under `en-US` or the
/// words the regime declares.
pub fn runs(regime: &LanguageRegime) -> Vec<Check> {
    let controlled = regime.controlled.as_deref().unwrap_or("none");
    if !known(controlled, regime.profile.as_deref()) {
        return Vec::new();
    }
    Check::ALL
        .into_iter()
        .filter(|check| !regime.exempt.iter().any(|name| name == check.name()))
        .filter(|check| {
            *check != Check::Spelling || is_american(&regime.tag) || !regime.spellings.is_empty()
        })
        .collect()
}

/// Whether a tag admits the built-in spelling table.
fn is_american(tag: &str) -> bool {
    tag.eq_ignore_ascii_case("en-US")
}

/// The check, generated from the language regimes and the kinds that bind them.
pub struct Language {
    bound: Vec<Bound>,
    /// One binding per regime that lists paths outside the corpus root, with
    /// an empty `kind`. See [`crate::scope::over_outside_root`].
    outside: Vec<Bound>,
    /// The facet in the `scent` role, resolved once from the shape. See
    /// [`crate::frontmatter`] for why the population is a role rather than a
    /// name, and `None` for a corpus that declares no such facet.
    scent: Option<String>,
}

struct Bound {
    kind: String,
    regime: String,
    /// The sections that the kind can require. A heading that names one is the
    /// text of the contract, so this rule does not read it. Empty for a path
    /// outside the corpus root, which has no kind.
    sections: Vec<String>,
    /// The profile this engine matched, and nothing for a pair it does not
    /// know. See the module comment.
    profile: Option<Profile>,
    /// How the regime spelled the language it declares, for the skip reason.
    declared: String,
    /// The BCP 47 tag, which decides whether the built-in spelling table
    /// applies.
    tag: String,
    /// The spellings the regime declares, each key lowercased. The rule reads
    /// them under any tag, because the author stated each one and nothing has
    /// to be inferred from the tag (#1471).
    spellings: Vec<(String, String)>,
    /// The checks this regime runs. See [`runs`].
    runs: Vec<Check>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Profile {
    House,
}

impl Language {
    /// The generation step, in full.
    ///
    /// A kind binds the regime it names, and a regime that lists paths
    /// outside the corpus root binds those too, on the same terms
    /// (HW-DR-0084 clause 4). The second list is keyed on the regime, so an
    /// outside path never reaches a binding through a kind.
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
        Language {
            bound,
            outside,
            scent: crate::frontmatter::scent_facet(shape),
        }
    }

    fn bound_to(&self, kind: &str) -> Option<&Bound> {
        self.bound.iter().find(|bound| bound.kind == kind)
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

/// One binding of the rule to a regime, and nothing for a regime that holds
/// prose to nothing.
fn bind(kind: &str, regime: &LanguageRegime, sections: Vec<String>) -> Option<Bound> {
    let controlled = regime.controlled.as_deref().unwrap_or("none");
    // `none` is a regime that holds prose to nothing, and a document under one
    // owes this rule no instance.
    if controlled.eq_ignore_ascii_case("none") {
        return None;
    }
    let profile = known(controlled, regime.profile.as_deref()).then_some(Profile::House);
    Some(Bound {
        kind: kind.to_string(),
        regime: regime.name.clone(),
        sections,
        profile,
        declared: match &regime.profile {
            Some(profile) => format!("{controlled}, profile {profile}"),
            None => controlled.to_string(),
        },
        tag: regime.tag.clone(),
        spellings: regime.spellings.clone(),
        runs: runs(regime),
    })
}

impl OutsideCheck for Language {
    fn binds_regime(&self, regime: &str) -> bool {
        self.outside.iter().any(|bound| bound.regime == regime)
    }
}

impl DocumentCheck for Language {
    const RULE: &'static str = self::RULE;
    /// Edition two widens the population. Edition one read the body alone, and
    /// the facet in the `scent` role is prose that a reader meets before any of
    /// it. A widened rule at an unchanged version serves the old verdict out of
    /// a warm cache, so the whole change reads as working while it does nothing.
    ///
    /// The message a rule writes is part of its output, so an edit to one is an
    /// edition too. A loop that changes the wording and does not raise this
    /// serves its own earlier text out of `.headwater/cache/`, and the run says
    /// `0 evaluated` rather than anything that reads as stale. Raise it once per
    /// landed change rather than once per edit, and clear the cache in between.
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
    /// before it. This rule counts words per sentence, so a merged pair reported one sentence past the limit that is two sentences inside it. No pattern here moved, and the document, the lock and
    /// the rule are all unchanged, so a warm cache from the previous engine
    /// would serve the merged verdict and the fix would read as working while
    /// it did nothing.
    ///
    /// **Edition five, on 2026-09-27 ([#1228](https://github.com/headwater-ai/headwater/issues/1228)).**
    /// The splitter in `headwater-doc` now holds `U.S.C.` as an abbreviation,
    /// so `12 U.S.C. 101.` stays one sentence. It also retires the miss of
    /// [#1218](https://github.com/headwater-ai/headwater/issues/1218), which
    /// added `U.S.`, `U.K.`, `a.m.`, `p.m.` and `Ph.D.` and raised no edition.
    /// This rule counts words per sentence, so a citation split in three reported three short sentences where there is one. The document, the lock and the rule are all unchanged, so a warm
    /// cache from the previous engine would serve the split verdict. The
    /// `Sentence boundaries` paragraph of `fixtures/check/spec/07-prose-defects.md`
    /// holds each dotted entry, so `tests/editions.rs` fails the next
    /// splitter change that moves one of them and leaves this number alone.
    ///
    /// **Edition six, on 2026-09-28 ([#1262](https://github.com/headwater-ai/headwater/issues/1262)).**
    /// An abbreviation in the splitter in `headwater-doc` now matches prose letters only.
    /// Before, the last letters of a code span such as `--no` or `etc` and the period after it read as `no.` or `etc.`, and the sentence after it merged into it.
    /// This rule counts words per sentence, so the merged pair reported one sentence past the limit that is two sentences inside it. The document, the lock and the rule are all unchanged, so a warm
    /// cache from the previous engine would serve the merged verdict. The
    /// `Sentence boundaries` paragraph of `fixtures/check/spec/07-prose-defects.md`
    /// ends a sentence on the code spans `no` and `--no`. The pair after `no` is past the length limit only while merged, and the sentence after `--no` writes a retired term and a future, so `tests/editions.rs` holds this change for all three rules.
    ///
    /// **Edition seven, on 2026-12-18 ([#2441](https://github.com/headwater-ai/headwater/issues/2441)).**
    /// The body scan in `headwater-doc` now skips one byte order mark at byte 0 of a file with no front matter.
    /// Before, the block on line 1 of such a file read as a paragraph, and a closing fence there opened a code block that ran to the end of the file, so this rule read code as prose and prose as code.
    /// Only a path outside the corpus root that a language regime lists reaches this rule with no front matter. The file, the lock and the rule are all unchanged, so a warm cache from the previous engine would serve the old verdict.
    /// No recorded corpus of `tests/editions.rs` holds such a file, so this number alone holds the change (HW-OBL-0074).
    ///
    /// **Edition eight, on 2026-12-26 ([#2794](https://github.com/headwater-ai/headwater/issues/2794)).**
    /// A regime that lists a check under `exempt` gets no finding of that check.
    /// An engine before this one ignores the member, so its cache holds the findings of an exempt check under the same lock and the same document.
    /// No recorded corpus of `tests/editions.rs` exempts a check, so this number alone holds the change (HW-OBL-0074).
    ///
    /// **Edition nine, on 2026-12-28 ([#2843](https://github.com/headwater-ai/headwater/issues/2843)).**
    /// The heading of a section that the kind can require is the text of the contract, and this rule passes over it (HW-DR-0206).
    /// Before, an author had no text that satisfied both this rule and `section.required.missing`, and `check --fix` broke the contract. The document, the lock and the declared rule are all unchanged, so a warm cache from the previous engine would serve the old finding.
    /// No recorded corpus of `tests/editions.rs` holds such a heading, so this number alone holds the change (HW-OBL-0074).
    ///
    /// **Edition ten, on 2026-12-29 ([#2861](https://github.com/headwater-ai/headwater/issues/2861)).**
    /// The check of contractions and the check of spelling each pass over a web or mail address and no longer read its letters as words (`Sentence::prose`).
    /// The document, the lock and the declared rule are all unchanged, so a warm cache from the previous engine would serve the finding on the address.
    /// No recorded corpus of `tests/editions.rs` holds an address, so this number alone holds the change (HW-OBL-0074).
    ///
    /// **Edition eleven, on 2026-12-29 ([#2817](https://github.com/headwater-ai/headwater/issues/2817)).**
    /// The body scan reads a footnote as text, so this rule reads the words of a note that it did not see before.
    /// The document, the lock and the rule are all unchanged, so a warm cache from the previous engine would serve the old verdict.
    /// No recorded corpus of `tests/editions.rs` holds a footnote, so this number alone holds the change (HW-OBL-0074).
    ///
    /// **Edition twelve, on 2026-12-30 ([#2891](https://github.com/headwater-ai/headwater/issues/2891)).**
    /// The check of contractions and the check of spelling each pass over a file path, as they pass over an address (`Sentence::prose`).
    /// The document, the lock and the declared rule are all unchanged, so a warm cache from the previous engine would serve the finding on the path.
    /// No recorded corpus of `tests/editions.rs` holds a word of either check in a path, so this number alone holds the change (HW-OBL-0074).
    ///
    /// **Edition thirteen, on 2026-12-31 ([#2899](https://github.com/headwater-ai/headwater/issues/2899)).**
    /// The patch of a contraction and of a spelling goes to the word that the finding names, and no longer to the same letters inside a longer word that this rule passes over (`patch::WordBound`).
    /// No finding changes, but a cache record holds the patch. The document, the lock and the declared rule are all unchanged, so a warm cache from the previous engine would serve the old patch and `check --fix` would write it.
    /// No recorded corpus of `tests/editions.rs` holds such a longer word, so this number alone holds the change (HW-OBL-0074).
    ///
    /// **Edition fourteen, on 2026-12-31 ([#2913](https://github.com/headwater-ai/headwater/issues/2913)).**
    /// The patch of a spelling corrects the word of a possessive, such as `behaviour's`. A remediation says "by hand" where a named replacement has no patch. No patch goes into the text of a link that is also its label.
    /// No finding changes, but a cache record holds the text and the patch. The document, the lock and the declared rule are all unchanged, so a warm cache from the previous engine would serve the old ones.
    /// No recorded corpus of `tests/editions.rs` holds such a word, so this number alone holds the change (HW-OBL-0074).
    ///
    /// Raise the rule version when a rule's behavior changes.
    const VERSION: u32 = 14;
    const NEEDS_BODY: bool = true;

    fn instantiates(&self, kind: &str) -> bool {
        self.bound_to(kind).is_some()
    }

    fn evaluate(&self, view: &DocumentView<'_>) -> Outcome {
        let Some(bound) = self.bound_for(view) else {
            return Outcome::Passed;
        };
        if bound.profile.is_none() {
            return Outcome::Skipped(format!(
                "`{}` declares {}, and this engine has no rules for it",
                bound.regime, bound.declared
            ));
        }
        let body = view.body();
        // The front matter, read through the role and not the name. A corpus
        // that declares no facet in the `scent` role reads the body alone.
        let scent = self
            .scent
            .as_deref()
            .and_then(|facet| crate::frontmatter::Scent::of(view, facet));

        let american = is_american(&bound.tag);
        let runs = |check| bound.runs.contains(&check);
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
            // Where the finding points and what it calls the text. A sentence
            // of a body anchors at itself; a sentence of front matter anchors
            // at the start of the value the author wrote, for the reason
            // [`crate::frontmatter`] states.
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
            // The length rule counts a sentence rather than quoting one, so it
            // names the thing counted. `this one` reads back to the sentence
            // limit in the clause before it.
            let counted = match in_body {
                Some(_) => "this one",
                None => subject.as_str(),
            };
            let at = |severity, message: String, remediation: String| Finding {
                rule: self::RULE,
                severity,
                obligation: None,
                path: view.path().to_string(),
                line,
                column,
                message,
                remediation,
                patch: None,
            };
            // A substitution this rule can place. The two rules below that name
            // a replacement reach it, and the two that ask for a rewrite do
            // not: a sentence past the word limit and a semicolon both have a
            // rewrite for a remediation, and the assurance model (docs/spec/assurance-model.md) keeps that category
            // advisory whatever a lexicon could do to it.
            //
            // A sentence of front matter reaches none of them. The patch shape
            // replaces a byte range of a body under a read-back over two parses
            // of a body, and HW-OBL-0103 records that nothing edits a mapping.
            let substitute = |word: &str, replacement: &str, bound: WordBound| {
                in_body.and_then(|body| {
                    crate::patch::substitution(
                        view.path(),
                        body,
                        &sentence,
                        word,
                        replacement,
                        bound,
                    )
                })
            };

            if runs(Check::SentenceLength)
                && sentence.words > MAX_WORDS
                && !is_a_citation_line(&sentence.text)
            {
                findings.push(at(
                    Severity::Warn,
                    format!(
                        "`{}` holds prose to {MAX_WORDS} words a sentence, and {counted} has {}",
                        bound.regime, sentence.words
                    ),
                    "split the sentence, or move a clause into its own sentence".to_string(),
                ));
            }
            if runs(Check::Semicolon)
                && runs_on(&sentence.authored)
                && is_running_prose(sentence.kind)
            {
                findings.push(at(
                    Severity::Warn,
                    format!(
                        "`{}` admits no semicolon in running prose, and {subject} writes one",
                        bound.regime
                    ),
                    "split the sentence in two, and let each half state one thing".to_string(),
                ));
            }
            if let Some(word) = runs(Check::Contraction)
                .then(|| contraction(&sentence.prose))
                .flatten()
            {
                // The expansion where the table holds one, and the prose where
                // it does not. See the module comment: `it's` and `he'd` are
                // the two endings a reader of the sentence has to settle.
                let expanded = expansion(&word);
                let patch = expanded
                    .as_deref()
                    .and_then(|expanded| substitute(&word, expanded, WordBound::Token));
                let mut finding = at(
                    Severity::Error,
                    format!(
                        "`{}` admits no contraction, and {subject} writes `{word}`",
                        bound.regime
                    ),
                    match (&expanded, in_body) {
                        (Some(expanded), _) => crate::patch::named_remediation(
                            expanded,
                            in_body.is_some(),
                            patch.as_ref(),
                        ),
                        (None, Some(_)) => format!("write `{word}` out in full"),
                        (None, None) => format!(
                            "write `{word}` out in full{}",
                            crate::patch::BY_HAND_IN_FRONT_MATTER
                        ),
                    },
                );
                finding.patch = patch;
                findings.push(finding);
            }
            if runs(Check::Spelling) {
                if let Some((british, american)) =
                    spelling(&sentence.prose, &bound.spellings, american)
                {
                    // The table holds `behavior` and an author may have written
                    // `Behaviour` at the head of a sentence.
                    let american = crate::patch::matching_case(&british, &american);
                    let patch = substitute(&british, &american, WordBound::Word);
                    let mut finding = at(
                        Severity::Error,
                        format!(
                            "`{}` declares the tag `{}`, and {subject} writes `{british}`",
                            bound.regime, bound.tag
                        ),
                        crate::patch::named_remediation(
                            &american,
                            in_body.is_some(),
                            patch.as_ref(),
                        ),
                    );
                    finding.patch = patch;
                    findings.push(finding);
                }
            }
        }
        findings.sort_by_key(|finding| (finding.line, finding.column));
        Outcome::failed(findings)
    }
}

/// Whether a run of text is a list of citations rather than a sentence.
///
/// The rule and its reason are `tools/ste-lint.py`'s, moved here unchanged: the
/// sentence limit is about how much a reader holds at once while following an
/// argument, and a bibliography line asks nothing of the sort. It is read one
/// entry at a time, and splitting it would only make it longer.
///
/// Two separators rather than one, so that a sentence with a single mid-dot in
/// it is still a sentence.
fn is_a_citation_line(text: &str) -> bool {
    text.matches(" · ").count() >= 2
}

/// Whether a block holds running prose, as opposed to a label.
///
/// A heading and a table cell are lists of terms with punctuation between them,
/// and a semicolon there separates items rather than joins two clauses. The
/// rule and its reason are `tools/ste-lint.py`'s, moved here unchanged.
fn is_running_prose(kind: BlockKind) -> bool {
    matches!(kind, BlockKind::Paragraph | BlockKind::Item)
}

/// Whether a sentence writes a semicolon outside a parenthesis.
///
/// A semicolon inside a parenthesis separates the items of an aside, and a
/// citation is the case this corpus writes: `(Smith, 2004; Jones, 2007)` is one
/// parenthetical rather than a run-on sentence.
fn runs_on(text: &str) -> bool {
    let mut depth = 0usize;
    for c in text.chars() {
        match c {
            '(' => depth += 1,
            ')' => depth = depth.saturating_sub(1),
            ';' if depth == 0 => return true,
            _ => {}
        }
    }
    false
}

/// The first contraction of a sentence, if any.
///
/// A contraction is an apostrophe between letters where the letters after it
/// are one of a closed set of endings, or an `n't`. A possessive `'s` is not
/// one, and separating the two is the whole of the rule: this corpus writes
/// `Headwater's` on almost every page.
fn contraction(text: &str) -> Option<String> {
    let words = text.split(|c: char| c.is_whitespace());
    for word in words {
        let cleaned: String = word
            .chars()
            .filter(|c| c.is_alphanumeric() || *c == '\'' || *c == '\u{2019}')
            .collect();
        let lower = cleaned.to_lowercase();
        let Some(at) = lower.find(['\'', '\u{2019}']) else {
            continue;
        };
        let (head, tail) = lower.split_at(at);
        let tail: String = tail.chars().skip(1).collect();
        if head.is_empty() || tail.is_empty() {
            continue;
        }
        // `n't` is a contraction whatever the verb in front of it is.
        if head.ends_with('n') && tail == "t" {
            return Some(cleaned);
        }
        if ["re", "ve", "ll", "d", "m"].contains(&tail.as_str()) {
            return Some(cleaned);
        }
        // `it's`, `that's` and their kin are contractions; every other `'s` is
        // a possessive.
        if tail == "s" && S_CONTRACTIONS.contains(&head) {
            return Some(cleaned);
        }
    }
    None
}

/// The first British spelling of a sentence, with the American one beside it.
///
/// `declared` is the regime's own table, keyed in lower case, and it is read
/// first, so a declared entry for a built-in word wins. `built_in` says
/// whether the tag admits the built-in table, which is `en-US` alone.
fn spelling(text: &str, declared: &[(String, String)], built_in: bool) -> Option<(String, String)> {
    for word in text.split(|c: char| !c.is_alphanumeric()) {
        let lower = word.to_lowercase();
        if let Some((_, american)) = declared.iter().find(|(british, _)| *british == lower) {
            return Some((word.to_string(), american.clone()));
        }
        if !built_in {
            continue;
        }
        if let Some((_, american)) = SPELLINGS
            .iter()
            .find(|(british, _)| *british == lower.as_str())
        {
            return Some((word.to_string(), (*american).to_string()));
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The checks that run under a regime with `members`, as a report names
    /// them.
    fn reads(members: &str) -> Vec<&'static str> {
        let source = format!("regimes:\n  language:\n    house: {{{members}}}\n");
        let loaded = headwater_yaml::load(&source).expect("the source loads");
        let root = loaded.value.as_map().expect("a mapping").clone();
        let shape = Shape::read(&root).expect("the shape reads");
        runs(&shape.language[0])
            .into_iter()
            .map(Check::reads)
            .collect()
    }

    /// Each name exempts its own check, and the set the scaffolder prints is
    /// the set that [`Language`] runs, because both read [`runs`].
    #[test]
    fn a_regime_runs_every_check_it_does_not_exempt() {
        const LENGTH: &str = "sentence length";
        const SEMICOLON: &str = "a semicolon in running prose";
        const CONTRACTION: &str = "a contraction";
        const SPELLING: &str = "a British spelling";
        let house = |more: &str| reads(&format!("tag: en-US, controlled: ste-house{more}"));
        assert_eq!(house(""), [LENGTH, SEMICOLON, CONTRACTION, SPELLING]);
        assert_eq!(
            house(", exempt: [sentence_length]"),
            [SEMICOLON, CONTRACTION, SPELLING]
        );
        assert_eq!(
            house(", exempt: [semicolon]"),
            [LENGTH, CONTRACTION, SPELLING]
        );
        assert_eq!(
            house(", exempt: [contraction]"),
            [LENGTH, SEMICOLON, SPELLING]
        );
        assert_eq!(
            house(", exempt: [spelling]"),
            [LENGTH, SEMICOLON, CONTRACTION]
        );
    }

    /// The spelling check runs only where it has a table to read, and a pair
    /// the engine does not know runs nothing.
    #[test]
    fn a_regime_runs_the_spelling_check_only_where_it_has_a_table() {
        let british = "tag: en-GB, controlled: ste-house";
        assert_eq!(reads(british).len(), 3);
        assert_eq!(
            reads(&format!("{british}, spellings: {{merge: join}}")).len(),
            4
        );
        assert_eq!(
            reads("tag: en-US, controlled: ste-strict"),
            Vec::<&str>::new()
        );
    }

    /// The distinction the rule exists to make. This corpus writes a possessive
    /// on nearly every page, and a rule that read one as a contraction would
    /// report the whole specification.
    #[test]
    fn a_possessive_is_not_a_contraction() {
        assert_eq!(
            contraction("Headwater's own corpus and the engine's lock"),
            None
        );
        assert_eq!(contraction("the adopter's overlay"), None);
        assert_eq!(contraction("it does not hold"), None);
    }

    #[test]
    fn a_contraction_is_found_whatever_its_ending() {
        assert_eq!(contraction("it doesn't hold").as_deref(), Some("doesn't"));
        assert_eq!(contraction("they're here").as_deref(), Some("they're"));
        assert_eq!(contraction("it's here").as_deref(), Some("it's"));
        assert_eq!(contraction("we'll read it").as_deref(), Some("we'll"));
    }

    #[test]
    fn a_semicolon_inside_a_parenthesis_is_not_a_run_on() {
        assert!(runs_on(
            "The resolver reads one profile; the rest are the adopter's"
        ));
        assert!(!runs_on(
            "The two sources agree (Smith, 2004; Jones, 2007) on the shape"
        ));
        assert!(!runs_on("No semicolon at all"));
    }

    #[test]
    fn a_semicolon_is_a_run_on_only_in_running_prose() {
        assert!(is_running_prose(BlockKind::Paragraph));
        assert!(is_running_prose(BlockKind::Item));
        assert!(!is_running_prose(BlockKind::Heading(2)));
        assert!(!is_running_prose(BlockKind::TableCell));
    }

    #[test]
    fn a_british_spelling_is_found_with_its_american_form() {
        assert_eq!(
            spelling("the behaviour of a check", &[], true),
            Some(("behaviour".to_string(), "behavior".to_string()))
        );
        assert_eq!(spelling("the behavior of a check", &[], true), None);
        // A suffix rule would report both of these, and the table does not.
        assert_eq!(spelling("an enterprise that is precise", &[], true), None);
        // The built-in table belongs to `en-US`, and another tag reads none.
        assert_eq!(spelling("the behaviour of a check", &[], false), None);
    }

    #[test]
    fn a_declared_spelling_is_read_first_and_under_any_tag() {
        let declared = [
            ("colour".to_string(), "color".to_string()),
            ("behaviour".to_string(), "conduct".to_string()),
        ];
        // A declared word reports under a tag that admits no built-in table.
        assert_eq!(
            spelling("the Colour of a page", &declared, false),
            Some(("Colour".to_string(), "color".to_string()))
        );
        // A declared entry for a built-in word wins over the built-in one.
        assert_eq!(
            spelling("the behaviour of a check", &declared, true),
            Some(("behaviour".to_string(), "conduct".to_string()))
        );
        // The first British word of the sentence reports, from either table.
        assert_eq!(
            spelling("a catalogue in colour", &declared, true),
            Some(("catalogue".to_string(), "catalog".to_string()))
        );
        // The declaration adds to the built-in table and replaces none of it.
        assert_eq!(
            spelling("a catalogue", &declared, true),
            Some(("catalogue".to_string(), "catalog".to_string()))
        );
    }
}
