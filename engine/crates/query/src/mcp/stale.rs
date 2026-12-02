// SPDX-License-Identifier: Apache-2.0
//! Whether the walk a server holds is still the tree on disk (#2195).
//!
//! A walk is a census and a graph read before the server answered anything,
//! and an edit made outside the protocol moves the tree under it. This module
//! records what each file looked like before a walk began, and compares that
//! record with the disk when a call asks.
//!
//! # Metadata, and not a clock or the bytes
//!
//! Each file is recorded as its modification time in nanoseconds, its size and,
//! on Unix, its inode. A path that is new or gone is an add or a delete,
//! whatever its time says, so a `mv` of an old file, a `git checkout` and a
//! `cp -p` are all seen. A changed triple is an edit. The record is taken
//! *before* the load starts, so an edit made while the load runs is seen too.
//!
//! The adjudication of #2195 measured the cost on this repository: a metadata
//! scan of `docs/` and `.headwater/` took 1.8 ms over 1,580 files, and a
//! SHA-256 of the same files took 42.7 ms, against a load of about 0.45 s. So a
//! call compares metadata, and a content digest is left to the census, which
//! `refresh` compares row by row.
//!
//! What metadata cannot see: a rewrite that keeps the time and the size, such
//! as `touch -r` or `rsync -t`, and two writes of one size inside one tick of a
//! coarse clock. Both are silent, as every edit was before this module, and a
//! refresh still reads them.
//!
//! # The read set
//!
//! The corpus root, with each declared exclusion skipped, and each path that
//! [`super::Watched::beside`] names. [`super::CACHE_DIR`] is never part of it,
//! because a terminal `headwater check` writes there and the walk read nothing
//! there. A code file that an anchor binds is not in the read set: an edit to
//! one raises no notice, because every engine edit would.

use super::Server;
use headwater_census::walk::Corpus;
use std::collections::BTreeMap;
use std::path::Path;

/// The metadata of one file, as the detector compares it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Seen {
    modified: u128,
    size: u64,
    inode: u64,
    /// A regular file, rather than a link or a special file. The `check` tool
    /// names regular files only, as the variant #1880 measured did.
    regular: bool,
}

fn seen(meta: &std::fs::Metadata) -> Seen {
    let modified = meta
        .modified()
        .ok()
        .and_then(|time| time.duration_since(std::time::UNIX_EPOCH).ok())
        .map_or(0, |since| since.as_nanos());
    #[cfg(unix)]
    let inode = std::os::unix::fs::MetadataExt::ino(meta);
    #[cfg(not(unix))]
    let inode = 0;
    Seen {
        modified,
        size: meta.len(),
        inode,
        regular: meta.is_file(),
    }
}

/// Directories no scan enters: version control, and build output that a
/// walk never reads.
const SKIPPED: [&str; 3] = [".git", "target", "node_modules"];

/// Every file under `root` as it was at one moment, by its path from the root.
#[derive(Clone, Debug, Default)]
pub(super) struct Stamp {
    files: BTreeMap<String, Seen>,
}

impl Stamp {
    /// Every file under `root`. A session takes this before each load begins.
    pub(super) fn take(root: &Path) -> Stamp {
        let mut files = BTreeMap::new();
        scan(root, "", &mut files);
        Stamp { files }
    }

    /// Add what the read set of `server` reaches through a link. The census
    /// follows a corpus root that is a symlink, and [`Stamp::take`] records the
    /// link and does not follow it.
    pub(super) fn cover(&mut self, server: &Server<'_>) {
        for from in ReadSet::of(server).roots() {
            let linked = std::fs::symlink_metadata(server.root.join(&from))
                .is_ok_and(|meta| meta.is_symlink());
            if linked && !from.is_empty() {
                scan(server.root, &from, &mut self.files);
            }
        }
    }

    /// Every file under `root` that is new or edited since this stamp, sorted.
    /// The `check` tool names these as changed since the walk.
    pub(super) fn since(&self, root: &Path) -> Vec<String> {
        let now = Stamp::take(root);
        let regular = |path: &str| now.files.get(path).is_some_and(|seen| seen.regular);
        let moved = diff(&self.files, &now.files, regular);
        let mut out = moved.changed;
        out.extend(moved.added);
        out.sort();
        out
    }
}

