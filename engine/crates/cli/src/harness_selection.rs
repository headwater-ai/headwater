// SPDX-License-Identifier: Apache-2.0
//! Which agent tool a repository uses, and what `headwater init --harness`
//! does with the copies that the tool does not read (#2575).
//!
//! **The selection is one top-level line of the consumer declaration**,
//! `harness: <tool>`. `init --harness` and `init --harness --check` both read
//! it, so a lint job repeats no flag. [`headwater_resolve::tool`] is the one
//! reader of the line. A resolve reads it too, where a projection names the
//! tools it is for, and [`owed`] says what a new selection then owes (#2791).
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
    classify, enables_the_plugin, files_for, files_of_any, holds_the_server, unreadable,
    without_hook_entries, Config, Found, CONFIGS, CONFIGS_OF_ANY, COPILOT_CONFIGS,
};
use headwater_resolve::package::CONSUMER;
use headwater_resolve::tool::{name_of, stated};
pub use headwater_resolve::tool::{Tool, KEY};
use headwater_yaml::Value;
use std::path::Path;

/// The key of the declaration that names the policy file of the adopter.
pub const POLICY_KEY: &str = "harness_policy";

/// The key of the declaration that states where the engine of the repository
/// comes from (HW-DR-0189). A hook entry prints its value where it finds no
/// engine.
pub const SOURCE_KEY: &str = "engine_source";

/// The most characters that a value of [`SOURCE_KEY`] holds.
pub const SOURCE_AT_MOST: usize = 200;

/// The characters that a value of [`SOURCE_KEY`] holds beside the letters and
/// the digits of ASCII. None of them needs an escape in a JSON string.
pub const SOURCE_MARKS: &str = "-_./:@+~#,()=?%& ";

/// What a hook entry reads of [`SOURCE_KEY`] in the text of a declaration.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SourceLine {
    /// No line opens with the key at the first column.
    Absent,
    /// The value that the entry prints.
    Value(String),
    /// The line is there and the entry prints no value of it, for this reason.
    Unquotable(String),
}

/// Read [`SOURCE_KEY`] in `text` the way a hook entry reads it with no engine.
///
/// This is `READ_SOURCE` of [`crate::harness`] in another language, step for
/// step, and a test runs both over one table. The entry has no YAML reader, so
/// it reads the first line that opens with the key at the first column, and
/// the step refuses a declaration where that reading and the loader differ.
pub fn source_line(text: &str) -> SourceLine {
    let open = format!("{SOURCE_KEY}:");
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    // A text that ends its last line has no line after that one.
    let mut lines = text
        .strip_suffix('\n')
        .unwrap_or(text)
        .split('\n')
        .map(|line| line.strip_suffix('\r').unwrap_or(line));
    let mut next = || lines.next();
    let value = loop {
        let Some(line) = next() else {
            return SourceLine::Absent;
        };
        if let Some(rest) = line.strip_prefix(&open) {
            match source_value(rest) {
                Ok(value) => break value,
                Err(why) => return SourceLine::Unquotable(why),
            }
        }
    };
    // A plain value goes on in a line that is indented, after any number of
    // empty lines and comments. The entry prints one line, so that value is
    // not one that it prints.
    while let Some(line) = next() {
        let content = line.trim_start_matches([' ', '\t']);
        if content.is_empty() || content.starts_with('#') {
            continue;
        }
        if line.starts_with([' ', '\t']) {
            return SourceLine::Unquotable(
                "has an indented line after it, which continues the value. Write the value on \
                 the line of the key"
                    .to_string(),
            );
        }
        break;
    }
    SourceLine::Value(value)
}

