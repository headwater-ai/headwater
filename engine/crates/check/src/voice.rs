// SPDX-License-Identifier: Apache-2.0
//! A Document-origin check: the constructions a voice regime forbids.
//!
//! [The check layer](../../../../docs/spec/check-layer.md#the-five-origins-of-a-check)
//! puts voice first among the Document-origin examples and says what separates
//! that origin from the two generated ones: "Document checks are the ones that
//! no graph standard can reach, because the body is not in the graph."
//!
//! # What is data here, and what is not
//!
//! The regime is data. Which kinds answer to it is data, and so is the list of
//! categories it forbids: this file names no kind and no category, and a
//! taxonomy that forbids one more produces one more finding with no code.
//!
//! The **patterns** are not data, and the meta-schema says why. `voice_regime`
//! carries one member, `forbid: {seq: {scalar: string}}`, with a comment
//! marking it a gap: "[authoring and lifecycle](../../../../docs/spec/authoring-and-lifecycle.md) names the forbidden constructions in prose and no
//! value set states them." So the names are an open set in the language and a
//! closed set in this engine, and the two disagree by construction.
//!
//! A category outside this engine's set is therefore not ignored. Each document
//! of the kind gets an instance that **skips with a reason that names each such
//! category**, which is the same posture [`crate::participation`] takes toward
//! a window it cannot read. Where the regime also forbids a category this
//! engine reads, that skip stands beside the instance that reports on it
//! ([`DocumentCheck::unread`], #2666). Where it forbids none, the skip is the
//! one instance of the document. An engine released before #2666 wrote the skip
//! in the second case alone.
//!
//! # One category is a shape and no list
//!
//! `agent_passive` is a passive verb in a sentence that names who does the
//! action (#2632). No list of phrases states it, so its entry in
//! [`CATEGORIES`] holds a reader in place of a pattern set, and
//! [`Voice::pattern_sets`] leaves it out: a set is a list of entries, and a
//! shape has none to count. The reader does not report a passive with no
//! `by`, which is the reference idiom of a contract page. The lists it reads
//! are written by hand for this engine, from the sentences of this
//! repository, and none of them is taken from another project.
//!
//! # The patterns read author-owned sentences and nothing else
//!
//! [Authoring and lifecycle](../../../../docs/spec/authoring-and-lifecycle.md#what-a-lexical-rule-gets-wrong-and-where-posture-comes-from)
//! rules that "a quotation, a code span, a citation line, and a generated block
//! are outside every voice rule by construction. This is not an exemption that
//! a rule declares." Nothing below declares one:
//! [`headwater_doc::Sentence::authored`] is the text the parser says this
//! author wrote as prose, and it is the only string these patterns see.
//!
//! # Severity, and why no fix is offered
//!
//! Advisory, permanently, and the reason is fixability rather than precision.
//! [Authoring and lifecycle](../../../../docs/spec/authoring-and-lifecycle.md#voice) states it
//! after Q5 measured the alternative: "a category may become blocking only when
//! its remediation is mechanical and total ... A category whose remediation is
//! a rewrite stays advisory permanently, whatever its false-positive rate turns
//! out to be." Every category here is a rewrite. [Authoring and lifecycle](../../../../docs/spec/authoring-and-lifecycle.md) names phased-rollout
//! language as the most likely candidate for a mechanical fix, and adds that
//! nobody has built one. That is still true.
//!
//! # This rule is half of Q5's instrument
//!
//! [Q5](../../../../docs/spec/decisions.md#q5--voice-checking-depth) closed on
//! a measurement of three ASD-STE100 structural rules, used as proxies, and
//! [the register of open obligations](../../../../docs/spec/open-obligations.md) records what stayed
//! unmeasured: nobody has measured `future_intent`, `change_narration` or
//! `phased_rollout`, "because no implementation of them exists". This file is
//! that implementation. The other half is a human campaign, and no code
//! discharges it: an adjudicated sample of at least 50 findings per category,
//! under the two labels [the assurance model](../../../../docs/spec/assurance-model.md) declares.
//!
//! # Two of the three phrase categories stand at saturation, and one reports a false positive
//!
//! Read on `0ee88a2d` on 2026-09-27, over the body and the `summary` facet of
//! each document, which is the population edition four reads. The count is a
//! word-boundary search for every pattern, with front matter, code blocks and
//! code spans taken out. **`future_intent` occurs on 2 of its 14 patterns over
//! the 378 documents whose kind binds `declarative`, and `phased_rollout` on 0
//! of its 13 over the 382 that bind `declarative` or `prospective`.** The two
//! denominators are the kind-to-regime binding of `.headwater/taxonomy.lock`
//! applied to the 421 documents of `.headwater/export.json`, of which 39 bind
//! `narrative`. `change_narration` occurs on 5 of its 23 patterns over the
//! same 382.
//!
//! Of the two `future_intent` patterns, `will be` occurs twice, and both
//! occurrences sit inside a quotation in one doctrine page, so
//! `Sentence::authored` never gives them to the rule. The other is
//! `will eventually`, the one finding the category reports, and it is false:
//! `the_rulings_of_2026_09_27_still_match` holds the sentence and names its
//! mode. So neither category reports a fault that the corpus holds. Both sets
//! still stand where edition one of `change_narration` stood, and no run
//! separates the two readings:
//! [HW-OBL-0168](../../../../docs/obligations/0168-a-saturated-pattern-set-and-a-clean-corpus-are-the-same-zero-and-no-report-separates-them.md)
//! holds the coverage line that would, and it is open.

use crate::finding::{Finding, Severity};
use crate::instance::Outcome;
use crate::scope::{DocumentCheck, DocumentView};
use crate::shape::Shape;
use headwater_doc::Sentence;

pub const RULE: &str = "voice.forbidden_construction";

/// One forbidden category, and how it reads in prose.
struct Category {
    /// The name a regime writes.
    name: &'static str,
    /// What a reader is asked to write instead. One sentence, because it is
    /// the whole of the remediation a rewrite can be told in advance.
    instead: &'static str,
    /// The curated pattern set. Each entry is a lower-case substring of an
    /// author-owned sentence, matched on word boundaries. Empty for a category
    /// that reads a shape.
    patterns: &'static [&'static str],
    /// The reader of a category that is a shape of a sentence and no list of
    /// phrases. It takes the author-owned text of one sentence, in the case
    /// the author wrote, and returns the words that made the shape. A
    /// category with a reader has no entries to count, so
    /// [`Voice::pattern_sets`] leaves it out.
    shape: Option<fn(&str) -> Option<String>>,
}