/// Every file under `root` joined with `from`, into `into`. The start is
/// followed where it is a link, and nothing under it is.
fn scan(root: &Path, from: &str, into: &mut BTreeMap<String, Seen>) {
    let start = match from.is_empty() {
        true => root.to_path_buf(),
        false => root.join(from),
    };
    let Ok(meta) = std::fs::metadata(&start) else {
        return;
    };
    if !meta.is_dir() {
        into.insert(from.to_string(), seen(&meta));
        return;
    }
    let mut stack = vec![(start, from.to_string())];
    while let Some((dir, prefix)) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let name = entry.file_name();
            let name = name.to_string_lossy();
            let path = match prefix.is_empty() {
                true => name.to_string(),
                false => format!("{prefix}/{name}"),
            };
            let Ok(kind) = entry.file_type() else {
                continue;
            };
            if kind.is_dir() {
                if !SKIPPED.contains(&name.as_ref()) {
                    stack.push((entry.path(), path));
                }
            } else if let Ok(meta) = entry.metadata() {
                into.insert(path, seen(&meta));
            }
        }
    }
}

/// What one walk read, as paths from the root.
struct ReadSet<'s> {
    /// The corpus roots, each one empty where it is the repository root
    /// (#2105).
    corpus_roots: Vec<String>,
    corpus: Corpus,
    beside: &'s [String],
}

impl<'s> ReadSet<'s> {
    fn of(server: &'s Server<'s>) -> ReadSet<'s> {
        let corpus_roots: Vec<String> = server
            .corpus_roots
            .iter()
            .map(|root| match root.trim_end_matches('/') {
                "." => String::new(),
                other => other.to_string(),
            })
            .collect();
        ReadSet {
            corpus: Corpus::declared(server.root, &corpus_roots, server.watched.exclusions),
            corpus_roots,
            beside: server.watched.beside,
        }
    }

    /// Where a scan of this set starts.
    fn roots(&self) -> Vec<String> {
        let mut out = self.corpus_roots.clone();
        out.extend(self.beside.iter().cloned());
        out
    }

    /// Whether the walk read the file at `path` as content.
    fn in_corpus(&self, path: &str) -> bool {
        let inside = self
            .corpus_roots
            .iter()
            .any(|root| root.is_empty() || under(path, root));
        let excluded = self
            .corpus
            .exclusions
            .iter()
            .any(|exclusion| exclusion.pattern.matches(path));
        inside && !excluded && !under(path, super::CACHE_DIR)
    }

    /// Whether the walk read the file at `path` beside the corpus root.
    fn is_beside(&self, path: &str) -> bool {
        let named = self.beside.iter().any(|at| path == at || under(path, at));
        named && !under(path, super::CACHE_DIR)
    }

    fn holds(&self, path: &str) -> bool {
        self.in_corpus(path) || self.is_beside(path)
    }
}

/// Whether `path` is strictly under the directory `at`.
fn under(path: &str, at: &str) -> bool {
    path.strip_prefix(at)
        .is_some_and(|rest| rest.starts_with('/'))
}

/// What moved in the read set of a walk since it was taken. Each list is
/// sorted, and all three are empty where the walk is still the tree.
#[derive(Debug, Default, PartialEq, Eq)]
pub(super) struct Stale {
    pub(super) changed: Vec<String>,
    pub(super) added: Vec<String>,
    pub(super) deleted: Vec<String>,
}

impl Stale {
    /// What moved in the read set of `server` since `stamp`.
    pub(super) fn of(server: &Server<'_>, stamp: &Stamp) -> Stale {
        let set = ReadSet::of(server);
        let mut now = BTreeMap::new();
        for from in set.roots() {
            scan(server.root, &from, &mut now);
        }
        diff(&stamp.files, &now, |path| set.holds(path))
    }

    pub(super) fn is_empty(&self) -> bool {
        self.changed.is_empty() && self.added.is_empty() && self.deleted.is_empty()
    }

    pub(super) fn count(&self) -> usize {
        self.changed.len() + self.added.len() + self.deleted.len()
    }
}

