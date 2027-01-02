// SPDX-License-Identifier: Apache-2.0
//! A Graph-origin check: no relation entry names the document that declares it.
//!
//! # The gap this closes
//!
//! A document could draw on itself, supersede itself or govern itself, and no
//! rule reported it ([#1232](https://github.com/headwater-ai/headwater/issues/1232)).
//! The target resolved, so [`crate::target`] passed it. The relation admits the
//! document's kind at both ends, so [`crate::endpoint`] passed it too. The
//! graph kept an edge whose two ends are one node.
//!
//! # Which relations may point at their own document: association alone
//!
//! [The taxonomy model](../../../../docs/spec/taxonomy-model.md#behavior-at-the-limits)
//! rules it: "Self-reference stays invalid in every family except
//! association." So the rule is generated from every declared relation whose
//! family is not `association`, as [`crate::target`] is generated from every
//! relation, and it names no relation. A relation in any other family, or in
//! no declared family, that points at its own document asserts nothing (a
//! document that draws on, governs, constrains or traces to itself) or asserts
//! a contradiction (a document that supersedes itself). An association edge is
//! exempt because the family is the one [the taxonomy model](../../../../docs/spec/taxonomy-model.md) lets cycle, and a relation of
//! it has no instance here, so it is outside the denominator rather than a
//! pass inside it.
//!
//! OB-REL-7 in the standard package is the obligation this rule discharges, and
//! it states the same thing.
//!
//! # The unit is the authored entry
//!
//! For [`crate::target`]'s reason: one instance is one entry of one
//! `relations:` block. A document that writes both halves of a reciprocal onto
//! itself gets two findings, one for each line it wrote, and the inverse half
//! is read as well as the declared one.
//!
//! # What it is not
//!
//! It compares the resolved target with the declaring document, and only a
//! target that resolved to a document is compared. A target that resolved to
//! nothing is [`crate::target`]'s finding, so an unbound target passes here,
//! and so does a `Withheld` target. Every instance stays in the denominator,
//! whatever its verdict, for the reason [`crate::target`] gives.
//!
//! # An anchor onto the declaring document's own file
//!
//! A target written as a path, under a relation whose endpoint admits a
//! `code_path` anchor and no document (in headwater/standard: `governs`),
//! binds as an anchor and not as a document. This rule reports one such
//! anchor: a `source-tree` anchor whose every pattern has no wildcard and is
//! the declaring document's own path. A decision that writes `governs:` with
//! its own path governs itself, and the owner ruled that this exact case is a
//! self-reference under [the taxonomy model](../../../../docs/spec/taxonomy-model.md)'s rule (#1350, 2026-09-29: "Report it, exact
//! own file"). Under a relation whose endpoint also admits a document, such as
//! `traces_to`, the own path binds as a document named by its path and never
//! as an anchor (#1410), and that is `relation.target.unresolved`'s finding.
//!
//! A list whose every member is the own file names the exact own file and
//! nothing wider, so it is reported as the one-member list is. The graph sorts
//! a list and keeps its duplicates, so `[own, own]` reaches this rule as two
//! patterns, and a rule that required one pattern passes it.
//!
//! Every other anchor passes, because the ruling reaches the exact own file and
//! nothing wider. An anchor is a pattern over the tree and not a document
//! identity
//! ([HW-DR-0074](../../../../docs/decisions/0074-a-code-path-anchor-is-a-pattern-over-the-tree-and-it-binds-when-the-pattern-matches-at-least-one-entry.md)).
//! A pattern with a wildcard that matches the own file passes, as when a
//! decision governs the directory it sits in, and that is often correct. A
//! list that holds the own file among other paths passes. An anchor of any
//! resolver other than `source-tree` passes, `comment-scan` included, although
//! `comment-scan` reads the same tree. The ruling reached a `code_path` anchor
//! that `source-tree` binds, and a `comment-scan` anchor binds a citation in a
//! test site, which is another thing than the file that declares it. A
//! resolver name that no corpus supplies passes for the same reason.
//!
//! The comparison is byte-exact on every filesystem. A pattern that differs
//! from the own path only in case is not the exact own file, and this rule
//! passes it. On a case-sensitive tree that pattern resolves to nothing, which
//! is `relation.target.unresolved`'s finding. On a case-insensitive tree the
//! resolver's literal branch finds the file, and the pattern passes here too.
//! A rule that compared without case would give a different verdict on two
//! machines for one corpus. The census makes the same ruling for the `.md`
//! extension.
//!
//! An anchor that carries `excluded_by` is reported all the same. The
//! exclusion is a note about the file that the pattern names, and never about
//! the edge, so it does not make the self-reference less of one. Under one
//! corpus the case does not arise: the census reads no excluded entry as a
//! document, and the resolver matches the same exclusion list, so a declaring
//! document's own path never carries it. The unit tests hold it on a target
//! built by hand.

