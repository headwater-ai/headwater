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
//! # The generated index of a shelf
//!
//! A generated file mints nothing, so no claim names it, and a link to the
//! index of a moved shelf had no evidence (#2526). The claims of the records
//! beside it are that evidence, taken together. The lock holds only the path
//! a shelf has now, so the path it had is read off the claims: `D/<suffix>`
//! moved to `R/<suffix>`, where R is the literal root of the shelf's pattern.
//! `D/<name>` moved to `R/<name>` only where all of these hold:
//!
//! 1. At least one claimed document that stands on a shelf rooted at R has a
//!    proven move.
//! 2. Every claimed document that stands there has one, and all of them give
//!    one D. A record that did not move, or a second D, proves nothing.
//! 3. D is not R, and D is neither the repository root nor the root of a
//!    shelf the taxonomy still declares. No claimed record left D for any
//!    other place, whether or not its move is proven. Such a D was split, and
//!    a split proves nothing. A record that still stands under D did not
//!    leave it. A record that stands at neither path left it, whether a shelf
//!    holds the place it went to, no shelf does, or it was deleted.
//! 4. `R/<name>` is generated. A README somebody wrote is not proven, because
//!    a shared name is not evidence.
//! 5. Nothing stands at `D/<name>`, and no claim names it.
//!
//! The move rests on every claim of condition 2, so [`Move::claims`] names
//! them all, and `check --fix` holds all of them while a link that rests on
//! the move is dead. A document that takes a claim and has none yet is named
//! there too. Its claim, once made at the new path, would read as a record
//! that did not move, and condition 2 would never hold again.
//!
//! The index is the whole of what condition 1 reads, and not the disk. A
//! rule's key covers the census and the store, and a file the census did not
//! walk would move a verdict that no key records.
//!
//! [`crate::claim::Stale`] reads [`Moves::moved`] to re-point a claim, and
//! [`crate::link_path`] reads [`Moves::led`] and [`Moves::moved_from`] to
//! rewrite a link. One reader, so a claim and a link can not disagree about a move.

use crate::claim::{path_of, Claims};
use headwater_census::shelves::Shelf;
use headwater_graph::index::Index;
use headwater_meta::pattern::Pattern;
use std::collections::{BTreeMap, HashMap};

/// Every move the store proves, both ways.
#[derive(Clone, Debug, Default)]
pub struct Moves {
    /// From the path a claim names to the path its holder stands at.
    forward: BTreeMap<String, Move>,
    /// From the path a holder stands at to the path its claim names.
    back: BTreeMap<String, String>,
    /// From the path a shelf's generated file stood at to the path it stands
    /// at. Apart from `forward`, because no claim follows such a move.
    generated: BTreeMap<String, Move>,
}