/// The categories this engine knows, and the only ones it can report on.
///
/// The set is closed here and open in the language. See the module comment for
/// why the two differ and what an instance does when it meets the difference.
///
/// Each pattern set is curated rather than derived, which is
/// [Q5](../../../../docs/spec/decisions.md#q5--voice-checking-depth)'s own
/// ruling: "the curated pattern set, the per-category posture and the reasoned
/// escape hatch all stand". The sets are small on purpose. Q5 measured where a
/// lexical checker's errors come from, and the lexicon produced approximately
/// none of them, so a set that stays inside what the words plainly mean keeps
/// that property.
const CATEGORIES: [Category; 4] = [
    Category {
        name: "future_intent",
        instead:
            "state what the system does now, or move the sentence to a document whose kind narrates",
        patterns: &[
            "will be",
            "will become",
            "will then",
            "will eventually",
            "will later",
            "is planned",
            "are planned",
            "we plan to",
            "in the future",
            "at a later date",
            "to be added",
            "to be decided",
            "coming soon",
            "for a future release",
        ],
        shape: None,
    },
    Category {
        name: "change_narration",
        instead: "state the position that holds, and leave the change to the decision that made it",
        // Two tiers, and the tier is a record of curation rather than a
        // severity. Authoring and lifecycle (docs/spec/authoring-and-lifecycle.md) rules that "posture per category comes from
        // fixability and never from precision", so a less precise pattern
        // reports at the same weight as a precise one or it does not ship.
        //
        // Tier one was measured against this corpus and every instance of each
        // entry was change narration. Tier two plainly means a change in
        // general English, which is Q5's test for membership, and it is where
        // every false positive of this category sits.
        //
        // **The measured rate of `no longer`, read on `58f46a8d` on
        // 2026-09-11.** The category reports 36 findings over this corpus and
        // 24 of them are `no longer`. All 36 were adjudicated one at a time:
        // 13 are genuine, 5 stand where narration is the content a reader
        // wants, and 18 are false in a way that no rewrite repairs. So
        // `no longer` is 9 genuine of 24, which is 37.5 per cent, and the
        // category is 13 of 36.
        //
        // **`no longer` stays, and the argument is the absolute count rather
        // than the rate.** Removing it removes 9 of the 13 genuine findings of
        // the whole category and leaves 4. The rate moves in both directions
        // and settles nothing on its own: over genuine findings alone it falls
        // from 13 of 36 to 4 of 12, and over the findings that are not
        // permanently false it rises from 18 of 36 to 9 of 12. What does not
        // move is the yield, because 9 genuine findings go and no numerator
        // returns them. Q5 sets membership at a phrase that plainly means a
        // change in general English, and this one meets it. Authoring and lifecycle (docs/spec/authoring-and-lifecycle.md) rules that
        // posture comes from fixability and never from precision, this
        // category is advisory already, and nothing in the corpus states a
        // precision floor for membership. What reopens the ruling is the trend and not the
        // rate: each rewrite that clears a genuine finding leaves the false
        // residual in place, so a later reading that finds the genuine count
        // at zero with the false count unmoved is the reading that retires the
        // pattern.
        //
        // **Re-read on `0ee88a2d` on 2026-09-27, and the trend is moving.**
        // The category reports 22 findings, and 10 of them are `no longer`.
        // Of those 10, 1 is genuine and 9 are false. Since 2026-09-11 the
        // genuine count fell from 9 to 1, and the false count fell too: the
        // quotation exclusion of #783 removed one, and rewrites made for other
        // reasons reworded others. So "unmoved" above needs a baseline, and
        // this reading is it: 1 genuine and 9 false. A later reading compares
        // its false count with 9, not with the figures of 2026-09-11. The
        // pattern stays until a reading finds the genuine count at zero.
        //
        // **No regime can name the sections it reads, and a `## Context`
        // narration takes no directive.** A decision record's `## Context` is
        // where it carries history, and the rule reads it as it reads any other
        // section. On `0ee88a2d`, 4 of the 23 findings of this rule stand in a
        // `## Context` section: 3 are narration that a reader wants there, and
        // 1 is a false positive of the definition mode. A section scope clears
        // those 4 and misses the fourth legitimate narration, which stands in a
        // `## Consequences` section, so it prices a schema change at 4 findings.
        // The convention an author may use instead is a sentence directive
        // after the sentence, `headwater allow=voice.forbidden_construction
        // scope=sentence reason=accepted_deviation`, with an `until` and a
        // note, which leaves the rest of its paragraph checked. It costs 4
        // directives today, and none is spent: an `until` buys a
        // re-adjudication of a sentence that never becomes wrong, which is the
        // argument against a directive on the false positives below as well.
        // Two cases hold the ruling. `the_rulings_of_2026_09_27_still_match`
        // holds the parse half, and
        // `the_voice_rule_reads_a_context_section_like_any_other` in
        // `tests/fixtures.rs` holds the whole run, so a section scope added to
        // `evaluate` fails it.
        //
        // The 18 false positives are five ways that English states something
        // other than a change, and `the_measured_false_positives_still_match`
        // holds one sentence of each. None of them carries a `headwater allow`
        // directive: a directive requires an `until`, and none of these
        // sentences becomes wrong.
        //
        // Three candidates were measured and rejected, and the reason each one
        // failed is why this set is curated against a corpus and not from
        // intuition. `the retired` matched four sentences and none was a
        // narration: "retired term" and "retired phrase" are this system's own
        // vocabulary. `at one point` matched the positional sense, "worth
        // making at one point in a text". `was replaced` matched three
        // sentences that describe a measurement procedure, "every inline
        // quotation was replaced by one word".
        patterns: &[
            // Tier one.
            "we moved from",
            "we changed",
            "we renamed",
            "we replaced",
            "used to be",
            "used to have",
            "used to",
            "was renamed",
            "were renamed",
            "has been renamed",
            "as before",
            "unlike before",
            "in the old",
            "the previous version",
            "an earlier version",
            "there was no",
            "there were no",
            "did not exist",
            "has since",
            "formerly",
            // Tier two.
            "no longer",
            "now that",
            "previously",
        ],
        shape: None,
    },
    Category {
        name: "phased_rollout",
        instead: "state what holds, and record the sequence in the plan that owns it",
        patterns: &[
            "phase one",
            "phase two",
            "first phase",
            "second phase",
            "in a later phase",
            "for now",
            "at first",
            "to begin with",
            "in the first release",
            "in a later release",
            "rolls out",
            "rolled out in",
            "rollout of",
        ],
        shape: None,
    },
    // A passive verb in a sentence that names who does the action (#2632).
    // The category is a shape, and `agent_passive` below states it.
    Category {
        name: "agent_passive",
        instead: "make the agent that the sentence names after `by` the subject, and write the verb in the active voice",
        patterns: &[],
        shape: Some(agent_passive),
    },
];

