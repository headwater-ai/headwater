// SPDX-License-Identifier: Apache-2.0
//! The agent support that `headwater init --harness` writes, compiled in.
//!
//! **The set is text in the binary, and the binary writes it out.** An
//! adopter receives the engine and nothing else, so a skill that lived in the
//! checkout of the repository that maintains this engine reached no adopter.
//! Each file is read here with `include_str!`, the way the meta-schema is, so
//! one release of the binary and one version of the set are the same thing.
//! Two lines of the declaration are the other inputs of [`Member::rendered`]:
//! where one names a policy file, that path goes into one member (#2612), and
//! where one selects the Copilot CLI, the agent has no `effort` (#2553).
//!
//! **No file of the set names the corpus that maintains this engine.** A skill
//! that cites one of its decisions, a path under its `docs/`, or a kind that
//! only its package declares sends an adopter's agent after a file the
//! adopter does not have. [`foreign`] is the list of what a shipped file must
//! not hold, and the unit tests below hold every member to it.
//!
//! **The last line records that the step wrote the file.** It carries the
//! digest of every byte before it, so a later release can tell a file it may
//! replace from a file somebody edited. [`classify`] is that decision, and
//! `docs/interfaces/headwater-init.md` states it under "The harness step".
//!
//! **A JSON file carries no record, so the step merges into it.** The hook
//! entries in `.claude/settings.json` and the server in `.mcp.json` sit beside
//! entries the adopter wrote. A repository that selects the Copilot CLI alone
//! holds the hook entries in `.github/hooks/headwater.json` instead (#2692). [`merge`] adds each entry the file lacks, and it
//! changes one entry only: one whose command is, byte for byte, the command an
//! earlier release wrote. [`crate::harness_retired`] decides what becomes of
//! the scripts those commands called.

use crate::harness_engines;
use crate::harness_selection::Tool;

/// What a member is, which decides where a harness looks for it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Form {
    /// A `SKILL.md` under a directory named for the skill.
    Skill,
    /// An agent definition, one file named for the agent.
    Agent,
}

/// One file of the set, as the binary carries it.
#[derive(Debug, Clone, Copy)]
pub struct Member {
    /// The name the harness addresses it by, and the `name` of its front matter.
    pub name: &'static str,
    /// A skill or an agent.
    pub form: Form,
    /// The text, before the line that records the install.
    pub text: &'static str,
}

/// The shipped skills and agent. The hooks are no files of the set:
/// `headwater hook` answers them, and [`HOOK_ENTRIES`] call it.
pub const SET: [Member; 5] = [
    Member {
        name: "headwater-orient",
        form: Form::Skill,
        text: include_str!("../harness/skills/headwater-orient/SKILL.md"),
    },
    Member {
        name: "headwater-authoring",
        form: Form::Skill,
        text: include_str!("../harness/skills/headwater-authoring/SKILL.md"),
    },
    Member {
        name: "headwater-taxonomy",
        form: Form::Skill,
        text: include_str!("../harness/skills/headwater-taxonomy/SKILL.md"),
    },
    Member {
        name: "headwater-sweep",
        form: Form::Skill,
        text: include_str!("../harness/skills/headwater-sweep/SKILL.md"),
    },
    Member {
        name: "headwater-maintainer",
        form: Form::Agent,
        text: include_str!("../harness/agents/headwater-maintainer.md"),
    },
];

impl Member {
    /// Every path, relative to the repository root, that `tool` reads this
    /// member from, and with no tool every path that a harness of [harness support](../../../../docs/spec/harness-support.md)
    /// reads it from.
    ///
    /// Claude Code reads `.claude/`. Codex reads `.agents/skills/` and neither
    /// the agent file nor the hooks. The Copilot CLI reads all of these, and
    /// it searches `.agents/skills/` before `.claude/skills/`. So its one copy
    /// of a skill is the first it finds, and no older copy can win over it.
    ///
    /// The agent of a repository that selects the Copilot CLI alone goes to
    /// `.github/agents/<name>.agent.md`, the path that this tool documents as
    /// its own, and such a repository gets no file under `.claude/` (#2692).
    /// With no tool, the agent has the one path of Claude Code and never that
    /// one: a repository that selects nothing gets no file under `.github/`.
    pub fn paths(&self, tool: Option<Tool>) -> Vec<String> {
        match (self.form, tool) {
            (Form::Skill, None) => [Tool::ClaudeCode, Tool::Codex]
                .into_iter()
                .flat_map(|tool| self.paths(Some(tool)))
                .collect(),
            (Form::Skill, Some(Tool::ClaudeCode)) => {
                vec![format!(".claude/skills/{}/SKILL.md", self.name)]
            }
            (Form::Skill, Some(Tool::CopilotCli | Tool::Codex)) => {
                vec![format!(".agents/skills/{}/SKILL.md", self.name)]
            }
            (Form::Agent, Some(Tool::Codex)) => Vec::new(),
            (Form::Agent, Some(Tool::CopilotCli)) => {
                vec![format!(".github/agents/{}.agent.md", self.name)]
            }
            (Form::Agent, None | Some(Tool::ClaudeCode)) => {
                vec![format!(".claude/agents/{}.md", self.name)]
            }
        }
    }
}

/// The opening of the line that records the install, up to the digest.
const RECORD_OPEN: &str = "<!-- installed by headwater init --harness, digest ";
/// The close of that line.
const RECORD_CLOSE: &str = " -->";

/// The bytes the step writes for a member: its text, and the record line.
pub fn installed(text: &str) -> String {
    format!(
        "{text}{RECORD_OPEN}{}{RECORD_CLOSE}\n",
        headwater_hash::digest(text.as_bytes())
    )
}

/// One path the step writes, and the bytes it writes there.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct File {
    /// Relative to the repository root.
    pub path: String,
    /// What [`installed`] makes of the member.
    pub bytes: String,
}

/// The member whose text names the policy file of the adopter.
pub const POLICY_MEMBER: &str = "headwater-orient";

/// The two places of [`POLICY_MEMBER`] that say what a departure from a
/// governing document owes. Each is the end of a paragraph, and the block of
/// [`policy_block`] goes after it as a paragraph of its own.
///
/// The step finds each place by these words, so a test of this module fails
/// when the shipped text does not hold each of them once. An edit of the
/// skill cannot then drop the reference in silence.
pub const POLICY_ANCHORS: [&str; 2] = [
    "In your final answer, say that the change departs from that document.\n",
    "A comment in a file that cites a document is not the document.\n",
];

/// The words that open the block of [`policy_block`], up to the path.
const POLICY_OPEN: &str = "This repository states its policy for such a change in `";

/// The paragraph that names the policy file at `path`, with the empty line
/// that goes before it.
///
/// It gives the path and nothing of the file. The engine never opens the
/// file, so no edit of its content moves a byte of the set (#2612).
pub fn policy_block(path: &str) -> String {
    format!(
        "\n{POLICY_OPEN}{path}`. Read that file before you decide what a departure from a \
         governing document owes.\n"
    )
}

/// `text` with the block of [`policy_block`] after each of
/// [`POLICY_ANCHORS`]. Every other byte stays.
pub fn with_policy(text: &str, path: &str) -> String {
    let block = policy_block(path);
    POLICY_ANCHORS
        .iter()
        .fold(text.to_string(), |text, anchor| {
            text.replacen(anchor, &format!("{anchor}{block}"), 1)
        })
}

/// Whether a copy on disk names a policy file, whatever its path.
pub fn names_a_policy(existing: &[u8]) -> bool {
    String::from_utf8_lossy(existing).contains(POLICY_OPEN)
}

/// What the step says of a copy at `path` that [`classify`] reads as
/// [`Found::Earlier`]: the words of `--check` after the path, and the line
/// of a run that wrote over it.
///
/// A copy that this release wrote for another value of `harness_policy`, or
/// for none, is no earlier release, so the words say what the copy lacks or
/// holds. `existing` is the bytes of the copy, and `policy` is the path that
/// the declaration names now.
pub fn earlier(
    path: &str,
    existing: Option<&[u8]>,
    policy: Option<&str>,
) -> (&'static str, String) {
    let names = existing.is_some_and(names_a_policy);
    let takes = path.contains(&format!("/{POLICY_MEMBER}/"));
    match (policy, names) {
        (Some(_), false) if takes => (
            "lacks the reference to the policy file that `harness_policy` names",
            format!("wrote {path} with the reference to the policy file"),
        ),
        (None, true) => (
            "holds a reference to a policy file, and the declaration names none",
            format!("wrote {path} without the reference to a policy file"),
        ),
        (Some(_), true) => (
            "holds an earlier release, or the reference to another policy file",
            format!(
                "wrote {path} over the copy an earlier release wrote, or one that names another \
                 policy file"
            ),
        ),
        _ => (
            "holds an earlier release",
            format!("wrote {path} over the copy an earlier release wrote"),
        ),
    }
}

/// The two texts of the agent that speak of `effort`: the member of the front
/// matter, and the sentence of its comment. Claude Code alone reads the
/// member, and the Copilot CLI prints a warning for it at each start, so the
/// copy of the Copilot CLI holds neither of them (#2553).
///
/// The step takes each one out by these words, so a test of this module fails
/// when the shipped text does not hold each of them once. An edit of the
/// agent cannot then bring the member back in silence.
const EFFORT_TEXTS: [&str; 2] = [
    "effort: medium\n",
    " Claude Code\n# alone reads `effort`, and the Copilot CLI ignores it with one warning (#2455).",
];

impl Member {
    /// The text the step writes for this member under the selection `tool`,
    /// before the record line. The agent of the Copilot CLI goes without
    /// [`EFFORT_TEXTS`]. `policy` is the path that the declaration names, and
    /// it reaches the text of [`POLICY_MEMBER`] alone.
    pub fn rendered(
        &self,
        tool: Option<Tool>,
        policy: Option<&str>,
    ) -> std::borrow::Cow<'static, str> {
        match (self.form, tool, policy) {
            (Form::Agent, Some(Tool::CopilotCli), _) => EFFORT_TEXTS
                .iter()
                .fold(self.text.to_string(), |text, gone| {
                    text.replacen(gone, "", 1)
                })
                .into(),
            (_, _, Some(path)) if self.name == POLICY_MEMBER => with_policy(self.text, path).into(),
            _ => self.text.into(),
        }
    }
}

/// Every file of the set, in the order of [`SET`], for a repository that
/// names no tool and no policy file.
pub fn files() -> Vec<File> {
    files_for(None, None)
}

/// The files of the set that `tool` reads, and every one with no tool.
/// `policy` is the path of the policy file that the declaration names.
pub fn files_for(tool: Option<Tool>, policy: Option<&str>) -> Vec<File> {
    SET.iter()
        .flat_map(|member| {
            let bytes = installed(&member.rendered(tool, policy));
            member.paths(tool).into_iter().map(move |path| File {
                path,
                bytes: bytes.clone(),
            })
        })
        .collect()
}

/// Every file that some selection writes, each path one time: the files of no
/// selection, and then the files that one tool alone holds.
///
/// A selection leaves out each of these that it does not hold. The files of
/// no selection are not all of them, because the agent of the Copilot CLI has
/// a path that no other selection writes.
pub fn files_of_any(policy: Option<&str>) -> Vec<File> {
    let mut every = files_for(None, policy);
    for tool in [Tool::ClaudeCode, Tool::CopilotCli, Tool::Codex] {
        for file in files_for(Some(tool), policy) {
            if !every.iter().any(|other| other.path == file.path) {
                every.push(file);
            }
        }
    }
    every
}

/// What the step found at one path.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Found {
    /// No file is there, so the step writes one.
    Absent,
    /// The bytes of this release are there, so the step writes nothing.
    Current,
    /// An earlier release wrote the file and nobody edited it, so the step
    /// writes this release over it.
    Earlier,
    /// Somebody edited the file, or something else wrote it, so the step
    /// refuses.
    Foreign,
}

/// The bytes at `path` under `root`, `None` where no file is there, and a
/// refusal where the path cannot be read for any other reason.
///
/// A path under a regular file is not absent. Linux answers a read of it with
/// "not a directory". Windows answers with "path not found", which Rust reads
/// as `NotFound`, the kind an absent file has. So where the read finds
/// nothing, [`blocked`] asks whether a leading part of the path is a file.
/// Without that, the step read `.agents/skills/…` as absent under a file
/// `.agents`, wrote `.claude/` first, and then failed to make the directory.
pub fn read(root: &std::path::Path, path: &str) -> Result<Option<Vec<u8>>, String> {
    match std::fs::read(root.join(path)) {
        Ok(bytes) => Ok(Some(bytes)),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => match blocked(root, path) {
            Some(file) => Err(format!("cannot read {path}: {file} is not a directory")),
            None => Ok(None),
        },
        Err(error) => Err(format!("cannot read {path}: {error}")),
    }
}

/// The first leading part of `path`, which is spelled with `/`, that is there
/// under `root` and is not a directory.
pub fn blocked(root: &std::path::Path, path: &str) -> Option<String> {
    path.match_indices('/')
        .map(|(at, _)| &path[..at])
        .find(|leading| std::fs::metadata(root.join(leading)).is_ok_and(|found| !found.is_dir()))
        .map(str::to_string)
}

/// Decide one path from the bytes already there.
///
/// A file is the step's own only where its last line is the record and the
/// digest in the record is the digest of every byte before that line. An
/// edit anywhere above the record moves that digest, and a file with no
/// record was never the step's.
///
/// The step writes `\n` line endings. Git checks a file out with `\r\n` in
/// their place under `core.autocrlf=true`, so the decision reads every
/// `\r\n` of the bytes found as `\n` before it compares them. A `\r` that
/// ends no line is a changed byte and stays one.
pub fn classify(existing: Option<&[u8]>, current: &str) -> Found {
    let Some(existing) = existing else {
        return Found::Absent;
    };
    let read_as_lf = headwater_hash::lf(existing);
    let existing = &*read_as_lf;
    if existing == current.as_bytes() {
        return Found::Current;
    }
    match recorded(existing, RECORD_OPEN, RECORD_CLOSE) {
        Some(true) => Found::Earlier,
        _ => Found::Foreign,
    }
}

