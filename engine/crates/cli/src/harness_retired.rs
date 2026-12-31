// SPDX-License-Identifier: Apache-2.0
//! The hook scripts that `headwater init --harness` wrote until release
//! 0.16.1, and what this release does with each one it finds (#1648).
//!
//! `headwater hook` answers each moment now, so no entry of the step calls a
//! script. The step removes a script only where its last line records that the
//! step wrote it and the digest agrees with the rest. That holds for the copy
//! of every release, so this file keeps no list of old bytes.
//!
//! **An entry never calls a script that is gone.** `sh` exits 2 on a missing
//! script, and 2 is the status that blocks. So the caller writes the settings
//! file first and removes after it, and [`plan`] refuses where another hook of
//! the repository still uses a script it would remove.
//!
//! `docs/interfaces/headwater-init.md` states each case under "The hook
//! scripts of an earlier release".

use crate::harness::{blocked, commands, read, recorded, HOOK_ENTRIES};
use crate::harness_selection::through_a_link;
use std::path::Path;

/// The names of the six scripts, under [`DIRECTORY`].
pub const SCRIPTS: [&str; 6] = ["intent", "read", "write", "touch", "review", "lib"];

/// Where the scripts were, and where `lib.local.sh` still is.
const DIRECTORY: &str = ".claude/hooks";

/// The file of the repository, which no case below reaches.
const LOCAL: &str = "lib.local.sh";

/// The line that recorded the install of a script, up to the digest.
const RECORD_OPEN: &str = "# installed by headwater init --harness, digest ";

/// What the step does with the scripts it found. It is decided before the step
/// writes anything.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Plan {
    /// The paths to remove.
    pub removes: Vec<String>,
    /// One line for each file that stays because the step did not write it.
    pub kept: Vec<String>,
    /// One message for each reason to refuse the whole run.
    pub refused: Vec<String>,
}

/// Decide the six paths. `before` is the settings file on disk, and `after` is
/// what the step leaves there.
///
/// # Errors
///
/// A reason, where one of the paths cannot be read.
pub fn plan(root: &Path, before: Option<&[u8]>, after: Option<&[u8]>) -> Result<Plan, String> {
    let mut plan = Plan::default();
    let called = before.map(commands).unwrap_or_default();
    for name in SCRIPTS {
        let path = format!("{DIRECTORY}/{name}.sh");
        // A regular file where a directory of the path goes holds no script.
        if blocked(root, &path).is_some() {
            continue;
        }
        let Some(bytes) = read(root, &path)? else {
            continue;
        };
        // Every shipped script read `lib.sh`, so each old entry calls it too.
        let is_called = HOOK_ENTRIES
            .iter()
            .filter(|entry| name == "lib" || entry.hook == name)
            .any(|entry| called.contains(&entry.retired_command()));
        match recorded(&headwater_hash::lf(&bytes), RECORD_OPEN, "") {
            Some(true) if through_a_link(root, &path) => plan.kept.push(format!(
                "kept {path}, which this release does not use: the path goes through a symbolic \
                 link"
            )),
            Some(true) => plan.removes.push(path),
            None if !is_called => plan.kept.push(format!(
                "kept {path}, which `headwater init --harness` did not write"
            )),
            _ => plan.refused.push(format!(
                "{path} is a hook script of an earlier release that somebody edited, and \
                 `headwater hook` answers in its place. Put the change into {DIRECTORY}/{LOCAL}, \
                 which each hook reads, and then move the script away or delete it"
            )),
        }
    }
    let users = users(root, &plan.removes, after)?;
    plan.refused.extend(users);
    Ok(plan)
}

/// One message for each other file that uses a script the step would remove.
fn users(root: &Path, removes: &[String], after: Option<&[u8]>) -> Result<Vec<String>, String> {
    if removes.is_empty() {
        return Ok(Vec::new());
    }
    let settings = ".claude/settings.json".to_string();
    // `after` is absent for a file that is not there and for one that cannot be
    // read, and the second can call a script that would go (#2604).
    read(root, &settings)?;
    let mut registrations: Vec<(String, Vec<String>)> =
        vec![(settings, after.map(commands).unwrap_or_default())];
    for path in [
        ".claude/settings.local.json".to_string(),
        ".codex/hooks.json".to_string(),
    ]
    .into_iter()
    .chain(files_in(root, ".github/hooks", ".json"))
    {
        if blocked(root, &path).is_some() {
            continue;
        }
        if let Some(bytes) = read(root, &path)? {
            // The hook file of Copilot names a command `bash` too, so these
            // are read as text.
            registrations.push((path, vec![String::from_utf8_lossy(&bytes).into_owned()]));
        }
    }
    let mut found = Vec::new();
    for (file, texts) in &registrations {
        for script in removes {
            if texts.iter().any(|text| calls(text, script)) {
                found.push(format!(
                    "{file} still calls {script}, which this release removes. Call `headwater \
                     hook` there, as the entries in .claude/settings.json do, or delete that entry"
                ));
            }
        }
    }
    for file in files_in(root, DIRECTORY, ".sh") {
        if removes.contains(&file) || file.ends_with(&format!("/{LOCAL}")) {
            continue;
        }
        let Some(bytes) = read(root, &file)? else {
            continue;
        };
        let text = String::from_utf8_lossy(&bytes).into_owned();
        for script in removes {
            if names(&text, script) {
                found.push(format!(
                    "{file} still uses {script}, which this release removes. Copy {script} to a \
                     name of your own, and use that copy in {file}"
                ));
            }
        }
    }
    Ok(found)
}