/// The past participles that end in `-ed` and that [`agent_passive`] skips,
/// because `by` after each one usually names a key, an order or a quantity and
/// no agent. `the_skipped_participles_stay_out` holds a sentence for each.
const SKIPPED: &[&str] = &[
    "followed",
    "identified",
    "satisfied",
    "keyed",
    "replaced",
    "separated",
    "grouped",
    "compared",
    "sorted",
    "preceded",
    "ordered",
    "delimited",
    "joined",
    "divided",
    "multiplied",
    "indexed",
    "accompanied",
];

/// The words that end in `-ed` and are no participle.
const NOT_PARTICIPLES: &[&str] = &[
    "indeed", "need", "speed", "seed", "feed", "embed", "proceed", "succeed", "exceed",
];

/// The irregular past participles that [`agent_passive`] reads. The list is
/// written by hand for this engine. The first 24 entries are every irregular
/// participle that stood between a finite `be` and `by` in the Markdown of
/// this repository on 2026-12-24, in the order of their counts. The entries
/// after them are forms that technical prose writes and that count missed.
const IRREGULAR: &[&str] = &[
    "read",
    "held",
    "written",
    "found",
    "spent",
    "met",
    "taken",
    "chosen",
    "paid",
    "caught",
    "set",
    "drawn",
    "built",
    "lost",
    "forbidden",
    "sent",
    "rewritten",
    "proven",
    "overtaken",
    "made",
    "kept",
    "given",
    "done",
    "broken",
    "known",
    "shown",
    "seen",
    "run",
    "bound",
    "driven",
    "told",
    "overridden",
    "overwritten",
    "rebuilt",
    "withdrawn",
    "left",
    "led",
    "put",
    "cut",
    "split",
    "hidden",
    "thrown",
    "brought",
    "understood",
    "said",
    "begun",
    "won",
];

/// The words that open an agent after `by`. A word that starts with a capital
/// letter or `#` opens one too. A link gives its text to
/// [`headwater_doc::Sentence::authored`], so its first word is read like any
/// other, and a code span gives nothing, so an agent that is a code span alone
/// is not reported.
const AGENT_OPENERS: &[&str] = &[
    "the", "a", "an", "this", "that", "these", "those", "each", "every", "no", "any", "all",
    "their", "your", "you", "nobody", "nothing", "somebody", "someone",
];

/// The passive of a sentence that names its agent, or nothing.
///
/// The shape is a finite `be` (`am`, `is`, `are`, `was`, `were`), then at most
/// one adverb that ends in `-ly`, then a past participle, then `by`, then a
/// word that opens an agent. The words stand one after the other with white
/// space alone between them, so a comma or a parenthesis inside the run ends
/// it. The answer is the run from the `be` to `by`, as the author wrote it.
///
/// A passive with no `by` is the reference idiom of a contract page ("a target
/// that matches no path is refused"), and this function never reports it.
/// `by` before a method ("by counterexample", "by changing syntax") opens no
/// agent, because no word of [`AGENT_OPENERS`] starts it and no capital does.
fn agent_passive(text: &str) -> Option<String> {
    let words: Vec<&str> = text.split_whitespace().collect();
    for (at, word) in words.iter().enumerate() {
        if !matches!(
            word.to_lowercase().as_str(),
            "am" | "is" | "are" | "was" | "were"
        ) {
            continue;
        }
        let mut next = at + 1;
        if words.get(next).is_some_and(|word| is_adverb(word)) {
            next += 1;
        }
        let (Some(participle), Some(by), Some(agent)) =
            (words.get(next), words.get(next + 1), words.get(next + 2))
        else {
            continue;
        };
        if is_participle(participle) && *by == "by" && opens_agent(agent) {
            return Some(words[at..=next + 1].join(" "));
        }
    }
    None
}

fn is_adverb(word: &str) -> bool {
    word.ends_with("ly") && word.chars().all(|c| c.is_ascii_lowercase())
}

fn is_participle(word: &str) -> bool {
    if !word.chars().all(|c| c.is_ascii_alphabetic()) {
        return false;
    }
    let word = word.to_lowercase();
    let word = word.as_str();
    if IRREGULAR.contains(&word) {
        return true;
    }
    word.len() > 3
        && word.ends_with("ed")
        && !word.starts_with("un")
        && !SKIPPED.contains(&word)
        && !NOT_PARTICIPLES.contains(&word)
}

fn opens_agent(word: &str) -> bool {
    let Some(first) = word.chars().next() else {
        return false;
    };
    if first.is_uppercase() || first == '#' {
        return true;
    }
    let bare = word.trim_end_matches(|c: char| !c.is_alphanumeric());
    AGENT_OPENERS.contains(&bare)
}

/// The check, generated from the voice regimes and the kinds that bind them.
pub struct Voice {
    /// Each kind, and what its regime forbids: the categories this engine can
    /// report, and the names it cannot. Computed once, because the generation
    /// step reads the taxonomy and the evaluation step reads one document.
    bound: Vec<Bound>,
    /// The facet in the `scent` role, resolved once from the shape. A
    /// forbidden construction is forbidden wherever this document's author
    /// wrote it, and [`crate::frontmatter`] states why the population is a
    /// role.
    scent: Option<String>,
}

