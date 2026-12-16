// SPDX-License-Identifier: Apache-2.0
//! The adoption payload: the debt a corpus declared when a taxonomy first
//! reached it.
//!
//! [Q12](../../../../docs/spec/decisions.md#q12--migration-path-for-an-existing-corpus)
//! rules that adoption is a migration from no taxonomy. Before the first
//! `headwater init` a corpus is governed by nothing, so every document in it is
//! trivially valid, and the findings that the first taxonomy raises are that
//! taxonomy's migration payload. `headwater infer` computes it from the diff
//! between nothing and one, and the block sits in the lock, which is committed
//! and reviewed ([`crate::adoption::read`] is what reads it back).
//!
//! # The grain is a pair, and the reason is arithmetic
//!
//! A task holds `(document, rule)` pairs. [Distribution and federation](../../../../docs/spec/distribution-and-federation.md#between-majors-the-corpus-is-legitimately-between-valid-states)
//! says why the coarser grain fails: "A label by document alone would blanket
//! every finding on a named document for the whole migration. Defects
//! introduced yesterday would then read as expected breakage." So a pair is
//! matched on rule **and** path, and a path that carries a `*` is refused. A
//! glob is a blanket with a pair's syntax, and the whole of what this mechanism
//! buys is that yesterday's regression stays loud while declared debt stays
//! patient. The path of a pair changes only by `headwater infer --move`, which
//! a person runs after a document moves, and the ledger names the pairs that
//! look moved (#2458).
//!
//! **A pair is a cell, not a finding, and that is the one thing it buys an
//! adopter for free.** A pair holds every finding of its rule on its document,
//! including a finding raised after the payload was written. So the sentence
//! [distribution and federation](../../../../docs/spec/distribution-and-federation.md) uses for the pair grain — "the pair grain keeps yesterday's
//! regression loud while the declared debt stays patient" — holds across
//! documents and across rules, and does not hold inside one cell. A second
//! violation of a declared rule in a declared document is absorbed. The finer
//! grain that would not absorb it is `(document, rule, line)`, and a line
//! number moves whenever a paragraph above it does, so a payload at that grain
//! would expire on the next edit rather than on its date. The cell is the
//! coarsest grain that cannot blanket a rule or a document, and the absorption
//! is what it costs.
//!
//! **No threshold ever converts an accounting into a silence.** Q12 names the
//! shape it is refusing: a tool that excludes offending files one at a time and
//! disables the rule once the list passes a limit. First contact is the one
//! moment at which every rule exceeds any such limit, so a threshold of that
//! shape switches off most of the rule set and reports the result green. There
//! is therefore no count anywhere in this module that can turn a pair into a
//! rule-wide exemption, and the format has no place to write one.
//!
//! # A held finding is reclassified rather than hidden
//!
//! This is the difference from [`crate::suppression`], and it is the whole of
//! why the two are separate modules. [Distribution and federation](../../../../docs/spec/distribution-and-federation.md): `migration-pending` findings are
//! "counted, visible in coverage, never blocking, and never suppressed
//! individually". A suppressed finding is one a reader does not see. A pending
//! finding is one a reader sees, with the task, the owner and the expiry beside
//! it, and it does not fail a `--strict` run.
//!
//! # Precedence, and how the partition holds
//!
//! [The assurance model](../../../../docs/spec/assurance-model.md#no-silent-passes-every-document-is-accounted-for)
//! fixes waiver, then migration-pending, then suppression, "so the three
//! inventories partition the escaped findings, and no finding is counted three
//! times". This runs before suppression, so a finding a task holds never
//! reaches a directive and cannot appear in both inventories. The partition is
//! a consequence of the call order rather than a rule that something checks
//! afterwards. Waiver is still absent, and [`crate::register`] prints it as
//! absent for the reason it always did.
//!
//! # What a task deliberately does not carry
//!
//! **A to-version.** [Distribution and federation](../../../../docs/spec/distribution-and-federation.md) gives a migration state a from-version and a
//! to-version. The from-version is absent at first contact, which is Q12's one
//! field. The to-version is the taxonomy this payload was written against, and
//! the payload sits inside that taxonomy's lock, which declares its package and
//! version four lines above. A second copy could disagree with the first, and
//! nothing could say which of the two the run honored.
//!
//! **A severity.** A pending finding keeps the severity its rule gave it.
//! [The check layer](../../../../docs/spec/check-layer.md) puts severity on the check and [the assurance model](../../../../docs/spec/assurance-model.md) on the obligation, and a payload is
//! neither. An adopter who wants a finding quieter is asking for a different
//! taxonomy, not for a different accounting of the same one.
//!
//! # A key this engine does not read
//!
//! [`read`] refuses a pair that names a rule this engine does not carry, on the
//! argument `crate::suppression::read` makes about `allow=`: a directive
//! against a rule that does not exist is a directive its author believes is
//! working. The same holds of a key, and the two levels want different answers.
//!
//! A key beside `tasks` holds nothing, so the run names it and reads the tasks
//! beside it ([`Unread`]). A key inside a task, or inside one of its pairs, may
//! mean the task is not the debt this engine read out of it, so the task is
//! refused and every finding it named is reported ([`Refused`]).
//!
//! `from` and `to` are named rather than lumped in, because they are the two
//! fields [distribution and federation](../../../../docs/spec/distribution-and-federation.md) gives a migration state and the two that
//! [#78](https://github.com/headwater-ai/headwater/issues/78) exists to add. No
//! verb writes either one today. An adopter who writes one by hand used to get
//! a green run and a false belief, which is the state this naming ends.

use crate::context::Date;
use crate::finding::{Finding, Severity};
use crate::paint::visible;
use crate::scope::Scope;
use headwater_yaml::{Mapping, Value};

/// [Distribution and federation](../../../../docs/spec/distribution-and-federation.md): "A migration state past its expiry is a finding against the
/// owner." [`expired`] is the rule.
pub const RULE: &str = "adoption.task.expired";

/// The grain of [`RULE`]. See [`crate::register`]'s own two rules for the
/// precedent: this finding is a fact about the lock rather than about a
/// document in the corpus, so it creates no instance and accounts nothing
/// against the census.
pub const SCOPE: Scope = Scope::taxonomy();

/// Which edition of [`expired`] reached a verdict. Stated here for the reason
/// [`crate::coverage::VERSION`] is: no trait carries it.
///
/// Raise the rule version when a rule's behavior changes.
pub const VERSION: u32 = 1;

/// The emitter targets [`RULE`] exports to, stated here for the reason
/// [`SCOPE`] is. Empty: this rule is about the lock rather than about a
/// document, and a front-matter schema has no instance to hold it against.
pub const EXPORTABLE_AS: crate::scope::ExportTargets = &[];

/// One `(document, rule)` pair a task accounts for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pair {
    pub path: String,
    pub rule: String,
}

/// Whether a task is still holding anything.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    /// In force. The pairs it names are reported as pending.
    Open,
    /// Past its expiry. The findings it named are reported as findings, which
    /// is the conversation the expiry exists to force.
    Expired,
}

/// One declared unit of debt, with the name and the date that [the assurance model](../../../../docs/spec/assurance-model.md) ranks a
/// migration state above a suppression for.
#[derive(Clone, Debug)]
pub struct Task {
    pub id: String,
    pub statement: String,
    pub owner: String,
    pub until: Date,
    pub pairs: Vec<Pair>,
    pub state: State,
    /// Findings this task held on this run.
    pub held: usize,
    /// Pairs it declared that raised no finding. This is the task shrinking,
    /// and it is reported so that progress is visible before the expiry.
    pub closed: Vec<Pair>,
}