/// One proven move.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Move {
    /// Where the document stands now.
    pub to: String,
    /// The claim files the move rests on, relative to the repository root:
    /// one for a claimed document, and every one of the shelf for its
    /// generated index.
    pub claims: Vec<String>,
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
            let fixed_name = shelves
                .iter()
                .any(|shelf| shelf.carries(kind) && shelf.path.on(to).is_some_and(ends_in_a_name));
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
                    claims: vec![path_of(&claim.scheme, &claim.id)],
                },
            );
            moves.back.insert(to.to_string(), from.to_string());
        }
        let generated = moves.generated_files(claims, index, schemes, shelves);
        moves.generated = generated;
        moves
    }

    /// Every move of a shelf's generated file that the claimed documents
    /// beside it prove. See the module comment for the five conditions.
    fn generated_files(
        &self,
        claims: &Claims,
        index: &Index,
        schemes: &[(String, String)],
        shelves: &[Shelf],
    ) -> BTreeMap<String, Move> {
        // The shelves by their root, so that two shelves over one directory
        // are one body of evidence. A pattern with no literal root says
        // nothing about where the shelf stands. A shelf with a path under each
        // corpus root stands in a directory of its own under each, and the
        // claims of one directory say nothing about another (HW-DR-0207).
        let mut roots: BTreeMap<String, Vec<Standing<'_>>> = BTreeMap::new();
        for shelf in shelves {
            for member in shelf.path.members() {
                let root = member.literal_prefix();
                if !root.is_empty() {
                    roots.entry(root).or_default().push((shelf, member));
                }
            }
        }
        // Each root the claims give an old root for: (old, new, claims).
        let proven: Vec<(&str, &str, Vec<String>)> = roots
            .iter()
            .filter_map(|(root, shelves)| {
                let (old, rests) = self.old_root(root, shelves, claims, index, schemes)?;
                Some((old, root.as_str(), rests))
            })
            .collect();
        let mut out = BTreeMap::new();
        for (old, new, rests) in &proven {
            // Condition 3. `new` is a root of `roots`, so this also refuses a
            // shelf that did not move.
            if roots.contains_key(*old) || went_elsewhere(old, new, claims, index, schemes) {
                continue;
            }
            for entry in &index.paths {
                let (directory, name) = split(&entry.path);
                // Condition 4.
                if directory != *new || entry.class != "generated" {
                    continue;
                }
                let from = format!("{old}/{name}");
                // Condition 5.
                if index.by_path(&from).is_some()
                    || claims.entries().iter().any(|claim| claim.claimant == from)
                {
                    continue;
                }
                out.insert(
                    from,
                    Move {
                        to: entry.path.clone(),
                        claims: rests.clone(),
                    },
                );
            }
        }
        out
    }

    /// The one directory every claimed document on `shelves` moved from, with
    /// `root` as the directory it moved to, and the claims that say so.
    /// Conditions 1 and 2.
    fn old_root(
        &self,
        root: &str,
        shelves: &[Standing<'_>],
        claims: &Claims,
        index: &Index,
        schemes: &[(String, String)],
    ) -> Option<(&str, Vec<String>)> {
        let mut old: Option<&str> = None;
        let mut rests = Vec::new();
        for entry in &index.paths {
            let (Some(id), Some(kind)) = (entry.id.as_deref(), entry.kind.as_deref()) else {
                continue;
            };
            let stands = shelves
                .iter()
                .any(|(shelf, member)| shelf.carries(kind) && member.matches(&entry.path));
            let scheme = schemes.iter().find(|(named, _)| named == kind);
            let (true, Some((_, scheme))) = (stands, scheme) else {
                continue;
            };
            let claim = path_of(scheme, id);
            // No claim yet, so it says nothing about a move. It is held with
            // the others, for the reason the module comment gives.
            if claims.claimant(scheme, id).is_none() {
                rests.push(claim);
                continue;
            }
            let from = self.moved_from(&entry.path)?;
            // It opens with a `/`, so a record that stood at the repository
            // root gives no old root here.
            let suffix = entry.path.strip_prefix(root)?;
            let before = from.strip_suffix(suffix)?;
            if old.is_some_and(|known| known != before) {
                return None;
            }
            old = Some(before);
            rests.push(claim);
        }
        Some((old?, rests))
    }

    /// Where the claimed document that stood at `path` stands now, and the
    /// claim that proves it.
    pub fn moved(&self, path: &str) -> Option<&Move> {
        self.forward.get(path)
    }

    /// Where a link to `path` leads now: to the claimed document that stood
    /// there, or to the generated file of a shelf that did.
    pub fn led(&self, path: &str) -> Option<&Move> {
        self.moved(path).or_else(|| self.generated.get(path))
    }

    /// Where the document that stands at `path` stood before it moved.
    pub fn moved_from(&self, path: &str) -> Option<&str> {
        self.back.get(path).map(String::as_str)
    }

    pub fn is_empty(&self) -> bool {
        self.forward.is_empty()
    }
}

/// Whether a claimed document left the directory `old` for a path that is not
/// the same one under `new`. The claims are read and not the proven moves, so
/// a record that also changed its name counts.
///
/// The index gives a file on no shelf neither an identifier nor a kind, so a
/// record archived there has no holder to find. What is left is the claim, and
/// a file at neither of the two paths it could name. A deleted record reads the
/// same, and it refuses too.
fn went_elsewhere(
    old: &str,
    new: &str,
    claims: &Claims,
    index: &Index,
    schemes: &[(String, String)],
) -> bool {
    claims.entries().iter().any(|claim| {
        let Some(suffix) = claim
            .claimant
            .strip_prefix(old)
            .filter(|suffix| suffix.starts_with('/'))
        else {
            return false;
        };
        let taken = format!("{new}{suffix}");
        let gone = index.by_path(&claim.claimant).is_none() && index.by_path(&taken).is_none();
        gone || index.paths.iter().any(|entry| {
            entry.id.as_deref() == Some(claim.id.as_str())
                && schemes.iter().any(|(kind, scheme)| {
                    entry.kind.as_deref() == Some(kind) && *scheme == claim.scheme
                })
                && entry.path != claim.claimant
                && entry.path != taken
        })
    })
}