struct Bound {
    kind: String,
    regime: String,
    /// Indices into [`CATEGORIES`], in the order the regime declares them.
    known: Vec<usize>,
    /// The names the regime forbids that this engine has no pattern set for.
    unknown: Vec<String>,
}

impl Bound {
    /// Why the categories in `unknown` reached no verdict. One text for the
    /// regime this engine cannot read at all and for the one it reads in part.
    fn no_pattern_set(&self) -> String {
        format!(
            "`{}` forbids {}, and this engine has no pattern set for {}",
            self.regime,
            self.unknown.join(", "),
            match self.unknown.len() {
                1 => "it",
                _ => "any of them",
            }
        )
    }
}

impl Voice {
    /// The generation step, in full.
    pub fn over(shape: &Shape) -> Self {
        let mut bound = Vec::new();
        for kind in &shape.kinds {
            let Some(regime) = shape.voice_of(&kind.name) else {
                continue;
            };
            if regime.forbid.is_empty() {
                continue;
            }
            let mut known = Vec::new();
            let mut unknown = Vec::new();
            for name in &regime.forbid {
                match CATEGORIES
                    .iter()
                    .position(|category| category.name == name.as_str())
                {
                    Some(index) => known.push(index),
                    None => unknown.push(name.clone()),
                }
            }
            bound.push(Bound {
                kind: kind.name.clone(),
                regime: regime.name.clone(),
                known,
                unknown,
            });
        }
        Voice {
            bound,
            scent: crate::frontmatter::scent_facet(shape),
        }
    }

    fn bound_to(&self, kind: &str) -> Option<&Bound> {
        self.bound.iter().find(|bound| bound.kind == kind)
    }

    /// Each category that a bound regime forbids, with the number of patterns
    /// its set declares, in [`CATEGORIES`] order and each once. A category no
    /// regime forbids reads no sentence, so it has no set to count (#1492).
    pub fn pattern_sets(&self) -> Vec<(&'static str, usize)> {
        CATEGORIES
            .iter()
            .enumerate()
            .filter(|(index, category)| {
                category.shape.is_none()
                    && self.bound.iter().any(|bound| bound.known.contains(index))
            })
            .map(|(_, category)| (category.name, category.patterns.len()))
            .collect()
    }
}

/// The message of a finding of this rule. [`named`] reads it back, and the two
/// are beside each other so that neither moves alone.
fn message(regime: &str, category: &str, subject: &str, pattern: &str) -> String {
    format!("`{regime}` forbids {category}, and {subject} writes `{pattern}`")
}

/// The category and the pattern that the message of a finding of this rule
/// names, and nothing for a message [`message`] did not write.
///
/// The saturation count reads findings after the cache served them, so it
/// reads the message rather than a field no cache entry carries (#1492).
pub fn named(message: &str) -> Option<(&str, &str)> {
    let (_, rest) = message.split_once("` forbids ")?;
    let (category, _) = rest.split_once(", and ")?;
    let (_, pattern) = message.strip_suffix('`')?.rsplit_once(" writes `")?;
    Some((category, pattern))
}

impl DocumentCheck for Voice {
    const RULE: &'static str = self::RULE;
    /// Raise this when a pattern set changes, because a changed pattern set is
    /// a changed verdict and the cache holds the old one ([`crate::cache`]).
    ///
    /// Edition two widens `change_narration`. Edition one reported nothing over
    /// this corpus on 258 instances, and not one of its forty patterns occurred
    /// in a declarative document, so the set was saturated rather than
    /// satisfied.
    ///
    /// **The measurement of 2026-09-11 moved no pattern, so this number stands
    /// at 2, and the evidence is the source rather than a run.** The 209 lines
    /// above the test module that are neither blank nor a comment are
    /// identical to those of `58f46a8d`: no pattern, no category entry and no
    /// line of the check body moved. So a cached verdict cannot differ from a
    /// fresh one, and the divergence this constant guards against is
    /// unrepresentable here rather than merely unobserved. Raising the number
    /// would discard every cached voice verdict in every clone and assert a
    /// change that no run made.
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
    /// **Edition four, on 2026-09-23 ([#774](https://github.com/headwater-ai/headwater/issues/774)).**
    /// This rule now also reads the facet in the `scent` role, exactly as
    /// [`crate::retired`] and [`crate::language`] already do. The population
    /// widens from the body alone to the body and that facet, so a warm cache
    /// from before this edition would keep serving edition three's verdict on
    /// every document whose `scent` facet writes a forbidden construction,
    /// which is the defect this issue exists to fix. The same edition also
    /// changes the no-prose posture from a silent `Outcome::Passed` to a
    /// written `Outcome::Skipped`, which is not itself cache-relevant (a skip
    /// and a pass with zero findings differ in the report, not in the
    /// findings a subsequent read would compare) but is bundled into the same
    /// edition because it is the same fix, made at the source #774 names.
    ///
    /// **Edition five, on 2026-09-26 ([#1151](https://github.com/headwater-ai/headwater/issues/1151)).**
    /// The splitter in `headwater-doc` now opens a sentence at a name whose
    /// shape says it is a name, such as `n8n` or `macOS`, and at an issue
    /// reference such as `#791`. Before, each of these merged into the sentence
    /// before it. This rule reports per sentence, so the span and the count of its findings move with the split. No pattern here moved, and the document, the lock and
    /// the rule are all unchanged, so a warm cache from the previous engine
    /// would serve the merged verdict and the fix would read as working while
    /// it did nothing.
    ///
    /// **Edition six, on 2026-09-27 ([#1228](https://github.com/headwater-ai/headwater/issues/1228)).**
    /// The splitter in `headwater-doc` now holds `U.S.C.` as an abbreviation,
    /// so `12 U.S.C. 101.` stays one sentence. It also retires the miss of
    /// [#1218](https://github.com/headwater-ai/headwater/issues/1218), which
    /// added `U.S.`, `U.K.`, `a.m.`, `p.m.` and `Ph.D.` and raised no edition.
    /// This rule reports per sentence, so the span and the count of its findings move with the split. The document, the lock and the rule are all unchanged, so a warm
    /// cache from the previous engine would serve the split verdict. The
    /// `Sentence boundaries` paragraph of `fixtures/check/spec/07-prose-defects.md`
    /// holds each dotted entry, so `tests/editions.rs` fails the next
    /// splitter change that moves one of them and leaves this number alone.
    ///
    /// **Edition seven, on 2026-09-28 ([#1262](https://github.com/headwater-ai/headwater/issues/1262)).**
    /// An abbreviation in the splitter in `headwater-doc` now matches prose letters only.
    /// Before, the last letters of a code span such as `--no` or `etc` and the period after it read as `no.` or `etc.`, and the sentence after it merged into it.
    /// This rule reports per sentence, so the span and the count of its findings move with the split. The document, the lock and the rule are all unchanged, so a warm
    /// cache from the previous engine would serve the merged verdict. The
    /// `Sentence boundaries` paragraph of `fixtures/check/spec/07-prose-defects.md`
    /// ends a sentence on the code spans `no` and `--no`. The pair after `no` is past the length limit only while merged, and the sentence after `--no` writes a retired term and a future, so `tests/editions.rs` holds this change for all three rules.
    ///
    /// **Edition eight, on 2026-12-24 ([#2632](https://github.com/headwater-ai/headwater/issues/2632)).**
    /// The rule now knows a fourth category, `agent_passive`, which reads the shape of a sentence and no list.
    /// A regime that forbids it gets one more finding for each sentence that writes a passive and names the agent after `by`.
    /// Before, the engine did not know the name and reported nothing for it. A lock that forbids the category moves the key of each instance by itself. The number moves for the engine that reads such a lock with a warm cache from a build between the lock and this edition.
    /// `fixtures/check/spec/07-prose-defects.md` ends on a sentence that only this category reports, so `tests/editions.rs` holds the edition.
    ///
    /// **Edition nine, on 2026-12-28 ([#2817](https://github.com/headwater-ai/headwater/issues/2817)).**
    /// The body scan reads a footnote as text, so this rule reads the words of a note that it did not see before.
    /// The document, the lock and the rule are all unchanged, so a warm cache from the previous engine would serve the old verdict.
    /// No recorded corpus of `tests/editions.rs` holds a footnote, so this number alone holds the change (HW-OBL-0074).
    ///
    /// Raise the rule version when a rule's behavior changes.
    const VERSION: u32 = 9;
    /// The body, because the regime is about prose. This declaration is the
    /// access: without it [`DocumentView::body`] returns nothing.
    const NEEDS_BODY: bool = true;

