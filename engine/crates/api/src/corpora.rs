// SPDX-License-Identifier: Apache-2.0
//! The search for every corpus of one repository.
//!
//! [HW-DR-0127](../../../../docs/decisions/0127-a-harvests-entry-reads-a-corpus-in-the-same-repository-live-and-every-corpus-in-a-repository-is-checked-for-an-identifier-clash.md)
//! rules that the engine finds every corpus in a repository, whichever corpus
//! a verb runs in, and that the repository declares what the search skips in
//! one file at the git top level. [`search`] is that search, and it is the
//! only reader of that file. `headwater_check::corpora` compares what it
//! returns, and a reader that shows the corpora beside one calls it too.
//!
//! # What a corpus is, and what the search lists
//!
//! A corpus is a directory that holds `.headwater/taxonomy.lock`. The search
//! asks git for every lock and every `.headwater/taxonomy.yml` under the top
//! level of the work tree that holds the root: a file the index tracks, or
//! one that is untracked and not ignored. Untracked counts, so a corpus is
//! compared on the day it is created. Ignored does not count, because an
//! ignored directory can hold a whole copy of the repository: a build
//! directory or a second work tree. git does not descend into a nested
//! repository or a submodule, and each of those is another repository.
//!
//! A directory with a declaration and no lock is not compared. It is
//! returned in [`Found::lockless`], and the check reports it.
//!
//! # The repository file
//!
//! `.headwater/corpora.yml` at the git top level holds two keys, and both
//! are optional:
//!
//! ```text
//! skip:
//!   - engine/crates/cli/fixtures/
//! allow:
//!   - rule: corpus.identifier.clash
//!     between: [services/billing, services/legacy]
//!     until: 2027-06-30
//!     reason: accepted_deviation
//!     note: both keep ACME until the legacy corpus is retired
//! ```
//!
//! A `skip:` entry is a path from the top level, with `/` separators. It
//! excludes every corpus whose root is that path or under it. The comparison
//! is by path segment, so `services/a` does not exclude `services/ab`, and no
//! entry is a glob. A skipped corpus is never read. An `allow:` entry is the
//! exception for one pair of corpora, and
//! `headwater_check::suppression::repository` reads its fields.
//!
//! An absent file is an empty list. A file that does not read skips nothing
//! and allows nothing, and the check reports it by path: a key the file does
//! not have, an entry that is absolute, climbs with `..` or holds a glob
//! character, or a value of the wrong shape.
//!
//! # A corpus the search does not list
//!
//! [`search`] returns `None` where the root is in no git work tree, where
//! git ignores it, and where the skip list excludes it. Such a corpus has no
//! siblings: nothing is compared with it, and no other lock is read. So a
//! scratch corpus under an ignored build directory is not compared with the
//! corpora of the repository that holds the build directory.
//!
//! # The cost
//!
//! One `git rev-parse`, one `git ls-files`, the repository file, and the
//! lock of each other corpus that the skip list does not exclude. Over this
//! repository the listing takes 15 ms with untracked files and 2 ms without
//! (4,028 tracked files, 2026-12-04).

use headwater_check::corpora::{Allow, Corpus, File, Found, Lock, Scheme, FILE, REPOSITORY, SET};
use std::collections::BTreeSet;
use std::path::Path;

const LOCK: &str = ".headwater/taxonomy.lock";
const DECLARATION: &str = ".headwater/taxonomy.yml";

/// Every identifier scheme a resolved taxonomy declares, in the order the
/// lock writes them.
pub(crate) fn schemes(taxonomy: &headwater_yaml::Mapping) -> Vec<Scheme> {
    let Some(block) = taxonomy
        .get("identifier_schemes")
        .and_then(|node| node.value.as_map())
    else {
        return Vec::new();
    };
    block
        .iter()
        .filter_map(|entry| {
            let body = entry.value.value.as_map()?;
            let text = |key: &str| {
                body.get(key)
                    .and_then(|node| node.value.as_scalar())
                    .map(|scalar| scalar.text.clone())
                    .unwrap_or_default()
            };
            Some(Scheme {
                name: entry.key.value.clone(),
                pattern: text("pattern"),
                namespace: text("namespace"),
            })
        })
        .collect()
}

