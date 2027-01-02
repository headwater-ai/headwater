// SPDX-License-Identifier: Apache-2.0
//! A Graph-origin check: the target of a declared edge resolves to something.
//!
//! # The gap this closes
//!
//! [The check layer](../../../../docs/spec/check-layer.md#two-phases-and-why-the-order-matters)
//! lists "a dangling edge" among the structural findings of phase A, beside an
//! unparseable file, an unclassifiable path and an ambiguous shelf match. The
//! graph detected one and printed it under its own heading, and it reached no
//! rule. So it carried no obligation and no severity, `--strict` exited 0 over
//! it, and a gate went green across a corpus whose edges pointed at nothing.
//!
//! The other three structural outcomes are each a census row, and a dangling
//! edge is the one member of the list with no row of its own, because a census
//! row is a file and an edge is not one. A row is not a finding by itself:
//! [`crate::coverage`] reads typed rows alone, so a file that did not classify
//! had the same hole until [`crate::discriminator`] reported the discriminator
//! stops of kind resolution (HW-OBL-0191).
//!
//! # The unit is the authored entry, not the Q4 pair
//!
//! [`crate::scope::EdgeUnit`] states the general rule and this is the check
//! that needed it. A pair is a source, a relation and a **target document**, so
//! a pair exists only where the target already resolved. An edge that resolves
//! to nothing has no far end, nothing at that end can have written a second
//! half, and grouping would drop exactly the edges this rule is about.
//!
//! So one instance covers one entry of one `relations:` block. Both halves of a
//! bound reciprocal pair are two instances here, which is right: they are two
//! strings written by two authors in two files, and each one is correct or
//! broken on its own.
//!
//! # Every declared relation, and what that buys
//!
//! The generation step reads the relation declarations and nothing else, so a
//! new relation in a taxonomy produces its instances with no code. Unlike
//! [`crate::endpoint`], this rule needs neither endpoint set: a relation that
//! names no `from` and no `to` still names a target, and a target that resolves
//! to nothing is a defect whatever the ends admit.
//!
//! The instance exists for a bound target as well as for an unbound one. A rule
//! whose instances are only its findings reports a count that reads as its own
//! denominator, and coverage would then say that a document with fifty resolved
//! edges was never checked for a dangling one.
//!
//! # What it is not
//!
//! It is not the endpoint rule. Whether the target *resolved* and whether the
//! two kinds are ones the relation *permits* are two questions, and the second
//! one can only be asked after the first is answered.
//!
//! It is also not every phase-A defect of a `relations:` block. A block that is
//! not a mapping, an unknown relation name, an unusable entry, an entry with no
//! `to`, a repeated triple and a source with no identifier are
//! `headwater_graph::edges::Problem`, and each one stops an edge from existing
//! at all. No edge means no instance, so no rule at this grain reaches them.
//! [`crate::declaration`] and [`crate::identity`] carry them at the grain that
//! survives, which is the document that wrote the block.
//!
//! # The scope
//!
//! [`EdgeCheck`] is the whole declaration. The view carries the halves that
//! declared the edge, and the read set is the declaring document. An unbound
//! target contributes no second document to read, because there is no document
//! at the other end to hash.

use crate::finding::{at, Finding, Severity};
use crate::instance::Outcome;
use crate::scope::{EdgeCheck, EdgeUnit, EdgeView};
use headwater_graph::declarations::Relation;
use headwater_graph::{Declarations, Target, Unbound};

pub const RULE: &str = "relation.target.unresolved";

/// A group with no half at all, which the instantiation never produces.
/// Recorded rather than panicked on, because a panic inside a check is a run
/// that reports nothing about the rest of the corpus.
const NO_HALF: &str = "the entry carries no declared half";

/// The check, generated from the relation declarations.
pub struct Targets<'a> {
    /// Every declared relation. A relation is here whether or not it states its
    /// endpoint kinds, because a target string resolves or does not resolve
    /// without reference to either end.
    declared: Vec<&'a Relation>,
}

impl<'a> Targets<'a> {
    pub fn over(declarations: &'a Declarations) -> Self {
        Targets {
            declared: declarations.relations.iter().collect(),
        }
    }
}

