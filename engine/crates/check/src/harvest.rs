// SPDX-License-Identifier: Apache-2.0
//! `harvest.pin.unread`: a pinned corpus export that did not read, as an error
//! that names the pin.
//!
//! [Distribution and federation](../../../../docs/spec/distribution-and-federation.md#the-tier-above-a-corpus-harvests-it)
//! says "a pinned export that the tier cannot read is a **finding that names
//! the pin**". Before this rule, the reason reached a reader only through an
//! anchor: `relation.target.unresolved` names the pin when an edge into it did
//! not bind. A pin that no anchor names reached nobody, so a tier that declared
//! a harvest and wrote no anchor into it yet heard nothing about an export that
//! was missing, moved or unpinned
//! ([#1311](https://github.com/headwater-ai/headwater/issues/1311)).
//!
//! This crate cannot read a pin: `headwater-import` depends on it and not the
//! other way round. So the caller reads each pin with
//! `headwater_import::harvest::over`, and hands this rule what it found as a
//! [`Harvest`]. The rule is about the declaration and not about the prose of a
//! file, so it creates no instance, and it enters the findings list for the
//! reason [`crate::pin`] does. It is never cached: the caller reads every pin
//! on every run, and each export path joins the read set, so `headwater gate`
//! over a later tree sees an export move.

use crate::finding::{Finding, Severity};
use crate::instance::Input;
use crate::scope::Scope;
use headwater_resolve::package::CONSUMER;

pub const RULE: &str = "harvest.pin.unread";

/// A pinned export that read and that states no identifier schemes, so the
/// clash check of [`crate::corpora`] did not cover it (#2221). An error and
/// never a pass: a pin whose schemes nothing compared is a clash check that
/// did not run.
pub const UNSTATED: &str = "harvest.pin.schemes_unstated";

/// The grain of [`RULE`]: a fact about a pin the consumer declares, read
/// against the tree, so it creates no instance.
pub const SCOPE: Scope = Scope::taxonomy();

/// Which edition of [`findings`] reached a verdict.
///
/// Raise the rule version when a rule's behavior changes. Edition 2 (#2305):
/// a pin is compared with the digest of the export in LF form, so a CRLF
/// checkout of an export is no longer an error, and a pin in the earlier
/// form, the digest of the CRLF bytes as they stand, is one `Info`.
pub const VERSION: u32 = 2;

/// Which edition of [`unstated`] reached a verdict. It is apart from
/// [`VERSION`] since edition 2 of [`RULE`], which changed nothing that
/// [`unstated`] reports.
///
/// Raise the rule version when a rule's behavior changes.
pub const UNSTATED_VERSION: u32 = 1;

/// Empty: a front-matter schema has no instance to hold this against.
pub const EXPORTABLE_AS: crate::scope::ExportTargets = &[];

/// One pinned export as a run read it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Harvest {
    /// The name the declaration is keyed by, under `harvests`.
    pub name: String,
    /// Where the committed export sits, relative to the repository root.
    pub at: String,
    /// The digest of the bytes at [`Self::at`], where they read, so that a
    /// gate sees them move whether or not they are the pinned bytes.
    pub digest: Option<String>,
    /// Why the export binds nothing, in the words its resolver refuses every
    /// string with, and `None` where it read.
    pub unread: Option<String>,
    /// For a pin that read only because it is in the earlier form, the digest
    /// of the CRLF bytes as they stand, the digest to pin now: that of the
    /// bytes in LF form. `None` for every other reading.
    pub legacy: Option<String>,
    /// The identifier schemes the export states, for a pin that read, and
    /// `None` where it states none: an export below version 1.4, and one that
    /// leaves `identifier_schemes` out. `None` for a live entry too, whose
    /// schemes come from the lock of the sibling.
    pub schemes: Option<Vec<crate::corpora::Scheme>>,
    /// The live half, for an entry that reads a corpus in the same repository
    /// from the tree and pins no export (HW-DR-0127). `None` for a pinned
    /// export. A live entry is held to the rules of [`crate::harvest_live`]
    /// and never to [`RULE`], so [`findings`] passes over it, and its `at` is
    /// the corpus root as declared, with no digest.
    pub live: Option<crate::harvest_live::Live>,
}

