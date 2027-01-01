// SPDX-License-Identifier: Apache-2.0
//! `check --path`: the findings a report prints and the strict exit, narrowed
//! to the paths a reader chose, after the run and never before it.
//!
//! An adopter keeps one folder per bounded context and asked for a report of
//! one context alone
//! ([#2101](https://github.com/headwater-ai/headwater/issues/2101)). The
//! owner's ruling 3 on that issue fixes the shape: a repeatable
//! `--path <pattern>` that narrows the printed findings and the `--strict`
//! exit, while every document is still evaluated, and the report says what
//! the filter held back.
//!
//! **Why after the run.** Every instance of every check is created and
//! decided as it is without the filter: coverage, the cache and its keys, the
//! read set and the register do not change. A rule can read a document outside
//! the filter to decide a finding inside it, as a relation does, so a filter
//! applied before the run would change a verdict and not only a report. So
//! [`narrow`] takes a finished [`Run`] and removes findings from
//! [`Run::findings`] alone. Every reading that decides an exit,
//! `Run::fails_strict` and `Run::blocking` among them, reads that list, so the
//! strict exit follows with no second code path.
//!
//! **What stays corpus-wide.** The adoption ledger, the suppression inventory,
//! the register, coverage and the read set describe the run and not one
//! context, and they are not narrowed. That reopens when an adopter reports
//! that the `not reported` block of a filtered run is noise for one context.
//!
//! **How a pattern reads.** A pattern is written relative to the repository
//! root, as a finding path and a shelf path are, and parsed with
//! [`Pattern::new`]. A `{name}` segment is literal here, because only a shelf
//! path binds a facet. A `.` segment is read away, as every pattern reads it,
//! so `./docs/**` is `docs/**` (#2528). Before that change it matched nothing,
//! except under the corpus root `.`, where it was the only spelling that
//! matched. No other arithmetic is done, so a `..` segment is literal.
//! A finding on `.headwater/taxonomy.lock` is filtered as any other is, so
//! `--path docs/**` holds it back.
//!
//! **A pattern that matches nothing.** A pattern that matches no census row and
//! no finding is in [`Filtered::unmatched`], and a strict run fails on it. A
//! mistyped `--path` in a CI step would otherwise hold back every finding and
//! pass `--strict` for good, which is the reason
//! [`crate::scope_unmatched`] gives for a governed scope pattern.

use headwater_meta::pattern::Pattern;
use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};

use crate::paint::visible;
use crate::Run;

/// What a `--path` filter did to one run.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Filtered {
    /// Each pattern as the command line wrote it, in that order.
    pub patterns: Vec<String>,
    /// The count of live findings the filter removed.
    pub held_back: usize,
    /// Each pattern that matches no census row path and no finding path, in
    /// command-line order.
    pub unmatched: Vec<String>,
}

impl Filtered {
    /// The text report's block: the patterns, the count held back, and each
    /// pattern that matched nothing.
    pub fn render(&self) -> String {
        use std::fmt::Write;
        let mut out = String::new();
        let _ = writeln!(
            out,
            "filter: {}",
            self.patterns
                .iter()
                .map(|pattern| format!("--path {}", visible(pattern)))
                .collect::<Vec<_>>()
                .join(" ")
        );
        let _ = writeln!(
            out,
            "  held back: {} finding{} outside the filter",
            self.held_back,
            match self.held_back {
                1 => "",
                _ => "s",
            }
        );
        for pattern in &self.unmatched {
            let _ = writeln!(
                out,
                "  unmatched: {} matches no file and no finding",
                visible(pattern)
            );
        }
        out
    }
}

impl Run {
    /// Whether a `--path` pattern of this run matched no census row and no
    /// finding, which fails a strict run. False for a run with no filter.
    pub fn filter_unmatched(&self) -> bool {
        self.filter
            .as_ref()
            .is_some_and(|filter| !filter.unmatched.is_empty())
    }
}

