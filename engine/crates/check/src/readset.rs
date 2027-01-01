// SPDX-License-Identifier: Apache-2.0
//! The read set: the union of the in-scope inputs behind one run.
//!
//! [The check layer](../../../../docs/spec/check-layer.md#the-read-set-and-what-a-merge-does-to-a-verdict)
//! fixes what it is and what it is for. "The **read set** of a run is the union
//! of the in-scope inputs that produced its results. That is the content hash of
//! every document and edge that an instance read. It also holds the taxonomy
//! lock hash, the check versions, and the injected values. Every run already
//! computes it, one instance at a time. What is new is that the run reports the
//! union beside its coverage numbers."
//!
//! So this module adds no measurement. [`crate::Instance`] has carried a path
//! and a content hash per input since the cache landed, and this is the union of
//! them with the run-level components beside it.
//!
//! # What the union is for, and the one test it supports
//!
//! [Q21](../../../../docs/spec/decisions.md#q21--terminological-succession-and-validity-under-merge)
//! rules that validity is not preserved under merge: "two changes that are each
//! valid against the merge base can produce an invalid corpus, and no run
//! against either branch tip reports it". That is write skew, and a read set is
//! what a serializable database detects it with. Git holds none, which is why
//! it merges two such changes without a conflict.
//!
//! [The check layer](../../../../docs/spec/check-layer.md) rules what a gate reads, and the ruling is one test:
//! [`crate::gate`] holds the published set against a later tree, and it reads
//! **nothing that the set does not list**. That is what makes the answer cheap,
//! and it is also the limit of what the answer is worth. An input whose hash
//! moved voids the verdict. A file the set does not list is invisible to the
//! comparison, so the artifact carries, in lines of its own, every reason a
//! comparison over a list cannot decide.
//!
//! There are four such reasons and this module writes all four down.
//!
//! **A barrier.** A corpus-grained instance decides its verdict from the
//! *extent* of the census rather than from the contents of any member of it.
//! `identifier.claimed_twice` fires on the presence of a second claimant, so
//! its verdict rests on the absence of a document rather than on the bytes of
//! a listed one. No list of `(path, digest)` pairs states "and no other
//! document exists". So each such rule gets a `barrier` line, and a gate that
//! reads one reports that the verdict does not carry.
//!
//! **The clock.** A verdict is about one state of the corpus **and one day**. A
//! run that evaluated a windowed expectation a month ago says nothing about
//! today, whatever the tree did. The rules that read the clock get a `windowed`
//! line, and a gate that reads one on a later day reports that the verdict does
//! not carry.
//!
//! **An input with no content hash.** [`crate::cache`] refuses to key an
//! instance whose input carries no digest, because a key over a hash that does
//! not exist is the correctness bug [the check layer](../../../../docs/spec/check-layer.md) names. A read set cannot take the
//! same way out: an input this run read has to appear, or the union is not the
//! union. So it appears with no hash, it is counted apart, and a gate that
//! meets one cannot decide that the verdict survives.
//!
//! **An expiry.** An adoption task, a suppression directive, an `allow:` entry
//! of the repository file and a conformance waiver each hold through a date.
//! The runner applies that date after the cache
//! ([HW-DR-0161](../../../../docs/decisions/0161-a-check-takes-the-date-from-the-run-and-time-alone-fails-a-strict-run-only-where-the-team-asked.md)),
//! so it is in no key, no rule declares it, and no `windowed` line follows
//! from it. A verdict that rests on such an allowance still stops being true
//! on the day after its date, with no byte of the tree moved. So each allowance
//! a run read gets an `expires` line of its own: its kind, its date and what
//! it is. A gate holds each date against the day it is asked about.
//!
//! The lock is the fifth component, and it is a comparison rather than a
//! refusal. A lock that moved voids every result at once, because the lock
//! digest is a component of every cache key.
//!
//! # Where it is published, and what that costs
//!
//! [`Coverage`](crate::Coverage) reports the size beside its own numbers, and
//! the union itself is an artifact the CLI writes: a section of the report, and
//! a file that `headwater gate` compares against a later tree.
//!
//! Q21's open half asks whether publishing this is free. The measurement is one
//! subtraction and it is in
//! [Open obligations](../../../../docs/spec/open-obligations.md): the
//! artifact is one line per document, against a corpus whose documents average
//! four orders of magnitude more than that. It is free at this corpus's scale
//! and the number that would decide an adopter's is not this repository's.
//!
//! # The union is a union, so a gate decides about the run
//!
//! One thing this artifact does not carry is which instance read which input.
//! The union is taken across every instance, and the mapping is gone by the
//! time the file is written. A gate therefore answers one question about the
//! whole run rather than one question per instance, and [`crate::gate`] says so
//! in the words it prints. A per-instance answer wants a per-instance artifact,
//! and this is not one.

