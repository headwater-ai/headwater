// SPDX-License-Identifier: Apache-2.0
//! The CI adapters: one run of the check layer, in a vocabulary a platform
//! reads.
//!
//! [The engine architecture](../../../../docs/spec/engine-architecture.md#ci-adapters): "The
//! engine emits findings. Adapters translate them to the native vocabulary of a
//! platform: annotations, check runs, job summaries, review comments. Adapters
//! are thin and swappable so that no forge is privileged in the core."
//!
//! # Four formats, and one dispatcher over them
//!
//! [The engine architecture](../../../../docs/spec/engine-architecture.md) fixes the set: `text`, `json`, `sarif`, `markdown`. [`render`] writes
//! every one of them, and it is the only place any caller turns a run into
//! bytes. [`text`] needs the census and the graph as well as the run, so
//! [`render`] takes all three. The three translations ignore the graph, and
//! they read one value of the census, its corpus tree, which every format
//! states (HW-OBL-0028).
//! One argument list that says more than a translation needs is the price of a
//! single dispatcher. The alternative is a `None` arm for `text` and a caller
//! that composes that format for itself, which costs one composition per
//! caller: `headwater check` is one such caller and the MCP `check` tool is
//! another, and a terminal and an agent that read different text are reading
//! about different corpora as far as either can tell.
//!
//! # Why this is a crate and not a module of `headwater-check`
//!
//! The dependency direction is the boundary [the design departures](../../../../docs/spec/design-departures.md) asks for.
//! [Departure 6](../../../../docs/spec/design-departures.md): "a
//! platform-neutral core with thin adapters. No forge, tracker, or cloud is
//! privileged. More than one adapter exists from the start, and that enforces
//! the adapter boundary." A module inside the runner could reach a check. A
//! crate above it cannot, and the compiler is what says so rather than a
//! review. Nothing in `headwater-check` names this crate.
//!
//! # Two adapters and one neutral serialization, which is what "more than one"
//! buys
//!
//! [`Format::Sarif`] and [`Format::Markdown`] translate into two platform
//! vocabularies that [the engine architecture](../../../../docs/spec/engine-architecture.md) names: a check run, which a forge ingests as SARIF,
//! and a job summary, which a forge renders as Markdown. They lose different
//! things, and that is the point of shipping both. One adapter cannot show
//! where the boundary is, because everything it needs is in the core by
//! definition.
//!
//! [`Format::Json`] is not an adapter. It is the finding shape
//! [the assurance model](../../../../docs/spec/assurance-model.md#findings) already
//! declares, written out, for an adapter that this repository did not write.
//! Being nobody else's vocabulary bought it an empty loss set for a year and it
//! does not any more: see [`json::LOSS`].
//!
//! # Every format declares a loss set
//!
//! [Distribution and federation](../../../../docs/spec/distribution-and-federation.md#an-export-is-a-projection-and-it-declares-what-it-dropped)
//! requires an emitter to declare "the node classes, edge classes, and
//! attributes that its target cannot carry, each with a reason". A finding is
//! not a node, so [`Loss`] here is about a *field of a run* rather than about a
//! class of the graph, and it is deliberately not
//! `headwater_generate::export::Loss`. Two subjects, two types, and an adapter
//! that depended on the graph emitters to say what a job summary drops would
//! have the boundary above pointing the wrong way.
//!
//! What the two share is the doctrine. A declaration is a claim, and a census
//! is the audit of it. [`census`] is that audit: every finding of a run is in
//! the output, whatever its escape class, or the format declared why not.
//!
//! # The engine emits and never orders
//!
//! No output here carries a verdict about a merge. `--strict` decides an exit
//! status and the artifact says the same thing whether or not the flag was
//! given, because the posture is the control's
//! ([the check layer](../../../../docs/spec/check-layer.md#severity-is-the-checks-posture-is-the-controls))
//! and the landing order is the forge's.

pub mod json;
pub mod markdown;
pub mod sarif;
pub mod text;

use headwater_census::census::Census as Taken;
use headwater_check::adoption::Task;
use headwater_check::paint::visible;
use headwater_check::suppression::Suppression;
use headwater_check::{Finding, Run, Severity};
use headwater_graph::Graph;
use headwater_yaml::{Spanned, Value};
use std::collections::HashMap;

/// The name this tool reports under, in every format that names it.
pub const TOOL: &str = "headwater";

/// Where a reader finds out what the tool is.
pub const TOOL_URI: &str = "https://github.com/headwater-ai/headwater";

headwater_check::enumerated! {
    /// One output format of `headwater check`.
    ///
    /// The set is closed by [the engine architecture](../../../../docs/spec/engine-architecture.md#cli)
    /// and this enum is that list. It is deliberately not
    /// `headwater_generate::Emitter`: `export --format` names a vocabulary for the
    /// *graph* and `check --format` names one for the *findings*, the two lists
    /// share the word `json` and mean different artifacts by it, and one enum over
    /// both would let `check --format shacl` parse.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum Format {
        /// The report a person reads in a terminal, in the engine's own words. See
        /// [`text`].
        Text,
        /// The finding shape [the assurance model](../../../../docs/spec/assurance-model.md) declares. Not an adapter.
        Json,
        /// Static Analysis Results Interchange Format 2.1.0 (OASIS), which is what
        /// a forge ingests as a check run.
        Sarif,
        /// A job summary or a review comment, which is the other vocabulary [the engine architecture](../../../../docs/spec/engine-architecture.md)
        /// names.
        Markdown,
    }
    /// Every format, in the order [the engine architecture](../../../../docs/spec/engine-architecture.md) lists them.
    const ALL;
}

