// SPDX-License-Identifier: Apache-2.0
//! Which folders outside the corpus root the walk for a leftover `AGENTS.md`
//! reads, and for which verb (#2524, HW-DR-0140).
//!
//! # The defect this target exists for
//!
//! The orphan rule of `headwater generate` names each marked `AGENTS.md` that
//! no declaration writes, so a walk of the whole work tree looks for them. The
//! load ran that walk for every verb, and only a verb that reports orphans
//! uses its answer. So `headwater check` opened every folder of a build
//! output, a dependency tree or a cache, and then dropped what it found.
//!
//! No report of `check` can show that walk, so the first case reads the access
//! time of a folder: the kernel moves it when a process lists the folder.

use crate::common;

use common::Root;
use std::path::Path;
use std::process::Command;

/// Two folders that `.gitignore` names, and one that it does not. Each holds a
/// marked `AGENTS.md` that no declaration writes.
const IGNORED: [&str; 2] = ["out", "tools/out"];
const KEPT: &str = "tools/kept";

fn write(path: &Path, text: &str) {
    std::fs::create_dir_all(path.parent().expect("the path has a parent"))
        .expect("the parent is made");
    std::fs::write(path, text).expect("the file is written");
}

/// The scratch root with a leftover `AGENTS.md` in each folder.
fn leftovers(label: &str) -> Root {
    let root = Root::new(label);
    let marked = format!(
        "---\n{}\n---\n\nbody\n",
        headwater_mark::marker_member("agent_rules")
    );
    write(&root.at.join(".gitignore"), "out/\n");
    for folder in IGNORED.into_iter().chain([KEPT]) {
        write(&root.at.join(folder).join("AGENTS.md"), &marked);
        write(&root.at.join(folder).join("deep/AGENTS.md"), &marked);
    }
    root
}

fn git_init(root: &Root) {
    let output = Command::new("git")
        .args(["init", "-q"])
        .arg(&root.at)
        .output()
        .expect("git runs");
    assert!(output.status.success(), "{output:?}");
}

/// The paths a report of `generate --check` or `conformance` names as marked
/// files that no declaration writes, out of the ones [`leftovers`] wrote.
fn named(out: &str) -> Vec<String> {
    IGNORED
        .into_iter()
        .chain([KEPT])
        .flat_map(|folder| {
            [
                format!("{folder}/AGENTS.md"),
                format!("{folder}/deep/AGENTS.md"),
            ]
        })
        .filter(|path| {
            out.split([' ', ',', '\n'])
                .any(|word| word.trim() == path.as_str())
        })
        .collect()
}

/// The access times of some folders, set far in the past so that one listing
/// of a folder moves its own.
#[cfg(target_os = "linux")]
mod listed {
    use std::fs::{File, FileTimes};
    use std::path::Path;
    use std::time::{Duration, SystemTime};

    fn past() -> SystemTime {
        SystemTime::UNIX_EPOCH + Duration::from_secs(86_400)
    }

    /// Set the access time of `folder` to the past.
    pub(crate) fn forget(folder: &Path) {
        File::open(folder)
            .and_then(|open| open.set_times(FileTimes::new().set_accessed(past())))
            .expect("the access time is set");
        assert!(!since(folder), "the access time holds what was set");
    }

    /// Whether a process listed `folder` since [`forget`].
    pub(crate) fn since(folder: &Path) -> bool {
        let read = std::fs::metadata(folder)
            .and_then(|metadata| metadata.accessed())
            .expect("the access time reads");
        read != past()
    }

    /// Whether the file system under `folder` moves an access time at all. A
    /// `noatime` mount does not, and there this instrument reads nothing.
    pub(crate) fn measurable(folder: &Path) -> bool {
        forget(folder);
        let _ = std::fs::read_dir(folder).expect("the folder lists").count();
        since(folder)
    }
}

/// `check` lists no folder outside the corpus root to look for a leftover
/// `AGENTS.md`, in a git work tree and outside one, whether or not git ignores
/// the folder. `generate --check` over the same tree outside git does list it,
/// which shows that the instrument reads the walk.
#[cfg(target_os = "linux")]
#[test]
fn check_lists_no_folder_to_look_for_a_leftover_agents_file() {
    let root = leftovers("ignored-check");
    let folders = [root.at.join("out"), root.at.join("out/deep")];
    if !listed::measurable(&folders[0]) {
        eprintln!("skipped, the scratch file system moves no access time");
        return;
    }
    let verb = |arguments: &[&str]| -> Vec<bool> {
        folders.iter().for_each(|folder| listed::forget(folder));
        let ran = root.run(arguments);
        assert!(ran.code.is_some(), "{ran:?}");
        assert!(!ran.out.is_empty(), "the verb reported: {ran:?}");
        folders.iter().map(|folder| listed::since(folder)).collect()
    };
    assert_eq!(verb(&["generate", "--check"]), [true, true]);
    assert_eq!(verb(&["check", "--no-cache"]), [false, false]);
    git_init(&root);
    assert_eq!(verb(&["check", "--no-cache"]), [false, false]);
    // `generate` drops the folder before it lists it, and not after.
    assert_eq!(verb(&["generate", "--check"]), [false, false]);
}

/// In a git work tree, a leftover in a folder that git ignores is not named,
/// and one in a folder that git does not ignore is. `conformance` reads the
/// same list.
#[test]
fn a_leftover_agents_file_in_an_ignored_folder_is_no_orphan() {
    let root = leftovers("ignored-orphan");
    git_init(&root);
    let kept = ["tools/kept/AGENTS.md", "tools/kept/deep/AGENTS.md"];
    let checked = root.run(&["generate", "--check"]);
    assert_eq!(checked.code, Some(1), "{checked:?}");
    assert_eq!(named(&checked.out), kept, "{checked:?}");
    let measured = root.run(&["conformance"]);
    assert_eq!(named(&measured.out), kept, "{measured:?}");
}

/// An `AGENTS.md` in a rule directory is found by the census and by the walk
/// of the tree, and the report names it one time.
#[test]
fn a_leftover_agents_file_in_a_rule_directory_is_named_once() {
    let root = Root::new("ignored-rule-directory");
    let marked = format!(
        "---\n{}\n---\n\nbody\n",
        headwater_mark::marker_member("agent_rules")
    );
    // One in each rule directory, so the two lists interleave.
    let paths = [".claude/rules/AGENTS.md", ".github/instructions/AGENTS.md"];
    for path in paths {
        write(&root.at.join(path), &marked);
    }
    let checked = root.run(&["generate", "--check"]);
    let named: Vec<&str> = checked
        .out
        .lines()
        .map(str::trim)
        .filter(|line| paths.contains(line))
        .collect();
    assert_eq!(named, paths, "{checked:?}");
}

/// Outside git no ignore rule binds, so the whole tree is read and each
/// leftover is named, as before (#2524).
#[test]
fn outside_git_every_leftover_agents_file_is_an_orphan() {
    let root = leftovers("ignored-no-git");
    let every = [
        "out/AGENTS.md",
        "out/deep/AGENTS.md",
        "tools/out/AGENTS.md",
        "tools/out/deep/AGENTS.md",
        "tools/kept/AGENTS.md",
        "tools/kept/deep/AGENTS.md",
    ];
    let checked = root.run(&["generate", "--check"]);
    assert_eq!(checked.code, Some(1), "{checked:?}");
    assert_eq!(named(&checked.out), every, "{checked:?}");
}