/// The value in what follows `engine_source:` on its line, or why a hook
/// entry prints none.
fn source_value(rest: &str) -> Result<String, String> {
    let none = || "holds no value".to_string();
    if rest.is_empty() {
        return Err(none());
    }
    if !rest.starts_with(' ') {
        return Err("has no space after its colon".to_string());
    }
    let rest = rest.trim_start_matches(' ');
    let after_a_comment = |text: &'_ str| -> usize { text.find(" #").unwrap_or(text.len()) };
    let value = match rest.chars().next() {
        None | Some('#') => return Err(none()),
        Some(quote @ ('"' | '\'')) => {
            let body = &rest[1..];
            let Some(end) = body.find(quote) else {
                return Err(
                    "opens a quote that its line does not close. Write the value on one line"
                        .to_string(),
                );
            };
            let after = &body[end + 1..];
            if after[..after_a_comment(after)].contains(|c: char| c != ' ') {
                return Err("holds text after its closing quote".to_string());
            }
            &body[..end]
        }
        Some(first) if first.is_ascii_alphanumeric() || "/._~(".contains(first) => {
            let value = rest[..after_a_comment(rest)].trim_end_matches(' ');
            if matches!(value, "~" | "null" | "Null" | "NULL") {
                return Err(none());
            }
            if value.contains(": ") || value.ends_with(':') {
                return Err(
                    "holds a colon before a space or at its end. Put the value in double quotes"
                        .to_string(),
                );
            }
            value
        }
        Some(first) => {
            return Err(format!(
                "opens with {first:?}. A value with no quotes opens with a letter, a digit, or \
                 one of `/._~(`, so put this one in double quotes"
            ))
        }
    };
    // Spaces alone are no value: an entry would end its line on them.
    if value.trim_matches(' ').is_empty() {
        return Err(none());
    }
    if let Some(other) = value
        .chars()
        .find(|c| !c.is_ascii_alphanumeric() && !SOURCE_MARKS.contains(*c))
    {
        return Err(format!("holds {other:?}"));
    }
    if value.len() > SOURCE_AT_MOST {
        return Err(format!("holds {} characters", value.len()));
    }
    Ok(value.to_string())
}

/// Refuse a declaration whose [`SOURCE_KEY`] a hook entry cannot print, or
/// reads as another text than the loader does.
///
/// The author of the line has an engine and the reader of the hook line has
/// none. So the step refuses here what the entry would answer with "this hook
/// cannot print that value", and what it would print from a line that is not
/// the key.
fn source_agrees(text: &str, value: Option<&Value>) -> Result<(), String> {
    let found = match (value, source_line(text)) {
        (None, SourceLine::Absent) => return Ok(()),
        (Some(Value::Scalar(scalar)), SourceLine::Value(line)) if scalar.text == line => {
            return Ok(())
        }
        (None, _) => format!(
            "is not a key of the top level, and a line of the file opens with `{SOURCE_KEY}:` \
             at the first column, which a hook entry reads as that key"
        ),
        (Some(Value::Scalar(_)), SourceLine::Unquotable(why)) => why,
        (Some(Value::Scalar(_)), SourceLine::Absent) => {
            "is not on a line that opens with the key at the first column".to_string()
        }
        (Some(Value::Scalar(scalar)), SourceLine::Value(line)) => format!(
            "holds `{}`, and a hook entry reads `{line}` on the line of the key",
            scalar.text
        ),
        (Some(other), _) => format!("holds {}", other.kind_name()),
    };
    Err(format!(
        "`{SOURCE_KEY}` in {CONSUMER} {found}, and it takes one line of text that a hook entry \
         can print: at most {SOURCE_AT_MOST} characters on the line of the key, each of them a \
         letter or a digit of ASCII, a space, or one of `{}`. Nothing was written",
        SOURCE_MARKS.trim_end()
    ))
}

