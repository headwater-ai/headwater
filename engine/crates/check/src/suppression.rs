// SPDX-License-Identifier: Apache-2.0
//! Suppression, and the inventory that makes it observable.
//!
//! [The assurance model](../../../../docs/spec/assurance-model.md#suppression) states the
//! whole mechanism in a few sentences, and every clause of it is a constraint
//! here. "Suppression is permitted, bounded, and observable. It is scoped to a
//! file, a block or one sentence, or to one pair of corpora in the repository
//! file […]. It carries an expiry, and it states a reason from a closed set." The
//! reasons are `false_positive`, which says the finding is wrong, and
//! `accepted_deviation`, which says it is right and tolerated for now.
//!
//! # Why the two reasons are not one field of prose
//!
//! [Authoring and lifecycle](../../../../docs/spec/authoring-and-lifecycle.md#voice) gives the
//! reason: "a reason field that only holds prose collects no statistic at all".
//! The promotion machinery of [the assurance model](../../../../docs/spec/assurance-model.md) runs on a false-positive rate, and a rate
//! needs a numerator that says *wrong* rather than *tolerated*. So the reason is
//! a value from a closed set, and the free prose sits beside it rather than
//! instead of it.
//!
//! # This is the runner's, and a check never sees it
//!
//! [The check layer](../../../../docs/spec/check-layer.md#suppression-is-the-runners)
//! puts the filter here: "checks know nothing about suppressions. The runner
//! filters findings, records exactly what it filtered, and feeds the suppression
//! inventory into the coverage report. A check that handled its own suppressions
//! could hide them."
//!
//! Two consequences follow from where in a run that filtering happens, and both
//! are correctness rather than tidiness.
//!
//! **A cache holds what a check decided and never what a reader saw.** The
//! filter runs over the findings of instances that already have outcomes, so a
//! suppressed finding cannot become a cached `Passed`. An instance with four
//! findings of which one is suppressed still caches four. Suppress at the check
//! and the inventory loses the entry it exists to count, invisibly and for as
//! long as the cache entry lives.
//!
//! **Coverage does not move.** A suppression is not a skip. The instance ran,
//! the document is checked, and the only thing that changed is which findings
//! reach a report. A mechanism that made a document look unchecked would put a
//! coverage finding where an author had already stated a judgment.
//!
//! # The form, and why every field is required
//!
//! A directive is an HTML comment in the body of the document it acts on:
//!
//! ```text
//! <!-- headwater allow=<rule> scope=file|block|sentence until=<YYYY-MM-DD>
//!      reason=false_positive|accepted_deviation note=<free prose> -->
//! ```
//!
//! The keys may come in any order and `note` runs to the end. `note` is the one
//! that is optional, because it is the only one nothing counts.
//!
//! A directive that names a rule this engine does not carry, or a reason outside
//! the closed set, or a date that does not read, suppresses nothing and is
//! reported as refused. That is the failure this design most needs to catch: an
//! author who mistypes a rule name and believes a finding is handled is worse
//! off than one who wrote no directive at all, because the belief is what stops
//! them looking again.
//!
//! # The second host: the repository file
//!
//! A directive acts on a finding whose path is the document that carries it.
//! `corpus.identifier.clash` is a finding about two corpora, and no document
//! carries it, so no directive reaches it. Its exception is an entry of
//! `allow:` in `.headwater/corpora.yml` at the git top level, which every
//! corpus of the repository reads
//! ([HW-DR-0127](../../../../docs/decisions/0127-a-harvests-entry-reads-a-corpus-in-the-same-repository-live-and-every-corpus-in-a-repository-is-checked-for-an-identifier-clash.md)):
//!
//! ```text
//! allow:
//!   - rule: corpus.identifier.clash
//!     between: [services/billing, services/legacy]
//!     until: 2027-06-30
//!     reason: accepted_deviation
//!     note: both keep ACME until the legacy corpus is retired
//! ```
//!
//! The fields are those of a directive, with `between` in the place of
//! `scope`: the pair of corpora, each a path from the git top level. `until`
//! and `reason` are required and read by the same code. [`repository`] turns
//! each entry into a [`Suppression`] or a [`Refused`], and
//! [`apply_between`] filters with them, so the inventory lists an entry
//! beside every directive, in the same four states.
//!
//! **Scope.** `scope=file` covers the whole document. `scope=block` covers the
//! block the comment sits in when it is written inside one, and the block that
//! follows it when the comment stands alone. That is the same reach the trailing
//! comments of `tools/ste-lint.py` have, so a corpus can move from one to the
//! other without rewriting where its hatches sit.
//!
//! `scope=sentence` covers the last sentence of its own block that starts
//! before the comment does, so an author writes the comment directly after the
//! sentence it exempts. A paragraph is one source line in a corpus that does
//! not hard-wrap, so a block is the whole paragraph, and this is the one scope
//! that leaves the other sentences of it checked. The splitter starts a new
//! sentence at a code run, so in `S1. <!-- … --> S2.` the second sentence
//! starts at the comment and stays checked. A comment that opens its block, or
//! that stands alone, has no sentence before it, and the directive is refused.
//! The comment's place in the text is the anchor, so the directive moves with
//! its sentence when other text is edited, and turns `unused` when the
//! sentence is reworded until the rule no longer matches it
//! ([HW-DR-0143](../../../../docs/decisions/0143-a-sentence-scoped-suppression-covers-the-sentence-before-its-comment.md)).
//! Sentences are segmented only for a document that holds a directive that
//! names this scope, and once for that document.
//!
//! **Expiry.** An expired directive suppresses nothing. The findings come back
//! and the inventory says which directive lapsed. [The assurance model](../../../../docs/spec/assurance-model.md) made expiry mandatory
//! for a stated reason: the local mechanism, "the one that an individual author
//! reaches for at a red check", was the leakier of the two against a waiver, and
//! that is backwards.
//!
//! # What the inventory reports, and what it does not
//!
//! Four states, and each one is a different piece of news. `applied` is a
//! judgment in force. `expired` is a judgment that lapsed. `unused` is a
//! directive that matched no finding, which is either a fixed defect nobody
//! swept up or a directive that never worked. `refused` is a directive this
//! engine could not read.
//!
//! [Authoring and lifecycle](../../../../docs/spec/authoring-and-lifecycle.md) asks for one report beyond the counts: "a shelf that collects
//! exemptions is a shelf whose kind assignment is wrong, and the engine reports
//! that concentration". So the inventory groups by shelf as well as by rule.
//!
//! [The assurance model](../../../../docs/spec/assurance-model.md) also says that "a rule with fifty suppressions is not a rule — it is a
//! finding about the taxonomy". No number is written here. The count per rule is
//! the instrument, and the threshold is a judgment that no section states.
//!
//! # Two things that are declared and do not exist
//!
//! [The assurance model](../../../../docs/spec/assurance-model.md) fixes a precedence — **waiver, then migration-pending, then
//! suppression** — so that three inventories partition the escaped findings and
//! none is counted twice. Neither of the other two mechanisms exists in this
//! engine, so the precedence has nothing to order and no code states it. When a
//! waiver lands, it lands above this.
//!
//! A withholding finding is not suppressible, because "a suppression is one
//! author's local judgment, and the error that it releases is a disclosure that
//! nobody recalls". No rule here produces one. An export profile is where that
//! class of finding arrives, and the exemption belongs beside it.