/// A task this engine could not read, and why.
///
/// It holds nothing, so every finding it named is reported. The precedent is
/// [`crate::suppression::Refused`]: a declaration the engine cannot read must
/// not quietly behave like one it can.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refused {
    pub task: String,
    pub why: String,
}

/// A key of the block that this engine does not read, and why that is worth a
/// line.
///
/// It holds nothing and it refuses nothing, so the tasks beside it are read as
/// they always were. What it costs today is a belief: an adopter writes a key,
/// no run mentions it, and the silence reads as agreement.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unread {
    pub key: String,
    pub why: String,
}

/// What reading the `adoption` block of a lock found.
#[derive(Clone, Debug, Default)]
pub struct Declared {
    pub tasks: Vec<Task>,
    pub refused: Vec<Refused>,
    pub unread: Vec<Unread>,
}

/// What a run has to say about the payload.
#[derive(Clone, Debug, Default)]
pub struct Ledger {
    pub tasks: Vec<Task>,
    pub refused: Vec<Refused>,
    /// Keys of the block that nothing read.
    pub unread: Vec<Unread>,
    /// The findings the payload held, in report order.
    pub pending: Vec<Finding>,
    /// The closed pairs whose document is gone while their rule fails at a
    /// path no task holds, which is what a move looks like (#2458).
    pub moved: Vec<Moved>,
}

/// A closed pair of an open task at a path where nothing stands, and the paths
/// where its rule fails that no task holds.
///
/// It is not a finding. It changes no exit status and no count, and it is read
/// by nothing but the person who runs `headwater infer --move` (#2458).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Moved {
    pub task: String,
    pub from: String,
    pub rule: String,
    /// Sorted, and never empty.
    pub to: Vec<String>,
}

/// Read the `adoption` block of a lock.
///
/// `rules` is the rule set of this engine, so a pair that names a rule nothing
/// runs is refused by name rather than silently matching nothing. That is the
/// same argument `crate::suppression::read` makes about `allow=`: a directive
/// against a rule that does not exist is a directive its author believes is
/// working.
pub fn read(block: &Mapping, rules: &[&'static str]) -> Declared {
    let mut declared = Declared::default();

    // The block's own keys, before its tasks. `tasks` is the whole of what this
    // engine reads here, so every sibling of it is a key an author wrote and a
    // run honored nothing of. Naming one costs the reading nothing: the block
    // still holds the tasks it declares, and they are still read.
    for entry in block {
        if entry.key.value != "tasks" {
            declared.unread.push(Unread {
                key: entry.key.value.clone(),
                why: unread(&entry.key.value),
            });
        }
    }

    let Some(items) = block.get("tasks").and_then(|node| node.value.as_seq()) else {
        declared.refused.push(Refused {
            task: "adoption".to_string(),
            why: "it declares no `tasks` sequence, so it accounts for nothing".to_string(),
        });
        return declared;
    };

    for (index, item) in items.iter().enumerate() {
        // A task with no readable identity is still named, by position, so a
        // reader can find the entry this refusal is about.
        let name = item
            .value
            .as_map()
            .and_then(|map| scalar(map, "id"))
            .map(str::to_string)
            .unwrap_or_else(|| format!("task {}", index + 1));
        match task(item.value.as_map(), rules) {
            Ok(read) => declared.tasks.push(read),
            Err(why) => declared.refused.push(Refused { task: name, why }),
        }
    }
    declared
}

/// Why a key nothing reads is worth saying out loud.
///
/// The two named cases are the ones an adopter has a reason to write. `from`
/// and `to` are [distribution and federation](../../../../docs/spec/distribution-and-federation.md)'s two fields of a migration state, and `severity` is the
/// one this module's own header says the format deliberately has no place for.
/// A message that said only "unknown key" would leave all three sounding like a
/// typo.
fn unread(key: &str) -> String {
    match key {
        "from" | "to" => "it names a migration state. Distribution and federation gives one a from-version and a \
             to-version, and no verb of this engine writes either into this block"
            .to_string(),
        "severity" => "a pending finding keeps the severity its rule gave it, and this format \
             has no place to write one"
            .to_string(),
        _ => "nothing in this engine reads it, so what it declares is not what this run honored"
            .to_string(),
    }
}

fn task(map: Option<&Mapping>, rules: &[&'static str]) -> Result<Task, String> {
    let map = map.ok_or("it is not a mapping")?;
    // Refused rather than noted, which is the difference from the block above.
    // A key here sits inside the unit that holds findings, so a task carrying
    // one may be an accounting this engine did not read. It holds nothing until
    // somebody says what the key means.
    for entry in map {
        let key = entry.key.value.as_str();
        if !["id", "statement", "owner", "until", "pairs"].contains(&key) {
            return Err(format!("it declares `{key}`, and {}", unread(key)));
        }
    }
    let id = scalar(map, "id")
        .ok_or("it names no `id`, and a task a report cannot name is one nobody can close")?;
    let statement = scalar(map, "statement")
        .ok_or("it states no `statement`, so nothing in it says what the debt is")?;
    // The assurance model (docs/spec/assurance-model.md) ranks a migration state above a suppression because it carries an
    // owner and a task list where a suppression carries one author's judgment.
    // A task with no owner is a suppression with more syntax.
    let owner = scalar(map, "owner").ok_or(
        "it names no `owner`, which is the field the assurance model ranks this above a suppression for",
    )?;
    let until = scalar(map, "until")
        .ok_or("it states no `until`, and debt with no expiry is a permanent exemption")?;
    let until = Date::parse(until)
        .ok_or_else(|| format!("`until: {until}` is not a date written `YYYY-MM-DD`"))?;

    let items = map
        .get("pairs")
        .and_then(|node| node.value.as_seq())
        .ok_or("it declares no `pairs` sequence")?;
    if items.is_empty() {
        return Err("it declares no pair, so it accounts for nothing".to_string());
    }

    let mut pairs = Vec::with_capacity(items.len());
    for item in items {
        let entry = item.value.as_map().ok_or("a pair is not a mapping")?;
        for field in entry {
            let key = field.key.value.as_str();
            if !["path", "rule"].contains(&key) {
                return Err(format!("a pair declares `{key}`, and {}", unread(key)));
            }
        }
        let path = entry
            .get("path")
            .and_then(scalar_of)
            .ok_or("a pair names no `path`")?;
        let rule = entry
            .get("rule")
            .and_then(scalar_of)
            .ok_or("a pair names no `rule`")?;
        // Distribution and federation (docs/spec/distribution-and-federation.md): a label by document alone blankets every finding on that
        // document. A glob is that label with a pair's syntax.
        if path.contains('*') {
            return Err(format!(
                "the pair `{path}` is a pattern, and a payload holds one document at a time. \
                 A pattern would blanket a document this taxonomy has not seen yet"
            ));
        }
        if !rules.contains(&rule) {
            return Err(format!("no rule of this engine is named `{rule}`"));
        }
        // A task cannot hold another task's own expiry finding, or its own.
        // Nothing else stops an open task from naming this rule against the
        // lock and absorbing the very finding that would report a different,
        // actually-lapsed task, indefinitely, through the ordinary
        // hold/release machinery this module gives every other pair.
        if rule == self::RULE {
            return Err(format!(
                "a pair cannot name `{rule}`: a task cannot hold another task's own expiry, or \
                 its own"
            ));
        }
        pairs.push(Pair {
            path: path.to_string(),
            rule: rule.to_string(),
        });
    }

    Ok(Task {
        id: id.to_string(),
        statement: statement.to_string(),
        owner: owner.to_string(),
        until,
        pairs,
        state: State::Open,
        held: 0,
        closed: Vec::new(),
    })
}

fn scalar<'a>(map: &'a Mapping, key: &str) -> Option<&'a str> {
    map.get(key).and_then(scalar_of)
}