impl Format {
    pub fn name(self) -> &'static str {
        match self {
            Format::Text => "text",
            Format::Json => "json",
            Format::Sarif => "sarif",
            Format::Markdown => "markdown",
        }
    }

    pub fn parse(text: &str) -> Option<Format> {
        Format::ALL.into_iter().find(|format| format.name() == text)
    }

    /// What this format cannot carry, and why.
    ///
    /// **An empty set here would be audited by nothing.** [`census`] resolves
    /// each declared entry's carrier against the emitted bytes and holds every
    /// finding of the run to the output. A set with no entry has no carrier to
    /// resolve, so it passes over any artifact whatever the run carried, and
    /// the audit is over the declaration rather than over the completeness of
    /// the format. No empty set here has ever been the claim that a format
    /// drops nothing, and nothing here could have held such a claim.
    ///
    /// Two formats did stand on an emptier reading, and both have given it up.
    /// A loss is a member of a *target* vocabulary that a run has no value for,
    /// and neither the terminal nor this engine's own emitted shape is a target
    /// somebody else fixed. That argument holds for a member either one could
    /// add on demand. It does not hold for a value the engine computes, a run
    /// carries, and the artifact does not write, which is what [`text::LOSS`]
    /// and [`json::LOSS`] each declare one of. The terminal report still
    /// carries more than the other three in every other respect, because the
    /// census and the graph are in it.
    pub fn loss(self) -> &'static [Loss] {
        match self {
            Format::Json => json::LOSS,
            Format::Text => text::LOSS,
            Format::Sarif => sarif::LOSS,
            Format::Markdown => markdown::LOSS,
        }
    }
}

/// One entry of a format's loss set: something a run carries, the target
/// vocabulary has no member for, and the reason.
///
/// [`Loss::carrier`] names where the value went instead. A property bag is not
/// a member of the vocabulary, so a value that rides in one is still a loss for
/// every consumer that reads the vocabulary alone. Saying which is the
/// difference between a loss set and an apology.
///
/// The carrier is a structure rather than the sentence it renders as, because
/// [`census`] resolves it against the emitted bytes. A `&'static str` there is
/// a claim in prose, and a claim in prose is what this crate shipped: SARIF
/// declared that the coverage went to `run.properties.headwater.coverage` while
/// three of the seven values coverage reports went nowhere, and no run read the
/// declaration against the document.
#[derive(Clone, Copy, Debug)]
pub struct Loss {
    pub field: &'static str,
    pub reason: &'static str,
    pub carrier: Carrier,
}

impl Loss {
    /// Where the value went, as the one sentence every artifact writes.
    ///
    /// The rendering is here and in no emitter, so the declaration and the
    /// string a consumer reads cannot disagree.
    pub fn carried_in(&self) -> String {
        self.carrier.render()
    }
}

/// One place in an artifact that a lost value went, and what it holds there.
///
/// `at` is the path from the object the [`Carrier`] is relative to. `members`
/// are the members of the value at `at` that the entry claims are there, and it
/// is empty where the value at `at` is the whole of what was carried. Empty is
/// a statement and not a default: [`holds`] reports an entry adrift when its
/// `members` are empty and the value at `at` is a map, because a map has names
/// the entry could have listed.
///
/// The two grains are not decoration. A carrier that named a block alone would
/// pass over a block emptied of everything but its own name, which is the shape
/// of the defect this type exists to catch: an entry that said "the coverage is
/// in this bag" over a bag that held four of the seven values.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Place {
    pub at: &'static [&'static str],
    pub members: &'static [&'static str],
}

impl Place {
    /// The path, dotted, with no statement about which object it starts from.
    fn path(&self) -> String {
        self.at.join(".")
    }
}

/// Whether a run writes a [`Carrier::Run`] place, read off the run and never
/// off the artifact.
///
/// A predicate rather than a flag, because a member written on some runs and
/// not on others is the case a presence test cannot audit. It reads the run,
/// which is what the emitter reads, so a drift between the two fails the census
/// rather than passing it.
pub type OnRun = fn(&Run) -> bool;

/// Whether one reported finding's record carries a [`Carrier::PerFinding`]
/// place.
pub type OnFinding = fn(&Reported<'_>, &Run) -> bool;

/// Every run writes it.
pub fn every_run(_: &Run) -> bool {
    true
}

/// A run that was told about a change writes it, and a full-corpus run does
/// not.
pub fn a_scoped_run(run: &Run) -> bool {
    run.change.is_some()
}

/// A run that `check --path` narrowed writes it, and a run with no filter does
/// not (#2101).
pub fn a_filtered_run(run: &Run) -> bool {
    run.filter.is_some()
}

/// Every record carries it.
pub fn every_finding(_: &Reported<'_>, _: &Run) -> bool {
    true
}

/// Where a value the target vocabulary cannot hold went instead.
///
/// Four cases, and the split is what lets [`census`] say "this entry was not
/// audited" rather than reporting it as one that passed. The two that name a
/// member of the artifact are resolved against the emitted bytes. The two that
/// do not are counted, and the count stands in the census beside the held ones.
/// No `PartialEq`. Two of these variants hold a function pointer, and a
/// comparison of those compares addresses the compiler is free to merge or to
/// duplicate, which is a comparison that answers a question nobody asked.
#[derive(Clone, Copy, Debug)]
pub enum Carrier {
    /// Nowhere. A consumer that holds these bytes cannot recover the value.
    Nowhere,
    /// Outside these bytes, by the means named. A second command or a second
    /// format, in prose because it is not a path into this artifact.
    Elsewhere(&'static str),
    /// Members of the artifact's run object, on the runs `when` names.
    Run {
        places: &'static [Place],
        when: OnRun,
    },
    /// Members of the record the artifact writes per reported finding, on the
    /// records `when` names.
    PerFinding {
        places: &'static [Place],
        when: OnFinding,
    },
}

impl Carrier {
    /// The sentence an artifact carries in its `carried_in` member.
    ///
    /// A [`Carrier::Run`] place is written with a `run.` prefix and a
    /// [`Carrier::PerFinding`] place without one, which is the notation the
    /// SARIF entries already used and a difference a reader could not otherwise
    /// see. Two places join with `and`, because an entry whose value reached
    /// two members has to name both.
    pub fn render(&self) -> String {
        let joined = |places: &[Place], prefix: &str| {
            places
                .iter()
                .map(|place| format!("{prefix}{}", place.path()))
                .collect::<Vec<String>>()
                .join(" and ")
        };
        match self {
            Carrier::Nowhere => String::new(),
            Carrier::Elsewhere(text) => (*text).to_string(),
            Carrier::Run { places, .. } => joined(places, "run."),
            Carrier::PerFinding { places, .. } => joined(places, ""),
        }
    }

    /// Whether [`census`] can hold this entry to the bytes.
    pub fn names_a_member(&self) -> bool {
        matches!(self, Carrier::Run { .. } | Carrier::PerFinding { .. })
    }
}

/// Which escape mechanism holds a finding back, in the precedence
/// [the assurance model](../../../../docs/spec/assurance-model.md#suppression) fixes:
/// waiver, then migration-pending, then suppression.
///
/// Two variants rather than three, because this engine has no waiver mechanism
/// and a variant nothing constructs is a claim with no instance behind it. The
/// run reports the absence in the same sentence that reports the other two, and
/// [`sarif`] states what happens to the mapping when a waiver arrives.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Escape {
    /// A task of the adoption payload holds it: declared debt with an owner and
    /// an expiry ([distribution and federation](../../../../docs/spec/distribution-and-federation.md#between-majors-the-corpus-is-legitimately-between-valid-states)).
    MigrationPending,
    /// A directive in the source hides it: one author's local judgment.
    Suppression,
}

impl Escape {
    pub fn name(self) -> &'static str {
        match self {
            Escape::MigrationPending => "migration-pending",
            Escape::Suppression => "suppression",
        }
    }
}