/// What git lists under one top level, before the skip list: the root of
/// each corpus and of each declaration with no lock, as paths from the top
/// level, and the digest a read set records for the set.
struct Listing {
    corpora: Vec<String>,
    lockless: Vec<String>,
    digest: String,
}

/// The directory that holds `.headwater/`, given a listed path that ends in
/// `name`, and `.` for the top level.
fn holder(listed: &str, name: &str) -> Option<String> {
    let before = listed.strip_suffix(name)?;
    match before {
        "" => Some(".".to_string()),
        other => other.strip_suffix('/').map(str::to_string),
    }
}

fn under(top: &Path, corpus: &str, file: &str) -> std::path::PathBuf {
    match corpus {
        "." => top.join(file),
        corpus => top.join(corpus).join(file),
    }
}

fn listing(top: &Path) -> Option<Listing> {
    let listed = headwater_vcs::listed(top, &[LOCK, DECLARATION])?;
    let roots: BTreeSet<String> = listed
        .iter()
        .filter_map(|path| holder(path, LOCK).or_else(|| holder(path, DECLARATION)))
        .collect();
    let mut corpora = Vec::new();
    let mut lockless = Vec::new();
    for root in roots {
        // The index lists a file that the work tree has deleted, so the disk
        // decides which of the two a listed root is, or that it is neither.
        if under(top, &root, LOCK).is_file() {
            corpora.push(root);
        } else if under(top, &root, DECLARATION).is_file() {
            lockless.push(root);
        }
    }
    let mut text = String::new();
    for corpus in &corpora {
        text.push_str(&format!("corpus {corpus}\n"));
    }
    for declaration in &lockless {
        text.push_str(&format!("declaration {declaration}\n"));
    }
    // Whether the repository file is there is part of the set: a read set
    // lists the file only where it is, so its arrival moves this digest.
    text.push_str(match top.join(FILE).is_file() {
        true => "file present\n",
        false => "file absent\n",
    });
    Some(Listing {
        corpora,
        lockless,
        digest: headwater_hash::digest(text.as_bytes()),
    })
}

/// Whether a `skip:` entry excludes the corpus at `path`: the entry is that
/// path or a leading run of its segments.
fn excluded(skip: &[String], path: &str) -> bool {
    skip.iter().any(|entry| {
        entry == "."
            || path == entry
            || path
                .strip_prefix(entry.as_str())
                .is_some_and(|rest| rest.starts_with('/'))
    })
}

/// The top level of the work tree that holds `root`, and `root` as a path
/// from it, or `None` where there is no work tree.
fn placed(root: &Path) -> Option<(std::path::PathBuf, String)> {
    let top = headwater_vcs::toplevel(root).ok()?.canonicalize().ok()?;
    let here = root.canonicalize().ok()?;
    let here = crate::live::from_top(&top, &here);
    Some((top, here))
}

/// How many times this process has started a search.
static SEARCHES: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// The number of searches this process has started, counted from 0.
///
/// A load starts none, and one check run starts one. A test reads the count
/// to hold that `route` and `explain` pay for no search: a load that searched
/// and discarded the answer would change no output, so nothing else can see
/// it.
pub fn searches() -> usize {
    SEARCHES.load(std::sync::atomic::Ordering::Relaxed)
}

