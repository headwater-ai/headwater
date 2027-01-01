// SPDX-License-Identifier: Apache-2.0
//! The run as a job summary or a review comment.
//!
//! The second vocabulary [the engine architecture](../../../../docs/spec/engine-architecture.md#ci-adapters)
//! names — "annotations, check runs, job summaries, review comments" — and the
//! second adapter that [the design departures](../../../../docs/spec/design-departures.md)
//! requires from the start. It exists beside SARIF rather than after it,
//! because one adapter cannot show where the adapter boundary is.
//!
//! # It reads as a report and not as a dump
//!
//! Before this module, this repository's own workflow put the whole text report
//! inside a fenced block in the job summary. That is a stand-in for an adapter:
//! it privileges nothing, and it also translates nothing. A reader of a
//! proposal wants the three counts, the escaped findings marked as escaped, and
//! a table with a path they can click. This writes that.
//!
//! # What Markdown cannot carry
//!
//! [`LOSS`], and it is a different set from SARIF's, which is the whole reason
//! to hold two. Prose for a person drops what a machine reads: the per-input
//! digests of the read set, the check editions, and the loss set itself.
//! Nothing here is machine-readable, so nothing here declares its loss inside
//! the artifact the way [`crate::sarif`] does. The declaration is in this
//! source, and `headwater check --format json` is where the dropped values are.
//!
//! Coverage is not in that set and it was in it in fact until #233. This format
//! wrote two of the counts inside its first sentence and named no skip at all,
//! so a reviewer read "across 22 of 25 documents" over a run where 66 instances
//! decided nothing. [`coverage_of`] writes the same values the other three
//! write, in the one form this format has for anything.

use crate::{reported, Carrier, Escape, Loss, Reported, Subject};
use headwater_census::census::Census;
use headwater_check::paint::visible;
use headwater_check::{Coverage, Run, Scoped, Severity};

/// What a job summary cannot carry, and where each value went instead.
///
/// No entry here names a member of this artifact, and no entry here can. A
/// carrier is a path into a document a reader can resolve, and this format
/// produces prose. So [`crate::census`] reports all four as unaudited, which is
/// the count that says a person is the only thing holding this declaration.
pub const LOSS: &[Loss] = &[
    Loss {
        field: "the read set",
        reason: "a digest for each of the inputs is the artifact a gate reads, and a summary a \
                 person reads cannot hold one line per document",
        carrier: Carrier::Elsewhere(
            "the count alone, and `--read-set` or `--format json` for the rest",
        ),
    },
    Loss {
        field: "the check editions and scopes",
        reason: "a rule's edition is a component of a cache key rather than something a reviewer \
                 acts on",
        carrier: Carrier::Nowhere,
    },
    Loss {
        field: "the loss set",
        reason: "no member of this format is machine-readable, so an artifact that declared its \
                 own loss would be declaring it to a person who cannot act on it",
        carrier: Carrier::Nowhere,
    },
    Loss {
        field: "the routing of each skip",
        reason: "the same drop the text report makes, and for the same reason: a class of skip \
                 with its count is one line and the documents it fell on are one line each, and a \
                 summary a person reads cannot hold one line per document",
        carrier: Carrier::Elsewhere(
            "the classes and their counts alone, and `--format json` for the documents each class \
             fell on",
        ),
    },
    Loss {
        field: "the obligation's severity",
        reason: "the same drop SARIF makes, and for the same reason: one column per finding, and \
                 the check's severity is the one a reviewer acts on",
        carrier: Carrier::Nowhere,
    },
];

