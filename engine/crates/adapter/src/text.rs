// SPDX-License-Identifier: Apache-2.0
//! The report a person reads in a terminal, and the one format that is not a
//! translation.
//!
//! The other three write a run into a vocabulary some platform already speaks.
//! This one writes it in the engine's own words, so it is the only format that
//! carries the two phases before the checks: the census is the denominator
//! every coverage number is against, and the graph is what an edge-scoped rule
//! read. A reader who sees a finding count and neither of those cannot tell a
//! clean corpus from an unclassified one.
//!
//! # One composition, and every caller renders through it
//!
//! `headwater check` prints this, and the MCP `check` tool returns it. Two
//! compositions of one report is the drift
//! [the engine architecture](../../../../docs/spec/engine-architecture.md#library) rules
//! against by making the CLI "a thin shell over a library API": a terminal and
//! an agent that read different text are reading about different corpora as
//! far as either can tell.
//!
//! # The order of the blocks is the order of the pipeline
//!
//! Taxonomy, clock, census, graph, checks, read set. The two injected values
//! come first because a verdict is a function of them, and a report that
//! omitted them could not be reproduced from itself. The read set comes last
//! because it is the artifact a later `headwater gate` reads, and it is the
//! longest block by a wide margin.
//!
//! # What the default leaves out
//!
//! The read set, and the scope of each rule inside the checks block, are
//! written under `headwater check --verbose` alone (#1990). The default is the
//! census, the counts and the findings, in that order, and the checks block
//! keeps the size of the read set where the union was. Both blocks say what the
//! run could read rather than what it found, and over the tutorial corpus they
//! were 215 of the report's 288 lines. [`LOSS`] declares the drop.
//!
//! # The layout, and the one block that is exempt from it
//!
//! Three of the four blocks below arrive as the finished text of a renderer in
//! another crate, and two of those crates sit under `headwater-check` and cannot
//! reach the fill at all. So the layout is a pass over the composed text here,
//! by [`headwater_check::fill::filled`], rather than a width threaded through
//! `Census::render`, `Graph::render` and `Run::render`. That is also what keeps
//! `crates/census/fixtures/corpus.census` and `crates/graph/fixtures/corpus.graph`
//! where they are: the composers still
//! write what they wrote, and this function lays it out.
//!
//! **The read set is not laid out where `--verbose` writes it, and that is the
//! sharpest edge in this file.**
//! It is the same bytes `check --read-set` writes to a file, and
//! `headwater_check::Recorded::parse` reads that file back in `headwater gate`.
//! It is a grammar rather than prose — `lock`, `clock`, `barrier`, `windowed`,
//! `version` and `input <path> <sha256>` — so a fold inside it would break the
//! gate outright, and a reader comparing the block to the file would find two
//! artifacts where the sentence above promises one. It is also where 127 of the
//! report's unbreakable lines are: a document path is one word, and no
//! space-respecting fill narrows it.
//!
//! Nothing else is exempt. A word longer than the room it lands in is written
//! past the width, whole, so a path, a rule name and a digest arrive intact
//! wherever they are — which is what `crate::census` needs, because it reads
//! this format by cutting it into blocks and asking each one for the location
//! it opens on. A finding's location line is written whole too, even where its
//! path holds a space, because `headwater_check::fill` reads a line that closes
//! on a severity marker as one identity (#2070).

use crate::{held_by, reported, Carrier, Loss, Subject};
use headwater_census::census::{Census, Detail as CensusDetail};
use headwater_check::paint::{paint, visible, ColorMode, Role};
use headwater_check::{fill, Run};
use headwater_graph::{Detail as GraphDetail, Graph};