/// Whether nobody edited a file that [`installed`] made, and `None` where the
/// file is not one. It reads each `\r\n` as `\n`.
pub fn installed_as(existing: &[u8]) -> Option<bool> {
    recorded(&headwater_hash::lf(existing), RECORD_OPEN, RECORD_CLOSE)
}

/// Whether the last line of `bytes`, which hold `\n` line endings, is a record
/// between `open` and `close` that agrees with every byte before it. `None`
/// where the last line is no record.
pub fn recorded(bytes: &[u8], open: &str, close: &str) -> Option<bool> {
    let text = std::str::from_utf8(bytes).ok()?;
    let body = text.strip_suffix('\n')?;
    let start = body.rfind('\n').map_or(0, |at| at + 1);
    let (above, last) = body.split_at(start);
    let digest = last.strip_prefix(open)?.strip_suffix(close)?;
    Some(digest == headwater_hash::digest(above.as_bytes()))
}

/// One hook entry that the step adds to `.claude/settings.json`, or to
/// `.github/hooks/headwater.json` for a repository that selects the Copilot
/// CLI alone.
#[derive(Debug, Clone, Copy)]
pub struct HookEntry {
    /// The event of Claude Code the entry answers.
    pub event: &'static str,
    /// The tool names the entry matches, where the event takes a matcher.
    pub matcher: Option<&'static str>,
    /// The moment of `headwater hook` that the entry calls.
    pub hook: &'static str,
    /// The seconds Claude Code waits for the hook.
    pub timeout: u32,
}

/// The hook entries, in the order a fresh `.claude/settings.json` holds them.
/// A fresh `.github/hooks/headwater.json` holds the same entries in that order.
pub const HOOK_ENTRIES: [HookEntry; 7] = [
    HookEntry {
        event: "UserPromptSubmit",
        matcher: None,
        hook: "intent",
        timeout: 15,
    },
    HookEntry {
        event: "PreToolUse",
        matcher: Some("Write|Edit"),
        hook: "write",
        timeout: 15,
    },
    HookEntry {
        event: "PreToolUse",
        matcher: Some("Write|Edit"),
        hook: "touch",
        timeout: 15,
    },
    HookEntry {
        event: "PreToolUse",
        matcher: Some("Read"),
        hook: "read",
        timeout: 15,
    },
    HookEntry {
        event: "PostToolUse",
        matcher: Some("Write|Edit"),
        hook: "write",
        timeout: 15,
    },
    HookEntry {
        event: "Stop",
        matcher: None,
        hook: "review",
        timeout: 120,
    },
    HookEntry {
        event: "SessionStart",
        matcher: None,
        hook: SESSION,
        timeout: 15,
    },
];

/// The `hook` of the one entry that calls no moment of `headwater hook`. It
/// runs on `SessionStart`, and it says in one line that no engine was found.
/// An engine with no such moment could answer 2 to a call, which blocks, so
/// the entry finds the engine and never calls it.
pub const SESSION: &str = "session";

/// Where an entry runs, which decides the directory that can hold
/// `lib.local.sh` and what comes before the call.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Place<'a> {
    /// An entry that a repository commits in `.claude/settings.json`.
    Repository,
    /// An entry that a repository commits in `.github/hooks/headwater.json`,
    /// which is a repository that selects the Copilot CLI alone. It names no
    /// folder of another tool (#2692).
    Copilot,
    /// An entry of the agent plugin that the engine of this version writes.
    Plugin(&'a str),
}

impl Place<'_> {
    /// The directory that can hold `lib.local.sh`, as `sh` spells it in double
    /// quotes. The plugin never names the project, whose files can come from
    /// anybody.
    fn hooks(self) -> &'static str {
        match self {
            Place::Repository => "${CLAUDE_PROJECT_DIR:-.}/.claude/hooks",
            Place::Copilot => "${CLAUDE_PROJECT_DIR:-.}/.github/hooks",
            Place::Plugin(_) => "$CLAUDE_PLUGIN_ROOT/hooks",
        }
    }

    /// What the entry puts before the call of the verb for the folder that it
    /// read. The settings form and the plugin put nothing, and the verb of a
    /// repository then reads `.claude/hooks`. The value is the name of a tool
    /// and never a path: it selects one of two folders that the engine names.
    fn with(self) -> String {
        match self {
            Place::Copilot => format!("{FOR}={COPILOT} "),
            Place::Repository | Place::Plugin(_) => String::new(),
        }
    }

    /// How an entry of this place calls the verb for `moment`, where the lines
    /// of the entry name `event`. The verb names [`BEFORE`] with no word of the
    /// entry, so an entry sets [`EVENT`] for [`AFTER`] alone, and each other
    /// entry is the text of the releases before #2890.
    fn call(self, moment: &str, event: &str) -> String {
        let mut with = self.with();
        if event == AFTER {
            with.push_str(&format!("{EVENT}={AFTER} "));
        }
        CALL.replace("WITH", &with).replace("MOMENT", moment)
    }
}

/// The variable that the entry of a hook file of the Copilot CLI sets on its
/// call of the verb, and the one value that the verb reads there.
pub const FOR: &str = "HEADWATER_HOOK_FOR";
pub const COPILOT: &str = "copilot-cli";

/// The variable that the `write` entry after an edit sets on its call of the
/// verb (#2890). `harness/hooks/lib.sh` reads it, for the lines that the verb
/// prints before it can read the event in the payload.
const EVENT: &str = "HEADWATER_HOOK_EVENT";

/// The event before the call of a tool, and the one after it. Claude Code
/// refuses an object that names another event than the one that ran.
const BEFORE: &str = "PreToolUse";
const AFTER: &str = "PostToolUse";

/// The folder under the project that holds `lib.local.sh` for the verb, from
/// the value of [`FOR`]. Each other value, and none, is the folder of the
/// settings form.
pub fn local_folder(tool: Option<&str>) -> &'static str {
    match tool {
        Some(COPILOT) => ".github/hooks",
        _ => ".claude/hooks",
    }
}

/// What an entry of the plugin does first, with `VERSION` for its engine. It
/// calls nothing but builtins of `sh`, and it ends the entry where the project
/// has no declaration. It does not read the current directory, because the
/// Copilot CLI starts a hook of a plugin in the folder of the plugin.
const IN_A_PROJECT: &str = concat!(
    r#"hw_p="${HEADWATER_HOOK_ROOT:-${CLAUDE_PROJECT_DIR:-}}"; "#,
    r#"[ -n "$hw_p" ] && [ -n "${CLAUDE_PLUGIN_ROOT:-}" ] && "#,
    r#"[ -f "$hw_p/.headwater/taxonomy.yml" ] || exit 0; "#,
    "HEADWATER_PLUGIN='VERSION'; export HEADWATER_PLUGIN; ",
);

/// What an entry of the plugin that calls a moment does next. It ends the
/// entry where the settings file of the project calls the same moment, by the
/// verb or by the script of an earlier release. The step writes one entry on
/// one line, and `sh` reads a line with no other program.
const NOT_COMMITTED: &str = concat!(
    r#"hw_c="${CLAUDE_PROJECT_DIR:-}/.claude/settings.json"; "#,
    r#"if [ -f "$hw_c" ] && [ -r "$hw_c" ]; then while IFS= read -r hw_x || [ -n "$hw_x" ]; do "#,
    r#"case $hw_x in *'"command"'*headwater*' hook MOMENT '*|"#,
    r#"*'"command"'*'/.claude/hooks/MOMENT.sh'*) exit 0;; esac; done < "$hw_c"; fi; "#,
);

/// What an entry of the plugin does after [`NOT_COMMITTED`], or after
/// [`SESSION_COMMITTED`], with `ENTRY` for the pattern of a line that holds the
/// entry. Under the Copilot CLI it ends the entry where the hook file of the
/// project holds that line. No other tool reads that file, so with no
/// `COPILOT_CLI` the plugin is the one that runs (#2692).
const COPILOT_COMMITTED: &str = concat!(
    r#"if [ -n "${COPILOT_CLI:-}" ]; then hw_c="${CLAUDE_PROJECT_DIR:-}/.github/hooks/headwater.json"; "#,
    r#"if [ -f "$hw_c" ] && [ -r "$hw_c" ]; then while IFS= read -r hw_x || [ -n "$hw_x" ]; do "#,
    r#"case $hw_x in ENTRY) exit 0;; esac; done < "$hw_c"; fi; fi; "#,
);

/// The pattern of a line that holds an entry which calls a moment, with
/// `MOMENT` for the moment.
const AN_ENTRY: &str = r#"*'"command"'*headwater*' hook MOMENT '*"#;

/// The pattern of a line that holds the entry on `SessionStart`.
const A_SESSION_ENTRY: &str = r#"*'"command"'*'UNDONE'*"#;

/// What the entry of the plugin on `SessionStart` does before it says that no
/// engine was found. It ends the entry where the settings file of the project
/// holds the entry of a repository for that event, which says the same.
const SESSION_COMMITTED: &str = concat!(
    r#"hw_c="${CLAUDE_PROJECT_DIR:-}/.claude/settings.json"; "#,
    r#"if [ -f "$hw_c" ] && [ -r "$hw_c" ]; then while IFS= read -r hw_x || [ -n "$hw_x" ]; do "#,
    r#"case $hw_x in *'"command"'*'UNDONE'*) exit 0;; esac; done < "$hw_c"; fi; "#,
);

/// How an entry finds the engine, as `hw_e`, with `HOOKS` for
/// [`Place::hooks`] and `<not loaded>` for [`HookEntry::not_loaded`].
///
/// `lib.local.sh` can define `hw_engine`, and it reads `hw_hooks` and
/// `hw_root` while it loads. It loads in the shell of the entry, so the entry
/// takes `set -e` back after it, which would end the entry with a status that
/// is no answer. Standard error is held back until the status is
/// known, because an engine with no such verb refuses it on that stream.
///
/// A file that ends the shell while it loads would end the entry with its own
/// status, and a harness reads that as a refusal or a block (#2605). So a trap
/// on `EXIT` says that the file did not load, and it exits 0. The trap stays
/// set, because to clear it would also clear one that the file set, and
/// `hw_ok` makes it do nothing after the load. A subshell cannot test the load
/// first: `bash` ignores `set -e` in a condition, so it would call a file
/// loaded that then ends the entry. A file that ends the shell with 0 is an
/// off switch and stays silent.
///
/// When a file fails under `set -e` with a syntax error, `bash` runs the trap
/// with standard output still on `/dev/null`. So the load keeps the first
/// standard output on descriptor 6, and the trap prints there when that
/// descriptor is open. Each other shell closed it before the trap. `harness/hooks/lib.sh` holds the same guard.
const FIND: &str = concat!(
    r#"hw_hooks="HOOKS"; "#,
    r#"hw_root="${HEADWATER_HOOK_ROOT:-${CLAUDE_PROJECT_DIR:-.}}"; "#,
    r#"if [ -r "$hw_hooks/lib.local.sh" ]; then hw_ok=; exec 6>&-; "#,
    r#"hw_not_loaded() { set +eu; if [ -z "$hw_ok" ] && [ "$hw_s" != 0 ]; then "#,
    r#"( : >&6 ) && exec >&6; <not loaded>exit 0; fi; }; "#,
    r#"trap '{ hw_s=$?; hw_not_loaded; } 2>/dev/null' EXIT; "#,
    r#". "$hw_hooks/lib.local.sh" 6>&1 >/dev/null 2>&1; hw_ok=1; fi; set +e; "#,
    r#"if command -v hw_engine >/dev/null 2>&1; then hw_e=$(hw_engine 2>/dev/null) || hw_e=; "#,
    r#"else hw_e=$(command -v headwater 2>/dev/null) || hw_e=; fi; "#,
);

/// How an entry calls the verb, with `MOMENT` for the moment and `WITH` for
/// [`Place::with`]. It passes on 0 and 2, each with the output of the verb,
/// and goes on for each other end.
const CALL: &str = concat!(
    r#"if [ -n "$hw_e" ]; then { hw_m=$(WITH"$hw_e" hook MOMENT 2>&1 >&3); hw_s=$?; } 3>&1; "#,
    r#"case $hw_s in 0|2) [ -z "$hw_m" ] || printf '%s\n' "$hw_m" >&2; exit "$hw_s";; esac; fi; "#,
);

/// What the entry of a moment that speaks does first, where an engine answered
/// and has no `hook` verb. It leaves the `if` open, for [`no_engine`].
const NO_VERB: &str = concat!(
    r#"if [ -n "$hw_e" ]; then "#,
    r#"case $hw_e in *[!-A-Za-z0-9_./:@+~\ ]*) hw_e='that this hook found';; *) hw_e="at $hw_e";; esac; "#,
    r#"hw_l="Headwater: the headwater engine $hw_e has no hook verb, so $hw_w. "#,
    "<its release>\"; else ",
);

/// The command that updates the plugin, as `hw_x`, for the harness that runs the
/// entry. A backtick in double quotes would run it.
const UPDATE: &str = concat!(
    r#"if [ -n "${COPILOT_CLI:-}" ]; then hw_x='`copilot plugin update headwater`'; "#,
    r#"else hw_x='`claude plugin marketplace update` and then `claude plugin update headwater`'; fi; "#,
);

/// What [`NO_VERB`] advises, and what the plugin says in its place (#2987). The
/// pin of a repository can refuse the release that wrote the plugin, so that
/// line names none. An update of the plugin adds no verb to the engine, so the
/// engine comes first.
const ITS_RELEASE: &str = "Install the release of headwater that wrote this hook, or a later one.";
const THE_PLUGIN: &str =
    "Install an engine that has that verb and that this repository admits. If this repository \
     admits no such engine, this plugin does not fit it. When the marketplace of this plugin \
     holds a plugin that fits, run $hw_x.";

