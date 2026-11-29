// SPDX-License-Identifier: Apache-2.0
//! A marked file at a path that no projection declaration can write.
//!
//! # The finding no check raised
//!
//! The census classifies a file as generated from its marker alone, and every
//! rule then leaves it to `headwater generate --check`, which compares it with
//! what a declaration writes. A corpus whose gate runs `headwater check` alone
//! never runs that comparison. So one marker line on an authored document took
//! it out of every check, and a strict run exited 0 over it (HW-OBL-0038).
//!
//! # What the rule decides, and what it does not
//!
//! The caller injects the set, because this crate cannot read the projection
//! declarations: the generate crate depends on this one. The set holds each
//! marked file whose path no declaration of the taxonomy can write, and
//! `headwater_generate::unclaimed` derives it without rendering anything. So
//! the finding says "no declaration of this taxonomy can write this path",
//! which is true on every run, and never "nothing writes it this run", which
//! is the claim only the rendered plan can make. A marked file at a path a
//! declaration names, which this run declined, is still the business of
//! `generate --check`.
//!
//! # Severity
//!
//! Error, and no fix, on the terms of a dead reference in
//! [the check layer](../../../../docs/spec/check-layer.md): the defect is
//! certain, and the remedy has two directions, delete the file or restore the
//! declaration, which is the author's choice. `generate --check` already exits
//! 1 on the same file, so a gate that runs `check` alone reaches the same
//! verdict.
//!
//! # Grain and anchor
//!
//! The corpus, on [`crate::discriminator`]'s terms: one instance, routed to
//! the corpus, so the coverage numbers do not move. The marker is on the first
//! line or inside the front-matter block that opens there, so the finding
//! anchors at line 1.

use crate::finding::{Finding, Severity};
use crate::instance::Outcome;
use crate::scope::{CorpusCheck, CorpusView};

pub const RULE: &str = "generated.marker.unclaimed";

const NO_SET: &str = "the view carries no set of unclaimed marked files for this corpus";

/// The check. It reads no declaration of its own: the caller derived the set
/// from the projections of the lock.
pub struct GeneratedUnclaimed;

impl CorpusCheck for GeneratedUnclaimed {
    const RULE: &'static str = self::RULE;
    /// The first edition of this rule.
    ///
    /// Raise the rule version when a rule's behavior changes.
    const VERSION: u32 = 1;
    const NEEDS_UNCLAIMED: bool = true;

    fn evaluate(&self, view: &CorpusView<'_>) -> Outcome {
        let Some(unclaimed) = view.unclaimed() else {
            return Outcome::Skipped(NO_SET.to_string());
        };
        Outcome::failed(
            unclaimed
                .iter()
                .map(|(path, kind)| finding(path, kind.as_deref()))
                .collect(),
        )
    }
}

fn finding(path: &str, kind: Option<&str>) -> Finding {
    let claim = match kind {
        Some(kind) => format!("carries a `{kind}` generated-file marker"),
        None => "carries a generated-file marker that names no kind".to_string(),
    };
    Finding {
        rule: self::RULE,
        severity: Severity::Error,
        obligation: None,
        path: path.to_string(),
        line: 1,
        column: 1,
        message: format!(
            "{claim}, and no projection declaration of this taxonomy can write this path, so no \
             run of `headwater generate` regenerates it and no check reads it"
        ),
        remediation: "delete the file, or remove the marker if a person wrote it, or restore the \
                      declaration that wrote it; `headwater generate --check` lists the same file \
                      as orphaned"
            .to_string(),
        patch: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    fn evaluate(set: &BTreeMap<String, Option<String>>) -> Vec<Finding> {
        match GeneratedUnclaimed.evaluate(&CorpusView::only_unclaimed(Some(set))) {
            Outcome::Failed(findings) => findings,
            Outcome::Passed => Vec::new(),
            other => panic!("{other:?}"),
        }
    }

    /// One error for each file, at line 1, naming the kind the marker names
    /// and both remedies.
    #[test]
    fn each_unclaimed_file_is_one_error_at_line_one() {
        let set = BTreeMap::from([
            (
                "docs/decisions/0001-a.md".to_string(),
                Some("decision_pages".to_string()),
            ),
            ("docs/spec/stray.md".to_string(), None),
        ]);
        let found = evaluate(&set);
        assert_eq!(found.len(), 2, "{found:#?}");
        assert_eq!(found[0].path, "docs/decisions/0001-a.md");
        assert_eq!(found[0].severity, Severity::Error);
        assert_eq!((found[0].line, found[0].column), (1, 1));
        assert!(!found[0].fixable());
        assert!(found[0].message.contains("`decision_pages`"), "{found:#?}");
        assert!(found[0].message.contains("no projection declaration"));
        assert!(found[1].message.contains("names no kind"), "{found:#?}");
        assert!(found[0].remediation.contains("delete the file"));
        assert!(found[0].remediation.contains("restore the declaration"));
    }

    /// An empty set is a pass, which is a verdict.
    #[test]
    fn an_empty_set_passes() {
        assert!(matches!(
            GeneratedUnclaimed.evaluate(&CorpusView::only_unclaimed(Some(&BTreeMap::new()))),
            Outcome::Passed
        ));
    }

    /// A view that carries no set is a skip, not a pass.
    #[test]
    fn a_view_without_the_set_skips() {
        assert!(matches!(
            GeneratedUnclaimed.evaluate(&CorpusView::only_unclaimed(None)),
            Outcome::Skipped(_)
        ));
    }
}