fn scalar_of(node: &headwater_yaml::Spanned<Value>) -> Option<&str> {
    node.value.as_scalar().map(|scalar| scalar.text.as_str())
}

/// Hold every finding a task accounts for, and report what remains.
///
/// This runs before [`crate::suppression::apply`], which is the precedence
/// [the assurance model](../../../../docs/spec/assurance-model.md) fixes. A finding held here never reaches a directive, so the two
/// inventories partition by construction.
pub fn apply(findings: Vec<Finding>, declared: Declared, now: Date) -> (Vec<Finding>, Ledger) {
    let Declared {
        mut tasks,
        refused,
        unread,
    } = declared;
    for task in &mut tasks {
        // Expiry is decided once, against the injected clock, before any
        // finding is compared. `until` is the last day the task holds.
        if task.until < now {
            task.state = State::Expired;
        }
    }

    let mut kept = Vec::with_capacity(findings.len());
    let mut pending = Vec::new();
    // Which declared pairs were met this run. A pair not met is a pair that
    // stopped failing, which is the number that makes a payload visibly shrink.
    let mut met: Vec<Vec<bool>> = tasks
        .iter()
        .map(|task| vec![false; task.pairs.len()])
        .collect();

    for finding in findings {
        let hit = tasks.iter_mut().enumerate().find_map(|(index, task)| {
            if task.state == State::Expired {
                return None;
            }
            let at = task
                .pairs
                .iter()
                .position(|pair| pair.rule == finding.rule && pair.path == finding.path)?;
            Some((index, at, task))
        });
        match hit {
            Some((index, at, task)) => {
                task.held += 1;
                met[index][at] = true;
                pending.push(finding);
            }
            None => kept.push(finding),
        }
    }

    for (index, task) in tasks.iter_mut().enumerate() {
        if task.state == State::Expired {
            continue;
        }
        task.closed = task
            .pairs
            .iter()
            .enumerate()
            .filter(|(at, _)| !met[index][*at])
            .map(|(_, pair)| pair.clone())
            .collect();
    }

    (
        kept,
        Ledger {
            tasks,
            refused,
            unread,
            pending,
            moved: Vec::new(),
        },
    )
}

/// Name each closed pair of an open task whose document is gone while its rule
/// fails a strict run at a path that no task holds.
///
/// `kept` is the findings of the run, which no task held. `fails` answers
/// whether one of them fails a strict run: a warning of the same rule on
/// another document is not where debt moved to, because a pair only ever
/// needs to hold what fails. `stands` answers whether the census holds a file
/// at a path. A closed pair whose file still stands is debt worked off, and it
/// gets no line. The match is a guess that a person confirms: nothing here
/// moves a pair, and only `headwater infer --move` does (#2458).
pub fn moves(
    ledger: &Ledger,
    kept: &[Finding],
    fails: impl Fn(&Finding) -> bool,
    stands: impl Fn(&str) -> bool,
) -> Vec<Moved> {
    let mut moved = Vec::new();
    // An expired task has no closed pairs, because `apply` decides closure
    // for open tasks alone, so it names no move.
    for task in &ledger.tasks {
        for pair in task.closed.iter().filter(|pair| !stands(&pair.path)) {
            let mut to: Vec<String> = kept
                .iter()
                .filter(|finding| finding.rule == pair.rule && finding.path != pair.path)
                .filter(|finding| fails(finding))
                .map(|finding| finding.path.clone())
                .collect();
            to.sort_unstable();
            to.dedup();
            if !to.is_empty() {
                moved.push(Moved {
                    task: task.id.clone(),
                    from: pair.path.clone(),
                    rule: pair.rule.clone(),
                    to,
                });
            }
        }
    }
    moved
}

impl Moved {
    /// The one line the ledger and `headwater infer` print for this pair.
    pub fn line(&self) -> String {
        let from = visible(&self.from);
        let rule = visible(&self.rule);
        match self.to.as_slice() {
            [to] => {
                let to = visible(to);
                format!(
                    "the pair at {from} closed because nothing stands there, and {rule} fails at {to}, which no task holds. If {from} moved to {to}, run headwater infer --move {from} {to}"
                )
            }
            many => format!(
                "the pair at {from} closed because nothing stands there, and {rule} fails at {} paths that no task holds. If {from} moved, run headwater infer --move {from} <new path>",
                many.len()
            ),
        }
    }
}

/// Findings against the owner of a task past its expiry.
///
/// [Distribution and federation](../../../../docs/spec/distribution-and-federation.md): "A migration state past its expiry is a finding against the
/// owner." One finding per lapsed task, about the lock rather than about a
/// document — the same grain [`crate::register`]'s two findings about the
/// taxonomy use, and for the same reason: neither creates an instance, and
/// neither accounts against the census.
///
/// This is satisfied by construction rather than by a separate guard: it
/// iterates [`Declared::tasks`], so an absent `adoption:` block (read as
/// [`Declared::default`], with no tasks) and a block whose every task is
/// still open both yield an empty vec. Nothing is pushed unless a real task
/// in the lock has a real `until` before `now`.
pub fn expired(declared: &Declared, source: &str, now: Date) -> Vec<Finding> {
    declared
        .tasks
        .iter()
        .filter(|task| task.until < now)
        .map(|task| Finding {
            rule: RULE,
            severity: Severity::Error,
            obligation: None,
            path: source.to_string(),
            line: 0,
            column: 0,
            message: format!(
                "{} lapsed on {}, and distribution and federation makes that a finding against the owner, {}: {}",
                task.id, task.until, task.owner, task.statement
            ),
            remediation: format!(
                "move `until` on {} to a new date, which is the paper trail distribution and federation asks a \
                 renewal to carry, or close every pair it names and delete the task",
                task.id
            ),
            patch: None,
        })
        .collect()
}

impl Ledger {
    /// Whether this run has anything to say about a payload at all.
    pub fn is_empty(&self) -> bool {
        self.tasks.is_empty() && self.refused.is_empty() && self.unread.is_empty()
    }

    /// Pairs still failing. This is the number [distribution and federation](../../../../docs/spec/distribution-and-federation.md) puts beside coverage:
    /// "a payload that does not move is then visible from the second run rather
    /// than from the expiry".
    ///
    /// Pairs rather than findings, because a pair is the unit an adopter closes
    /// and the two numbers move apart. One document that raises four findings of
    /// one rule is one pair, and fixing three of the four moves neither count.
    /// [`Ledger::held`] is the other number, and the report prints both.
    pub fn open(&self) -> usize {
        self.tasks
            .iter()
            .filter(|task| task.state == State::Open)
            .map(|task| task.pairs.len() - task.closed.len())
            .sum()
    }

    /// Findings the payload held. The number a reader compares against the
    /// findings list to see what a green run is standing on.
    pub fn held(&self) -> usize {
        self.tasks.iter().map(|task| task.held).sum()
    }