/// One finding of a run, with what became of it.
///
/// The union that every format writes. A reader of [`Run::findings`] alone sees
/// what was reported and cannot see what was held or hidden, and the whole
/// question a CI surface answers is which of the three a line is.
pub struct Reported<'a> {
    pub finding: &'a Finding,
    /// `None` for a live finding.
    pub escape: Option<Escape>,
    /// The task that holds it, for [`Escape::MigrationPending`].
    pub task: Option<&'a Task>,
    /// The directive that hides it, for [`Escape::Suppression`].
    pub directive: Option<&'a Suppression>,
    /// The `posture: blocking` control that makes this live finding stop a
    /// strict run, from [`Run::blocked_by`]. `None` for an escaped finding,
    /// which blocks nothing (#2015).
    pub blocked_by: Option<&'a str>,
    /// The blocking control that leaves this live finding out of its gate,
    /// from [`Run::spared_by`]. `None` for an escaped finding (#2100).
    pub spared_by: Option<&'a str>,
    /// What the change did to the files this finding's edge reaches, from
    /// [`Run::class_of`], for a live suspect finding of a change-scoped run
    /// (#2100, #2028).
    pub touched: Option<&'a headwater_check::spare::Classified>,
}

impl Reported<'_> {
    /// Whether a reader of the report sees this finding among the findings.
    pub fn is_live(&self) -> bool {
        self.escape.is_none()
    }
}

/// Every finding of a run, live and escaped, in the one order [the check layer](../../../../docs/spec/check-layer.md) fixes.
///
/// The three sources are disjoint by construction: the runner applies the
/// adoption payload first and the directives second, so a held finding never
/// reaches a directive. Sorting the union rather than concatenating three
/// sequences is what makes the output stable when a finding moves from one
/// bucket to another.
pub fn reported(run: &Run) -> Vec<Reported<'_>> {
    let mut all: Vec<Reported<'_>> = Vec::new();
    for finding in &run.findings {
        all.push(Reported {
            finding,
            escape: None,
            task: None,
            directive: None,
            blocked_by: run.blocked_by(finding),
            spared_by: run.spared_by(finding),
            touched: run.class_of(finding),
        });
    }
    for finding in &run.adoption.pending {
        all.push(Reported {
            finding,
            escape: Some(Escape::MigrationPending),
            task: run.adoption.tasks.iter().find(|task| {
                task.pairs
                    .iter()
                    .any(|pair| pair.rule == finding.rule && pair.path == finding.path)
            }),
            directive: None,
            blocked_by: None,
            spared_by: None,
            touched: None,
        });
    }
    for (finding, directive) in run.suppressions.hidden_findings() {
        all.push(Reported {
            finding,
            escape: Some(Escape::Suppression),
            task: None,
            directive: Some(directive),
            blocked_by: None,
            spared_by: None,
            touched: None,
        });
    }
    all.sort_by(|left, right| left.finding.order().cmp(&right.finding.order()));
    all
}

/// What a format carried, and what its loss set accounted for.
///
/// The audit of the claim a loss set makes, in the shape
/// [distribution and federation](../../../../docs/spec/distribution-and-federation.md#an-export-is-a-projection-and-it-declares-what-it-dropped)
/// fixes for the graph emitters: "Every node and every edge in the graph is
/// either present in the output, or accounted for by a declared loss reason."
/// Here the denominator is every finding of the run rather than every node of
/// the graph, and the rest of the sentence is the same one.
///
/// # A loss set makes two claims and this holds both
///
/// The first three fields are the finding claim: every finding of the run is in
/// the output. The last four are the **carrier** claim, which nothing audited
/// until this type held it. An entry that says a value went to a member of the
/// artifact is a statement about the emitted bytes, and it was a statement a
/// recorded artifact held and nothing else. That is how one entry stood while it
/// named the whole of the coverage and pointed at four of its seven values.
///
/// `entries == held + adrift.len() + unaudited` on every census, which
/// [`Census::accounts`] states. An entry that fell out of all three outcomes
/// would be an entry nothing looked at and nothing reported, which is the state
/// this type exists to make impossible.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Census {
    /// The findings this format writes a record for, which [`recorded`] names.
    /// Every reported finding for three of the four formats, and the live ones
    /// for the text report.
    pub findings: usize,
    pub carried: usize,
    /// Findings the output does not carry and no loss reason covers. A
    /// non-empty list is a defect in the adapter, not a fact about the corpus.
    pub unaccounted: Vec<String>,
    /// Loss entries the format declares.
    pub entries: usize,
    /// Entries whose carrier names members of this artifact, where the artifact
    /// agrees with the run about every one of them: there where this run has a
    /// value, and absent where it has none.
    pub held: usize,
    /// Entries whose carrier and artifact disagree. A non-empty list is a defect
    /// in the adapter, in the sense [`Census::unaccounted`] is one: the emitter
    /// and its own declaration have come apart, and the declaration is what a
    /// consumer reads.
    pub adrift: Vec<String>,
    /// Entries that name no member of this artifact: the value went nowhere, or
    /// it went somewhere these bytes are not. Counted rather than passed over,
    /// because "nothing here audits this" and "this was audited and it held" are
    /// different results, and only one of them is evidence.
    pub unaudited: usize,
}

