// SPDX-License-Identifier: Apache-2.0
//! A Shape-origin check at corpus grain, and the first rule that runs only
//! where a control names it: a file under the corpus root that no shelf claims.
//!
//! # The finding an adopter asked for
//!
//! A path that no shelf claims is a census row and, by default, no finding
//! ([the check layer](../../../../docs/spec/check-layer.md#two-phases-and-why-the-order-matters)). That is
//! right for a corpus that leaves a file untyped on purpose, and this
//! repository carries two. It is wrong for a corpus in migration: a shelf path
//! written against the wrong base claims nothing, every document under it
//! leaves every check, and a strict run exits 0 (#2341, the adopter's R4). The
//! rule `census.document.untyped` is the finding, for each such row.
//!
//! # Off unless a control names it
//!
//! The engine registers the rule, and [`crate::run`] makes an instance of it
//! only where a control of the lock names `check:census.document.untyped`
//! ([HW-DR-0148](../../../../docs/decisions/0148-an-engine-rule-can-run-only-where-a-control-names-it.md)).
//! Where none does, the run makes no instance and the register does not count
//! the rule as one that reaches no obligation. So the default stays "a census
//! row and no finding", and wherever the rule runs a control binds it. The
//! control's posture decides whether the warning blocks a strict run.
//! `spares: [existing]` is not available to it, because the resolver admits
//! that member only on a rule that reads one document at a time, and this rule
//! reads the corpus.
//!
//! # Which rows this rule reads, and which it does not
//!
//! It reads every row whose resolution stopped at step 1, `NoShelf`, with or
//! without front matter: a file that has no front matter is still a file the
//! author put on no shelf. It does not read a file with no front matter that a
//! shelf claims, because the shelf is right and the census row already names
//! the front matter that types it. It does not read a shelf tie, an abstract
//! kind or a discriminator stop, which [`crate::discriminator`] and the
//! taxonomy's validation own. It does not read an excluded, generated or
//! non-Markdown row, because the census never resolves those.
//!
//! # Why the grain is the corpus
//!
//! On [`crate::discriminator`]'s terms: an untyped row has no kind, so no
//! document-grained instance reaches it. One instance, routed to the corpus,
//! so the coverage numbers do not move. The view hands this rule the paths, and
//! they join the cache key, because a row with no front matter is in no read
//! set. See [`crate::scope::CorpusCheck::NEEDS_UNSHELVED`].
//!
//! # Severity
//!
//! Warning. The remedy is a judgment: add a shelf, move the file onto one,
//! give it front matter on a shelf, or exclude it. No fix. The finding anchors
//! at the first line, because the stop is about the path and not a line.

use crate::finding::{Finding, Severity};
use crate::instance::Outcome;
use crate::scope::{CorpusCheck, CorpusView};
use headwater_census::resolve::Untyped;

pub const RULE: &str = "census.document.untyped";

const NO_ROWS: &str = "the view carries no unshelved paths for this corpus";

/// The check. It reads no declaration of its own: the shelves already decided
/// the stop, and the census carries it.
pub struct DocumentUntyped;

impl CorpusCheck for DocumentUntyped {
    const RULE: &'static str = self::RULE;
    /// The first edition of this rule.
    ///
    /// Raise the rule version when a rule's behavior changes.
    const VERSION: u32 = 1;
    const NEEDS_UNSHELVED: bool = true;

    fn evaluate(&self, view: &CorpusView<'_>) -> Outcome {
        let Some(paths) = view.unshelved() else {
            return Outcome::Skipped(NO_ROWS.to_string());
        };
        Outcome::failed(paths.iter().map(|path| finding(path)).collect())
    }
}

/// One warning for one path that no shelf claims.
fn finding(path: &str) -> Finding {
    // The census reason's own sentence, so that the census row and the
    // finding cannot say two different things about one file.
    let message = format!(
        "{}, so no kind resolves and no check of a kind reaches this file",
        Untyped::NoShelf
    );
    let remediation = format!(
        "declare a shelf whose path claims `{path}`, move the file onto a shelf, or name it \
         under `corpus.exclude` if it is untyped on purpose; `headwater explain {path}` prints \
         the census row"
    );
    Finding {
        rule: self::RULE,
        severity: Severity::Warn,
        obligation: None,
        path: path.to_string(),
        line: 1,
        column: 1,
        message,
        remediation,
        patch: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn evaluate(paths: Vec<&str>) -> Vec<Finding> {
        match DocumentUntyped.evaluate(&CorpusView::only_unshelved(Some(paths))) {
            Outcome::Failed(findings) => findings,
            Outcome::Passed => Vec::new(),
            other => panic!("{other:?}"),
        }
    }

    /// One warning for each path, at line 1, with the census sentence and no
    /// fix.
    #[test]
    fn each_unshelved_path_is_one_warning_at_the_first_line() {
        let found = evaluate(vec![
            "docs/planner/README.md",
            "docs/planner/proposals/x.md",
        ]);
        assert_eq!(found.len(), 2, "{found:#?}");
        for (finding, path) in found
            .iter()
            .zip(["docs/planner/README.md", "docs/planner/proposals/x.md"])
        {
            assert_eq!(finding.rule, RULE);
            assert_eq!(finding.severity, Severity::Warn);
            assert_eq!(finding.path, path);
            assert_eq!((finding.line, finding.column), (1, 1));
            assert!(!finding.fixable());
            assert!(finding.message.contains(&Untyped::NoShelf.to_string()));
            assert!(finding.remediation.contains("corpus.exclude"));
        }
    }

    /// No unshelved path is a pass, not a skip.
    #[test]
    fn no_unshelved_path_passes() {
        assert!(evaluate(Vec::new()).is_empty());
    }

    /// A view built without the set skips rather than passing.
    #[test]
    fn a_view_without_the_set_skips() {
        assert!(matches!(
            DocumentUntyped.evaluate(&CorpusView::only_unshelved(None)),
            Outcome::Skipped(_)
        ));
    }
}