/// How `sh` reads the line `engine_source` of the declaration under `hw_root`
/// with no other program (HW-DR-0189). It leaves `hw_g` empty where the
/// declaration has no such line, `v` with the value in `hw_v` where the entry
/// can print the value, and `x` where it cannot.
///
/// It reads a line that opens with the key at the first column, and one pair
/// of quotes around the value. A value that the line after it continues is not
/// one line. `harness/hooks/lib.sh` holds this text too, and
/// [`crate::harness_selection::source_line`] is the same reader for the step,
/// so the three agree on each declaration.
pub const READ_SOURCE: &str = concat!(
    r##"LC_ALL=C; hw_g=; hw_v=; hw_d="$hw_root/.headwater/taxonomy.yml"; "##,
    r##"if [ -f "$hw_d" ] && [ -r "$hw_d" ]; then "##,
    r##"hw_b=$(printf '\357\273\277'); hw_r=$(printf '\r'); hw_t=$(printf '\t'); "##,
    r##"while IFS= read -r hw_x || [ -n "$hw_x" ]; do "##,
    r##"hw_x=${hw_x#"$hw_b"}; hw_b=; hw_x=${hw_x%"$hw_r"}; "##,
    r##"if [ -z "$hw_g" ]; then case $hw_x in engine_source:*) hw_v=${hw_x#engine_source:}; hw_g=x; "##,
    r##"case $hw_v in ' '*) hw_v=${hw_v#"${hw_v%%[! ]*}"}; case $hw_v in ''|'#'*) ;; "##,
    r##"\"*) hw_v=${hw_v#\"}; case $hw_v in *\"*) hw_a=${hw_v#*\"}; hw_v=${hw_v%%\"*}; hw_g=q;; esac;; "##,
    r##"\'*) hw_v=${hw_v#\'}; case $hw_v in *\'*) hw_a=${hw_v#*\'}; hw_v=${hw_v%%\'*}; hw_g=q;; esac;; "##,
    r##"[A-Za-z0-9/._~\(]*) hw_v=${hw_v%%' #'*}; hw_v=${hw_v%"${hw_v##*[! ]}"}; "##,
    r##"case $hw_v in *': '*|*:|'~'|null|Null|NULL) ;; *) hw_g=c;; esac;; esac;; esac; "##,
    r##"if [ "$hw_g" = q ]; then hw_a=${hw_a%%' #'*}; hw_g=x; case $hw_a in *[!\ ]*) ;; *) hw_g=c;; esac; fi; "##,
    r##"if [ "$hw_g" = c ]; then case $hw_v in ''|*[!-A-Za-z0-9_./:@+~#,\(\)=?%\&\ ]*) hw_g=x;; "##,
    r##"*[!\ ]*) [ "${#hw_v}" -le 200 ] || hw_g=x;; *) hw_g=x;; esac; fi; "##,
    r##"[ "$hw_g" = c ] || break;; esac; "##,
    r##"else case $hw_x in ''|'#'*) continue;; [!\ "$hw_t"]*) break;; esac; "##,
    r##"hw_y=${hw_x#"${hw_x%%[! $hw_t]*}"}; case $hw_y in ''|'#'*) ;; *) hw_g=x; break;; esac; fi; "##,
    r##"done < "$hw_d"; [ "$hw_g" != c ] || hw_g=v; fi; "##,
);

/// The words before the value of `engine_source`, in [`SOURCE_LINE`] and in the
/// line of the plugin for an engine that the repository does not ask for.
pub const SOURCE_KEY_TEXT: &str = "The line engine_source of .headwater/taxonomy.yml in this repository states where its engine comes from";

/// The line for no engine, as `hw_l`, from `hw_w` and what [`READ_SOURCE`]
/// left. A declaration with no `engine_source` gets the public address. A
/// value is the last text of its line, after words that say whose it is, and a
/// value that the entry cannot print gets neither the value nor the address.
pub const SOURCE_LINE: &str = concat!(
    r#"hw_i='Install headwater on the PATH'; hw_j='or define hw_engine in lib.local.sh beside these hooks.'; "#,
    r#"hw_k='The line engine_source of .headwater/taxonomy.yml in this repository states where its engine comes from'; "#,
    r#"case $hw_g in v) hw_l="Headwater: no headwater engine was found, so $hw_w. $hw_i, $hw_j $hw_k: $hw_v";; "#,
    r#"x) hw_l="Headwater: no headwater engine was found, so $hw_w. $hw_i, $hw_j $hw_k, and this hook cannot print that value. Read it there.";; "#,
    r#"*) hw_l="Headwater: no headwater engine was found, so $hw_w. $hw_i (https://github.com/headwater-ai/headwater#readme), $hw_j";; esac; "#,
);

/// What an entry does where no engine answered: it leaves the line in `hw_l`.
/// A `hw_no_engine_line` of `lib.local.sh` decides the line alone. It calls
/// nothing but builtins of `sh`, so it works with an empty `PATH`.
///
/// `after` runs where the line is the one of this entry.
fn no_engine(after: &str) -> String {
    concat!(
        r#"hw_l=; if command -v hw_no_engine_line >/dev/null 2>&1; then "#,
        r#"hw_l=$(hw_engine >/dev/null 2>&1 || :; hw_no_engine_line "$hw_w"); fi; "#,
        r#"if [ -z "$hw_l" ]; then <read><line><after>fi; "#,
    )
    .replace("<read>", READ_SOURCE)
    .replace("<line>", SOURCE_LINE)
    .replace("<after>", after)
}

/// How an entry prints `hw_l`, in `copilot` for the Copilot CLI and in `other`
/// for each other harness. Each is a format of `printf` that takes the line
/// `times` times. The line goes into a JSON string as it is, so a path or a
/// value that JSON could need to escape is left out of it.
fn print(copilot: &str, other: &str, times: usize) -> String {
    let lines = r#" "$hw_l""#.repeat(times);
    format!(
        r#"if [ -n "${{COPILOT_CLI:-}}" ]; then printf '{copilot}\n' "$hw_l"; else printf '{other}\n'{lines}; fi; "#
    )
}

/// What the entry of a moment that speaks does next, with `undone` for what
/// did not happen, and `copilot` and `other` for the object of each harness.
/// The plugin says what it needs in place of a release to install.
fn say(place: Place, undone: &str, copilot: &str, other: &str) -> String {
    let (update, advice) = match place {
        Place::Plugin(_) => (UPDATE, THE_PLUGIN),
        Place::Repository | Place::Copilot => ("", ITS_RELEASE),
    };
    let no_verb = NO_VERB.replace("<its release>", advice);
    format!(
        "hw_w='{undone}'; {update}{no_verb}{}fi; {}",
        no_engine(""),
        print(copilot, other, 1)
    )
}

/// What did not happen where the entry on `SessionStart` finds no engine. The
/// plugin reads these words in the settings file of a project, to learn that
/// the project commits the entry.
const SESSION_UNDONE: &str = "the hooks of this session check nothing until an engine is installed";

/// The object that the entry on `SessionStart` prints for the Copilot CLI.
const SESSION_COPILOT: &str = r#"{"additionalContext":"%s"}"#;

/// The object that the entry on `SessionStart` prints for each harness but
/// the Copilot CLI: the person and the model each read the line.
const SESSION_OTHER: &str = r#"{"systemMessage":"%s","hookSpecificOutput":{"hookEventName":"SessionStart","additionalContext":"%s"}}"#;

/// What the entry on `SessionStart` does where no engine answered: it says so
/// in one line and ends the entry. `after` is that of [`no_engine`].
fn say_at_the_start(after: &str) -> String {
    format!(
        "hw_w='{SESSION_UNDONE}'; {}{}exit 0",
        no_engine(after),
        print(SESSION_COPILOT, SESSION_OTHER, 2)
    )
}

/// What an entry prints where `lib.local.sh` does not load, with `undone` for
/// what did not happen. `docs/interfaces/headwater-hook.md` states the line.
fn say_not_loaded(undone: &str, copilot: &str, other: &str, times: usize) -> String {
    format!(
        "hw_l='Headwater: lib.local.sh beside these hooks did not load, so {undone}. \
         Correct that file or remove it.'; {}",
        print(copilot, other, times)
    )
}

/// [`say_not_loaded`] for the entry on `SessionStart`.
fn session_not_loaded() -> String {
    let undone = "the hooks of this session do not run";
    say_not_loaded(undone, SESSION_COPILOT, SESSION_OTHER, 2)
}

/// What [`FIND`] was in releases 0.17.0 and 0.18.0, whose entries passed on
/// the status of a `lib.local.sh` that did not load.
const FIND_0_18: &str = concat!(
    r#"hw_hooks="HOOKS"; "#,
    r#"hw_root="${HEADWATER_HOOK_ROOT:-${CLAUDE_PROJECT_DIR:-.}}"; "#,
    r#"if [ -r "$hw_hooks/lib.local.sh" ]; then . "$hw_hooks/lib.local.sh" >/dev/null; fi; set +e; "#,
    r#"if command -v hw_engine >/dev/null 2>&1; then hw_e=$(hw_engine 2>/dev/null) || hw_e=; "#,
    r#"else hw_e=$(command -v headwater 2>/dev/null) || hw_e=; fi; "#,
);

/// What every entry that spoke printed in release 0.17.0, the one release
/// whose entries call the verb and hold this text. [`HookEntry::command_0_17`]
/// builds the command of that release from it, and
/// `fixtures/hooks-0.17.0/settings.json` is what that release wrote.
const SAY_0_17: &str = concat!(
    "hw_w='UNDONE'; ",
    r#"if [ -n "$hw_e" ]; then "#,
    r#"case $hw_e in *[!-A-Za-z0-9_./:@+~\ ]*) hw_e='that this hook found';; *) hw_e="at $hw_e";; esac; "#,
    r#"hw_l="Headwater: the headwater engine $hw_e has no hook verb, so $hw_w. "#,
    r#"Install the release of headwater that wrote this hook, or a later one."; "#,
    r#"else hw_l=; if command -v hw_no_engine_line >/dev/null 2>&1; then "#,
    r#"hw_l=$(hw_engine >/dev/null 2>&1 || :; hw_no_engine_line "$hw_w"); fi; "#,
    r#"[ -n "$hw_l" ] || hw_l="Headwater: no headwater engine was found, so $hw_w. "#,
    r#"Install headwater on the PATH (https://github.com/headwater-ai/headwater#readme), "#,
    r#"or define hw_engine in lib.local.sh beside these hooks."; fi; "#,
    r#"if [ -n "${COPILOT_CLI:-}" ]; then printf '<copilot>\n' "$hw_l"; "#,
    r#"else printf '<other>\n' "$hw_l"; fi; "#,
);

/// The last branch of [`FIND`]: where `lib.local.sh` defines no `hw_engine`.
const ON_THE_PATH: &str = r"hw_e=$(command -v headwater 2>/dev/null) || hw_e=; fi; ";

/// The `sh` that leaves the path of the engine in `hw_e`, or nothing there. For
/// the plugin it opens with [`IN_A_PROJECT`] and then `before`, and it takes the
/// build that the repository pins before the `PATH` (#2986). `not_loaded` is
/// what the entry prints where `lib.local.sh` does not load.
fn finding(place: Place, before: &str, not_loaded: &str) -> String {
    let find = FIND
        .replace("HOOKS", place.hooks())
        .replace("<not loaded>", not_loaded);
    let Place::Plugin(version) = place else {
        return format!("{before}{find}");
    };
    let first = IN_A_PROJECT.replace("VERSION", version);
    let select = format!("{}fi; ", harness_engines::SELECT);
    let find = find.replace(ON_THE_PATH, &select);
    format!("{first}{before}{find}")
}

/// The entry of the plugin on `SessionStart`. With no engine it says so in
/// one line, as the entry of a repository does, unless the project commits
/// that entry. Where the repository pins an engine, it says when the one that it
/// found does not meet the pin, and when the plugin does not (#2987). Where the
/// repository pins none, it says when that engine is not `version`, the engine
/// that wrote the plugin. The version of the engine goes into a JSON string as
/// it is, so any other text than a version is left out of the line.
pub fn version_command(version: &str) -> String {
    const ITS_VERSION: &str = r#"hw_v=$("$hw_e" --version 2>/dev/null </dev/null) || hw_v=; "#;
    const SOURCE: &str = "hw_source; ";
    let command = format!(
        "{}if [ -z \"$hw_e\" ]; then {}{}; fi; {ITS_VERSION}{}exit 0",
        finding(Place::Plugin(version), SOURCE, &session_not_loaded()),
        (SESSION_COMMITTED.to_string() + &COPILOT_COMMITTED.replace("ENTRY", A_SESSION_ENTRY))
            .replace("UNDONE", SESSION_UNDONE),
        say_at_the_start(harness_engines::NAMED_IN_THE_LINE),
        harness_engines::compared(version, &print(SESSION_COPILOT, SESSION_OTHER, 2), UPDATE),
    );
    // Two branches read the source, and the command has a limit of length.
    let once = command.replace(READ_SOURCE, SOURCE);
    let pin = harness_engines::pin(version);
    once.replacen(SOURCE, &format!("hw_source() {{ {READ_SOURCE}}}; {pin}"), 1)
}

/// The format of the object that gives a harness but the Copilot CLI a line for
/// the model on `event`, the call of a tool.
fn context(event: &str) -> String {
    r#"{"hookSpecificOutput":{"hookEventName":"EVENT","additionalContext":"%s"}}"#
        .replace("EVENT", event)
}

impl HookEntry {
    /// The command of the entry, one line of `sh`.
    /// `docs/interfaces/headwater-hook.md` states each step of it under "The
    /// entry".
    ///
    /// The line names no release, because a line that moved at each release
    /// would move the settings file of each adopter with it. It moved once
    /// after release 0.17.0, to read `engine_source` (HW-DR-0189), and once after
    /// 0.18.0, to survive a `lib.local.sh` that does not load (#2605). The one
    /// entry after an edit moved again after 0.21.1, to name its own event
    /// (#2890). [`HookEntry::earlier_commands`] holds what it was.
    pub fn command(&self) -> String {
        self.command_in(Place::Repository)
    }