/// The reader of one `--for` value. It lists the names that a refusal and the
/// completions of a shell print.
pub fn tool_parser() -> impl clap::builder::TypedValueParser<Value = Tool> {
    use clap::builder::TypedValueParser as _;
    clap::builder::PossibleValuesParser::new(Tool::ALL.map(Tool::name))
        .try_map(|name| Tool::named(&name).ok_or("no such agent tool"))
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
/// anything but one path under the repository, where its `engine_source` key
/// holds anything but one line that a hook entry can print, where the flag
/// names another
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
    let text = std::fs::read_to_string(path)
        .map_err(|error| format!("cannot read {CONSUMER}: {error}. Nothing was written"))?;
    source_agrees(&text, map.get(SOURCE_KEY).map(|node| &node.value))?;
    let policy = map
        .get(POLICY_KEY)
        .map(|node| policy(&node.value))
        .transpose()?;
    match stated(map) {
        Ok(tool) => Ok((tool, policy)),
        Err(why) => Err(format!("`{KEY}` in {CONSUMER} {why}. Nothing was written")),
    }
}

/// The line that names the two commands which a selection owes, where the lock
/// keeps projections for another tool than `tool` (#2791). `None` where the
/// lock names no tool, and where there is no lock that reads: the next command
/// that needs one says so.
pub fn owed(root: &Path, tool: Option<Tool>) -> Option<String> {
    let text = std::fs::read_to_string(root.join(headwater_lock::LOCK)).ok()?;
    let then = headwater_lock::read(&text).ok()?.harness?;
    (then != name_of(tool)).then(|| {
        format!(
            "the rule files of this repository are still for the earlier selection (`{then}`): \
             run `headwater taxonomy resolve` and `headwater generate`"
        )
    })
}