    /// A kind whose chain binds no voice regime, or one that forbids nothing,
    /// generates no instance. The narrative regime is the second case: [authoring and lifecycle](../../../../docs/spec/authoring-and-lifecycle.md)
    /// makes evidence documents "time-bound by nature, and exempt", and an
    /// instance over one would count it as checked by a rule with nothing to
    /// check.
    fn instantiates(&self, kind: &str) -> bool {
        self.bound_to(kind).is_some()
    }

    fn evaluate(&self, view: &DocumentView<'_>) -> Outcome {
        let Some(bound) = self.bound_to(view.kind()) else {
            return Outcome::Passed;
        };
        // A regime whose every category is outside this engine's set decides
        // nothing, and says so. A regime with one readable category reports on
        // that one here, and `unread` names the rest beside it.
        if bound.known.is_empty() {
            return Outcome::Skipped(bound.no_pattern_set());
        }
        let body = view.body();
        let scent = self
            .scent
            .as_deref()
            .and_then(|facet| crate::frontmatter::Scent::of(view, facet));

        // Body sentences and the scent facet's sentences, in one population.
        // `in_body` says which one a given sentence came from, and where a
        // finding sourced from it anchors: at its own span for a body
        // sentence, at the start of the value the author wrote for a facet
        // sentence (`crate::frontmatter` states why).
        let prose = body
            .into_iter()
            .flat_map(|body| body.sentences().into_iter().map(|s| (s, true)))
            .chain(
                scent
                    .iter()
                    .flat_map(|scent| scent.sentences.iter().cloned().map(|s| (s, false))),
            )
            .collect::<Vec<_>>();

        if prose.is_empty() {
            // A regime with a readable category and nothing to read it
            // against: a skip would lose the finding, and a silent pass would
            // claim a check that never ran.
            return Outcome::Skipped(format!(
                "`{}` binds this kind and this document carries no prose to read: no body and no `{}` facet with a value",
                bound.regime,
                self.scent.as_deref().unwrap_or("scent")
            ));
        }

        let mut findings = Vec::new();
        for index in &bound.known {
            let category = &CATEGORIES[*index];
            for (sentence, in_body) in &prose {
                let Some(pattern) = matched(category, sentence) else {
                    continue;
                };
                let (line, column, subject) = match (in_body, &scent) {
                    (true, _) => (
                        sentence.span.start.line,
                        sentence.span.start.col,
                        "this sentence".to_string(),
                    ),
                    (false, Some(scent)) => (
                        scent.span.start.line,
                        scent.span.start.col,
                        format!("the `{}` facet", scent.facet),
                    ),
                    // Unreachable: a sentence not from the body comes from
                    // the scent, and `scent` is `Some` whenever one of its
                    // sentences reached this loop.
                    (false, None) => (0, 0, "this sentence".to_string()),
                };
                findings.push(Finding {
                    rule: self::RULE,
                    severity: Severity::Warn,
                    obligation: None,
                    path: view.path().to_string(),
                    line,
                    column,
                    message: message(&bound.regime, category.name, &subject, &pattern),
                    remediation: category.instead.to_string(),
                    // A rewrite is never mechanical, which is the whole of why
                    // this rule is advisory. See the module comment.
                    patch: None,
                });
            }
        }
        // In document order, and one finding per sentence for each category it
        // offends. Two categories in one sentence are two things to fix.
        findings.sort_by_key(|finding| (finding.line, finding.column));
        Outcome::failed(findings)
    }

    /// The categories a partly readable regime forbids and this engine does
    /// not know. A regime with none it knows is the skip `evaluate` returns.
    fn unread(&self, kind: &str) -> Option<String> {
        self.bound_to(kind)
            .filter(|bound| !bound.known.is_empty() && !bound.unknown.is_empty())
            .map(Bound::no_pattern_set)
    }
}