fn diff(
    then: &BTreeMap<String, Seen>,
    now: &BTreeMap<String, Seen>,
    keep: impl Fn(&str) -> bool,
) -> Stale {
    let mut stale = Stale::default();
    for (path, was) in then.iter().filter(|(path, _)| keep(path)) {
        match now.get(path) {
            None => stale.deleted.push(path.clone()),
            Some(is) if is != was => stale.changed.push(path.clone()),
            Some(_) => {}
        }
    }
    for path in now.keys().filter(|path| keep(path)) {
        if !then.contains_key(path) {
            stale.added.push(path.clone());
        }
    }
    stale
}

/// The identity of one walk: the census tree digest and the lock digest.
///
/// The tree alone is not enough. [`headwater_census::census::Census::tree_digest`]
/// covers census rows, and a file under `.headwater/` moves the read set and
/// not the tree, so an edit to the taxonomy would leave the tree where it was.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Identity {
    pub(super) tree: String,
    pub(super) lock: String,
}

/// What a session keeps about one walk: its identity, the class and digest of
/// each census row, and the stamp taken before it began.
#[derive(Clone, Debug, Default)]
pub(super) struct Record {
    pub(super) identity: Identity,
    rows: BTreeMap<String, (&'static str, Option<String>)>,
    pub(super) stamp: Stamp,
}

impl Record {
    pub(super) fn of(server: &Server<'_>, stamp: Stamp) -> Record {
        Record {
            identity: Identity {
                tree: server.census.tree_digest(),
                lock: server.declared.lock.to_string(),
            },
            rows: server
                .census
                .rows
                .iter()
                .map(|row| (row.path.clone(), (row.outcome.class(), row.digest.clone())))
                .collect(),
            stamp,
        }
    }
}

/// Each path that moved between two walks, sorted: a census row that arrived,
/// left, or changed class or bytes, and a file beside the corpus root that
/// arrived, left or changed. `server` is the view of the second walk.
pub(super) fn changed(before: &Record, after: &Record, server: &Server<'_>) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for (path, row) in &before.rows {
        if after.rows.get(path) != Some(row) {
            out.push(path.clone());
        }
    }
    for path in after.rows.keys() {
        if !before.rows.contains_key(path) {
            out.push(path.clone());
        }
    }
    let set = ReadSet::of(server);
    let beside = diff(&before.stamp.files, &after.stamp.files, |path| {
        set.is_beside(path)
    });
    out.extend(beside.changed);
    out.extend(beside.added);
    out.extend(beside.deleted);
    out.sort();
    out.dedup();
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The read set of `headwater mcp` over a repository whose corpus root is
    /// the repository root and whose `.headwater/` is read beside it.
    fn repository(beside: &[String]) -> ReadSet<'_> {
        ReadSet {
            corpus_roots: vec![String::new()],
            corpus: Corpus::declared(".", &[String::new()], &[]),
            beside,
        }
    }

    /// The cache is written by runs a server never makes, so a file there is
    /// neither content nor a file read beside the corpus. Each half is held on
    /// its own: the corpus root covers the cache, and so does `.headwater`.
    #[test]
    fn the_cache_is_in_no_read_set() {
        let beside = vec![".headwater".to_string()];
        let set = repository(&beside);
        let cached = ".headwater/cache/checks.json";
        assert!(!set.in_corpus(cached), "the corpus root covers the cache");
        assert!(!set.is_beside(cached), "`.headwater` covers the cache");
        assert!(!set.holds(cached));
        assert!(set.is_beside(".headwater/taxonomy.yml"));
        assert!(set.in_corpus("docs/a.md"));
    }

    /// A file under the second of two corpus roots is content of the walk, and
    /// a file between the roots is not (#2105).
    #[test]
    fn a_file_under_any_root_is_in_the_read_set() {
        let roots = vec!["docs".to_string(), "svc/b/docs".to_string()];
        let set = ReadSet {
            corpus_roots: roots.clone(),
            corpus: Corpus::declared(".", &roots, &[]),
            beside: &[],
        };
        assert!(set.in_corpus("docs/a.md"));
        assert!(set.in_corpus("svc/b/docs/b.md"));
        assert!(!set.in_corpus("svc/b/src/lib.rs"));
        assert_eq!(set.roots(), roots);
    }
}