use crate::context::Date;
use crate::finding::Finding;
use crate::paint::visible;
use headwater_census::census::{Census, Outcome as Classification};
use headwater_census::resolve::Step;
use headwater_doc::body::{Block, BlockKind, Run};

/// Why a finding is suppressed. The closed set [the assurance model](../../../../docs/spec/assurance-model.md) declares, and nothing
/// else reaches this type.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reason {
    /// The finding is wrong. This is the numerator of the false-positive rate
    /// that [the assurance model](../../../../docs/spec/assurance-model.md)'s promotion machinery runs on.
    FalsePositive,
    /// The finding is right, and tolerated for now.
    AcceptedDeviation,
}

impl Reason {
    pub fn name(self) -> &'static str {
        match self {
            Reason::FalsePositive => "false_positive",
            Reason::AcceptedDeviation => "accepted_deviation",
        }
    }

    fn read(text: &str) -> Option<Self> {
        match text {
            "false_positive" => Some(Reason::FalsePositive),
            "accepted_deviation" => Some(Reason::AcceptedDeviation),
            _ => None,
        }
    }
}

/// How much of a document one directive covers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Extent {
    /// The whole document.
    File,
    /// One block, as a line range that a finding's line falls inside.
    Block { from: usize, to: usize },
    /// One sentence, as the `(line, column)` it starts at and the one it ends
    /// at. A finding's position falls inside it or does not.
    Sentence {
        from: (usize, usize),
        to: (usize, usize),
    },
}

impl Extent {
    fn covers(self, line: usize, column: usize) -> bool {
        match self {
            Extent::File => true,
            // A finding with no line is a finding about the document rather
            // than about a place in it, and a block-scoped directive is a
            // statement about a place. So it does not reach one.
            Extent::Block { from, to } => line >= from && line <= to && line > 0,
            // The same holds for a sentence, with no separate test: a sentence
            // starts on line 1 or later, so a finding on line 0 sorts before
            // it. Tuples compare line first, then column, which is the order
            // of positions in a file.
            Extent::Sentence { from, to } => (line, column) >= from && (line, column) <= to,
        }
    }
}

/// What became of one directive over one run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    /// In force, and it hid at least one finding.
    Applied,
    /// In force, and no finding matched it.
    Unused,
    /// Past its expiry. The findings it names are reported.
    Expired,
}

/// One directive this run read.
#[derive(Clone, Debug)]
pub struct Suppression {
    /// The document that carries the directive, which is also the only
    /// document it can act on.
    pub path: String,
    /// The shelf that document sits on, for the concentration report. `None`
    /// where the census recorded no shelf, which no typed row does.
    pub shelf: Option<String>,
    pub rule: String,
    pub extent: Extent,
    /// The line the directive itself is written on.
    pub line: usize,
    pub until: Date,
    pub reason: Reason,
    /// Free prose, and the one field nothing counts.
    pub note: String,
    /// The findings this directive hid, in the order the runner met them.
    ///
    /// The findings themselves rather than a count of them. [The check layer](../../../../docs/spec/check-layer.md) asks the
    /// runner to record "exactly what it filtered", and a count is not that:
    /// a reader of the report gets a number either way, and a
    /// [CI adapter](../../adapter/src/lib.rs) that has to show a suppressed
    /// finding as suppressed rather than as absent needs the finding. Empty for
    /// a directive that is unused or expired.
    pub hid: Vec<Finding>,
    pub state: State,
    /// The pair of corpora an entry of the repository file covers, each as a
    /// path from the git top level, and `None` for a directive. Such an entry
    /// acts on a finding about that pair and on no document: `path` is the
    /// repository file, and `extent` is not read.
    pub between: Option<[String; 2]>,
}

/// A directive this engine could not read, and why.
#[derive(Clone, Debug)]
pub struct Refused {
    pub path: String,
    pub line: usize,
    pub why: String,
}

/// Every directive of one run, and what became of each.
#[derive(Clone, Debug, Default)]
pub struct Inventory {
    pub suppressions: Vec<Suppression>,
    pub refused: Vec<Refused>,
}

/// The prefix that makes a comment a directive rather than a comment.
const MARKER: &str = "headwater";