    /// The command of the entry in `place`.
    pub fn command_in(&self, place: Place) -> String {
        self.command_naming(place, self.event)
    }

    /// The command of the entry in `place`, whose lines name `event`.
    fn command_naming(&self, place: Place, event: &str) -> String {
        if self.hook == SESSION {
            return match place {
                Place::Repository | Place::Copilot => format!(
                    "{}[ -z \"$hw_e\" ] || exit 0; {}",
                    finding(place, "", &session_not_loaded()),
                    say_at_the_start("")
                ),
                Place::Plugin(version) => version_command(version),
            };
        }
        let before = match place {
            Place::Repository | Place::Copilot => String::new(),
            Place::Plugin(_) => (NOT_COMMITTED.to_string()
                + &COPILOT_COMMITTED.replace("ENTRY", AN_ENTRY))
                .replace("MOMENT", self.hook),
        };
        let find = finding(place, &before, &self.not_loaded(event));
        let call = place.call(self.hook, event);
        let say = match self.spoken(event) {
            Some((undone, copilot, other)) => say(place, undone, copilot, &other),
            None => String::new(),
        };
        format!("{find}{call}{say}exit 0")
    }

    /// What the entry of this moment prints where `lib.local.sh` does not
    /// load. The moments that are silent with no engine speak here, because
    /// this is a defect of the repository and not of one host.
    fn not_loaded(&self, event: &str) -> String {
        let (copilot, other) = match self.spoken(event) {
            Some((_, copilot, other)) => (copilot, other),
            None => (
                r#"{"additionalContext":"%s"}"#,
                match self.hook {
                    "intent" => "%s".to_string(),
                    _ => context(event),
                },
            ),
        };
        let undone = format!("the {} hook did not run", self.hook);
        say_not_loaded(&undone, copilot, &other, 1)
    }

    /// What did not happen where the entry of this moment finds no engine,
    /// and the format of `printf` for the Copilot CLI and for each other
    /// harness, which names `event`. `None` for a moment that says nothing.
    fn spoken(&self, event: &str) -> Option<(&'static str, &'static str, String)> {
        match self.hook {
            "write" => Some((
                "this edit was not checked, and this hook could not refuse a new document",
                r#"{"additionalContext":"%s"}"#,
                context(event),
            )),
            "review" => Some((
                "the review at the end of this turn did not run",
                r#"{"type":"progress","message":"%s"}"#,
                r#"{"systemMessage":"%s"}"#.to_string(),
            )),
            _ => None,
        }
    }

    /// The command that release 0.17.0 wrote for this entry, or `None` for an
    /// entry that it did not write. It called the verb, and its line for no
    /// engine held the public address alone.
    pub fn command_0_17(&self) -> Option<String> {
        (self.hook != SESSION).then(|| self.command_before_the_guard(SAY_0_17))
    }

    /// The command that each release from 0.19.0 to 0.21.1 wrote for this
    /// entry in `place`. Each of its lines named the event before a tool call,
    /// on the entry after an edit too (#2890).
    fn command_0_21(&self, place: Place) -> String {
        self.command_naming(place, BEFORE)
    }

    /// The command that release 0.18.0 wrote for this entry.
    pub fn command_0_18(&self) -> String {
        if self.hook == SESSION {
            let find = FIND_0_18.replace("HOOKS", Place::Repository.hooks());
            return format!("{find}[ -z \"$hw_e\" ] || exit 0; {}", say_at_the_start(""));
        }
        self.command_before_the_guard(&say(Place::Repository, "UNDONE", "<copilot>", "<other>"))
    }

    /// The command of a moment in a release whose entries held [`FIND_0_18`],
    /// with the text `said` in an entry that speaks with no engine. Those
    /// releases named the event before a tool call in each line.
    fn command_before_the_guard(&self, said: &str) -> String {
        let find = FIND_0_18.replace("HOOKS", Place::Repository.hooks());
        let call = Place::Repository.call(self.hook, BEFORE);
        let say = match self.spoken(BEFORE) {
            Some((undone, copilot, other)) => said
                .replace("UNDONE", undone)
                .replace("<copilot>", copilot)
                .replace("<other>", &other),
            None => String::new(),
        };
        format!("{find}{call}{say}exit 0")
    }

    /// Each command that an earlier release wrote for this entry and this
    /// one does not. [`merge`] puts [`HookEntry::command`] in the place of
    /// one, and a selection that does not read the settings file removes one.
    /// An entry that says nothing with no engine is the same text in releases
    /// 0.17.0 and 0.18.0, so it is in the list once. The releases from 0.19.0
    /// to 0.21.1 wrote two forms, one for each file, and both are here where
    /// they are not the text of this release. One that is would make the step
    /// write on every run.
    pub fn earlier_commands(&self) -> Vec<String> {
        let last = self.command_0_18();
        let mut earlier = Vec::new();
        if self.hook != SESSION {
            earlier.push(self.retired_command());
        }
        earlier.extend(self.command_0_17().filter(|was| *was != last));
        earlier.push(last);
        earlier.extend(
            [Place::Repository, Place::Copilot]
                .into_iter()
                .filter(|place| self.command_0_21(*place) != self.command_in(*place))
                .map(|place| self.command_0_21(place)),
        );
        earlier
    }

    /// The command of this entry in `config`, and each other command of the
    /// step for it, which [`merge`] replaces there and a selection that does
    /// not read the file removes.
    ///
    /// The other commands are those of an earlier release and the form of the
    /// other file. A hook file can hold the settings form, because the step
    /// wrote that form there before the hook file had one of its own (#2692),
    /// and one file can stand behind both paths.
    pub fn commands_in(&self, config: Config) -> (String, Vec<String>) {
        let (now, other) = match config {
            Config::Hooks => (Place::Copilot, Place::Repository),
            Config::Settings | Config::Mcp => (Place::Repository, Place::Copilot),
        };
        let mut others = self.earlier_commands();
        others.push(self.command_in(other));
        (self.command_in(now), others)
    }

    /// The command that each release from 0.7.0 to 0.16.1 wrote for this
    /// entry. It called a script, and [`merge`] puts [`HookEntry::command`] in
    /// its place.
    pub fn retired_command(&self) -> String {
        format!(
            "p=\"$CLAUDE_PROJECT_DIR/.claude/hooks/{}.sh\"; if [ -f \"$p\" ]; then sh \"$p\"; else \
             echo \"hook script not found: $p\" >&2; exit 1; fi",
            self.hook
        )
    }
}

/// A JSON file that the step merges its entries into.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Config {
    /// `.claude/settings.json`, which holds the hook entries.
    Settings,
    /// `.github/hooks/headwater.json`, which holds the same hook entries for a
    /// repository that selects the Copilot CLI alone (#2692). It is one
    /// object with [`HOOK_FILE_VERSION`] and then `hooks`.
    Hooks,
    /// `.mcp.json`, which holds the `headwater` MCP server.
    Mcp,
}

/// Both JSON files of a repository that selects no tool, in the order the
/// step decides them.
pub const CONFIGS: [Config; 2] = [Config::Settings, Config::Mcp];

/// The JSON files of a repository that selects the Copilot CLI.
pub const COPILOT_CONFIGS: [Config; 2] = [Config::Hooks, Config::Mcp];

/// Every JSON file that some selection writes. A selection leaves out each
/// one that it does not hold.
pub const CONFIGS_OF_ANY: [Config; 3] = [Config::Settings, Config::Hooks, Config::Mcp];

/// The name and the value of the member that opens a hook file of the Copilot
/// CLI. The tool reads a file of this form, and the step writes no other.
pub const HOOK_FILE_VERSION: (&str, &str) = ("version", "1");

impl Config {
    /// Relative to the repository root.
    pub fn path(self) -> &'static str {
        match self {
            Config::Settings => ".claude/settings.json",
            Config::Hooks => ".github/hooks/headwater.json",
            Config::Mcp => ".mcp.json",
        }
    }
}

/// The `headwater` member of `mcpServers`: the binary on the `PATH`, at the
/// `mcp` verb.
pub fn mcp_server() -> headwater_yaml::json::Json {
    use headwater_yaml::json::Json;
    Json::object([
        ("command", Json::string("headwater")),
        ("args", Json::Array(vec![Json::string("mcp")])),
    ])
}

/// What the step found in one JSON file, and what it writes there.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Merged {
    /// The file holds every entry of this release, so the step writes nothing.
    Current,
    /// The step writes these bytes: the file was absent, or it lacked this
    /// many entries, or it held this many of an earlier release. With no
    /// entry added or replaced, a hook file of the Copilot CLI lacked its
    /// `version` member.
    Write {
        bytes: String,
        absent: bool,
        added: usize,
        replaced: usize,
    },
    /// The step cannot merge, and says why.
    Foreign(String),
}

/// What the step says of a hook file of the Copilot CLI at `path` that holds
/// every entry and lacks its `version` member: the words of `--check` after
/// the path, and the line of a run that added the member.
pub fn version_added(path: &str) -> (&'static str, String) {
    (
        "lacks the `version` member",
        format!("added the `version` member to {path}, and kept every entry it held"),
    )
}

/// The members of the one JSON object in `bytes`, and none for an empty file.
///
/// The file is the adopter's, and another program reads it as JSON. So
/// [`crate::strict_json`] reads it, and never the YAML loader. That loader
/// refused a surrogate pair and four raw characters that JSON permits. It took
/// a comment and `0x1`, so the step lost the one and wrote the other back into
/// a file that is not JSON (#2909).
///
/// # Errors
///
/// The reason, with no character that a terminal obeys: it can quote a member
/// name of the file.
fn members_of(bytes: &[u8]) -> Result<Vec<(String, headwater_yaml::json::Json)>, String> {
    let text = std::str::from_utf8(bytes).map_err(|_| "it is not UTF-8 text")?;
    // The white space of JSON, and not of Unicode: another character is content
    // that a write would lose.
    if text.trim_matches([' ', '\t', '\n', '\r']).is_empty() {
        return Ok(Vec::new());
    }
    match crate::strict_json::parse(text).map(json_of) {
        Ok(headwater_yaml::json::Json::Object(members)) => Ok(members),
        Ok(_) => Err("it is not one JSON object".to_string()),
        Err(why) => Err(format!(
            "the step cannot read it as JSON: {}",
            crate::releases::escaped(&why)
        )),
    }
}

/// Why the step cannot read `existing` as a JSON object, or `None` where it
/// can.
pub fn unreadable(existing: &[u8]) -> Option<String> {
    members_of(existing).err()
}

/// Whether the settings file `existing` enables a plugin named `headwater`, of
/// any marketplace (#2987). Claude Code says that the value `true` alone turns
/// on a plugin of a marketplace, and so a list of versions does not.
pub fn enables_the_plugin(existing: &[u8]) -> bool {
    use headwater_yaml::json::Json;
    let ours = |name: &str| name == "headwater" || name.starts_with("headwater@");
    members_of(existing).is_ok_and(|root| {
        root.iter().any(|(name, value)| match value {
            Json::Object(plugins) if name == "enabledPlugins" => plugins
                .iter()
                .any(|(plugin, value)| ours(plugin) && *value == Json::Bool(true)),
            _ => false,
        })
    })
}

/// Decide one JSON file from the bytes already there.
///
/// Every member keeps its place. The step appends each entry the file lacks,
/// and gives a hook entry of an earlier release the command of this one. When
/// it does either, it writes the whole value again, indented by two spaces. So
/// a second run over what it wrote finds every entry and writes nothing.
pub fn merge(config: Config, existing: Option<&[u8]>) -> Merged {
    let mut members = match members_of(existing.unwrap_or_default()) {
        Ok(members) => members,
        Err(why) => return Merged::Foreign(why),
    };
    let mut versioned = false;
    let merged = match config {
        Config::Settings => merge_settings(config, &mut members),
        Config::Hooks => merge_version(&mut members).and_then(|added| {
            versioned = added;
            merge_settings(config, &mut members)
        }),
        Config::Mcp => merge_mcp(&mut members).map(|added| (added, 0)),
    };
    match merged {
        Err(why) => Merged::Foreign(why),
        Ok((0, 0)) if existing.is_some() && !versioned => Merged::Current,
        Ok((added, replaced)) => Merged::Write {
            bytes: headwater_yaml::json::Json::Object(members).render_pretty(),
            absent: existing.is_none(),
            added,
            replaced,
        },
    }
}

/// The bytes to write at `path`, where the step decided on `decided`.
///
/// Two JSON paths of the step can be one file, where one is a symbolic link to
/// the other (#2717). The step decides every path before it writes one, so
/// each decision holds the entries of its own path alone, and the second write
/// took out what the first one put there. So a JSON file is read again just
/// before its write, and the step merges into what is there now. No path is
/// compared with another, so a link that leads to no file yet needs no case of
/// its own. The two merges touch different members, so the second one refuses
/// only a file that somebody else changed since the decision.
fn to_write(root: &std::path::Path, path: &str, decided: &str) -> Result<Vec<u8>, String> {
    let Some(&config) = CONFIGS_OF_ANY.iter().find(|config| config.path() == path) else {
        return Ok(decided.as_bytes().to_vec());
    };
    let existing = read(root, path)?;
    match merge(config, existing.as_deref()) {
        Merged::Write { bytes, .. } => Ok(bytes.into_bytes()),
        Merged::Current => Ok(existing.unwrap_or_default()),
        Merged::Foreign(why) => Err(format!(
            "cannot write {path}: it changed during the step, and {why}"
        )),
    }
}

/// Write one path of the step, with each directory above it that is absent.
pub fn write(root: &std::path::Path, path: &str, decided: &str) -> Result<(), String> {
    let at = root.join(path);
    if let Some(parent) = at.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|error| format!("cannot create {}: {error}", parent.display()))?;
    }
    let bytes = to_write(root, path, decided)?;
    std::fs::write(&at, bytes).map_err(|error| format!("cannot write {path}: {error}"))
}

