// SPDX-License-Identifier: Apache-2.0
//! The files git tracks, with the mode of each, for a verb that reads a
//! repository with no corpus in it (`headwater survey`, #2395).
//!
//! The index, and not the walk of a directory, is the list: it is the same on
//! each machine and each operating system, it holds no build output, and its
//! mode says which entry is a symbolic link or a submodule before anything
//! opens it.

use std::path::{Path, PathBuf};
use std::process::Command;

/// What one entry of the index is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    /// A file, mode `100644` or `100755`.
    File,
    /// A symbolic link, mode `120000`. Its target is never opened.
    Symlink,
    /// A submodule, mode `160000`. It is another repository and is not entered.
    Submodule,
}

/// One path of the index, from the top of the work tree, with `/`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tracked {
    pub path: String,
    pub mode: Mode,
}

/// Why the files of a repository could not be listed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Unlisted {
    /// git did not start, with why.
    NoGit(String),
    /// No git work tree holds the path.
    NotARepository,
    /// git found a repository and refused to read it, with what git printed,
    /// such as a "dubious ownership" refusal.
    Refused(String),
}

/// The top of the work tree that holds `root`, and every path its index
/// lists, sorted, one entry for a path that a merge left at several stages.
pub fn tracked(root: &Path) -> Result<(PathBuf, Vec<Tracked>), Unlisted> {
    let top = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(["rev-parse", "--show-toplevel"])
        .output()
        .map_err(|error| Unlisted::NoGit(error.to_string()))?;
    if !top.status.success() {
        return Err(refusal(root, &top.stderr));
    }
    let top = PathBuf::from(String::from_utf8_lossy(&top.stdout).trim_end_matches('\n'));
    let listed = Command::new("git")
        .arg("-C")
        .arg(&top)
        .args(["ls-files", "--stage", "-z"])
        .output()
        .map_err(|error| Unlisted::NoGit(error.to_string()))?;
    if !listed.status.success() {
        return Err(refusal(root, &listed.stderr));
    }
    let mut entries: Vec<Tracked> = crate::split_nul(&listed.stdout)
        .into_iter()
        .filter_map(|line| {
            let (meta, path) = line.split_once('\t')?;
            let mode = match meta.split(' ').next()? {
                "120000" => Mode::Symlink,
                "160000" => Mode::Submodule,
                _ => Mode::File,
            };
            Some(Tracked {
                path: path.to_string(),
                mode,
            })
        })
        .collect();
    entries.sort_by(|a, b| a.path.cmp(&b.path));
    entries.dedup_by(|a, b| a.path == b.path);
    Ok((top, entries))
}

/// Which of `paths`, from the top of the work tree, git's ignore rules match,
/// whether or not each one is on disk. An empty answer where git refuses.
pub fn ignores(top: &Path, paths: &[String]) -> Vec<String> {
    if paths.is_empty() {
        return Vec::new();
    }
    let mut input = Vec::new();
    for path in paths {
        input.extend_from_slice(path.as_bytes());
        input.push(0);
    }
    let child = Command::new("git")
        .arg("-C")
        .arg(top)
        .args(["check-ignore", "--stdin", "-z", "--no-index"])
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::null())
        .spawn();
    let Ok(mut child) = child else {
        return Vec::new();
    };
    if let Some(mut stdin) = child.stdin.take() {
        use std::io::Write;
        let _ = stdin.write_all(&input);
    }
    match child.wait_with_output() {
        // `check-ignore` exits 1 when no path matched, which is an answer.
        Ok(output) if output.status.code().is_some_and(|code| code <= 1) => {
            crate::split_nul(&output.stdout)
        }
        _ => Vec::new(),
    }
}

/// git refused: no repository where git's own search finds none, and git's
/// message where it finds one and still refuses.
fn refusal(root: &Path, stderr: &[u8]) -> Unlisted {
    if !crate::finds_a_repository(root) {
        return Unlisted::NotARepository;
    }
    let said = String::from_utf8_lossy(stderr);
    let said = said
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect::<Vec<_>>()
        .join(" ");
    Unlisted::Refused(said)
}