/// The first pattern of a category that a sentence writes, if any.
///
/// One finding per sentence per category. A sentence that writes `will be`
/// twice offends once, because the author reads the sentence once.
fn matched(category: &Category, sentence: &Sentence) -> Option<String> {
    if let Some(shape) = category.shape {
        return shape(&sentence.authored);
    }
    let text = sentence.authored.to_lowercase();
    category
        .patterns
        .iter()
        .copied()
        .find(|pattern| contains_word(&text, pattern))
        .map(str::to_string)
}

/// Whether `text` holds `pattern` at word boundaries.
///
/// The boundary matters for the same reason it matters in the abbreviation
/// list of the splitter: `at first` inside `at first-order` is a different
/// phrase, and a rule that reported it would be a false positive that no
/// author can act on.
pub(crate) fn contains_word(text: &str, pattern: &str) -> bool {
    word_at(text, pattern).is_some()
}

/// Where `text` first holds `pattern` at word boundaries, as a byte offset.
///
/// A retired term with a replacement needs the position as well as the fact.
/// `crate::patch::substitution` looks for the term a second time, in the source,
/// and a search that drew the boundary differently would patch a word this rule
/// did not report. So `crate::patch::WordBound::Term` reads [`is_word`] too (#2899).
/// An apostrophe ends a word here, and the finder of a term then asks
/// `crate::patch::inside_an_apostrophe_word` (#2913).
pub(crate) fn word_at(text: &str, pattern: &str) -> Option<usize> {
    if pattern.is_empty() {
        return None;
    }
    let mut from = 0usize;
    while let Some(offset) = text.get(from..)?.find(pattern) {
        let at = from + offset;
        let end = at + pattern.len();
        let before = text[..at].chars().next_back().is_none_or(|c| !is_word(c));
        let after = text[end..].chars().next().is_none_or(|c| !is_word(c));
        if before && after {
            return Some(at);
        }
        from = end;
    }
    None
}