/// What the terminal cannot carry, and where the value went instead.
///
/// The first entry took until #235. The argument
/// for the empty set was that a loss is a member of a *target* vocabulary that a
/// run has no value for, and the terminal is the engine's own words rather than
/// a target. That argument still holds for every other value: this report
/// carries the census and the graph, which no other format does. It does not
/// hold for a value the engine computes, JSON writes, and this report drops.
///
/// The second is the owner's ruling on #1990: the default report is the
/// census, the counts and the findings, and the scope of each rule and the
/// digest of each input move behind `--verbose`. Over the tutorial corpus the
/// two blocks were 215 of 288 lines.
///
/// The third is #1989: the record of each held finding and the census row of
/// each excluded file move behind `--verbose` too, and counts stand for both.
/// Since #2393 the census row of each file that is not a document moves with
/// them, and the census's `not a document` total stands for it. It is the one
/// entry that lowers the census audit's bar, for the brief form alone, which is
/// why [`crate::census_at`] takes the form. A file that is not a document
/// carries no finding, so its row is no part of that bar.
///
/// No entry names a place inside these bytes, so [`crate::census`]
/// reports each as unaudited and a person is the only thing holding the
/// declaration. That is the same posture all four of [`crate::markdown::LOSS`]
/// stand in.
pub const LOSS: &[Loss] = &[
    Loss {
        field: "the routing of each skip",
        reason: "the classes and their counts are four lines and the routing is one line per \
                 document, and a report that prints two hundred and ninety of them is a report \
                 nobody finishes",
        carrier: Carrier::Elsewhere(
            "the classes and their counts alone, and `--format json` for \
             the documents each class fell on",
        ),
    },
    Loss {
        field: "the scope of each rule, and the read set with a digest for each input",
        reason: "the two blocks say what the run could read rather than what it found, and \
                 over a corpus of a few documents they were three lines of every four in the \
                 report",
        carrier: Carrier::Elsewhere(
            "the size of the read set alone, and `--verbose` for both blocks, and \
             `--read-set` or `--format json` for the read set",
        ),
    },
    Loss {
        field: "the record of each finding the adoption block holds, the census row of \
                each excluded file, and the census row of each file that is not a document",
        reason: "a corpus under adoption holds its debt by the thousand, and a trial report of \
                 2,477 lines was 1,890 lines of held records and about 240 of excluded files \
                 (#1989); over log4brains, 259 of 307 files were not a document, and each was \
                 a row that asked nothing of its reader (#2393); the counts say the same in a \
                 few lines",
        carrier: Carrier::Elsewhere(
            "the adoption ledger's counts and the held count by severity under the total, \
             the `exclusions` block's count for each pattern, the census's `not a document` \
             total, `--verbose` for the three lists, and `--format json` for each held \
             finding",
        ),
    },
];

/// One run of the check layer, as a terminal reads it, at the standard width,
/// with no color.
///
/// [`render_at`] is the one caller that colors anything: every other caller
/// of this shorthand is a machine format's cousin or a fixture, neither of
/// which a color decision was ever asked of.
pub fn render(run: &Run, census: &Census, graph: &Graph, subject: &Subject<'_>) -> String {
    render_at(
        run,
        census,
        graph,
        subject,
        fill::WIDTH,
        ColorMode::Plain,
        false,
    )
}

