// SPDX-License-Identifier: Apache-2.0
//! Which agent tool a repository uses, and what `headwater init --harness`
//! does with the copies that the tool does not read (#2575).
//!
//! **The selection is one top-level line of the consumer declaration**,
//! `harness: <tool>`. `init --harness` and `init --harness --check` both read
//! it, so a lint job repeats no flag. No other verb reads it: the lock and
//! `check` do not depend on it, so [`headwater_resolve::package::consumer`]
//! does not carry it.
//!
//! **A selection that cannot be read is refused, and never read as none.**
//! With no selection the step writes every copy, so a misspelled name that
//! read as "none" would put back the copies the line leaves out.
//!
//! `docs/interfaces/headwater-init.md` states all of this under "One agent
//! tool", and `tests/init_harness_for.rs` reads the set of each tool there.
//!
//! **A second top-level line names the policy file of the adopter**,
//! `harness_policy: <path>` (#2612). The same two runs read it, and no other
//! verb does. The step writes the path into the orient skill and never opens
//! the file: [`crate::harness::policy_block`] is the text. A value that cannot
//! be read is refused by the same rule, because a path that read as "no
//! policy" would take the reference out of the skill. The contract states it
//! under "The policy file of the adopter".

use crate::harness::{
    classify, files_for, holds_the_server, without_hook_entries, Config, Found, CONFIGS,
};
use headwater_resolve::package::CONSUMER;
use headwater_yaml::Value;
use std::path::Path;

/// The key of the declaration that holds the selection.
pub const KEY: &str = "harness";

/// The key of the declaration that names the policy file of the adopter.
pub const POLICY_KEY: &str = "harness_policy";

/// An agent tool whose files the step can write alone.
#[derive(Clone, Copy, Debug, PartialEq, Eq, clap::ValueEnum)]
pub enum Tool {
    ClaudeCode,
    CopilotCli,
    Codex,
}

impl Tool {
    /// Every tool, in the order a message lists them.
    pub const ALL: [Tool; 3] = [Tool::ClaudeCode, Tool::CopilotCli, Tool::Codex];

    /// The name the flag takes and the declaration holds.
    pub fn name(self) -> &'static str {
        match self {
            Tool::ClaudeCode => "claude-code",
            Tool::CopilotCli => "copilot-cli",
            Tool::Codex => "codex",
        }
    }

    fn named(text: &str) -> Option<Tool> {
        Tool::ALL.into_iter().find(|tool| tool.name() == text)
    }
}

/// What a caller of `headwater init` asked of the harness step.
#[derive(Clone, Copy, Debug)]
pub struct Asked {
    /// `--harness`.
    pub step: bool,
    /// `--check`.
    pub check: bool,
    /// `--for <tool>`.
    pub tool: Option<Tool>,
}

/// The selection a run works under, and the declaration it owes, if any.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Selection {
    /// The one tool, or `None` where the repository names none.
    pub tool: Option<Tool>,
    /// The path of the policy file that the declaration names, as it is
    /// written there, or `None` where the declaration names none.
    pub policy: Option<String>,
    /// The bytes of the declaration with the line that `--for` adds, where the
    /// declaration does not hold it yet.
    declaration: Option<String>,
}

/// Decide the selection from the declaration under `root` and the flag. It
/// writes nothing.
///
/// # Errors
///
/// A reason, where the declaration does not load, where its `harness` key
/// holds anything but one known name, where its `harness_policy` key holds
/// anything but one path under the repository, where the flag names another
/// tool than the key, or where the line cannot be added.
pub fn decide(root: &Path, flag: Option<Tool>) -> Result<Selection, String> {
    let path = root.join(CONSUMER);
    let there = path
        .try_exists()
        .map_err(|error| format!("cannot read {CONSUMER}: {error}"))?;
    let (recorded, policy) = if there {
        recorded(&path)?
    } else {
        (None, None)
    };
    match (recorded, flag) {
        (Some(recorded), Some(asked)) if recorded != asked => Err(format!(
            "`{KEY}` in {CONSUMER} selects `{}`, and `--for` names `{}`. Nothing was written. \
             Edit that line to change the tool, and run `headwater init --harness` with no `--for`",
            recorded.name(),
            asked.name()
        )),
        (Some(tool), _) => Ok(Selection {
            tool: Some(tool),
            policy,
            declaration: None,
        }),
        (None, Some(tool)) => {
            let text = std::fs::read_to_string(&path)
                .map_err(|error| format!("cannot read {CONSUMER}: {error}"))?;
            let edited = with_line(&text, tool).ok_or_else(|| {
                format!(
                    "cannot add the line `{KEY}: {}` at the end of {CONSUMER} as a key of the top \
                     level. Nothing was written. Add that key by hand, and run `headwater init \
                     --harness`",
                    tool.name()
                )
            })?;
            Ok(Selection {
                tool: Some(tool),
                policy,
                declaration: Some(edited),
            })
        }
        (None, None) => Ok(Selection {
            policy,
            ..Selection::default()
        }),
    }
}