/// Every corpus of the repository that holds `root`, or `None` where the
/// search does not list `root` itself. See the module comment.
///
/// `taxonomy` is the resolved taxonomy of the corpus at `root`, which the
/// caller already holds, so the search does not read that lock a second
/// time.
pub fn search(root: &Path, taxonomy: &headwater_yaml::Mapping) -> Option<Found> {
    SEARCHES.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let (top, here) = placed(root)?;
    let listing = listing(&top)?;
    let file = file(&top);
    let skip: &[String] = match &file {
        File::Read { skip, .. } => skip,
        _ => &[],
    };
    let (kept, skipped): (Vec<String>, Vec<String>) = listing
        .corpora
        .into_iter()
        .partition(|corpus| !excluded(skip, corpus));
    if !kept.contains(&here) {
        return None;
    }
    let lockless = listing
        .lockless
        .into_iter()
        .filter(|declaration| !excluded(skip, declaration))
        .collect();
    let corpora = kept
        .into_iter()
        .map(|path| {
            let lock = match path == here {
                true => Lock::Read {
                    digest: None,
                    schemes: schemes(taxonomy),
                },
                false => lock(&under(&top, &path, LOCK)),
            };
            Corpus { path, lock }
        })
        .collect();
    Some(Found {
        here,
        corpora,
        skipped,
        lockless,
        file,
        listing: listing.digest,
    })
}

/// The lock of one other corpus: the digest of its bytes, and its schemes
/// or why it did not read.
fn lock(path: &Path) -> Lock {
    let bytes = match std::fs::read(path) {
        Ok(bytes) => bytes,
        Err(error) => {
            return Lock::Unread {
                digest: None,
                why: error.to_string(),
            }
        }
    };
    let digest = Some(headwater_hash::digest(&bytes));
    let read = String::from_utf8(bytes)
        .map_err(|_| "it is not UTF-8".to_string())
        .and_then(|text| headwater_lock::read(&text).map_err(|error| one_line(&error.to_string())));
    match read {
        Ok(lock) => Lock::Read {
            digest,
            schemes: schemes(&lock.taxonomy),
        },
        Err(why) => Lock::Unread { digest, why },
    }
}

/// A message on one line. A finding is one sentence, and an error of the
/// lock reader can hold a line break.
pub(crate) fn one_line(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// `.headwater/corpora.yml` at the top level, as read.
fn file(top: &Path) -> File {
    let bytes = match std::fs::read(top.join(FILE)) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return File::Absent,
        Err(error) => {
            return File::Unread {
                digest: None,
                why: error.to_string(),
            }
        }
    };
    let digest = headwater_hash::digest(&bytes);
    let parsed = String::from_utf8(bytes)
        .map_err(|_| "it is not UTF-8".to_string())
        .and_then(|text| parse(&text));
    match parsed {
        Ok((skip, allow)) => File::Read {
            digest,
            skip,
            allow,
        },
        Err(why) => File::Unread {
            digest: Some(digest),
            why,
        },
    }
}