/// One run as Markdown.
///
/// The census is here for one value, its corpus tree, which the opening
/// sentence names beside the lock (HW-OBL-0028).
pub fn render(run: &Run, census: &Census, subject: &Subject<'_>) -> String {
    use std::fmt::Write;
    let all = reported(run);
    let live: Vec<&Reported<'_>> = all.iter().filter(|entry| entry.is_live()).collect();
    let escaped: Vec<&Reported<'_>> = all.iter().filter(|entry| !entry.is_live()).collect();
    let mut out = String::new();

    let _ = writeln!(out, "## `headwater check`\n");
    let _ = writeln!(
        out,
        "{} across {} of {} documents, against `{}` {} at `{}`, over tree `{}`, evaluated at {}.\n",
        headline(&live),
        run.coverage.checked(),
        run.coverage.seen(),
        subject.package,
        subject.version,
        subject.lock,
        census.tree_digest(),
        subject.now
    );

    // What the run was told about, above the findings. A reviewer of a proposal
    // needs it, because the promotion count and every transition check are
    // about that change and about nothing else. A full-corpus run writes
    // nothing here, so the block stands exactly when there is a change to name.
    if let Some(scoped) = &run.change {
        out.push_str(&scoped_to(scoped));
    }
    // The path filter, beside the change and for its reason: a reviewer of a
    // narrowed report needs to know what it left out (#2101).
    if let Some(filtered) = &run.filter {
        out.push_str(&filtered_to(filtered));
    }

    // What the run looked at, under what it was told, and above the findings.
    // The order the other three formats write these two blocks in, and the
    // order of the pipeline: the change decides which instances reach a verdict
    // and this counts the ones that did not.
    out.push_str(&coverage_of(&run.coverage));

    if !live.is_empty() {
        let _ = writeln!(out, "| Severity | Where | Rule | Finding |");
        let _ = writeln!(out, "|---|---|---|---|");
        for entry in &live {
            let _ = writeln!(
                out,
                "| {} | {} | `{}` | {} |",
                word(entry.finding.severity),
                at(entry),
                entry.finding.rule,
                cell(&entry.finding.message)
            );
        }
        out.push('\n');
    }

    // The escaped findings, marked as escaped. A surface that showed them
    // beside the live ones would report debt as a regression, and one that
    // dropped them would report a suppression nobody can count, which the check layer (docs/spec/check-layer.md)
    // says is indistinguishable from a rule that never fires.
    if !escaped.is_empty() {
        let _ = writeln!(
            out,
            "<details><summary>{} not reported: {}</summary>\n",
            escaped.len(),
            partition(&escaped)
        );
        let _ = writeln!(out, "| Held by | Where | Rule | Finding |");
        let _ = writeln!(out, "|---|---|---|---|");
        for entry in &escaped {
            let _ = writeln!(
                out,
                "| {} | {} | `{}` | {} |",
                entry.escape.map(Escape::name).unwrap_or("none"),
                at(entry),
                entry.finding.rule,
                cell(&entry.finding.message)
            );
        }
        let _ = writeln!(out, "\n</details>\n");
    }

    // Checks and cache: a run reports what it evaluated. The read set is a
    // count here and an artifact elsewhere, which is the first entry of the loss set above.
    let _ = writeln!(
        out,
        "{}. {} obligations, {} verified.",
        run.read_set.summary(),
        run.register.obligations.len(),
        run.register
            .at(headwater_check::register::Disposition::Verified)
            .count()
    );
    out
}

/// The change this run was scoped to, as a reviewer of a proposal reads it.
///
/// The same six values `--format json` writes as data, in the one form this
/// format has for anything: a sentence and a list. The unmatched paths are
/// named rather than counted, because a path that reached no row of the corpus
/// is a document nothing was checked over, and the reviewer is the person who
/// can see that it should have been.
fn scoped_to(scoped: &Scoped) -> String {
    use std::fmt::Write;
    let named = &scoped.named;
    let mut out = String::new();
    let unreadable = match named.unreadable {
        0 => String::new(),
        one => format!(
            ", and {one} whose prior version did not read, so every check that needed one was \
             skipped over it"
        ),
    };
    let _ = writeln!(
        out,
        "**Scoped to a change.** This run was told what one change carries, so the checks that \
         read the version a document stood at before it could run at all. {} documents were \
         named: {} that the change adds, {} with a prior version this run read{}. The findings \
         above are over the whole corpus, as they are in a run that names no change.\n",
        named.documents, named.added, named.carried, unreadable
    );
    // The class the sentence above does not hold, so a reader can add the
    // classes to the documents named (#1398). The count is of documents a
    // `verified` line names, as the text report says, whether or not the line
    // names an edge (#1674).
    if named.verified > 0 {
        let _ = writeln!(
            out,
            "{} named by a `verified` line, whether or not the line names an edge, {} of them by \
             that line alone.\n",
            named.verified, named.verified_alone
        );
    }
    let _ = writeln!(
        out,
        "{} promoted from `{}` to `{}` in this change. Nothing declares how many promotions in \
         one change is too many.\n",
        scoped.promotions,
        headwater_check::promotion::FROM,
        headwater_check::promotion::TO
    );
    if !scoped.unmatched.is_empty() {
        let _ = writeln!(
            out,
            "{} of those paths named no row of this corpus, so nothing was checked over them:\n",
            scoped.unmatched.len()
        );
        for path in &scoped.unmatched {
            let _ = writeln!(out, "- {}", fenced(&visible(path)));
        }
        out.push('\n');
    }
    // A path outside the root is written from the git top level, and it can
    // spell like a corpus path in the list above, so it has a list of its own
    // that names its base (#2112).
    if !scoped.outside.is_empty() {
        let _ = writeln!(
            out,
            "{} of those paths are outside the corpus root, as the manifest wrote them from the \
             git top level, so no rule read them:\n",
            scoped.outside.len()
        );
        for path in &scoped.outside {
            let _ = writeln!(out, "- {}", fenced(&visible(path)));
        }
        out.push('\n');
    }
    // A `verified` pair that names no edge stamps nothing, and each one is
    // listed whole (#1631).
    if !scoped.unstated.is_empty() {
        let _ = writeln!(
            out,
            "{} `verified` lines named no edge of their document, so nothing was stamped over \
             them:\n",
            scoped.unstated.len()
        );
        for (document, target) in &scoped.unstated {
            let _ = writeln!(
                out,
                "- {} onto {}",
                fenced(&visible(document)),
                fenced(&visible(target))
            );
        }
        out.push('\n');
    }
    out
}