/// The same report, laid out at a width the caller states and colored under
/// the mode the caller decided.
///
/// `headwater check --wide` is the one caller that states a width, out of
/// `headwater_cli::paint::width`, which holds a `COLUMNS` reading to
/// `[80, 120]`. Every other caller goes through [`render`] and gets 80, so a run
/// piped into a file and a run under a terminal write the same bytes unless
/// somebody asked for something else on the command line.
///
/// `mode` colors every block heading below and cascades into `run.render`,
/// which colors a finding's severity, path, obligation and `fix` label. The
/// census and the graph blocks stay uncolored: neither carries a severity, a
/// path role or a heading role of its own today, and inventing one for a
/// palette item this report does not otherwise use would be decoration
/// without a reader. Every color word is a single word with no space in it,
/// so [`fill::filled`]'s word-boundary fold never splits one — see
/// `headwater_check::paint`'s module comment for why counting an escape
/// sequence as columns costs at most an early wrap, never a broken one.
///
/// `verbose` is `headwater check --verbose` (#1990). Without it the checks
/// block leaves out the scope of each rule, and the report leaves out the
/// read-set block: the two longest blocks of the report, and the two that say
/// what the run could read rather than what it found. With it the report is
/// the whole account, byte for byte what the default was before #1990.
///
/// Since #1989 the default also leaves out the record of each finding the
/// adoption block holds and the census row of each excluded file, and since
/// #2393 the census row of each file that is not a document. The held count by
/// severity under the total, the `exclusions` block's counts and the census's
/// `not a document` total stand for them. A suppressed finding keeps its record
/// in both forms.
pub fn render_at(
    run: &Run,
    census: &Census,
    graph: &Graph,
    subject: &Subject<'_>,
    width: usize,
    mode: ColorMode,
    verbose: bool,
) -> String {
    let mut out = String::new();
    out.push_str(&paint(Role::Heading, "taxonomy", mode));
    out.push('\n');
    out.push_str(&format!("  {} {}\n", subject.package, subject.version));
    out.push_str(&format!("  {}\n", subject.lock));
    // The injected clock, reported because it is an input to the verdict. The
    // other three formats state it too, and `Subject` is why all four state the
    // same value.
    out.push_str(&format!("\n{}\n", paint(Role::Heading, "clock", mode)));
    out.push_str(&format!("  {}\n", subject.now));
    // The corpus tree: the state this run evaluated, over every row of the
    // census below, and not the read set (HW-OBL-0028). Every format writes the
    // same value, because every format takes it from the one census function.
    out.push_str(&format!("\n{}\n", paint(Role::Heading, "tree", mode)));
    out.push_str(&format!("  {}\n", census.tree_digest()));
    out.push_str(&format!("\n{}\n", paint(Role::Heading, "census", mode)));
    out.push_str(&fill::filled(
        &indent(&census.render(if verbose {
            CensusDetail::Exceptions
        } else {
            CensusDetail::Unexplained
        })),
        width,
    ));
    out.push_str(&format!("\n{}\n", paint(Role::Heading, "graph", mode)));
    out.push_str(&fill::filled(
        &indent(&graph.render(GraphDetail::Exceptions)),
        width,
    ));
    out.push_str(&format!("\n{}\n", paint(Role::Heading, "checks", mode)));
    out.push_str(&fill::filled(
        &indent(&run.render(
            if verbose {
                headwater_check::Detail::Findings
            } else {
                headwater_check::Detail::Brief
            },
            mode,
        )),
        width,
    ));
    // What stops a strict run below `error`: each live finding that a
    // `posture: blocking` control discharges, with that control (#2015).
    // Written whether or not `--strict` was passed, because this report does
    // not depend on the flag, and left out when empty. A record carries no
    // severity word, so the census audit does not read it as a second record
    // of the finding it names.
    let blocking = blocks_strict(run);
    if !blocking.is_empty() {
        out.push_str(&format!(
            "\n{}\n",
            paint(Role::Heading, "blocks a strict run", mode)
        ));
        out.push_str(&fill::filled(&indent(&blocking), width));
    }
    // What the change did to the files each suspect `source-tree` edge
    // reaches: each touched file with its class, the count against the
    // matched set, and the control that spares the finding where one does
    // (#2100, #2028). Left out when the run classified nothing. Like the
    // block above, a record carries no severity word.
    let touched = touched_by_change(run);
    if !touched.is_empty() {
        out.push_str(&format!(
            "\n{}\n",
            paint(Role::Heading, "touched by the change", mode)
        ));
        out.push_str(&fill::filled(&indent(&touched), width));
    }
    // The escaped findings, each marked with what holds it. Checks and cache:
    // "A suppressed finding is in the output, and it is marked. A live finding,
    // a `migration-pending` finding and a suppressed one are three different
    // things." They go after the checks block and before the read set, which is
    // inside the region every reader of this report cuts records out of, and
    // under a heading of their own, which is what keeps them from reading as
    // declared debt reported a second time as a regression.
    let escaped = not_reported(run, mode, verbose);
    if !escaped.is_empty() {
        out.push_str(&format!(
            "\n{}\n",
            paint(Role::Heading, "not reported", mode)
        ));
        out.push_str(&fill::filled(&indent(&escaped), width));
    }
    // The same bytes `check --read-set` writes to a file, so a gate reading the
    // file and a reader of this report are looking at one artifact. Not laid
    // out, for that reason — see the module comment. Written under `--verbose`
    // alone, and the count in the checks block stands for it otherwise (#1990).
    if verbose {
        out.push_str(&format!("\n{}\n", paint(Role::Heading, "read set", mode)));
        out.push_str(&indent(&run.read_set.render()));
    }
    out
}