impl Census {
    pub fn is_defective(&self) -> bool {
        !self.unaccounted.is_empty() || !self.adrift.is_empty()
    }

    /// Every declared entry reached one of the three outcomes.
    pub fn accounts(&self) -> bool {
        self.entries == self.held + self.adrift.len() + self.unaudited
    }

    /// What a caller prints when the audit fails.
    ///
    /// One rendering, because the three callers of [`census`] wrote three of
    /// them and a fourth outcome would have reached one caller. Empty when the
    /// census found no defect.
    pub fn complaint(&self, format: Format) -> String {
        let mut out = String::new();
        if !self.unaccounted.is_empty() {
            out.push_str(&format!(
                "the {} adapter dropped {} of {} findings with no declared loss reason:\n",
                format.name(),
                self.unaccounted.len(),
                self.findings
            ));
            for missing in &self.unaccounted {
                out.push_str(&format!("  {missing}\n"));
            }
        }
        if !self.adrift.is_empty() {
            out.push_str(&format!(
                "the {} loss set declares {} of {} carriers that this artifact does not agree with:\n",
                format.name(),
                self.adrift.len(),
                self.entries
            ));
            for adrift in &self.adrift {
                out.push_str(&format!("  {adrift}\n"));
            }
        }
        out
    }
}

/// The objects a loss carrier's paths start from, read out of the bytes.
///
/// The artifact is parsed rather than searched. `headwater_yaml::load` is the
/// reader that `headwater_yaml::json` names as the other half of its writer,
/// because JSON is a subset of the YAML 1.2 core schema that loader implements.
/// A search would carry the defect the finding half of [`census`] carried until
/// [`records`] replaced it: a substring reaches a document's index of names as
/// readily as its records.
struct Objects<'a> {
    /// What a [`Carrier::Run`] place is relative to.
    run: &'a Spanned<Value>,
    /// One record per reported finding, in [`reported`] order, which is the
    /// order both emitters write them in.
    records: &'a [Spanned<Value>],
}

/// Where those two objects are in each format's document.
///
/// `None` for a format whose artifact is prose. That is not a pass: a carrier
/// that names a member of such an artifact reaches [`Census::adrift`], because a
/// member path into a document nothing can parse is a claim nothing can hold.
fn objects<'a>(format: Format, root: &'a Spanned<Value>) -> Option<Objects<'a>> {
    let empty: &'a [Spanned<Value>] = &[];
    let seq = |value: Option<&'a Spanned<Value>>| {
        value
            .and_then(|found| found.value.as_seq())
            .unwrap_or(empty)
    };
    match format {
        Format::Sarif => {
            let runs = root.value.as_map()?.get("runs")?.value.as_seq()?;
            let run = runs.first()?;
            Some(Objects {
                run,
                records: seq(run.value.as_map()?.get("results")),
            })
        }
        Format::Json => Some(Objects {
            run: root,
            records: seq(root.value.as_map()?.get("findings")),
        }),
        Format::Text | Format::Markdown => None,
    }
}

/// One step of a member path, and then the next.
fn member<'a>(value: &'a Spanned<Value>, path: &[&str]) -> Option<&'a Spanned<Value>> {
    let mut at = value;
    for key in path {
        at = at.value.as_map()?.get(key)?;
    }
    Some(at)
}

/// Whether one object carries one place: the path resolves, the value under it
/// is not a bag the entry declined to name, and every member the place names is
/// under it.
///
/// The middle clause is the one
/// [checks and cache](../../../../docs/subsystems/checks-and-cache.md#every-format-declares-a-loss-set-and-a-census-audits-it)
/// states and this function used not to hold. An entry whose `members` are
/// empty says the value at `at` is the whole of what was carried, and a map
/// is never that: a map has named members, so there is always a list an honest
/// entry could have written, and stopping at the bag is the vaguer carrier
/// that #233 shipped. A scalar and a sequence
/// both pass, and they have to: a run value that is one string, or a list of
/// entries with no names of their own, has no members to name and the path is
/// the answer.
fn holds(object: &Spanned<Value>, place: &Place) -> Result<(), String> {
    let Some(at) = member(object, place.at) else {
        return Err(format!("`{}` is not there", place.path()));
    };
    if place.members.is_empty() {
        return match at.value.as_map() {
            Some(bag) => Err(format!(
                "`{}` is a bag of {} members and this entry names none of them",
                place.path(),
                bag.len()
            )),
            None => Ok(()),
        };
    }
    let missing: Vec<&str> = place
        .members
        .iter()
        .copied()
        .filter(|name| member(at, &[name]).is_none())
        .collect();
    match missing.is_empty() {
        true => Ok(()),
        false => Err(format!(
            "`{}` is there and holds none of: {}",
            place.path(),
            missing.join(", ")
        )),
    }
}

/// Every place of one carrier, against one object that either writes it or does
/// not.
///
/// Both directions, because an entry is a statement about the artifact of a run
/// with a value **and** about the artifact of a run without one. A member
/// written where this run has nothing is what makes a reader think the absence
/// of that member means something, and #234 rests on exactly that reading.
fn against(object: &Spanned<Value>, places: &[Place], written: bool) -> Vec<String> {
    places
        .iter()
        .filter_map(|place| match written {
            true => holds(object, place).err(),
            false => member(object, place.at).is_some().then(|| {
                format!(
                    "`{}` is there and this run carries no value for it",
                    place.path()
                )
            }),
        })
        .collect()
}

