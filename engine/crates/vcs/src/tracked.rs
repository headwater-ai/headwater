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

/// What git says of one path that a caller may write an ignore line for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Standing {
    /// The index lists the path, so an ignore line would name a file that the
    /// repository commits.
    pub tracked: bool,
    /// The `.gitignore` of the work tree whose pattern decides the path,
    /// ignored or negated, from the top of the work tree.
    pub decided_by: Option<String>,
}

/// The [`Standing`] of each of `paths`, which are relative to `root`, in order.
///
/// Three answers of git are kept apart that [`ignores`] folds into one. A
/// negated pattern is an answer, because it states that the path is committed.
/// A pattern of `info/exclude` or of `core.excludesFile` is one clone's and
/// not the repository's, so it is not one. And a git that refuses is an error,
/// never "no pattern".
pub fn standing(root: &Path, paths: &[&str]) -> Result<Vec<Standing>, Unlisted> {
    let answer = |args: &[&str], input: &[u8], last: i32| {
        let output = ask(root, args, input).map_err(|e| refusal(root, e.to_string().as_bytes()))?;
        match output.status.code() {
            Some(code) if code <= last => Ok(output.stdout),
            _ => Err(refusal(root, &output.stderr)),
        }
    };
    let prefix = answer(&["rev-parse", "--show-prefix"], b"", 0)?;
    let prefix = String::from_utf8_lossy(&prefix).into_owned();
    // One newline ends the answer, and a directory name can hold another.
    let prefix = prefix.strip_suffix('\n').unwrap_or(&prefix);

    // Both answers name a path from `root`. A pathspec with no magic is read
    // as the name it is.
    let mut listing = vec!["--literal-pathspecs", "ls-files", "-z", "--"];
    listing.extend(paths);
    let listed = crate::split_nul(&answer(&listing, b"", 0)?);

    // Under `-v -n` each path answers with four fields: the source, the line,
    // the pattern and the path. The first three are empty where no pattern
    // decides. `check-ignore` exits 1 when no path matched, which is an answer.
    let input = format!("{}\0", paths.join("\0"));
    let matching = ["check-ignore", "-v", "-n", "-z", "--no-index", "--stdin"];
    let decided = answer(&matching, input.as_bytes(), 1)?;
    let decided: Vec<String> = decided
        .split(|byte| *byte == 0)
        .map(|field| String::from_utf8_lossy(field).into_owned())
        .collect();
    paths
        .iter()
        .map(|path| {
            let source = decided
                .chunks_exact(4)
                .find(|fields| fields[3] == *path)
                .map(|fields| fields[0].clone())
                .ok_or_else(|| {
                    Unlisted::Refused(format!("git check-ignore gave no answer for {path}"))
                })?;
            Ok(Standing {
                tracked: listed.iter().any(|listed| listed == path),
                decided_by: Some(source)
                    .filter(|source| is_a_gitignore_above(source, &format!("{prefix}{path}"))),
            })
        })
        .collect()
}

/// Whether `source` is the `.gitignore` of a directory that holds `path`, both
/// from the top of the work tree. git reads no other `.gitignore` for the path,
/// so every other source is a setting of the clone or of the machine.
fn is_a_gitignore_above(source: &str, path: &str) -> bool {
    source
        .strip_suffix(".gitignore")
        .is_some_and(|dir| dir.is_empty() || (dir.ends_with('/') && path.starts_with(dir)))
}

/// Run git in `root` with `input` on its standard input.
fn ask(root: &Path, args: &[&str], input: &[u8]) -> std::io::Result<std::process::Output> {
    use std::io::Write;
    use std::process::Stdio;
    let mut child = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    // A git that refuses closes its input first, and its status says why.
    if let Some(mut stdin) = child.stdin.take() {
        let _ = stdin.write_all(input);
    }
    child.wait_with_output()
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

#[cfg(test)]
mod tests {
    use super::is_a_gitignore_above;

    /// The source of a pattern is the repository's own only where it is the
    /// `.gitignore` of a directory above the path.
    #[test]
    fn a_source_outside_the_directories_of_the_path_is_not_the_repository_s() {
        let path = "apps/a/.headwater/corpus.json";
        for source in [
            ".gitignore",
            "apps/.gitignore",
            "apps/a/.headwater/.gitignore",
        ] {
            assert!(is_a_gitignore_above(source, path), "{source}");
        }
        for source in [
            "",
            ".git/info/exclude",
            "/home/a/.gitignore",
            "conf/.gitignore",
            "app.gitignore",
            "apps/a/my.gitignore",
        ] {
            assert!(!is_a_gitignore_above(source, path), "{source}");
        }
    }
}