/// The patches `check --fix` writes: each finding's patch where a pattern
/// admits the finding's own path, and every patch where `patterns` is empty.
///
/// The finding's path decides and not the path the patch edits. An inverse
/// relation half or a claim file can live outside the filter, and the finding
/// that asked for it is the thing the reader chose.
///
/// Where two corrections of a word want the same bytes, one of them is left out,
/// as [`covered`] says.
pub fn patches(findings: &[crate::Finding], patterns: &[String]) -> Vec<crate::Patch> {
    let parsed = parse(patterns);
    let admitted: Vec<&crate::Finding> = findings
        .iter()
        .filter(|finding| parsed.is_empty() || admits(&parsed, &finding.path))
        .collect();
    let covered = covered(&admitted);
    admitted
        .iter()
        .enumerate()
        .filter(|(index, _)| !covered.contains(index))
        .filter_map(|(_, finding)| finding.patch.clone())
        .collect()
}

/// The findings whose correction of a word wants bytes that a better one takes.
///
/// A retired term can hold a British word or another retired term, and each rule
/// offers its own patch. The writer refuses a file with two patches over one
/// byte, so one such pair stopped every other correction of the file (#2913).
/// The longer patch is the better one, because it replaces what the other would
/// correct. A retired term comes before a spelling of the same length. The next
/// run reads the result and reports what still stands.
///
/// Only the two rules that correct a word are read here. Two patches of any
/// other rules over one byte are still the writer's to refuse.
fn covered(findings: &[&crate::Finding]) -> BTreeSet<usize> {
    let mut words: Vec<(usize, bool, &str, usize, usize)> = findings
        .iter()
        .enumerate()
        .filter_map(|(index, finding)| {
            let retired = finding.rule == crate::retired::RULE;
            match &finding.patch {
                Some(crate::Patch::Text {
                    path, start, end, ..
                }) if retired || finding.rule == crate::language::RULE => {
                    Some((index, retired, path.as_str(), *start, *end))
                }
                _ => None,
            }
        })
        .collect();
    words.sort_by_key(|&(_, retired, _, start, end)| (Reverse(end - start), !retired, start));
    let mut taken: BTreeMap<(&str, usize), usize> = BTreeMap::new();
    let mut covered = BTreeSet::new();
    for (index, _, path, start, end) in words {
        // No two that are taken overlap, so the last one that starts before
        // `end` is the one that can reach past `start`.
        let nearest = taken.range((path, 0)..(path, end)).next_back();
        match nearest {
            Some((_, &reach)) if reach > start => {
                covered.insert(index);
            }
            _ => {
                taken.insert((path, start), end);
            }
        }
    }
    covered
}

/// The patches [`patches`] leaves out: each finding's patch where no pattern
/// admits the finding's own path, and nothing where `patterns` is empty.
///
/// `check --fix` reads these for one purpose: a claim does not move while a
/// link that rests on its move is held back, because after the claim moves
/// nothing says where the document went (#2383).
pub fn held_back(findings: &[crate::Finding], patterns: &[String]) -> Vec<crate::Patch> {
    let parsed = parse(patterns);
    if parsed.is_empty() {
        return Vec::new();
    }
    findings
        .iter()
        .filter(|finding| !admits(&parsed, &finding.path))
        .filter_map(|finding| finding.patch.clone())
        .collect()
}

/// Whether any of `patterns` admits `path`.
pub fn admits(patterns: &[Pattern], path: &str) -> bool {
    patterns.iter().any(|pattern| pattern.matches(path))
}

/// Parse each pattern as a filter pattern, never as a shelf path.
pub fn parse(patterns: &[String]) -> Vec<Pattern> {
    patterns.iter().map(|source| Pattern::new(source)).collect()
}