use crate::finding::{at, Finding, Severity};
use crate::instance::Outcome;
use crate::scope::{EdgeCheck, EdgeUnit, EdgeView};
use headwater_graph::declarations::Relation;
use headwater_graph::{Declarations, Target};

pub const RULE: &str = "relation.target.is_source";

/// A group with no half at all, which the instantiation never produces.
/// Recorded rather than panicked on, as in [`crate::target`].
const NO_HALF: &str = "the entry carries no declared half";

/// The one family [the taxonomy model](../../../../docs/spec/taxonomy-model.md) lets point at its own document.
pub(crate) const EXEMPT_FAMILY: &str = "association";

/// The check, generated from the relation declarations.
pub struct SelfTarget<'a> {
    /// Every declared relation outside the association family, because none of
    /// them admits a self-edge.
    declared: Vec<&'a Relation>,
}

impl<'a> SelfTarget<'a> {
    pub fn over(declarations: &'a Declarations) -> Self {
        SelfTarget {
            declared: declarations
                .relations
                .iter()
                .filter(|relation| relation.family.as_deref() != Some(EXEMPT_FAMILY))
                .collect(),
        }
    }
}

impl EdgeCheck for SelfTarget<'_> {
    const RULE: &'static str = self::RULE;
    /// See [`crate::scope::EdgeCheck::VERSION`].
    ///
    /// Raise the rule version when a rule's behavior changes.
    const VERSION: u32 = 3;
    /// See the module comment.
    const UNIT: EdgeUnit = EdgeUnit::Entry;

    fn instantiates(&self, relation: &str) -> bool {
        self.declared.iter().any(|known| known.name == relation)
    }

    fn evaluate(&self, view: &EdgeView<'_>) -> Outcome {
        // One entry is one half by construction, and either direction can be
        // the one an author wrote.
        let Some(edge) = view.declared_half().or_else(|| view.inverse_half()) else {
            return Outcome::Skipped(NO_HALF.to_string());
        };

        let (message, remediation) = match &edge.target {
            // The path is the identity of a node, so two ends that share
            // one path are one document.
            Target::Document { path, .. } if *path == edge.source.path => (
                format!(
                    "`{}` declares `{}: {}`, and that names the document that declares it",
                    edge.source.name(), edge.name, edge.raw_target
                ),
                format!(
                    "name the document that `{}` actually means under `{}`, or delete the entry, because only an association relation may point at its own document",
                    edge.source.name(), edge.name
                ),
            ),
            target if names_own_file(target, &edge.source.path) => (
                format!(
                    "`{}` declares `{}: {}`, and that names its own file `{}`",
                    edge.source.name(), edge.name, edge.raw_target, edge.source.path
                ),
                format!(
                    "name the file that `{}` actually means under `{}`, or delete the entry, because only an association relation may point at its own document",
                    edge.source.name(), edge.name
                ),
            ),
            _ => return Outcome::Passed,
        };

        let (line, column) = at(Some(edge.span));
        Outcome::failed_with(Finding {
            rule: self::RULE,
            severity: Severity::Error,
            obligation: None,
            path: edge.source.path.clone(),
            line,
            column,
            message,
            remediation,
            // No fix: the author alone knows which document or file the entry
            // meant, or whether it meant none.
            patch: None,
        })
    }
}

/// Whether an anchor target is exactly the declaring document's own file: a
/// `source-tree` anchor with at least one pattern, every pattern literal and
/// equal to the source's path. Both sides are normalized repository-relative
/// paths, so byte equality is the comparison. A wildcard, a list that holds
/// another path, another resolver and every non-anchor target answer no. See
/// the module comment.
fn names_own_file(target: &Target, source_path: &str) -> bool {
    let Target::Anchor {
        resolver, patterns, ..
    } = target
    else {
        return false;
    };
    resolver == SOURCE_TREE
        && !patterns.is_empty()
        && patterns.iter().all(|member| {
            headwater_meta::Pattern::new(&member.pattern).is_literal()
                && member.pattern == source_path
        })
}

/// The one resolver whose anchor the owner's ruling on #1350 reached: a
/// `code_path` pattern over the tree that holds the declaring document.
/// Another resolver passes, `comment-scan` included, although it reads the
/// same tree, because what it binds is another thing than the declaring file.
/// See the module comment.
const SOURCE_TREE: &str = "source-tree";

