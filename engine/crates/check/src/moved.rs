// SPDX-License-Identifier: Apache-2.0
//! Where a claimed document moved, as the identifier claim store proves it.
//!
//! # The one piece of evidence, and the two it refuses
//!
//! A document moved from P to Q when the store says so and the tree agrees.
//! [`crate::claim`]'s store names, for each identifier a document minted, the
//! path that document stood at. Nothing else in a repository records that. Git
//! rename detection is a similarity score, and two files that share a name are
//! not one file: a dead link to a deleted `x/README.md` would go to whichever
//! README is left. [HW-DR-0172](../../../../docs/decisions/0172-a-pair-of-adoption-debt-follows-a-moved-document-by-an-explicit-move-and-the-report-names-the-move.md)
//! refused both for the same reasons, and this module is the mechanism its
//! reopen condition names.
//!
//! # The five conditions
//!
//! `moved(P) = Q` holds only where all of these hold:
//!
//! 1. A claim for identifier N names P, and the index holds no file at P.
//! 2. Exactly one typed document whose kind mints under the claim's scheme
//!    holds N, and it stands at Q. Two holders are `identifier.claimed_twice`,
//!    and they give nothing here.
//! 3. No other claim names P.
//! 4. P and Q have the same file name and differ only in the directory. This
//!    is the folder move the owner ruled on (#2383). A slug rename and a
//!    number reused by hand on another file look alike in the tree, so
//!    neither is a move.
//! 5. The file name identifies the document. No shelf that holds Q ends in a
//!    literal file name, as `docs/modules/*/README.md` does, and no other
//!    document of the scheme has that file name.
//!
//! The index is the whole of what condition 1 reads, and not the disk. A
//! rule's key covers the census and the store, and a file the census did not
//! walk would move a verdict that no key records.
//!
//! [`crate::claim::Stale`] reads [`Moves::moved`] to re-point a claim, and
//! [`crate::link_path`] reads it and [`Moves::moved_from`] to rewrite a link.
//! One reader, so a claim and a link can not disagree about a move.

use crate::claim::{path_of, Claims};
use headwater_census::shelves::Shelf;
use headwater_graph::index::Index;
use std::collections::{BTreeMap, HashMap};

/// Every move the store proves, both ways.
#[derive(Clone, Debug, Default)]
pub struct Moves {
    /// From the path a claim names to the path its holder stands at.
    forward: BTreeMap<String, Move>,
    /// From the path a holder stands at to the path its claim names.
    back: BTreeMap<String, String>,
}

/// One proven move.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Move {
    /// Where the document stands now.
    pub to: String,
    /// The claim file that proves the move, relative to the repository root.
    pub claim: String,
}

impl Moves {
    /// Every move the store proves over this index.
    ///
    /// `schemes` pairs each kind with the scheme it mints under, and `shelves`
    /// are the taxonomy's, for condition 5.
    pub fn over(
        claims: &Claims,
        index: &Index,
        schemes: &[(String, String)],
        shelves: &[Shelf],
    ) -> Moves {
        let mints_under = |kind: &str, scheme: &str| {
            schemes
                .iter()
                .any(|(named, minted)| named == kind && minted == scheme)
        };
        let standing: HashMap<&str, ()> = index
            .paths
            .iter()
            .map(|entry| (entry.path.as_str(), ()))
            .collect();
        let mut named: HashMap<&str, usize> = HashMap::new();
        for claim in claims.entries() {
            *named.entry(claim.claimant.as_str()).or_default() += 1;
        }
        let mut moves = Moves::default();
        for claim in claims.entries() {
            let from = claim.claimant.as_str();
            // Condition 1, and condition 3.
            if claim.special
                || from.is_empty()
                || standing.contains_key(from)
                || named.get(from).copied() != Some(1)
            {
                continue;
            }
            // Condition 2.
            let mut holders = index.paths.iter().filter(|entry| {
                entry.id.as_deref() == Some(claim.id.as_str())
                    && entry
                        .kind
                        .as_deref()
                        .is_some_and(|kind| mints_under(kind, &claim.scheme))
            });
            let (Some(holder), None) = (holders.next(), holders.next()) else {
                continue;
            };
            let to = holder.path.as_str();
            // Condition 4.
            let (from_directory, from_name) = split(from);
            let (to_directory, to_name) = split(to);
            if from_name != to_name || from_directory == to_directory {
                continue;
            }
            // Condition 5.
            let kind = holder.kind.as_deref().unwrap_or_default();
            let fixed_name = shelves.iter().any(|shelf| {
                shelf.carries(kind) && shelf.pattern.matches(to) && ends_in_a_name(shelf)
            });
            let namesakes = index
                .paths
                .iter()
                .filter(|entry| {
                    split(&entry.path).1 == to_name
                        && entry
                            .kind
                            .as_deref()
                            .is_some_and(|kind| mints_under(kind, &claim.scheme))
                })
                .count();
            if fixed_name || namesakes != 1 {
                continue;
            }
            moves.forward.insert(
                from.to_string(),
                Move {
                    to: to.to_string(),
                    claim: path_of(&claim.scheme, &claim.id),
                },
            );
            moves.back.insert(to.to_string(), from.to_string());
        }
        moves
    }