use crate::context::Date;
use crate::instance::{Input, Instance, Outcome};
use crate::paint::visible;
use crate::scope::Grain;

/// One rule as a run served it: which edition ran, and whether it read the
/// clock.
///
/// Both come off the trait the check implements, by way of [`crate::Serves`].
/// Neither is stated beside the scope, for the reason [`crate::scope`] gives.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rule {
    pub name: &'static str,
    pub version: u32,
    pub needs_clock: bool,
    /// Whether this rule read the version its document stood at before the
    /// change. See [`ReadSet::scoped`].
    pub needs_prior: bool,
}

/// What holds through a date: one allowance a run read.
///
/// Four kinds, closed, and matched exhaustively. The names are owned strings
/// and not the `'static` names of the registry, because a task identifier, a
/// path and a waived rule are text a repository supplies. So one type serves
/// the writer and [`crate::gate::Recorded`], and the round trip is an equality.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Allowance {
    /// A task of the `adoption` block of the lock, by its identifier.
    Adoption { task: String },
    /// A directive in a document: the rule it names, and where it is written.
    Suppression {
        rule: String,
        path: String,
        line: usize,
    },
    /// An `allow:` entry of the repository file: the rule, and the pair of
    /// corpora it covers, each as a path from the git top level.
    Allow { rule: String, between: [String; 2] },
    /// A conformance waiver: the conformance rule it waives.
    ///
    /// No check reads a waiver, so [`crate::gate`] names one and voids nothing
    /// over it. `headwater-conformance` depends on this crate and not the
    /// other way, so the CLI adds these to a run's read set.
    Waiver { rule: String },
}

impl Allowance {
    /// The word that names the kind, in the artifact and in the gate's JSON.
    #[must_use]
    pub fn kind(&self) -> &'static str {
        match self {
            Allowance::Adoption { .. } => "adoption",
            Allowance::Suppression { .. } => "suppression",
            Allowance::Allow { .. } => "allow",
            Allowance::Waiver { .. } => "waiver",
        }
    }
}

/// One allowance and the last day it holds.
///
/// `until` is inclusive, which is the reading every reader of such a date in
/// this engine takes: the allowance holds on that day and has lapsed on the
/// next.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Expiry {
    pub until: Date,
    pub allowance: Allowance,
}

impl Expiry {
    /// Whether the allowance has lapsed on a day.
    #[must_use]
    pub fn lapsed(&self, on: Date) -> bool {
        self.until < on
    }

    /// The line of the artifact, without its line feed.
    ///
    /// Every field after the date is one [`token`], so the fields of a line
    /// are exactly its pieces between single spaces, whatever a name holds.
    fn render(&self) -> String {
        let until = self.until.render();
        let kind = self.allowance.kind();
        match &self.allowance {
            Allowance::Adoption { task } => format!("expires {kind} {until} {}", token(task)),
            Allowance::Suppression { rule, path, line } => format!(
                "expires {kind} {until} {} {}:{line}",
                token(rule),
                token(path)
            ),
            Allowance::Allow { rule, between } => format!(
                "expires {kind} {until} {} {} {}",
                token(rule),
                token(&between[0]),
                token(&between[1])
            ),
            Allowance::Waiver { rule } => format!("expires {kind} {until} {}", token(rule)),
        }
    }