/// The path that the value of `harness_policy` holds.
///
/// The step writes the path into a code span of a skill, and a session then
/// opens that path from the repository root. So the value is one scalar that
/// names a file under the root: not empty and not spaces alone, not absolute,
/// not under a home folder, not a URL, not a folder, with no `..` part, and
/// with no backtick and no control character, either of which would end the
/// code span or the line. It also has no space in front or behind, which would
/// hide the rest of the path from the tests after it, and no first part that a
/// shell reads as a variable, `$NAME` (#2683) or the `%NAME%` of Windows
/// (#2758). A space is refused and not trimmed,
/// because a trim would write a path that the author did not.
///
/// Each test reads the text of the value and nothing else (#2661). The step
/// never opens the file and never tests that it exists (HW-DR-0188), so a
/// folder is a value whose last part is empty or is `.`, and `docs` passes
/// where `docs` is a folder on the disk. A path that a symlink leads out of
/// the root passes too.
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
            // One part that only starts with `$` is a legal name too.
            // `%NAME%` closes its name, so it is a variable with no part
            // after it too. `%draft.md` and `%%` hold no name between two.
            let variable = (first.starts_with('$') && last.is_some())
                || first
                    .strip_prefix('%')
                    .and_then(|rest| rest.find('%'))
                    .is_some_and(|name| name > 0);
            let folder = matches!(last.unwrap_or(first), "" | ".");
            if text.trim().is_empty() || null {
                "holds no value".to_string()
            } else if text.chars().any(char::is_control) {
                "holds a line break or another control character".to_string()
            } else if text.contains('`') {
                format!("holds a backtick in {text:?}")
            } else if text != text.trim() {
                format!("holds a space in front or behind in {text:?}")
            } else if text.starts_with(['/', '\\']) || drive {
                format!("holds the absolute path `{text}`")
            } else if url(text) {
                format!("holds the URL `{text}`")
            } else if home {
                format!("holds `{text}`, which a shell reads as a path under a home folder")
            } else if variable {
                format!("holds `{text}`, which opens with a shell variable")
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
    /// The step takes this many hook entries out of the settings file, or out
    /// of the hook file of the Copilot CLI, and writes the rest. It removes
    /// the file where nothing is left.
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

    /// [`LeftOut::line`] of a check where the repository enables the plugin. The
    /// run that removes the copy would also write the set, so no line names it.
    fn line_beside_the_plugin(&self) -> String {
        let path = &self.path;
        let needs = "and a repository that enables the plugin does not need";
        match &self.fate {
            Fate::Kept(_) => self.line(true),
            Fate::Removed => format!("{path} is there, {needs} it: delete it by hand"),
            Fate::Without(1, _) => {
                format!("{path} holds the hook entry of the step, {needs} it: delete it by hand")
            }
            Fate::Without(count, _) => format!(
                "{path} holds the {count} hook entries of the step, {needs} them: delete them by \
                 hand"
            ),
        }
    }

    /// The path, where [`LeftOut::carry_out`] writes a file there.
    pub fn written(&self) -> Option<&str> {
        matches!(self.fate, Fate::Without(_, Some(_))).then_some(self.path.as_str())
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

/// What is left of the JSON file at `path` once the step takes its hook
/// entries out, where `left` holds that file. The inner `None` is a file of
/// which nothing is left.
///
/// The path decides, and not the fate alone: under `codex` both the settings
/// file and the hook file of the Copilot CLI can lose their entries in one run.
pub fn rest_of<'a>(left: &'a [LeftOut], path: &str) -> Option<Option<&'a [u8]>> {
    left.iter().find_map(|copy| match &copy.fate {
        Fate::Without(_, rest) if copy.path == path => Some(rest.as_deref().map(str::as_bytes)),
        _ => None,
    })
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
/// and so does the hook file of the Copilot CLI. An MCP server entry stays.
/// Where one of the two is a link to the other, the one file keeps its
/// entries under every selection. The same is so where one of the two and
/// `.mcp.json` are one file (#2717).
/// [`crate::harness_retired`] decides the scripts of an earlier release, with
/// a selection or without one.
///
/// **A copy is every path that some selection writes** and that `tool` does
/// not hold ([`files_of_any`], [`CONFIGS_OF_ANY`]). So `copilot-cli` takes the
/// agent and the hook entries out of `.claude/`, and each other selection
/// takes them out of `.github/` (#2692). With no selection, nothing is a copy.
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
    for file in files_of_any(policy) {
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
    // The JSON files of the selection, each where its path leads. The settings
    // file can be a link to the hook file of the Copilot CLI, or the other way
    // round, and the step then merged its entries into the one file there is.
    let merged: Vec<std::path::PathBuf> = configs
        .iter()
        .filter_map(|config| root.join(config.path()).canonicalize().ok())
        .collect();
    for config in CONFIGS_OF_ANY
        .iter()
        .filter(|config| !configs.contains(config))
    {
        let path = config.path().to_string();
        let bytes = match crate::harness::read(root, &path) {
            Ok(None) => continue,
            // As above: a regular file where a directory of the path goes.
            Err(_) if crate::harness::blocked(root, &path).is_some() => continue,
            // What the file holds is not known, so it is named always (#2604).
            Err(why) => {
                let fate = Fate::Kept(why);
                found.push(LeftOut { path, fate });
                continue;
            }
            Ok(Some(bytes)) => bytes,
        };
        let at = root.join(&path).canonicalize().ok();
        let aliased = at.as_ref().is_some_and(|at| merged.contains(at));
        // Another JSON path of the step is a link to this file. `codex` selects
        // neither file, so nothing is merged there, and the entries still stay:
        // the step takes nothing out of a file that a link names (#2692).
        // Two paths with no link in them never lead to one file, so the other
        // path is the link.
        let linked = at.as_ref().is_some_and(|at| {
            CONFIGS_OF_ANY
                .iter()
                .map(|other| other.path())
                .filter(|other| *other != path)
                .any(|other| root.join(other).canonicalize().ok().as_ref() == Some(at))
        });
        if let Some(why) = crate::harness::unreadable(&bytes) {
            if can_hold_an_entry(&bytes) {
                let fate = Fate::Kept(why);
                found.push(LeftOut { path, fate });
            }
            continue;
        }
        let fate = match config {
            Config::Settings | Config::Hooks => match without_hook_entries(*config, &bytes) {
                None => continue,
                Some(_) if through_a_link(root, &path) => {
                    Fate::Kept("the path goes through a symbolic link".to_string())
                }
                Some(_) if aliased => {
                    Fate::Kept("a selected path leads to the same file".to_string())
                }
                Some(_) if linked => {
                    Fate::Kept("a path that is a symbolic link leads to the same file".to_string())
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

/// Whether a JSON file that the step cannot read has the text of an entry that
/// a release wrote (#2909). Each entry names `headwater`, but for the hook
/// entries of 0.7.0 to 0.16.1, which called a script and printed this message.
fn can_hold_an_entry(bytes: &[u8]) -> bool {
    let text = String::from_utf8_lossy(bytes);
    text.contains("headwater") || text.contains("hook script not found: ")
}

/// The JSON files that the step writes for `tool`, or the two of Claude Code
/// with no selection. The Copilot CLI gets its hook entries in a hook file of
/// its own in place of the settings file (#2692). Codex reads neither.
pub fn configs_for(tool: Option<Tool>) -> &'static [Config] {
    match tool {
        None | Some(Tool::ClaudeCode) => &CONFIGS,
        Some(Tool::CopilotCli) => &COPILOT_CONFIGS,
        Some(Tool::Codex) => &[],
    }
}

/// What a check found in a repository, each path relative to its root.
pub struct Checked<'a> {
    /// How many files the selection holds.
    pub total: usize,
    /// [`Selection::of`].
    pub of: &'a str,
    /// Each path that a run would write, with the words that say why.
    pub writes: Vec<(&'a str, &'a str)>,
    /// Each path that a run would refuse, with the reason of a JSON file.
    pub foreign: &'a [(String, Option<String>)],
    /// The copies that the selection leaves out.
    pub left: &'a [LeftOut],
    /// The scripts of an earlier release.
    pub retired: &'a crate::harness_retired::Plan,
}

/// The two streams of a check, one line to an entry. It fails where `errors`
/// holds a line.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Said {
    pub lines: Vec<String>,
    pub errors: Vec<String>,
}

/// The committed settings file of the Copilot CLI, which reads that of Claude
/// Code too. The step never writes it, so it is no [`Config`].
const COPILOT_SETTINGS: &str = ".github/copilot/settings.json";

/// The committed settings files that enable the plugin, and none where the
/// repository does not enable it (#3005).
///
/// One `true` is enough. A file that is absent, that does not read, or that
/// holds another value does not hide the `true` of the other file.
fn enabling_files(root: &Path) -> Vec<&'static str> {
    [Config::Settings.path(), COPILOT_SETTINGS]
        .into_iter()
        .filter(|path| {
            let held = crate::harness::read(root, path).ok().flatten();
            held.is_some_and(|held| enables_the_plugin(&held))
        })
        .collect()
}

/// What `--check` says where the repository enables the plugin, or `None` where
/// it does not and the check says what it says of each other repository (#2987).
///
/// A repository that enables the plugin needs no committed file, so a path that
/// is absent is no finding, and neither is a JSON file that holds nothing of
/// the step. A copy that is there is judged as in each other repository. No
/// line advises `headwater init --harness`, which would write the whole set
/// beside the plugin.
///
/// Codex reads no plugin, so a repository that selects it needs its files.
pub fn beside_the_plugin(root: &Path, tool: Option<Tool>, found: &Checked<'_>) -> Option<Said> {
    let bytes = |path: &str| crate::harness::read(root, path).ok().flatten();
    let enabling = enabling_files(root);
    if tool == Some(Tool::Codex) || enabling.is_empty() {
        return None;
    }
    let is_there = |path: &str| {
        let Some(held) = bytes(path) else {
            return false;
        };
        let Some(&config) = CONFIGS_OF_ANY.iter().find(|config| config.path() == path) else {
            return true;
        };
        let holds = match config {
            Config::Mcp => holds_the_server(&held),
            Config::Settings | Config::Hooks => without_hook_entries(config, &held).is_some(),
        };
        holds || unreadable(&held).is_some()
    };
    let mut said = Said::default();
    let mut absent = 0;
    for (path, state) in &found.writes {
        if is_there(path) {
            said.errors.push(format!("{path} {state}"));
        } else {
            absent += 1;
        }
    }
    for (path, why) in found.foreign {
        if is_there(path) {
            said.errors.push(foreign_line(path, why.as_deref()));
        } else {
            absent += 1;
        }
    }
    let scripts = found.retired.removes.iter();
    said.errors
        .extend(scripts.map(|path| format!("{path} is a hook script of an earlier release")));
    said.errors.extend(found.retired.refused.iter().cloned());
    let Checked { total, of, .. } = found;
    let left = found.left.iter().map(LeftOut::line_beside_the_plugin);
    said.lines.extend(left);
    if absent > 0 {
        said.lines.push(format!(
            "{absent} of the {total} files of the harness set{of} are absent or hold no entry of \
             the step, and this check does not judge them: a repository that enables the plugin \
             needs none of them"
        ));
    } else if said.errors.is_empty() {
        said.lines.push(holds_the_set(*total, of));
    }
    said.lines.push(format!(
        "the repository enables the plugin `headwater` in {}. This check cannot see an installed \
         plugin: `headwater init --harness --check --plugin <dir>` checks the folder that you keep",
        enabling.join(" and ")
    ));
    if tool != Some(Tool::CopilotCli) && enabling == [COPILOT_SETTINGS] {
        said.lines.push(format!(
            "Claude Code does not read {COPILOT_SETTINGS}: to enable the plugin there too, add \
             the same member to {}",
            Config::Settings.path()
        ));
    }
    if !said.errors.is_empty() {
        said.errors.push(
            "a repository uses the committed files or the plugin. To keep the plugin, delete by \
             hand each committed copy, and each hook entry and server of the step"
                .to_string(),
        );
    }
    Some(said)
}

/// The line of a check that found each file right.
pub fn holds_the_set(total: usize, of: &str) -> String {
    format!("the {total} files of the harness set{of} hold the bytes of this release")
}

/// The line of a check for a path that a run would refuse.
pub fn foreign_line(path: &str, why: Option<&str>) -> String {
    match why {
        Some(why) => format!("{path} cannot take the entries of this release, because {why}"),
        None => format!("{path} differs from this release, and the step did not write it"),
    }
}

/// The line for a `lib.local.sh` that the hooks of the selection do not read,
/// or `None` where there is no such file.
///
/// Under `copilot-cli` the entry and the verb read the file beside the hook
/// file, and never the one in the folder of Claude Code (#2692). No release
/// writes, moves or removes that file, so the step says where the hooks read
/// and leaves the rest to its owner. The line prints while the file is there.
pub fn local_file_not_read(root: &Path, tool: Option<Tool>) -> Option<String> {
    if tool != Some(Tool::CopilotCli) {
        return None;
    }
    let (old, new) = (
        format!("{}/lib.local.sh", crate::harness::local_folder(None)),
        format!(
            "{}/lib.local.sh",
            crate::harness::local_folder(Some(Tool::CopilotCli.name()))
        ),
    );
    root.join(&old).is_file().then(|| {
        format!(
            "{old} is there, and the hooks of `{}` do not read it: they read {new}. The step \
             moves no file of yours, so put what it defines there",
            Tool::CopilotCli.name()
        )
    })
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

#[cfg(test)]
mod tests {
    use super::*;

    /// The value of `key` in a declaration of one line, as the loader reads it.
    fn loaded(declaration: &str, key: &str) -> Value {
        let node = headwater_yaml::load(declaration).expect("loads");
        let map = node.value.as_map().expect("a mapping");
        map.get(key).expect("the key").value.clone()
    }

    /// The loader of this engine refuses each declaration that it and a hook
    /// entry could read in two ways, so no run of the step reaches these arms.
    /// They are held here, because a loader that accepts more must not let a
    /// hook print a line that is not the key.
    #[test]
    fn the_step_refuses_a_key_that_the_loader_and_an_entry_read_in_two_ways() {
        let stated = loaded("engine_source: https://x.example/hw\n", SOURCE_KEY);
        let text = "engine_source: https://x.example/hw\n";
        assert_eq!(source_agrees(text, Some(&stated)), Ok(()));
        assert_eq!(source_agrees("taxonomy: a\n", None), Ok(()));

        // The loader reads another text than the line holds.
        let other = loaded("engine_source: https://y.example/hw\n", SOURCE_KEY);
        let why = source_agrees(text, Some(&other)).expect_err("two texts");
        assert!(
            why.contains(
                "holds `https://y.example/hw`, and a hook entry reads `https://x.example/hw`"
            ),
            "{why}"
        );
        // A line at the first column that is no key of the mapping.
        let why = source_agrees(text, None).expect_err("a line and no key");
        assert!(why.contains("is not a key of the top level"), "{why}");
        let why = source_agrees("engine_source: a\"b\n", None).expect_err("a line and no key");
        assert!(why.contains("is not a key of the top level"), "{why}");
        // A key that is on no line an entry reads.
        let why = source_agrees("{engine_source: a}\n", Some(&stated)).expect_err("no line");
        assert!(
            why.contains("is not on a line that opens with the key"),
            "{why}"
        );
        for why in [&why, &source_agrees(text, None).expect_err("refused")] {
            assert!(
                why.starts_with("`engine_source` in .headwater/taxonomy.yml "),
                "{why}"
            );
            assert!(why.ends_with("Nothing was written"), "{why}");
        }
    }

    /// What a hook entry reads on lines that the loader of this engine does
    /// not load, so only this reader says why.
    #[test]
    fn a_line_that_the_loader_refuses_is_still_read_as_an_entry_reads_it() {
        let unquotable = |text: &str| match source_line(text) {
            SourceLine::Unquotable(why) => why,
            other => panic!("{text:?} reads as {other:?}"),
        };
        assert_eq!(
            unquotable("engine_source:a\n"),
            "has no space after its colon"
        );
        assert_eq!(
            unquotable("engine_source:\ta\n"),
            "has no space after its colon"
        );
        assert_eq!(
            unquotable("engine_source: \"a\" b\n"),
            "holds text after its closing quote"
        );
        assert_eq!(
            unquotable("engine_source: 'a'#b\n"),
            "holds text after its closing quote"
        );
        assert!(unquotable("engine_source: @a\n").starts_with("opens with '@'"));
        assert_eq!(unquotable("engine_source: \"   \"\n"), "holds no value");
        assert_eq!(unquotable("engine_source: ' '\n"), "holds no value");
        assert!(unquotable("engine_source: a: b\n").starts_with("holds a colon"));
        assert!(unquotable("engine_source: a:\n").starts_with("holds a colon"));
        // A comment after a pair of quotes, and spaces alone, are no text.
        for text in [
            "engine_source: \"a\"\n",
            "engine_source: \"a\"   \n",
            "engine_source: \"a\" # b\n",
            "engine_source: 'a'  #b",
            "\u{feff}engine_source: a\r\n",
            "x: 1\r\nengine_source: a  # b\r\n\r\n# c\r\ny: 2\r\n",
        ] {
            assert_eq!(source_line(text), SourceLine::Value("a".into()), "{text:?}");
        }
        // The first line with the key decides, and a mark on a later line is
        // no mark.
        assert_eq!(
            source_line("engine_source: a\nengine_source: \"\n"),
            SourceLine::Value("a".into())
        );
        assert_eq!(
            source_line("x: 1\n\u{feff}engine_source: a\n"),
            SourceLine::Absent
        );
        assert_eq!(source_line(""), SourceLine::Absent);
    }
}