/// Test that the step can write each of `paths`, in the order of its writes,
/// and refuse the first one that it cannot (#2758).
///
/// The step decided each path before it wrote one, and it learned only at the
/// write that a path takes no file. So a run that failed on `.mcp.json` left
/// the skills and the line of `--for` behind.
///
/// **It asks the disk, because no reading answers.** The mode bits are not
/// the access of this user, and a link whose file is absent is a supported
/// layout where the directory of that file is there (#2717). So a file that is
/// there is opened for a write and not changed. For a file that is absent, the
/// test makes an empty one.
///
/// **What it makes stays until the last path is tested**, because one path can
/// lead to the place of another. A link can lead into a directory that an
/// earlier write makes, and an earlier link can put a file where a later path
/// needs a directory. The test then removes the files and the directories it
/// made and nothing else, and never a directory that holds something.
///
/// **`files` and `configs` are the whole set, and not only the paths to
/// write** ([`one_file_two_texts`]).
///
/// A disk that fills during the writes is out of its reach.
pub fn can_write<'a>(
    root: &std::path::Path,
    files: &[File],
    configs: &[Config],
    paths: impl IntoIterator<Item = &'a str>,
) -> Result<(), String> {
    let mut made = Made::default();
    let mut tested = paths.into_iter().try_for_each(|path| {
        made.test(root, path)
            .map_err(|why| format!("cannot write {path}: {why}. The harness step changed no file"))
    });
    // The files that the test made are still on disk. So the disk answers where
    // it can, and it alone knows that two spellings are one name on a file
    // system that ignores case. Where a path failed because of such a pair, the
    // pair is the reason.
    tested = one_file_two_texts(root, files, configs).and(tested);
    for (file, path) in &made.files {
        if let Err(error) = std::fs::remove_file(file) {
            tested = Err(format!(
                "the test of {path} made an empty file at {} and cannot remove it: {error}",
                file.display()
            ));
        }
    }
    for folder in made.folders.iter().rev() {
        let _ = std::fs::remove_dir(folder);
    }
    tested
}

/// Refuse two paths of the set that lead to one file and need different text
/// (#2909).
///
/// Each write to one path took out the text of the other, so no run settled
/// and `--check` failed after each one. After such a run the file holds the
/// text of one path, and that path needs no write. So the test reads every
/// path of the set. Two paths with the same text can share a file, and so can
/// two JSON paths, because the step merges into them (#2717). A JSON path and
/// a path with text of its own cannot.
///
/// # Errors
///
/// A sentence that names both paths, for the first such pair.
pub fn one_file_two_texts(
    root: &std::path::Path,
    files: &[File],
    configs: &[Config],
) -> Result<(), String> {
    // A link can hold an absolute path, and `--root .` is a relative one.
    let root = std::fs::canonicalize(root).unwrap_or_else(|_| root.to_path_buf());
    let texts = files
        .iter()
        .map(|file| (file.path.as_str(), Some(&file.bytes)));
    let merged = configs.iter().map(|config| (config.path(), None));
    let mut seen = std::collections::HashMap::new();
    for (path, text) in texts.chain(merged) {
        let at = root.join(path);
        // A path to no file yet has the place where a write would put it. One
        // that is there and one that is not are never one file.
        let Some(identity) = identity(&at).map(Ok).or_else(|| place(&at).map(Err)) else {
            continue;
        };
        let (first, other) = *seen.entry(identity).or_insert((path, text));
        if other != text {
            return Err(format!(
                "cannot write {path}: it leads to the same file as {first}, and the two hold \
                 different text. The harness step changed no file"
            ));
        }
    }
    Ok(())
}

/// What two paths to one file share, a hard link included.
#[cfg(unix)]
fn identity(at: &std::path::Path) -> Option<(u64, u64)> {
    use std::os::unix::fs::MetadataExt;
    let found = std::fs::metadata(at).ok()?;
    Some((found.dev(), found.ino()))
}

/// What two paths to one file share. Two hard links are two files here,
/// because the standard library gives no stable identity on this platform.
#[cfg(not(unix))]
fn identity(at: &std::path::Path) -> Option<std::path::PathBuf> {
    std::fs::canonicalize(at).ok()
}

/// Where `at` leads, with each link in it followed, whether or not a file or a
/// directory is there. `None` for a circle of links, at the count at which
/// Linux gives up.
fn place(at: &std::path::Path) -> Option<std::path::PathBuf> {
    use std::path::{Component, PathBuf};
    let mut rest = at.to_path_buf();
    for _ in 0..40 {
        let mut found = PathBuf::new();
        let mut parts = rest.components();
        let mut led = None;
        while let Some(part) = parts.next() {
            if part == Component::ParentDir {
                found.pop();
                continue;
            }
            found.push(part);
            if let Ok(target) = std::fs::read_link(&found) {
                found.pop();
                led = Some(found.join(target).join(parts.as_path()));
                break;
            }
        }
        let Some(next) = led else {
            return Some(found);
        };
        rest = next;
    }
    None
}

/// What [`can_write`] made and has to remove.
#[derive(Default)]
struct Made<'a> {
    /// Each empty file, and the path of the step that it was made for.
    files: Vec<(std::path::PathBuf, &'a str)>,
    /// Each directory, a parent before what is in it.
    folders: Vec<std::path::PathBuf>,
}

impl<'a> Made<'a> {
    /// Test one path, and keep what that makes.
    fn test(&mut self, root: &std::path::Path, path: &'a str) -> Result<(), String> {
        let at = root.join(path);
        let absent: Vec<_> = at
            .ancestors()
            .skip(1)
            .take_while(|folder| *folder != root && !folder.is_dir())
            .collect();
        for folder in absent.into_iter().rev() {
            std::fs::create_dir(folder).map_err(|error| match folder.is_symlink() {
                true => format!("{} is a link to no directory", folder.display()),
                false => format!("cannot create {}: {error}", folder.display()),
            })?;
            self.folders.push(folder.to_path_buf());
        }
        let mut open = std::fs::OpenOptions::new();
        open.write(true);
        if at.exists() {
            return open.open(&at).map(drop).map_err(|error| error.to_string());
        }
        // `create_new` never opens a file that is there, and it follows no link.
        let end = end_of_links(&at);
        open.create_new(true).open(&end).map_err(|error| {
            if end == at {
                return error.to_string();
            }
            let end = end.strip_prefix(root).unwrap_or(&end);
            format!("the link leads to {}: {error}", end.display())
        })?;
        self.files.push((end, path));
        Ok(())
    }
}

/// Where the links at `at` lead, for a path that leads to no file. The count
/// is the one at which Linux gives up.
fn end_of_links(at: &std::path::Path) -> std::path::PathBuf {
    let mut end = at.to_path_buf();
    for _ in 0..40 {
        let Ok(target) = std::fs::read_link(&end) else {
            break;
        };
        // A link is read from its own directory. An absolute target replaces
        // the whole path.
        end = end.with_file_name("").join(target);
    }
    end
}

/// Put the `version` member of a hook file of the Copilot CLI first, where the
/// file lacks it, and say whether it was added.
///
/// A `version` that is not 1 is a form that this release does not write, so
/// the step cannot say what an entry means there, and it refuses the file.
fn merge_version(root: &mut Vec<(String, headwater_yaml::json::Json)>) -> Result<bool, String> {
    use headwater_yaml::json::Json;
    let (name, value) = HOOK_FILE_VERSION;
    match root.iter().find(|(member, _)| member == name) {
        Some((_, Json::Raw(text))) if text == value => Ok(false),
        Some(_) => Err(format!("its `{name}` member is not {value}")),
        None => {
            root.insert(0, (name.to_string(), Json::Raw(value.to_string())));
            Ok(true)
        }
    }
}

/// A `.claude/settings.json` or a `.github/hooks/headwater.json` without the
/// hook entries of the step, and how many it held, for a selection that does
/// not read the file. `None` where it holds none. The text is `None` where
/// nothing is left of the file.
///
/// An entry of the step is one whose command this release or an earlier one
/// writes, under the event and the matcher it writes it for. A group, an event
/// and `hooks` go with their last entry. In the hook file of the Copilot CLI,
/// the `version` member is the step's too, so nothing is left of a file that
/// holds that member alone.
pub fn without_hook_entries(config: Config, existing: &[u8]) -> Option<(Option<String>, usize)> {
    use headwater_yaml::json::Json;
    let mut root = members_of(existing).ok()?;
    let at = root.iter().position(|(name, _)| name == "hooks")?;
    let Json::Object(events) = &mut root[at].1 else {
        return None;
    };
    let mut removed = 0;
    for entry in HOOK_ENTRIES {
        let (now, mut ours) = entry.commands_in(config);
        ours.push(now);
        let Some(place) = events.iter().position(|(name, _)| name == entry.event) else {
            continue;
        };
        let Json::Array(groups) = &mut events[place].1 else {
            continue;
        };
        groups.retain_mut(|group| {
            let Json::Object(members) = group else {
                return true;
            };
            if matcher_of(members) != entry.matcher {
                return true;
            }
            let Some(hooks) = hooks_of(members) else {
                return true;
            };
            let before = hooks.len();
            hooks.retain(|hook| {
                !command_of(hook).is_some_and(|text| ours.iter().any(|o| o == text))
            });
            removed += before - hooks.len();
            before == hooks.len() || !hooks.is_empty()
        });
        if groups.is_empty() {
            events.remove(place);
        }
    }
    if removed == 0 {
        return None;
    }
    if events.is_empty() {
        root.remove(at);
    }
    let ours = |name: &str| config == Config::Hooks && name == HOOK_FILE_VERSION.0;
    let nothing = root.iter().all(|(name, _)| ours(name));
    let left = (!nothing).then(|| Json::Object(root).render_pretty());
    Some((left, removed))
}

/// Every string under a `command` key of a JSON file, at any depth, or the
/// whole text where the file is not one JSON object.
pub fn commands(existing: &[u8]) -> Vec<String> {
    use headwater_yaml::json::Json;
    fn walk(value: &Json, into: &mut Vec<String>) {
        match value {
            Json::Array(items) => items.iter().for_each(|item| walk(item, into)),
            Json::Object(members) => {
                for (name, value) in members {
                    match value {
                        Json::String(text) if name == "command" => into.push(text.clone()),
                        _ => walk(value, into),
                    }
                }
            }
            _ => {}
        }
    }
    let mut found = Vec::new();
    match members_of(existing) {
        Ok(members) => walk(&Json::Object(members), &mut found),
        Err(_) => found.push(String::from_utf8_lossy(existing).into_owned()),
    }
    found
}

/// Whether a `.mcp.json` holds a `headwater` server, edited or not.
pub fn holds_the_server(existing: &[u8]) -> bool {
    use headwater_yaml::json::Json;
    members_of(existing).is_ok_and(|root| {
        root.iter().any(|(name, value)| match value {
            Json::Object(servers) if name == "mcpServers" => {
                servers.iter().any(|(server, _)| server == "headwater")
            }
            _ => false,
        })
    })
}

/// A value that was read, as one to write. A number is written back as it
/// stood.
fn json_of(value: crate::strict_json::Value) -> headwater_yaml::json::Json {
    use crate::strict_json::Value;
    use headwater_yaml::json::Json;
    match value {
        Value::Null => Json::Raw("null".to_string()),
        Value::Bool(value) => Json::Bool(value),
        Value::Number(text) => Json::Raw(text),
        Value::String(text) => Json::String(text),
        Value::Array(items) => Json::Array(items.into_iter().map(json_of).collect()),
        Value::Object(members) => Json::Object(
            members
                .into_iter()
                .map(|(name, value)| (name, json_of(value)))
                .collect(),
        ),
    }
}

/// The member `key` of an object, appended with `empty` where it is absent.
fn member<'a>(
    members: &'a mut Vec<(String, headwater_yaml::json::Json)>,
    key: &str,
    empty: headwater_yaml::json::Json,
) -> &'a mut headwater_yaml::json::Json {
    let at = match members.iter().position(|(name, _)| name == key) {
        Some(at) => at,
        None => {
            members.push((key.to_string(), empty));
            members.len() - 1
        }
    };
    &mut members[at].1
}

/// Add each hook entry the file lacks, give each entry of an earlier release
/// the command of this one, and count both.
///
/// An entry that an earlier release wrote keeps its place and its timeout. A
/// second one for the same hook goes, because two would run the hook twice.
fn merge_settings(
    config: Config,
    root: &mut Vec<(String, headwater_yaml::json::Json)>,
) -> Result<(usize, usize), String> {
    use headwater_yaml::json::Json;
    let (mut added, mut replaced) = (0, 0);
    for entry in HOOK_ENTRIES {
        let Json::Object(events) = member(root, "hooks", Json::Object(Vec::new())) else {
            return Err("its `hooks` member is not an object".to_string());
        };
        let Json::Array(groups) = member(events, entry.event, Json::Array(Vec::new())) else {
            return Err(format!(
                "its `hooks.{}` member is not an array",
                entry.event
            ));
        };
        let (command, earlier) = entry.commands_in(config);
        let mut ours: Vec<&mut Vec<Json>> = Vec::new();
        for group in groups.iter_mut() {
            let Json::Object(members) = group else {
                continue;
            };
            if matcher_of(members) != entry.matcher {
                continue;
            }
            let Json::Array(hooks) = member(members, "hooks", Json::Array(Vec::new())) else {
                return Err(format!(
                    "a group of `hooks.{}` holds a `hooks` member that is not an array",
                    entry.event
                ));
            };
            ours.push(hooks);
        }
        let holds = |hook: &Json| command_of(hook) == Some(command.as_str());
        let mut present = ours.iter().any(|hooks| hooks.iter().any(holds));
        for hooks in &mut ours {
            hooks.retain_mut(|hook| {
                if !command_of(hook).is_some_and(|text| earlier.iter().any(|e| e == text)) {
                    return true;
                }
                replaced += 1;
                let keep = !present;
                if let (true, Json::Object(members)) = (keep, hook) {
                    *member(members, "command", Json::Bool(false)) = Json::string(command.clone());
                }
                present = true;
                keep
            });
        }
        if present {
            continue;
        }
        let hook = Json::Object(vec![
            ("type".to_string(), Json::string("command")),
            ("command".to_string(), Json::string(command)),
            ("timeout".to_string(), Json::Raw(entry.timeout.to_string())),
        ]);
        added += 1;
        if let Some(hooks) = ours.into_iter().next() {
            hooks.push(hook);
            continue;
        }
        let mut members = Vec::new();
        if let Some(matcher) = entry.matcher {
            members.push(("matcher".to_string(), Json::string(matcher)));
        }
        members.push(("hooks".to_string(), Json::Array(vec![hook])));
        groups.push(Json::Object(members));
    }
    Ok((added, replaced))
}

