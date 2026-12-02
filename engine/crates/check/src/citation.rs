// SPDX-License-Identifier: Apache-2.0
//! `relation.citation.undeclared`: a file inside a citation scope cites a
//! minted identifier, and the document of that identifier declares no edge
//! onto the file (#2023).
//!
//! [HW-DR-0122](../../../../docs/decisions/0122-comment-scan-reads-a-citation-in-the-comment-syntax-of-its-file-and-a-test-site-scope-says-where-to-look.md)
//! rules the reading. An anchor kind whose resolver is `comment-scan` may
//! declare `scope`, and the scope says where to look for a citation. The
//! graph build walks those patterns as the source tree, reads each file in
//! its comment syntax, and keeps each minted identifier a comment cites, on
//! [`headwater_graph::Graph::citations`]. This rule reports each of those
//! pairs that no edge from the cited document onto the file asserts.
//!
//! **The patch.** Where exactly one declared relation admits the document's
//! kind at `from` and the anchor kind at `to`, the finding carries the half
//! that writes the edge, and `headwater check --fix` writes it. Where two or
//! more admit the pair, which one is meant is the author's call, so the
//! finding names them all and carries no patch, as
//! [`crate::mention`] does. No relation name is compiled in.
//!
//! **Where it is silent.** For an identifier the claim store does not hold,
//! because the graph build keeps only minted ones. For a file outside every
//! citation scope, because the build reads no other file. For a pair an edge
//! already asserts. For a corpus whose anchor kind declares no `pattern`,
//! because no `comment-scan` resolver is registered there, and for a corpus
//! that declares no citation scope. Where no relation admits the pair, the
//! taxonomy offers nothing to write, and the rule is silent there too.
//!
//! **Uncached.** The verdict depends on the bytes of files outside the corpus,
//! which no read set holds, for the reason [`crate::scope_unmatched`] gives.
//! So the rule creates no instance and enters the findings list on every run,
//! and the graph build reads the citations on every run.

use crate::finding::{Finding, Severity};
use crate::scope::Scope;
use crate::shape::Shape;
use headwater_graph::declarations::Declarations;
use headwater_graph::{Graph, Target};

pub const RULE: &str = "relation.citation.undeclared";

/// The grain of [`RULE`]: a reading of the tree against the corpus, so it
/// creates no instance and accounts nothing against the census.
pub const SCOPE: Scope = Scope::taxonomy();

/// Which edition of [`findings`] reached a verdict.
///
/// Raise the rule version when a rule's behavior changes.
pub const VERSION: u32 = 1;

/// Empty: the rule has no instance to export a verdict on.
pub const EXPORTABLE_AS: crate::scope::ExportTargets = &[];

/// One warning on the cited document for each citation no edge asserts and
/// at least one declared relation admits.
pub fn findings(graph: &Graph, declarations: &Declarations, shape: &Shape) -> Vec<Finding> {
    graph
        .citations
        .iter()
        .filter_map(|citation| {
            let node = graph.index.node(&citation.identifier)?;
            if asserted(graph, &node.id, &citation.anchor_kind, &citation.path) {
                return None;
            }
            let kind = node.kind.as_deref()?;
            let relations: Vec<&str> = declarations
                .relations
                .iter()
                .filter(|relation| {
                    relation
                        .from
                        .iter()
                        .any(|allowed| shape.descends_from(kind, allowed))
                        && relation.to.iter().any(|to| *to == citation.anchor_kind)
                })
                .map(|relation| relation.name.as_str())
                .collect();
            finding(&node.path, &citation.identifier, &citation.path, &relations)
        })
        .collect()
}

/// Whether an edge from `id` onto `anchor_kind` already names `path`, as a
/// file its pattern matched or as the target the author wrote.
fn asserted(graph: &Graph, id: &str, anchor_kind: &str, path: &str) -> bool {
    graph
        .edges
        .iter()
        .filter(|edge| edge.source.id == id)
        .any(|edge| {
            let matched = match &edge.target {
                Target::Anchor {
                    anchor_kind: kind,
                    patterns,
                    ..
                } if kind == anchor_kind => patterns
                    .iter()
                    .any(|member| member.matched.iter().any(|entry| entry == path)),
                _ => false,
            };
            matched
                || edge.raw_targets.iter().any(|written| {
                    headwater_graph::anchors::normalize(written).is_ok_and(|named| named == path)
                })
        })
}

fn finding(document: &str, identifier: &str, file: &str, relations: &[&str]) -> Option<Finding> {
    let first = *relations.first()?;
    let offered = relations
        .iter()
        .map(|name| format!("`{name}`"))
        .collect::<Vec<_>>()
        .join(", ");
    let (message, remediation, patch) = match relations {
        [only] => (
            format!(
                "`{file}` cites `{identifier}` in a comment, and `{identifier}` declares no \
                 `{only}` edge onto it"
            ),
            format!(
                "add `{file}` under `{only}` in the `relations:` block of this document, which \
                 `headwater check --fix` writes; if the citation is wrong, correct the comment \
                 in `{file}`"
            ),
            Some(crate::Patch::Half {
                path: document.to_string(),
                relation: (*only).to_string(),
                id: file.to_string(),
                members: None,
                attributes: vec![],
            }),
        ),
        _ => (
            format!(
                "`{file}` cites `{identifier}` in a comment, and `{identifier}` declares no edge \
                 onto it; the taxonomy offers the relations {offered}"
            ),
            format!(
                "add `{file}` under the one of {offered} that this citation means, in the \
                 `relations:` block of this document, for example `{first}: [{file}]`; if the \
                 citation is wrong, correct the comment in `{file}`"
            ),
            // Which relation is meant is the author's call, as in `mention`.
            None,
        ),
    };
    Some(Finding {
        rule: RULE,
        severity: Severity::Warn,
        obligation: None,
        path: document.to_string(),
        line: 0,
        column: 0,
        message,
        remediation,
        patch,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_relation_carries_the_half_that_writes_the_edge() {
        let found = finding("docs/v.md", "X-VER-0001", "tests/a.rs", &["cited_in"])
            .expect("one relation admits the pair");
        assert_eq!(
            found.patch,
            Some(crate::Patch::Half {
                path: "docs/v.md".to_string(),
                relation: "cited_in".to_string(),
                id: "tests/a.rs".to_string(),
                members: None,
                attributes: vec![],
            })
        );
        assert_eq!(found.severity, Severity::Warn);
    }

    #[test]
    fn two_relations_carry_no_patch_and_name_both() {
        let found = finding("docs/v.md", "X-VER-0001", "tests/a.rs", &["a", "b"])
            .expect("two relations admit the pair");
        assert!(found.patch.is_none());
        assert!(found.message.contains("`a`, `b`"));
    }

    #[test]
    fn no_relation_is_silent() {
        assert!(finding("docs/v.md", "X-VER-0001", "tests/a.rs", &[]).is_none());
    }
}