impl EdgeCheck for Targets<'_> {
    const RULE: &'static str = self::RULE;
    /// See [`crate::scope::EdgeCheck::VERSION`].
    /// 2: the path of a typed document with an identifier, under a relation
    /// that admits a document, binds to nothing (#1410).
    /// 3: so does a symlink onto that document, or a path through a symlinked
    /// directory that reaches it (#1417).
    ///
    /// 4: a target under a relation that admits several anchor kinds and no
    /// document, which every one of them refused, reports what each said
    /// where it reported the first alone (#2219).
    ///
    /// 5: a relation that names an `id` that no scheme covers and two typed
    /// documents hold reports both, where it bound to the first in path order
    /// ([HW-DR-0166](../../../../docs/decisions/0166-an-id-value-is-a-claimed-identifier-only-where-a-scheme-covers-it.md)).
    ///
    /// 6: a `code_path` pattern that opens with `**/` binds over the files git
    /// tracks, where it was refused as a pattern that opens with a wildcard
    /// (#2461, HW-DR-0074).
    ///
    /// 7: a `code_path` pattern that opens with `{root}` is read from the one
    /// corpus root and binds there, where it was read as a folder named
    /// `{root}` and matched nothing; a misplaced `{root}`, or one under several
    /// roots, is refused with the rule named (#2463, HW-DR-0074).
    ///
    /// 8: a `code_path` pattern that opens with `{root:<id>}` is read from the
    /// corpus root that has that identifier, and one that names no root is
    /// refused with the identifiers listed, where it was read as a folder of
    /// that name (#2842, HW-DR-0207).
    ///
    /// 9: the remedy for a blank target says that the entry is blank, where it
    /// offered to mint or to correct the empty text (#2849).
    ///
    /// 10: the refusal of a bare `**` or a bare `*` names `**/*`, the pattern
    /// that matches every file git tracks. The verdict is the same, and a
    /// verdict from the cache holds the earlier text (#2556).
    ///
    /// 11: the path of a document binds to nothing by that document's name
    /// where no anchor kind binds it, and a blank `id` is given first. It
    /// offered to mint the path (#2862).
    ///
    /// 12: a target that is a path is never offered to mint, where it names no
    /// document. The message names a document whose `id` is blank by its path,
    /// and two such documents get a finding each (#2910).
    ///
    /// 13: a target of a `governance` relation that opens with `{consumer}` is
    /// a pattern for the consumers of the corpus and binds where it matches
    /// nothing, where it was read as a folder of that name. Each other use of
    /// `{consumer}` is refused with the rule named (#2988, HW-DR-0210).
    ///
    /// Raise the rule version when a rule's behavior changes.
    const VERSION: u32 = 13;
    /// See the module comment: a pair cannot carry an edge that bound to
    /// nothing, and those are the edges this rule exists for.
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

        // Three of the four bound targets are a resolution that succeeded. The
        // fourth is `Withheld`, which an export filter produced deliberately,
        // and distribution and federation (docs/spec/distribution-and-federation.md) rules that it is never a defect and never counted as one.
        let Target::Unbound(unbound) = &edge.target else {
            return Outcome::Passed;
        };

        let (line, column) = at(Some(edge.span));
        Outcome::failed_with(Finding {
            rule: self::RULE,
            severity: Severity::Error,
            obligation: None,
            path: edge.source.path.clone(),
            line,
            column,
            message: format!(
                "`{}` declares `{}: {}`, and that target {unbound}",
                edge.source.name(),
                edge.name,
                edge.raw_target
            ),
            remediation: remediation(unbound, &edge.name, &edge.raw_target, &edge.raw_targets),
            // No fix, and the reason is the check layer's (docs/spec/check-layer.md) own bar rather than a
            // judgment about effort. A target that names nothing has no one
            // correct outcome: the repair is another identifier, a new
            // document, a kind on a document that has none, or the deletion of
            // the entry, and only the author knows which of the four was meant.
            patch: None,
        })
    }
}