    /// Where the document that stood at `path` stands now, and the claim that
    /// proves it.
    pub fn moved(&self, path: &str) -> Option<&Move> {
        self.forward.get(path)
    }

    /// Where the document that stands at `path` stood before it moved.
    pub fn moved_from(&self, path: &str) -> Option<&str> {
        self.back.get(path).map(String::as_str)
    }

    pub fn is_empty(&self) -> bool {
        self.forward.is_empty()
    }
}

/// A repository path as its directory and its file name.
fn split(path: &str) -> (&str, &str) {
    path.rsplit_once('/').unwrap_or(("", path))
}

/// Whether the last segment of a shelf's path is a literal file name, so that
/// every document on it carries the same name and the name proves nothing.
fn ends_in_a_name(shelf: &Shelf) -> bool {
    let last = shelf
        .pattern
        .source()
        .rsplit('/')
        .find(|segment| !segment.is_empty())
        .unwrap_or_default();
    !last.contains(['*', '?', '{'])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::claim::Claim;
    use headwater_census::shelves::{Shelf, ShelfBody};
    use headwater_graph::index::PathEntry;
    use headwater_meta::pattern::Pattern;

    fn entry(path: &str, id: &str, kind: &str) -> PathEntry {
        PathEntry {
            path: path.to_string(),
            class: "typed",
            id: Some(id.to_string()),
            kind: Some(kind.to_string()),
            counts: true,
        }
    }

    fn claim(id: &str, claimant: &str) -> Claim {
        Claim {
            scheme: "decision_id".to_string(),
            id: id.to_string(),
            claimant: claimant.to_string(),
            special: false,
        }
    }

    fn shelf(path: &str) -> Shelf {
        Shelf {
            name: "decisions".to_string(),
            title: None,
            pattern: Pattern::shelf(path),
            layout: None,
            overridable: Vec::new(),
            comment: None,
            body: ShelfBody::Homogeneous {
                kind: "decision".to_string(),
            },
            span: headwater_yaml::Span::default(),
        }
    }

    fn schemes() -> Vec<(String, String)> {
        vec![("decision".to_string(), "decision_id".to_string())]
    }

    fn moves(claims: Vec<Claim>, paths: Vec<PathEntry>, shelves: &[Shelf]) -> Moves {
        let index = Index {
            paths,
            ..Index::default()
        };
        Moves::over(&Claims::of(claims), &index, &schemes(), shelves)
    }

    /// The five conditions, each broken once, against the one case that holds
    /// them all.
    #[test]
    fn a_move_is_proven_only_where_all_five_conditions_hold() {
        let shelves = [shelf("docs/**")];
        let held = moves(
            vec![claim("DR-1", "docs/a/0001-one.md")],
            vec![entry("docs/a/b/0001-one.md", "DR-1", "decision")],
            &shelves,
        );
        assert_eq!(
            held.moved("docs/a/0001-one.md"),
            Some(&Move {
                to: "docs/a/b/0001-one.md".to_string(),
                claim: ".headwater/ids/decision_id/DR-1".to_string(),
            })
        );
        assert_eq!(
            held.moved_from("docs/a/b/0001-one.md"),
            Some("docs/a/0001-one.md")
        );

        // 1. Something stands at the claimed path.
        let standing = moves(
            vec![claim("DR-1", "docs/a/0001-one.md")],
            vec![
                entry("docs/a/b/0001-one.md", "DR-1", "decision"),
                PathEntry {
                    path: "docs/a/0001-one.md".to_string(),
                    class: "untyped",
                    id: None,
                    kind: None,
                    counts: false,
                },
            ],
            &shelves,
        );
        assert!(standing.is_empty(), "a file stands at P");
        // 2. Two holders, or a holder of another scheme.
        let two = moves(
            vec![claim("DR-1", "docs/a/0001-one.md")],
            vec![
                entry("docs/a/b/0001-one.md", "DR-1", "decision"),
                entry("docs/a/c/0001-other.md", "DR-1", "decision"),
            ],
            &shelves,
        );
        assert!(two.is_empty(), "two documents hold the identifier");
        let foreign = moves(
            vec![claim("DR-1", "docs/a/0001-one.md")],
            vec![entry("docs/a/b/0001-one.md", "DR-1", "guide")],
            &shelves,
        );
        assert!(foreign.is_empty(), "the holder mints under another scheme");
        // A document of a kind that mints under another scheme is not a
        // second holder, however its identifier reads.
        let other_scheme = moves(
            vec![claim("DR-1", "docs/a/0001-one.md")],
            vec![
                entry("docs/a/b/0001-one.md", "DR-1", "decision"),
                entry("docs/g/a-guide.md", "DR-1", "guide"),
            ],
            &shelves,
        );
        assert_eq!(
            other_scheme
                .moved("docs/a/0001-one.md")
                .map(|m| m.to.as_str()),
            Some("docs/a/b/0001-one.md"),
            "a holder under another scheme does not count"
        );
        // 3. Two claims name P.
        let twice = moves(
            vec![
                claim("DR-1", "docs/a/0001-one.md"),
                claim("DR-2", "docs/a/0001-one.md"),
            ],
            vec![entry("docs/a/b/0001-one.md", "DR-1", "decision")],
            &shelves,
        );
        assert!(twice.is_empty(), "another claim names P");
        // 4. A slug rename keeps the directory and changes the name.
        let renamed = moves(
            vec![claim("DR-1", "docs/a/0001-one.md")],
            vec![entry("docs/a/0001-first.md", "DR-1", "decision")],
            &shelves,
        );
        assert!(renamed.is_empty(), "a slug rename is not a folder move");
        let both = moves(
            vec![claim("DR-1", "docs/a/0001-one.md")],
            vec![entry("docs/a/b/0001-first.md", "DR-1", "decision")],
            &shelves,
        );
        assert!(
            both.is_empty(),
            "a move that also renames is not a folder move"
        );
        // 5. A shelf whose last segment is a literal name, and a namesake.
        let fixed = moves(
            vec![claim("DR-1", "docs/a/README.md")],
            vec![entry("docs/b/README.md", "DR-1", "decision")],
            &[shelf("docs/*/README.md")],
        );
        assert!(fixed.is_empty(), "the shelf names every file alike");
        let namesake = moves(
            vec![claim("DR-1", "docs/a/notes.md")],
            vec![
                entry("docs/b/notes.md", "DR-1", "decision"),
                entry("docs/c/notes.md", "DR-2", "decision"),
            ],
            &shelves,
        );
        assert!(
            namesake.is_empty(),
            "another document of the scheme has the name"
        );
    }
}
