// SPDX-License-Identifier: Apache-2.0
//! The git attribute lines that `headwater init --git` writes, and the message
//! of `headwater merge-driver` (#2434).
//!
//! Nothing here prints. `init_git` and `merge_driver` in `main.rs` print what
//! these return.

use std::path::{Path, PathBuf};

/// The name git prints for the driver, and the line it runs.
///
/// `headwater` and not an absolute path, so that the printed line is the same
/// on every clone and names no file of any tree. It needs the binary on the
/// `PATH` git runs with, which is the one dependency the driver has beyond it.
pub const DRIVER_NAME: &str = "regenerate a derived artifact";
pub const DRIVER_LINE: &str = "headwater merge-driver %O %A %B %P";
pub const DRIVER_ATTRIBUTE: &str = "merge=headwater-regenerate";
/// What the committed `.gitattributes` says for a fold, which needs no driver.
pub const COMMITTED_ATTRIBUTE: &str = "-merge";
/// What the committed `.gitattributes` says for an append-only store.
pub const UNION_ATTRIBUTE: &str = "merge=union";
/// The append-only stores the engine writes. `headwater new` appends to the
/// first and `headwater taxonomy audit` to the second, and each line of either
/// depends on no other line (`docs/interfaces/headwater-derived.md`).
pub const APPEND_ONLY_STORES: [&str; 2] = [
    headwater_scaffold::reading::STORE,
    headwater_audit::reading::STORE,
];

/// Append one driver line for each of `paths` to the clone's own attributes file.
pub fn append_override(at: &Path, existing: &str, paths: &[&String]) -> Result<(), String> {
    let mut text = existing.to_string();
    if !text.is_empty() && !text.ends_with('\n') {
        text.push('\n');
    }
    for path in paths {
        text.push_str(&format!("{path} {DRIVER_ATTRIBUTE}\n"));
    }
    if let Some(parent) = at.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|error| format!("cannot make {}: {error}", parent.display()))?;
    }
    std::fs::write(at, &text).map_err(|error| format!("cannot write {}: {error}", at.display()))
}

/// The path git gives `relative` inside this clone's git directory.
///
/// Asked of `git rev-parse --git-path` rather than joined onto `.git`, because
/// a linked worktree's `.git` is a file and `info/` lives in the common
/// directory. `None` outside a repository.
pub fn git_path(root: &Path, relative: &str) -> Option<PathBuf> {
    let output = std::process::Command::new("git")
        .arg("-C")
        .arg(root)
        .args(["rev-parse", "--git-path", relative])
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let text = String::from_utf8(output.stdout).ok()?;
    let path = PathBuf::from(text.trim_end());
    Some(match path.is_absolute() {
        true => path,
        false => root.join(path),
    })
}

/// What `headwater merge-driver %O %A %B %P` prints when it keeps the current
/// side and refuses.
///
/// **It does not regenerate, given the name of the driver.** A driver runs
/// during the merge, one path at a time, over a working tree in which the other
/// paths are not all merged yet. A fold regenerated at that moment describes a
/// tree that never existed. So it leaves `%A` as it is, which git reads as the
/// result, and exits non-zero so that git records a conflict. Git writes no
/// marker for a custom driver, so the file stays readable, and the resolution
/// is to run the producer and stage the result.
///
/// **It reaches two branches that moved a fold to different values, and never
/// two that moved it to the same value.** Git resolves one blob at the tree
/// level and calls no driver. `engine/crates/census/tests/merge_driver.rs`
/// measures that, and the contract states it as the gap this verb leaves.
///
/// The message goes to standard error, because standard output during a merge
/// is git's.
pub fn refusal(path: &str, current_exists: bool) -> String {
    let producer = match path == headwater_census::derived::LOCK {
        true => "headwater taxonomy resolve",
        false => "headwater generate",
    };
    let checked = match path == headwater_census::derived::LOCK {
        true => "headwater taxonomy resolve --check",
        false => "headwater generate --check",
    };
    let state = match current_exists {
        true => "The current side is left in place",
        false => "The current side deleted it",
    };
    format!(
        "\n  {path} is a derived artifact, and this merge did not reconcile it.\n\n  \
         It holds a fold over the whole corpus, and both sides moved it. A merge of the two\n  \
         would state a value true of neither tree. {state}, and the path is\n  \
         marked conflicted.\n\n  \
         Finish the merge, then rebuild it and stage it. Where the lock is conflicted too,\n  \
         resolve it first, because every generated file records the lock:\n\n      \
         {producer}\n      git add {path}\n\n  \
         `{checked}` holds the result.\n"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The whole message for the lock with the current side present, byte for
    /// byte, because before #2434 no test read the sentence about the current
    /// side.
    #[test]
    fn the_refusal_for_the_lock_names_the_resolve_and_keeps_the_current_side() {
        let lock = headwater_census::derived::LOCK;
        assert_eq!(
            refusal(lock, true),
            format!(
                "\n  {lock} is a derived artifact, and this merge did not reconcile it.\n\n  \
                 It holds a fold over the whole corpus, and both sides moved it. A merge of the \
                 two\n  would state a value true of neither tree. The current side is left in \
                 place, and the path is\n  marked conflicted.\n\n  Finish the merge, then \
                 rebuild it and stage it. Where the lock is conflicted too,\n  resolve it \
                 first, because every generated file records the lock:\n\n      headwater \
                 taxonomy resolve\n      git add {lock}\n\n  `headwater taxonomy resolve \
                 --check` holds the result.\n"
            )
        );
    }

    /// Any other path names `generate`, and a deleted current side says so.
    #[test]
    fn the_refusal_for_a_generated_file_names_generate_and_a_deleted_side() {
        let text = refusal("docs/README.md", false);
        assert!(text.contains("The current side deleted it, and the path is"));
        assert!(text.contains("\n      headwater generate\n      git add docs/README.md\n"));
        assert!(text.contains("`headwater generate --check` holds the result."));
        assert!(!text.contains("taxonomy resolve"));
    }
}