/// The tool and the policy file that the declaration at `path` names, each
/// `None` where it has no such key.
fn recorded(path: &Path) -> Result<(Option<Tool>, Option<String>), String> {
    let loaded = headwater_resolve::source::load(path).map_err(|errors| {
        let why: Vec<String> = errors.iter().map(ToString::to_string).collect();
        format!(
            "{CONSUMER} does not load, so the tool it selects is not known. Nothing was \
             written. {}",
            why.join("; ")
        )
    })?;
    let Some(map) = loaded.value.as_map() else {
        return Err(format!(
            "{CONSUMER} is not a mapping, so the tool it selects is not known. Nothing was written"
        ));
    };
    let policy = map
        .get(POLICY_KEY)
        .map(|node| policy(&node.value))
        .transpose()?;
    let Some(node) = map.get(KEY) else {
        return Ok((None, policy));
    };
    let found = match &node.value {
        Value::Scalar(scalar) => match Tool::named(&scalar.text) {
            Some(tool) => return Ok((Some(tool), policy)),
            None if scalar.text.is_empty() => "holds no value".to_string(),
            None => format!("holds `{}`", scalar.text),
        },
        other => format!("holds {}", other.kind_name()),
    };
    Err(format!(
        "`{KEY}` in {CONSUMER} {found}, and it takes one of {}. Nothing was written",
        Tool::ALL
            .map(|tool| format!("`{}`", tool.name()))
            .join(", ")
    ))
}

/// The path that the value of `harness_policy` holds.
///
/// The step writes the path into a code span of a skill, and a session then
/// opens that path from the repository root. So the value is one scalar that
/// names a file under the root: not empty and not spaces alone, not absolute,
/// not under a home folder, not a URL, not a folder, with no `..` part, and
/// with no backtick and no control character, either of which would end the
/// code span or the line.
///
/// Each test reads the text of the value and nothing else (#2661). The step
/// never opens the file and never tests that it exists (HW-DR-0188), so a
/// folder is a value whose last part is empty or is `.`, and `docs` passes
/// where `docs` is a folder on the disk.
fn policy(value: &Value) -> Result<String, String> {
    let found = match value {
        Value::Scalar(scalar) => {
            let text = scalar.text.as_str();
            let null = scalar.is_plain() && matches!(text, "~" | "null" | "Null" | "NULL");
            let drive = text.as_bytes().get(1) == Some(&b':')
                && text.starts_with(|first: char| first.is_ascii_alphabetic());
            let mut parts = text.split(['/', '\\']);
            let first = parts.next().unwrap_or_default();
            let last = parts.next_back();
            // `~` alone, or `~` or `~name` with a part after it. One part
            // that only starts with `~` is a legal name of a file.
            let home = first == "~" || (first.starts_with('~') && last.is_some());
            let folder = matches!(last.unwrap_or(first), "" | ".");
            if text.trim().is_empty() || null {
                "holds no value".to_string()
            } else if text.chars().any(char::is_control) {
                "holds a line break or another control character".to_string()
            } else if text.contains('`') {
                format!("holds a backtick in {text:?}")
            } else if text.starts_with(['/', '\\']) || drive {
                format!("holds the absolute path `{text}`")
            } else if url(text) {
                format!("holds the URL `{text}`")
            } else if home {
                format!("holds `{text}`, which a shell reads as a path under a home folder")
            } else if text.split(['/', '\\']).any(|part| part == "..") {
                format!("holds `{text}`, which has a `..` part")
            } else if folder {
                format!("holds `{text}`, which names a folder and no file")
            } else {
                return Ok(text.to_string());
            }
        }
        other => format!("holds {}", other.kind_name()),
    };
    Err(format!(
        "`{POLICY_KEY}` in {CONSUMER} {found}, and it takes one path of a file under the \
         repository root, with `/` between its parts. Nothing was written"
    ))
}