/// The `command` of one hook of a group, where it is a string.
fn command_of(hook: &headwater_yaml::json::Json) -> Option<&str> {
    use headwater_yaml::json::Json;
    let Json::Object(members) = hook else {
        return None;
    };
    members.iter().find_map(|(name, value)| match value {
        Json::String(text) if name == "command" => Some(text.as_str()),
        _ => None,
    })
}

/// The `hooks` of a group, where it is an array.
fn hooks_of(
    members: &mut [(String, headwater_yaml::json::Json)],
) -> Option<&mut Vec<headwater_yaml::json::Json>> {
    members.iter_mut().find_map(|(name, value)| match value {
        headwater_yaml::json::Json::Array(hooks) if name == "hooks" => Some(hooks),
        _ => None,
    })
}

/// The `matcher` of a group, where it is a string.
fn matcher_of(members: &[(String, headwater_yaml::json::Json)]) -> Option<&str> {
    members.iter().find_map(|(name, value)| match value {
        headwater_yaml::json::Json::String(text) if name == "matcher" => Some(text.as_str()),
        _ => None,
    })
}

/// Add the `headwater` server where the file lacks it, and refuse one that
/// differs.
fn merge_mcp(root: &mut Vec<(String, headwater_yaml::json::Json)>) -> Result<usize, String> {
    use headwater_yaml::json::Json;
    let Json::Object(servers) = member(root, "mcpServers", Json::Object(Vec::new())) else {
        return Err("its `mcpServers` member is not an object".to_string());
    };
    let ours = mcp_server();
    match servers.iter().find(|(name, _)| name == "headwater") {
        Some((_, theirs)) if same(theirs, &ours) => Ok(0),
        Some(_) => Err(
            "its `headwater` member of `mcpServers` differs from the entry of this release"
                .to_string(),
        ),
        None => {
            servers.push(("headwater".to_string(), ours));
            Ok(1)
        }
    }
}

/// Whether two values are one, with the members of an object in any order.
fn same(left: &headwater_yaml::json::Json, right: &headwater_yaml::json::Json) -> bool {
    use headwater_yaml::json::Json;
    match (left, right) {
        (Json::Object(a), Json::Object(b)) => {
            a.len() == b.len()
                && a.iter().all(|(key, value)| {
                    b.iter()
                        .any(|(other, theirs)| other == key && same(value, theirs))
                })
        }
        (Json::Array(a), Json::Array(b)) => {
            a.len() == b.len() && a.iter().zip(b).all(|(x, y)| same(x, y))
        }
        _ => left == right,
    }
}

/// What a shipped file must not hold, each with the reason.
///
/// An identifier, a path or an internal skill of the repository that
/// maintains this engine names something an adopter does not have. The kind
/// names that only its package declares are held by the fixture that binds a
/// repository to another package (`tests/init_harness.rs`), because a kind
/// name is also an English word and only a lock says which ones a corpus has.
pub const FOREIGN: [(&str, &str); 11] = [
    (
        "HW-",
        "an identifier of the corpus that maintains this engine",
    ),
    ("docs/", "a path into that corpus"),
    ("engine/", "a path into the engine workspace"),
    ("tools/", "a path into that repository's tools"),
    (".githooks", "that repository's git hooks"),
    ("taxonomy-source", "that repository's package source"),
    ("hw-", "an internal agent or skill of the build order"),
    (
        "ste-editor",
        "an internal skill, for a language regime an adopter may not declare",
    ),
    ("repo-cleanup", "an internal skill"),
    (
        "headwater-engine",
        "an internal skill, for building the engine",
    ),
    ("headwater-product-owner", "an internal agent"),
];