    /// The held findings counted by severity, as the one line the report
    /// prints under its total: `N held as debt: E errors, W warnings`, with
    /// `, I infos` added only when an info is held. `None` when the payload
    /// holds nothing, and then the report prints no line (#1989).
    ///
    /// Counted off [`Ledger::pending`], the findings themselves, because a
    /// task's statement is authored text and states no count that moves.
    pub fn held_by_severity(&self) -> Option<String> {
        if self.pending.is_empty() {
            return None;
        }
        let count = |severity: Severity| {
            self.pending
                .iter()
                .filter(|finding| finding.severity == severity)
                .count()
        };
        let (errors, warnings, infos) = (
            count(Severity::Error),
            count(Severity::Warn),
            count(Severity::Info),
        );
        let mut line = format!(
            "{} held as debt: {errors} {}, {warnings} {}",
            self.pending.len(),
            verb(errors, "error", "errors"),
            verb(warnings, "warning", "warnings"),
        );
        if infos > 0 {
            line.push_str(&format!(", {infos} {}", verb(infos, "info", "infos")));
        }
        Some(line)
    }

    /// Declared pairs that raised no finding, which is the payload shrinking.
    pub fn closed(&self) -> usize {
        self.tasks
            .iter()
            .filter(|task| task.state == State::Open)
            .map(|task| task.closed.len())
            .sum()
    }

    /// Pending findings per rule, largest first and then by name. This is what
    /// the register reads to attribute an escape to an obligation.
    pub fn by_rule(&self) -> Vec<(&str, usize)> {
        let mut counts: Vec<(&str, usize)> = Vec::new();
        for finding in &self.pending {
            match counts.iter_mut().find(|(rule, _)| *rule == finding.rule) {
                Some((_, count)) => *count += 1,
                None => counts.push((finding.rule, 1)),
            }
        }
        counts.sort_by(|left, right| right.1.cmp(&left.1).then(left.0.cmp(right.0)));
        counts
    }

    /// The ledger as text, for the report.
    ///
    /// The first line is the count that [distribution and federation](../../../../docs/spec/distribution-and-federation.md) requires on every run. The task
    /// lines carry the owner and the expiry, because a number with no name
    /// beside it is a number nobody works.
    ///
    /// `mode` colors every `AD-…` identifier magenta, on the role
    /// `crate::paint`'s palette names for "an obligation or adoption-task
    /// identifier". See that module's comment for why this function reads no
    /// stream itself.
    pub fn render(&self, mode: crate::paint::ColorMode) -> String {
        use crate::paint::{paint, visible, Role};
        use std::fmt::Write;
        let mut out = String::new();
        // No early return when the ledger is empty: a run with no `adoption`
        // block still states `0 pairs open`, because distribution and federation (docs/spec/distribution-and-federation.md) asks for the count
        // on every run (HW-OBL-0152).
        //
        // Every line below is one logical line that ends in its own `\n`. A
        // line without one runs on into the next line, and the caller's next
        // line after the last (#1495).
        //
        // Nothing here fills a line. The text report indents the whole checks
        // block and fills it once, at the width its caller states, so a fill
        // here as well broke a line that fit at 80 again after that indent and
        // kept `--wide` from the ledger (#1495).
        out.push_str("adoption\n");
        let _ = writeln!(
            out,
            "  {} pairs open, {} closed, holding {} {}, in {} {}",
            self.open(),
            self.closed(),
            self.held(),
            verb(self.held(), "finding", "findings"),
            self.tasks.len(),
            verb(self.tasks.len(), "task", "tasks")
        );
        for task in &self.tasks {
            // The id, the owner and the statement are text an adopter wrote in
            // the lock, so each is written as visible text (#1970).
            let id = visible(&task.id);
            let owner = visible(&task.owner);
            match task.state {
                State::Open => {
                    // Format the line with the plain identifier, then substitute the painted
                    // one in place, so that the plain and the painted lines are the same text
                    // apart from the escape sequences around the identifier.
                    let plain = format!(
                        "  {} {} open, {} closed, holding {} {}, owner {}, until {}\n",
                        id,
                        task.pairs.len() - task.closed.len(),
                        task.closed.len(),
                        task.held,
                        verb(task.held, "finding", "findings"),
                        owner,
                        task.until
                    );
                    out.push_str(&plain.replacen(
                        id.as_ref(),
                        &paint(Role::Obligation, &id, mode),
                        1,
                    ));
                }
                State::Expired => {
                    // The plain identifier first, then the painted one in its place.
                    let plain = format!(
                        "  {} lapsed on {}, and the {} pairs it named are reported, owner {}\n",
                        id,
                        task.until,
                        task.pairs.len(),
                        owner
                    );
                    out.push_str(&plain.replacen(
                        id.as_ref(),
                        &paint(Role::Obligation, &id, mode),
                        1,
                    ));
                }
            }
            // A hand-written block scalar (`statement: |`) arrives with its own
            // trailing newline, and the line owes exactly one.
            let statement: Vec<std::borrow::Cow<'_, str>> =
                task.statement.trim_end().lines().map(visible).collect();
            let _ = writeln!(
                out,
                "    {}",
                statement.join(
                    "
    "
                )
            );
        }
        // After the task lines, one logical line for each pair that looks
        // moved, unfilled for the reason above (#2458).
        for moved in &self.moved {
            let _ = writeln!(out, "  {}", moved.line());
        }
        for refused in &self.refused {
            let _ = writeln!(
                out,
                "  {} holds nothing: {}",
                visible(&refused.task),
                visible(&refused.why)
            );
        }
        for unread in &self.unread {
            let _ = writeln!(
                out,
                "  the block declares `{}`, which nothing here reads: {}",
                visible(&unread.key),
                visible(&unread.why)
            );
        }
        out
    }
}

fn verb(count: usize, singular: &'static str, plural: &'static str) -> &'static str {
    match count {
        1 => singular,
        _ => plural,
    }
}