pub(crate) fn is_word(c: char) -> bool {
    c.is_alphanumeric() || c == '-'
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pattern_matches_at_word_boundaries_only() {
        assert!(contains_word("the rule will be read", "will be"));
        assert!(!contains_word("a goodwill better than", "will be"));
        assert!(!contains_word("at first-order logic", "at first"));
        assert!(contains_word("at first, it reads", "at first"));
    }

    /// The set that edition one missed. Each of these is a sentence this
    /// corpus wrote under a declarative regime and edition one passed.
    #[test]
    fn edition_two_reports_the_shapes_edition_one_missed() {
        let narration = &CATEGORIES[1];
        assert_eq!(narration.name, "change_narration");
        for sentence in [
            "until the ruling there was no machine form of this verb",
            "the emitter writes a routine that did not exist before",
            "the table that the entry used to carry decided it on the wrong axis",
            "that script has since retired into the check layer",
            "an earlier version of the entry named a second field",
            "the field is no longer read",
            "the register was formerly a single file",
        ] {
            assert!(
                narration
                    .patterns
                    .iter()
                    .any(|pattern| contains_word(sentence, pattern)),
                "no pattern matched `{sentence}`"
            );
        }
    }

    /// The false positives of the census of 2026-09-11, verbatim from the
    /// corpus of `d0ef8273` and each one
    /// checked against its source file there by a script that ran once. This
    /// case holds its own copies and reads no document, so a reword of any of
    /// these sentences leaves it green while its claim to quote the corpus
    /// goes false. Nothing gates the six against that drift, and a script that
    /// ran once is not a gate. They match, and the
    /// comment on the tier-two set states why they are allowed to: a narrowing
    /// that excludes one of them rules on the mode rather than on the sentence,
    /// and it meets this case before it meets the corpus.
    ///
    /// The census named six sentences in five modes. **The inline quotation
    /// left this set on 2026-09-11 and it left deliberately.** #783 moved it
    /// out of the check layer altogether: the parse marks a quotation inside a
    /// sentence as another author's, `Sentence::authored` drops it, and the
    /// pattern below never receives it. So the mode is excluded by
    /// construction rather than curated here, which is what [authoring and lifecycle](../../../../docs/spec/authoring-and-lifecycle.md) asks for,
    /// and `an_inline_quotation_never_reaches_a_pattern` holds the property in
    /// its place. The other five modes are unchanged and stay curated.
    /// [HW-OBL-0002](../../../../docs/obligations/0002-declarative-voice-is-called-detectable-at-useful-precision.md)
    /// records the census as a point-in-time measurement and is not restated.
    #[test]
    fn the_measured_false_positives_still_match() {
        let narration = &CATEGORIES[1];
        for sentence in [
            // A definition of a change, rather than a narration of one.
            "A term that the corpus no longer uses, declared in the language regime with a required reason and an optional replacement.",
            // A conditional inside a hypothetical.
            "If the engine can name that thing too, the finding is relational, and the argument above no longer holds.",
            // Another system's behavior, in the present tense.
            "ESLint fails a run that carries a suppression which no longer matches, and that is the property `.ste-lint-baseline.json` lacked.",
            // A heading, which is not a sentence.
            "Terms that used to collide",
            // An adjectival compound that names an input rather than a change.
            "A document-scoped check that declares `needs_prior` receives the previously committed version of the changed document.",
        ] {
            assert!(
                narration
                    .patterns
                    .iter()
                    .any(|pattern| contains_word(sentence, pattern)),
                "no pattern matched `{sentence}`, and the ruling of 2026-09-11 records that one does"
            );
        }
    }

    /// The two findings of the census of 2026-09-27 that the rulings of #606
    /// rest on, verbatim from the corpus of `0ee88a2d`. Each one runs the real
    /// path, from the scan to `Sentence::authored` to `matched`, and each one
    /// names the pattern it expects, so a narrowing that moves the finding to
    /// another pattern meets this case as well as one that drops it.
    ///
    /// **`future_intent` reports one finding, and the finding is false.** It
    /// is `docs/taxonomies/diataxis/doctrine.md:46`, and it is the first finding
    /// this category has reported on this corpus. It is a sixth mode, a general
    /// prediction stated as a property of a thing, and nothing about this
    /// system is planned in it. A reader who sees the count move from 0 to 1
    /// and reads it as a set that woke up meets this case first.
    ///
    /// **A decision record's `## Context` answers to the rule like any other
    /// section.** The second source is `docs/decisions/0008-probe-cost-and-cadence.md:26`,
    /// with its heading. The module comment states the ruling and its price.
    /// This case holds the half that the parse owns: the heading does not
    /// keep the sentence from a pattern. A section scope added to `evaluate`
    /// would not fail it. `the_voice_rule_reads_a_context_section_like_any_other`
    /// in `tests/fixtures.rs` runs the whole check and holds that half.
    #[test]
    fn the_rulings_of_2026_09_27_still_match() {
        let first = |category: &Category, source: &str| {
            let body = headwater_doc::body::scan(source, source, 0);
            headwater_doc::sentences::of(&body)
                .iter()
                .find_map(|sentence| matched(category, sentence))
        };

        let intent = &CATEGORIES[0];
        assert_eq!(intent.name, "future_intent");
        assert_eq!(
            first(
                intent,
                "The taxonomy model names orthogonality over two facets that are near-perfectly correlated: the redundant one does no work and will eventually disagree with the other.\n"
            ),
            Some("will eventually".to_string()),
            "the one `future_intent` finding of 2026-09-27 stopped matching, and the census records it as a false positive that does"
        );

        let narration = &CATEGORIES[1];
        assert_eq!(narration.name, "change_narration");
        assert_eq!(
            first(
                narration,
                "## Context\n\nThere was no declaration, no authored form, no owner, and no definition of the declared expectation that the grader compares against.\n"
            ),
            Some("there was no".to_string()),
            "a `## Context` narration stopped reaching `change_narration`, and the ruling of 2026-09-27 declines section scoping"
        );
    }

    /// The pair that replaces the inline-quotation entry above, and the reason
    /// it could leave the curated set. It runs the real path — scan, sentence,
    /// `authored` — rather than handing a pattern a string, because the whole
    /// point of #783 is that the exclusion lives in the parse.
    ///
    /// The first half is `docs/decisions/0021-terminological-succession-and-validity-under-merge.md:32`
    /// verbatim, which was finding 1 of 37 `voice.forbidden_construction` on
    /// `99e1ecae` and is not a finding now.
    ///
    /// **The second half is what makes the first half worth anything.** A
    /// change that dropped the whole sentence rather than the quoted span
    /// would pass the first assertion. So the same words outside the marks
    /// must still reach a pattern, and that is the assertion below it.
    #[test]
    fn an_inline_quotation_never_reaches_a_pattern() {
        let narration = &CATEGORIES[1];
        let matches = |source: &str| {
            let body = headwater_doc::body::scan(source, source, 0);
            headwater_doc::sentences::of(&body).iter().any(|sentence| {
                narration
                    .patterns
                    .iter()
                    .any(|pattern| contains_word(&sentence.authored.to_lowercase(), pattern))
            })
        };

        assert!(
            !matches(
                "The judgment \"we no longer describe it that way\" existed only as prose and a diff, so no mechanism could inherit it.\n"
            ),
            "an inline quotation reached a voice pattern, which authoring and lifecycle puts outside every voice rule"
        );
        assert!(
            matches("The corpus no longer describes it that way, and that is the change.\n"),
            "the same words outside a quotation stopped reaching a pattern, so the exclusion is too wide"
        );
    }

    /// The three candidates measured and rejected, held here so that a later
    /// widening does not readmit one. Each sentence is from this corpus.
    #[test]
    fn the_rejected_candidates_stay_out() {
        let narration = &CATEGORIES[1];
        for sentence in [
            "the british spelling and the retired term are warnings",
            "evidence that an author found a reference worth making at one point in a text",
            "every inline quotation of five characters or more was replaced by one word",
        ] {
            assert!(
                !narration
                    .patterns
                    .iter()
                    .any(|pattern| contains_word(sentence, pattern)),
                "a pattern matched `{sentence}`, which is not change narration"
            );
        }
    }

    /// The text that the fourth category gets from `source`, through the real
    /// path: the scan, the sentence, `Sentence::authored`, then `matched`.
    fn passive(source: &str) -> Option<String> {
        let category = &CATEGORIES[3];
        assert_eq!(category.name, "agent_passive");
        let body = headwater_doc::body::scan(source, source, 0);
        headwater_doc::sentences::of(&body)
            .iter()
            .find_map(|sentence| matched(category, sentence))
    }

    /// The decisive case of #2632. The Vale trial of a general passive rule
    /// was 86% false of 50, and almost every false alert was the second
    /// sentence here: the reference idiom of a contract page, which names no
    /// agent. The first sentence shows that the category reports at all.
    #[test]
    fn a_passive_is_reported_only_where_the_sentence_names_the_agent() {
        assert_eq!(
            passive("The file is read by the engine.\n").as_deref(),
            Some("is read by"),
            "a passive whose sentence names the agent stopped matching"
        );
        assert_eq!(
            passive("A target that matches no path is refused.\n"),
            None,
            "a passive with no agent matched, which is the reference idiom of a contract page"
        );
        assert_eq!(
            passive("The claim is refuted by counterexample.\n"),
            None,
            "`by` before a method matched, and a method is no agent"
        );
        assert_eq!(
            passive("The note says \"the file is read by the engine\" and stops.\n"),
            None,
            "an inline quotation reached the shape, which authoring and lifecycle puts outside every voice rule"
        );
        assert_eq!(
            passive("The note says that the file is read by the engine and stops.\n").as_deref(),
            Some("is read by"),
            "the same words outside a quotation stopped matching, so the exclusion is too wide"
        );
    }

    /// Each part of the shape, with the sentence that moves when it does.
    #[test]
    fn each_part_of_the_passive_shape_decides() {
        for (source, expected) in [
            // The five finite forms of `be`.
            ("I am told by the owner to stop.\n", Some("am told by")),
            (
                "The pages are generated by the engine.\n",
                Some("are generated by"),
            ),
            (
                "The page was written by a person.\n",
                Some("was written by"),
            ),
            (
                "The pages were merged by the integrator.\n",
                Some("were merged by"),
            ),
            // A form of `be` that is not finite, and a modal before one.
            ("The file will be read by the engine.\n", None),
            ("The file has been read by the engine.\n", None),
            // One adverb that ends in `-ly`, and no other word.
            ("The file is always read by the engine.\n", None),
            (
                "The file is usually read by the engine.\n",
                Some("is usually read by"),
            ),
            ("The file is not read by the engine.\n", None),
            // `by` and a method, a means or a place.
            ("The rule is satisfied by changing syntax.\n", None),
            ("The claim is settled by hand.\n", None),
            ("The page is reached by path.\n", None),
            // The agent opens with a determiner, a capital letter or `#`.
            (
                "The page is governed by this decision.\n",
                Some("is governed by"),
            ),
            ("The page is owned by nobody.\n", Some("is owned by")),
            ("The page is checked by Vale.\n", Some("is checked by")),
            (
                "The record is discharged by #2632.\n",
                Some("is discharged by"),
            ),
            (
                "The page is checked by [the engine](engine.md).\n",
                Some("is checked by"),
            ),
            // A possessive that the list does not hold, and a name with no
            // capital, are the misses the how-to states.
            ("The page is served by our server.\n", None),
            ("The page is rejected by alice.\n", None),
            // A `be` that opens no shape does not end the search.
            (
                "The knob is blue and is turned by the operator.\n",
                Some("is turned by"),
            ),
            // A comma ends the run.
            ("The page is read, by the way, twice.\n", None),
            // An adjective in `un-` and a word in `-ed` that is no participle.
            ("The page is unchanged by the merge.\n", None),
            ("The limit is indeed by the door.\n", None),
            // A word of three letters in `-ed` is no participle of this shape.
            ("The lamp is red by the door.\n", None),
            ("The cost is low by the standard of the trial.\n", None),
        ] {
            assert_eq!(passive(source).as_deref(), expected, "`{source}`");
        }
    }

    /// A code span never reaches the shape, and neither does an agent that is
    /// a code span alone. `Sentence::authored` drops the span, so the word
    /// after `by` is not there to read. The second sentence is a miss, and it
    /// is a stated one: the how-to for Vale states the same miss for its rule.
    #[test]
    fn a_code_span_never_reaches_the_passive_shape() {
        assert_eq!(
            passive("The note shows `is read by the engine` as code.\n"),
            None
        );
        assert_eq!(passive("The file is read by `headwater check`.\n"), None);
        assert_eq!(
            passive("The file is read by `headwater check` and by nothing else.\n"),
            None
        );
    }

    /// The participles that the shape skips, each with a sentence that earns
    /// the entry: `by` names a key, an order, a quantity or what stands in a
    /// place, and no rewrite makes it the subject of the verb. The first nine
    /// follow sentences of this corpus on 2026-12-24. The last eight have no
    /// sentence in this corpus and follow the idiom of each word.
    #[test]
    fn the_skipped_participles_stay_out() {
        let sentences = [
            "One record is followed by a build.\n",
            "Each document is identified by the path that it has.\n",
            "Every clause of the core is satisfied by the base.\n",
            "The wiring is keyed by the name of the node.\n",
            "Every inline quotation was replaced by a word.\n",
            "The two halves are separated by a blank line.\n",
            "The sources are grouped by the side of the boundary that each one addresses.\n",
            "The digest is compared by a verb.\n",
            "The lines are sorted by the path of each document.\n",
            "Each step is preceded by a check.\n",
            "The rows are ordered by the date of each run.\n",
            "The fields are delimited by a tab.\n",
            "The two tables are joined by the identifier.\n",
            "The total is divided by the count.\n",
            "The rate is multiplied by the number of runs.\n",
            "The entries are indexed by the digest.\n",
            "The table is accompanied by a note.\n",
        ];
        assert_eq!(sentences.len(), SKIPPED.len());
        for (sentence, word) in sentences.iter().zip(SKIPPED) {
            assert!(
                sentence.contains(&format!(" {word} by ")),
                "`{sentence}` is the sentence of `{word}`"
            );
            assert_eq!(passive(sentence), None, "`{sentence}`");
            // The entry is what keeps the sentence out: the same sentence with
            // a participle the list does not hold is a finding.
            let other = sentence.replace(&format!(" {word} by "), " checked by ");
            assert!(passive(&other).is_some(), "`{other}`");
        }
    }

    /// Each entry of the two lists that the shape reads, written out here, so
    /// that an entry deleted from either list fails this case.
    #[test]
    fn each_irregular_participle_and_each_agent_opener_is_read() {
        let irregular = [
            "read",
            "held",
            "written",
            "found",
            "spent",
            "met",
            "taken",
            "chosen",
            "paid",
            "caught",
            "set",
            "drawn",
            "built",
            "lost",
            "forbidden",
            "sent",
            "rewritten",
            "proven",
            "overtaken",
            "made",
            "kept",
            "given",
            "done",
            "broken",
            "known",
            "shown",
            "seen",
            "run",
            "bound",
            "driven",
            "told",
            "overridden",
            "overwritten",
            "rebuilt",
            "withdrawn",
            "left",
            "led",
            "put",
            "cut",
            "split",
            "hidden",
            "thrown",
            "brought",
            "understood",
            "said",
            "begun",
            "won",
        ];
        assert_eq!(irregular.len(), IRREGULAR.len());
        for entry in irregular {
            let source = format!("The part is {entry} by the engine.\n");
            assert_eq!(
                passive(&source),
                Some(format!("is {entry} by")),
                "`{source}`"
            );
        }

        let openers = [
            "the", "a", "an", "this", "that", "these", "those", "each", "every", "no", "any",
            "all", "their", "your", "you", "nobody", "nothing", "somebody", "someone",
        ];
        assert_eq!(openers.len(), AGENT_OPENERS.len());
        for entry in openers {
            let source = format!("The part is checked by {entry} engine.\n");
            assert_eq!(
                passive(&source).as_deref(),
                Some("is checked by"),
                "`{source}`"
            );
        }
    }

    /// A category that reads a shape declares no entries, so it is no pattern
    /// set, and the message of its finding still reads back.
    #[test]
    fn the_shape_category_writes_a_message_that_reads_back() {
        let written = message(
            "declarative",
            "agent_passive",
            "this sentence",
            "is read by",
        );
        assert_eq!(named(&written), Some(("agent_passive", "is read by")));
        assert!(CATEGORIES[3].patterns.is_empty());
        for category in &CATEGORIES[..3] {
            assert!(category.shape.is_none(), "{}", category.name);
        }
    }
}