/// One per-finding carrier, against every record of the artifact.
fn per_finding(
    read: &Objects<'_>,
    places: &[Place],
    when: OnFinding,
    all: &[Reported<'_>],
    run: &Run,
) -> Vec<String> {
    // The record list has to line up with the finding list before a per-record
    // place means anything. Both emitters write one record per `reported` entry,
    // in that order, and a census that assumed it in silence would audit the
    // wrong record after any drift.
    if read.records.len() != all.len() {
        return vec![format!(
            "the artifact writes {} records for {} reported findings",
            read.records.len(),
            all.len()
        )];
    }
    all.iter()
        .zip(read.records)
        .flat_map(|(entry, record)| {
            against(record, places, when(entry, run))
                .into_iter()
                .map(|fault| format!("{fault}, on {}", entry.finding.rule))
                .collect::<Vec<String>>()
        })
        .collect()
}

/// One record of an artifact: the place a format writes one reported finding,
/// and none of the document around it.
///
/// Two strings rather than one, because a finding's rule and its path have to
/// meet inside one record. What this replaced was a pair of `contains` calls
/// over the whole artifact, and every format prints an index of rule names and
/// an index of read paths for reasons of its own, so that reading graded an
/// artifact carrying no findings at all as carrying every one of them.
struct Record {
    /// The path the record names, with the line and column stripped off it.
    path: String,
    /// The text the record's rule has to be found in. No rule name of this
    /// engine is a substring of another, so one containment test names one
    /// rule.
    rule: String,
}

/// One line with its escape sequences removed, so a colored report cuts the way
/// an uncolored one does.
///
/// `headwater check` colors the text report when stdout is a terminal, and the
/// census reads the bytes that terminal was given.
fn plain(line: &str) -> String {
    let mut out = String::new();
    let mut rest = line;
    while let Some(at) = rest.find('\u{1b}') {
        out.push_str(&rest[..at]);
        rest = match rest[at..].find('m') {
            Some(end) => &rest[at + end + 1..],
            None => "",
        };
    }
    out.push_str(rest);
    out
}

/// A location with the numbers a format appended to it removed.
///
/// `Finding::location` writes `path:line:column` and a Markdown row writes
/// `path:line`, so this strips at most two trailing numbers and leaves a path
/// that carries none.
fn bare_path(location: &str) -> &str {
    let mut at = location;
    for _ in 0..2 {
        match at.rsplit_once(':') {
            Some((head, tail))
                if !tail.is_empty() && tail.chars().all(|char| char.is_ascii_digit()) =>
            {
                at = head;
            }
            _ => return at,
        }
    }
    at
}

/// One member of a parsed record, as the string it holds.
fn scalar(value: &Spanned<Value>, path: &[&str]) -> Option<String> {
    let found = member(value, path)?.value.as_scalar()?;
    Some(headwater_yaml::core_schema::as_str(found).to_string())
}

/// The three severity words, from the type that names them.
///
/// The word and never the glyph. `headwater_check::paint::severity_word` writes
/// a glyph beside the word under `Plain` and the colored word alone under
/// `Ansi`, so a reader keyed on the glyph reads a piped report and refuses the
/// one a person sees in a terminal. The word survives both, and [`plain`] is
/// what uncovers it under the second.
fn severity_words() -> [String; 3] {
    [Severity::Error, Severity::Warn, Severity::Info].map(|severity| severity.to_string())
}

/// Every record one artifact writes, cut at the grain its format writes them.
///
/// The two machine formats are parsed and the two prose ones are cut, which is
/// the split the module comment above [`census`] states.
fn records(format: Format, artifact: &str) -> Vec<Record> {
    match format {
        Format::Json | Format::Sarif => parsed_records(format, artifact),
        Format::Markdown => rows(artifact),
        Format::Text => blocks(artifact),
    }
}

/// The records of a machine format, read out of the parsed document.
///
/// Parsed whether or not the loss set names a member. [`Format::Json`] declares
/// no loss at all, so the carrier half below never reaches a parser for that
/// format, and the finding half needs one of its own.
fn parsed_records(format: Format, artifact: &str) -> Vec<Record> {
    let Ok(root) = headwater_yaml::load(artifact) else {
        return Vec::new();
    };
    let Some(read) = objects(format, &root) else {
        return Vec::new();
    };
    read.records
        .iter()
        .filter_map(|record| match format {
            Format::Sarif => Some(Record {
                path: scalar(
                    member(record, &["locations"])?.value.as_seq()?.first()?,
                    &["physicalLocation", "artifactLocation", "uri"],
                )?,
                rule: scalar(record, &["ruleId"])?,
            }),
            _ => Some(Record {
                path: scalar(record, &["path"])?,
                rule: scalar(record, &["rule"])?,
            }),
        })
        .collect()
}

/// The rows of the Markdown tables, and no other line of the page.
///
/// Two tables and one reader over both: the live findings are in the first and
/// the escaped ones are in the `<details>` block under it, and both write the
/// same four columns. The second and the third are read, so a path a message
/// names in the fourth reaches no record.
///
/// A cell ends at a `|` that no backslash comes straight before, which is how
/// a GFM table reads it, and the location cell is read back from the code span
/// `markdown::at` writes: the fence, the padding and each `\|` (#2070).
fn rows(artifact: &str) -> Vec<Record> {
    artifact
        .lines()
        .filter(|line| line.starts_with('|'))
        .filter_map(|line| {
            let mut cells: Vec<&str> = Vec::new();
            let mut from = 0;
            let mut previous = None;
            for (at, char) in line.char_indices() {
                if char == '|' && previous != Some('\\') {
                    cells.push(&line[from..at]);
                    from = at + 1;
                }
                previous = Some(char);
            }
            cells.push(&line[from..]);
            let location = code_span(cells.get(2)?.trim()).replace("\\|", "|");
            Some(Record {
                path: bare_path(&location).to_string(),
                rule: cells.get(3)?.trim().trim_matches('`').to_string(),
            })
        })
        .collect()
}

/// The content of a CommonMark code span: the text inside a fence of equal
/// length, with one space taken from each side where both sides hold one and
/// the text is not all spaces. Text that is not a code span is returned as it
/// is.
fn code_span(cell: &str) -> &str {
    let fence = cell.len() - cell.trim_start_matches('`').len();
    let inner = match fence {
        0 => return cell,
        fence => match cell.len() >= 2 * fence {
            true => &cell[fence..cell.len() - fence],
            false => return cell,
        },
    };
    match inner.len() > 2
        && inner.starts_with(' ')
        && inner.ends_with(' ')
        && !inner.trim().is_empty()
    {
        true => &inner[1..inner.len() - 1],
        false => inner,
    }
}

/// The finding blocks of the text report, and no block around them.
///
/// `text::indent` moves every line of the report two columns right, so a line
/// indented exactly two opens a block and every deeper line continues it.
/// `Finding::render` writes the location on the opening line and the rule on
/// the next, and `headwater_check::fill` never breaks inside a word, so the
/// location arrives whole however the block was laid out.
///
/// A block is a finding block when it names a severity **and** a rule of this
/// engine. That is what tells one from the census, graph, coverage and read-set
/// blocks, each of which opens on a path or a number for a reason of its own,
/// and it is what keeps the `N findings` tally out of the record list.
///
/// Both halves survive color, which is the property this discriminator is
/// chosen for. The glyph does not: `severity_word` writes one under `Plain` and
/// none under `Ansi`, and `headwater check` renders `Ansi` for a person at a
/// terminal and censuses those bytes. A rule name is written unpainted by
/// `Finding::render` and the severity word is inside the escapes that [`plain`]
/// removes, so this reader gives one answer for both renderings.
fn blocks(artifact: &str) -> Vec<Record> {
    let mut found: Vec<Record> = Vec::new();
    for raw in artifact.lines() {
        let line = plain(raw);
        // A location whose path opens with a space is indented past two, so
        // the indent alone would read it as a continuation and drop the
        // finding. The severity marker it closes on, in the bytes as written,
        // is what tells it from the prose lines under it (#2070).
        let opens = line.starts_with("  ")
            && (!line.starts_with("   ") || headwater_check::fill::ends_in_a_severity_marker(raw));
        match opens {
            true => found.push(Record {
                path: bare_path(opening(&line)).to_string(),
                rule: line,
            }),
            false => {
                if let Some(open) = found.last_mut() {
                    open.rule.push('\n');
                    open.rule.push_str(&line);
                }
            }
        }
    }
    let words = severity_words();
    found.retain(|record| {
        let named = |word: &String| {
            record
                .rule
                .split(|char: char| !char.is_ascii_alphanumeric())
                .any(|token| token == word.as_str())
        };
        words.iter().any(named)
            && headwater_check::RULES
                .iter()
                .any(|rule| record.rule.contains(rule))
    });
    found
}

/// The location on the opening line of a text block.
///
/// `Finding::render` writes the location, a space and the severity word, with
/// the glyph before the word under `Plain`. So the location is everything
/// before that word and its glyph, and a path that holds a space arrives whole
/// (#1970). A line that ends in no severity word opens no finding block, and
/// its first word is enough for the filter in [`blocks`] to discard it.
///
/// Only the two columns of the block indent are taken off the front, so a path
/// that opens with a space keeps it (#2070).
fn opening(line: &str) -> &str {
    let line = line.strip_prefix("  ").unwrap_or(line).trim_end();
    for severity in [Severity::Error, Severity::Warn, Severity::Info] {
        let Some(head) = line.strip_suffix(severity.to_string().as_str()) else {
            continue;
        };
        let head = head.trim_end();
        let head = head
            .strip_suffix(headwater_check::paint::glyph(severity))
            .unwrap_or(head)
            .trim_end();
        if !head.is_empty() {
            return head;
        }
    }
    line.split_whitespace().next().unwrap_or_default()
}

/// Why this finding is not among the ones a reader sees, as one sentence.
///
/// Two formats write it: SARIF as the `justification` of a suppression, and the
/// text report as the second line of an escaped finding's record. One sentence
/// rather than two, because a reader who compares the two artifacts of one run
/// is comparing the reason each gives, and two spellings of one reason is the
/// drift [the engine architecture](../../../../docs/spec/engine-architecture.md) makes the library API the answer to.
pub(crate) fn held_by(entry: &Reported<'_>, escape: Escape) -> String {
    match escape {
        Escape::MigrationPending => match entry.task {
            Some(task) => format!(
                "held by the adoption task {}, owned by {}, until {}",
                visible(&task.id),
                visible(&task.owner),
                task.until.render()
            ),
            None => "held by the adoption payload".to_string(),
        },
        Escape::Suppression => match entry.directive {
            Some(directive) => {
                let note = match directive.note.is_empty() {
                    true => String::new(),
                    false => format!(" ({})", visible(&directive.note)),
                };
                format!(
                    "suppressed at {}:{} as {}, until {}{note}",
                    visible(&directive.path),
                    directive.line,
                    directive.reason.name(),
                    directive.until.render()
                )
            }
            None => "suppressed by a directive".to_string(),
        },
    }
}

/// Which of a run's reported findings a format writes a record for.
///
/// All four of them write one per reported finding, escape class included:
/// SARIF and `json` write every one into their record list, Markdown writes the
/// escaped ones into a second table, and the text report writes a record for
/// each under its own heading. So this function holds every format to the whole
/// reported set and the parameter is a hook for the format that stops doing so.
///
/// It has not always been four, and this function is where the exception lived.
/// The text report used to write a block for a live finding alone, so this took
/// a `Format` and subtracted the escaped findings from that one format's
/// denominator — which is what made an emitter that dropped three findings
/// audit clean over all of them. `#651` made the emitter write them, so the
/// subtraction went rather than the denominator, and the parameter went with
/// it. A format that has to drop a class again declares the loss in its own
/// `LOSS` set, which is where a reader looks, rather than lowering its own bar
/// here where no reader does.
///
/// #1989 is that format. The text report without `--verbose` writes no record
/// for a `migration-pending` finding, and counts the held findings by severity
/// under the total instead. [`crate::text::LOSS`] declares it, and this takes
/// that one class out for the brief text report alone. A live finding and a
/// suppressed one are still held to a record in every form of every format.
fn recorded<'a, 'b>(
    all: &'a [Reported<'b>],
    format: Format,
    verbose: bool,
) -> Vec<&'a Reported<'b>> {
    let brief_text = format == Format::Text && !verbose;
    all.iter()
        .filter(|entry| !(brief_text && entry.escape == Some(Escape::MigrationPending)))
        .collect()
}