/// Every entry of [`FOREIGN`] that a text holds, with its reason.
pub fn foreign(text: &str) -> Vec<(&'static str, &'static str)> {
    FOREIGN
        .iter()
        .copied()
        .filter(|(needle, _)| text.contains(needle))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A path under a regular file is refused on every platform, and an absent
    /// path under a directory, or under nothing, is absent.
    #[test]
    fn a_path_under_a_file_is_blocked_and_a_path_under_nothing_is_absent() {
        let root = std::env::temp_dir().join(format!(
            "headwater-cli-harness-blocked-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&root);
        let _gone = Gone(root.clone());
        std::fs::create_dir_all(root.join(".claude")).expect("the root is made");
        std::fs::write(root.join(".agents"), "a file where a directory goes\n").expect("writes");

        let under_a_file = ".agents/skills/a/SKILL.md";
        assert_eq!(blocked(&root, under_a_file).as_deref(), Some(".agents"));
        let refused = read(&root, under_a_file).expect_err("a path under a file is refused");
        assert!(
            refused.contains(".agents/skills/"),
            "the refusal names the path: {refused}"
        );

        for absent in [".claude/agents/x.md", ".github/x/y.md", "x.md"] {
            assert_eq!(blocked(&root, absent), None, "{absent}");
            assert_eq!(read(&root, absent), Ok(None), "{absent}");
        }
    }

    /// The bytes of a JSON path come from the file as it is at the write, and
    /// those of each other path are the decided ones (#2717).
    #[test]
    fn a_json_file_is_merged_again_at_its_write_and_no_other_file_is() {
        let root =
            std::env::temp_dir().join(format!("headwater-cli-to-write-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let _gone = Gone(root.clone());
        std::fs::create_dir_all(&root).expect("the root is made");
        let path = Config::Mcp.path();
        let on_disk = |text: &str| std::fs::write(root.join(path), text).expect("writes");
        let text = |bytes: Result<Vec<u8>, String>| {
            String::from_utf8(bytes.expect("the step writes")).expect("text")
        };

        on_disk("{\"hooks\":{}}");
        let merged = text(to_write(&root, path, "decided"));
        assert!(merged.contains("\"hooks\": {}"), "{merged}");
        assert!(merged.contains("\"headwater\": {"), "{merged}");

        // Another process put the entry there first, in a form of its own.
        let current = format!("{merged}\n\n");
        on_disk(&current);
        assert_eq!(text(to_write(&root, path, "decided")), current);

        on_disk("[]");
        assert_eq!(
            to_write(&root, path, "decided"),
            Err(format!(
                "cannot write {path}: it changed during the step, and it is not one JSON object"
            ))
        );

        for config in CONFIGS_OF_ANY {
            let at = root.join(config.path());
            std::fs::create_dir_all(at.parent().expect("a parent")).expect("made");
            std::fs::write(&at, "{\"other\":1}").expect("writes");
            let merged = text(to_write(&root, config.path(), "decided"));
            assert!(merged.contains("\"other\": 1"), "{config:?}: {merged}");
        }

        std::fs::write(root.join("a.md"), "on disk").expect("writes");
        assert_eq!(text(to_write(&root, "a.md", "decided")), "decided");
    }

    /// Two texts of one length are two texts, and a circle of links is no
    /// place that two paths share.
    #[cfg(unix)]
    #[test]
    fn two_paths_of_one_file_are_compared_by_their_text() {
        use std::os::unix::fs::symlink;
        let root =
            std::env::temp_dir().join(format!("headwater-cli-one-file-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let _gone = Gone(root.clone());
        std::fs::create_dir_all(&root).expect("the root is made");
        let file = |path: &str, bytes: &str| File {
            path: path.to_string(),
            bytes: bytes.to_string(),
        };
        symlink("a.md", root.join("b.md")).expect("linked");
        for there in [false, true] {
            if there {
                std::fs::write(root.join("a.md"), "one").expect("writes");
            }
            let refused =
                one_file_two_texts(&root, &[file("a.md", "one"), file("b.md", "two")], &[])
                    .expect_err("two texts of one length");
            assert!(refused.contains("a.md") && refused.contains("b.md"));
            let same = [file("a.md", "one"), file("b.md", "one")];
            assert_eq!(one_file_two_texts(&root, &same, &[]), Ok(()));
        }
        for (link, target) in [("c", "d"), ("d", "c")] {
            symlink(target, root.join(link)).expect("linked");
        }
        let circle = [file("c/x", "one"), file("d/x", "two")];
        assert_eq!(one_file_two_texts(&root, &circle, &[]), Ok(()));
        assert_eq!(place(&root.join("c/x")), None);
        // An absolute target replaces the path, and `..` leaves a directory.
        symlink(root.join("e/../f"), root.join("g")).expect("linked");
        assert_eq!(place(&root.join("g/x")), place(&root.join("f/x")));
        assert_ne!(place(&root.join("g/x")), None);
    }

    /// The step finds the place of the policy block by the shipped text. An
    /// edit of the skill that moves an anchor fails here, and not in the
    /// repository of an adopter whose skill lost the reference.
    #[test]
    fn the_shipped_orient_skill_holds_each_anchor_of_the_policy_block_once() {
        let orient = SET
            .iter()
            .find(|member| member.name == POLICY_MEMBER)
            .expect("the set holds the member");
        for anchor in POLICY_ANCHORS {
            assert_eq!(orient.text.matches(anchor).count(), 1, "{anchor:?}");
            // The anchor ends a paragraph, so the block is a paragraph too.
            let at = orient.text.find(anchor).expect("counted") + anchor.len();
            assert!(orient.text[at..].starts_with('\n'), "{anchor:?}");
        }
        let place = |heading: &str| orient.text.find(heading).expect("the heading");
        let first = orient.text.find(POLICY_ANCHORS[0]).expect("counted");
        let second = orient.text.find(POLICY_ANCHORS[1]).expect("counted");
        assert!(place("## Before you change a file") < first);
        assert!(first < place("## Before you answer from a record"));
        assert!(place("## Before your final answer") < second);
        assert!(!names_a_policy(orient.text.as_bytes()));
    }

    /// The policy reaches one member, in two places, and no other byte.
    #[test]
    fn the_policy_adds_two_blocks_to_the_orient_skill_and_nothing_to_another_member() {
        let path = "docs/agent-policy.md";
        let block = policy_block(path);
        assert!(block.starts_with('\n') && block.ends_with(".\n"), "{block}");
        assert!(block.contains(&format!("`{path}`")), "{block}");
        for member in SET {
            let rendered = member.rendered(None, Some(path));
            assert_eq!(member.rendered(None, None), member.text, "{}", member.name);
            if member.name != POLICY_MEMBER {
                assert_eq!(rendered, member.text, "{}", member.name);
                continue;
            }
            assert_eq!(rendered.matches(&block).count(), 2);
            assert_eq!(rendered.matches(path).count(), 2);
            assert_eq!(rendered.replace(&block, ""), member.text);
            for anchor in POLICY_ANCHORS {
                assert!(
                    rendered.contains(&format!("{anchor}{block}\n")),
                    "{anchor:?}"
                );
            }
            assert!(names_a_policy(rendered.as_bytes()));
        }
        // The files of the set carry what the members render.
        for (tool, count) in [
            (None, 2),
            (Some(Tool::ClaudeCode), 1),
            (Some(Tool::Codex), 1),
        ] {
            let plain = files_for(tool, None);
            let named = files_for(tool, Some(path));
            assert_eq!(plain.len(), named.len());
            let moved: Vec<&File> = named
                .iter()
                .zip(&plain)
                .filter(|(with, without)| with != without)
                .map(|(with, _)| with)
                .collect();
            assert_eq!(moved.len(), count, "{tool:?}");
            for file in moved {
                assert!(file.path.contains(POLICY_MEMBER), "{}", file.path);
                assert_eq!(
                    classify(Some(file.bytes.as_bytes()), &file.bytes),
                    Found::Current
                );
            }
        }
        // A copy that the step wrote for another path, or for none, is the
        // step's own, and the step writes over it.
        let other = installed(&with_policy(SET[0].text, "POLICY.md"));
        let none = installed(SET[0].text);
        let current = installed(&with_policy(SET[0].text, path));
        assert_eq!(classify(Some(other.as_bytes()), &current), Found::Earlier);
        assert_eq!(classify(Some(none.as_bytes()), &current), Found::Earlier);
        assert_eq!(classify(Some(current.as_bytes()), &none), Found::Earlier);
    }

    /// The Copilot CLI gets the agent without the two texts on `effort`, and
    /// every other rendering of every member is the shipped text (#2553).
    #[test]
    fn the_copilot_cli_alone_gets_the_agent_without_its_effort() {
        for member in SET {
            for tool in [None, Some(Tool::ClaudeCode), Some(Tool::Codex)] {
                assert_eq!(member.rendered(tool, None), member.text, "{}", member.name);
            }
            let copilot = member.rendered(Some(Tool::CopilotCli), None);
            if member.form != Form::Agent {
                assert_eq!(copilot, member.text, "{}", member.name);
                continue;
            }
            for gone in EFFORT_TEXTS {
                assert_eq!(member.text.matches(gone).count(), 1, "{gone:?}");
            }
            assert!(!copilot.contains("effort"), "{copilot}");
            assert!(
                copilot.contains("fails on a model it does not have.\n---\n"),
                "{copilot}"
            );
            let taken: usize = EFFORT_TEXTS.iter().map(|gone| gone.len()).sum();
            assert_eq!(copilot.len() + taken, member.text.len());
        }
    }

    /// A scratch tree that removes itself, so a failed case leaves nothing in
    /// the temporary directory.
    struct Gone(std::path::PathBuf);

    impl Drop for Gone {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn no_member_of_the_set_holds_a_name_of_the_corpus_that_maintains_this_engine() {
        let found: Vec<String> = SET
            .iter()
            .flat_map(|member| {
                foreign(member.text)
                    .into_iter()
                    .map(move |(needle, why)| format!("{} holds `{needle}`: {why}", member.name))
            })
            .collect();
        assert!(found.is_empty(), "{}", found.join("\n"));
    }

    #[test]
    fn a_text_that_cites_a_decision_of_this_corpus_is_refused() {
        let found = foreign("as HW-DR-0052 rules, a settled document is current");
        assert_eq!(found.first().map(|(needle, _)| *needle), Some("HW-"));
        assert!(foreign("run `headwater explain <path>`").is_empty());
    }

    #[test]
    fn no_member_is_named_as_internal() {
        for member in SET {
            assert!(
                member.name.starts_with("headwater-") && foreign(member.name).is_empty(),
                "{} is named as an internal file",
                member.name
            );
        }
    }

    #[test]
    fn every_member_declares_the_name_the_harness_addresses_it_by() {
        for member in SET {
            let declared = member
                .text
                .lines()
                .find_map(|line| line.strip_prefix("name: "))
                .map(str::trim);
            assert_eq!(declared, Some(member.name));
            assert!(
                member.text.ends_with('\n'),
                "{} ends with a newline",
                member.name
            );
        }
    }

    /// The Copilot CLI parses front matter as YAML and drops a member it cannot
    /// parse, so each member's front matter loads under a strict YAML reader
    /// and is a mapping with a name and a description. The agent names no
    /// model, because Claude Code and the Copilot CLI spell model IDs apart
    /// and Copilot's `task` dispatch fails on one it does not have (#2455).
    #[test]
    fn every_member_has_front_matter_a_strict_yaml_reader_accepts() {
        for member in SET {
            let mut lines = member.text.lines();
            assert_eq!(
                lines.next(),
                Some("---"),
                "{} opens front matter",
                member.name
            );
            let front: Vec<&str> = lines.take_while(|line| *line != "---").collect();
            let loaded = headwater_yaml::load(&(front.join("\n") + "\n"))
                .unwrap_or_else(|errors| panic!("{}: {errors:?}", member.name));
            let map = loaded
                .value
                .as_map()
                .unwrap_or_else(|| panic!("{} front matter is a mapping", member.name));
            let scalar = |key: &str| {
                map.get(key)
                    .and_then(|value| value.value.as_scalar())
                    .map(|scalar| scalar.text.clone())
            };
            assert_eq!(scalar("name").as_deref(), Some(member.name));
            assert!(
                scalar("description").is_some_and(|text| !text.trim().is_empty()),
                "{} has a description",
                member.name
            );
            if member.form == Form::Agent {
                assert!(map.get("model").is_none(), "{} names no model", member.name);
            }
        }
    }

    #[test]
    fn the_set_is_nine_paths_and_no_two_are_one() {
        let paths: Vec<String> = files().into_iter().map(|file| file.path).collect();
        let distinct: std::collections::BTreeSet<&String> = paths.iter().collect();
        assert_eq!(paths.len(), 9);
        assert_eq!(distinct.len(), 9);
        for config in CONFIGS {
            assert!(!paths.iter().any(|path| path == config.path()));
        }
    }

    /// #2692: the two files of the Copilot CLI are paths of that selection
    /// alone. The mutant that puts either into the set of no selection, or
    /// that leaves either out of the paths a selection can leave out, fails
    /// here.
    #[test]
    fn the_paths_under_the_folder_of_github_belong_to_the_copilot_cli_alone() {
        let under = |tool: Option<Tool>| -> Vec<String> {
            let configs: &[Config] = match tool {
                Some(Tool::CopilotCli) => &COPILOT_CONFIGS,
                Some(Tool::Codex) => &[],
                _ => &CONFIGS,
            };
            files_for(tool, None)
                .into_iter()
                .map(|file| file.path)
                .chain(configs.iter().map(|config| config.path().to_string()))
                .filter(|path| path.starts_with(".github/"))
                .collect()
        };
        assert_eq!(
            under(Some(Tool::CopilotCli)),
            [
                ".github/agents/headwater-maintainer.agent.md",
                ".github/hooks/headwater.json"
            ]
        );
        for tool in [None, Some(Tool::ClaudeCode), Some(Tool::Codex)] {
            assert_eq!(under(tool), [""; 0], "{tool:?}");
        }
        // No file of the Copilot CLI is under `.claude/`.
        assert!(!files_for(Some(Tool::CopilotCli), None)
            .iter()
            .any(|file| file.path.starts_with(".claude/")));
        assert!(!COPILOT_CONFIGS.contains(&Config::Settings));

        // Every path of each selection is a path that a selection can leave
        // out, and each such path is there one time.
        let any: Vec<String> = files_of_any(None).into_iter().map(|f| f.path).collect();
        assert_eq!(any.len(), 10, "{any:?}");
        assert_eq!(
            any[..9],
            files().into_iter().map(|f| f.path).collect::<Vec<_>>()[..]
        );
        for tool in [Tool::ClaudeCode, Tool::CopilotCli, Tool::Codex] {
            for file in files_for(Some(tool), None) {
                assert_eq!(any.iter().filter(|path| **path == file.path).count(), 1);
            }
        }
        assert_eq!(CONFIGS_OF_ANY.len(), 3);
        for config in CONFIGS.iter().chain(&COPILOT_CONFIGS) {
            assert!(CONFIGS_OF_ANY.contains(config));
        }
    }

    /// #2692: the hook file of the Copilot CLI is `version` and then the
    /// entries of the settings file, member for member. A command differs in
    /// two places and no other: the folder of `lib.local.sh`, and the name of
    /// that folder on the call of the verb. The event on the call of the
    /// `write` after an edit is in both forms.
    #[test]
    fn the_hook_file_of_the_copilot_cli_is_the_version_and_the_entries_of_the_settings_file() {
        let Merged::Write {
            bytes: settings, ..
        } = merge(Config::Settings, None)
        else {
            panic!("a fresh settings file is written");
        };
        let Merged::Write {
            bytes,
            absent: true,
            added,
            replaced: 0,
        } = merge(Config::Hooks, None)
        else {
            panic!("{:?}", merge(Config::Hooks, None));
        };
        assert_eq!(added, HOOK_ENTRIES.len());
        // The settings file, with one member before `hooks`, the folder of
        // the hook file, and that folder named on each call of the verb.
        assert!(!settings.contains(".github") && !settings.contains(FOR));
        let moved = settings
            .replacen("{\n", "{\n  \"version\": 1,\n", 1)
            .replace(
                "hw_hooks=\\\"${CLAUDE_PROJECT_DIR:-.}/.claude/hooks\\\"; ",
                "hw_hooks=\\\"${CLAUDE_PROJECT_DIR:-.}/.github/hooks\\\"; ",
            )
            .replace("{ hw_m=$(", "{ hw_m=$(HEADWATER_HOOK_FOR=copilot-cli ");
        assert_eq!(bytes, moved, "{bytes}");
        assert_eq!(bytes.matches(".github/hooks").count(), HOOK_ENTRIES.len());
        assert_eq!(bytes.matches(FOR).count(), HOOK_ENTRIES.len() - 1);
        assert!(!bytes.contains(".claude"), "{bytes}");
        assert_eq!(
            merge(Config::Hooks, Some(bytes.as_bytes())),
            Merged::Current
        );

        // A hook file that holds the settings form is one that the step wrote
        // before the hook file had a form of its own. Each of its 7 commands
        // is replaced, the member is added where the file lacks it, and each
        // entry keeps its place.
        let slice_2 = settings.replacen("{\n", "{\n  \"version\": 1,\n", 1);
        for was in [&settings, &slice_2] {
            let Merged::Write {
                bytes: again,
                absent: false,
                added: 0,
                replaced,
            } = merge(Config::Hooks, Some(was.as_bytes()))
            else {
                panic!("{:?}", merge(Config::Hooks, Some(was.as_bytes())));
            };
            assert_eq!(replaced, HOOK_ENTRIES.len());
            assert_eq!(again, bytes);
        }
        // The settings file takes no such member, and it gives the form of the
        // hook file its own form in the same way.
        assert_eq!(
            merge(Config::Settings, Some(settings.as_bytes())),
            Merged::Current
        );
        let Merged::Write {
            bytes: back,
            added: 0,
            replaced,
            ..
        } = merge(Config::Settings, Some(bytes.as_bytes()))
        else {
            panic!("{:?}", merge(Config::Settings, Some(bytes.as_bytes())));
        };
        assert_eq!((back, replaced), (slice_2.clone(), HOOK_ENTRIES.len()));
        // Each form goes from each file where the selection leaves it out.
        for config in [Config::Settings, Config::Hooks] {
            for held in [&bytes, &slice_2] {
                let left = without_hook_entries(config, held.as_bytes());
                let (_, removed) = left.expect("the entries of the step");
                assert_eq!(removed, HOOK_ENTRIES.len(), "{config:?}");
            }
        }

        // Another version is a form that this release does not write.
        for other in ["2", "\"1\"", "1.0", "null", "[1]"] {
            let text = bytes.replacen("\"version\": 1", &format!("\"version\": {other}"), 1);
            assert_eq!(
                merge(Config::Hooks, Some(text.as_bytes())),
                Merged::Foreign("its `version` member is not 1".to_string()),
                "{other}"
            );
        }

        // Without the entries of the step, the member alone is nothing, and a
        // member of the adopter is something. The settings file keeps a
        // `version` member, which is the adopter's there.
        assert_eq!(
            without_hook_entries(Config::Hooks, bytes.as_bytes()),
            Some((None, HOOK_ENTRIES.len()))
        );
        let theirs = bytes.replacen("{\n", "{\n  \"mine\": true,\n", 1);
        assert_eq!(
            without_hook_entries(Config::Hooks, theirs.as_bytes()),
            Some((
                Some("{\n  \"mine\": true,\n  \"version\": 1\n}\n".to_string()),
                HOOK_ENTRIES.len()
            ))
        );
        assert_eq!(
            without_hook_entries(Config::Settings, bytes.as_bytes()),
            Some((
                Some("{\n  \"version\": 1\n}\n".to_string()),
                HOOK_ENTRIES.len()
            ))
        );
    }

    #[test]
    fn each_entry_is_one_line_that_calls_a_moment_and_names_no_file_of_this_corpus() {
        let places = [
            (Place::Repository, "$(", ".claude/hooks", ".github"),
            (
                Place::Copilot,
                "$(HEADWATER_HOOK_FOR=copilot-cli ",
                ".github/hooks",
                ".claude",
            ),
        ];
        for (entry, (place, calls, folder, other)) in HOOK_ENTRIES
            .iter()
            .flat_map(|entry| places.map(|place| (entry, place)))
        {
            let command = entry.command_in(place);
            assert_eq!(command == entry.command(), place == Place::Repository);
            let is_a_moment = crate::hook::MOMENTS
                .iter()
                .any(|moment| moment.name == entry.hook);
            // The entry on `SessionStart` calls no verb: an engine with no
            // such moment could answer 2, and 2 blocks.
            assert_eq!(is_a_moment, entry.hook != SESSION, "{}", entry.hook);
            assert_eq!(
                command.contains(&format!("\"$hw_e\" hook {} ", entry.hook)),
                is_a_moment
            );
            // Only the entry after an edit names its event to the verb.
            let after = entry.event == "PostToolUse";
            let named = if after {
                "HEADWATER_HOOK_EVENT=PostToolUse "
            } else {
                ""
            };
            assert_eq!(
                command.contains(&format!("{{ hw_m={calls}{named}\"$hw_e\" hook ")),
                is_a_moment,
                "{command}"
            );
            assert_eq!(command.contains(EVENT), after, "{command}");
            assert_eq!(command.contains(AFTER), after, "{command}");
            // Only the form of the hook file names its folder to the verb.
            assert_eq!(
                command.contains(FOR),
                is_a_moment && place == Place::Copilot,
                "{command}"
            );
            let hooks = format!("hw_hooks=\"${{CLAUDE_PROJECT_DIR:-.}}/{folder}\"; ");
            assert_eq!(command.matches(&hooks).count(), 1, "{command}");
            assert!(!command.contains(other), "{command}");
            assert_eq!(local_folder(Some(COPILOT)), ".github/hooks");
            for none in [None, Some(""), Some("claude-code"), Some("copilot-cli ")] {
                assert_eq!(local_folder(none), ".claude/hooks", "{none:?}");
            }
            assert!(!command.contains("WITH") && !command.contains("ENTRY"));
            assert!(!command.contains('\n') && command.ends_with("exit 0"));
            for left in [
                "MOMENT",
                "UNDONE",
                "<copilot>",
                "<other>",
                "<read>",
                "<line>",
                "<not loaded>",
            ] {
                assert!(!command.contains(left), "{left} is left in: {command}");
            }
            // The `sh` of Git for Windows reads this pair as one backslash.
            assert!(!command.contains("\\\\"), "{command}");
            // `.githooks` and the rest of the list, over the text an adopter commits.
            assert_eq!(foreign(&command), vec![], "{command}");
        }
    }

    /// The verb prints the line for no engine from the text of `lib.sh`, and
    /// an entry prints it from its own line. One reader and one sentence are
    /// in both, so the two cannot differ on a declaration.
    #[test]
    fn the_shared_hook_text_holds_the_reader_and_the_sentence_of_each_entry() {
        let shared = include_str!("../harness/hooks/lib.sh");
        for (name, part) in [("READ_SOURCE", READ_SOURCE), ("SOURCE_LINE", SOURCE_LINE)] {
            let line = format!("\n    {}\n", part.trim_end());
            assert_eq!(shared.matches(&line).count(), 1, "lib.sh holds {name} once");
            for moment in ["write", "review", SESSION] {
                let entry = HOOK_ENTRIES
                    .iter()
                    .find(|entry| entry.hook == moment)
                    .expect("an entry");
                assert!(entry.command().contains(part), "{moment} holds {name}");
                assert!(
                    entry.command_in(Place::Plugin("1.2.3")).contains(part),
                    "{moment} of the plugin holds {name}"
                );
            }
        }
        // The plugin learns from these words that a project commits the entry.
        let session = HOOK_ENTRIES[6].command();
        assert!(session.contains(SESSION_UNDONE), "{session}");
        let rendered = headwater_yaml::json::Json::string(session).render();
        assert!(rendered.contains(SESSION_UNDONE), "{rendered}");
        // The class of the reader and the class of the step are one list.
        let marks = crate::harness_selection::SOURCE_MARKS;
        let class = r"*[!-A-Za-z0-9_./:@+~#,\(\)=?%\&\ ]*";
        assert!(READ_SOURCE.contains(class), "{READ_SOURCE}");
        let mut listed: Vec<char> = class
            .trim_start_matches("*[!")
            .trim_end_matches("]*")
            .replace("A-Za-z0-9", "")
            .chars()
            .filter(|c| *c != '\\')
            .collect();
        let mut stated: Vec<char> = marks.chars().collect();
        listed.sort_unstable();
        stated.sort_unstable();
        assert_eq!(listed, stated);
        let most = crate::harness_selection::SOURCE_AT_MOST;
        assert!(READ_SOURCE.contains(&format!("-le {most} ]")));
    }

    /// `fixtures/hooks-0.17.0/settings.json` is what `init --harness` of
    /// release 0.17.0 wrote. Each of its commands is one that this release
    /// knows as its own, or the step would add a second entry beside it.
    #[test]
    fn the_settings_of_0_17_0_hold_six_entries_that_this_release_replaces() {
        let frozen = include_str!("../fixtures/hooks-0.17.0/settings.json");
        let held = commands(frozen.as_bytes());
        assert_eq!(held.len(), 6);
        for entry in HOOK_ENTRIES {
            let earlier = entry.earlier_commands();
            match entry.command_0_17() {
                Some(command) => {
                    assert!(held.contains(&command), "{}: {command}", entry.hook);
                    // Release 0.18.0 moved the two that speak, and no other.
                    let speaks = ["write", "review"].contains(&entry.hook);
                    assert_eq!(command != entry.command_0_18(), speaks, "{}", entry.hook);
                    assert!(earlier.contains(&command), "{}", entry.hook);
                    // The two forms of 0.19.0 to 0.21.1 of the one that moved.
                    let after = 2 * usize::from(entry.event == AFTER);
                    assert_eq!(earlier.len(), 2 + usize::from(speaks) + after);
                }
                None => assert_eq!(earlier, [entry.command_0_18()], "{}", entry.hook),
            }
            for place in [Place::Repository, Place::Copilot] {
                assert!(!earlier.contains(&entry.command_in(place)));
            }
        }
        // Each of the six moved, because each one loads `lib.local.sh`.
        let moved = HOOK_ENTRIES
            .iter()
            .filter(|entry| {
                entry
                    .command_0_17()
                    .is_some_and(|was| was != entry.command())
            })
            .count();
        assert_eq!(moved, 6);
        let Merged::Write {
            bytes,
            absent: false,
            added: 1,
            replaced: 6,
        } = merge(Config::Settings, Some(frozen.as_bytes()))
        else {
            panic!("{:?}", merge(Config::Settings, Some(frozen.as_bytes())));
        };
        let Merged::Write { bytes: fresh, .. } = merge(Config::Settings, None) else {
            panic!("an absent file is written");
        };
        assert_eq!(bytes, fresh);
        assert_eq!(
            merge(Config::Settings, Some(bytes.as_bytes())),
            Merged::Current
        );
        assert_eq!(
            without_hook_entries(Config::Settings, frozen.as_bytes()),
            Some((None, 6)),
            "a selection that leaves the settings out removes each one"
        );
    }

    /// `fixtures/hooks-0.18.0/settings.json` is what `init --harness` of
    /// release 0.18.0 wrote. Each of its 7 commands moved, the one on
    /// `SessionStart` too, which no release before it wrote.
    #[test]
    fn the_settings_of_0_18_0_hold_seven_entries_that_this_release_replaces() {
        let frozen = include_str!("../fixtures/hooks-0.18.0/settings.json");
        let held = commands(frozen.as_bytes());
        assert_eq!(held, HOOK_ENTRIES.map(|entry| entry.command_0_18()));
        let Merged::Write {
            bytes,
            absent: false,
            added: 0,
            replaced: 7,
        } = merge(Config::Settings, Some(frozen.as_bytes()))
        else {
            panic!("{:?}", merge(Config::Settings, Some(frozen.as_bytes())));
        };
        let Merged::Write { bytes: fresh, .. } = merge(Config::Settings, None) else {
            panic!("an absent file is written");
        };
        assert_eq!(bytes, fresh);
        assert_eq!(
            without_hook_entries(Config::Settings, frozen.as_bytes()),
            Some((None, 7)),
            "a selection that leaves the settings out removes each one"
        );
    }

    /// `fixtures/hooks-0.21.1/settings.json` is what `init --harness` of each
    /// release from 0.19.0 to 0.21.1 wrote. One of its 7 commands moved, the
    /// `write` after an edit (#2890). Each file takes either form of it, because
    /// one file can stand behind both paths.
    #[test]
    fn the_settings_of_0_21_1_hold_one_entry_that_this_release_replaces() {
        let frozen = include_str!("../fixtures/hooks-0.21.1/settings.json");
        let held = commands(frozen.as_bytes());
        let of = |place: Place| HOOK_ENTRIES.map(|entry| entry.command_0_21(place));
        assert_eq!(held, of(Place::Repository));
        let moved: Vec<_> = HOOK_ENTRIES
            .iter()
            .filter(|entry| !held.contains(&entry.command()))
            .map(|entry| (entry.event, entry.hook))
            .collect();
        assert_eq!(moved, [("PostToolUse", "write")]);

        let quoted = |command: String| headwater_yaml::json::Json::string(command).render();
        let mut hooks = frozen.replacen("{\n", "{\n  \"version\": 1,\n", 1);
        for (was, copilot) in of(Place::Repository).into_iter().zip(of(Place::Copilot)) {
            hooks = hooks.replace(&quoted(was), &quoted(copilot));
        }
        assert_eq!(commands(hooks.as_bytes()), of(Place::Copilot));
        for (config, held, expected) in [
            (Config::Settings, frozen, 1),
            (Config::Settings, hooks.as_str(), 7),
            (Config::Hooks, hooks.as_str(), 1),
            (Config::Hooks, frozen, 7),
        ] {
            let Merged::Write {
                bytes,
                absent: false,
                added: 0,
                replaced,
            } = merge(config, Some(held.as_bytes()))
            else {
                panic!("{config:?}: {:?}", merge(config, Some(held.as_bytes())));
            };
            assert_eq!(replaced, expected, "{config:?}");
            assert_eq!(merge(config, Some(bytes.as_bytes())), Merged::Current);
            let left = without_hook_entries(config, held.as_bytes());
            assert_eq!(left.expect("the entries of the step").1, 7, "{config:?}");
        }
    }

    #[test]
    fn a_fresh_settings_file_holds_every_entry_and_a_second_merge_writes_nothing() {
        let Merged::Write {
            bytes,
            absent,
            added,
            replaced: 0,
        } = merge(Config::Settings, None)
        else {
            panic!("an absent file is written");
        };
        assert!(absent);
        assert_eq!(added, HOOK_ENTRIES.len());
        assert_eq!(
            merge(Config::Settings, Some(bytes.as_bytes())),
            Merged::Current
        );
        for entry in HOOK_ENTRIES {
            assert!(bytes.contains(&headwater_yaml::json::Json::string(entry.command()).render()));
        }
        let Merged::Write { bytes, .. } = merge(Config::Mcp, None) else {
            panic!("an absent file is written");
        };
        assert_eq!(merge(Config::Mcp, Some(bytes.as_bytes())), Merged::Current);
        assert!(bytes.contains("\"command\": \"headwater\""));
        assert!(bytes.contains("\"mcp\""));
    }

    #[test]
    fn a_merge_keeps_every_entry_of_the_adopter_in_its_place() {
        let theirs = r#"{"model": "x", "hooks": {"PreToolUse": [{"matcher": "Write|Edit", "hooks": [{"type": "command", "command": "mine.sh", "timeout": 5}]}, {"matcher": "Bash", "hooks": []}]}, "env": {"A": "1"}}"#;
        let Merged::Write {
            bytes,
            absent,
            added,
            replaced: 0,
        } = merge(Config::Settings, Some(theirs.as_bytes()))
        else {
            panic!("a file that lacks entries is written");
        };
        assert!(!absent);
        assert_eq!(added, HOOK_ENTRIES.len());
        let order = [
            "\"model\"",
            "\"hooks\"",
            "mine.sh",
            "hook write",
            "hook touch",
            "\"Bash\"",
            "hook read",
            "\"env\"",
        ];
        let at: Vec<usize> = order
            .iter()
            .map(|needle| {
                bytes
                    .find(needle)
                    .unwrap_or_else(|| panic!("{needle} is kept"))
            })
            .collect();
        assert!(at.windows(2).all(|pair| pair[0] < pair[1]), "{bytes}");
        assert!(bytes.contains("\"timeout\": 5"));
        assert_eq!(
            merge(Config::Settings, Some(bytes.as_bytes())),
            Merged::Current
        );
    }

    #[test]
    fn a_file_that_is_not_an_object_or_holds_another_headwater_server_is_refused() {
        for text in ["[1, 2]", "not json {", "{\"hooks\": []}"] {
            assert!(
                matches!(
                    merge(Config::Settings, Some(text.as_bytes())),
                    Merged::Foreign(_)
                ),
                "{text}"
            );
        }
        let other = r#"{"mcpServers": {"headwater": {"command": "./engine/target/release/headwater", "args": ["mcp"]}}}"#;
        assert!(matches!(
            merge(Config::Mcp, Some(other.as_bytes())),
            Merged::Foreign(_)
        ));
        let reordered = r#"{"mcpServers": {"other": {"command": "x"}, "headwater": {"args": ["mcp"], "command": "headwater"}}}"#;
        assert_eq!(
            merge(Config::Mcp, Some(reordered.as_bytes())),
            Merged::Current
        );
        let without = r#"{"mcpServers": {"other": {"command": "x"}}}"#;
        let Merged::Write { bytes, added, .. } = merge(Config::Mcp, Some(without.as_bytes()))
        else {
            panic!("a file without the server is written");
        };
        assert_eq!(added, 1);
        assert!(bytes.find("\"other\"") < bytes.find("\"headwater\""));
    }

    #[test]
    fn a_file_is_the_steps_own_only_while_its_record_agrees_with_it() {
        let current = installed("---\nname: x\n---\nnew\n");
        let earlier = installed("---\nname: x\n---\nold\n");
        assert_eq!(classify(None, &current), Found::Absent);
        assert_eq!(classify(Some(current.as_bytes()), &current), Found::Current);
        assert_eq!(classify(Some(earlier.as_bytes()), &current), Found::Earlier);
        let edited = earlier.replacen("old", "mine", 1);
        assert_eq!(classify(Some(edited.as_bytes()), &current), Found::Foreign);
        let unrecorded = "---\nname: x\n---\nold\n";
        assert_eq!(
            classify(Some(unrecorded.as_bytes()), &current),
            Found::Foreign
        );
        let appended = format!("{earlier}a line after the record\n");
        assert_eq!(
            classify(Some(appended.as_bytes()), &current),
            Found::Foreign
        );
        // This release's bytes with more after them are not this release.
        let grown = format!("{current}a line after the record\n");
        assert_eq!(classify(Some(grown.as_bytes()), &current), Found::Foreign);
        // Nor are they with more before them.
        let prefixed = format!("a line before the text\n{current}");
        assert_eq!(
            classify(Some(prefixed.as_bytes()), &current),
            Found::Foreign
        );
    }

    /// What git writes for a file it checks out with `core.autocrlf=true`.
    fn crlf(text: &str) -> String {
        text.replace('\n', "\r\n")
    }

    #[test]
    fn a_copy_git_checked_out_with_crlf_line_endings_is_the_steps_own() {
        for file in files() {
            assert!(
                !file.bytes.contains('\r'),
                "{} ships a carriage return, so a CRLF reading would change what it means",
                file.path
            );
            let checked_out = crlf(&file.bytes);
            assert_eq!(
                classify(Some(checked_out.as_bytes()), &file.bytes),
                Found::Current,
                "{} with CRLF line endings",
                file.path
            );
        }
        let current = installed("---\nname: x\n---\nnew\n");
        // Each `\r\n` is read alone, so mixed endings are still this release:
        // a file whose first line alone is CRLF, so that it ends in LF, and a
        // file whose first line alone is LF, so that it ends in CRLF.
        let first_line_only = current.replacen('\n', "\r\n", 1);
        assert_eq!(
            classify(Some(first_line_only.as_bytes()), &current),
            Found::Current
        );
        let all_but_first = crlf(&current).replacen("\r\n", "\n", 1);
        assert_eq!(
            classify(Some(all_but_first.as_bytes()), &current),
            Found::Current
        );
        let earlier = crlf(&installed("---\nname: x\n---\nold\n"));
        assert_eq!(classify(Some(earlier.as_bytes()), &current), Found::Earlier);
        // One changed byte above the record is an edit, in either ending.
        let edited = earlier.replacen("old", "mine", 1);
        assert_eq!(classify(Some(edited.as_bytes()), &current), Found::Foreign);
        let edited_current = crlf(&current).replacen("new", "neW", 1);
        assert_eq!(
            classify(Some(edited_current.as_bytes()), &current),
            Found::Foreign
        );
        // A carriage return that ends no line is a changed byte, not an ending.
        let stray = crlf(&current).replacen("new", "ne\rw", 1);
        assert_eq!(classify(Some(stray.as_bytes()), &current), Found::Foreign);
        // This release's bytes with more after them are not this release.
        let grown = crlf(&format!("{current}a line after the record\n"));
        assert_eq!(classify(Some(grown.as_bytes()), &current), Found::Foreign);
    }
}