    /// Read back what follows the `expires` keyword, or say what is wrong
    /// with it.
    ///
    /// Strict in the way [`crate::gate::Recorded::parse`] is strict about a
    /// keyword: a kind this engine does not know is where a later engine would
    /// put the next reason not to decide, so it is refused and never skipped.
    pub(crate) fn parse(entry: &str) -> Result<Self, &'static str> {
        const ESCAPE: &str = "a backslash in an expiry opens no escape a read set writes";
        let fields: Vec<&str> = entry.split(' ').collect();
        let (kind, day, names) = match fields.as_slice() {
            [kind, day, names @ ..] => (*kind, *day, names),
            _ => return Err("an expiry names no date and nothing that holds through one"),
        };
        if !matches!(kind, "adoption" | "suppression" | "allow" | "waiver") {
            return Err("this engine reads no such kind of expiry");
        }
        let until =
            Date::parse(day).ok_or("the date of an expiry is not of the form YYYY-MM-DD")?;
        let word = |spelled: &str| read_back(spelled).ok_or(ESCAPE);
        let allowance = match (kind, names) {
            ("adoption", [task]) => Allowance::Adoption { task: word(task)? },
            ("suppression", [rule, place]) => {
                let (path, line) = place
                    .rsplit_once(':')
                    .ok_or("a suppression names no line after its path")?;
                Allowance::Suppression {
                    rule: word(rule)?,
                    path: word(path)?,
                    line: line
                        .parse()
                        .map_err(|_| "the line of a suppression is not a whole number")?,
                }
            }
            ("allow", [rule, left, right]) => Allowance::Allow {
                rule: word(rule)?,
                between: [word(left)?, word(right)?],
            },
            ("waiver", [rule]) => Allowance::Waiver { rule: word(rule)? },
            _ => return Err("an expiry of this kind names another number of fields"),
        };
        Ok(Expiry { until, allowance })
    }
}

/// The union of what one run read, with the components that are about the run
/// rather than about a document.
#[derive(Clone, Debug)]
pub struct ReadSet {
    /// The digest of the taxonomy lock every result rests on.
    pub lock: String,
    /// The injected clock. It is here whether or not a rule declared it,
    /// because a reader of this artifact is asking what state a verdict is
    /// about, and the answer is a tree and a day.
    pub clock: Date,
    /// Each rule and the edition of it that ran, in [`crate::RULES`] order.
    pub versions: Vec<(&'static str, u32)>,
    /// The rules that put a corpus-grained instance in this run, in
    /// [`crate::RULES`] order.
    ///
    /// Derived from the instances rather than from the registry, because a
    /// rule that generated nothing read nothing, and a barrier line is a claim
    /// about what ran.
    pub barriers: Vec<&'static str>,
    /// The rules that read the injected clock and put an instance in this run,
    /// in [`crate::RULES`] order. Same derivation, and the same reason.
    pub windowed: Vec<&'static str>,
    /// The rules that read the version a document stood at before the change,
    /// and reached a verdict in this run.
    ///
    /// The third reason a comparison over listed inputs cannot decide, and it
    /// arrives for the clock's reason one input further out. A verdict of such
    /// a rule is about a tree, a day **and a change**. The change is not a
    /// corpus path, so no line of this artifact names it, and two runs over one
    /// tree under two changes reach two verdicts that every listed hash agrees
    /// with.
    ///
    /// The derivation is a verdict rather than an instance, which is what keeps
    /// this list empty in every full-corpus run: every instance of such a rule
    /// skips there, and an artifact of a run that decided nothing has nothing
    /// for a gate to refuse.
    pub scoped: Vec<&'static str>,
    /// Every allowance this run read that holds through a date, in the order
    /// the run read them: the adoption tasks, then the directives and the
    /// entries of the repository file, then the waivers.
    ///
    /// Every one is here, an unused one and one that had already lapsed on
    /// the run's day included, because a gate can be asked about an earlier
    /// day as well as a later one. A declaration the engine refused has no
    /// date it could read, so it is not here. [`ReadSet::of`] leaves the list
    /// empty and the runner fills it, because no instance carries one.
    pub expiries: Vec<Expiry>,
    /// Every input any instance read, once each, in path order.
    pub inputs: Vec<Input>,
}

impl ReadSet {
    /// The union over the instances of one run.
    ///
    /// The digests come from the instances rather than from a second pass over
    /// the census, for the reason the instances take them from the census: two
    /// passes over one corpus can disagree, and a read set that disagreed with
    /// the cache keys would report a state that no run evaluated.
    pub fn of(lock: &str, clock: Date, rules: &[Rule], instances: &[Instance]) -> Self {
        let mut inputs: Vec<Input> = Vec::new();
        for instance in instances {
            for input in &instance.reads {
                match inputs.binary_search_by(|known| known.path.as_str().cmp(&input.path)) {
                    Ok(_) => {}
                    Err(at) => inputs.insert(at, input.clone()),
                }
            }
        }
        let barrier = |rule: &Rule| {
            instances
                .iter()
                .any(|instance| instance.rule == rule.name && instance.grain == Grain::Corpus)
        };
        let ran = |rule: &Rule| instances.iter().any(|instance| instance.rule == rule.name);
        let decided = |rule: &Rule| {
            instances.iter().any(|instance| {
                instance.rule == rule.name && !matches!(instance.outcome, Outcome::Skipped(_))
            })
        };
        ReadSet {
            lock: lock.to_string(),
            clock,
            versions: rules.iter().map(|rule| (rule.name, rule.version)).collect(),
            barriers: rules
                .iter()
                .filter(|rule| barrier(rule))
                .map(|rule| rule.name)
                .collect(),
            windowed: rules
                .iter()
                .filter(|rule| rule.needs_clock && ran(rule))
                .map(|rule| rule.name)
                .collect(),
            scoped: rules
                .iter()
                .filter(|rule| rule.needs_prior && decided(rule))
                .map(|rule| rule.name)
                .collect(),
            expiries: Vec::new(),
            inputs,
        }
    }