/// Audit one rendered artifact against the run it came from.
///
/// It reads the bytes rather than the emitter, for the reason
/// `headwater_generate::export::audit` does: an emitter that audited itself
/// would be the untrusted projector one layer out.
///
/// # The finding half, and the grain each format is read at
///
/// A finding is carried when one record of the artifact names both its rule and
/// its path. A record is the grain [`records`] cuts the artifact into, and it
/// is one of two instruments: SARIF and `json` are parsed, and the record is the
/// member of `runs[0].results` or of `findings`; Markdown and the text report
/// are cut, and the record is the table row or the finding block. `HW-OBL-0110`
/// proposed one instrument over all four and this takes the record grain where
/// a parser reaches and the block grain where none does, because a positional
/// pairing does not reach the two prose formats: both split `reported` order
/// into two places, the escaped findings into a second Markdown table and out of
/// the text report altogether.
///
/// Each record is spent by the first finding that claims it, so a run carrying
/// one `(rule, path)` pair twice needs two records for it. That is what fails a
/// single dropped record, which a set membership test would pass.
///
/// # The carrier half
///
/// Every entry of the format's loss set reaches exactly one of three outcomes.
/// An entry whose carrier names members of the artifact is resolved against the
/// parsed document and is held or adrift. An entry whose carrier names nowhere,
/// or a place outside these bytes, is counted as unaudited. Nothing falls out,
/// which [`Census::accounts`] states and the suite asserts.
///
/// # What a held entry proves, and the two ways it used not to
///
/// A place whose `members` are empty is held only where its path resolves to a
/// value that is not a map. It used to be held wherever the path resolved to
/// anything at all, so a carrier could be made vaguer without going adrift:
/// name the bag above the member and both resolve. The rule stops at *map*
/// rather than at *scalar*, because a map has named members and there is always
/// a list an honest entry could have written, while a value that is one string
/// or one sequence is the whole of what was carried and has no members to name.
///
/// And the predicate on an entry reads the run for itself rather than through
/// the function the emitter reads it through. The two read the same register
/// and they read it separately, which is what lets this audit disagree with the
/// emitter: a predicate that called the emitter's own lookup would follow a
/// change to it, moving the artifact and the expectation together, and the
/// recorded artifact would again be the only thing that reported it.
///
/// This audits the default form of each format, the form [`render`] writes.
/// For the text report that is the form without `--verbose`, and
/// [`census_at`] audits either form.
pub fn census(run: &Run, format: Format, artifact: &str) -> Census {
    census_at(run, format, artifact, false)
}