/// The `check --path` filter, as one sentence and the patterns that matched
/// nothing (#2101).
fn filtered_to(filtered: &headwater_check::filter::Filtered) -> String {
    use std::fmt::Write;
    let mut out = String::new();
    let patterns: Vec<String> = filtered
        .patterns
        .iter()
        .map(|pattern| fenced(&visible(pattern)))
        .collect();
    let _ = writeln!(
        out,
        "**Narrowed by a path filter.** Every document was evaluated, and the findings below are \
         only those on a path that one of these patterns matches: {}. {} finding{} outside the \
         filter {} held back.\n",
        patterns.join(", "),
        filtered.held_back,
        match filtered.held_back {
            1 => "",
            _ => "s",
        },
        match filtered.held_back {
            1 => "was",
            _ => "were",
        }
    );
    if !filtered.unmatched.is_empty() {
        let _ = writeln!(
            out,
            "{} of those patterns matched no file and no finding:\n",
            filtered.unmatched.len()
        );
        for pattern in &filtered.unmatched {
            let _ = writeln!(out, "- {}", fenced(&visible(pattern)));
        }
        out.push('\n');
    }
    out
}

/// What the run looked at, as a reviewer of a proposal reads it.
///
/// The same values `--format json` writes as data. The skip classes are a list
/// rather than a count, because the reason is the part a reviewer acts on: a
/// rule that skipped every instance over a document is a rule that reported
/// nothing about it, and the sentence naming why is the whole remedy.
///
/// The sentence is written on every run, including one that skipped nothing, so
/// that "everything this run created reached a verdict" is a thing this format
/// says rather than a thing a reader infers from a missing paragraph.
fn coverage_of(coverage: &Coverage) -> String {
    use std::fmt::Write;
    let mut out = String::new();
    let generated = match coverage.generated() {
        0 => String::new(),
        one => format!(
            ", and left {one} to `headwater generate --check`, which holds a generated file to \
             the bytes its emitter writes"
        ),
    };
    let _ = writeln!(
        out,
        "**Coverage.** This run saw {} files and classified {} of them{}. It created {} check \
         instances, and {} of them reached no verdict.\n",
        coverage.seen(),
        coverage.classified(),
        generated,
        coverage.instances,
        coverage.skipped()
    );
    for (reason, instances) in coverage.skips() {
        let _ = writeln!(out, "- {instances} — {}", visible(&reason));
    }
    if !coverage.skips().is_empty() {
        out.push('\n');
    }
    if !coverage.unaccounted.is_empty() {
        let (noun, verb) = match coverage.unaccounted.len() {
            1 => ("path", "was"),
            _ => ("paths", "were"),
        };
        let _ = writeln!(
            out,
            "{} {noun} the census never walked {verb} read, so the coverage above is computed \
             over a set that does not hold them:\n",
            coverage.unaccounted.len()
        );
        for path in &coverage.unaccounted {
            let _ = writeln!(out, "- `{}`", visible(path));
        }
        out.push('\n');
    }
    out
}

