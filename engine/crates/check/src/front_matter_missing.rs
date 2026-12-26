// SPDX-License-Identifier: Apache-2.0
//! A Shape-origin check at corpus grain that runs only where a control names
//! it: a file that a shelf claims and that carries no front matter.
//!
//! # The finding an adopter asked for
//!
//! A shelf file with no `---` block is a census row, `untyped`, and by default
//! no finding ([the check layer](../../../../docs/spec/check-layer.md#two-phases-and-why-the-order-matters)).
//! That is right for a corpus in migration, where a shelf holds files nobody
//! has typed yet. It is wrong for a corpus that has finished migrating: a file
//! that lost its block leaves every check of its kind, and a strict run exits
//! 0 (#1737, the adopter's R23). The rule `census.front_matter.missing` is the
//! finding, for each such row.
//!
//! # Off unless a control names it
//!
//! On [`crate::document_untyped`]'s terms
//! ([HW-DR-0148](../../../../docs/decisions/0148-an-engine-rule-can-run-only-where-a-control-names-it.md),
//! [HW-DR-0168](../../../../docs/decisions/0168-an-entry-the-census-could-not-read-is-an-error-on-the-second-ground-and-an-exclusion-wins-over-what-the-walk-found.md)):
//! [`crate::run`] makes an instance only where a control of the lock names
//! `check:census.front_matter.missing`, and the control's posture decides
//! whether the warning blocks a strict run.
//!
//! # Which rows this rule reads, and which it does not
//!
//! It reads every row `Untyped::NoFrontMatter`, whatever the shelf says about
//! the kind: a homogeneous shelf, a shelf that admits several kinds, and a
//! shelf of files in a comment-header form. It does not read a path that no
//! shelf claims, which is [`crate::document_untyped`], so the two rules never
//! report one file twice. It does not read an excluded, generated or
//! non-Markdown row, because the census never resolves those, nor an entry the
//! census could not read, which is [`crate::entry_unread`].
//!
//! # Why the grain is the corpus
//!
//! On [`crate::document_untyped`]'s terms: the row carries no document, so it
//! is in no read set, and the view hands this rule the rows and they join the
//! cache key. See [`crate::scope::CorpusCheck::NEEDS_UNTYPED_ON_SHELF`].
//!
//! # Severity
//!
//! Warning, with no fix. The message is the census row's own sentence, which
//! names the shelf and the front matter that would type the file, so the row
//! and the finding cannot say two different things about one file. The remedy
//! is a judgment: give the file that front matter, move it off the shelf, or
//! exclude it.

use crate::finding::{Finding, Severity};
use crate::instance::Outcome;
use crate::scope::{CorpusCheck, CorpusView};
use headwater_census::census::{Census, Outcome as Row, Untyped};

pub const RULE: &str = "census.front_matter.missing";

const NO_ROWS: &str = "the view carries no shelf rows without front matter for this corpus";

/// One census row: a file a shelf claims, with no front matter.
#[derive(Clone, Debug)]
pub struct Missing<'a> {
    pub path: &'a str,
    /// The census row's sentence, [`Row::detail`].
    pub detail: String,
}

impl Missing<'_> {
    /// The line this row contributes to the cache key: every field the
    /// finding prints.
    pub fn key_line(&self) -> String {
        format!("{}\t{}\n", self.path, self.detail)
    }
}

/// Every census row that a shelf claims and that has no front matter, in
/// census order.
pub fn rows(census: &Census) -> Vec<Missing<'_>> {
    census
        .rows
        .iter()
        .filter(|row| matches!(row.outcome, Row::Untyped(Untyped::NoFrontMatter { .. })))
        .map(|row| Missing {
            path: row.path.as_str(),
            detail: row.outcome.detail(),
        })
        .collect()
}

/// The check. It reads no declaration of its own: the shelf already decided
/// the row, and the census carries it.
pub struct FrontMatterMissing;

impl CorpusCheck for FrontMatterMissing {
    const RULE: &'static str = self::RULE;
    /// The first edition of this rule.
    ///
    /// Raise the rule version when a rule's behavior changes.
    const VERSION: u32 = 1;
    const NEEDS_UNTYPED_ON_SHELF: bool = true;

    fn evaluate(&self, view: &CorpusView<'_>) -> Outcome {
        let Some(rows) = view.untyped_on_shelf() else {
            return Outcome::Skipped(NO_ROWS.to_string());
        };
        Outcome::failed(rows.iter().map(finding).collect())
    }
}

/// One warning for one shelf file with no front matter.
fn finding(row: &Missing<'_>) -> Finding {
    let path = row.path;
    let remediation = format!(
        "give `{path}` the front matter the message names, move it off the shelf, or name it \
         under `corpus.exclude` if it stays untyped on purpose; `headwater explain {path}` \
         prints the census row"
    );
    Finding {
        rule: self::RULE,
        severity: Severity::Warn,
        obligation: None,
        path: path.to_string(),
        line: 1,
        column: 1,
        message: row.detail.clone(),
        remediation,
        patch: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn evaluate(rows: Option<Vec<Missing<'_>>>) -> Outcome {
        FrontMatterMissing.evaluate(&CorpusView::only_untyped_on_shelf(rows))
    }

    /// One warning for each row, at line 1, with the census sentence and no
    /// fix.
    #[test]
    fn each_row_is_one_warning_with_the_census_sentence() {
        let rows = vec![
            Missing {
                path: "docs/decisions/a.md",
                detail: "no front matter, so nobody has typed this file. It sits on".into(),
            },
            Missing {
                path: "docs/guides/b.md",
                detail: "no front matter, and another sentence".into(),
            },
        ];
        let Outcome::Failed(found) = evaluate(Some(rows.clone())) else {
            panic!("expected findings");
        };
        assert_eq!(found.len(), 2, "{found:#?}");
        for (finding, row) in found.iter().zip(&rows) {
            assert_eq!(finding.rule, RULE);
            assert_eq!(finding.severity, Severity::Warn);
            assert_eq!(finding.path, row.path);
            assert_eq!(finding.message, row.detail);
            assert_eq!((finding.line, finding.column), (1, 1));
            assert!(!finding.fixable());
            assert!(finding.remediation.contains("corpus.exclude"));
        }
    }

    /// No row is a pass, not a skip.
    #[test]
    fn no_row_passes() {
        assert!(matches!(evaluate(Some(Vec::new())), Outcome::Passed));
    }

    /// A view built without the set skips rather than passing.
    #[test]
    fn a_view_without_the_set_skips() {
        assert!(matches!(evaluate(None), Outcome::Skipped(_)));
    }
}
