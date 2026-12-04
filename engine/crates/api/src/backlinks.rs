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
//! [`siblings`] calls [`crate::corpora::search`], which is the one search of
//! a repository and the only reader of its skip list. So a corpus that the
//! repository skips is never read here, and this module never opens
//! `.headwater/corpora.yml`. For each found corpus that is not the asking
//! one, [`inbound`] reads its `.headwater/taxonomy.yml`. A sibling is loaded
//! as a [`crate::Session`] only where that declaration holds a live entry
//! whose `corpus` is the asking corpus. So a corpus that nobody points at
//! pays the search and one declaration for each sibling, and loads none.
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
use std::path::Path;

/// What every corpus beside `root` points at the document `id` with.
///
/// `taxonomy` is the resolved taxonomy of the corpus at `root`, which the
/// search takes so that it does not read that lock a second time.
///
/// Empty where the search does not list `root`: it is in no git work tree,
/// or git ignores it, or the repository skips it. Such a corpus has no
/// siblings, and nothing outside it is read.
pub fn siblings(root: &Path, taxonomy: &headwater_yaml::Mapping, id: Option<&str>) -> Vec<Sibling> {
    // A document with no identifier is no anchor of any sibling, so nothing
    // is searched and nothing is read.
    let Some(id) = id else {
        return Vec::new();
    };
    let Some(found) = crate::corpora::search(root, taxonomy) else {
        return Vec::new();
    };
    let Ok(here) = root.canonicalize() else {
        return Vec::new();
    };
    // The top level is the root less the path the search places it at.
    let mut top = here.clone();
    if found.here != "." {
        for _ in Path::new(&found.here).components() {
            top.pop();
        }
    }
    let beside: Vec<&str> = found
        .siblings()
        .map(|corpus| corpus.path.as_str())
        .collect();
    inbound(&top, &here, &beside, id)
}

/// The inbound edges of each corpus of `beside`, in the order of the corpus
/// paths.
///
/// `top` and `here` are canonical paths, and each member of `beside` is the
/// root of one other corpus as a path from `top`.
pub fn inbound(top: &Path, here: &Path, beside: &[&str], id: &str) -> Vec<Sibling> {
    let mut siblings: Vec<Sibling> = beside
        .iter()
        .filter_map(|path| {
            let corpus = match *path {
                "." => top.to_path_buf(),
                path => top.join(path),
            };
            let edges = read(top, here, &corpus, id)?;
            Some(Sibling {
                corpus: path.to_string(),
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
    let prefixes = top_prefixes(top);
    let under_top = |text: String| under(&text, &prefixes);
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

/// Each spelling of `top` that a message can name a path under, with the
/// separator that follows it.
///
/// A message of the file system writes a path the host's way, which on
/// Windows is `\\?\C:\x\` for a canonical path. A message of the resolver
/// writes it with [`headwater_resolve::spelling::slash`]. On Linux all of
/// them are `/x/`.
fn top_prefixes(top: &Path) -> Vec<String> {
    let host = format!("{}{}", top.display(), std::path::MAIN_SEPARATOR);
    let mut prefixes = vec![host.clone()];
    if let Some(drive) = host.strip_prefix(r"\\?\") {
        prefixes.push(drive.to_string());
    }
    prefixes.push(format!("{}/", headwater_resolve::spelling::slash(top)));
    prefixes
}

/// `text` with each path under one of `prefixes` named from the top level
/// and spelled with `/` on every platform (#2217, HW-OBL-0275).
///
/// The name runs from the end of the prefix to the first `:` or white space,
/// which no path under a canonical top level holds on Windows. In that run,
/// the separator the prefix ends with is written `/`. The rest of the text,
/// the parser's own message among it, stays as it is.
fn under(text: &str, prefixes: &[String]) -> String {
    let mut out = text.to_string();
    for prefix in prefixes {
        let Some(separator) = prefix.chars().last() else {
            continue;
        };
        let mut rest = out.as_str();
        let mut next = String::with_capacity(out.len());
        while let Some(at) = rest.find(prefix.as_str()) {
            next.push_str(&rest[..at]);
            let tail = &rest[at + prefix.len()..];
            let end = tail
                .find(|c: char| c == ':' || c.is_whitespace())
                .unwrap_or(tail.len());
            next.push_str(&tail[..end].replace(separator, "/"));
            rest = &tail[end..];
        }
        next.push_str(rest);
        out = next;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::under;

    /// #2220: on Windows the top level is a canonical `\\?\C:\…` path, and
    /// the notice names the declaration from the top level with `/`. The
    /// strings are built by hand, so Linux CI holds the Windows spelling.
    #[test]
    fn a_windows_path_under_the_top_level_is_named_from_it_with_a_slash() {
        let prefixes = vec![
            r"\\?\C:\Temp\tree\".to_string(),
            r"C:\Temp\tree\".to_string(),
            r"\\?\C:/Temp/tree/".to_string(),
        ];
        let text = r"\\?\C:\Temp\tree\services\a\.headwater\taxonomy.yml: 2:1: while parsing a flow sequence, expected ',' or ']'";
        assert_eq!(
            under(text, &prefixes),
            "services/a/.headwater/taxonomy.yml: 2:1: while parsing a flow sequence, expected ',' or ']'"
        );
        assert_eq!(
            under(r"C:\Temp\tree\services\a is not a mapping", &prefixes),
            "services/a is not a mapping"
        );
        assert_eq!(
            under(r"\\?\C:/Temp/tree/services/b: no", &prefixes),
            "services/b: no"
        );
    }

    /// On Linux the name loses the top level and is otherwise as it was.
    #[test]
    fn a_unix_path_under_the_top_level_loses_only_the_top_level() {
        let prefixes = vec!["/tmp/tree/".to_string(), "/tmp/tree/".to_string()];
        assert_eq!(
            under(
                "/tmp/tree/services/a/.headwater/taxonomy.yml: bad, at /tmp/tree/x",
                &prefixes
            ),
            "services/a/.headwater/taxonomy.yml: bad, at x"
        );
        assert_eq!(
            under("`harvests.b` is a list", &prefixes),
            "`harvests.b` is a list"
        );
    }
}