/// The two lists of the repository file, or why the file does not read.
fn parse(text: &str) -> Result<(Vec<String>, Vec<Allow>), String> {
    // A file of comments alone declares nothing, as an absent one does. The
    // loader calls it a source with no document.
    if text
        .lines()
        .all(|line| line.trim().is_empty() || line.trim_start().starts_with('#'))
    {
        return Ok((Vec::new(), Vec::new()));
    }
    let loaded = headwater_yaml::load(text)
        .map_err(|errors| one_line(&headwater_yaml::error::render(&errors)))?;
    let map = loaded.value.as_map().ok_or_else(|| {
        format!(
            "it is {}, and the file is a mapping",
            loaded.value.kind_name()
        )
    })?;
    for entry in map.iter() {
        if !["skip", "allow"].contains(&entry.key.value.as_str()) {
            return Err(format!(
                "`{}` is not a key of this file, which holds `skip` and `allow`",
                entry.key.value
            ));
        }
    }
    let list = |key: &str| -> Result<&[headwater_yaml::Spanned<headwater_yaml::Value>], String> {
        match map.get(key) {
            None => Ok(&[]),
            Some(node) => match &node.value {
                headwater_yaml::Value::Scalar(scalar)
                    if headwater_yaml::core_schema::as_null(scalar) =>
                {
                    Ok(&[])
                }
                value => value
                    .as_seq()
                    .ok_or_else(|| format!("`{key}` is {}, and it is a list", value.kind_name())),
            },
        }
    };

    let mut skip = Vec::new();
    for node in list("skip")? {
        let Some(scalar) = node.value.as_scalar() else {
            return Err(format!(
                "an entry of `skip` is {}, and each one is a path",
                node.value.kind_name()
            ));
        };
        skip.push(skipped(scalar.text.trim())?);
    }

    let mut allow = Vec::new();
    for node in list("allow")? {
        let Some(body) = node.value.as_map() else {
            return Err(format!(
                "an entry of `allow` is {}, and each one is a mapping",
                node.value.kind_name()
            ));
        };
        let mut entry = Allow {
            line: node.span.start.line,
            ..Allow::default()
        };
        for field in body.iter() {
            let key = field.key.value.as_str();
            let scalar = || {
                field
                    .value
                    .value
                    .as_scalar()
                    .map(|scalar| scalar.text.trim().to_string())
                    .ok_or_else(|| {
                        format!(
                            "`{key}` of an `allow` entry is {}, and it is one value",
                            field.value.value.kind_name()
                        )
                    })
            };
            match key {
                "rule" => entry.rule = Some(scalar()?),
                "until" => entry.until = Some(scalar()?),
                "reason" => entry.reason = Some(scalar()?),
                "note" => entry.note = scalar()?,
                "between" => {
                    let Some(pair) = field.value.value.as_seq() else {
                        return Err(format!(
                            "`between` of an `allow` entry is {}, and it is a list of two paths",
                            field.value.value.kind_name()
                        ));
                    };
                    for side in pair {
                        let Some(scalar) = side.value.as_scalar() else {
                            return Err(
                                "an entry of `between` is not a path from the git top level"
                                    .to_string(),
                            );
                        };
                        entry.between.push(scalar.text.trim().to_string());
                    }
                }
                other => {
                    return Err(format!(
                        "`{other}` is not a field of an `allow` entry, which holds `rule`, \
                         `between`, `until`, `reason` and `note`"
                    ))
                }
            }
        }
        allow.push(entry);
    }
    Ok((skip, allow))
}

/// One `skip:` entry in the spelling the comparison uses, or why it is not
/// a path from the top level.
fn skipped(written: &str) -> Result<String, String> {
    if written.is_empty() {
        return Err("an entry of `skip` is empty".to_string());
    }
    if written.contains(['*', '?', '[']) {
        return Err(format!(
            "the `skip` entry `{written}` holds a glob character, and an entry is a path that \
             is compared by segment"
        ));
    }
    if written.contains('\\') {
        return Err(format!(
            "the `skip` entry `{written}` holds `\\`, and a path here is written with `/`"
        ));
    }
    let lexical = Path::new(written).components().all(|component| {
        matches!(
            component,
            std::path::Component::Normal(_) | std::path::Component::CurDir
        )
    });
    if !lexical || written.starts_with('/') {
        return Err(format!(
            "the `skip` entry `{written}` is not a path from the git top level: write it with \
             no `..` segment and no leading `/`"
        ));
    }
    Ok(headwater_check::corpora::normal(written))
}

/// Whether a path of a read set is one this search joined to it, which a
/// gate reads from the git top level and not from the corpus root.
pub fn joined(listed: &str) -> bool {
    listed == SET || listed.starts_with(REPOSITORY)
}

/// The digest a gate compares with the one a read set records for `listed`,
/// where [`joined`] says the path is one of this search. `None` is an input
/// that is gone: the file is not there, or `root` is in no work tree now.
pub fn rehash(root: &Path, listed: &str) -> Option<String> {
    let (top, _) = placed(root)?;
    if listed == SET {
        return listing(&top).map(|listing| listing.digest);
    }
    let path = listed.strip_prefix(REPOSITORY)?;
    if !headwater_import::contained(&top, path) {
        return None;
    }
    std::fs::read(top.join(path))
        .ok()
        .map(|bytes| headwater_hash::digest(&bytes))
}