#[cfg(test)]
mod tests {
    use super::*;
    use headwater_graph::edges::PatternMember;

    fn anchor(resolver: &str, patterns: &[&str]) -> Target {
        excluded(resolver, patterns, None)
    }

    fn excluded(resolver: &str, patterns: &[&str], excluded_by: Option<&str>) -> Target {
        Target::Anchor {
            anchor_kind: "code_path".to_string(),
            resolver: resolver.to_string(),
            normalized: patterns.join(", "),
            excluded_by: excluded_by.map(str::to_string),
            revision: headwater_graph::anchors::Revision::known(None),
            patterns: patterns
                .iter()
                .map(|pattern| PatternMember {
                    pattern: pattern.to_string(),
                    region: None,
                    consumer: false,
                    matched: vec![pattern.to_string()],
                    revision: headwater_graph::anchors::Revision::known(None),
                })
                .collect(),
        }
    }

    #[test]
    fn a_single_literal_source_tree_pattern_equal_to_the_source_is_its_own_file() {
        assert!(names_own_file(
            &anchor("source-tree", &["docs/a.md"]),
            "docs/a.md"
        ));
    }

    #[test]
    fn another_file_a_list_a_wildcard_and_another_resolver_are_not() {
        assert!(!names_own_file(
            &anchor("source-tree", &["docs/b.md"]),
            "docs/a.md"
        ));
        assert!(!names_own_file(
            &anchor("source-tree", &["docs/a.md", "docs/b.md"]),
            "docs/a.md"
        ));
        assert!(!names_own_file(
            &anchor("snapshot", &["docs/a.md"]),
            "docs/a.md"
        ));
        // A file whose own name holds a wildcard character: the pattern that
        // spells it is a glob over more than that file, so it is wider than
        // the exact own file.
        assert!(!names_own_file(
            &anchor("source-tree", &["docs/a?.md"]),
            "docs/a?.md"
        ));
    }

    /// The comparison is equality of whole paths. A literal that is the end
    /// of the own path names another file (a `docs/README.md` that governs
    /// the root `README.md`), and a literal that is its start names the
    /// directory it sits in, which is wider than the exact own file.
    #[test]
    fn a_literal_that_is_only_the_end_or_the_start_of_the_own_path_is_not() {
        assert!(!names_own_file(
            &anchor("source-tree", &["a.md"]),
            "docs/a.md"
        ));
        assert!(!names_own_file(
            &anchor("source-tree", &["docs"]),
            "docs/a.md"
        ));
        assert!(!names_own_file(
            &anchor("source-tree", &["docs/a.md"]),
            "other/docs/a.md"
        ));
    }

    /// A list whose every member is the own file names the exact own file,
    /// and the owner's ruling on #1350 reaches it. A list that holds another
    /// path, even once, is wider and passes.
    #[test]
    fn a_list_whose_every_member_is_the_own_file_is_its_own_file() {
        assert!(names_own_file(
            &anchor("source-tree", &["docs/a.md", "docs/a.md"]),
            "docs/a.md"
        ));
        assert!(!names_own_file(
            &anchor("source-tree", &["docs/a.md", "docs/a.md", "docs/b.md"]),
            "docs/a.md"
        ));
        assert!(!names_own_file(&anchor("source-tree", &[]), "docs/a.md"));
    }

    /// The comparison is byte-exact on every filesystem, so a pattern that
    /// differs from the own path only in case is not the own file. See the
    /// module comment.
    #[test]
    fn a_pattern_that_differs_from_the_own_path_only_in_case_is_not() {
        assert!(!names_own_file(
            &anchor("source-tree", &["docs/A.md"]),
            "docs/a.md"
        ));
    }

    /// The allowlist is `source-tree` alone. `comment-scan` reads the same
    /// tree and still passes, and so does a resolver name no corpus supplies.
    #[test]
    fn comment_scan_and_an_unknown_resolver_are_not() {
        assert!(!names_own_file(
            &anchor("comment-scan", &["docs/a.md"]),
            "docs/a.md"
        ));
        assert!(!names_own_file(
            &anchor("corpus-export", &["docs/a.md"]),
            "docs/a.md"
        ));
    }

    /// `excluded_by` is a note about the file and never about the edge, so an
    /// own-file anchor that carries one is still the own file.
    #[test]
    fn an_own_file_anchor_that_carries_excluded_by_is_its_own_file() {
        assert!(names_own_file(
            &excluded("source-tree", &["docs/a.md"], Some("notes/**")),
            "docs/a.md"
        ));
    }
}
