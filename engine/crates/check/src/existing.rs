// SPDX-License-Identifier: Apache-2.0
//! Which findings of a rule stood before the change, so that a blocking
//! control that spares `existing` blocks only a finding the change added
//! (#2103).
//!
//! An adopter can promote a rule to `posture: blocking` only when the corpus
//! holds no finding of it, or every old finding fails the gate. The adoption
//! block holds a `(document, rule)` pair, so a second finding of the rule in a
//! document it already names is absorbed. This module is the other way: it
//! reads the prior version of each document the change carries, runs the same
//! rule over it, and counts.
//!
//! # What stood
//!
//! A finding stood when the change does not carry its document, or when the
//! prior version of the document held at least as many findings with the same
//! rule and message. The line and the column are not part of the identity, so
//! a finding that an edit moved down the document stood. A finding is new
//! when the change adds the document, when the prior version did not open or
//! parse, when the path binds to no row, and when the rule could not be run
//! over the prior version. Each of those fails closed: the finding blocks.
//!
//! The known blind spot: a change that removes one finding and adds another
//! with the same message in the same document leaves the count where it was,
//! so the new finding is spared.
//!
//! # A run-level projection, and no cache entry
//!
//! The prior evaluation is recorded while [`crate::scope::over_documents`]
//! walks the rows, because that is where the check object and the row are in
//! reach together. It rides on the [`crate::cache::Cache`] for that reason
//! alone: the cache is the one value every document-scoped instance is handed
//! by mutable reference. Nothing here is keyed or written, no rule's version
//! moves, and a warm cache records the same prior findings, because the prior
//! pass runs whether the current verdict was served or evaluated.
//!
//! The projection is read after the adoption block and the directives, as
//! [`crate::spare::classify`] is, over the live findings alone.

use crate::change::{Change, Prior};
use crate::finding::Finding;
use std::collections::{BTreeMap, BTreeSet, HashSet};

/// The rules whose prior findings a run records, and what each prior version
/// held.
#[derive(Clone, Debug, Default)]
pub struct Pass {
    rules: BTreeSet<&'static str>,
    /// Per document and rule: the count of each message the prior version
    /// held, or `None` where the rule could not be run over it.
    prior: BTreeMap<(String, &'static str), Option<BTreeMap<String, usize>>>,
}

impl Pass {
    /// A pass over `rules`, the rules a control spares `existing` for.
    pub fn over(rules: BTreeSet<&'static str>) -> Pass {
        Pass {
            rules,
            prior: BTreeMap::new(),
        }
    }

    /// Whether the run records the prior findings of `rule`.
    pub fn wants(&self, rule: &str) -> bool {
        self.rules.contains(rule)
    }

    /// Record what `rule` found over the prior version of `path`, or `None`
    /// where it could not be run there.
    pub fn record(&mut self, rule: &'static str, path: &str, found: Option<&[Finding]>) {
        let counted = found.map(|found| {
            let mut counts = BTreeMap::new();
            for finding in found.iter().filter(|finding| finding.rule == rule) {
                *counts.entry(finding.message.clone()).or_insert(0) += 1;
            }
            counts
        });
        self.prior.insert((path.to_string(), rule), counted);
    }
}

/// The identity of one live finding inside a run.
type Key = (String, &'static str, usize, usize, String);

fn key(finding: &Finding) -> Key {
    (
        finding.path.clone(),
        finding.rule,
        finding.line,
        finding.column,
        finding.message.clone(),
    )
}

/// Which live findings of the recorded rules the change added.
#[derive(Clone, Debug, Default)]
pub struct Stood {
    /// Whether the run had a change. A run without one holds no new finding.
    scoped: bool,
    rules: BTreeSet<&'static str>,
    new: HashSet<Key>,
}

impl Stood {
    /// Classify `findings`, the live findings of the run, against the prior
    /// findings `pass` recorded and the change.
    pub fn classify(findings: &[Finding], pass: &Pass, change: Option<&Change>) -> Stood {
        let Some(change) = change else {
            return Stood {
                scoped: false,
                rules: pass.rules.clone(),
                new: HashSet::new(),
            };
        };
        let mut new = HashSet::new();
        // Per document, rule and message: the live findings in finding order.
        let mut groups: BTreeMap<(&str, &'static str, &str), Vec<&Finding>> = BTreeMap::new();
        for finding in findings.iter().filter(|finding| pass.wants(finding.rule)) {
            match change.prior_of(&finding.path) {
                Ok(Prior::Unchanged) => {}
                Ok(Prior::Added) | Err(_) => {
                    new.insert(key(finding));
                }
                Ok(Prior::Committed { .. }) => groups
                    .entry((&finding.path, finding.rule, &finding.message))
                    .or_default()
                    .push(finding),
            }
        }
        for ((path, rule, message), group) in groups {
            let held = match pass.prior.get(&(path.to_string(), rule)) {
                Some(Some(counts)) => counts.get(message).copied().unwrap_or(0),
                // The rule did not run over the prior version, so nothing is
                // known to have stood.
                Some(None) | None => 0,
            };
            // The first `held` findings stood and the rest are new. Which of
            // two equal findings the change added is not knowable from a
            // count, and the gate needs only how many.
            for finding in group.into_iter().skip(held) {
                new.insert(key(finding));
            }
        }
        Stood {
            scoped: true,
            rules: pass.rules.clone(),
            new,
        }
    }

    /// Whether `finding` stood before the change. Only a finding of a recorded
    /// rule is asked, and a run without a change answers yes for each.
    pub fn stood(&self, finding: &Finding) -> bool {
        self.rules.contains(finding.rule) && !self.new.contains(&key(finding))
    }

    /// The line the text report prints for a run without a change that a
    /// control spares `existing` in, and `None` otherwise.
    pub fn notice(&self) -> Option<String> {
        match self.scoped || self.rules.is_empty() {
            true => None,
            false => Some(format!(
                "spares existing: no change was given, so no finding of {} is new and none \
                 blocks. Pass --change to block the findings a change adds.",
                self.rules.iter().copied().collect::<Vec<_>>().join(", ")
            )),
        }
    }
}