/// The first sentence, which is the only line a reader is guaranteed to read.
///
/// It states the count and never a verdict. Whether these findings stop a
/// landing is the control's business and the forge's, and a summary that said
/// "failed" would be the engine ordering what lands.
fn headline(live: &[&Reported<'_>]) -> String {
    let errors = live
        .iter()
        .filter(|entry| entry.finding.severity == Severity::Error)
        .count();
    match (live.len(), errors) {
        (0, _) => "No findings".to_string(),
        (1, 0) => "1 finding".to_string(),
        (many, 0) => format!("{many} findings"),
        (many, errors) => format!("{many} findings, {errors} of them errors"),
    }
}

/// How the escaped set divides, in the precedence [the assurance model](../../../../docs/spec/assurance-model.md) fixes.
fn partition(escaped: &[&Reported<'_>]) -> String {
    let count = |escape: Escape| {
        escaped
            .iter()
            .filter(|entry| entry.escape == Some(escape))
            .count()
    };
    let (pending, suppressed) = (count(Escape::MigrationPending), count(Escape::Suppression));
    match (pending, suppressed) {
        (0, one) => format!("{one} suppressed"),
        (one, 0) => format!("{one} migration-pending"),
        (one, two) => format!("{one} migration-pending, {two} suppressed"),
    }
}

fn word(severity: Severity) -> &'static str {
    crate::severity(severity)
}

/// The location, in the form the text report writes, as a code span: a finding
/// with no line is about the document rather than about a place in it.
///
/// The path is written through [`visible`], so a line feed in a file name
/// cannot end the row and an escape sequence cannot reach the terminal that
/// shows the report (#1970). The census reads the row in the same form.
///
/// A file name can hold a `|` and a backtick, and each would end something: a
/// `|` the table cell, and a backtick the code span (#2070). So a `|` is
/// written `\|`, which a GFM table reads as a pipe inside the cell and inside
/// the span. The fence is one backtick longer than the longest run of backticks
/// in the location, and a space pads each side where the location opens or
/// closes on a backtick or opens and closes on a space, which is the CommonMark
/// rule for a code span. `crate::rows` inverts all three.
fn at(entry: &Reported<'_>) -> String {
    let path = visible(&entry.finding.path);
    let location = match entry.finding.line {
        0 => path.into_owned(),
        line => format!("{path}:{line}"),
    };
    fenced(&location.replace('|', "\\|"))
}

/// `text` as one CommonMark code span, whatever backticks and spaces it holds.
///
/// The fence is one backtick longer than the longest run of backticks in the
/// text, and a space pads each side where the text opens or closes on a
/// backtick or opens and closes on a space. A file name and a `--path` pattern
/// can hold a backtick, and a fixed fence of one would end the span inside it
/// (#2070). The caller escapes what its context needs first: a table cell
/// escapes `|`, and a list item escapes nothing.
fn fenced(text: &str) -> String {
    let mut longest = 0;
    let mut run = 0;
    for char in text.chars() {
        run = if char == '`' { run + 1 } else { 0 };
        longest = longest.max(run);
    }
    let fence = "`".repeat(longest + 1);
    let pad = match text.starts_with('`')
        || text.ends_with('`')
        || (text.starts_with(' ') && text.ends_with(' '))
    {
        true => " ",
        false => "",
    };
    format!("{fence}{pad}{text}{pad}{fence}")
}

/// One message inside a table cell.
///
/// A pipe would end the cell and a newline would end the row, so both are
/// escaped rather than dropped: a message this engine writes is the sentence a
/// reader acts on, and a truncated one sends them to the source to find out
/// what it said. A line feed becomes a space, as it always has. Every other
/// control character, which a message quotes from a document, is written
/// through [`visible`] (#1970).
fn cell(message: &str) -> String {
    visible(&message.replace('|', "\\|").replace('\n', " ")).into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A `verified` pair that names no edge is listed whole, document and
    /// target, and a change with none writes no such sentence (#1631). The
    /// recorded fixtures hold only the empty case.
    #[test]
    fn a_pair_that_names_no_edge_is_listed_with_both_paths() {
        let mut scoped = Scoped {
            named: headwater_check::change::Named::default(),
            unmatched: Vec::new(),
            outside: Vec::new(),
            unstated: vec![("docs/a.md".to_string(), "nope.sh".to_string())],
            promotions: 0,
        };
        let text = scoped_to(&scoped);
        assert!(
            text.contains("1 `verified` lines named no edge of their document"),
            "{text}"
        );
        assert!(text.contains("- `docs/a.md` onto `nope.sh`"), "{text}");
        scoped.unstated.clear();
        let text = scoped_to(&scoped);
        assert!(!text.contains("named no edge"), "{text}");
    }
}