/// The same audit, of the form a run wrote: `verbose` is whether it passed
/// `--verbose`.
///
/// The text report without `--verbose` writes no record of a
/// `migration-pending` finding, and [`crate::text::LOSS`] declares that loss
/// (#1989). So the brief text form is held to every live and every
/// suppressed finding, and not to a held one. Every other format, and the
/// text report under `--verbose`, is held to the whole reported set. `check` calls this
/// with its own `--verbose`, so a report that dropped a live finding still
/// fails the run.
pub fn census_at(run: &Run, format: Format, artifact: &str, verbose: bool) -> Census {
    audit(run, format, artifact, format.loss(), verbose)
}

/// The same audit, over a loss set the caller names.
///
/// [`census`] passes the format's own set and every caller in this engine calls
/// that one. This exists for a suite, and the reason it has to exist is the
/// review question underneath it: a test that could only doctor the artifact
/// would measure the emitter and never the instrument. A format's loss set is a
/// `const`, so the only way to ask "does a **wrong** declaration fail this
/// audit" is to hand the audit a wrong declaration.
pub fn census_with(run: &Run, format: Format, artifact: &str, loss: &[Loss]) -> Census {
    audit(run, format, artifact, loss, false)
}

/// The audit itself, over a loss set and a form. See [`census`].
fn audit(run: &Run, format: Format, artifact: &str, loss: &[Loss], verbose: bool) -> Census {
    let all = reported(run);
    let held_to = recorded(&all, format, verbose);
    let written = records(format, artifact);
    let mut spent = vec![false; written.len()];
    // The records of each path in written order, and for each path and rule the
    // first of them that may still be claimed. A search of every record for
    // each finding passed over every spent record before it, so a run of many
    // findings took time in proportion to their square (#1968), and so did a
    // cursor kept for the path alone, which stops at the first record of
    // another rule that is claimed later. A record behind a cursor is spent or
    // does not hold the cursor's rule, and both stay true, so the record found
    // is the same one: the first unspent record, in written order, of the
    // finding's path whose rule text holds the finding's rule.
    let mut by_path: HashMap<&str, Vec<usize>> = HashMap::new();
    for (at, record) in written.iter().enumerate() {
        by_path.entry(record.path.as_str()).or_default().push(at);
    }
    // The path each finding is written under. The two prose formats write it
    // through `visible`, so a control character in a file name arrives as
    // backslash text, and the record is matched in that form (#1970). The two
    // machine formats are parsed, and a parser gives back the exact value.
    let keys: Vec<std::borrow::Cow<'_, str>> = held_to
        .iter()
        .map(|entry| match format {
            Format::Text | Format::Markdown => visible(&entry.finding.path),
            Format::Json | Format::Sarif => std::borrow::Cow::Borrowed(entry.finding.path.as_str()),
        })
        .collect();
    let mut cursors: HashMap<(&str, &str), usize> = HashMap::new();
    let mut unaccounted = Vec::new();
    let mut carried = 0;
    for (entry, key) in held_to.iter().zip(&keys) {
        let (path, rule) = (key.as_ref(), entry.finding.rule);
        let found = by_path.get(path).and_then(|ats| {
            let next = cursors.entry((path, rule)).or_insert(0);
            while *next < ats.len()
                && (spent[ats[*next]] || !written[ats[*next]].rule.contains(rule))
            {
                *next += 1;
            }
            ats.get(*next).copied()
        });
        match found {
            Some(at) => {
                spent[at] = true;
                carried += 1;
            }
            None => unaccounted.push(format!(
                "{} {} at {}",
                entry.finding.rule,
                visible(&entry.finding.path),
                entry.finding.line
            )),
        }
    }

    // The document, parsed once, and only where an entry needs it. A format
    // whose loss set names no member of its own artifact never reaches a parser,
    // which is what keeps the two prose formats out of one.
    let parsed = loss
        .iter()
        .any(|entry| entry.carrier.names_a_member())
        .then(|| headwater_yaml::load(artifact));
    let read = match &parsed {
        Some(Ok(root)) => objects(format, root),
        Some(Err(_)) | None => None,
    };
    let unread = match &parsed {
        Some(Err(_)) => "this artifact does not parse",
        Some(Ok(_)) => "no reader of this format finds the object the path starts from",
        None => "this artifact was not read",
    };

    let mut held = 0;
    let mut unaudited = 0;
    let mut adrift = Vec::new();
    for entry in loss {
        let faults = match (entry.carrier, &read) {
            (Carrier::Nowhere | Carrier::Elsewhere(_), _) => {
                unaudited += 1;
                continue;
            }
            (Carrier::Run { .. } | Carrier::PerFinding { .. }, None) => {
                vec![unread.to_string()]
            }
            (Carrier::Run { places, when }, Some(read)) => against(read.run, places, when(run)),
            (Carrier::PerFinding { places, when }, Some(read)) => {
                per_finding(read, places, when, &all, run)
            }
        };
        match faults.first() {
            None => held += 1,
            // One line per entry, and the first fault on it. A carrier that is
            // wrong is wrong once: the same missing member repeats on every
            // record, and a list of forty-five copies of it is a list nobody
            // reads.
            Some(fault) => adrift.push(format!(
                "{} claims `{}`, and {fault}",
                entry.field,
                entry.carried_in()
            )),
        }
    }

    Census {
        findings: held_to.len(),
        carried,
        unaccounted,
        entries: loss.len(),
        held,
        adrift,
        unaudited,
    }
}