/// A repository path as its directory and its file name.
fn split(path: &str) -> (&str, &str) {
    path.rsplit_once('/').unwrap_or(("", path))
}

/// A shelf and the one member of its path that stands under a directory.
type Standing<'a> = (&'a Shelf, &'a Pattern);

/// Whether the last segment of a shelf's path is a literal file name, so that
/// every document on it carries the same name and the name proves nothing.
fn ends_in_a_name(member: &Pattern) -> bool {
    let last = member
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
    use headwater_census::shelves::{ShelfBody, ShelfPath};
    use headwater_graph::index::PathEntry;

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
            path: ShelfPath::one(path),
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
                claims: vec![".headwater/ids/decision_id/DR-1".to_string()],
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

    fn generated(path: &str) -> PathEntry {
        PathEntry {
            path: path.to_string(),
            class: "generated",
            id: None,
            kind: None,
            counts: false,
        }
    }

    /// A shelf that stands under two corpus roots has an index under each, and
    /// the claims under one root say nothing about the other (HW-DR-0207). One
    /// root moves with every record on it, the other stays, and the index that
    /// moved is led to.
    #[test]
    fn an_index_move_is_proven_for_each_root_of_a_shelf() {
        for path in [
            "[svc/a/decisions/**, docs/decisions/**]",
            "[docs/decisions/**, svc/a/decisions/**]",
        ] {
            let source = format!("kinds: {{decision: {{}}}}\nshelves:\n  decisions:\n    path: {path}\n    homogeneous: true\n    kind: decision\n");
            let loaded = headwater_yaml::load(&source).expect("it loads");
            let taxonomy = headwater_census::shelves::Taxonomy::read(
                loaded.value.as_map().expect("a mapping"),
            )
            .expect("it reads");
            let held = moves(
                vec![
                    claim("DR-1", "docs/a/decisions/0001-one.md"),
                    claim("DR-2", "docs/decisions/0002-two.md"),
                ],
                vec![
                    entry("svc/a/decisions/0001-one.md", "DR-1", "decision"),
                    entry("docs/decisions/0002-two.md", "DR-2", "decision"),
                    generated("svc/a/decisions/README.md"),
                    generated("docs/decisions/README.md"),
                ],
                &taxonomy.shelves,
            );
            assert_eq!(
                held.led("docs/a/decisions/README.md"),
                Some(&Move {
                    to: "svc/a/decisions/README.md".to_string(),
                    claims: vec![".headwater/ids/decision_id/DR-1".to_string()],
                })
            );
        }
    }

    /// The five conditions of an index move, each broken once, against the one
    /// case that holds them all.
    #[test]
    fn an_index_move_is_proven_only_where_all_five_conditions_hold() {
        let old = || {
            vec![
                claim("DR-1", "docs/decisions/0001-one.md"),
                claim("DR-2", "docs/decisions/sub/0002-two.md"),
            ]
        };
        let new = |more: Vec<PathEntry>| {
            let mut paths = vec![
                entry("docs/adr/0001-one.md", "DR-1", "decision"),
                entry("docs/adr/sub/0002-two.md", "DR-2", "decision"),
            ];
            paths.extend(more);
            paths
        };
        let index = || generated("docs/adr/README.md");
        let was = "docs/decisions/README.md";
        let adr = [shelf("docs/adr/**")];

        let held = moves(old(), new(vec![index()]), &adr);
        assert_eq!(
            held.led(was),
            Some(&Move {
                to: "docs/adr/README.md".to_string(),
                claims: vec![
                    ".headwater/ids/decision_id/DR-1".to_string(),
                    ".headwater/ids/decision_id/DR-2".to_string(),
                ],
            })
        );
        assert_eq!(held.moved(was), None, "no claim follows an index move");
        assert_eq!(
            held.led("docs/decisions/0001-one.md"),
            held.moved("docs/decisions/0001-one.md"),
            "a claimed document is still led to"
        );
        // A record with no claim says nothing, and its claim is held.
        let unclaimed = entry("docs/adr/0003-three.md", "DR-3", "decision");
        let waits = moves(old(), new(vec![index(), unclaimed.clone()]), &adr);
        assert_eq!(
            waits.led(was).map(|held| held.claims.len()),
            Some(3),
            "the claim it will take is held with the others"
        );

        let refused = |claims, paths, shelves: &[Shelf], why: &str| {
            assert_eq!(moves(claims, paths, shelves).led(was), None, "{why}");
        };
        // 1. No claimed document stands on the shelf.
        refused(vec![], vec![index(), unclaimed], &adr, "nothing moved");
        // 2. One claimed record did not move, one also changed its name, and
        // two came from two roots.
        let mut stayed = old();
        stayed.push(claim("DR-3", "docs/adr/0003-three.md"));
        let third = entry("docs/adr/0003-three.md", "DR-3", "decision");
        refused(
            stayed,
            new(vec![index(), third.clone()]),
            &adr,
            "a claimed record did not move",
        );
        let mut renamed = old();
        renamed.push(claim("DR-3", "docs/decisions/0003-drei.md"));
        refused(
            renamed,
            new(vec![index(), third.clone()]),
            &adr,
            "a claimed record has no proven move",
        );
        let mut two_roots = old();
        two_roots.push(claim("DR-3", "docs/rulings/0003-three.md"));
        let two_roots = moves(two_roots, new(vec![index(), third]), &adr);
        for root in ["docs/decisions", "docs/rulings"] {
            assert_eq!(two_roots.led(&format!("{root}/README.md")), None, "{root}");
        }
        // 2. A claimed record that did not move and stands on no shelf of the
        // root says nothing: one of the same kind elsewhere, and one of
        // another kind on a shelf inside the root.
        let mut elsewhere = old();
        elsewhere.push(claim("DR-3", "docs/rulings/0003-three.md"));
        elsewhere.push(Claim {
            scheme: "evaluation_id".to_string(),
            ..claim("EV-1", "docs/adr/evals/one.md")
        });
        let mut evaluations = shelf("docs/adr/evals/**");
        evaluations.body = ShelfBody::Homogeneous {
            kind: "evaluation".to_string(),
        };
        let mut two_kinds = schemes();
        two_kinds.push(("evaluation".to_string(), "evaluation_id".to_string()));
        let apart = Moves::over(
            &Claims::of(elsewhere),
            &Index {
                paths: new(vec![
                    index(),
                    entry("docs/rulings/0003-three.md", "DR-3", "decision"),
                    entry("docs/adr/evals/one.md", "EV-1", "evaluation"),
                ]),
                ..Index::default()
            },
            &two_kinds,
            &[shelf("docs/adr/**"), shelf("docs/rulings/**"), evaluations],
        );
        assert_eq!(
            apart.led(was).map(|moved| moved.claims.len()),
            Some(2),
            "a record of another shelf is no evidence"
        );
        // 2. Two shelves over one directory are one body of evidence, so a
        // record of the second that did not move ends the proof of the first.
        // Both orders, because neither shelf stands for the other.
        let mut beside = shelf("docs/adr/*.txt.md");
        beside.body = ShelfBody::Homogeneous {
            kind: "evaluation".to_string(),
        };
        for shelves in [
            [shelf("docs/adr/**"), beside.clone()],
            [beside, shelf("docs/adr/**")],
        ] {
            let mut stayed = old();
            stayed.push(Claim {
                scheme: "evaluation_id".to_string(),
                ..claim("EV-1", "docs/adr/one.txt.md")
            });
            let shared = Moves::over(
                &Claims::of(stayed),
                &Index {
                    paths: new(vec![
                        index(),
                        entry("docs/adr/one.txt.md", "EV-1", "evaluation"),
                    ]),
                    ..Index::default()
                },
                &two_kinds,
                &shelves,
            );
            assert_eq!(shared.led(was), None, "a shelf over the same root stayed");
        }
        // 3. A move inside a shelf that did not move.
        let inside = moves(
            vec![claim("DR-1", "docs/decisions/0001-one.md")],
            vec![
                entry("docs/decisions/old/0001-one.md", "DR-1", "decision"),
                generated("docs/decisions/old/README.md"),
            ],
            &[shelf("docs/decisions/**")],
        );
        assert_eq!(inside.led(was), None, "a move into a subfolder");
        // 3. The old root is still a shelf, so records left it and it stands.
        refused(
            old(),
            new(vec![index()]),
            &[shelf("docs/adr/**"), shelf("docs/decisions/**")],
            "the old root is still a shelf",
        );
        // 3. The records of one root now stand under two.
        refused(
            old(),
            vec![
                entry("docs/adr/0001-one.md", "DR-1", "decision"),
                entry("docs/rulings/sub/0002-two.md", "DR-2", "decision"),
                index(),
            ],
            &[shelf("docs/adr/**"), shelf("docs/rulings/**")],
            "a shelf that split in two",
        );
        // 3. A split whose second shelf already held a record of its own, so
        // the claims give that shelf no old root. The record that went there
        // kept its name in one case and changed it in the other.
        for third in ["docs/archive/0003-three.md", "docs/archive/0003-drei.md"] {
            let mut split = old();
            split.push(claim("DR-3", "docs/decisions/0003-three.md"));
            split.push(claim("DR-4", "docs/archive/0004-four.md"));
            refused(
                split,
                new(vec![
                    index(),
                    entry(third, "DR-3", "decision"),
                    entry("docs/archive/0004-four.md", "DR-4", "decision"),
                ]),
                &[shelf("docs/adr/**"), shelf("docs/archive/**")],
                third,
            );
        }
        // 3. A record that no document of its kind holds now, and that stands
        // neither at its old path nor at the same path under the new root. It
        // went to a folder on no shelf, to a shelf of another kind under a new
        // name, or it was deleted. The tree does not tell these apart in each
        // case, so each refuses.
        let untyped = |path: &str| PathEntry {
            class: "untyped",
            ..generated(path)
        };
        for third in [
            Some(untyped("docs/archive/0003-three.md")),
            Some(untyped("docs/archive/0003-drei.md")),
            Some(entry("docs/guides/three.md", "DR-3", "guide")),
            None,
        ] {
            let mut split = old();
            split.push(claim("DR-3", "docs/decisions/0003-three.md"));
            let why = format!("{third:?}");
            let mut more = vec![index()];
            more.extend(third);
            refused(split, new(more), &adr, &why);
        }
        // 3. The record went elsewhere, and another file took its old path.
        let mut replaced = old();
        replaced.push(claim("DR-3", "docs/decisions/0003-three.md"));
        refused(
            replaced,
            new(vec![
                index(),
                untyped("docs/decisions/0003-three.md"),
                entry("docs/archive/0003-three.md", "DR-3", "decision"),
            ]),
            &adr,
            "another file took the old path",
        );
        // A file that lost its identifier stands where it stood, or where the
        // shelf took it. It did not go to another place.
        for third in ["docs/decisions/0003-three.md", "docs/adr/0003-three.md"] {
            let mut bare = old();
            bare.push(claim("DR-3", "docs/decisions/0003-three.md"));
            let bare = moves(bare, new(vec![index(), untyped(third)]), &adr);
            assert_eq!(
                bare.led(was).map(|moved| moved.claims.len()),
                Some(2),
                "{third}"
            );
        }
        // A record left behind in the old directory did not go elsewhere, and
        // neither did one of a directory whose name only opens alike.
        let mut left = old();
        left.push(claim("DR-3", "docs/decisions/0003-three.md"));
        left.push(claim("DR-4", "docs/decisions-old/0004-four.md"));
        let left = moves(
            left,
            new(vec![
                index(),
                entry("docs/decisions/0003-three.md", "DR-3", "decision"),
                entry("docs/archive/0004-four.md", "DR-4", "decision"),
            ]),
            &[shelf("docs/adr/**"), shelf("docs/archive/**")],
        );
        assert_eq!(left.led(was).map(|moved| moved.claims.len()), Some(2));
        // 3. The records stood at the repository root.
        let at_the_root = moves(
            vec![claim("DR-1", "0001-one.md")],
            vec![entry("docs/adr/0001-one.md", "DR-1", "decision"), index()],
            &adr,
        );
        assert_eq!(at_the_root.led("README.md"), None);
        assert_eq!(at_the_root.led("/README.md"), None);
        // 4. A README somebody wrote.
        let mut written = index();
        written.class = "untyped";
        refused(old(), new(vec![written]), &adr, "a README written by hand");
        // 4. A generated file below the root is not the shelf's own.
        refused(
            old(),
            new(vec![generated("docs/adr/sub/README.md")]),
            &adr,
            "a generated file in a subfolder",
        );
        // 5. Something stands at the old path, or a claim names it.
        refused(
            old(),
            new(vec![index(), generated(was)]),
            &adr,
            "a file stands at the old path",
        );
        let mut named = old();
        named.push(claim("DR-9", was));
        refused(
            named,
            new(vec![index()]),
            &adr,
            "a claim names the old path",
        );
        // A shelf whose pattern has no literal root, or names every file alike.
        for pattern in ["**", "docs/adr/README.md"] {
            refused(old(), new(vec![index()]), &[shelf(pattern)], pattern);
        }
    }
}