/// Whether `text` opens with a URL scheme and `://`. A scheme is a letter and
/// then letters, digits, `+`, `-` and `.`, so `1:policy.md` and
/// `https:policy.md` are names and `docs/https://a.md` is a path.
fn url(text: &str) -> bool {
    text.split_once("://").is_some_and(|(scheme, _)| {
        scheme.starts_with(|first: char| first.is_ascii_alphabetic())
            && scheme
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '.'))
    })
}

/// `text` with the line of `tool` after its last line, or `None` where the
/// result does not read back as a declaration that holds the key. A
/// declaration in one flow mapping, or one that a `...` line ends, is such a
/// text.
///
/// Every byte of `text` stays. The new line ends the way the last ended line
/// of `text` does, and it ends no line where `text` ended none.
fn with_line(text: &str, tool: Tool) -> Option<String> {
    let end = match text.rfind('\n') {
        Some(at) if text[..at].ends_with('\r') => "\r\n",
        _ => "\n",
    };
    let line = format!("{KEY}: {}", tool.name());
    let edited = if text.ends_with('\n') {
        format!("{text}{line}{end}")
    } else {
        format!("{text}{end}{line}")
    };
    let holds = headwater_yaml::load(&edited).is_ok_and(|read_back| {
        let map = read_back.value.as_map();
        map.is_some_and(|map| map.get(KEY).is_some())
    });
    holds.then_some(edited)
}

impl Selection {
    /// Write the line `--for` adds, where the declaration does not hold it.
    /// The answer is the line to print.
    ///
    /// # Errors
    ///
    /// A reason, where the declaration cannot be written.
    pub fn record(&self, root: &Path) -> Result<Option<String>, String> {
        let (Some(tool), Some(text)) = (self.tool, &self.declaration) else {
            return Ok(None);
        };
        std::fs::write(root.join(CONSUMER), text)
            .map_err(|error| format!("cannot write {CONSUMER}: {error}"))?;
        Ok(Some(format!(
            "wrote the line `{KEY}: {}` into {CONSUMER}",
            tool.name()
        )))
    }

    /// The words that name the selection after "the harness set".
    pub fn of(&self) -> String {
        match self.tool {
            Some(tool) => format!(" of `{}`", tool.name()),
            None => String::new(),
        }
    }
}

/// A copy that is on disk and that the selection leaves out.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LeftOut {
    /// Relative to the repository root.
    pub path: String,
    /// What becomes of it.
    pub fate: Fate,
}

/// What the step does with a copy that the selection leaves out.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Fate {
    /// It stays, for this reason.
    Kept(String),
    /// The step removes the file.
    Removed,
    /// The step takes this many hook entries out of the settings file and
    /// writes the rest, or removes the file where nothing is left.
    Without(usize, Option<String>),
}

impl LeftOut {
    /// The one line that names the copy, for a run that removed what it could
    /// or for a check, which removes nothing.
    pub fn line(&self, check: bool) -> String {
        let path = &self.path;
        let entries = |count: &usize| match count {
            1 => "the hook entry".to_string(),
            count => format!("the {count} hook entries"),
        };
        match &self.fate {
            Fate::Kept(why) => format!("kept {path}, which the selection leaves out: {why}"),
            Fate::Removed if check => format!(
                "{path} is there, and the selection leaves it out: `headwater init --harness` \
                 removes it"
            ),
            Fate::Removed => format!("removed {path}, which the selection leaves out"),
            Fate::Without(count, _) if check => format!(
                "{path} holds {} of the step, and the selection leaves it out: `headwater init \
                 --harness` removes what it wrote there",
                entries(count)
            ),
            Fate::Without(count, _) => format!(
                "removed {} of the step from {path}, which the selection leaves out",
                entries(count)
            ),
        }
    }

    /// Do what [`LeftOut::fate`] says.
    ///
    /// # Errors
    ///
    /// A reason, where the file cannot be written or removed.
    pub fn carry_out(&self, root: &Path) -> Result<(), String> {
        match &self.fate {
            Fate::Kept(_) => Ok(()),
            Fate::Removed | Fate::Without(_, None) => remove(root, &self.path),
            Fate::Without(_, Some(rest)) => std::fs::write(root.join(&self.path), rest)
                .map_err(|error| format!("cannot write {}: {error}", self.path)),
        }
    }
}