/// The findings a reader does not see among the findings, one record each.
///
/// The grain is the live finding's grain — `Finding::render` writes the same
/// three lines here as it writes above — with a fourth line naming the escape
/// class and the sentence `held_by` writes for SARIF's `justification`. Same
/// grain, because `crate::census` cuts this report into blocks and reads each
/// one for a path and a rule, so a record written in some smaller shape would
/// be a finding the audit reports as dropped.
///
/// Empty when nothing escaped, and then the heading above it is not written
/// either. The counts are stated regardless, in the census block's `escaped
/// findings` line and in the adoption and suppression blocks, so a corpus that
/// escapes nothing still says so. `Ledger::render` states the adoption count
/// at zero since #1495 discharged `HW-OBL-0152`; this section stays empty,
/// because the counts above already carry its zero.
///
/// Without `verbose` a `migration-pending` record is left out, and the held
/// count by severity under the checks block's total stands for it (#1989). A
/// suppression record stays, because checks and cache require a suppressed
/// finding to be in the output and marked. [`LOSS`] declares the loss and
/// [`crate::census_at`] audits the brief form against it.
fn not_reported(run: &Run, mode: ColorMode, verbose: bool) -> String {
    let mut out = String::new();
    for entry in reported(run) {
        let Some(escape) = entry.escape else { continue };
        if !verbose && escape == crate::Escape::MigrationPending {
            continue;
        }
        out.push_str(&entry.finding.render(mode));
        out.push_str(&format!(
            "  not reported ({}): {}\n",
            escape.name(),
            held_by(&entry, escape)
        ));
    }
    out
}

/// One record for each live finding a blocking control discharges: its place on
/// the first line, and its rule and the control on the second. Empty when no control blocks a live finding.
fn blocks_strict(run: &Run) -> String {
    run.blocking()
        .into_iter()
        .map(|(finding, control)| {
            format!(
                "{}:{}:{}\n  {} blocked by {control}\n",
                visible(&finding.path),
                finding.line,
                finding.column,
                finding.rule
            )
        })
        .collect()
}

/// One record for each live finding the change classified: its place on the
/// first line, the rule and the count of touched files against the matched
/// set on the second, one line per touched file with its class, and the
/// control that spares it where one does. Empty when the run classified
/// nothing (#2100, #2028).
fn touched_by_change(run: &Run) -> String {
    let mut out = String::new();
    for finding in &run.findings {
        let Some(classified) = run.class_of(finding) else {
            continue;
        };
        out.push_str(&format!(
            "{}:{}:{}\n  {} touched {} of {} matched\n",
            visible(&finding.path),
            finding.line,
            finding.column,
            finding.rule,
            classified.touched.len(),
            classified.matched
        ));
        for (path, class) in &classified.touched {
            out.push_str(&format!("  {} {}\n", visible(path), class.name()));
        }
        if let Some(control) = run.spared_by(finding) {
            out.push_str(&format!("  spared by {control}\n"));
        }
    }
    out
}

/// Every line moved two spaces right, and a blank line left blank.
///
/// A blank line that carried the indent would put trailing whitespace in an
/// artifact that a test compares byte for byte.
fn indent(text: &str) -> String {
    text.lines()
        .map(|line| match line.is_empty() {
            true => String::from("\n"),
            false => format!("  {line}\n"),
        })
        .collect()
}