/// Whether a gate refuses `listed` as a path that leaves `root`, the test
/// `check` runs at declaration (#1345). An input the repository search joined
/// is read from the git top level, which is above the root for every corpus
/// but the one at the top, so the test over the root is not asked about it:
/// [`rehash`] asks the same test over the top level.
pub fn escapes(root: &Path, listed: &str) -> bool {
    !joined(listed) && !headwater_import::contained(root, listed)
}

/// The digest a gate compares for a listed path that is a file: of the file
/// under `root`, or, where [`joined`] says the path is one of this search, the
/// digest [`rehash`] takes. The set of corpora is no file, and its digest is
/// over the paths git lists now. `None` is an input that is gone.
pub fn digest(root: &Path, listed: &str) -> Option<String> {
    if joined(listed) {
        return rehash(root, listed);
    }
    std::fs::read(root.join(listed))
        .ok()
        .map(|bytes| headwater_hash::digest(&bytes))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_skip_entry_excludes_by_segment_and_never_by_prefix_of_a_name() {
        let skip = vec!["services/a".to_string(), "fixtures".to_string()];
        for (path, out) in [
            ("services/a", true),
            ("services/a/nested", true),
            ("services/ab", false),
            ("services", false),
            ("fixtures/x/y", true),
            ("other/fixtures", false),
            (".", false),
        ] {
            assert_eq!(excluded(&skip, path), out, "{path}");
        }
        assert!(excluded(&[".".to_string()], "services/a"));
    }

    #[test]
    fn the_file_reads_both_lists_and_an_empty_file_declares_nothing() {
        let (skip, allow) = parse(
            "skip:\n  - engine/fixtures/\n  - ./services/old\nallow:\n  - rule: corpus.identifier.clash\n    between: [services/a, services/b]\n    until: 2027-06-30\n    reason: accepted_deviation\n    note: both keep it\n",
        )
        .expect("the file reads");
        assert_eq!(skip, ["engine/fixtures", "services/old"]);
        assert_eq!(allow.len(), 1);
        assert_eq!(allow[0].line, 5);
        assert_eq!(allow[0].rule.as_deref(), Some("corpus.identifier.clash"));
        assert_eq!(allow[0].between, ["services/a", "services/b"]);
        assert_eq!(allow[0].until.as_deref(), Some("2027-06-30"));
        assert_eq!(allow[0].note, "both keep it");
        assert_eq!(parse("# nothing yet\n"), Ok((Vec::new(), Vec::new())));
        assert_eq!(parse("skip:\nallow:\n"), Ok((Vec::new(), Vec::new())));
    }

    #[test]
    fn a_file_the_search_cannot_read_says_why() {
        for (text, why) in [
            ("skipped: [a]\n", "`skipped` is not a key of this file"),
            ("skip: a\n", "`skip` is a scalar"),
            ("skip: [../a]\n", "not a path from the git top level"),
            ("skip: [/a]\n", "not a path from the git top level"),
            ("skip: ['services/*']\n", "glob character"),
            ("skip: [[a]]\n", "each one is a path"),
            ("allow: [a]\n", "each one is a mapping"),
            (
                "allow:\n  - rule: x\n    scope: file\n",
                "`scope` is not a field",
            ),
            ("allow:\n  - between: a\n", "a list of two paths"),
            ("- a\n", "the file is a mapping"),
        ] {
            let refused = parse(text).expect_err(text);
            assert!(refused.contains(why), "{text:?}: {refused} lacks {why}");
        }
    }

    #[test]
    fn a_listed_path_names_the_directory_that_holds_the_declaration_directory() {
        assert_eq!(holder(LOCK, LOCK).as_deref(), Some("."));
        assert_eq!(
            holder("services/a/.headwater/taxonomy.lock", LOCK).as_deref(),
            Some("services/a")
        );
        assert_eq!(holder("x.headwater/taxonomy.lock", LOCK), None);
        assert_eq!(holder("services/a/.headwater/taxonomy.yml", LOCK), None);
    }
}
