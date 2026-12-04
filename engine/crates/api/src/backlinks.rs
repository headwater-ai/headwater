// SPDX-License-Identifier: Apache-2.0
//! The reader of a sibling corpus's inbound edges, for display only
//! ([#2220](https://github.com/headwater-ai/headwater/issues/2220)).
//!
//! [HW-DR-0127](../../../../docs/decisions/0127-a-harvests-entry-reads-a-corpus-in-the-same-repository-live-and-every-corpus-in-a-repository-is-checked-for-an-identifier-clash.md)
//! lets a corpus A read a corpus B of the same repository through a live
//! `harvests` entry. The edge is A's: B's graph holds nothing of it, and B's
//! check reads nothing of A for it. So an author who changes a document of B
//! is told nothing about the document of A that points at it. This module is
//! what tells them, in `headwater explain`, and nothing else reads it.
//!
//! # What is read, and when
//!
//! [`inbound`] takes the corpora the search found and reads, for each one
//! that is not the asking corpus, its `.headwater/taxonomy.yml` alone. A
//! sibling is loaded as a [`crate::Session`] only where that declaration
//! holds a live entry whose `corpus` is the asking corpus. So a corpus that
//! nobody points at pays one small file for each sibling and loads none.
//!
//! A pinned entry gives no backlink. An `at` entry names a file and not a
//! corpus, and nothing says that the file is this corpus's export.
//!
//! # A sibling that does not read
//!
//! A declaration that does not read cannot be ruled out as a source, and a
//! session that does not load holds edges nobody can list. Each is an element
//! with the reason, and never a shorter list. No check result of the asking
//! corpus moves either way: a caller hands this the identifier of a document
//! it has already explained, and takes back a value for display.

use headwater_graph::declarations::Direction;
use headwater_graph::Target;
use headwater_query::{Sibling, SiblingEdge, SiblingEdges};
use std::path::{Path, PathBuf};

/// What every corpus beside `root` points at the document `id` with.
///
/// Empty where `root` is not one of the found corpora: it is in no git work
/// tree, or git ignores it, or the search skips it. Such a corpus has no
/// siblings, and nothing outside it is read.
pub fn siblings(root: &Path, id: Option<&str>) -> Vec<Sibling> {
    // A document with no identifier is no anchor of any sibling, so nothing
    // is searched and nothing is read.
    let Some(id) = id else {
        return Vec::new();
    };
    let Some((top, found)) = search(root) else {
        return Vec::new();
    };
    let Ok(here) = root.canonicalize() else {
        return Vec::new();
    };
    if !found.contains(&here) {
        return Vec::new();
    }
    inbound(&top, &here, &found, id)
}

/// The inbound edges of each corpus of `found` other than `here`, in the
/// order of the corpus paths.
///
/// `top`, `here` and every member of `found` are canonical paths.
pub fn inbound(top: &Path, here: &Path, found: &[PathBuf], id: &str) -> Vec<Sibling> {
    let mut siblings: Vec<Sibling> = found
        .iter()
        .filter(|corpus| corpus.as_path() != here)
        .filter_map(|corpus| {
            let edges = read(top, here, corpus, id)?;
            Some(Sibling {
                corpus: crate::live::from_top(top, corpus),
                edges,
            })
        })
        .collect();
    siblings.sort_by(|left, right| left.corpus.cmp(&right.corpus));
    siblings
}

/// One sibling: `None` where it reads and does not point at `here`, or holds
/// no edge to `id`.
fn read(top: &Path, here: &Path, corpus: &Path, id: &str) -> Option<SiblingEdges> {
    let under_top = |text: String| text.replace(&format!("{}/", top.display()), "");
    let entries = match headwater_import::harvest::entries(corpus) {
        Ok(entries) => entries.live,
        Err(why) => {
            return Some(SiblingEdges::Unread(format!(
                "its declaration does not read: {}",
                under_top(why)
            )))
        }
    };
    // The resolvers of the live entries that name this corpus. An edge of the
    // sibling points here only through one of them.
    let resolvers: Vec<&str> = entries
        .iter()
        .filter(|entry| headwater_import::contained(top, &entry.corpus))
        .filter(|entry| {
            let joined = top.join(&entry.corpus);
            joined.canonicalize().unwrap_or(joined) == here
        })
        .map(|entry| entry.resolver.as_str())
        .collect();
    if resolvers.is_empty() {
        return None;
    }
    // The load binds the sibling's edges from this corpus's lock and derives
    // no export, so it does not recurse (HW-DR-0127).
    let session = match crate::Session::open(corpus) {
        Ok(session) => session,
        Err(error) => {
            return Some(SiblingEdges::Unread(format!(
                "the corpus did not load: {}",
                under_top(error.to_string())
            )))
        }
    };
    let surface = session.surface();
    let mut edges: Vec<SiblingEdge> = session
        .graph
        .edges
        .iter()
        .filter(|edge| {
            matches!(
                &edge.target,
                Target::Anchor { resolver, normalized, .. }
                    if normalized == id && resolvers.contains(&resolver.as_str())
            )
        })
        .filter_map(|edge| {
            let document = surface.find(&edge.source.path)?;
            // The relation as the explained document stands to the far end:
            // the rule `headwater_query::Neighbour::relation` states for an
            // inbound edge (#1901), from the sibling's own declarations.
            let relation = match edge.direction {
                Direction::Inverse => edge.declared.clone(),
                Direction::AsDeclared => session
                    .relations
                    .named(&edge.declared)
                    .and_then(|named| named.relation.inverse.clone())
                    .unwrap_or_else(|| format!("{} of", edge.declared)),
            };
            Some(SiblingEdge {
                relation,
                pointer: surface.pointer(&document),
            })
        })
        .collect();
    edges.sort_by(|left, right| {
        (&left.pointer.path, &left.relation).cmp(&(&right.pointer.path, &right.relation))
    });
    edges.dedup();
    match edges.is_empty() {
        true => None,
        false => Some(SiblingEdges::Read(edges)),
    }
}

/// INTERIM (#2220, until slice 3 of #2219 lands `crate::corpora`): the git
/// top level and every corpus under it, a corpus being a directory that holds
/// a `.headwater/taxonomy.lock` git does not ignore. Slice 3 owns the search
/// and the skip list, and this function is replaced by a call to it before
/// this change merges, so that the repository holds one search.
fn search(root: &Path) -> Option<(PathBuf, Vec<PathBuf>)> {
    let top = headwater_vcs::toplevel(root).ok()?.canonicalize().ok()?;
    let output = std::process::Command::new("git")
        .arg("-C")
        .arg(&top)
        .args([
            "ls-files",
            "-z",
            "--cached",
            "--others",
            "--exclude-standard",
            "--",
            ".headwater/taxonomy.lock",
            "*/.headwater/taxonomy.lock",
        ])
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let found = String::from_utf8_lossy(&output.stdout)
        .split('\0')
        .filter(|path| !path.is_empty())
        .filter_map(|path| {
            let corpus = top.join(path).parent()?.parent()?.to_path_buf();
            corpus.canonicalize().ok()
        })
        .collect();
    Some((top, found))
}