/// Whether a line of a registration names `script` and [`DIRECTORY`], in one
/// path or in two parts: `cd .claude/hooks && sh review.sh`, or a quote between
/// the two. A line that names both and joins them nowhere counts too, because
/// a call that this misses blocks each later turn.
fn calls(text: &str, script: &str) -> bool {
    let file = script.rsplit('/').next().unwrap_or(script);
    let word = |c: char| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.');
    text.lines().any(|line| {
        let line = line.replace("\\\\", "/").replace('\\', "/");
        line.contains(DIRECTORY)
            && line.match_indices(file).any(|(at, _)| {
                !line[..at].ends_with(word) && !line[at + file.len()..].starts_with(word)
            })
    })
}

/// Whether a line of a script that is no comment names `script`, a path under
/// [`DIRECTORY`], as a file beside itself: `"${0%/*}/lib.sh"`, `./lib.sh`,
/// `$hooks/lib.sh` or `.claude/hooks/lib.sh`. `tools/lib.sh` is another file.
fn names(text: &str, script: &str) -> bool {
    let file = script.rsplit('/').next().unwrap_or(script);
    let word = |c: char| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.');
    text.lines()
        .filter(|line| !line.trim_start().starts_with('#'))
        .any(|line| {
            line.match_indices(file).any(|(at, _)| {
                let (before, after) = (&line[..at], &line[at + file.len()..]);
                if after.starts_with(word) {
                    return false;
                }
                // `. lib.sh` reads the `PATH`, and a message can hold the name.
                let Some(directory) = before.strip_suffix('/') else {
                    return false;
                };
                let last = directory
                    .rsplit(|c: char| c == '/' || c == '"' || c == '\'' || c.is_whitespace())
                    .next()
                    .unwrap_or_default();
                last.is_empty()
                    || last == "."
                    || last.contains('$')
                    || last.ends_with(['}', ')'])
                    || directory.ends_with(DIRECTORY)
            })
        })
}

/// The files of one directory whose name ends with `end`, in name order.
fn files_in(root: &Path, directory: &str, end: &str) -> Vec<String> {
    let Ok(entries) = std::fs::read_dir(root.join(directory)) else {
        return Vec::new();
    };
    let mut found: Vec<String> = entries
        .flatten()
        .filter(|entry| entry.path().is_file())
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .filter(|name| name.ends_with(end))
        .map(|name| format!("{directory}/{name}"))
        .collect();
    found.sort();
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_registration_calls_a_script_in_one_path_or_in_two_parts() {
        for uses in [
            "sh .claude/hooks/review.sh",
            "cd .claude/hooks && sh review.sh",
            r#"sh "$CLAUDE_PROJECT_DIR/.claude/hooks"/review.sh"#,
            r#"  "command": "sh \"$CLAUDE_PROJECT_DIR/.claude/hooks\"/review.sh""#,
            r".claude\\hooks\\review.sh",
        ] {
            assert!(calls(uses, ".claude/hooks/review.sh"), "{uses}");
        }
        for other in [
            "sh .claude/hooks/our-review.sh",
            "sh .claude/hooks/review.sh.bak",
            "sh tools/review.sh",
            "sh .claude/hooks/ours.sh\nsh tools/review.sh",
            "headwater hook review",
        ] {
            assert!(!calls(other, ".claude/hooks/review.sh"), "{other}");
        }
    }

    #[test]
    fn a_script_names_a_file_beside_itself_and_not_one_of_the_same_name_elsewhere() {
        for uses in [
            ". \"${0%/*}/lib.sh\"",
            ". \"$(dirname \"$0\")/lib.sh\"",
            ". \"$(dirname \"$0\")\"/lib.sh",
            "  . ./lib.sh",
            ". $hooks/lib.sh || exit 0",
            "sh \"$CLAUDE_PROJECT_DIR/.claude/hooks/lib.sh\"",
        ] {
            assert!(names(uses, ".claude/hooks/lib.sh"), "{uses}");
        }
        for other in [
            "# . \"${0%/*}/lib.sh\"",
            ". tools/lib.sh",
            "echo lib.sh is gone",
            ". \"$root/tools/lib.sh\"",
            ". ./mylib.sh",
            ". ./lib.sh.bak",
            ". ./lib.local.sh",
        ] {
            assert!(!names(other, ".claude/hooks/lib.sh"), "{other}");
        }
    }
}