impl Harvest {
    /// What this reading read, as a read-set input: the export under its path
    /// from the root.
    pub fn input(&self) -> Input {
        Input::new(self.at.clone(), self.digest.as_deref())
    }
}

/// One error for each pin whose export did not read, and one `Info` for each
/// pin that read only in the earlier form, in declaration order.
pub fn findings(harvests: &[Harvest]) -> Vec<Finding> {
    harvests
        .iter()
        .filter(|harvest| harvest.live.is_none())
        .filter_map(|harvest| {
            if let (None, Some(now)) = (&harvest.unread, &harvest.legacy) {
                return Some(Finding {
                    rule: RULE,
                    severity: Severity::Info,
                    obligation: None,
                    path: CONSUMER.to_string(),
                    line: 0,
                    column: 0,
                    message: format!(
                        "`harvests.{}` pins the export at `{}` in the earlier form, the digest \
                         of its bytes with their CRLF line endings kept; the bytes are the \
                         pinned ones, and this engine now digests an export in LF form, \
                         which is {now}",
                        harvest.name, harvest.at
                    ),
                    remediation: format!(
                        "pin `{now}` as `harvests.{}.digest`, the digest `headwater export` \
                         prints for these bytes",
                        harvest.name
                    ),
                    patch: None,
                });
            }
            let why = harvest.unread.as_ref()?;
            Some(Finding {
                rule: RULE,
                severity: Severity::Error,
                obligation: None,
                path: CONSUMER.to_string(),
                line: 0,
                column: 0,
                message: format!(
                    "`harvests.{}` pins an export at `{}` that binds nothing: {why}",
                    harvest.name, harvest.at
                ),
                remediation: "commit the export the pin names at that path, or pin the digest of \
                              the export that is there, or remove the pin"
                    .to_string(),
                patch: None,
            })
        })
        .collect()
}