/// `run` with only the findings a pattern admits, and [`Run::filter`] set.
///
/// An empty `patterns` is no filter: the run comes back as it went in, with
/// `filter` left as it was. `paths` are the census row paths, which decide
/// whether a pattern matched anything at all.
pub fn narrow<'a>(
    mut run: Run,
    patterns: &[String],
    paths: impl IntoIterator<Item = &'a str>,
) -> Run {
    if patterns.is_empty() {
        return run;
    }
    let parsed = parse(patterns);
    let mut hit = vec![false; parsed.len()];
    for path in paths {
        for (at, pattern) in parsed.iter().enumerate() {
            if !hit[at] && pattern.matches(path) {
                hit[at] = true;
            }
        }
    }
    for finding in &run.findings {
        for (at, pattern) in parsed.iter().enumerate() {
            if !hit[at] && pattern.matches(&finding.path) {
                hit[at] = true;
            }
        }
    }
    let before = run.findings.len();
    run.findings
        .retain(|finding| admits(&parsed, &finding.path));
    run.filter = Some(Filtered {
        patterns: patterns.to_vec(),
        held_back: before - run.findings.len(),
        unmatched: patterns
            .iter()
            .zip(&hit)
            .filter(|(_, hit)| !**hit)
            .map(|(pattern, _)| pattern.clone())
            .collect(),
    });
    run
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_shelf_binding_segment_is_literal_in_a_filter() {
        let parsed = parse(&["docs/{context}/**".to_string()]);
        assert!(!admits(&parsed, "docs/billing/a.md"));
        assert!(admits(&parsed, "docs/{context}/a.md"));
    }

    /// #2528: a `.` segment is read away and a `..` segment is literal.
    #[test]
    fn a_dot_segment_is_read_away_and_nothing_else_is() {
        let parsed = parse(&["./docs/**".to_string()]);
        assert!(admits(&parsed, "docs/a.md"));
        assert!(!admits(&parsed, "other/a.md"));
        let parsed = parse(&["docs/x/../**".to_string()]);
        assert!(!admits(&parsed, "docs/a.md"));
    }

    /// The writer refuses two patches over one byte, so of two corrections of a
    /// word that overlap the longer one is written (#2913).
    #[test]
    fn the_longer_of_two_corrections_that_overlap_is_written() {
        let (spelling, term, other) = (crate::language::RULE, crate::retired::RULE, "other.rule");
        for (offered, written) in [
            // One inside the other, in each order and at each end.
            (&[(spelling, "a", 4, 9), (term, "a", 4, 17)][..], &[1][..]),
            (&[(term, "a", 4, 17), (spelling, "a", 4, 9)], &[0]),
            (&[(term, "a", 10, 17), (term, "a", 4, 17)], &[1]),
            (&[(term, "a", 4, 17), (term, "a", 6, 9)], &[0]),
            // One length: the retired term, and then the one that starts first.
            (&[(spelling, "a", 4, 9), (term, "a", 4, 9)], &[1]),
            (&[(spelling, "a", 4, 9), (term, "a", 6, 11)], &[1]),
            (&[(term, "a", 6, 11), (term, "a", 4, 9)], &[1]),
            // Each one holds a part of the other.
            (&[(term, "a", 4, 9), (term, "a", 7, 15)], &[1]),
            (&[(term, "a", 4, 12), (term, "a", 10, 14)], &[0]),
            // The one in the middle is out, so the two at its sides are not.
            (
                &[
                    (term, "a", 0, 9),
                    (spelling, "a", 8, 12),
                    (term, "a", 11, 19),
                ],
                &[0, 2],
            ),
            // No byte in common, or two files.
            (&[(term, "a", 4, 9), (spelling, "a", 9, 15)], &[0, 1]),
            (&[(term, "a", 4, 10), (spelling, "a", 10, 15)], &[0, 1]),
            (&[(term, "a", 4, 9), (term, "b", 4, 9)], &[0, 1]),
            // Another rule is the writer's to refuse.
            (&[(term, "a", 4, 17), (other, "a", 4, 9)], &[0, 1]),
        ] {
            let findings: Vec<crate::Finding> = offered
                .iter()
                .map(|&(rule, path, start, end)| crate::Finding {
                    rule,
                    severity: crate::Severity::Error,
                    obligation: None,
                    path: path.to_string(),
                    line: 1,
                    column: 1,
                    message: String::new(),
                    remediation: String::new(),
                    patch: Some(crate::Patch::Text {
                        path: path.to_string(),
                        start,
                        end,
                        expect: String::new(),
                        replacement: String::new(),
                    }),
                })
                .collect();
            let wanted: Vec<crate::Patch> = written
                .iter()
                .filter_map(|&index: &usize| findings[index].patch.clone())
                .collect();
            assert_eq!(patches(&findings, &[]), wanted, "{offered:?}");
        }
    }

    #[test]
    fn the_block_counts_in_the_singular_and_the_plural() {
        let one = Filtered {
            patterns: vec!["a/**".into(), "b/**".into()],
            held_back: 1,
            unmatched: vec!["b/**".into()],
        };
        assert_eq!(
            one.render(),
            "filter: --path a/** --path b/**\n  held back: 1 finding outside the filter\n  unmatched: b/** matches no file and no finding\n"
        );
        let none = Filtered {
            held_back: 0,
            unmatched: vec![],
            ..one
        };
        assert!(none.render().contains("held back: 0 findings outside"));
    }
}