/// The findings of a run that `headwater infer` proposes as debt, one task
/// per rule in report order, and the count of the live findings it leaves out.
///
/// One task per rule. A rule is the unit an adopter works down, because the
/// fix for every pair under it is the same fix, and it is the unit the
/// coverage report already counts by.
///
/// `run.findings` is what a reader of the report sees, so a finding an author
/// already suppressed does not enter the payload. The precedence the assurance
/// model (docs/spec/assurance-model.md) fixes runs in one direction only when
/// it is applied once, and a pair in both inventories would be the double
/// count that precedence exists to prevent.
///
/// And only a finding that would fail `check --strict` enters it, which is
/// [`crate::Run::fails_strict_on`]: an error, or a finding of any severity
/// that a blocking control discharges (#1989). A warning gates nothing, so
/// parking one buys no green build and only hides the warning from the next
/// report. It stays live, and the second value counts it. An adopter who
/// wants a warning parked anyway can still write its pair by hand, because
/// [`read`] takes a pair of any rule the engine carries.
pub fn proposal(run: &crate::Run) -> (Vec<(&'static str, Vec<&Finding>)>, usize) {
    let mut tasks: Vec<(&'static str, Vec<&Finding>)> = Vec::new();
    let mut advisory = 0usize;
    for finding in &run.findings {
        if !run.fails_strict_on(finding) {
            advisory += 1;
            continue;
        }
        match tasks.iter_mut().find(|(rule, _)| *rule == finding.rule) {
            Some((_, held)) => held.push(finding),
            None => tasks.push((finding.rule, vec![finding])),
        }
    }
    (tasks, advisory)
}

/// The line `headwater infer` prints beside its count of debt when it left
/// advisory findings live, so a reader knows they were seen and not dropped.
/// `None` when it left none out (#1989).
pub fn left_live(advisory: usize) -> Option<String> {
    match advisory {
        0 => None,
        1 => Some("1 advisory finding stays live in the report and is not proposed".to_string()),
        _ => Some(format!(
            "{advisory} advisory findings stay live in the report and are not proposed"
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// HW-OBL-0152: [distribution and federation](../../../../docs/spec/distribution-and-federation.md) requires the count on every run, and a run with no
    /// `adoption` block is a run. A render that returns nothing at zero hides
    /// the count from every adopter on the first run.
    #[test]
    fn an_empty_ledger_still_states_its_count() {
        // Both modes, because a terminal renders `Ansi` and a pipe renders
        // `Plain`, and an empty ledger has no identifier to paint, so the two
        // must agree byte for byte.
        for mode in [
            crate::paint::ColorMode::Plain,
            crate::paint::ColorMode::Ansi,
        ] {
            assert_eq!(
                Ledger::default().render(mode),
                "adoption\n  0 pairs open, 0 closed, holding 0 findings, in 0 tasks\n",
                "an empty ledger prints its header and its count line, and nothing else, under {mode:?}"
            );
        }
    }

    /// #1495: every line the ledger writes owes its own newline. Before the
    /// first fix the task statement, each refused line and each unread line
    /// ran on into the next line, and `Report::render` glued the read-set
    /// summary onto the last of them (`...a migration-pending finding31
    /// documents in the read set`).
    ///
    /// The ledger writes each entry as one logical line and fills none of
    /// them. The text report fills the whole checks block once, after its
    /// two-column indent, at the width its caller states. A second fill inside
    /// the ledger broke an 80-column line again after that indent and left its
    /// last word alone on a line, and it kept `--wide` from the ledger.
    #[test]
    fn every_ledger_line_ends_before_the_next_begins() {
        let block = payload(
            "\
to: acme/x
tasks:
  - id: AD-1
    statement: the corpus states no summary
    owner: the docs guild
    until: 2027-01-01
    pairs:
      - {path: docs/a.md, rule: facet.required.missing}
  - id: AD-2
    statement: a statement
    owner: an owner
    until: 2027-01-01
    pairs: []
",
        );
        let declared = read(&block, &RULES);
        let (_, ledger) = apply(
            vec![finding("docs/a.md", "facet.required.missing")],
            declared,
            day("2026-08-13"),
        );
        let plain = ledger.render(crate::paint::ColorMode::Plain);
        assert_eq!(
            plain,
            "adoption\n  1 pairs open, 0 closed, holding 1 finding, in 1 task\n  AD-1 1 open, 0 closed, holding 1 finding, owner the docs guild, until 2027-01-01\n    the corpus states no summary\n  AD-2 holds nothing: it declares no pair, so it accounts for nothing\n  the block declares `to`, which nothing here reads: it names a migration state. Distribution and federation gives one a from-version and a to-version, and no verb of this engine writes either into this block\n",
            "each ledger line stands on its own line, one logical line per entry and unfilled: the report fills it once, at the width its caller states"
        );

        // Each kind of line, alone in a ledger, ends the render: a regression
        // in one of the three format strings fails here on its own.
        let open_only = one_task("      - {path: docs/a.md, rule: facet.required.missing}");
        let (_, ledger) = apply(
            vec![finding("docs/a.md", "facet.required.missing")],
            read(&open_only, &RULES),
            day("2026-08-13"),
        );
        let statement = ledger.render(crate::paint::ColorMode::Plain);
        assert!(
            statement.ends_with("    the corpus states no summary\n"),
            "{statement:?}"
        );

        let refused_only = payload(
            "\
tasks:
  - id: AD-2
    statement: a statement
    owner: an owner
    until: 2027-01-01
    pairs: []
",
        );
        let (_, ledger) = apply(Vec::new(), read(&refused_only, &RULES), day("2026-08-13"));
        let refused = ledger.render(crate::paint::ColorMode::Plain);
        assert!(refused.ends_with("accounts for nothing\n"), "{refused:?}");

        let unread_only = payload(
            "\
to: acme/x
tasks:
  - id: AD-1
    statement: the corpus states no summary
    owner: the docs guild
    until: 2027-01-01
    pairs:
      - {path: docs/a.md, rule: facet.required.missing}
",
        );
        let (_, ledger) = apply(Vec::new(), read(&unread_only, &RULES), day("2026-08-13"));
        let unread = ledger.render(crate::paint::ColorMode::Plain);
        assert!(
            unread.ends_with("writes either into this block\n"),
            "{unread:?}"
        );
    }

    /// #1495 verify round 1: a hand-written block scalar (`statement: |` or
    /// `>`) reaches the ledger with its own trailing newline. The line owes
    /// exactly one newline, so the render adds no empty line after it.
    #[test]
    fn a_block_scalar_statement_adds_no_empty_line() {
        for style in ["|", ">"] {
            let block = payload(&format!(
                "\
tasks:
  - id: AD-1
    statement: {style}
      the corpus states no summary
    owner: the docs guild
    until: 2027-01-01
    pairs:
      - {{path: docs/a.md, rule: facet.required.missing}}
"
            ));
            let (_, ledger) = apply(
                vec![finding("docs/a.md", "facet.required.missing")],
                read(&block, &RULES),
                day("2026-08-13"),
            );
            let plain = ledger.render(crate::paint::ColorMode::Plain);
            assert!(
                plain.ends_with("2027-01-01\n    the corpus states no summary\n"),
                "under `statement: {style}`: {plain:?}"
            );
        }
    }

    /// The held count by severity names each severity it holds, in severity
    /// order, adds infos only when it holds one, and is absent over an empty
    /// payload (#1989). No form of it ends in `findings`, the shape scripts
    /// read as the run's total.
    #[test]
    fn the_held_count_is_stated_by_severity() {
        let at = |severity| Finding {
            severity,
            ..finding("docs/a.md", "facet.required.missing")
        };
        let mut ledger = Ledger::default();
        assert_eq!(ledger.held_by_severity(), None);
        ledger.pending = vec![at(Severity::Warn), at(Severity::Error)];
        assert_eq!(
            ledger.held_by_severity().as_deref(),
            Some("2 held as debt: 1 error, 1 warning")
        );
        ledger.pending = vec![
            at(Severity::Info),
            at(Severity::Error),
            at(Severity::Error),
            at(Severity::Info),
        ];
        assert_eq!(
            ledger.held_by_severity().as_deref(),
            Some("4 held as debt: 2 errors, 0 warnings, 2 infos")
        );
        ledger.pending = vec![at(Severity::Info)];
        let line = ledger.held_by_severity().expect("one info is held");
        assert_eq!(line, "1 held as debt: 0 errors, 0 warnings, 1 info");
        assert!(!line.ends_with("findings"));
    }

    fn payload(source: &str) -> Mapping {
        headwater_yaml::load(source)
            .expect("the payload loads")
            .value
            .as_map()
            .expect("it is a mapping")
            .clone()
    }

    fn finding(path: &str, rule: &'static str) -> Finding {
        Finding {
            rule,
            severity: Severity::Warn,
            obligation: None,
            path: path.to_string(),
            line: 1,
            column: 1,
            message: "a message".to_string(),
            remediation: "a remediation".to_string(),
            patch: None,
        }
    }

    const RULES: [&str; 3] = [
        "facet.required.missing",
        "voice.forbidden_construction",
        RULE,
    ];

    fn one_task(pairs: &str) -> Mapping {
        payload(&format!(
            "\
tasks:
  - id: AD-1
    statement: the corpus states no summary
    owner: the docs guild
    until: 2027-01-01
    pairs:
{pairs}
"
        ))
    }

    fn day(text: &str) -> Date {
        Date::parse(text).expect("a date")
    }

    /// The pair grain, which is the whole mechanism.
    ///
    /// [Distribution and federation](../../../../docs/spec/distribution-and-federation.md) refuses the document grain by name: "a label by document alone
    /// would blanket every finding on a named document for the whole
    /// migration. Defects introduced yesterday would then read as expected
    /// breakage." So a task that names one rule on one document holds that and
    /// holds neither neighbor.
    #[test]
    fn a_task_holds_one_pair_and_not_the_document_or_the_rule_around_it() {
        let block = one_task("      - {path: docs/a.md, rule: facet.required.missing}");
        let declared = read(&block, &RULES);
        assert!(declared.refused.is_empty(), "{:?}", declared.refused);

        let findings = vec![
            finding("docs/a.md", "facet.required.missing"),
            // Same document, another rule. Yesterday's regression.
            finding("docs/a.md", "voice.forbidden_construction"),
            // Same rule, another document.
            finding("docs/b.md", "facet.required.missing"),
        ];
        let (kept, ledger) = apply(findings, declared, day("2026-08-13"));

        assert_eq!(ledger.pending.len(), 1);
        assert_eq!(ledger.pending[0].path, "docs/a.md");
        assert_eq!(ledger.pending[0].rule, "facet.required.missing");
        assert_eq!(kept.len(), 2, "the two neighbors stayed loud");
        assert_eq!(ledger.open(), 1);
    }

    /// A declared pair that stops failing is reported as closed.
    ///
    /// [Distribution and federation](../../../../docs/spec/distribution-and-federation.md) wants a payload that does not move to be visible "from the second
    /// run rather than from the expiry", and a count of what is still open only
    /// says that with the number that closed beside it.
    #[test]
    fn a_pair_that_stopped_failing_is_reported_closed() {
        let block = one_task(
            "      - {path: docs/a.md, rule: facet.required.missing}\n\
             \x20     - {path: docs/b.md, rule: facet.required.missing}",
        );
        let (kept, ledger) = apply(
            vec![finding("docs/a.md", "facet.required.missing")],
            read(&block, &RULES),
            day("2026-08-13"),
        );
        assert!(kept.is_empty());
        assert_eq!(ledger.open(), 1);
        assert_eq!(ledger.closed(), 1);
        assert_eq!(ledger.tasks[0].closed[0].path, "docs/b.md");
    }

    /// An expired task holds nothing, and `until` is the last day it holds.
    #[test]
    fn an_expired_task_holds_nothing_and_the_findings_come_back() {
        let block = one_task("      - {path: docs/a.md, rule: facet.required.missing}");
        let (kept, ledger) = apply(
            vec![finding("docs/a.md", "facet.required.missing")],
            read(&block, &RULES),
            day("2027-01-02"),
        );
        assert_eq!(kept.len(), 1, "the finding is reported");
        assert!(ledger.pending.is_empty());
        assert_eq!(ledger.tasks[0].state, State::Expired);
        assert_eq!(ledger.open(), 0);

        // The last day it holds.
        let (kept, _) = apply(
            vec![finding("docs/a.md", "facet.required.missing")],
            read(&block, &RULES),
            day("2027-01-01"),
        );
        assert!(kept.is_empty(), "`until` is inclusive");
    }

    /// A path with a `*` is a blanket wearing a pair's syntax.
    #[test]
    fn a_pattern_is_refused_because_it_would_blanket_a_document_nothing_has_seen() {
        let block = one_task("      - {path: docs/*.md, rule: facet.required.missing}");
        let declared = read(&block, &RULES);
        assert!(declared.tasks.is_empty());
        assert_eq!(declared.refused.len(), 1);
        assert!(
            declared.refused[0].why.contains("one document at a time"),
            "{:?}",
            declared.refused
        );
    }

    /// The field [the assurance model](../../../../docs/spec/assurance-model.md) ranks a migration state above a suppression for.
    #[test]
    fn a_task_with_no_owner_is_refused() {
        let block = payload(
            "\
tasks:
  - id: AD-1
    statement: the corpus states no summary
    until: 2027-01-01
    pairs:
      - {path: docs/a.md, rule: facet.required.missing}
",
        );
        let declared = read(&block, &RULES);
        assert!(declared.tasks.is_empty());
        assert!(
            declared.refused[0].why.contains("`owner`"),
            "{:?}",
            declared.refused
        );

        // And a refused task holds nothing, so the finding is reported.
        let (kept, ledger) = apply(
            vec![finding("docs/a.md", "facet.required.missing")],
            declared,
            day("2026-08-13"),
        );
        assert_eq!(kept.len(), 1);
        assert_eq!(ledger.refused.len(), 1);
    }

    /// Debt with no expiry is a permanent exemption.
    #[test]
    fn a_task_with_no_expiry_or_an_unreadable_one_is_refused() {
        for line in ["", "    until: soon\n"] {
            let block = payload(&format!(
                "\
tasks:
  - id: AD-1
    statement: a statement
    owner: an owner
{line}    pairs:
      - {{path: docs/a.md, rule: facet.required.missing}}
"
            ));
            let declared = read(&block, &RULES);
            assert!(declared.tasks.is_empty(), "accepted `{line}`");
            assert_eq!(declared.refused.len(), 1);
        }
    }

    /// A pair against a rule nothing runs is a pair its author believes works.
    #[test]
    fn a_pair_naming_a_rule_this_engine_does_not_carry_is_refused() {
        let block = one_task("      - {path: docs/a.md, rule: voice.no_such_rule}");
        let declared = read(&block, &RULES);
        assert!(declared.tasks.is_empty());
        assert!(
            declared.refused[0].why.contains("voice.no_such_rule"),
            "{:?}",
            declared.refused
        );
    }

    /// The same argument, one level up, where it used to cost nothing.
    ///
    /// A key beside `tasks` is named and the tasks beside it are still read.
    /// `from` and `severity` are the two an adopter has a reason to write, and
    /// both used to ride through with nothing said anywhere.
    #[test]
    fn a_block_level_key_this_engine_does_not_read_is_named_and_holds_nothing() {
        let block = payload(
            "\
from: 99.0.0
severity: quiet
tasks:
  - id: AD-1
    statement: a statement
    owner: an owner
    until: 2027-01-01
    pairs:
      - {path: docs/a.md, rule: facet.required.missing}
",
        );
        let declared = read(&block, &RULES);
        assert!(declared.refused.is_empty(), "{:?}", declared.refused);
        assert_eq!(declared.tasks.len(), 1, "the task beside it is still read");
        assert_eq!(declared.unread.len(), 2);
        assert_eq!(declared.unread[0].key, "from");
        assert!(
            declared.unread[0].why.contains("migration state"),
            "{:?}",
            declared.unread
        );
        assert_eq!(declared.unread[1].key, "severity");
        assert!(
            declared.unread[1].why.contains("no place to write one"),
            "{:?}",
            declared.unread
        );

        // It is a note and not a refusal, so the pair is still held.
        let (kept, ledger) = apply(
            vec![finding("docs/a.md", "facet.required.missing")],
            declared,
            day("2026-08-13"),
        );
        assert!(kept.is_empty());
        assert_eq!(ledger.unread.len(), 2);
        assert!(
            ledger
                .render(crate::paint::ColorMode::Plain)
                .contains("`from`"),
            "{}",
            ledger.render(crate::paint::ColorMode::Plain)
        );
    }

    /// Inside a task the same key is a refusal, because the task may not be the
    /// debt this engine read out of it.
    #[test]
    fn a_task_level_key_this_engine_does_not_read_refuses_the_task() {
        let block = payload(
            "\
tasks:
  - id: AD-1
    statement: a statement
    owner: an owner
    until: 2027-01-01
    to: 4.0.0
    pairs:
      - {path: docs/a.md, rule: facet.required.missing}
",
        );
        let declared = read(&block, &RULES);
        assert!(declared.unread.is_empty(), "{:?}", declared.unread);
        assert!(declared.tasks.is_empty());
        assert_eq!(declared.refused.len(), 1);
        assert_eq!(declared.refused[0].task, "AD-1");
        assert!(
            declared.refused[0].why.contains("`to`"),
            "{:?}",
            declared.refused
        );

        // A refused task holds nothing, so the finding it named is reported.
        let (kept, _) = apply(
            vec![finding("docs/a.md", "facet.required.missing")],
            declared,
            day("2026-08-13"),
        );
        assert_eq!(kept.len(), 1);
    }

    /// And inside a pair, which is the innermost place an author writes one.
    #[test]
    fn a_pair_key_this_engine_does_not_read_refuses_the_task() {
        let block = one_task("      - {path: docs/a.md, rule: facet.required.missing, note: soon}");
        let declared = read(&block, &RULES);
        assert!(declared.tasks.is_empty());
        assert!(
            declared.refused[0].why.contains("a pair declares `note`"),
            "{:?}",
            declared.refused
        );
    }

    /// A block with no tasks accounts for nothing and says so.
    #[test]
    fn a_block_with_no_tasks_is_refused_rather_than_read_as_no_debt() {
        let declared = read(&payload("to: acme/x\n"), &RULES);
        assert!(declared.tasks.is_empty());
        assert_eq!(declared.refused.len(), 1);
        // And the key it does declare is named rather than passed over.
        assert_eq!(declared.unread.len(), 1);
        assert_eq!(declared.unread[0].key, "to");
    }

    /// A task that declares no pair accounts for nothing.
    #[test]
    fn a_task_with_an_empty_pair_list_is_refused() {
        let block = payload(
            "\
tasks:
  - id: AD-1
    statement: a statement
    owner: an owner
    until: 2027-01-01
    pairs: []
",
        );
        let declared = read(&block, &RULES);
        assert!(declared.tasks.is_empty());
        assert!(
            declared.refused[0].why.contains("accounts for nothing"),
            "{:?}",
            declared.refused
        );
    }

    /// The first task that names a pair holds it, and only one does.
    ///
    /// Two tasks that name one pair is an authoring mistake, and the number
    /// that matters is that the pair is counted once. A payload whose parts
    /// sum to more than the findings it holds is a payload nobody can audit.
    #[test]
    fn a_pair_named_by_two_tasks_is_held_once() {
        let block = payload(
            "\
tasks:
  - id: AD-1
    statement: first
    owner: an owner
    until: 2027-01-01
    pairs:
      - {path: docs/a.md, rule: facet.required.missing}
  - id: AD-2
    statement: second
    owner: another owner
    until: 2027-01-01
    pairs:
      - {path: docs/a.md, rule: facet.required.missing}
",
        );
        let (kept, ledger) = apply(
            vec![finding("docs/a.md", "facet.required.missing")],
            read(&block, &RULES),
            day("2026-08-13"),
        );
        assert!(kept.is_empty());
        assert_eq!(ledger.pending.len(), 1);
        assert_eq!(ledger.open(), 1);
        assert_eq!(ledger.tasks[0].held, 1);
        assert_eq!(ledger.tasks[1].held, 0);
        // The second task reports its pair as closed, which is true of this
        // run: nothing it named was reported under it.
        assert_eq!(ledger.tasks[1].closed.len(), 1);
    }

    /// [Distribution and federation](../../../../docs/spec/distribution-and-federation.md): "A migration state past its expiry is a finding against the
    /// owner." One finding, naming the task and the owner.
    #[test]
    fn an_expired_task_raises_a_finding_naming_it_and_its_owner() {
        let block = one_task("      - {path: docs/a.md, rule: facet.required.missing}");
        let declared = read(&block, &RULES);
        let findings = expired(&declared, "SOURCE", day("2027-01-02"));
        assert_eq!(findings.len(), 1);
        assert_eq!(findings[0].rule, RULE);
        assert_eq!(findings[0].severity, Severity::Error);
        assert_eq!(findings[0].path, "SOURCE");
        assert!(findings[0].message.contains("AD-1"), "{:?}", findings[0]);
        assert!(
            findings[0].message.contains("the docs guild"),
            "{:?}",
            findings[0]
        );
    }

    /// `until` is the last day a task holds, matching [`apply`]'s own
    /// boundary.
    #[test]
    fn a_task_not_yet_expired_raises_no_finding() {
        let block = one_task("      - {path: docs/a.md, rule: facet.required.missing}");
        let declared = read(&block, &RULES);
        assert!(expired(&declared, "SOURCE", day("2027-01-01")).is_empty());
        assert!(expired(&declared, "SOURCE", day("2026-12-31")).is_empty());
    }

    /// The guard behind Done-when clause 4: no task at all raises no finding.
    #[test]
    fn no_task_at_all_raises_no_finding() {
        let declared = Declared::default();
        assert!(expired(&declared, "SOURCE", day("2099-01-01")).is_empty());
    }

    /// The loophole this rule closes in the same change: nothing else stops
    /// an open task from naming a pair against this very rule and absorbing a
    /// different, actually-lapsed task's expiry finding, because every pair
    /// this rule's own findings could match shares one path, the source.
    #[test]
    fn a_pair_naming_this_rule_is_refused() {
        let block = one_task("      - {path: SOURCE, rule: adoption.task.expired}");
        let declared = read(&block, &RULES);
        assert!(declared.tasks.is_empty());
        assert_eq!(declared.refused.len(), 1);
        assert!(
            declared.refused[0].why.contains("adoption.task.expired"),
            "{:?}",
            declared.refused
        );
    }

    /// `Plain` writes no escape sequence anywhere in the ledger. `Ansi`
    /// colors every task identifier magenta — the role `crate::paint`'s
    /// palette names for an adoption-task identifier — and rewrites no word.
    #[test]
    fn every_task_identifier_carries_color_only_under_ansi() {
        let block = one_task("      - {path: docs/a.md, rule: facet.required.missing}");
        let declared = read(&block, &RULES);
        let (_, ledger) = apply(
            vec![finding("docs/a.md", "facet.required.missing")],
            declared,
            day("2026-08-13"),
        );

        let plain = ledger.render(crate::paint::ColorMode::Plain);
        assert!(!plain.contains('\x1b'), "{plain:?}");
        assert!(plain.contains("AD-1"), "{plain:?}");

        let ansi = ledger.render(crate::paint::ColorMode::Ansi);
        assert!(ansi.contains('\x1b'), "{ansi:?}");
        assert!(ansi.contains("AD-1"), "{ansi:?}");
    }

    /// #1495: each of the five kinds of ledger line stays one line however long
    /// it is, so a fill restored on any one of them fails here. The open line,
    /// the lapsed line, the statement, the refused line and the unread line
    /// below each pass 120 columns, the widest a caller can ask for (`--wide`
    /// clamps `COLUMNS` to 120), so an inner fill at any width a report can be
    /// laid out at breaks one of them and fails here.
    #[test]
    fn a_long_ledger_line_of_each_kind_is_left_for_the_report_to_fill() {
        let block = payload(
            "\
to: acme/x
tasks:
  - id: AD-1
    statement: the corpus states no summary on any of the documents that the design shelf holds, and each one of them owes one before the next release of the corpus
    owner: the documentation guild of the platform group, which owns every open task in this ledger
    until: 2027-01-01
    pairs:
      - {path: docs/a.md, rule: facet.required.missing}
  - id: AD-2
    statement: a statement
    owner: the documentation guild of the platform group, which owns the lapsed task and every pair it named
    until: 2026-01-01
    pairs:
      - {path: docs/b.md, rule: facet.required.missing}
  - id: AD-3-a-task-identifier-long-enough-to-pass-the-widest-width-on-its-own
    statement: a statement
    owner: an owner
    until: 2027-01-01
    pairs: []
",
        );
        let (_, ledger) = apply(
            vec![
                finding("docs/a.md", "facet.required.missing"),
                finding("docs/b.md", "facet.required.missing"),
            ],
            read(&block, &RULES),
            day("2026-08-13"),
        );
        for mode in [
            crate::paint::ColorMode::Plain,
            crate::paint::ColorMode::Ansi,
        ] {
            let text = ledger.render(mode);
            let lines: Vec<&str> = text.lines().collect();
            let starts = [
                "adoption",
                "  1 pairs open, 0 closed, holding 1 finding, in 2 tasks",
                "  AD-1",
                "    the corpus states no summary",
                "  AD-2",
                "    a statement",
                "  AD-3-a-task",
                "  the block declares `to`",
            ];
            let plain = strip_ansi(&text);
            let plain_lines: Vec<&str> = plain.lines().collect();
            assert_eq!(
                plain_lines.len(),
                starts.len(),
                "one line per entry under {mode:?}:\n{text}"
            );
            for (line, start) in plain_lines.iter().zip(starts) {
                assert!(line.starts_with(start), "{line:?} does not start {start:?}");
            }
            for at in [2, 3, 4, 6, 7] {
                assert!(
                    plain_lines[at].chars().count() > 120,
                    "line {at} is meant to pass 120 columns: {:?}",
                    plain_lines[at]
                );
            }
            assert_eq!(lines.len(), plain_lines.len());
        }
    }

    /// The terminal and piped outputs are the same bytes when both are
    /// rendered and the colored version has its SGR sequences stripped.
    ///
    /// The ledger fills no line itself (#1495): the text report fills the
    /// checks block once, after it is composed. So what this holds is that
    /// painting changes nothing but the escape sequences around the task
    /// identifier, and that the ledger hands the report the same words and the
    /// same line breaks under either mode.
    #[test]
    fn a_painted_ledger_is_the_plain_ledger_with_escapes_added() {
        let block = one_task("      - {path: docs/a.md, rule: facet.required.missing}");
        let declared = read(&block, &RULES);
        let (_, ledger) = apply(
            vec![finding("docs/a.md", "facet.required.missing")],
            declared,
            day("2026-08-13"),
        );

        let plain = ledger.render(crate::paint::ColorMode::Plain);
        let ansi = ledger.render(crate::paint::ColorMode::Ansi);

        // Strip SGR sequences: \033[<digits>m format.
        let stripped = strip_ansi(&ansi);

        assert_eq!(stripped, plain, "stripped ANSI output does not match plain");
    }

    /// Strip ANSI SGR sequences from text. Removes sequences like \033[35m and \033[0m.
    #[allow(clippy::while_let_on_iterator)]
    fn strip_ansi(text: &str) -> String {
        let mut result = String::new();
        let mut chars = text.chars();
        while let Some(ch) = chars.next() {
            if ch == '\x1b' {
                // Skip escape sequence: \033[...m by consuming until we see 'm'.
                // This pattern requires while let because we need to break the
                // inner loop while continuing the outer one.
                while let Some(c) = chars.next() {
                    if c == 'm' {
                        break;
                    }
                }
            } else {
                result.push(ch);
            }
        }
        result
    }

    /// #2458: the ledger names a closed pair whose document is gone, beside
    /// the one path where its rule now fails, and the command that moves it.
    #[test]
    fn a_closed_pair_at_a_path_that_is_gone_names_the_move() {
        let declared = read(
            &one_task("      - {path: docs/setup.md, rule: facet.required.missing}"),
            &RULES,
        );
        let moved_to = finding("docs/setup-engine.md", "facet.required.missing");
        let (kept, ledger) = apply(vec![moved_to], declared, day("2026-08-13"));
        let gone = moves(&ledger, &kept, |_| true, |path| path != "docs/setup.md");
        assert_eq!(gone.len(), 1, "one closed pair at a path that is gone");
        assert_eq!(
            gone[0].line(),
            "the pair at docs/setup.md closed because nothing stands there, and facet.required.missing fails at docs/setup-engine.md, which no task holds. If docs/setup.md moved to docs/setup-engine.md, run headwater infer --move docs/setup.md docs/setup-engine.md"
        );
        let mut ledger = ledger;
        ledger.moved = gone;
        assert!(
            ledger
                .render(crate::paint::ColorMode::Plain)
                .contains("\n  the pair at docs/setup.md closed because nothing stands there"),
            "the ledger renders the line after the task lines"
        );
    }

    /// A closed pair whose file still stands is debt worked off, and it gets
    /// no line, however many paths fail its rule.
    #[test]
    fn a_closed_pair_whose_file_stands_names_no_move() {
        let declared = read(
            &one_task("      - {path: docs/setup.md, rule: facet.required.missing}"),
            &RULES,
        );
        let elsewhere = finding("docs/other.md", "facet.required.missing");
        let (kept, ledger) = apply(vec![elsewhere], declared, day("2026-08-13"));
        assert_eq!(ledger.tasks[0].closed.len(), 1, "the pair closed");
        assert!(moves(&ledger, &kept, |_| true, |_| true).is_empty());
    }

    /// Only a finding that fails a strict run is where debt moved to. A finding
    /// of another rule, or one that fails nothing, is not.
    #[test]
    fn a_move_names_only_a_failing_finding_of_the_same_rule() {
        let declared = read(
            &one_task("      - {path: docs/setup.md, rule: facet.required.missing}"),
            &RULES,
        );
        let findings = vec![
            finding("docs/a.md", "voice.forbidden_construction"),
            finding("docs/b.md", "facet.required.missing"),
        ];
        let (kept, ledger) = apply(findings, declared, day("2026-08-13"));
        let gone = |_: &str| false;
        assert!(
            moves(&ledger, &kept, |_| false, gone).is_empty(),
            "a finding that fails nothing names no move"
        );
        // Both fail a strict run here, so only the rule can tell them apart.
        let named = moves(&ledger, &kept, |_| true, gone);
        assert_eq!(named.len(), 1);
        assert_eq!(
            named[0].to,
            vec!["docs/b.md".to_string()],
            "the other rule is not a candidate"
        );
    }

    /// Two candidates give the count form, which names no path as the move.
    #[test]
    fn two_candidate_paths_give_the_count_form() {
        let declared = read(
            &one_task("      - {path: docs/setup.md, rule: facet.required.missing}"),
            &RULES,
        );
        let findings = vec![
            finding("docs/b.md", "facet.required.missing"),
            finding("docs/c.md", "facet.required.missing"),
            finding("docs/c.md", "facet.required.missing"),
        ];
        let (kept, ledger) = apply(findings, declared, day("2026-08-13"));
        let named = moves(&ledger, &kept, |_| true, |_| false);
        assert_eq!(
            named[0].line(),
            "the pair at docs/setup.md closed because nothing stands there, and facet.required.missing fails at 2 paths that no task holds. If docs/setup.md moved, run headwater infer --move docs/setup.md <new path>"
        );
    }

    /// A task past its end date holds nothing and names no move: its pairs
    /// are reported as findings already.
    #[test]
    fn an_expired_task_names_no_move() {
        let declared = read(
            &one_task("      - {path: docs/setup.md, rule: facet.required.missing}"),
            &RULES,
        );
        let findings = vec![finding("docs/b.md", "facet.required.missing")];
        let (kept, ledger) = apply(findings, declared, day("2027-06-01"));
        assert!(moves(&ledger, &kept, |_| true, |_| false).is_empty());
    }
}