/// One error for each pin whose export read and states no identifier
/// schemes, in declaration order. A pin that did not read is [`RULE`]'s, and
/// it is not reported twice.
pub fn unstated(harvests: &[Harvest]) -> Vec<Finding> {
    harvests
        .iter()
        .filter(|harvest| {
            harvest.live.is_none() && harvest.unread.is_none() && harvest.schemes.is_none()
        })
        .map(|harvest| Finding {
            rule: UNSTATED,
            severity: Severity::Error,
            obligation: None,
            path: CONSUMER.to_string(),
            line: 0,
            column: 0,
            message: format!(
                "`harvests.{}` pins an export at `{}` ({}) that states no identifier schemes, \
                 so its schemes cannot be compared with those of this corpus or of any other \
                 source, and the clash check does not cover it",
                harvest.name,
                harvest.at,
                harvest.digest.as_deref().unwrap_or("no digest")
            ),
            remediation: "export the source again with an engine that writes export version \
                          1.4 or later, which states `identifier_schemes`, commit that file at \
                          the path, and pin its digest"
                .to_string(),
            patch: None,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn harvest(name: &str, unread: Option<&str>) -> Harvest {
        Harvest {
            name: name.to_string(),
            at: format!("harvest/{name}.json"),
            digest: None,
            unread: unread.map(str::to_string),
            legacy: None,
            schemes: None,
            live: None,
        }
    }

    #[test]
    fn a_pin_that_read_is_silent_and_one_that_did_not_is_named() {
        let found = findings(&[
            harvest("repo-a", None),
            harvest("repo-b", Some("it did not read")),
        ]);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].rule, RULE);
        assert_eq!(found[0].severity, Severity::Error);
        assert_eq!(found[0].path, CONSUMER);
        assert!(
            found[0].message.contains("`harvests.repo-b`")
                && found[0].message.contains("harvest/repo-b.json")
                && found[0].message.contains("it did not read"),
            "{}",
            found[0].message
        );
    }

    /// `harvest.pin.schemes_unstated` names a pin that read and states no
    /// schemes. A pin that did not read is the other rule's and is not
    /// reported twice, a pin that states an empty list has stated its
    /// schemes, and a live entry is no pin.
    #[test]
    fn a_pin_that_read_and_states_no_schemes_is_named_once_and_no_other_entry_is() {
        let mut stated = harvest("repo-c", None);
        stated.schemes = Some(Vec::new());
        let mut live = harvest("b", None);
        live.live = Some(crate::harvest_live::Live {
            corpus: "services/b".to_string(),
            export: "partner".to_string(),
            resolver: "live-b".to_string(),
            beside: None,
            state: crate::harvest_live::State::Unread("it did not read".to_string()),
        });
        let found = unstated(&[
            harvest("repo-a", None),
            harvest("repo-b", Some("it did not read")),
            stated,
            live,
        ]);
        assert_eq!(found.len(), 1, "{found:?}");
        assert_eq!(found[0].rule, UNSTATED);
        assert_eq!(found[0].severity, Severity::Error);
        assert_eq!(found[0].path, CONSUMER);
        assert!(
            found[0].message.contains("`harvests.repo-a`")
                && found[0].message.contains("states no identifier schemes"),
            "{}",
            found[0].message
        );
    }

    /// A live entry is no pin. Its reading is the three `harvest.live.*`
    /// rules', so this rule passes it over whatever the reading carries.
    #[test]
    fn a_live_entry_is_not_a_pin_and_this_rule_does_not_report_it() {
        let mut live = harvest("b", Some("it did not read"));
        live.live = Some(crate::harvest_live::Live {
            corpus: "services/b".to_string(),
            export: "partner".to_string(),
            resolver: "live-b".to_string(),
            beside: None,
            state: crate::harvest_live::State::Unread("it did not read".to_string()),
        });
        assert!(findings(&[live]).is_empty());
    }

    /// #2305: a pin in the earlier form read, so it is one `Info` that names
    /// the digest to pin now, and never an error. A pin in the current form
    /// that read is silent beside it.
    #[test]
    fn a_pin_in_the_earlier_form_is_one_info_that_names_the_digest_to_pin_now() {
        let mut earlier = harvest("repo-b", None);
        earlier.legacy = Some("sha256:lf".to_string());
        let found = findings(&[harvest("repo-a", None), earlier]);
        assert_eq!(found.len(), 1, "{found:?}");
        assert_eq!(found[0].rule, RULE);
        assert_eq!(found[0].severity, Severity::Info);
        assert!(
            found[0].message.starts_with("`harvests.repo-b`")
                && found[0].message.contains("earlier form")
                && found[0].message.contains("sha256:lf"),
            "{}",
            found[0].message
        );
        assert!(
            found[0].remediation.contains("`sha256:lf`"),
            "{}",
            found[0].remediation
        );
    }

    #[test]
    fn no_pin_is_no_finding() {
        assert!(findings(&[]).is_empty());
    }

    #[test]
    fn every_unread_pin_is_its_own_finding_in_declaration_order() {
        let found = findings(&[
            harvest("repo-a", Some("it did not read")),
            harvest("repo-b", None),
            harvest("repo-c", Some("it is not the pinned artifact")),
        ]);
        let heads: Vec<bool> = found
            .iter()
            .zip(["repo-a", "repo-c"])
            .map(|(finding, name)| finding.message.starts_with(&format!("`harvests.{name}`")))
            .collect();
        assert_eq!(found.len(), 2);
        assert_eq!(heads, vec![true, true]);
    }
}