    /// Inputs this run read and could not hash. See the module comment: they
    /// are in the union and they are counted apart, because a gate cannot
    /// decide anything about one.
    pub fn unhashed(&self) -> usize {
        self.inputs
            .iter()
            .filter(|input| input.digest.is_none())
            .count()
    }

    /// The one line that goes beside the coverage numbers.
    ///
    /// It carries no digest. A recorded report holds this line, and a hash of a
    /// paragraph belongs in the artifact rather than in a file that a reader
    /// re-blesses whenever a sentence moves.
    ///
    /// A barrier is named here rather than left to the artifact alone, because
    /// a count of documents reads as a verdict that a gate could carry, and a
    /// run that holds a barrier has no such verdict to offer.
    pub fn summary(&self) -> String {
        let mut line = match self.unhashed() {
            0 => format!("{} documents in the read set", self.inputs.len()),
            unhashed => format!(
                "{} documents in the read set, {unhashed} of them with no content hash",
                self.inputs.len()
            ),
        };
        if !self.barriers.is_empty() {
            let barriers = self.barriers.len();
            let noun = match barriers {
                1 => "barrier",
                _ => "barriers",
            };
            line.push_str(&format!(
                ", and {barriers} {noun} that no gate carries across a merge"
            ));
        }
        line
    }