/// What to do about it, which is a different sentence for each way a target can
/// bind to nothing. The variants send an author to three different files, and
/// one sentence for all five would send every author to the link.
///
/// A target whose every member is blank comes first, whatever variant it bound
/// to, because no document can hold the empty text and no resolver admits it.
/// `members` answers that and `raw` cannot: two blank members join to a comma.
fn remediation(unbound: &Unbound, name: &str, raw: &str, members: &[String]) -> String {
    if members.iter().all(|member| member.trim().is_empty()) {
        return format!(
            "the entry under `{name}` is blank, so write the identifier or the path that it means, or delete the entry"
        );
    }
    match unbound {
        Unbound::NoSuchTarget { path: true, .. } => format!(
            "write the identifier of a document that exists under `{name}`, because a relation names a document by its identifier and not by a path"
        ),
        Unbound::NoSuchTarget { .. } => format!(
            "write the identifier of a document that exists under `{name}`, or mint `{raw}` on the document this entry means"
        ),
        Unbound::NotTyped { path, by_path, .. } => {
            let kind = format!(
                "give {path} a kind, because both ends of a declared relation are kinds and only a typed document is a node"
            );
            match by_path.as_deref().map(str::trim) {
                None => kind,
                Some("") => format!(
                    "{kind}. Give it its `id` too, because that is blank. Then write that `id` in place of `{raw}` under `{name}`"
                ),
                Some(id) => format!("{kind}. Then write `{id}` in place of `{raw}` under `{name}`"),
            }
        }
        Unbound::NoResolver {
            anchor_kind,
            resolver,
        } => format!(
            "supply the resolver `{resolver}` that `{anchor_kind}` names, or declare an anchor kind whose resolver this run has"
        ),
        Unbound::AnchorUnresolved { anchor_kind, .. } => format!(
            "correct `{raw}` so that the resolver for `{anchor_kind}` admits it"
        ),
        Unbound::AmbiguousAnchor { anchor_kinds } => format!(
            "narrow the anchor kinds that claim `{raw}`, because {} both admit it and the target has two identities",
            anchor_kinds.join(" and ")
        ),
        Unbound::NoAnchorAdmits { anchor_kinds, .. } => format!(
            "correct `{raw}` so that the resolver for one of {} admits it",
            anchor_kinds
                .iter()
                .map(|kind| format!("`{kind}`"))
                .collect::<Vec<_>>()
                .join(" and ")
        ),
        Unbound::DocumentByPath { id, path } if id.trim().is_empty() => format!(
            "give {path} its `id`, and then write that in place of `{raw}` under `{name}`"
        ),
        Unbound::DocumentByPath { id, .. } => {
            format!("write `{id}` in place of `{raw}` under `{name}`")
        }
        Unbound::AmbiguousName { id, .. } => format!(
            "give one of these documents another `id`, or declare an identifier scheme for their kind, so that `{id}` names one document"
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every way a target can bind to nothing has a remedy of its own, and each
    /// one names the file that holds the repair.
    ///
    /// Two of the five have a fixture in `fixtures/check/`, because that tree
    /// declares no anchor kind and the other three need one. The table is
    /// asserted here instead, so that a new `Unbound` variant cannot reach a
    /// reader as somebody else's sentence.
    #[test]
    fn each_way_a_target_binds_to_nothing_sends_its_author_to_a_different_file() {
        let cases = [
            (
                Unbound::NoSuchTarget {
                    also_tried: Vec::new(),
                    path: false,
                },
                "mint `DR-FIX-0001`",
            ),
            (
                Unbound::NoSuchTarget {
                    also_tried: Vec::new(),
                    path: true,
                },
                "by its identifier and not by a path",
            ),
            (
                Unbound::NotTyped {
                    path: "docs/notes/loose.md".to_string(),
                    class: "untyped",
                    detail: "no front matter".to_string(),
                    by_path: None,
                },
                "give docs/notes/loose.md a kind",
            ),
            (
                Unbound::NotTyped {
                    path: "docs/notes/loose.md".to_string(),
                    class: "untyped",
                    detail: "no kind".to_string(),
                    by_path: Some("DR-FIX-0002".to_string()),
                },
                "a node. Then write `DR-FIX-0002` in place of `DR-FIX-0001`",
            ),
            (
                Unbound::NotTyped {
                    path: "docs/notes/loose.md".to_string(),
                    class: "untyped",
                    detail: "no kind".to_string(),
                    by_path: Some(" ".to_string()),
                },
                "a node. Give it its `id` too, because that is blank. Then write that `id` in place of `DR-FIX-0001`",
            ),
            (
                Unbound::NoResolver {
                    anchor_kind: "code_path".to_string(),
                    resolver: "source-tree".to_string(),
                },
                "supply the resolver `source-tree`",
            ),
            (
                Unbound::AnchorUnresolved {
                    anchor_kind: "code_path".to_string(),
                    why: "the path climbs above the repository".to_string(),
                },
                "correct `DR-FIX-0001`",
            ),
            (
                Unbound::AmbiguousAnchor {
                    anchor_kinds: vec!["code_path".to_string(), "work_item".to_string()],
                },
                "code_path and work_item",
            ),
            (
                Unbound::NoAnchorAdmits {
                    anchor_kinds: vec!["service_in_b".to_string(), "service_in_c".to_string()],
                    refusals: vec![
                        "`service_in_b`: no".to_string(),
                        "`service_in_c`: no".to_string(),
                    ],
                },
                "one of `service_in_b` and `service_in_c` admits it",
            ),
            (
                Unbound::DocumentByPath {
                    id: "DR-FIX-0002".to_string(),
                    path: "docs/decisions/0002-fix.md".to_string(),
                },
                "write `DR-FIX-0002` in place of `DR-FIX-0001`",
            ),
            (
                Unbound::DocumentByPath {
                    id: " ".to_string(),
                    path: "docs/decisions/0002-fix.md".to_string(),
                },
                "give docs/decisions/0002-fix.md its `id`, and then write that in place of `DR-FIX-0001`",
            ),
        ];

        let mut seen: Vec<String> = Vec::new();
        for (unbound, expected) in cases {
            let real = ["DR-FIX-0001".to_string()];
            let text = remediation(&unbound, "traces_to", "DR-FIX-0001", &real);
            assert!(text.contains(expected), "{text}");
            assert!(
                !seen.contains(&text),
                "two variants share one remedy: {text}"
            );
            seen.push(text);

            // A blank entry is one defect with one remedy, whatever it bound
            // to, and it holds no text to mint or to correct.
            for blank in [vec![""], vec!["  "], vec!["", "\t"]] {
                let raw = blank.join(", ");
                let members: Vec<String> = blank.iter().map(ToString::to_string).collect();
                assert_eq!(
                    remediation(&unbound, "traces_to", &raw, &members),
                    "the entry under `traces_to` is blank, so write the identifier or the path that it means, or delete the entry"
                );
            }
            // One real member is a target, so the entry keeps its own remedy.
            let mixed = ["".to_string(), "DR-FIX-0001".to_string()];
            let text = remediation(&unbound, "traces_to", ", DR-FIX-0001", &mixed);
            assert!(!text.starts_with("the entry under"), "{text}");
        }
    }
}