/// What every format states about the run beside the findings.
///
/// [Checks and cache](../../../../docs/subsystems/checks-and-cache.md#what-a-run-states-beside-its-findings)
/// names the corpus tree, the taxonomy lock hash and the read set. The lock
/// hash is here, and the read set is on the run. The corpus tree is not a
/// member here on purpose: [`render_at`] computes it from the census it
/// renders, with [`headwater_census::census::Census::tree_digest`], so no
/// caller can hand a format a tree of some other census (HW-OBL-0028).
pub struct Subject<'a> {
    /// The taxonomy package the lock names.
    pub package: &'a str,
    pub version: &'a str,
    /// The lock digest, as `sha256:...`.
    pub lock: &'a str,
    /// The injected clock, as `YYYY-MM-DD`. An input to the verdict, so an
    /// output that omits it cannot be reproduced from itself.
    pub now: &'a str,
}

/// The run in one format: the whole of how this engine turns a run into bytes.
///
/// The census and the graph are here because [`text`] writes both, and every
/// format writes the census's corpus tree. See the module comment for why they
/// are parameters of the dispatcher rather than of one arm of it.
pub fn render(
    run: &Run,
    census: &Taken,
    graph: &Graph,
    subject: &Subject<'_>,
    format: Format,
) -> String {
    render_at(
        run,
        census,
        graph,
        subject,
        format,
        headwater_check::fill::WIDTH,
        headwater_check::paint::ColorMode::Plain,
        false,
    )
}

/// The same dispatch, with a width for the one format that is laid out.
///
/// [`Format::Text`] is the report a person reads and the only one a width means
/// anything to. The other three ignore it, exactly as they already ignore
/// `graph` and every value of `census` but its tree: a machine format is
/// parsed rather than read, and a line break inside one would be a defect
/// rather than a courtesy. `headwater check --wide` is the one caller in the
/// tree that states a number here, which is why this is a second entry point
/// rather than a sixth parameter on every call site.
///
/// `verbose` is `headwater check --verbose`, and it too reaches the text format
/// alone: it adds the scope of each rule and the read set to the report a
/// person reads (#1990). The CLI refuses the flag beside a machine format, so
/// no caller in the tree passes `true` with one, and a machine format would
/// ignore it the way it ignores the width.
#[allow(clippy::too_many_arguments)]
pub fn render_at(
    run: &Run,
    census: &Taken,
    graph: &Graph,
    subject: &Subject<'_>,
    format: Format,
    width: usize,
    mode: headwater_check::paint::ColorMode,
    verbose: bool,
) -> String {
    match format {
        Format::Text => text::render_at(run, census, graph, subject, width, mode, verbose),
        Format::Json => json::render(run, census, subject),
        Format::Sarif => sarif::render(run, census, subject),
        Format::Markdown => markdown::render(run, census, subject),
    }
}

/// The check's severity as the word every format writes.
pub fn severity(severity: Severity) -> &'static str {
    match severity {
        Severity::Error => "error",
        Severity::Warn => "warn",
        Severity::Info => "info",
    }
}