    /// The artifact: everything a gate needs to decide whether a verdict
    /// survives a change, and nothing that is not an input to one.
    pub fn render(&self) -> String {
        use std::fmt::Write;
        let mut out = String::new();
        let _ = writeln!(out, "lock {}", self.lock);
        let _ = writeln!(out, "clock {}", self.clock.render());
        // Above the versions, because these two lines decide the answer on
        // their own. A reader who stops at the first block has read why this
        // verdict does not carry, where it does not.
        for rule in &self.barriers {
            let _ = writeln!(out, "barrier {rule}");
        }
        for rule in &self.windowed {
            let _ = writeln!(out, "windowed {rule}");
        }
        for rule in &self.scoped {
            let _ = writeln!(out, "change-scoped {rule}");
        }
        // With the lines above, and for their reason: a date a gate has to
        // hold against its own day decides the answer before any hash does.
        for expiry in &self.expiries {
            let _ = writeln!(out, "{}", expiry.render());
        }
        for (rule, version) in &self.versions {
            let _ = writeln!(out, "version {rule} {version}");
        }
        // A path is a file name the tree supplies, so a control character in
        // one, or a character that reorders the line (#2442), is written as
        // visible text and never reaches the terminal or a CI log as an
        // instruction (#1970). It is written in the spelling a gate reads back
        // exactly, whatever the name holds (#2070).
        for input in &self.inputs {
            let _ = match &input.digest {
                Some(digest) => writeln!(out, "input {} {digest}", spell(&input.path)),
                // Written rather than dropped, and written so that a reader
                // cannot mistake it for a hash. An input with no digest is the
                // one entry that stops a gate deciding anything.
                None => writeln!(out, "input {} -", spell(&input.path)),
            };
        }
        out
    }
}

/// A path as the read set writes it: one token that [`read_back`] inverts
/// exactly, whatever characters the path holds (#2070).
///
/// It is the spelling [`visible`] writes, with one addition: a backslash is
/// written `\\`. `visible` alone leaves a backslash bare, so a name that holds
/// `\` and `n` and a name that holds a line feed would read back as one string.
/// With the addition every backslash in the artifact opens an escape, and the
/// reader decodes each one. A space is written as it is, because a reader takes
/// the path as everything between the keyword and the last space of the line,
/// and neither a digest nor `-` holds a space.
///
/// An artifact written before this spelling that lists a path with a literal
/// backslash reads back as a different path. That path is not in the tree, so
/// the gate reads it as gone and the verdict voids. [The check layer](../../../../docs/spec/check-layer.md) sends a doubtful
/// case to invalidation, so this is the safe direction.
#[must_use]
pub fn spell(path: &str) -> String {
    visible(&path.replace('\\', "\\\\")).into_owned()
}

/// A name as one field of an `expires` line: [`spell`], with each space
/// written `\x20`.
///
/// A task identifier is a YAML scalar and a path is a file name, so either can
/// hold a space, and one line can carry two of them. With the space written as
/// an escape, a field never holds a bare one, and [`read_back`] already reads
/// `\x20` as a space.
#[must_use]
pub fn token(name: &str) -> String {
    spell(name).replace(' ', "\\x20")
}

/// The path [`spell`] wrote, or `None` where a backslash opens no escape that
/// `spell` writes.
#[must_use]
pub fn read_back(spelled: &str) -> Option<String> {
    let mut out = String::with_capacity(spelled.len());
    let mut chars = spelled.chars();
    while let Some(char) = chars.next() {
        if char != '\\' {
            out.push(char);
            continue;
        }
        match chars.next()? {
            '\\' => out.push('\\'),
            'n' => out.push('\n'),
            'r' => out.push('\r'),
            't' => out.push('\t'),
            'x' => {
                let high = chars.next()?.to_digit(16)?;
                let low = chars.next()?.to_digit(16)?;
                out.push(char::from_u32(high * 16 + low)?);
            }
            'u' => out.push(braced(&mut chars)?),
            _ => return None,
        }
    }
    Some(out)
}

/// The character of a `\u{H..}` escape, read from the brace after the `u`, or
/// `None` where the braces do not hold one to six hex digits that name a
/// character.
fn braced(chars: &mut std::str::Chars) -> Option<char> {
    if chars.next()? != '{' {
        return None;
    }
    let mut value = chars.next()?.to_digit(16)?;
    for _ in 0..6 {
        match chars.next()? {
            '}' => return char::from_u32(value),
            digit => value = value * 16 + digit.to_digit(16)?,
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::instance::Outcome;

    fn date() -> Date {
        Date::parse("2026-08-12").expect("a date")
    }

    /// A `\u{H..}` escape holds one to six hex digits, and the text after the
    /// brace stands (#2442). The malformed forms are a case of `gate`.
    #[test]
    fn a_braced_escape_reads_back_at_every_length() {
        for (spelled, path) in [
            ("a\\u{9}b", "a\tb"),
            ("a\\u{61c}b", "a\u{61c}b"),
            ("a\\u{202e}b", "a\u{202e}b"),
            ("a\\u{10ffff}b", "a\u{10ffff}b"),
            ("\\u{202e}\\u{2066}", "\u{202e}\u{2066}"),
            ("a\\\\u{202e}b", "a\\u{202e}b"),
        ] {
            assert_eq!(read_back(spelled).as_deref(), Some(path), "{spelled}");
        }
    }

    fn rule(name: &'static str, needs_clock: bool) -> Rule {
        Rule {
            name,
            version: 1,
            needs_clock,
            needs_prior: false,
        }
    }

    /// A rule that reads the version a document stood at before the change.
    fn prior_reading(name: &'static str) -> Rule {
        Rule {
            name,
            version: 1,
            needs_clock: false,
            needs_prior: true,
        }
    }

    fn skipped(rule: &'static str, reads: Vec<Input>) -> Instance {
        Instance::skipped(
            rule,
            Grain::Document,
            reads,
            crate::scope::CHANGE_SCOPED_ONLY,
        )
    }

    fn instance(rule: &'static str, reads: Vec<Input>) -> Instance {
        Instance::of(rule, Grain::Document, reads, Outcome::Passed)
    }

    fn over_the_corpus(rule: &'static str) -> Instance {
        Instance::of(
            rule,
            Grain::Corpus,
            vec![Input::new("a.md", Some("sha256:a"))],
            Outcome::Passed,
        )
    }

    /// Two instances over one document contribute one entry, and the entries
    /// come out in path order however the instances arrived.
    #[test]
    fn the_union_holds_each_document_once_in_path_order() {
        let set = ReadSet::of(
            "sha256:lock",
            date(),
            &[rule("r", false)],
            &[
                instance("r", vec![Input::new("b.md", Some("sha256:b"))]),
                instance(
                    "s",
                    vec![
                        Input::new("b.md", Some("sha256:b")),
                        Input::new("a.md", Some("sha256:a")),
                    ],
                ),
            ],
        );
        let paths: Vec<&str> = set.inputs.iter().map(|i| i.path.as_str()).collect();
        assert_eq!(paths, vec!["a.md", "b.md"]);
    }

    /// An input the walk never hashed is in the union and is counted apart.
    #[test]
    fn an_input_with_no_digest_is_published_and_counted() {
        let set = ReadSet::of(
            "sha256:lock",
            date(),
            &[],
            &[instance("r", vec![Input::new("a.md", None)])],
        );
        assert_eq!(set.unhashed(), 1);
        assert!(set.render().contains("input a.md -"));
        assert!(set.summary().contains("1 of them with no content hash"));
    }

    /// The artifact carries the lock, the clock and the versions that [the check layer](../../../../docs/spec/check-layer.md)
    /// names, beside the documents.
    #[test]
    fn the_artifact_carries_the_lock_the_clock_and_the_versions() {
        let text = ReadSet::of(
            "sha256:lock",
            date(),
            &[rule("first.rule", false), rule("second.rule", false)],
            &[instance("first.rule", vec![Input::new("a.md", Some("d"))])],
        )
        .render();
        assert_eq!(
            text,
            "lock sha256:lock\nclock 2026-08-12\nversion first.rule 1\nversion second.rule 1\ninput a.md d\n"
        );
    }

    /// A rule with a corpus-grained instance is written down as a barrier, and
    /// the summary states what that costs a gate.
    #[test]
    fn a_corpus_grained_instance_writes_a_barrier_line() {
        let set = ReadSet::of(
            "sha256:lock",
            date(),
            &[rule("wide.rule", false)],
            &[over_the_corpus("wide.rule")],
        );
        assert_eq!(set.barriers, vec!["wide.rule"]);
        assert!(set.render().contains("\nbarrier wide.rule\n"));
        assert!(set.summary().contains("1 barrier that no gate carries"));
    }

    /// A rule that declares the clock and generated an instance is windowed. A
    /// rule that declares it and generated nothing read nothing, so it is not.
    #[test]
    fn windowed_names_the_rules_that_read_the_clock_and_ran() {
        let set = ReadSet::of(
            "sha256:lock",
            date(),
            &[rule("dated.rule", true), rule("absent.rule", true)],
            &[instance("dated.rule", vec![Input::new("a.md", Some("d"))])],
        );
        assert_eq!(set.windowed, vec!["dated.rule"]);
        assert!(!set.render().contains("windowed absent.rule"));
    }

    /// A rule that generated a document-grained instance is no barrier,
    /// however many documents the run holds.
    #[test]
    fn a_document_grained_rule_is_no_barrier() {
        let set = ReadSet::of(
            "sha256:lock",
            date(),
            &[rule("narrow.rule", false)],
            &[instance("narrow.rule", vec![Input::new("a.md", Some("d"))])],
        );
        assert!(set.barriers.is_empty());
        assert!(!set.render().contains("barrier"));
        assert_eq!(set.summary(), "1 documents in the read set");
    }

    /// A run that reached a verdict from a prior version says so, and a run
    /// that skipped every such instance says nothing.
    ///
    /// The second half is what keeps every artifact of this repository the
    /// bytes it was: a full-corpus run skips every instance of a prior-reading
    /// rule, so the line is absent and a gate reads what it read before. The
    /// first half is the one a change-scoped run publishes, and a gate refuses
    /// it for the reason it refuses a barrier: a change is not a corpus path,
    /// so no listed hash decides anything about one.
    #[test]
    fn a_verdict_that_rests_on_a_change_is_named_and_a_skipped_one_is_not() {
        let inputs = vec![Input::new("a.md", Some("sha256:one"))];
        let decided = ReadSet::of(
            "sha256:lock",
            date(),
            &[prior_reading("warrant.promoted")],
            &[instance("warrant.promoted", inputs.clone())],
        );
        assert_eq!(decided.scoped, vec!["warrant.promoted"]);
        assert!(decided
            .render()
            .contains("change-scoped warrant.promoted\n"));

        let skipped_only = ReadSet::of(
            "sha256:lock",
            date(),
            &[prior_reading("warrant.promoted")],
            &[skipped("warrant.promoted", inputs)],
        );
        assert!(
            skipped_only.scoped.is_empty(),
            "a run that decided nothing published a verdict a gate has to refuse"
        );
        assert!(!skipped_only.render().contains("change-scoped"));
    }
}