/// Every directive the corpus declares, in census order.
///
/// A directive is read in the set of files the link rules read: each
/// classified document, which is each `typed` census row, and each path a
/// language regime lists outside the corpus root ([HW-DR-0177](../../../../docs/decisions/0177-a-rule-reads-the-links-and-the-directives-of-a-classified-document-only.md)).
/// A directive in an untyped or generated file under the root is not read, so
/// it suppresses nothing and is not refused. Before #1983 one untyped file had
/// its directives honored when it had front matter, and its twin with none did
/// not.
///
/// It reads the documents the census already parsed, for the reason every
/// phase after the walk does: a second read of one corpus can disagree with the
/// first, and here the disagreement would be a directive that one pass honored
/// and the other did not.
///
/// A directive on a line of `regions`, the lines a projection fills from other
/// documents ([`region_lines`]), is not read. It is a copy of a directive its
/// source carries, and read here a copied `scope=file` directive would
/// suppress findings in the prose the author wrote around the region
/// (HW-DR-0181).
pub fn declared(
    census: &Census,
    rules: &[&'static str],
    regions: &RegionLines,
) -> (Vec<Suppression>, Vec<Refused>) {
    let mut found = Vec::new();
    let mut refused = Vec::new();
    for row in &census.rows {
        let Some(document) = &row.document else {
            continue;
        };
        let Classification::Typed { derivation, .. } = &row.outcome else {
            continue;
        };
        let shelf = derivation.steps.iter().find_map(|step| match step {
            Step::ShelfMatched { shelf, .. } => Some(shelf.clone()),
            _ => None,
        });
        let (mut here, mut unread) = (Vec::new(), Vec::new());
        scan(document, &row.path, shelf, rules, &mut here, &mut unread);
        if let Some(lines) = regions.get(&row.path) {
            let inside = |line: usize| lines.iter().any(|range| range.contains(&line));
            here.retain(|suppression| !inside(suppression.line));
            unread.retain(|refused| !inside(refused.line));
        }
        found.extend(here);
        refused.extend(unread);
    }
    // A path a language regime lists outside the corpus root carries its
    // directives as a document under the root does, so an exception to one of
    // the three rules that read it is written where a reader meets it. It has
    // no shelf, so a directive there can scope to its file or its block only.
    for row in &census.outside.rows {
        let Some(document) = &row.document else {
            continue;
        };
        scan(document, &row.path, None, rules, &mut found, &mut refused);
    }
    (found, refused)
}

/// The lines of each file that a projection fills from other documents, by
/// path: for each region of [`crate::context::Context::regions`] that the
/// file holds well formed, the lines between its two marker lines, the marker
/// lines excluded (HW-DR-0181). A region the file does not hold has no lines
/// here, so every rule reads the file as its author wrote it, and
/// `headwater generate` reports the region.
pub type RegionLines = std::collections::BTreeMap<String, Vec<std::ops::Range<usize>>>;

/// See [`RegionLines`].
pub fn region_lines(
    census: &Census,
    regions: &std::collections::BTreeMap<String, Vec<String>>,
) -> RegionLines {
    let mut out = RegionLines::new();
    if regions.is_empty() {
        return out;
    }
    for row in &census.rows {
        let Some(names) = regions.get(&row.path) else {
            continue;
        };
        let Some(document) = &row.document else {
            continue;
        };
        let Some((body, opens)) = document.body_source() else {
            continue;
        };
        // The line of a byte of the body: counted from the last block that
        // opens at or before it, whose line the parse recorded. The opening
        // marker is a block before every byte of its region.
        let line_of = |at: usize| -> Option<usize> {
            let block = document.body.blocks.iter().rev().find(|block| {
                block
                    .span
                    .start
                    .offset
                    .checked_sub(opens)
                    .is_some_and(|start| start <= at)
            })?;
            let start = block.span.start.offset - opens;
            Some(block.span.start.line + body.get(start..at)?.matches('\n').count())
        };
        for name in names {
            let Ok(range) =
                headwater_graph::anchors::region_range(body.as_bytes(), &row.path, name)
            else {
                continue;
            };
            if let (Some(from), Some(to)) = (line_of(range.start), line_of(range.end)) {
                out.entry(row.path.clone()).or_default().push(from..to);
            }
        }
    }
    out
}

/// Every directive in one document's body.
fn scan(
    document: &headwater_doc::Document,
    path: &str,
    shelf: Option<String>,
    rules: &[&'static str],
    found: &mut Vec<Suppression>,
    refused: &mut Vec<Refused>,
) {
    // Segmented on the first directive that names a sentence scope, and kept
    // for the rest of the document. Most documents hold none, and they pay
    // nothing for this.
    let mut sentences: Option<Vec<headwater_doc::sentences::Sentence>> = None;
    for (at, block) in document.body.blocks.iter().enumerate() {
        for run in comments(block) {
            let Some(directive) = directive(run.text.trim()) else {
                continue;
            };
            let line = block.span.start.line;
            let sentence = match names_sentence_scope(&directive) {
                true => {
                    let sentences = sentences.get_or_insert_with(|| document.body.sentences());
                    sentence_before(sentences, block, run)
                }
                false => None,
            };
            match read(
                &directive,
                path,
                shelf.clone(),
                line,
                extent(document.body.blocks.as_slice(), at, block),
                sentence,
                rules,
            ) {
                Ok(suppression) => found.push(suppression),
                Err(why) => refused.push(Refused {
                    path: path.to_string(),
                    line,
                    why,
                }),
            }
        }
    }
}

/// The rules an entry of the repository file may name: the ones whose
/// finding is about a pair of corpora.
pub const BETWEEN: [&str; 1] = [crate::corpora::CLASH];

/// Every `allow:` entry of the repository file, read as a directive is.
///
/// An entry that does not read suppresses nothing and is refused with the
/// sentence the inventory prints, for the reason the module comment gives
/// for a directive.
pub fn repository(
    entries: &[crate::corpora::Allow],
    rules: &[&'static str],
) -> (Vec<Suppression>, Vec<Refused>) {
    let mut found = Vec::new();
    let mut refused = Vec::new();
    for entry in entries {
        match entry_read(entry, rules) {
            Ok(suppression) => found.push(suppression),
            Err(why) => refused.push(Refused {
                path: crate::corpora::FILE.to_string(),
                line: entry.line,
                why,
            }),
        }
    }
    (found, refused)
}

fn entry_read(
    entry: &crate::corpora::Allow,
    rules: &[&'static str],
) -> Result<Suppression, String> {
    let rule = entry
        .rule
        .clone()
        .ok_or("it names no rule, so `rule:` is missing")?;
    if !rules.contains(&rule.as_str()) {
        return Err(format!("no rule of this engine is named `{rule}`"));
    }
    if !BETWEEN.contains(&rule.as_str()) {
        return Err(format!(
            "`{rule}` reports no pair of corpora, and an entry of this file covers one pair. \
             Write a directive in the document that carries the finding"
        ));
    }
    let [one, other] = entry.between.as_slice() else {
        return Err(format!(
            "`between:` names {} corpora, and an entry covers one pair",
            entry.between.len()
        ));
    };
    let pair = sorted_pair(one, other);
    if pair[0] == pair[1] {
        return Err(format!("`between:` names `{}` twice", pair[0]));
    }
    let until = entry
        .until
        .clone()
        .ok_or("it states no expiry, so `until:` is missing")?;
    let until = Date::parse(&until)
        .ok_or_else(|| format!("`until: {until}` is not a date written `YYYY-MM-DD`"))?;
    let reason = entry
        .reason
        .clone()
        .ok_or("it states no reason, so `reason:` is missing")?;
    let reason = Reason::read(&reason).ok_or_else(|| {
        format!("`reason: {reason}` is neither `false_positive` nor `accepted_deviation`")
    })?;
    Ok(Suppression {
        path: crate::corpora::FILE.to_string(),
        shelf: None,
        rule,
        extent: Extent::File,
        line: entry.line,
        until,
        reason,
        note: entry.note.clone(),
        hid: Vec::new(),
        state: State::Unused,
        between: Some(pair),
    })
}

/// A pair in the one order the comparison uses.
fn sorted_pair(one: &str, other: &str) -> [String; 2] {
    let (one, other) = (crate::corpora::normal(one), crate::corpora::normal(other));
    match one <= other {
        true => [one, other],
        false => [other, one],
    }
}

/// Apply every directive to the findings of one run.
///
/// The findings that survive come back in the order they arrived, and the
/// inventory holds what each directive did. Nothing here reads a check and
/// nothing here writes a cache: see the module comment for why both matter.
pub fn apply(
    findings: Vec<Finding>,
    suppressions: Vec<Suppression>,
    refused: Vec<Refused>,
    now: Date,
) -> (Vec<Finding>, Inventory) {
    apply_between(findings, suppressions, refused, now, &[])
}

/// [`apply`], with the pair of corpora each finding of a repository rule is
/// about. An entry of the repository file hides a finding that `pairs` puts
/// on the pair the entry names, and a directive never reads `pairs`.
pub fn apply_between(
    findings: Vec<Finding>,
    mut suppressions: Vec<Suppression>,
    refused: Vec<Refused>,
    now: Date,
    pairs: &[crate::corpora::Pair],
) -> (Vec<Finding>, Inventory) {
    for suppression in &mut suppressions {
        // Expiry is decided once, against the injected clock, before any
        // finding is compared. A directive that lapsed is not a directive.
        if suppression.until < now {
            suppression.state = State::Expired;
        }
    }

    let mut kept = Vec::with_capacity(findings.len());
    for finding in findings {
        let hit = suppressions.iter_mut().find(|suppression| {
            suppression.state != State::Expired
                && suppression.rule == finding.rule
                && match &suppression.between {
                    None => {
                        suppression.path == finding.path
                            && suppression.extent.covers(finding.line, finding.column)
                    }
                    Some(between) => pairs.iter().any(|pair| {
                        pair.rule == finding.rule
                            && pair.message == finding.message
                            && sorted_pair(&pair.between[0], &pair.between[1]) == *between
                    }),
                }
        });
        match hit {
            Some(suppression) => {
                suppression.hid.push(finding);
                suppression.state = State::Applied;
            }
            None => kept.push(finding),
        }
    }

    (
        kept,
        Inventory {
            suppressions,
            refused,
        },
    )
}

impl Inventory {
    fn of(&self, state: State) -> impl Iterator<Item = &Suppression> {
        self.suppressions
            .iter()
            .filter(move |suppression| suppression.state == state)
    }

    /// Findings this run did not report because an author suppressed them.
    pub fn hidden(&self) -> usize {
        self.suppressions
            .iter()
            .map(|suppression| suppression.hid.len())
            .sum()
    }

    /// Every finding this run filtered, with the directive that filtered it.
    ///
    /// In the order the directives were read, which is census order, and within
    /// one directive in the order the runner met the findings. That is the one
    /// order [`crate::finding::sorted`] already put them in, so a consumer that
    /// interleaves these with [`crate::Run::findings`] sorts the union rather
    /// than trusting either sequence.
    pub fn hidden_findings(&self) -> Vec<(&Finding, &Suppression)> {
        self.suppressions
            .iter()
            .flat_map(|suppression| {
                suppression
                    .hid
                    .iter()
                    .map(move |finding| (finding, suppression))
            })
            .collect()
    }

    /// Counts by whatever key `by` reads, largest first and then by name, so
    /// that the rule or the shelf that collects exemptions is the first line a
    /// reader meets.
    fn grouped<'a>(
        &'a self,
        by: impl Fn(&'a Suppression) -> Option<&'a str>,
    ) -> Vec<(&'a str, usize)> {
        let mut groups: Vec<(&str, usize)> = Vec::new();
        for suppression in self.of(State::Applied) {
            let Some(key) = by(suppression) else {
                continue;
            };
            match groups.iter_mut().find(|(known, _)| *known == key) {
                Some((_, count)) => *count += suppression.hid.len(),
                None => groups.push((key, suppression.hid.len())),
            }
        }
        groups.sort_by(|(left, one), (right, two)| two.cmp(one).then(left.cmp(right)));
        groups
    }

    /// Suppressed findings per rule.
    pub fn by_rule(&self) -> Vec<(&str, usize)> {
        self.grouped(|suppression| Some(suppression.rule.as_str()))
    }

    /// Suppressed findings per shelf, which is the concentration [authoring and lifecycle](../../../../docs/spec/authoring-and-lifecycle.md) asks
    /// for: a shelf that collects exemptions is a shelf whose kind assignment
    /// is wrong.
    pub fn by_shelf(&self) -> Vec<(&str, usize)> {
        self.grouped(|suppression| suppression.shelf.as_deref())
    }

    /// Suppressed findings per reason, in the order [the assurance model](../../../../docs/spec/assurance-model.md) lists them, and
    /// only for a reason that has one. This is the count that the promotion
    /// machinery reads.
    pub fn by_reason(&self) -> Vec<(Reason, usize)> {
        [Reason::FalsePositive, Reason::AcceptedDeviation]
            .into_iter()
            .map(|reason| {
                (
                    reason,
                    self.of(State::Applied)
                        .filter(|suppression| suppression.reason == reason)
                        .map(|suppression| suppression.hid.len())
                        .sum(),
                )
            })
            .filter(|(_, count)| *count > 0)
            .collect()
    }

    /// Whether this run has anything to say about suppression at all.
    pub fn is_empty(&self) -> bool {
        self.suppressions.is_empty() && self.refused.is_empty()
    }

    /// The inventory as text, for the coverage report.
    ///
    /// Counts only. A directive's note is prose that an author wrote for
    /// another author, and it belongs where it is written.
    ///
    /// The header line and the count line print whether or not this run read
    /// a single directive. A section that vanishes at zero is a section a
    /// reader — or a script grepping this report, which is exactly what
    /// `tools/site/refresh-figures.sh` does — cannot tell from a report that never
    /// ran. Zero suppressions is news too, and it is the news
    /// `is_empty` used to spend on printing nothing at all.
    ///
    /// The count line gives the directives that hid a finding and the
    /// directives read, in one form whether or not the two are equal (#2616).
    /// The second is the sum of the first, the expired and the unused. A
    /// refused directive did not read, and it has a line of its own.
    pub fn render(&self) -> String {
        use std::fmt::Write;
        let mut out = String::new();
        out.push_str("suppressions\n");
        let _ = writeln!(
            out,
            "  {} findings hidden by {} of {} directives read",
            self.hidden(),
            self.of(State::Applied).count(),
            self.suppressions.len()
        );
        // At zero, a reader who meets a finding to keep has no way to learn
        // the form of a directive from this report, so it names where the
        // form is shown (#1984). A directive that hid a finding says that the
        // reader already writes them, and the line stays out.
        if self.of(State::Applied).count() == 0 {
            out.push_str("  `headwater help check` shows the directive that hides a finding\n");
        }
        for (reason, count) in self.by_reason() {
            let _ = writeln!(out, "  {count:5} {}", reason.name());
        }
        for (rule, count) in self.by_rule() {
            let _ = writeln!(out, "  {count:5} of {rule}");
        }
        // The concentration. One shelf is no concentration, and the line is
        // still printed: a reader who has to ask whether the report ran cannot
        // read a silence as an answer.
        for (shelf, count) in self.by_shelf() {
            let _ = writeln!(out, "  {count:5} on the shelf {shelf}");
        }
        for state in [State::Expired, State::Unused] {
            let count = self.of(state).count();
            if count > 0 {
                let _ = match state {
                    State::Expired => writeln!(
                        out,
                        "  {count:5} expired, and the findings they named are reported"
                    ),
                    State::Unused => writeln!(out, "  {count:5} matched no finding"),
                    State::Applied => Ok(()),
                };
            }
        }
        // The reason quotes the directive, which a document supplies (#2442).
        for refused in &self.refused {
            let _ = writeln!(
                out,
                "  {}:{} suppresses nothing: {}",
                visible(&refused.path),
                refused.line,
                visible(&refused.why)
            );
        }
        out
    }
}

/// The comments one block carries, whether it is a comment of its own or one
/// written inside a paragraph.
///
/// Raw HTML reaches the parse either as its own block or as a run of
/// [`headwater_doc::body::Ownership::Code`] inside the block it interrupts, and
/// a directive is legitimate in both places. See
/// [`headwater_doc::body`] for why the parser keeps it at all.
///
/// Each comment comes back as its run, because a sentence-scoped directive
/// reads where in the block the comment sits.
fn comments(block: &Block) -> impl Iterator<Item = &Run> {
    block
        .runs
        .iter()
        // Filtered before anything is owned. This runs over every run of text
        // in the corpus, and a `String` per run is the whole cost of a scan
        // that ends up reading two comments.
        .filter(|run| {
            let text = run.text.trim();
            text.starts_with("<!--") && text.ends_with("-->")
        })
}

/// Whether a directive's fields name `scope=sentence`, read the way [`read`]
/// reads them: one token per field, up to `note=`, which runs to the end.
fn names_sentence_scope(directive: &str) -> bool {
    directive
        .split_whitespace()
        .take_while(|token| !token.starts_with("note="))
        .any(|token| token == "scope=sentence")
}

/// The sentence a `scope=sentence` directive written as `comment` inside
/// `block` covers: the last sentence of the block that starts before the
/// comment does. `None` when no sentence of the block starts before it, which
/// is a comment that opens its block or stands alone.
fn sentence_before(
    sentences: &[headwater_doc::sentences::Sentence],
    block: &Block,
    comment: &Run,
) -> Option<Extent> {
    let within = block.span.start.offset..comment.span.start.offset;
    sentences
        .iter()
        .filter(|sentence| within.contains(&sentence.span.start.offset))
        .max_by_key(|sentence| sentence.span.start.offset)
        .map(|sentence| Extent::Sentence {
            from: (sentence.span.start.line, sentence.span.start.col),
            to: (sentence.span.end.line, sentence.span.end.col),
        })
}

/// The inside of a comment, when it is one of ours.
fn directive(comment: &str) -> Option<String> {
    let inside = comment
        .strip_prefix("<!--")?
        .strip_suffix("-->")?
        .trim()
        .to_string();
    let rest = inside.strip_prefix(MARKER)?;
    // A region marker of HW-DR-0126 is not a directive. It opens with the
    // same word and a `:`, and read as a directive it would be refused for a
    // field it never meant to carry.
    if let Some(after) = rest.strip_prefix(':') {
        let marker = ["region", "endregion"].iter().any(|token| {
            after
                .strip_prefix(token)
                .is_some_and(|tail| tail.starts_with([' ', '\t']))
        });
        if marker {
            return None;
        }
    }
    // `headwater` and `headwaters` are different words, and a comment that
    // begins with the second is not a directive that lost a field.
    match rest.starts_with([' ', ':']) {
        true => Some(rest.trim_start_matches([' ', ':']).to_string()),
        false => None,
    }
}

/// What a block-scoped directive covers.
///
/// A comment inside a block covers that block. A comment that is a block of its
/// own covers the block after it, which is the only reading that makes a
/// standalone hatch above a paragraph mean anything.
fn extent(blocks: &[Block], at: usize, block: &Block) -> Extent {
    let alone = matches!(block.kind, BlockKind::Html);
    let covered = match alone {
        true => blocks.get(at + 1).unwrap_or(block),
        false => block,
    };
    Extent::Block {
        from: covered.span.start.line,
        to: covered.span.end.line,
    }
}

/// One directive, read. `Err` carries the sentence the inventory prints.
fn read(
    directive: &str,
    path: &str,
    shelf: Option<String>,
    line: usize,
    block: Extent,
    sentence: Option<Extent>,
    rules: &[&'static str],
) -> Result<Suppression, String> {
    let mut allow: Option<String> = None;
    let mut scope: Option<String> = None;
    let mut until: Option<String> = None;
    let mut reason: Option<String> = None;
    let mut note = String::new();

    let mut rest = directive;
    loop {
        let current = rest.trim_start();
        if current.is_empty() {
            break;
        }
        // One token, then the key inside it. Splitting the token off first is
        // what makes `allow=x file until=y` report the bare word rather than a
        // field name with a space in it.
        let (token, tail) = match current.split_once(char::is_whitespace) {
            Some((token, tail)) => (token, tail),
            None => (current, ""),
        };
        let Some((key, value)) = token.split_once('=') else {
            return Err(format!("`{token}` is not `key=value`"));
        };
        // The note runs to the end, because it is prose and prose holds
        // spaces. Every other value is one word.
        if key == "note" {
            note = current[key.len() + 1..].trim().to_string();
            break;
        }
        let slot = match key {
            "allow" => &mut allow,
            "scope" => &mut scope,
            "until" => &mut until,
            "reason" => &mut reason,
            other => return Err(format!("`{other}` is not a field of a suppression")),
        };
        if slot.is_some() {
            return Err(format!("`{key}` is written twice"));
        }
        *slot = Some(value.to_string());
        rest = tail;
    }

    let allow = allow.ok_or("it names no rule, so `allow=` is missing")?;
    if !rules.contains(&allow.as_str()) {
        return Err(format!("no rule of this engine is named `{allow}`"));
    }
    let extent = match scope.as_deref() {
        Some("file") => Extent::File,
        Some("block") => block,
        Some("sentence") => sentence.ok_or(
            "`scope=sentence` covers the sentence before the comment in its block, and none comes before it",
        )?,
        Some(other) => {
            return Err(format!(
                "`scope={other}` is not `file`, `block` or `sentence`"
            ));
        }
        None => return Err("it states no scope, so `scope=` is missing".to_string()),
    };
    let until = until.ok_or("it states no expiry, so `until=` is missing")?;
    let until = Date::parse(&until)
        .ok_or_else(|| format!("`until={until}` is not a date written `YYYY-MM-DD`"))?;
    let reason = reason.ok_or("it states no reason, so `reason=` is missing")?;
    let reason = Reason::read(&reason).ok_or_else(|| {
        format!("`reason={reason}` is neither `false_positive` nor `accepted_deviation`")
    })?;

    Ok(Suppression {
        path: path.to_string(),
        shelf,
        rule: allow,
        extent,
        line,
        until,
        reason,
        note,
        hid: Vec::new(),
        state: State::Unused,
        between: None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::finding::Severity;

    /// The rules a directive may name, which is the engine's own list rather
    /// than a copy of two of it. A test that carried its own names would pass
    /// after a rule was renamed and the refusal message went stale.
    const RULES: [&str; crate::RULES.len()] = crate::RULES;

    fn day(text: &str) -> Date {
        Date::parse(text).expect("a date")
    }

    /// The sentence [`one`] hands a directive: line 5 from column 1 to 40.
    const SENTENCE: Extent = Extent::Sentence {
        from: (5, 1),
        to: (5, 40),
    };

    fn one(text: &str) -> Result<Suppression, String> {
        one_with(text, Some(SENTENCE))
    }

    fn one_with(text: &str, sentence: Option<Extent>) -> Result<Suppression, String> {
        read(
            &directive(text).expect("a directive"),
            "a.md",
            Some("specification".to_string()),
            3,
            Extent::Block { from: 5, to: 7 },
            sentence,
            &RULES,
        )
    }

    /// Every directive in `body`, scanned as [`scan`] scans a document.
    fn scanned(body: &str) -> (Vec<Suppression>, Vec<Refused>) {
        let document = headwater_doc::parse_prose(body).expect("the body parses");
        let (mut found, mut refused) = (Vec::new(), Vec::new());
        scan(&document, "a.md", None, &RULES, &mut found, &mut refused);
        (found, refused)
    }

    /// A finding of `rule` at `line` and `column` of `a.md`.
    fn at(rule: &'static str, line: usize, column: usize) -> Finding {
        Finding {
            column,
            ..finding(rule, line)
        }
    }

    /// The column, one-based, at which `needle` first appears in `line`.
    fn column(line: &str, needle: &str) -> usize {
        line.find(needle).expect("the needle is in the line") + 1
    }

    const VOICE: &str = "voice.forbidden_construction";

    /// A sentence-scoped directive, written as a comment in a paragraph.
    const HATCH: &str = "<!-- headwater allow=voice.forbidden_construction scope=sentence \
                         until=2099-12-31 reason=false_positive -->";

    fn finding(rule: &'static str, line: usize) -> Finding {
        Finding {
            rule,
            severity: Severity::Warn,
            obligation: None,
            path: "a.md".to_string(),
            line,
            column: 1,
            message: "a message".to_string(),
            remediation: "do the thing".to_string(),
            patch: None,
        }
    }

    #[test]
    fn a_directive_reads_its_four_fields_in_any_order() {
        let read = one(
            "<!-- headwater reason=false_positive allow=language.controlled.not_met \
             until=2027-01-01 scope=file note=it is a list of citations -->",
        )
        .expect("it reads");
        assert_eq!(read.rule, "language.controlled.not_met");
        assert_eq!(read.extent, Extent::File);
        assert_eq!(read.until, day("2027-01-01"));
        assert_eq!(read.reason, Reason::FalsePositive);
        assert_eq!(read.note, "it is a list of citations");
    }

    /// A comment that is not ours is not a directive, and a word that merely
    /// starts with the marker is not either.
    #[test]
    fn only_our_comments_are_directives() {
        assert!(directive("<!-- a note to a reader -->").is_none());
        assert!(directive("<!-- headwaters allow=x -->").is_none());
        assert!(directive("<!-- ste-lint: allow sentence-length -->").is_none());
        assert!(directive("<!-- headwater: allow=x -->").is_some());
    }

    /// Every way a directive can fail to read, and each one suppresses nothing.
    ///
    /// The typo case is the one this list exists for. An author who mistypes a
    /// rule name and believes the finding is handled is worse off than one who
    /// wrote nothing, so the engine says so rather than ignoring the line.
    #[test]
    fn a_directive_this_engine_cannot_read_suppresses_nothing() {
        for (text, expected) in [
            (
                "<!-- headwater allow=language.controled.not_met scope=file until=2027-01-01 \
                 reason=false_positive -->",
                "no rule of this engine is named `language.controled.not_met`",
            ),
            (
                "<!-- headwater scope=file until=2027-01-01 reason=false_positive -->",
                "it names no rule, so `allow=` is missing",
            ),
            (
                "<!-- headwater allow=voice.forbidden_construction until=2027-01-01 \
                 reason=false_positive -->",
                "it states no scope, so `scope=` is missing",
            ),
            (
                "<!-- headwater allow=voice.forbidden_construction scope=paragraph \
                 until=2027-01-01 reason=false_positive -->",
                "`scope=paragraph` is not `file`, `block` or `sentence`",
            ),
            (
                "<!-- headwater allow=voice.forbidden_construction scope=file \
                 reason=false_positive -->",
                "it states no expiry, so `until=` is missing",
            ),
            (
                "<!-- headwater allow=voice.forbidden_construction scope=file until=soon \
                 reason=false_positive -->",
                "`until=soon` is not a date written `YYYY-MM-DD`",
            ),
            (
                "<!-- headwater allow=voice.forbidden_construction scope=file until=2027-01-01 -->",
                "it states no reason, so `reason=` is missing",
            ),
            (
                "<!-- headwater allow=voice.forbidden_construction scope=file until=2027-01-01 \
                 reason=it-is-fine -->",
                "`reason=it-is-fine` is neither `false_positive` nor `accepted_deviation`",
            ),
            (
                "<!-- headwater allow=voice.forbidden_construction scope=file until=2027-01-01 \
                 reason=false_positive expires=never -->",
                "`expires` is not a field of a suppression",
            ),
            (
                "<!-- headwater allow=voice.forbidden_construction scope=file scope=block \
                 until=2027-01-01 reason=false_positive -->",
                "`scope` is written twice",
            ),
            (
                "<!-- headwater allow=voice.forbidden_construction file until=2027-01-01 -->",
                "`file` is not `key=value`",
            ),
        ] {
            assert_eq!(one(text).expect_err("it is refused"), expected);
        }
    }

    /// A file-scoped directive reaches every finding of its rule in its file,
    /// and no finding of another rule or another file.
    #[test]
    fn a_file_scoped_directive_covers_the_document_and_nothing_else() {
        let mut elsewhere = finding("language.controlled.not_met", 40);
        elsewhere.path = "b.md".to_string();
        let (kept, inventory) = apply(
            vec![
                finding("language.controlled.not_met", 6),
                finding("language.controlled.not_met", 90),
                finding("voice.forbidden_construction", 6),
                elsewhere,
            ],
            vec![one(
                "<!-- headwater allow=language.controlled.not_met scope=file until=2027-01-01 \
                 reason=accepted_deviation -->",
            )
            .expect("it reads")],
            Vec::new(),
            day("2026-08-12"),
        );
        assert_eq!(kept.len(), 2);
        assert_eq!(inventory.hidden(), 2);
        assert_eq!(inventory.by_reason(), vec![(Reason::AcceptedDeviation, 2)]);
        assert_eq!(inventory.by_shelf(), vec![("specification", 2)]);
    }

    /// A block-scoped directive reaches the lines of its block and stops.
    #[test]
    fn a_block_scoped_directive_covers_its_block_alone() {
        let (kept, inventory) = apply(
            vec![
                finding("language.controlled.not_met", 5),
                finding("language.controlled.not_met", 7),
                finding("language.controlled.not_met", 8),
            ],
            vec![one(
                "<!-- headwater allow=language.controlled.not_met scope=block until=2027-01-01 \
                 reason=false_positive -->",
            )
            .expect("it reads")],
            Vec::new(),
            day("2026-08-12"),
        );
        assert_eq!(kept.len(), 1);
        assert_eq!(kept[0].line, 8);
        assert_eq!(inventory.hidden(), 2);
    }

    /// `scope=sentence` reads, and takes the sentence extent it is handed.
    #[test]
    fn a_sentence_scoped_directive_reads_its_sentence() {
        let read = one(HATCH).expect("it reads");
        assert_eq!(read.extent, SENTENCE);
    }

    /// With no sentence before the comment, a sentence-scoped directive is
    /// refused rather than read as covering nothing, so the inventory says so.
    #[test]
    fn a_sentence_scoped_directive_with_no_sentence_before_it_is_refused() {
        assert_eq!(
            one_with(HATCH, None).expect_err("it is refused"),
            "`scope=sentence` covers the sentence before the comment in its block, and none comes before it"
        );
        // The other scopes do not read the sentence at all.
        let block = one_with(
            "<!-- headwater allow=voice.forbidden_construction scope=block until=2099-12-31 \
             reason=false_positive -->",
            None,
        )
        .expect("a block directive reads");
        assert_eq!(block.extent, Extent::Block { from: 5, to: 7 });
    }

    /// A sentence-scoped directive reaches a finding inside its sentence and
    /// none outside it, on the same line included. A block on that line would
    /// reach all of them, which is the difference this scope exists for.
    #[test]
    fn a_sentence_scoped_directive_covers_its_sentence_alone() {
        let (kept, inventory) = apply(
            vec![
                at(VOICE, 5, 1),
                at(VOICE, 5, 40),
                at(VOICE, 5, 41),
                at(VOICE, 4, 1),
                at(VOICE, 0, 0),
            ],
            vec![one(HATCH).expect("it reads")],
            Vec::new(),
            day("2026-08-12"),
        );
        assert_eq!(inventory.hidden(), 2);
        let left: Vec<_> = kept.iter().map(|f| (f.line, f.column)).collect();
        assert_eq!(left, vec![(5, 41), (4, 1), (0, 0)]);
    }

    /// The comment written after a sentence covers that sentence, and the
    /// sentence after the comment starts at the comment and stays checked.
    #[test]
    fn a_trailing_comment_covers_the_sentence_before_it_and_not_the_one_after() {
        let line = format!("An item no longer holds. {HATCH} The record no longer names it.");
        let (found, refused) = scanned(&line);
        assert!(refused.is_empty(), "{refused:?}");
        let (kept, inventory) = apply(
            vec![at(VOICE, 1, 1), at(VOICE, 1, column(&line, "<!--"))],
            found,
            Vec::new(),
            day("2026-08-12"),
        );
        assert_eq!(inventory.hidden(), 1);
        assert_eq!(kept.len(), 1);
        assert_eq!(kept[0].column, column(&line, "<!--"));
    }

    /// Between three sentences, the comment covers the middle one it follows,
    /// and neither the first nor the third.
    #[test]
    fn a_comment_between_three_sentences_covers_the_one_before_it() {
        let line = format!("One stays. Two goes. {HATCH} Three stays.");
        let (found, refused) = scanned(&line);
        assert!(refused.is_empty(), "{refused:?}");
        let (kept, inventory) = apply(
            vec![
                at(VOICE, 1, 1),
                at(VOICE, 1, column(&line, "Two")),
                at(VOICE, 1, column(&line, "<!--")),
            ],
            found,
            Vec::new(),
            day("2026-08-12"),
        );
        assert_eq!(inventory.hidden(), 1);
        let left: Vec<_> = kept.iter().map(|f| f.column).collect();
        assert_eq!(left, vec![1, column(&line, "<!--")]);
    }

    /// Two directives in one block each cover the sentence before their own
    /// comment. Swapping which sentence each follows swaps what each covers.
    #[test]
    fn two_comments_in_one_block_each_cover_their_own_sentence() {
        let line = format!("One goes. {HATCH} Two stays. Three goes. {HATCH} Four stays.");
        let (found, refused) = scanned(&line);
        assert!(refused.is_empty(), "{refused:?}");
        assert_eq!(found.len(), 2);
        let first = column(&line, "<!--");
        let second = line.rfind("<!--").expect("a second comment") + 1;
        let starts: Vec<_> = found
            .iter()
            .map(|suppression| match suppression.extent {
                Extent::Sentence { from, .. } => from,
                other => panic!("a sentence extent: {other:?}"),
            })
            .collect();
        assert_eq!(starts, vec![(1, 1), (1, column(&line, "Three"))]);
        let (kept, inventory) = apply(
            vec![
                at(VOICE, 1, 1),
                at(VOICE, 1, first),
                at(VOICE, 1, column(&line, "Three")),
                at(VOICE, 1, second),
            ],
            found,
            Vec::new(),
            day("2026-08-12"),
        );
        assert_eq!(inventory.hidden(), 2);
        let left: Vec<_> = kept.iter().map(|f| f.column).collect();
        assert_eq!(left, vec![first, second]);
    }

    /// A comment that opens its block, and a comment that stands alone as a
    /// block, have no sentence before them in their block, so each is refused.
    /// The sentence of an earlier block does not count. A paragraph cannot
    /// open with a comment, nor can a list item, because CommonMark reads that
    /// line as raw HTML, so the opening case is a heading.
    #[test]
    fn a_comment_with_no_sentence_before_it_in_its_block_is_refused() {
        for body in [
            format!("An earlier paragraph.\n\n## {HATCH} The record no longer names it"),
            format!("An earlier paragraph.\n\n{HATCH}\n\nThe record no longer names it."),
        ] {
            let (found, refused) = scanned(&body);
            assert!(found.is_empty(), "{body}");
            assert_eq!(refused.len(), 1, "{body}");
            assert!(
                refused[0]
                    .why
                    .starts_with("`scope=sentence` covers the sentence before"),
                "{refused:?}"
            );
        }
    }

    /// With no space after the period the splitter does not split, so the
    /// comment sits inside one sentence and covers all of it.
    #[test]
    fn a_comment_with_no_space_before_it_covers_the_merged_sentence() {
        let line = format!("One goes.{HATCH} Two goes too.");
        let (found, refused) = scanned(&line);
        assert!(refused.is_empty(), "{refused:?}");
        assert_eq!(found.len(), 1);
        let Extent::Sentence { from, .. } = found[0].extent else {
            panic!("a sentence extent: {:?}", found[0].extent);
        };
        assert_eq!(from, (1, 1));
    }

    /// A note may mention `scope=sentence` without making the directive one.
    #[test]
    fn only_the_scope_field_names_a_sentence_scope() {
        assert!(names_sentence_scope(
            "allow=x scope=sentence until=2099-12-31 reason=false_positive"
        ));
        assert!(!names_sentence_scope(
            "allow=x scope=block until=2099-12-31 reason=false_positive note=not scope=sentence"
        ));
    }

    /// An expired directive suppresses nothing, and the inventory says which
    /// one lapsed rather than dropping it.
    #[test]
    fn an_expired_directive_returns_its_findings() {
        let (kept, inventory) = apply(
            vec![finding("language.controlled.not_met", 6)],
            vec![one(
                "<!-- headwater allow=language.controlled.not_met scope=file until=2026-08-11 \
                 reason=false_positive -->",
            )
            .expect("it reads")],
            Vec::new(),
            day("2026-08-12"),
        );
        assert_eq!(kept.len(), 1);
        assert_eq!(inventory.hidden(), 0);
        assert_eq!(inventory.of(State::Expired).count(), 1);
        assert!(inventory.render().contains("1 expired"));
    }

    /// A directive expires the day after its date, so `until` is the last day
    /// it holds rather than the first day it does not.
    #[test]
    fn a_directive_holds_on_the_day_it_names() {
        let text = "<!-- headwater allow=language.controlled.not_met scope=file until=2026-08-12 \
                    reason=false_positive -->";
        let (kept, _) = apply(
            vec![finding("language.controlled.not_met", 6)],
            vec![one(text).expect("it reads")],
            Vec::new(),
            day("2026-08-12"),
        );
        assert!(kept.is_empty());
    }

    /// A directive that matched nothing is reported rather than forgotten.
    #[test]
    fn a_directive_that_hid_nothing_is_reported_as_unused() {
        let (_, inventory) = apply(
            Vec::new(),
            vec![one(
                "<!-- headwater allow=voice.forbidden_construction scope=file until=2027-01-01 \
                 reason=false_positive -->",
            )
            .expect("it reads")],
            Vec::new(),
            day("2026-08-12"),
        );
        assert_eq!(inventory.of(State::Unused).count(), 1);
        assert!(inventory.render().contains("1 matched no finding"));
    }

    /// The count line gives three numbers, and here no two of them are equal:
    /// two findings, one directive that hid them, three directives read. A
    /// refused directive is in neither count, so 4 is a wrong third number.
    #[test]
    fn the_count_line_tells_the_directives_that_hid_from_the_directives_read() {
        let allowing = |rule: &str, until: &str| {
            one(&format!(
                "<!-- headwater allow={rule} scope=file until={until} reason=false_positive -->"
            ))
            .expect("it reads")
        };
        let (kept, inventory) = apply(
            vec![
                finding("language.controlled.not_met", 6),
                finding("language.controlled.not_met", 9),
            ],
            vec![
                allowing("language.controlled.not_met", "2027-01-01"),
                allowing("voice.forbidden_construction", "2027-01-01"),
                allowing("voice.forbidden_construction", "2026-01-01"),
            ],
            vec![Refused {
                path: "a.md".to_string(),
                line: 12,
                why: "it names no rule".to_string(),
            }],
            day("2026-08-12"),
        );
        assert!(kept.is_empty());
        let text = inventory.render();
        assert!(
            text.lines()
                .any(|line| line == "  2 findings hidden by 1 of 3 directives read"),
            "{text}"
        );
    }

    fn allow(between: &[&str], until: &str) -> crate::corpora::Allow {
        crate::corpora::Allow {
            line: 4,
            rule: Some(crate::corpora::CLASH.to_string()),
            between: between.iter().map(|at| at.to_string()).collect(),
            until: Some(until.to_string()),
            reason: Some("accepted_deviation".to_string()),
            note: "both keep the scheme".to_string(),
        }
    }

    fn clash(one: &str, other: &str) -> (Finding, crate::corpora::Pair) {
        let scheme = crate::corpora::Scheme {
            name: "decision".to_string(),
            pattern: "{namespace}-DR-{seq:04d}".to_string(),
            namespace: "HW".to_string(),
        };
        crate::corpora::clash(
            crate::corpora::Side {
                at: one,
                named: format!("the corpus `{one}`"),
                scheme: &scheme,
            },
            crate::corpora::Side {
                at: other,
                named: format!("the corpus `{other}`"),
                scheme: &scheme,
            },
        )
    }

    /// The case table of the repository file: an entry hides the pair it
    /// names and no other pair, whichever way round either is written, and
    /// the inventory lists it in each of the three states.
    #[test]
    fn an_entry_of_the_repository_file_hides_the_pair_it_names_and_no_other() {
        let (ab, ab_pair) = clash("services/a", "services/b");
        let (ac, ac_pair) = clash("services/a", "services/c");
        let pairs = [ab_pair, ac_pair];
        let (entries, refused) = repository(
            &[
                allow(&["services/b/", "./services/a"], "2027-01-01"),
                allow(&["services/a", "services/c"], "2026-01-01"),
                allow(&["services/a", "services/d"], "2027-01-01"),
            ],
            &RULES,
        );
        assert!(refused.is_empty(), "{refused:?}");
        let (kept, inventory) = apply_between(
            vec![ab.clone(), ac.clone()],
            entries,
            refused,
            day("2026-06-01"),
            &pairs,
        );
        assert_eq!(kept, vec![ac], "the expired entry returns its finding");
        let states: Vec<State> = inventory
            .suppressions
            .iter()
            .map(|suppression| suppression.state)
            .collect();
        assert_eq!(states, [State::Applied, State::Expired, State::Unused]);
        assert_eq!(inventory.suppressions[0].hid, vec![ab]);
        assert_eq!(inventory.suppressions[0].path, crate::corpora::FILE);
    }

    /// A directive in a document never hides a finding about a pair, and an
    /// entry never hides a finding that no pair is recorded for.
    #[test]
    fn an_entry_reads_the_pairs_and_a_directive_does_not() {
        let (ab, ab_pair) = clash("a", "b");
        let (entries, _) = repository(&[allow(&["a", "b"], "2027-01-01")], &RULES);
        let (kept, inventory) = apply_between(
            vec![ab.clone()],
            entries,
            Vec::new(),
            day("2026-06-01"),
            &[],
        );
        assert_eq!(
            kept,
            vec![ab.clone()],
            "no pair is recorded, so nothing is hidden"
        );
        assert_eq!(inventory.suppressions[0].state, State::Unused);

        let mut directive = one(&format!(
            "<!-- headwater allow={} scope=file until=2027-01-01 reason=false_positive -->",
            crate::corpora::CLASH
        ))
        .expect("the directive reads");
        directive.path = "docs/other.md".to_string();
        let (kept, _) = apply_between(
            vec![ab.clone()],
            vec![directive],
            Vec::new(),
            day("2026-06-01"),
            &[ab_pair],
        );
        assert_eq!(kept, vec![ab]);
    }

    #[test]
    fn an_entry_this_engine_cannot_read_suppresses_nothing() {
        let cases: Vec<(crate::corpora::Allow, &str)> = vec![
            (
                crate::corpora::Allow {
                    rule: None,
                    ..allow(&["a", "b"], "2027-01-01")
                },
                "`rule:` is missing",
            ),
            (
                crate::corpora::Allow {
                    rule: Some("corpus.identifier.clsh".to_string()),
                    ..allow(&["a", "b"], "2027-01-01")
                },
                "no rule of this engine is named",
            ),
            (
                crate::corpora::Allow {
                    rule: Some(crate::retired::RULE.to_string()),
                    ..allow(&["a", "b"], "2027-01-01")
                },
                "reports no pair of corpora",
            ),
            (allow(&["a"], "2027-01-01"), "names 1 corpora"),
            (allow(&["a", "./a/"], "2027-01-01"), "twice"),
            (
                crate::corpora::Allow {
                    until: None,
                    ..allow(&["a", "b"], "2027-01-01")
                },
                "`until:` is missing",
            ),
            (allow(&["a", "b"], "next year"), "is not a date"),
            (
                crate::corpora::Allow {
                    reason: Some("because".to_string()),
                    ..allow(&["a", "b"], "2027-01-01")
                },
                "neither `false_positive` nor `accepted_deviation`",
            ),
        ];
        for (entry, why) in cases {
            let (found, refused) = repository(std::slice::from_ref(&entry), &RULES);
            assert!(found.is_empty(), "{entry:?}");
            assert_eq!(refused.len(), 1, "{entry:?}");
            assert!(
                refused[0].why.contains(why),
                "{} lacks {why}",
                refused[0].why
            );
            assert_eq!(refused[0].line, 4);
        }
    }
}