/// Every copy on disk that `tool` leaves out, and what the step does with it.
/// It writes and removes nothing.
///
/// **Only a file the step wrote and nobody edited is removed**, and never
/// through a link. A repository can hold `.agents/skills` as a link to
/// `.claude/skills`. The left-out copy is then the selected file under another
/// name, and that is so from either end of the link.
///
/// **The settings file loses the hook entries of the step and nothing else**,
/// and an MCP server entry stays. [`crate::harness_retired`] decides the
/// scripts of an earlier release, with a selection or without one.
pub fn left_out(root: &Path, tool: Option<Tool>, policy: Option<&str>) -> Vec<LeftOut> {
    let Some(tool) = tool else {
        return Vec::new();
    };
    let selected = files_for(Some(tool), policy);
    let real: Vec<std::path::PathBuf> = selected
        .iter()
        .filter_map(|file| root.join(&file.path).canonicalize().ok())
        .collect();
    let mut found = Vec::new();
    for file in files_for(None, policy) {
        if selected.iter().any(|other| other.path == file.path) {
            continue;
        }
        let fate = match crate::harness::read(root, &file.path) {
            Ok(None) => continue,
            // A regular file where a directory of the path goes holds no copy.
            Err(_) if crate::harness::blocked(root, &file.path).is_some() => continue,
            Err(why) => Fate::Kept(why),
            Ok(Some(bytes)) => {
                let aliased = root
                    .join(&file.path)
                    .canonicalize()
                    .is_ok_and(|at| real.contains(&at));
                match classify(Some(&bytes), &file.bytes) {
                    _ if through_a_link(root, &file.path) => {
                        Fate::Kept("the path goes through a symbolic link".to_string())
                    }
                    _ if aliased => {
                        Fate::Kept("a selected path leads to the same file".to_string())
                    }
                    Found::Current | Found::Earlier => Fate::Removed,
                    Found::Foreign | Found::Absent => Fate::Kept(
                        "`headwater init --harness` did not write it, or somebody edited it"
                            .to_string(),
                    ),
                }
            }
        };
        found.push(LeftOut {
            path: file.path,
            fate,
        });
    }
    let configs = configs_for(Some(tool));
    for config in CONFIGS.iter().filter(|config| !configs.contains(config)) {
        let path = config.path().to_string();
        let Some(bytes) = crate::harness::read(root, &path).ok().flatten() else {
            continue;
        };
        let fate = match config {
            Config::Settings => match without_hook_entries(&bytes) {
                None => continue,
                Some(_) if through_a_link(root, &path) => {
                    Fate::Kept("the path goes through a symbolic link".to_string())
                }
                Some((rest, count)) => Fate::Without(count, rest),
            },
            Config::Mcp if holds_the_server(&bytes) => Fate::Kept(
                "it holds the `headwater` server, and the step removes no server".to_string(),
            ),
            Config::Mcp => continue,
        };
        found.push(LeftOut { path, fate });
    }
    found
}

/// The JSON files that `tool` reads, or both with no selection. Codex reads
/// neither.
pub fn configs_for(tool: Option<Tool>) -> &'static [Config] {
    match tool {
        None | Some(Tool::ClaudeCode | Tool::CopilotCli) => &CONFIGS,
        Some(Tool::Codex) => &[],
    }
}

/// Whether a component of `path` under `root` is a link, the last one too. A
/// component that cannot be read counts as one, because the step then does not
/// know what it would remove.
pub fn through_a_link(root: &Path, path: &str) -> bool {
    let mut at = root.to_path_buf();
    path.split('/').any(|part| {
        at.push(part);
        std::fs::symlink_metadata(&at).map_or(true, |found| found.file_type().is_symlink())
    })
}

/// Remove the file at `path` under `root`, and then each directory above it
/// that is empty, up to the root.
///
/// # Errors
///
/// A reason, where the file cannot be removed. A directory that stays is no
/// error, because a directory that holds a file is never removed.
pub fn remove(root: &Path, path: &str) -> Result<(), String> {
    std::fs::remove_file(root.join(path))
        .map_err(|error| format!("cannot remove {path}: {error}"))?;
    let mut above = Path::new(path).parent();
    while let Some(directory) = above.filter(|directory| !directory.as_os_str().is_empty()) {
        // `remove_dir` refuses a directory that is not empty.
        if std::fs::remove_dir(root.join(directory)).is_err() {
            break;
        }
        above = directory.parent();
    }
    Ok(())
}
