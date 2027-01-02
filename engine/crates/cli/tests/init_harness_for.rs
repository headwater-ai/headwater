// SPDX-License-Identifier: Apache-2.0
//! What `headwater init --harness` writes, checks and removes when the
//! repository names the one agent tool it uses (#2575).
//!
//! # The defect this file exists for
//!
//! The step wrote every skill twice, one copy for each directory a tool reads,
//! and `--check` held both copies. A team that uses one tool could not leave
//! the second copy out.
//!
//! # What it holds
//!
//! The set of each tool is read out of the column "Selections that hold it" of
//! the table in `docs/interfaces/headwater-init.md`, so the contract and the
//! binary cannot disagree. One case holds the three counts as numbers.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const TOOLS: [&str; 3] = ["claude-code", "copilot-cli", "codex"];
const CONSUMER: &str = ".headwater/taxonomy.yml";
const CLAUDE_AGENT: &str = ".claude/agents/headwater-maintainer.md";
const CLAUDE_HOOKS: &str = ".claude/settings.json";
const COPILOT_AGENT: &str = ".github/agents/headwater-maintainer.agent.md";
const COPILOT_HOOKS: &str = ".github/hooks/headwater.json";
const COPILOT_SETTINGS: &str = ".github/copilot/settings.json";
const DECLARATION: &str = "# A declaration.\ntaxonomy:\n  package: acme/one\n  version: 1.0.0\n\
                           \ncorpus:\n  root: docs\n";

fn repository() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../..")
        .canonicalize()
        .expect("the repository root resolves")
}

/// A scratch directory, removed when dropped. `label` names the case, because
/// cargo runs the cases of one target as threads of one process.
struct Scratch(PathBuf);

impl Scratch {
    fn empty(label: &str) -> Scratch {
        let at = std::env::temp_dir().join(format!(
            "headwater-cli-init-harness-for-{}-{label}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&at);
        std::fs::create_dir_all(&at).expect("the scratch directory is made");
        Scratch(at)
    }

    /// A repository with a declaration that names no tool.
    fn bound(label: &str) -> Scratch {
        let scratch = Scratch::empty(label);
        scratch.write(CONSUMER, DECLARATION);
        scratch
    }

    /// The same, with every file of the set installed.
    fn installed(label: &str) -> Scratch {
        let scratch = Scratch::bound(label);
        succeeded(&scratch.run(&["init", "--harness"]), "a full install");
        assert_eq!(scratch.harness_files(), every_path());
        scratch
    }

    fn write(&self, path: &str, text: impl AsRef<[u8]>) {
        let at = self.0.join(path);
        std::fs::create_dir_all(at.parent().expect("a parent")).expect("made");
        std::fs::write(at, text).expect("writes");
    }

    fn read(&self, path: &str) -> String {
        std::fs::read_to_string(self.0.join(path)).expect("reads")
    }

    fn select(&self, value: &str) {
        self.write(CONSUMER, format!("{DECLARATION}harness: {value}\n"));
    }

    fn run(&self, arguments: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_headwater"))
            .args(arguments)
            .arg("--root")
            .arg(&self.0)
            .output()
            .expect("the binary runs")
    }

    fn check(&self) -> Output {
        self.run(&["init", "--harness", "--check"])
    }

    /// Every file of the tree and its bytes. A link is an entry of its own.
    fn tree(&self) -> BTreeMap<String, Vec<u8>> {
        fn walk(base: &Path, at: &Path, into: &mut BTreeMap<String, Vec<u8>>) {
            for entry in std::fs::read_dir(at).expect("lists").flatten() {
                let path = entry.path();
                let kind = entry.file_type().expect("a type");
                if kind.is_dir() {
                    walk(base, &path, into);
                    continue;
                }
                let bytes = match kind.is_symlink() {
                    true => b"a link".to_vec(),
                    false => std::fs::read(&path).expect("reads"),
                };
                let name = path.strip_prefix(base).expect("under the base");
                into.insert(name.to_string_lossy().replace('\\', "/"), bytes);
            }
        }
        let mut found = BTreeMap::new();
        walk(&self.0, &self.0, &mut found);
        found
    }

    fn harness_files(&self) -> BTreeSet<String> {
        self.tree()
            .into_keys()
            .filter(|path| {
                [".claude/", ".agents/", ".github/"]
                    .iter()
                    .any(|folder| path.starts_with(folder))
                    || path == ".mcp.json"
            })
            .collect()
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn out(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

fn err(output: &Output) -> String {
    // The refusals are folded to the width of the page.
    String::from_utf8_lossy(&output.stderr)
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn succeeded(output: &Output, what: &str) {
    assert_eq!(
        output.status.code(),
        Some(0),
        "{what} exits 0:\n{}\n{}",
        out(output),
        err(output)
    );
}

fn refused(output: &Output, what: &str) {
    assert_eq!(
        output.status.code(),
        Some(1),
        "{what} exits 1:\n{}\n{}",
        out(output),
        err(output)
    );
}

/// Each row of the contract's table: the path, and the tools whose selection
/// holds it.
fn contract() -> Vec<(String, BTreeSet<String>)> {
    let text = std::fs::read_to_string(repository().join("docs/interfaces/headwater-init.md"))
        .expect("the contract reads");
    let spans = |cell: &str| -> Vec<String> {
        cell.split('`')
            .skip(1)
            .step_by(2)
            .map(str::to_string)
            .collect()
    };
    let rows: Vec<(String, BTreeSet<String>)> = text
        .lines()
        .skip_while(|line| !line.starts_with("| File | Selections that hold it |"))
        .skip(2)
        .take_while(|line| line.starts_with('|'))
        .map(|line| {
            let cells: Vec<&str> = line.trim_matches('|').split('|').collect();
            assert_eq!(cells.len(), 3, "{line}");
            let path = spans(cells[2]).first().expect("a path").clone();
            (path, spans(cells[1]).into_iter().collect())
        })
        .collect();
    assert!(!rows.is_empty(), "the contract's table reads");
    rows
}

/// Every row of the table: each path that some selection writes.
fn every_row() -> BTreeSet<String> {
    contract().into_iter().map(|(path, _)| path).collect()
}

/// The set of no selection: each row that a tool other than `copilot-cli`
/// holds. The two rows that `copilot-cli` alone holds are the native paths of
/// the Copilot CLI, and a repository that selects nothing gets none of them
/// (#2692).
fn every_path() -> BTreeSet<String> {
    contract()
        .into_iter()
        .filter(|(_, tools)| tools.iter().any(|tool| tool != "copilot-cli"))
        .map(|(path, _)| path)
        .collect()
}

/// The bytes that the step writes at `path`, read from the installed set of
/// this repository. This repository keeps a hand-written stub at the agent
/// path of the Copilot CLI, so that copy is made here from the committed copy
/// of Claude Code: the two texts that speak of `effort` go, and the record
/// line holds the digest of what is left (#2553).
fn shipped(path: &str) -> Vec<u8> {
    let read = |path: &str| std::fs::read(repository().join(path)).expect("reads");
    if path != COPILOT_AGENT {
        return read(path);
    }
    let mut text = String::from_utf8(read(CLAUDE_AGENT)).expect("UTF-8");
    let record = text.rfind("<!-- installed by").expect("a record line");
    text.truncate(record);
    for gone in [
        "effort: medium\n",
        " Claude Code\n# alone reads `effort`, and the Copilot CLI ignores it with one warning (#2455).",
    ] {
        assert_eq!(text.matches(gone).count(), 1, "{gone}");
        text = text.replace(gone, "");
    }
    let digest = headwater_hash::digest(text.as_bytes());
    format!("{text}<!-- installed by headwater init --harness, digest {digest} -->\n").into_bytes()
}

/// The members of the front matter of `text`, in order, as a YAML reader
/// loads them.
fn members(text: &str) -> Vec<String> {
    let front = text
        .strip_prefix("---\n")
        .and_then(|rest| rest.split("\n---\n").next())
        .expect("front matter");
    let loaded = headwater_yaml::load(&format!("{front}\n"))
        .unwrap_or_else(|errors| panic!("{errors:?}\n{front}"));
    let map = loaded.value.as_map().expect("a mapping");
    ["name", "description", "tools", "effort", "model"]
        .into_iter()
        .filter(|key| map.get(key).is_some())
        .map(str::to_string)
        .collect()
}

fn set_of(tool: &str) -> BTreeSet<String> {
    contract()
        .into_iter()
        .filter(|(_, tools)| tools.contains(tool))
        .map(|(path, _)| path)
        .collect()
}

/// A left-out path that the step never removes: the file of the MCP server.
fn stays(path: &str) -> bool {
    path == ".mcp.json"
}

/// The decisive case: a full install, one selection, and a check that names no
/// tool. The copies the selection leaves out are gone, and the check passes.
#[test]
fn a_selection_over_a_full_install_leaves_the_set_of_that_tool_and_a_check_with_no_flag_passes() {
    for tool in TOOLS {
        let scratch = Scratch::installed(&format!("over-{tool}"));
        let selected = scratch.run(&["init", "--harness", "--for", tool]);
        succeeded(&selected, tool);
        assert_eq!(
            scratch.read(CONSUMER),
            format!("{DECLARATION}harness: {tool}\n")
        );

        let expected: BTreeSet<String> = contract()
            .into_iter()
            .filter(|(path, tools)| tools.contains(tool) || stays(path))
            .map(|(path, _)| path)
            .collect();
        assert_eq!(scratch.harness_files(), expected, "{tool}");

        // One line for each left-out path, removed or kept.
        for path in every_path().difference(&set_of(tool)) {
            let naming: Vec<String> = out(&selected)
                .lines()
                .filter(|line| line.contains(path.as_str()))
                .map(str::to_string)
                .collect();
            assert_eq!(naming.len(), 1, "{tool}: {path}: {naming:?}");
            let verb = if stays(path) { "kept " } else { "removed " };
            assert!(naming[0].starts_with(verb), "{}", naming[0]);
        }

        succeeded(&scratch.check(), "the check with no flag");
        // The run wrote no file of the set, and it did record and remove, so
        // it does not say that nothing was written.
        assert!(!out(&selected).contains("nothing was written"));

        // An empty directory is not left behind.
        assert_eq!(
            scratch.0.join(".agents").exists(),
            tool != "claude-code",
            "{tool}"
        );
        assert_eq!(
            scratch.0.join(".claude/skills").exists(),
            tool == "claude-code",
            "{tool}"
        );
        // A run with nothing left to do writes nothing and removes nothing.
        let before = scratch.tree();
        let second = scratch.run(&["init", "--harness"]);
        succeeded(&second, "the second run");
        assert!(out(&second).contains("nothing was written"));
        assert_eq!(scratch.tree(), before);
    }
}

#[test]
fn each_selection_writes_the_set_of_that_tool_only_into_a_fresh_repository() {
    for (tool, count) in [("claude-code", 7), ("copilot-cli", 7), ("codex", 4)] {
        // By the flag, and by the line alone.
        for by_flag in [true, false] {
            let scratch = Scratch::bound(&format!("fresh-{tool}-{by_flag}"));
            let ran = if by_flag {
                scratch.run(&["init", "--harness", "--for", tool])
            } else {
                scratch.select(tool);
                scratch.run(&["init", "--harness"])
            };
            succeeded(&ran, tool);
            assert_eq!(scratch.harness_files(), set_of(tool), "{tool}");
            assert_eq!(scratch.harness_files().len(), count, "{tool}");
            let checked = scratch.check();
            succeeded(&checked, "the check");
            assert!(
                out(&checked).contains(&format!("the {count} files"))
                    && out(&checked).contains(tool),
                "{}",
                out(&checked)
            );
            // Each file holds the bytes the full install writes there.
            for path in set_of(tool) {
                if !path.ends_with(".json") {
                    assert_eq!(
                        std::fs::read(scratch.0.join(&path)).expect("reads"),
                        shipped(&path),
                        "{path}"
                    );
                }
            }
        }
    }
    assert_eq!(every_path().len(), 11);
    assert_eq!(every_row().len(), 13);
}

/// Every string under a `"command"` key of a JSON text the step wrote, in
/// sorted order, read off the indented form: one member to a line.
fn commands(text: &str) -> Vec<String> {
    let mut found: Vec<String> = text
        .lines()
        .filter_map(|line| line.trim().strip_prefix("\"command\": "))
        .map(|rest| rest.trim_end_matches(',').to_string())
        .collect();
    found.sort();
    found
}

/// #2692, the decisive case: a full install, then the line `harness:
/// copilot-cli`. The agent and the hook entries move to the paths of the
/// Copilot CLI, and nothing of the step is left under `.claude/`.
#[test]
fn a_copilot_cli_selection_over_a_full_install_leaves_nothing_under_the_folder_of_claude_code() {
    let scratch = Scratch::installed("copilot-native");
    let agent = scratch.read(CLAUDE_AGENT);
    let settings = scratch.read(CLAUDE_HOOKS);
    assert_eq!(commands(&settings).len(), 7, "{settings}");

    scratch.select("copilot-cli");
    let ran = scratch.run(&["init", "--harness"]);
    succeeded(&ran, "the selection over a full install");

    let under_claude: Vec<String> = scratch
        .tree()
        .into_keys()
        .filter(|path| path.starts_with(".claude/"))
        .collect();
    assert_eq!(under_claude, [""; 0], "{}", out(&ran));
    assert!(!scratch.0.join(".claude").exists(), "an empty folder stays");

    // One text, at the path of the tool, without what it says of `effort`.
    assert_eq!(agent.as_bytes(), shipped(CLAUDE_AGENT));
    assert_eq!(
        scratch.read(COPILOT_AGENT).as_bytes(),
        shipped(COPILOT_AGENT)
    );
    let hooks = scratch.read(COPILOT_HOOKS);
    assert!(
        hooks.starts_with("{\n  \"version\": 1,\n  \"hooks\": {"),
        "{hooks}"
    );
    assert_eq!(hooks.matches("\"command\": ").count(), 7, "{hooks}");
    // Each command is the command of the settings file but for its folder,
    // which is the folder of the hook file, and the name of that folder on
    // the call of the verb. So no command names a folder of another tool.
    let moved: Vec<String> = commands(&settings)
        .iter()
        .map(|command| {
            command
                .replace("/.claude/hooks\\\"; ", "/.github/hooks\\\"; ")
                .replace("{ hw_m=$(", "{ hw_m=$(HEADWATER_HOOK_FOR=copilot-cli ")
        })
        .collect();
    assert_eq!(commands(&hooks), moved);
    assert!(!hooks.contains(".claude"), "{hooks}");
    assert_eq!(hooks.matches("/.github/hooks\\\"; ").count(), 7, "{hooks}");
    assert_eq!(scratch.harness_files(), set_of("copilot-cli"));

    // One line for each copy that went, and none that says where the tool reads.
    for line in [
        format!("removed {CLAUDE_AGENT}, which the selection leaves out"),
        format!(
            "removed the 7 hook entries of the step from {CLAUDE_HOOKS}, which the selection \
             leaves out"
        ),
        format!("wrote {COPILOT_AGENT}"),
        format!("wrote {COPILOT_HOOKS}"),
    ] {
        assert_eq!(
            out(&ran)
                .lines()
                .filter(|printed| **printed == line)
                .count(),
            1,
            "{line}: {}",
            out(&ran)
        );
    }
    assert!(!out(&ran).contains("Copilot CLI"), "{}", out(&ran));

    let checked = scratch.check();
    succeeded(&checked, "the check with no flag");
    assert_eq!(
        out(&checked),
        "the 7 files of the harness set of `copilot-cli` hold the bytes of this release\n"
    );
    let before = scratch.tree();
    let second = scratch.run(&["init", "--harness"]);
    succeeded(&second, "the second run");
    assert!(
        out(&second).contains("nothing was written"),
        "{}",
        out(&second)
    );
    assert_eq!(scratch.tree(), before);
}

/// The decisive case of #2553. The Copilot CLI does not read `effort` and
/// prints a warning for it at each start, so its copy of the agent has no word
/// of it. Claude Code reads it, so its copy keeps it, with no selection too.
#[test]
fn the_agent_of_the_copilot_cli_names_no_effort_and_the_claude_code_form_keeps_it() {
    for (tool, path) in [
        (None, CLAUDE_AGENT),
        (Some("claude-code"), CLAUDE_AGENT),
        (Some("copilot-cli"), COPILOT_AGENT),
    ] {
        let scratch = Scratch::bound(&format!("effort-{}", tool.unwrap_or("none")));
        if let Some(tool) = tool {
            scratch.select(tool);
        }
        succeeded(&scratch.run(&["init", "--harness"]), "the step");
        let text = scratch.read(path);
        if tool == Some("copilot-cli") {
            assert!(!text.contains("effort"), "{text}");
            assert_eq!(members(&text), ["name", "description", "tools"]);
        } else {
            assert_eq!(text.matches("\neffort: medium\n").count(), 1, "{text}");
            assert_eq!(members(&text), ["name", "description", "tools", "effort"]);
        }
        assert_eq!(text.as_bytes(), shipped(path), "{path}");
    }
}

/// The agent that 0.20.2 wrote for the Copilot CLI is the copy of Claude Code
/// with its record line. It is a copy of an earlier release, so the check
/// names it and one run writes over it. An edited one is refused (#2553).
#[test]
fn a_copilot_cli_agent_of_an_earlier_release_loses_its_effort_line_in_one_run() {
    let scratch = Scratch::bound("effort-upgrade");
    scratch.select("copilot-cli");
    succeeded(&scratch.run(&["init", "--harness"]), "the step");
    let earlier = String::from_utf8(shipped(CLAUDE_AGENT)).expect("UTF-8");
    scratch.write(COPILOT_AGENT, &earlier);

    let checked = scratch.check();
    refused(&checked, "the check over the earlier copy");
    assert!(
        err(&checked).contains(&format!("{COPILOT_AGENT} holds an earlier release")),
        "{}",
        err(&checked)
    );
    let ran = scratch.run(&["init", "--harness"]);
    succeeded(&ran, "the run after the upgrade");
    assert!(
        out(&ran).contains(&format!("wrote {COPILOT_AGENT} over the copy")),
        "{}",
        out(&ran)
    );
    assert_eq!(
        scratch.read(COPILOT_AGENT).as_bytes(),
        shipped(COPILOT_AGENT)
    );
    succeeded(&scratch.check(), "the check after the run");
    let before = scratch.tree();
    let second = scratch.run(&["init", "--harness"]);
    succeeded(&second, "the second run");
    assert!(out(&second).contains("nothing was written"));
    assert_eq!(scratch.tree(), before);

    let edited = earlier.replace("effort: medium", "effort: high");
    scratch.write(COPILOT_AGENT, &edited);
    refused(&scratch.run(&["init", "--harness"]), "an edited copy");
    assert_eq!(scratch.read(COPILOT_AGENT), edited);
}

#[test]
fn no_selection_writes_every_file_and_the_check_holds_each_one() {
    let scratch = Scratch::installed("none");
    assert_eq!(scratch.read(CONSUMER), DECLARATION);
    for path in every_path() {
        let at = scratch.0.join(&path);
        let bytes = std::fs::read(&at).expect("reads");
        if !path.ends_with(".json") {
            assert_eq!(
                bytes,
                std::fs::read(repository().join(&path)).expect("reads"),
                "{path}"
            );
        }
        std::fs::remove_file(&at).expect("removed");
        let checked = scratch.check();
        refused(&checked, &path);
        assert!(
            err(&checked).contains(&format!("{path} is absent")),
            "{}",
            err(&checked)
        );
        std::fs::write(&at, bytes).expect("restored");
    }
    let checked = scratch.check();
    succeeded(&checked, "the restored set");
    assert_eq!(
        out(&checked),
        "the 11 files of the harness set hold the bytes of this release\n"
    );
}

#[test]
fn a_check_under_a_selection_holds_each_selected_file_and_no_left_out_copy() {
    for tool in TOOLS {
        let scratch = Scratch::bound(&format!("check-{tool}"));
        succeeded(
            &scratch.run(&["init", "--harness", "--for", tool]),
            "the selection",
        );
        for path in set_of(tool) {
            let at = scratch.0.join(&path);
            let bytes = std::fs::read(&at).expect("reads");
            std::fs::remove_file(&at).expect("removed");
            let absent = scratch.check();
            refused(&absent, &format!("{tool} without {path}"));
            assert!(err(&absent).contains(&path), "{}", err(&absent));
            // An edit: one byte of a text file, or a JSON file with no entry.
            let edited = match path.ends_with(".json") {
                true => b"{}\n".to_vec(),
                false => [b"x", bytes.as_slice()].concat(),
            };
            std::fs::write(&at, edited).expect("edited");
            let edited = scratch.check();
            refused(&edited, &format!("{tool} with an edited {path}"));
            assert!(err(&edited).contains(&path), "{}", err(&edited));
            std::fs::write(&at, bytes).expect("restored");
        }
        succeeded(&scratch.check(), "the set, with every left-out copy absent");
    }
}

/// A left-out copy that is still there is one line of the check, and it does
/// not fail it. The check removes nothing.
#[test]
fn a_check_names_a_left_out_copy_that_is_there_and_passes() {
    let scratch = Scratch::installed("named");
    scratch.select("claude-code");
    let before = scratch.tree();
    let checked = scratch.check();
    succeeded(&checked, "the check over a full install");
    for path in every_path().difference(&set_of("claude-code")) {
        assert_eq!(
            out(&checked)
                .lines()
                .filter(|line| line.contains(path.as_str()))
                .count(),
            1,
            "{path}: {}",
            out(&checked)
        );
    }
    assert_eq!(scratch.tree(), before, "the check wrote or removed a file");
}

/// The check exits 0 over a left-out copy that a run would remove, and its line
/// names the command that removes it. After that run, the check no longer names
/// the copy (#2604).
#[test]
fn a_check_says_which_command_removes_a_left_out_copy_and_passes_before_and_after_it() {
    let scratch = Scratch::installed("remover");
    scratch.select("codex");
    let removed = [CLAUDE_AGENT, ".claude/skills/headwater-sweep/SKILL.md"];
    let checked = scratch.check();
    succeeded(&checked, "the check before the run");
    for path in removed {
        let line = format!(
            "{path} is there, and the selection leaves it out: `headwater init --harness` \
             removes it"
        );
        assert!(
            out(&checked).lines().any(|said| said == line),
            "{path}: {}",
            out(&checked)
        );
    }
    succeeded(&scratch.run(&["init", "--harness"]), "the run");
    let checked = scratch.check();
    succeeded(&checked, "the check after the run");
    for path in removed {
        assert!(!scratch.0.join(path).exists(), "{path} is still there");
        assert!(!out(&checked).contains(path), "{}", out(&checked));
    }
}

#[test]
fn a_tool_that_the_step_does_not_know_is_refused_with_the_names_it_takes_and_nothing_moves() {
    let scratch = Scratch::installed("unknown");
    let before = scratch.tree();
    let flag = scratch.run(&["init", "--harness", "--for", "cursor"]);
    refused(&flag, "an unknown name");
    for tool in TOOLS {
        assert!(err(&flag).contains(tool), "{}", err(&flag));
    }
    assert_eq!(scratch.tree(), before);

    for value in [
        "cursor",
        "Claude-Code",
        "[claude-code]",
        "[claude-code, codex]",
        "{tool: codex}",
        "",
        "\"\"",
        "null",
        "~",
    ] {
        scratch.select(value);
        let before = scratch.tree();
        for arguments in [
            &["init", "--harness"][..],
            &["init", "--harness", "--check"],
            &["init", "--harness", "--for", "codex"],
            &["init", "--git", "--harness"],
        ] {
            let ran = scratch.run(arguments);
            refused(&ran, &format!("`harness: {value}` under {arguments:?}"));
            for tool in TOOLS {
                assert!(err(&ran).contains(tool), "{value}: {}", err(&ran));
            }
            assert!(err(&ran).contains("`harness`"), "{}", err(&ran));
            assert_eq!(scratch.tree(), before, "{value}: {arguments:?}");
        }
    }
    scratch.select("cursor");
    assert!(err(&scratch.check()).contains("`cursor`"));

    // The key is one key of the top level, and a quoted value is a value.
    scratch.write(CONSUMER, format!("{DECLARATION}  harness: cursor\n"));
    assert!(out(&scratch.check()).contains("the 11 files"));
    scratch.select("\"codex\"");
    assert!(out(&scratch.check()).contains("the 4 files"));
}

/// Where the declaration does not load, the selection is unknown, and a step
/// that read it as "no selection" would write the copies that it leaves out.
#[test]
fn a_declaration_that_does_not_load_is_refused_and_nothing_moves() {
    for (at, text) in [
        "harness: [codex\n",
        "- a\n- b\n",
        "harness: codex\nharness: codex\n",
    ]
    .iter()
    .enumerate()
    {
        let scratch = Scratch::bound(&format!("unloadable-{at}"));
        scratch.write(CONSUMER, text);
        let before = scratch.tree();
        for arguments in [
            &["init", "--harness"][..],
            &["init", "--harness", "--check"],
            &["init", "--harness", "--for", "codex"],
        ] {
            let ran = scratch.run(arguments);
            refused(&ran, text);
            assert!(err(&ran).contains(CONSUMER), "{}", err(&ran));
            assert_eq!(scratch.tree(), before, "{text}");
        }
    }
}

#[test]
fn the_flag_refuses_a_second_tool_and_the_same_tool_writes_no_line() {
    let scratch = Scratch::installed("second");
    scratch.select("codex  # the one we use");
    let before = scratch.tree();
    let ran = scratch.run(&["init", "--harness", "--for", "claude-code"]);
    refused(&ran, "a second tool");
    assert!(
        err(&ran).contains("`codex`") && err(&ran).contains("`claude-code`"),
        "{}",
        err(&ran)
    );
    assert_eq!(scratch.tree(), before);

    let declared = scratch.read(CONSUMER);
    succeeded(
        &scratch.run(&["init", "--harness", "--for", "codex"]),
        "the same tool",
    );
    assert_eq!(scratch.read(CONSUMER), declared);
}

#[test]
fn the_flag_needs_the_harness_step_and_is_not_an_argument_of_the_check() {
    // Unbound, so that `init --for` with no `--harness` has a repository to
    // bind if the parser lets it through.
    let scratch = Scratch::empty("flags");
    scratch.write("docs/one.md", "# a document\n");
    let before = scratch.tree();
    for arguments in [
        &["init", "--for", "codex"][..],
        &["init", "--harness", "--check", "--for", "codex"],
        &["init", "--harness", "--for"],
    ] {
        refused(&scratch.run(arguments), &format!("{arguments:?}"));
        assert_eq!(scratch.tree(), before, "{arguments:?}");
    }
    // Over a full set, where the check alone passes.
    let full = Scratch::installed("flags-full");
    succeeded(&full.check(), "the check alone");
    refused(
        &full.run(&["init", "--harness", "--check", "--for", "codex"]),
        "`--check` with `--for`",
    );
}

#[test]
fn the_line_keeps_every_other_byte_of_the_declaration() {
    let unix = DECLARATION.to_string();
    let crlf = DECLARATION.replace('\n', "\r\n");
    let cases = [
        (unix.clone(), format!("{unix}harness: codex\n")),
        (crlf.clone(), format!("{crlf}harness: codex\r\n")),
        (
            unix.trim_end().to_string(),
            format!("{}\nharness: codex", unix.trim_end()),
        ),
        (
            crlf.trim_end().to_string(),
            format!("{}\r\nharness: codex", crlf.trim_end()),
        ),
        (
            format!("{unix}  # a last comment, `harness: x`"),
            format!("{unix}  # a last comment, `harness: x`\nharness: codex"),
        ),
        (
            format!("{unix}note: |\n  a block with no last newline"),
            format!("{unix}note: |\n  a block with no last newline\nharness: codex"),
        ),
    ];
    for (at, (original, expected)) in cases.iter().enumerate() {
        let scratch = Scratch::bound(&format!("bytes-{at}"));
        scratch.write(CONSUMER, original);
        succeeded(
            &scratch.run(&["init", "--harness", "--for", "codex"]),
            "the selection",
        );
        assert_eq!(&scratch.read(CONSUMER), expected, "case {at}");
        succeeded(&scratch.check(), "the check reads the line back");
    }

    // Where a line at the end would not be a key of the declaration, the step
    // refuses and writes nothing.
    for (at, original) in [
        "{taxonomy: {package: acme/one, version: 1.0.0}, corpus: {root: docs}}\n".to_string(),
        format!("{unix}...\n"),
        DECLARATION.replace('\n', "\n  ").trim_end().to_string() + "\n",
    ]
    .iter()
    .enumerate()
    {
        let scratch = Scratch::bound(&format!("no-line-{at}"));
        scratch.write(CONSUMER, original);
        let before = scratch.tree();
        let ran = scratch.run(&["init", "--harness", "--for", "codex"]);
        refused(&ran, original);
        assert!(err(&ran).contains("`harness: codex`"), "{}", err(&ran));
        assert_eq!(scratch.tree(), before, "{original}");
    }
}

#[test]
fn a_foreign_selected_file_stops_the_step_before_it_writes_removes_or_records() {
    for (tool, path) in [
        ("claude-code", ".claude/skills/headwater-orient/SKILL.md"),
        ("copilot-cli", ".agents/skills/headwater-orient/SKILL.md"),
        ("codex", ".agents/skills/headwater-orient/SKILL.md"),
        ("copilot-cli", ".mcp.json"),
        ("copilot-cli", COPILOT_AGENT),
        ("copilot-cli", COPILOT_HOOKS),
    ] {
        let scratch = Scratch::installed(&format!("foreign-{tool}-{}", path.len()));
        scratch.write(path, "[\"somebody else's file\"]\n");
        std::fs::remove_file(scratch.0.join(".agents/skills/headwater-sweep/SKILL.md"))
            .expect("one selected file is absent");
        let before = scratch.tree();
        let ran = scratch.run(&["init", "--harness", "--for", tool]);
        refused(&ran, tool);
        assert!(err(&ran).contains(path), "{}", err(&ran));
        assert_eq!(scratch.tree(), before, "{tool}: {path}");
    }
}

#[test]
fn a_left_out_copy_goes_only_where_the_step_wrote_it_and_nobody_edited_it() {
    let scratch = Scratch::installed("left-out");
    // An edited copy, a copy of an earlier release, a copy with CRLF line
    // ends, and a file of the adopter beside a copy the step wrote.
    let edited = ".agents/skills/headwater-orient/SKILL.md";
    scratch.write(edited, format!("mine\n{}", scratch.read(edited)));
    let kept = scratch.read(edited);
    let earlier = ".agents/skills/headwater-sweep/SKILL.md";
    let text = "an earlier text\n";
    scratch.write(
        earlier,
        format!(
            "{text}<!-- installed by headwater init --harness, digest sha256:{} -->\n",
            headwater_hash::hex(text.as_bytes())
        ),
    );
    let crlf = ".agents/skills/headwater-taxonomy/SKILL.md";
    scratch.write(crlf, scratch.read(crlf).replace('\n', "\r\n"));
    let beside = ".agents/skills/headwater-authoring/notes.md";
    scratch.write(beside, "a note\n");

    let ran = scratch.run(&["init", "--harness", "--for", "claude-code"]);
    succeeded(&ran, "the selection");
    assert_eq!(scratch.read(edited), kept);
    let mut expected = set_of("claude-code");
    expected.extend([edited.to_string(), beside.to_string()]);
    assert_eq!(scratch.harness_files(), expected);
    assert!(
        out(&ran)
            .lines()
            .any(|line| line.starts_with("kept ") && line.contains(edited)),
        "{}",
        out(&ran)
    );
    // A run that only removes does not say that nothing was written, and a run
    // that only records does not either.
    let only = Scratch::installed("left-out-only");
    only.select("claude-code");
    let ran = only.run(&["init", "--harness"]);
    succeeded(&ran, "a removal alone");
    assert!(out(&ran).contains("removed ") && !out(&ran).contains("nothing was written"));
    only.write(CONSUMER, DECLARATION);
    let ran = only.run(&["init", "--harness", "--for", "claude-code"]);
    succeeded(&ran, "a record alone");
    assert!(!out(&ran).contains("nothing was written"), "{}", out(&ran));

    // The check names the kept copy too, and it passes.
    let checked = scratch.check();
    succeeded(&checked, "the check");
    assert!(out(&checked).contains(edited), "{}", out(&checked));
}

/// A hook script that an earlier release wrote goes under a selection that
/// leaves the hooks out, because no entry of the step calls it any more (#1648).
/// It stays, and the step refuses, where an entry of the adopter calls it.
#[test]
fn a_left_out_hook_script_of_an_earlier_release_goes_unless_an_entry_still_calls_it() {
    let hook = ".claude/hooks/intent.sh";
    let text = "#!/bin/sh\nexit 0\n";
    let script = format!(
        "{text}# installed by headwater init --harness, digest sha256:{}\n",
        headwater_hash::hex(text.as_bytes())
    );
    for called in [false, true] {
        let scratch = Scratch::installed(&format!("left-out-earlier-hook-{called}"));
        scratch.write(hook, &script);
        if called {
            scratch.write(
                ".claude/settings.local.json",
                "{\"hooks\":{\"Stop\":[{\"hooks\":[{\"type\":\"command\",\"command\":\"sh .claude/hooks/intent.sh\"}]}]}}\n",
            );
        }
        let ran = scratch.run(&["init", "--harness", "--for", "codex"]);
        assert_eq!(ran.status.success(), !called, "{}", out(&ran));
        assert_eq!(scratch.0.join(hook).exists(), called);
        if called {
            assert_eq!(scratch.read(hook), script);
        } else {
            assert!(
                out(&ran).contains(&format!("removed {hook}")),
                "{}",
                out(&ran)
            );
        }
    }
}

/// Under `codex` the settings file loses the hook entries of the step and no
/// other member, and `.mcp.json` stays. A JSON file that holds no entry of the
/// step is the adopter's alone, and is not named.
#[test]
fn a_json_file_that_the_selection_leaves_out_loses_the_hook_entries_of_the_step_alone() {
    let scratch = Scratch::bound("json");
    scratch.write(".mcp.json", "{\"mcpServers\": {\"other\": {}}}\n");
    scratch.write(".claude/settings.json", "not json, {\n");
    let before = (
        scratch.read(".mcp.json"),
        scratch.read(".claude/settings.json"),
    );
    let ran = scratch.run(&["init", "--harness", "--for", "codex"]);
    succeeded(&ran, "the selection");
    assert!(!out(&ran).contains(".json"), "{}", out(&ran));
    assert_eq!(
        (
            scratch.read(".mcp.json"),
            scratch.read(".claude/settings.json")
        ),
        before
    );

    // An entry that somebody edited stays, with each member beside the hooks,
    // and an edited server is still named.
    let full = Scratch::installed("json-part");
    let settings = full.read(".claude/settings.json");
    full.write(
        ".claude/settings.json",
        settings.replace(" hook intent ", " hook mine ").replacen(
            '{',
            "{\n  \"model\": \"mine\",",
            1,
        ),
    );
    full.write(
        ".mcp.json",
        "{\"mcpServers\": {\"headwater\": {\"command\": \"mine\"}}}\n",
    );
    let ran = full.run(&["init", "--harness", "--for", "codex"]);
    succeeded(&ran, "the selection");
    for line in [
        "removed the 6 hook entries of the step from .claude/settings.json",
        "kept .mcp.json",
    ] {
        assert!(
            out(&ran).lines().any(|printed| printed.starts_with(line)),
            "{line}: {}",
            out(&ran)
        );
    }
    let left = full.read(".claude/settings.json");
    assert_eq!(left.matches("\"command\": \"").count(), 1, "{left}");
    assert!(
        left.contains(" hook mine ") && left.contains("\"model\": \"mine\""),
        "{left}"
    );
    for gone in ["PreToolUse\":", "PostToolUse", "Stop"] {
        assert!(!left.contains(gone), "{gone}: {left}");
    }
    succeeded(&full.check(), "the check");
    assert!(out(&full.run(&["init", "--harness"])).contains("nothing was written"));
}

/// #2692, the other direction: a repository that changes `copilot-cli` to
/// another tool loses the two files under `.github/` that the step wrote, and
/// an edited copy and an entry of the adopter stay and are named.
#[test]
fn a_selection_changed_from_copilot_cli_takes_the_copies_of_the_step_out_of_the_folder_of_github() {
    for tool in ["claude-code", "codex"] {
        let scratch = Scratch::bound(&format!("from-copilot-{tool}"));
        succeeded(
            &scratch.run(&["init", "--harness", "--for", "copilot-cli"]),
            "the first selection",
        );
        scratch.select(tool);
        let before = scratch.tree();
        let checked = scratch.check();
        for line in [
            format!(
                "{COPILOT_AGENT} is there, and the selection leaves it out: `headwater init \
                 --harness` removes it"
            ),
            format!(
                "{COPILOT_HOOKS} holds the 7 hook entries of the step, and the selection leaves \
                 it out: `headwater init --harness` removes what it wrote there"
            ),
        ] {
            assert!(
                out(&checked).lines().any(|printed| printed == line),
                "{line}"
            );
        }
        assert_eq!(scratch.tree(), before, "the check removes nothing");

        let ran = scratch.run(&["init", "--harness"]);
        succeeded(&ran, tool);
        for line in [
            format!("removed {COPILOT_AGENT}, which the selection leaves out"),
            format!(
                "removed the 7 hook entries of the step from {COPILOT_HOOKS}, which the \
                 selection leaves out"
            ),
        ] {
            assert_eq!(
                out(&ran)
                    .lines()
                    .filter(|printed| **printed == line)
                    .count(),
                1,
                "{tool}: {line}: {}",
                out(&ran)
            );
        }
        // The hook file held `version` and the entries, so nothing is left of
        // it, and no empty folder stays.
        assert!(!scratch.0.join(".github").exists(), "{tool}");
        let mut expected = set_of(tool);
        expected.insert(".mcp.json".to_string());
        assert_eq!(scratch.harness_files(), expected, "{tool}");
        succeeded(&scratch.check(), "the check");
        assert!(out(&scratch.run(&["init", "--harness"])).contains("nothing was written"));
    }

    // An edited agent stays and is named. A hook file keeps a member and an
    // entry of the adopter, and one entry of the step that somebody edited.
    let scratch = Scratch::bound("from-copilot-edited");
    succeeded(
        &scratch.run(&["init", "--harness", "--for", "copilot-cli"]),
        "the first selection",
    );
    let agent = format!("mine\n{}", scratch.read(COPILOT_AGENT));
    scratch.write(COPILOT_AGENT, &agent);
    let hooks = scratch.read(COPILOT_HOOKS);
    scratch.write(
        COPILOT_HOOKS,
        hooks.replace(" hook intent ", " hook mine ").replacen(
            "\"version\": 1,",
            "\"version\": 1,\n  \"mine\": true,",
            1,
        ),
    );
    scratch.select("claude-code");
    let ran = scratch.run(&["init", "--harness"]);
    succeeded(&ran, "the changed selection");
    for line in [
        format!("kept {COPILOT_AGENT}, which the selection leaves out"),
        format!("removed the 6 hook entries of the step from {COPILOT_HOOKS}"),
    ] {
        assert!(
            out(&ran).lines().any(|printed| printed.starts_with(&line)),
            "{line}: {}",
            out(&ran)
        );
    }
    assert_eq!(scratch.read(COPILOT_AGENT), agent);
    let left = scratch.read(COPILOT_HOOKS);
    assert_eq!(commands(&left).len(), 1, "{left}");
    assert!(
        left.contains(" hook mine ")
            && left.contains("\"mine\": true")
            && left.contains("\"version\": 1"),
        "{left}"
    );
    succeeded(&scratch.check(), "the check");
    assert!(out(&scratch.run(&["init", "--harness"])).contains("nothing was written"));
}

/// #2692: under `codex` two JSON files can lose the entries of the step in one
/// run. What is left of the hook file of the Copilot CLI is not what is left
/// of the settings file, so an entry of the adopter in the settings file that
/// calls a script of an earlier release still stops the step.
#[test]
fn what_is_left_of_the_hook_file_is_not_read_as_what_is_left_of_the_settings_file() {
    let hook = ".claude/hooks/intent.sh";
    let text = "#!/bin/sh\nexit 0\n";
    let script = format!(
        "{text}# installed by headwater init --harness, digest sha256:{}\n",
        headwater_hash::hex(text.as_bytes())
    );
    let scratch = Scratch::bound("rest-of");
    succeeded(
        &scratch.run(&["init", "--harness", "--for", "copilot-cli"]),
        "the first selection",
    );
    scratch.write(hook, &script);
    scratch.write(
        CLAUDE_HOOKS,
        "{\"hooks\":{\"Stop\":[{\"hooks\":[{\"type\":\"command\",\"command\":\"sh .claude/hooks/intent.sh\"}]}]}}\n",
    );
    scratch.select("codex");
    let before = scratch.tree();
    let ran = scratch.run(&["init", "--harness"]);
    refused(&ran, "an entry of the adopter that calls the script");
    assert!(
        err(&ran).contains(&format!("{CLAUDE_HOOKS} still calls {hook}")),
        "{}",
        err(&ran)
    );
    assert_eq!(scratch.tree(), before);
}

/// #2692: the hook file of the Copilot CLI takes the merge of the settings
/// file. An entry of the adopter stays, a file with no `version` gets it, and
/// a file of another form stops the step.
#[test]
fn the_hook_file_of_the_copilot_cli_takes_the_merge_of_the_settings_file() {
    let theirs =
        "{\"hooks\":{\"Stop\":[{\"hooks\":[{\"type\":\"command\",\"command\":\"mine\"}]}]}}\n";
    let scratch = Scratch::bound("hook-file-merge");
    scratch.select("copilot-cli");
    scratch.write(COPILOT_HOOKS, theirs);
    let ran = scratch.run(&["init", "--harness"]);
    succeeded(&ran, "a hook file of the adopter");
    assert!(
        out(&ran).lines().any(|line| line
            == format!(
                "added 7 entries of this release to {COPILOT_HOOKS}, and kept every entry it held"
            )),
        "{}",
        out(&ran)
    );
    let merged = scratch.read(COPILOT_HOOKS);
    assert!(
        merged.starts_with("{\n  \"version\": 1,\n  \"hooks\": {"),
        "{merged}"
    );
    assert_eq!(commands(&merged).len(), 8, "{merged}");
    assert!(merged.contains("\"command\": \"mine\""), "{merged}");
    succeeded(&scratch.check(), "the check");
    assert!(out(&scratch.run(&["init", "--harness"])).contains("nothing was written"));

    // The member alone is absent: the check names the path, and the step says
    // what it added.
    let whole = scratch.read(COPILOT_HOOKS);
    scratch.write(COPILOT_HOOKS, whole.replacen("  \"version\": 1,\n", "", 1));
    let checked = scratch.check();
    refused(&checked, "a hook file with no version");
    assert!(
        err(&checked).contains(&format!("{COPILOT_HOOKS} lacks the `version` member")),
        "{}",
        err(&checked)
    );
    let ran = scratch.run(&["init", "--harness"]);
    succeeded(&ran, "the version alone");
    assert!(
        out(&ran).lines().any(|line| line
            == format!(
                "added the `version` member to {COPILOT_HOOKS}, and kept every entry it held"
            )),
        "{}",
        out(&ran)
    );
    assert_eq!(scratch.read(COPILOT_HOOKS), whole);

    // Another version, and a file that is not one object: nothing is written.
    for (text, why) in [
        (
            whole.replacen("\"version\": 1", "\"version\": 2", 1),
            "its `version` member is not 1",
        ),
        ("[]\n".to_string(), "it is not one JSON object"),
    ] {
        let scratch = Scratch::bound(&format!("hook-file-foreign-{}", why.len()));
        scratch.select("copilot-cli");
        scratch.write(COPILOT_HOOKS, &text);
        let before = scratch.tree();
        for output in [scratch.run(&["init", "--harness"]), scratch.check()] {
            refused(&output, why);
            assert!(
                err(&output).contains(COPILOT_HOOKS) && err(&output).contains(why),
                "{}",
                err(&output)
            );
        }
        assert_eq!(scratch.tree(), before, "{why}");
    }
}

/// The hook file that the step wrote before the hook file had a form of its
/// own: `version`, and each command of the settings file.
fn hook_file_of_the_settings_form() -> String {
    let scratch = Scratch::installed("settings-form");
    scratch
        .read(CLAUDE_HOOKS)
        .replacen("{\n", "{\n  \"version\": 1,\n", 1)
}

/// #2692: a hook file with the commands of the settings file is one of the
/// step, so the check names it and the step gives each entry the command of
/// the hook file. An entry of the adopter and an entry that somebody edited
/// stay. The check is a gate in three directions.
#[test]
fn a_hook_file_with_the_commands_of_the_settings_file_gets_the_commands_of_its_own_form() {
    let fresh = Scratch::bound("hook-file-fresh");
    succeeded(
        &fresh.run(&["init", "--harness", "--for", "copilot-cli"]),
        "a fresh hook file",
    );
    let now = fresh.read(COPILOT_HOOKS);

    let scratch = Scratch::bound("hook-file-of-slice-2");
    scratch.select("copilot-cli");
    scratch.write(COPILOT_HOOKS, hook_file_of_the_settings_form());
    let before = scratch.tree();
    let checked = scratch.check();
    refused(
        &checked,
        "a hook file with the commands of the settings file",
    );
    assert!(
        err(&checked).contains(&format!(
            "{COPILOT_HOOKS} holds a hook entry of an earlier release"
        )),
        "{}",
        err(&checked)
    );
    assert_eq!(scratch.tree(), before, "a check writes nothing");
    let ran = scratch.run(&["init", "--harness"]);
    succeeded(&ran, "the step over the settings form");
    assert!(
        out(&ran).lines().any(|line| line
            == format!(
                "replaced 7 entries of an earlier release in {COPILOT_HOOKS}, and kept every \
                 other entry it held"
            )),
        "{}",
        out(&ran)
    );
    assert_eq!(scratch.read(COPILOT_HOOKS), now);
    succeeded(&scratch.check(), "the check after the step");
    let settled = scratch.tree();
    assert!(out(&scratch.run(&["init", "--harness"])).contains("nothing was written"));
    assert_eq!(scratch.tree(), settled);

    // A member that is not an entry of the step moves no answer.
    scratch.write(
        COPILOT_HOOKS,
        now.replacen("{\n", "{\n  \"mine\": true,\n", 1),
    );
    succeeded(&scratch.check(), "the check with a member of the adopter");
    // One command back at the folder of the settings form fails the check.
    let one_back = now
        .replacen("/.github/hooks\\\"; ", "/.claude/hooks\\\"; ", 1)
        .replacen(
            "hw_m=$(HEADWATER_HOOK_FOR=copilot-cli \\\"$hw_e\\\"",
            "hw_m=$(\\\"$hw_e\\\"",
            1,
        );
    assert_ne!(one_back, now);
    assert!(commands(&hook_file_of_the_settings_form()).contains(&commands(&one_back)[0]));
    scratch.write(COPILOT_HOOKS, &one_back);
    refused(&scratch.check(), "one command of the settings form");
    let ran = scratch.run(&["init", "--harness"]);
    assert!(
        out(&ran).contains(&format!(
            "replaced 1 entry of an earlier release in {COPILOT_HOOKS}"
        )),
        "{}",
        out(&ran)
    );
    assert_eq!(scratch.read(COPILOT_HOOKS), now);

    // An entry of the adopter, and an entry of the step that somebody edited,
    // are not the step's: both stay, and the 7 of the settings form go.
    let edited = hook_file_of_the_settings_form()
        .replacen("exit 0\"", "exit 0 # edited\"", 1)
        .replacen(
            "\"hooks\": {\n",
            "\"hooks\": {\n    \"SubagentStop\": [{\"hooks\": [{\"type\": \"command\", \"command\": \"mine\"}]}],\n",
            1,
        );
    let scratch = Scratch::bound("hook-file-edited");
    scratch.select("copilot-cli");
    scratch.write(COPILOT_HOOKS, &edited);
    succeeded(&scratch.run(&["init", "--harness"]), "an edited entry");
    let merged = scratch.read(COPILOT_HOOKS);
    assert_eq!(commands(&merged).len(), 9, "{merged}");
    assert!(merged.contains("\"command\": \"mine\"") && merged.contains("exit 0 # edited\""));
    assert_eq!(
        commands(&merged)
            .iter()
            .filter(|command| commands(&now).contains(command))
            .count(),
        7,
        "{merged}"
    );
    succeeded(&scratch.check(), "the check");
}

/// #2692: under `copilot-cli` the hooks read `lib.local.sh` beside the hook
/// file. Where the folder of Claude Code still holds one, the step and the
/// check each say so in one line, and the step leaves the file as it is.
#[test]
fn a_local_file_at_the_place_of_another_selection_is_named_and_never_moved() {
    const OLD: &str = ".claude/hooks/lib.local.sh";
    const NEW: &str = ".github/hooks/lib.local.sh";
    let line = format!(
        "{OLD} is there, and the hooks of `copilot-cli` do not read it: they read {NEW}. The \
         step moves no file of yours, so put what it defines there"
    );
    let named = |output: &Output| {
        out(output)
            .lines()
            .filter(|printed| **printed == line)
            .count()
    };
    let scratch = Scratch::bound("local-file");
    scratch.write(OLD, "hw_engine() { echo mine; }\n");
    // No selection, and each other selection, read the file where it is.
    for tool in [None, Some("claude-code"), Some("codex")] {
        if let Some(tool) = tool {
            scratch.select(tool);
        }
        let ran = scratch.run(&["init", "--harness"]);
        succeeded(&ran, "the step");
        let checked = scratch.check();
        succeeded(&checked, "the check");
        assert_eq!((named(&ran), named(&checked)), (0, 0), "{tool:?}");
        assert!(!out(&ran).contains("lib.local.sh") && !out(&checked).contains("lib.local.sh"));
    }
    scratch.select("copilot-cli");
    for new_too in [false, true] {
        if new_too {
            scratch.write(NEW, "hw_engine() { echo theirs; }\n");
        }
        let checked = scratch.check();
        assert_eq!(named(&checked), 1, "{}", out(&checked));
        let ran = scratch.run(&["init", "--harness"]);
        succeeded(&ran, "the step under `copilot-cli`");
        assert_eq!(named(&ran), 1, "{}", out(&ran));
        // A second run wrote nothing, and still says it.
        let before = scratch.tree();
        let again = scratch.run(&["init", "--harness"]);
        succeeded(&again, "the second run");
        assert_eq!(named(&again), 1, "{}", out(&again));
        assert!(
            out(&again).contains("nothing was written"),
            "{}",
            out(&again)
        );
        let checked = scratch.check();
        succeeded(&checked, "the check, whose status the line does not change");
        assert_eq!(named(&checked), 1, "{}", out(&checked));
        assert_eq!(scratch.tree(), before);
        assert_eq!(scratch.read(OLD), "hw_engine() { echo mine; }\n");
        assert_eq!(scratch.0.join(NEW).exists(), new_too);
    }
    // With the file gone, nothing names it.
    std::fs::remove_file(scratch.0.join(OLD)).expect("removes");
    for output in [scratch.run(&["init", "--harness"]), scratch.check()] {
        succeeded(&output, "no file at the earlier place");
        assert!(!out(&output).contains("lib.local.sh"), "{}", out(&output));
    }
    // A folder of that name is no file that a hook read.
    std::fs::create_dir_all(scratch.0.join(OLD)).expect("made");
    assert_eq!(named(&scratch.check()), 0);
}

/// #2692: the stub that this repository keeps at the agent path of the Copilot
/// CLI is a file that the step did not write, so a `copilot-cli` selection
/// over it stops and writes nothing.
#[test]
fn a_hand_written_agent_at_the_path_of_the_copilot_cli_stops_the_step() {
    let scratch = Scratch::bound("copilot-stub");
    scratch.select("copilot-cli");
    let stub = std::fs::read(repository().join(COPILOT_AGENT)).expect("the stub reads");
    scratch.write(COPILOT_AGENT, &stub);
    let before = scratch.tree();
    let ran = scratch.run(&["init", "--harness"]);
    refused(&ran, "the stub");
    assert!(
        err(&ran).contains(&format!(
            "{COPILOT_AGENT} holds a file that `headwater init --harness` did not write"
        )),
        "{}",
        err(&ran)
    );
    assert_eq!(scratch.tree(), before);
    // With no selection the path is no path of the step, so the stub is not read.
    scratch.write(CONSUMER, DECLARATION);
    succeeded(&scratch.run(&["init", "--harness"]), "no selection");
    assert_eq!(
        std::fs::read(scratch.0.join(COPILOT_AGENT)).expect("reads"),
        stub
    );
}

/// #2692: with no selection nothing is removed, so the two files under
/// `.github/` of an earlier `copilot-cli` selection stay, and the check with
/// no selection does not read them.
#[test]
fn no_selection_after_copilot_cli_keeps_the_copies_under_the_folder_of_github_and_holds_neither() {
    let scratch = Scratch::bound("copilot-then-none");
    succeeded(
        &scratch.run(&["init", "--harness", "--for", "copilot-cli"]),
        "the selection",
    );
    scratch.write(CONSUMER, DECLARATION);
    let ran = scratch.run(&["init", "--harness"]);
    succeeded(&ran, "no selection");
    assert!(!out(&ran).contains(".github/"), "{}", out(&ran));
    let mut expected = every_path();
    expected.extend([COPILOT_AGENT.to_string(), COPILOT_HOOKS.to_string()]);
    assert_eq!(scratch.harness_files(), expected);
    scratch.write(COPILOT_AGENT, "edited\n");
    scratch.write(COPILOT_HOOKS, "[]\n");
    let checked = scratch.check();
    succeeded(&checked, "the check with no selection");
    assert_eq!(
        out(&checked),
        "the 11 files of the harness set hold the bytes of this release\n"
    );
}

/// A regular file where the directory of a left-out copy goes holds no copy,
/// so it is no reason to stop.
#[test]
fn a_file_at_the_directory_of_a_left_out_copy_does_not_stop_the_step() {
    for (tool, directory) in [
        ("claude-code", ".agents"),
        // The directory of a skill, of the agent and of a JSON file (#2604).
        ("codex", ".claude"),
        ("codex", ".github"),
    ] {
        let scratch = Scratch::bound(&format!("blocked-{tool}{directory}"));
        scratch.write(directory, "a file\n");
        let ran = scratch.run(&["init", "--harness", "--for", tool]);
        succeeded(&ran, "the selection");
        assert!(!out(&ran).contains(directory), "{}", out(&ran));
        let checked = scratch.check();
        succeeded(&checked, "the check");
        assert!(!out(&checked).contains(directory), "{}", out(&checked));
        assert_eq!(scratch.read(directory), "a file\n");
    }
}

/// A left-out copy that is reached through a link is another file, which can
/// be the selected one or a file of another repository.
#[cfg(unix)]
#[test]
fn nothing_is_removed_through_a_symbolic_link() {
    use std::os::unix::fs::symlink;
    // The left-out directory links to the selected one, and the other way
    // round, where the path of the left-out copy itself holds no link.
    for (tool, link, target) in [
        ("claude-code", ".agents/skills", "../.claude/skills"),
        ("claude-code", ".agents", ".claude"),
        ("copilot-cli", ".agents/skills", "../.claude/skills"),
        ("codex", ".agents", ".claude"),
        ("copilot-cli", ".claude/skills", "../.agents/skills"),
        ("claude-code", ".claude/skills", "../.agents/skills"),
    ] {
        let scratch = Scratch::installed(&format!("link-{tool}-{}", link.replace('/', "-")));
        std::fs::remove_dir_all(scratch.0.join(link)).expect("removed");
        symlink(target, scratch.0.join(link)).expect("linked");
        let ran = scratch.run(&["init", "--harness", "--for", tool]);
        succeeded(&ran, tool);
        assert!(out(&ran).contains("kept "), "{}", out(&ran));
        for path in set_of(tool) {
            assert!(scratch.0.join(&path).is_file(), "{tool}: {link}: {path}");
        }
        succeeded(&scratch.check(), "the check");
    }

    // A link out of the tree, at the directory of one skill and at one file.
    let other = Scratch::installed("link-other");
    let before = other.tree();
    let scratch = Scratch::installed("link-out");
    let directory = ".agents/skills/headwater-orient";
    std::fs::remove_dir_all(scratch.0.join(directory)).expect("removed");
    symlink(other.0.join(directory), scratch.0.join(directory)).expect("linked");
    let file = ".agents/skills/headwater-sweep/SKILL.md";
    std::fs::remove_file(scratch.0.join(file)).expect("removed");
    symlink(other.0.join(file), scratch.0.join(file)).expect("linked");
    succeeded(
        &scratch.run(&["init", "--harness", "--for", "claude-code"]),
        "the selection",
    );
    assert_eq!(other.tree(), before, "a file of another tree moved");
    assert!(scratch.0.join(directory).is_symlink());
    assert!(scratch.0.join(file).is_symlink());

    // The JSON file of one selection is a link to a file elsewhere in the
    // tree, and the selection changes. The entries behind the link stay.
    for (first, link, target, second, written) in [
        (
            "copilot-cli",
            COPILOT_HOOKS,
            "../../shared/h.json",
            "claude-code",
            CLAUDE_HOOKS,
        ),
        (
            "claude-code",
            CLAUDE_HOOKS,
            "../shared/h.json",
            "copilot-cli",
            COPILOT_HOOKS,
        ),
    ] {
        let scratch = Scratch::bound(&format!("link-json-{first}"));
        scratch.write("shared/h.json", "{}\n");
        std::fs::create_dir_all(scratch.0.join(link).parent().expect("a parent")).expect("made");
        symlink(target, scratch.0.join(link)).expect("linked");
        scratch.select(first);
        succeeded(&scratch.run(&["init", "--harness"]), first);
        assert_eq!(commands(&scratch.read("shared/h.json")).len(), 7, "{first}");
        scratch.select(second);
        let ran = scratch.run(&["init", "--harness"]);
        succeeded(&ran, second);
        let line = format!(
            "kept {link}, which the selection leaves out: the path goes through a symbolic link"
        );
        assert!(
            out(&ran).lines().any(|printed| printed == line),
            "{second}: {}",
            out(&ran)
        );
        assert!(scratch.0.join(link).is_symlink(), "{second}");
        assert_eq!(
            commands(&scratch.read("shared/h.json")).len(),
            7,
            "{second}"
        );
        assert_eq!(commands(&scratch.read(written)).len(), 7, "{second}");
    }
}

/// `codex` selects neither JSON file. Where one of the two is a link to the
/// other, the step takes its hook entries out through neither path: not
/// through the link, and not through the real path of the one file.
#[cfg(unix)]
#[test]
fn under_codex_one_json_file_behind_a_link_keeps_its_hook_entries() {
    use std::os::unix::fs::symlink;
    for (first, link, target, real) in [
        (
            "claude-code",
            CLAUDE_HOOKS,
            "../.github/hooks/headwater.json",
            COPILOT_HOOKS,
        ),
        (
            "copilot-cli",
            COPILOT_HOOKS,
            "../../.claude/settings.json",
            CLAUDE_HOOKS,
        ),
    ] {
        // With and without a member of the adopter: with none, a file that
        // lost its entries held `version` alone, and the step deleted it.
        for start in [
            "{\"version\":1}\n",
            "{\"version\":1,\"permissions\":{\"allow\":[\"Bash(ls)\"]}}\n",
        ] {
            let label = format!("codex-one-json-{first}-{}", start.len());
            let scratch = Scratch::bound(&label);
            scratch.write(real, start);
            std::fs::create_dir_all(scratch.0.join(link).parent().expect("a parent"))
                .expect("made");
            symlink(target, scratch.0.join(link)).expect("linked");
            scratch.select(first);
            succeeded(&scratch.run(&["init", "--harness"]), first);
            assert_eq!(commands(&scratch.read(real)).len(), 7, "{first}");

            scratch.select("codex");
            let lines = [
                format!(
                    "kept {link}, which the selection leaves out: the path goes through a \
                     symbolic link"
                ),
                format!(
                    "kept {real}, which the selection leaves out: a path that is a symbolic link \
                     leads to the same file"
                ),
            ];
            for run in 1..=2 {
                let ran = scratch.run(&["init", "--harness"]);
                succeeded(&ran, &format!("codex after {first}, run {run}"));
                for line in &lines {
                    assert_eq!(
                        out(&ran).lines().filter(|printed| *printed == line).count(),
                        1,
                        "{first}, run {run}: {line}: {}",
                        out(&ran)
                    );
                }
                assert!(
                    !out(&ran).contains("hook entries"),
                    "{first}, run {run}: {}",
                    out(&ran)
                );
                assert!(scratch.0.join(link).is_symlink(), "{first}, run {run}");
                assert!(scratch.0.join(real).is_file(), "{first}, run {run}");
                let held = scratch.read(real);
                assert_eq!(commands(&held).len(), 7, "{first}, run {run}: {held}");
                assert_eq!(scratch.read(link), held, "{first}, run {run}");
                let checked = scratch.check();
                succeeded(&checked, &format!("{first}, the check after run {run}"));
                assert!(
                    !out(&checked).contains("hook entries"),
                    "{first}, run {run}: {}",
                    out(&checked)
                );
            }
        }
    }

    // The link can be the third JSON path of the step, which holds no hook
    // entry. `.mcp.json` is a link to the settings file, and the entries of
    // the settings file still stay under `codex`. The link is made after the
    // install, so the file holds the hook entries alone. The case below holds
    // an install through the link.
    let scratch = Scratch::bound("codex-one-json-mcp-link");
    scratch.write(
        CLAUDE_HOOKS,
        "{\"permissions\":{\"allow\":[\"Bash(ls)\"]}}\n",
    );
    scratch.select("claude-code");
    succeeded(&scratch.run(&["init", "--harness"]), "claude-code");
    assert_eq!(commands(&scratch.read(CLAUDE_HOOKS)).len(), 7);
    std::fs::remove_file(scratch.0.join(".mcp.json")).expect("the step wrote it");
    symlink(CLAUDE_HOOKS, scratch.0.join(".mcp.json")).expect("linked");

    scratch.select("codex");
    let line = format!(
        "kept {CLAUDE_HOOKS}, which the selection leaves out: a path that is a symbolic link \
         leads to the same file"
    );
    for run in 1..=2 {
        let ran = scratch.run(&["init", "--harness"]);
        succeeded(&ran, &format!("codex after claude-code, run {run}"));
        assert_eq!(
            out(&ran).lines().filter(|printed| *printed == line).count(),
            1,
            "run {run}: {line}: {}",
            out(&ran)
        );
        assert!(scratch.0.join(".mcp.json").is_symlink(), "run {run}");
        let held = scratch.read(CLAUDE_HOOKS);
        assert_eq!(commands(&held).len(), 7, "run {run}: {held}");
    }
}

/// The JSON file of the selection is a link to the JSON file that the
/// selection leaves out, so the two paths are one file. The step merges its
/// hook entries through the selected path, and it does not take them out
/// through the other one. `kept` is the path that the run names as kept.
#[cfg(unix)]
#[test]
fn a_json_file_that_the_selected_path_also_leads_to_keeps_its_hook_entries() {
    use std::os::unix::fs::symlink;
    for (tool, link, target, kept, start) in [
        (
            "claude-code",
            CLAUDE_HOOKS,
            "../.github/hooks/headwater.json",
            COPILOT_HOOKS,
            "{\"version\":1,\"permissions\":{\"allow\":[\"Bash(ls)\"]}}\n",
        ),
        (
            "copilot-cli",
            COPILOT_HOOKS,
            "../../.claude/settings.json",
            CLAUDE_HOOKS,
            "{\"permissions\":{\"allow\":[\"Bash(ls)\"]}}\n",
        ),
    ] {
        let scratch = Scratch::bound(&format!("one-json-{tool}"));
        scratch.write(kept, start);
        std::fs::create_dir_all(scratch.0.join(link).parent().expect("a parent")).expect("made");
        symlink(target, scratch.0.join(link)).expect("linked");
        scratch.select(tool);
        let line = format!(
            "kept {kept}, which the selection leaves out: a selected path leads to the same file"
        );
        // The second run is the one that took the entries out.
        for run in 1..=3 {
            let ran = scratch.run(&["init", "--harness"]);
            succeeded(&ran, &format!("{tool}, run {run}"));
            assert!(scratch.0.join(link).is_symlink(), "{tool}, run {run}");
            assert!(scratch.0.join(kept).is_file(), "{tool}, run {run}");
            let held = scratch.read(kept);
            assert_eq!(commands(&held).len(), 7, "{tool}, run {run}: {held}");
            assert!(held.contains("Bash(ls)"), "{tool}, run {run}: {held}");
            assert_eq!(scratch.read(link), held, "{tool}, run {run}");
            if run > 1 {
                assert_eq!(
                    out(&ran)
                        .lines()
                        .filter(|printed| **printed == line)
                        .count(),
                    1,
                    "{tool}, run {run}: {}",
                    out(&ran)
                );
                assert!(!out(&ran).contains("removed "), "{tool}: {}", out(&ran));
            }
            let checked = scratch.check();
            succeeded(&checked, &format!("{tool}, the check after run {run}"));
            assert!(
                !out(&checked).contains("removes"),
                "{tool}, run {run}: {}",
                out(&checked)
            );
        }
        let before = scratch.tree();
        succeeded(&scratch.run(&["init", "--harness"]), tool);
        assert_eq!(scratch.tree(), before, "{tool}: a stable tree moved");
    }

    // The left-out path is itself the link to the selected file. Both reasons
    // are true of it, and the run gives the one about the path.
    let scratch = Scratch::bound("one-json-left-out-link");
    scratch.write(CLAUDE_HOOKS, "{}\n");
    std::fs::create_dir_all(scratch.0.join(".github/hooks")).expect("made");
    symlink("../../.claude/settings.json", scratch.0.join(COPILOT_HOOKS)).expect("linked");
    scratch.select("claude-code");
    succeeded(&scratch.run(&["init", "--harness"]), "claude-code");
    let ran = scratch.run(&["init", "--harness"]);
    succeeded(&ran, "claude-code, the second run");
    let line = format!(
        "kept {COPILOT_HOOKS}, which the selection leaves out: the path goes through a symbolic \
         link"
    );
    assert!(
        out(&ran).lines().any(|printed| printed == line),
        "{}",
        out(&ran)
    );
    assert_eq!(commands(&scratch.read(CLAUDE_HOOKS)).len(), 7);
}

/// How many `headwater` servers a JSON text of the step holds.
fn servers(text: &str) -> usize {
    text.lines()
        .filter(|line| line.trim() == "\"headwater\": {")
        .count()
}

/// #2717, the decisive case: `.mcp.json` and the file of the hook entries are
/// both selected, and one is a link to the other. One run leaves the entries
/// of both in the one file. It decided each path from the bytes on disk before
/// either write, so the second write took out what the first one put there,
/// after a line that said the entries were added.
///
/// The case looks after ONE run, because a second run repaired the file.
#[cfg(unix)]
#[test]
fn one_run_leaves_the_hook_entries_and_the_server_in_one_json_file_behind_two_selected_paths() {
    use std::os::unix::fs::symlink;
    let adopter = "{\"permissions\":{\"allow\":[\"Bash(ls)\"]}}\n";
    let mut layouts = 0;
    for (tool, hooks, to_hooks, to_server) in [
        ("claude-code", CLAUDE_HOOKS, CLAUDE_HOOKS, "../.mcp.json"),
        ("none", CLAUDE_HOOKS, CLAUDE_HOOKS, "../.mcp.json"),
        (
            "copilot-cli",
            COPILOT_HOOKS,
            COPILOT_HOOKS,
            "../../.mcp.json",
        ),
    ] {
        for (link, target, real) in [
            (".mcp.json", to_hooks, hooks),
            (hooks, to_server, ".mcp.json"),
        ] {
            // With no start, the link leads to a file that is not there yet.
            for start in [Some(adopter), None] {
                layouts += 1;
                let label = format!("{tool}, {link} -> {real}, dangling {}", start.is_none());
                let scratch = Scratch::bound(&format!("one-json-server-{layouts}"));
                if let Some(start) = start {
                    scratch.write(real, start);
                }
                let at = scratch.0.join(link);
                std::fs::create_dir_all(at.parent().expect("a parent")).expect("made");
                symlink(target, &at).expect("linked");
                if tool != "none" {
                    scratch.select(tool);
                }

                let ran = scratch.run(&["init", "--harness"]);
                succeeded(&ran, &label);
                let held = scratch.read(real);
                // The seven hook entries, and the command of the server.
                assert_eq!(commands(&held).len(), 7 + 1, "{label}: {held}");
                assert_eq!(servers(&held), 1, "{label}: {held}");
                assert_eq!(held.contains("Bash(ls)"), start.is_some(), "{label}");
                assert_eq!(
                    held.contains("\"version\": 1"),
                    tool == "copilot-cli",
                    "{label}: {held}"
                );
                assert!(at.is_symlink(), "{label}");
                assert!(!scratch.0.join(real).is_symlink(), "{label}");
                assert_eq!(scratch.read(link), held, "{label}");

                let printed: Vec<String> = out(&ran)
                    .lines()
                    .filter(|line| line.contains(".json"))
                    .map(str::to_string)
                    .collect();
                let line = |count: &str, path: &str| match start {
                    Some(_) => format!(
                        "added {count} of this release to {path}, and kept every entry it held"
                    ),
                    None => format!("wrote {path}"),
                };
                assert_eq!(
                    printed,
                    [line("7 entries", hooks), line("1 entry", ".mcp.json")],
                    "{label}"
                );

                succeeded(&scratch.check(), &format!("{label}, the check"));
                let before = scratch.tree();
                succeeded(&scratch.run(&["init", "--harness"]), &label);
                assert_eq!(scratch.tree(), before, "{label}: a stable tree moved");
            }
        }
    }
    assert_eq!(layouts, 12);
}

/// A path that the step cannot write is found before the first write (#2758).
/// The step wrote the skills, the agent and the line of `--for`, and then
/// failed on `.mcp.json`, so a refused run left a part of the set behind.
#[cfg(unix)]
#[test]
fn a_server_file_that_cannot_be_written_is_found_before_the_first_write() {
    use std::os::unix::fs::symlink;
    let runs = [
        None,
        Some("claude-code"),
        Some("copilot-cli"),
        Some("codex"),
    ];
    for (at, tool) in runs.into_iter().enumerate() {
        let scratch = Scratch::bound(&format!("server-dangling-{at}"));
        symlink("absent/dir/x.json", scratch.0.join(".mcp.json")).expect("linked");
        let before = scratch.tree();
        let mut arguments = vec!["init", "--harness"];
        arguments.extend(tool.iter().flat_map(|tool| ["--for", tool]));
        let ran = scratch.run(&arguments);
        if tool == Some("codex") {
            // Codex does not read `.mcp.json`, so the step does not write it.
            succeeded(&ran, "codex");
            continue;
        }
        nothing_moved(&scratch, &before, &ran, ".mcp.json", &format!("{tool:?}"));
        assert!(
            err(&ran).contains("absent/dir/x.json"),
            "the refusal names where the link leads: {}",
            err(&ran)
        );
    }
}

/// A refused run left the tree as it was: each file, the declaration
/// included, and no directory of the set, which [`Scratch::tree`] does not
/// list.
#[cfg(unix)]
fn nothing_moved(
    scratch: &Scratch,
    before: &BTreeMap<String, Vec<u8>>,
    ran: &Output,
    path: &str,
    label: &str,
) {
    refused(ran, label);
    let said = err(ran);
    assert!(
        said.contains(&format!("cannot write {path}")),
        "{label}: {said}"
    );
    assert!(
        said.contains("The harness step changed no file"),
        "{label}: {said}"
    );
    assert_eq!(
        out(ran),
        "",
        "{label}: no line says that a file was written"
    );
    assert_eq!(&scratch.tree(), before, "{label}: a file moved");
    for folder in [".claude", ".agents", ".github", "absent"] {
        let held = before
            .keys()
            .any(|path| path.starts_with(&format!("{folder}/")) || path == folder);
        assert_eq!(
            scratch.0.join(folder).exists(),
            held,
            "{label}: {folder} was made or removed"
        );
    }
}

/// The same for each other path of the set, and for the ways a link can lead
/// to no directory.
#[cfg(unix)]
#[test]
fn a_link_with_no_directory_behind_it_is_refused_and_a_link_to_an_absent_file_is_not() {
    use std::os::unix::fs::symlink;
    let link = |label: &str, links: &[(&str, &str)]| {
        let scratch = Scratch::bound(&format!("link-{label}"));
        for (path, target) in links {
            let at = scratch.0.join(path);
            std::fs::create_dir_all(at.parent().expect("a parent")).expect("made");
            symlink(target, at).expect("linked");
        }
        scratch
    };
    for (label, path, links) in [
        (
            "up",
            ".mcp.json",
            &[(".mcp.json", "../no-such-dir/x.json")][..],
        ),
        (
            "chain",
            ".mcp.json",
            &[
                (".mcp.json", "second.json"),
                ("second.json", "absent/x.json"),
            ],
        ),
        (
            "absolute",
            ".mcp.json",
            &[(".mcp.json", "/no-such-headwater-dir/x.json")],
        ),
        // An earlier path of the step makes a file here, and no directory.
        (
            "under-a-file",
            ".mcp.json",
            &[(".mcp.json", ".claude/settings.json/x.json")],
        ),
    ] {
        let scratch = link(label, links);
        let before = scratch.tree();
        let ran = scratch.run(&["init", "--harness"]);
        nothing_moved(&scratch, &before, &ran, path, label);
    }

    // The directory of the skills is the link, and `.agents` is there.
    let scratch = link("skills", &[(".agents/skills", "../absent/skills")]);
    let before = scratch.tree();
    let ran = scratch.run(&["init", "--harness", "--for", "codex"]);
    refused(&ran, "skills");
    assert!(
        err(&ran).contains("cannot write .agents/skills/"),
        "{}",
        err(&ran)
    );
    assert!(
        err(&ran).contains("skills is a link to no directory"),
        "{}",
        err(&ran)
    );
    assert_eq!(scratch.tree(), before);
    assert_eq!(out(&ran), "");

    // The directory behind the link is there, and the file is not (#2717).
    for (label, links) in [
        ("sibling", &[(".mcp.json", "shared.json")][..]),
        (
            "sibling-chain",
            &[(".mcp.json", "second.json"), ("second.json", "shared.json")],
        ),
        (
            "sibling-long-chain",
            &[
                (".mcp.json", "a.json"),
                ("a.json", "b.json"),
                ("b.json", "c.json"),
            ],
        ),
        // An earlier path of the step makes this directory.
        ("made", &[(".mcp.json", ".claude/agents/../shared.json")]),
    ] {
        let scratch = link(label, links);
        succeeded(&scratch.run(&["init", "--harness"]), label);
        assert_eq!(servers(&scratch.read(".mcp.json")), 1, "{label}");
        assert!(scratch.0.join(".mcp.json").is_symlink(), "{label}");
        succeeded(&scratch.check(), label);
        let before = scratch.tree();
        succeeded(&scratch.run(&["init", "--harness"]), label);
        assert_eq!(
            scratch.tree(),
            before,
            "{label}: the second run moved a file"
        );
    }
}

/// A link of one path can lead to the place where a later path of the same run
/// goes. Where the earlier write would stop the later one, the step finds that
/// before the first write as well.
#[cfg(unix)]
#[test]
fn a_path_that_an_earlier_path_of_the_run_stops_is_found_before_the_first_write() {
    use std::os::unix::fs::symlink;
    const ORIENT_CLAUDE: &str = ".claude/skills/headwater-orient/SKILL.md";
    const ORIENT_SHARED: &str = ".agents/skills/headwater-orient/SKILL.md";
    for (at, (tool, link, target, says)) in [
        // A file where a later path needs a directory.
        (
            Some("copilot-cli"),
            ORIENT_SHARED,
            "../../../.github",
            ".github",
        ),
        (None, ORIENT_CLAUDE, "../../../.agents", ".agents"),
        // The text of a skill where a later path merges into a JSON file.
        (
            None,
            ORIENT_CLAUDE,
            "../../../.mcp.json",
            "cannot write .mcp.json: it leads to the same file as .claude/skills/",
        ),
        (
            None,
            ".mcp.json",
            ORIENT_CLAUDE,
            "cannot write .mcp.json: it leads to the same file as .claude/skills/",
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let label = format!("{link} -> {target}");
        let scratch = Scratch::bound(&format!("earlier-path-{at}"));
        let from = scratch.0.join(link);
        std::fs::create_dir_all(from.parent().expect("a parent")).expect("made");
        symlink(target, &from).expect("linked");
        let before = scratch.tree();
        let folders = [".claude", ".agents", ".github", ".mcp.json"];
        let there = || folders.map(|folder| scratch.0.join(folder).exists());
        let held = there();
        let mut arguments = vec!["init", "--harness"];
        arguments.extend(tool.iter().flat_map(|tool| ["--for", tool]));

        let ran = scratch.run(&arguments);
        refused(&ran, &label);
        let said = err(&ran);
        assert!(said.contains(says), "{label}: {said}");
        assert!(
            said.contains("The harness step changed no file"),
            "{label}: {said}"
        );
        assert_eq!(out(&ran), "", "{label}");
        assert_eq!(scratch.tree(), before, "{label}: a file moved");
        assert_eq!(there(), held, "{label}: a folder was made or removed");
    }

    // The text of an agent file stops the merge as the text of a skill does,
    // and here the directory of the absent file is there.
    let scratch = Scratch::bound("earlier-path-agent");
    let agent = ".claude/agents/headwater-maintainer.md";
    scratch.write(".claude/agents/mine.md", "An agent of the adopter.\n");
    symlink(agent, scratch.0.join(".mcp.json")).expect("linked");
    let before = scratch.tree();
    let ran = scratch.run(&["init", "--harness", "--for", "claude-code"]);
    nothing_moved(&scratch, &before, &ran, ".mcp.json", "an agent file");
    assert!(
        err(&ran).contains(&format!("it leads to the same file as {agent}")),
        "{}",
        err(&ran)
    );

    // Two copies of one skill hold the same text, so one file serves both.
    let scratch = Scratch::bound("earlier-path-shared");
    let from = scratch.0.join(ORIENT_SHARED);
    std::fs::create_dir_all(from.parent().expect("a parent")).expect("made");
    symlink(Path::new("../../..").join(ORIENT_CLAUDE), &from).expect("linked");
    succeeded(&scratch.run(&["init", "--harness"]), "one skill, two paths");
    assert!(from.is_symlink());
    succeeded(&scratch.check(), "one skill, two paths, the check");
}

/// A file or a directory whose mode stops the write is found first too, and a
/// read-only file that needs no change stops nothing.
#[cfg(unix)]
#[test]
fn a_mode_that_stops_a_write_is_found_before_the_first_write() {
    use std::os::unix::fs::PermissionsExt;
    let mode = |at: &Path, mode: u32| {
        std::fs::set_permissions(at, std::fs::Permissions::from_mode(mode)).expect("the mode");
    };
    let state = |at: &Path| {
        let found = std::fs::metadata(at).expect("is there");
        (
            found.permissions().mode(),
            found.modified().expect("a time"),
        )
    };

    let scratch = Scratch::bound("mode-file");
    scratch.write(".mcp.json", "{\"other\":1}\n");
    let server = scratch.0.join(".mcp.json");
    mode(&server, 0o444);
    if std::fs::OpenOptions::new()
        .write(true)
        .open(&server)
        .is_ok()
    {
        println!("skipped: this user can write a file of mode 0444, as root can");
        return;
    }
    let (before, was) = (scratch.tree(), state(&server));
    let ran = scratch.run(&["init", "--harness", "--for", "claude-code"]);
    nothing_moved(&scratch, &before, &ran, ".mcp.json", "a 0444 file");
    assert_eq!(state(&server), was, "the file itself moved");

    // `--check` reports the path, and asks nothing about the write.
    let checked = scratch.check();
    refused(&checked, "the check");
    assert!(!err(&checked).contains("cannot write"), "{}", err(&checked));
    assert_eq!(scratch.tree(), before);

    // The root takes no new file, and two directories of the set are there.
    let scratch = Scratch::bound("mode-root");
    for folder in [".claude", ".agents"] {
        std::fs::create_dir_all(scratch.0.join(folder)).expect("made");
    }
    let before = scratch.tree();
    mode(&scratch.0, 0o555);
    let ran = scratch.run(&["init", "--harness"]);
    mode(&scratch.0, 0o755);
    refused(&ran, "a 0555 root");
    assert!(
        err(&ran).contains("cannot write .mcp.json"),
        "{}",
        err(&ran)
    );
    assert_eq!(scratch.tree(), before);
    for folder in [".claude", ".agents"] {
        let inside = std::fs::read_dir(scratch.0.join(folder)).expect("lists");
        assert_eq!(inside.count(), 0, "{folder} is as empty as it was");
    }

    // The step takes its entries out of a file that the selection leaves out,
    // so it writes that file too.
    let scratch = Scratch::bound("mode-left-out");
    scratch.write(
        CLAUDE_HOOKS,
        "{\"permissions\":{\"allow\":[\"Bash(ls)\"]}}\n",
    );
    succeeded(&scratch.run(&["init", "--harness"]), "a full install");
    mode(&scratch.0.join(CLAUDE_HOOKS), 0o444);
    let before = scratch.tree();
    let ran = scratch.run(&["init", "--harness", "--for", "codex"]);
    nothing_moved(&scratch, &before, &ran, CLAUDE_HOOKS, "a left-out file");

    // Every file is current, so no file is written and none is asked.
    let scratch = Scratch::installed("mode-current");
    for path in every_path() {
        mode(&scratch.0.join(path), 0o444);
    }
    let before = scratch.tree();
    succeeded(
        &scratch.run(&["init", "--harness"]),
        "read-only and current",
    );
    assert_eq!(scratch.tree(), before);
}

/// YAML takes neither U+FFFE nor U+FFFF as a raw character, and the step read
/// a JSON file with the YAML loader until #2909. The step wrote the two raw,
/// and then refused its own file on the second run (#2758).
#[test]
fn a_settings_file_with_the_two_characters_yaml_refuses_passes_a_second_run() {
    let scratch = Scratch::bound("two-characters");
    scratch.write(
        CLAUDE_HOOKS,
        "{\"env\":{\"A\\ufffeB\":\"c\\uffffd\",\"E\":\"\\uFFFE\\ufffd\"}}\n",
    );
    succeeded(&scratch.run(&["init", "--harness"]), "the first run");
    let held = scratch.read(CLAUDE_HOOKS);
    for escaped in ["\"A\\ufffeB\"", "\"c\\uffffd\"", "\"\\ufffe\u{fffd}\""] {
        assert!(held.contains(escaped), "{escaped}: {held}");
    }
    assert!(!held.contains(['\u{fffe}', '\u{ffff}']), "{held:?}");
    let before = scratch.tree();
    succeeded(&scratch.run(&["init", "--harness"]), "the second run");
    assert_eq!(scratch.tree(), before, "the second run moved a file");
    succeeded(&scratch.check(), "the check");
}

/// Each JSON file that the step merges into, with the selection that takes it.
const JSON_FILES: [(&str, &str); 3] = [
    (CLAUDE_HOOKS, "claude-code"),
    (".mcp.json", "claude-code"),
    (COPILOT_HOOKS, "copilot-cli"),
];

/// The step reads each string that JSON permits, and the value is the same
/// after the write. The YAML loader refused every one of these (#2909).
#[test]
fn a_string_that_json_permits_is_the_same_value_after_the_step_writes_the_file() {
    use headwater_cli::strict_json::{get, parse};
    for (at, (path, tool)) in JSON_FILES.into_iter().enumerate() {
        for (case, (written, value)) in [
            ("\\ud83d\\ude80", "\u{1f680}"),
            ("\u{7f}", "\u{7f}"),
            ("\u{9b}", "\u{9b}"),
            ("\u{fffe}", "\u{fffe}"),
            ("\u{ffff}", "\u{ffff}"),
        ]
        .into_iter()
        .enumerate()
        {
            let label = format!("{path}, {value:?}");
            let scratch = Scratch::bound(&format!("json-string-{at}-{case}"));
            scratch.select(tool);
            scratch.write(
                path,
                format!(
                    "{{\"mine\":{{\"k{written}\":[\"a{written}b\",-0,1.50e+3,true,false,null]}}}}"
                ),
            );
            succeeded(&scratch.run(&["init", "--harness"]), &label);
            let held = parse(&scratch.read(path)).expect("the step writes JSON");
            let mine = get(held.as_object().expect("an object"), "mine").expect("kept");
            assert_eq!(
                mine,
                &parse(&format!(
                    "{{\"k{value}\":[\"a{value}b\",-0,1.50e+3,true,false,null]}}"
                ))
                .expect("JSON"),
                "{label}"
            );
            succeeded(&scratch.check(), &label);
            let before = scratch.tree();
            succeeded(&scratch.run(&["init", "--harness"]), &label);
            assert_eq!(scratch.tree(), before, "{label}: the second run wrote");
        }
    }
}

/// A file that the step refuses is refused with a true reason, and the run
/// writes nothing. The step read a comment, a trailing comma and block YAML,
/// and it lost the comment or wrote a file that is not JSON (#2909).
#[test]
fn a_json_file_that_the_step_cannot_read_is_refused_with_the_reason_and_nothing_moves() {
    const UNREAD: &str = "the step cannot read it as JSON: ";
    let deep = |levels: usize| {
        format!(
            "{{\"a\":{}{}}}",
            "[".repeat(levels - 1),
            "]".repeat(levels - 1)
        )
    };
    let rows = [
        ("[]".to_string(), "it is not one JSON object"),
        ("\"text\"".to_string(), "it is not one JSON object"),
        (
            "{\"a\":1,\"a\":2}".to_string(),
            "the member `a` stated twice in one object",
        ),
        (
            "{\"\\u001b[2J\\u202e\":1,\"\\u001b[2J\\u202e\":2}".to_string(),
            "the member `\\u{1b}[2J\\u{202e}` stated twice in one object",
        ),
        (
            "{\"a\":\"\\ud83d\"}".to_string(),
            "half of a surrogate pair",
        ),
        (deep(65), "nested more than 64 deep"),
        ("{\"a\": 1 // c\n}".to_string(), UNREAD),
        ("{\"a\":0x1}".to_string(), UNREAD),
        ("{\"a\": 1} # why\n".to_string(), UNREAD),
        ("{\"a\": 1,}".to_string(), UNREAD),
        ("a: 1\n".to_string(), UNREAD),
        ("{'a': 1}".to_string(), UNREAD),
    ];
    for (at, (path, tool)) in JSON_FILES.into_iter().enumerate() {
        for (case, (text, why)) in rows.iter().enumerate() {
            let scratch = Scratch::bound(&format!("json-refused-{at}-{case}"));
            scratch.write(path, text);
            let before = scratch.tree();
            let ran = scratch.run(&["init", "--harness", "--for", tool]);
            refused(&ran, text);
            let said = err(&ran);
            assert!(said.contains(path) && said.contains(why), "{text}: {said}");
            assert_eq!(
                said.contains(UNREAD),
                *why != "it is not one JSON object",
                "{text}: {said}"
            );
            assert_eq!(scratch.tree(), before, "{text}: a file moved");
            scratch.select(tool);
            let checked = scratch.check();
            refused(&checked, text);
            for said in [said, err(&checked)] {
                assert!(
                    !said.contains(|c: char| (c.is_control() && c != '\n') || c == '\u{202e}'),
                    "{text}: {said:?}"
                );
            }
        }
        let scratch = Scratch::bound(&format!("json-deep-{at}"));
        scratch.write(path, deep(64));
        succeeded(
            &scratch.run(&["init", "--harness", "--for", tool]),
            "64 levels",
        );
    }
}

/// `codex` reads neither file with hook entries. One that the step can read
/// loses the entries of the step, whatever strings it holds. One that the step
/// cannot read stays, and the step names it where it can hold an entry (#2909).
#[test]
fn a_left_out_json_file_loses_its_entries_or_is_named_with_the_reason() {
    let scratch = Scratch::installed("left-out-pair");
    let settings = scratch.read(CLAUDE_HOOKS);
    let with = |member: &str| settings.replacen('{', &format!("{{\n  {member},"), 1);
    scratch.write(CLAUDE_HOOKS, with("\"mine\": \"\\ud83d\\ude80\""));
    let ran = scratch.run(&["init", "--harness", "--for", "codex"]);
    succeeded(&ran, "a pair");
    assert!(
        out(&ran).contains(&format!(
            "removed the 7 hook entries of the step from {CLAUDE_HOOKS}"
        )),
        "{}",
        out(&ran)
    );
    assert_eq!(
        scratch.read(CLAUDE_HOOKS),
        "{\n  \"mine\": \"\u{1f680}\"\n}\n"
    );

    let comma = settings.trim_end().strip_suffix('}').expect("an object");
    for (label, path, text, why) in [
        (
            "comma",
            CLAUDE_HOOKS,
            format!("{},}}\n", comma.trim_end()).into_bytes(),
            Some("the step cannot read it as JSON: "),
        ),
        (
            "server",
            ".mcp.json",
            b"{\"mcpServers\":{\"headwater\":{},}}".to_vec(),
            Some("the step cannot read it as JSON: "),
        ),
        (
            "hook-file",
            COPILOT_HOOKS,
            b"[\"headwater\"]".to_vec(),
            Some("it is not one JSON object"),
        ),
        (
            "bytes",
            CLAUDE_HOOKS,
            b"\xff headwater".to_vec(),
            Some("it is not UTF-8 text"),
        ),
        (
            "earlier",
            CLAUDE_HOOKS,
            format!(
                "{{\"hooks\":{{\"Stop\":[{{\"hooks\":[{{\"command\":{:?}}},]}}]}}}}",
                headwater_cli::harness::HOOK_ENTRIES[0].retired_command()
            )
            .into_bytes(),
            Some("the step cannot read it as JSON: "),
        ),
        ("other", CLAUDE_HOOKS, b"{\"mine\":1,}".to_vec(), None),
    ] {
        let scratch = Scratch::bound(&format!("left-out-{label}"));
        scratch.write(path, &text);
        for run in [
            &["init", "--harness", "--for", "codex"][..],
            &["init", "--harness", "--check"],
            &["init", "--harness"],
        ] {
            let ran = scratch.run(run);
            succeeded(&ran, label);
            let start =
                why.map(|why| format!("kept {path}, which the selection leaves out: {why}"));
            let named: Vec<_> = out(&ran)
                .lines()
                .filter(|line| line.contains(path))
                .map(str::to_string)
                .collect();
            assert_eq!(
                named.len(),
                usize::from(start.is_some()),
                "{label}: {named:?}"
            );
            if let Some(start) = start {
                assert!(named[0].starts_with(&start), "{label}: {named:?}");
            }
            assert_eq!(scratch.tree()[path], text, "{label}: the file moved");
        }
    }
}

/// A left-out JSON file that the step cannot open stays, and the step and the
/// check each name it with the reason and exit 0 (#2604). The content is not
/// known, so the step names the file whatever it holds. A file that the step
/// can see is absent is not named.
#[cfg(unix)]
#[test]
fn a_left_out_json_file_that_cannot_be_opened_stays_and_is_named_with_the_reason() {
    use std::os::unix::fs::PermissionsExt;
    let mode = |at: &Path, mode: u32| {
        std::fs::set_permissions(at, std::fs::Permissions::from_mode(mode)).expect("the mode");
    };
    let named = |ran: &Output, path: &str| -> Vec<String> {
        out(ran)
            .lines()
            .filter(|line| line.contains(path))
            .map(str::to_string)
            .collect()
    };
    let text = "{\"mine\": 1}\n";
    for (label, tool, path) in [
        ("settings", "codex", CLAUDE_HOOKS),
        ("server", "codex", ".mcp.json"),
        ("hook-file", "codex", COPILOT_HOOKS),
        ("settings-copilot", "copilot-cli", CLAUDE_HOOKS),
        ("hook-file-claude", "claude-code", COPILOT_HOOKS),
    ] {
        for directory in [false, true] {
            let scratch = Scratch::bound(&format!("unopened-{label}-{directory}"));
            let at = scratch.0.join(path);
            if directory {
                std::fs::create_dir_all(&at).expect("a directory at the path");
            } else {
                scratch.write(path, text);
                mode(&at, 0o000);
                // A process that reads the file anyway, as root does, skips it.
                if std::fs::read(&at).is_ok() {
                    continue;
                }
            }
            for run in [
                &["init", "--harness", "--for", tool][..],
                &["init", "--harness", "--check"],
            ] {
                let ran = scratch.run(run);
                succeeded(&ran, &format!("{label}: {run:?}"));
                let lines = named(&ran, path);
                assert_eq!(lines.len(), 1, "{label}: {run:?}: {}", out(&ran));
                let start =
                    format!("kept {path}, which the selection leaves out: cannot read {path}: ");
                assert!(lines[0].starts_with(&start), "{label}: {}", lines[0]);
            }
            if directory {
                assert!(at.is_dir(), "{label}: the directory moved");
                std::fs::remove_dir(&at).expect("removed");
            } else {
                mode(&at, 0o644);
                assert_eq!(scratch.read(path), text, "{label}: the file moved");
                std::fs::remove_file(&at).expect("removed");
            }
            let absent = scratch.check();
            succeeded(&absent, "no file");
            assert_eq!(named(&absent, path), Vec::<String>::new(), "{label}");
        }
    }
}

/// Each left-out JSON file that cannot be opened gets its line, and not the
/// first one alone. A link to itself is there and cannot be opened (#2604).
#[cfg(unix)]
#[test]
fn every_left_out_json_file_that_cannot_be_opened_is_named_and_so_is_a_link_to_itself() {
    use std::os::unix::fs::PermissionsExt;
    let server = ".mcp.json";
    let holds = |scratch: &Scratch, paths: &[&str]| {
        for run in [
            &["init", "--harness"][..],
            &["init", "--harness", "--check"],
        ] {
            let ran = scratch.run(run);
            succeeded(&ran, &format!("{run:?}"));
            for path in paths {
                let start =
                    format!("kept {path}, which the selection leaves out: cannot read {path}: ");
                let said = out(&ran);
                let named = said.lines().filter(|line| line.starts_with(&start));
                assert_eq!(named.count(), 1, "{path}: {run:?}: {said}");
            }
        }
    };

    let looped = Scratch::installed("unopened-loop");
    looped.select("codex");
    std::fs::remove_file(looped.0.join(server)).expect("removed");
    std::os::unix::fs::symlink(server, looped.0.join(server)).expect("a link to itself");
    holds(&looped, &[server]);

    let both = Scratch::installed("unopened-both");
    both.select("codex");
    for path in [CLAUDE_HOOKS, server] {
        std::fs::set_permissions(both.0.join(path), std::fs::Permissions::from_mode(0o000))
            .expect("the mode");
    }
    // A process that reads the file anyway, as root does, skips this half.
    if std::fs::read(both.0.join(server)).is_err() {
        holds(&both, &[CLAUDE_HOOKS, server]);
    }
}

/// Two states stop the run before it names a left-out file that cannot be
/// opened: a directory of the earlier hook scripts that cannot be searched, and
/// a selected file that the step did not write (#2604).
#[cfg(unix)]
#[test]
fn a_run_that_stops_names_what_stops_it_and_no_left_out_json_file() {
    use std::os::unix::fs::PermissionsExt;
    let mode = |at: &Path, mode: u32| {
        std::fs::set_permissions(at, std::fs::Permissions::from_mode(mode)).expect("the mode");
    };
    let scratch = Scratch::bound("stops-directory");
    scratch.select("codex");
    scratch.write(CLAUDE_HOOKS, "{}\n");
    let folder = scratch.0.join(".claude");
    mode(&folder, 0o000);
    // A process that reads the file anyway, as root does, skips the case.
    if std::fs::read(scratch.0.join(CLAUDE_HOOKS)).is_ok() {
        return;
    }
    let runs = [
        scratch.run(&["init", "--harness"]),
        scratch.run(&["init", "--harness", "--check"]),
    ];
    mode(&folder, 0o755);
    assert!(!scratch.0.join(".agents").exists(), "a run wrote a file");
    for ran in &runs {
        refused(ran, "a directory that cannot be searched");
        let why = "cannot read .claude/hooks/intent.sh: ";
        assert!(err(ran).contains(why), "{}", err(ran));
        assert!(!out(ran).contains(CLAUDE_HOOKS), "{}", out(ran));
    }

    let scratch = Scratch::bound("stops-foreign");
    scratch.select("codex");
    let skill = ".agents/skills/headwater-orient/SKILL.md";
    scratch.write(skill, "mine\n");
    scratch.write(".mcp.json", "{}\n");
    mode(&scratch.0.join(".mcp.json"), 0o000);
    let ran = scratch.run(&["init", "--harness"]);
    refused(&ran, "a selected file that the step did not write");
    assert!(err(&ran).contains(skill), "{}", err(&ran));
    assert!(!out(&ran).contains(".mcp.json"), "{}", out(&ran));
    let checked = scratch.check();
    refused(&checked, "the check of the same tree");
    assert!(
        out(&checked).contains("kept .mcp.json, which the selection leaves out: cannot read"),
        "{}",
        out(&checked)
    );
}

/// Two files of the set with different text behind one file never settle: each
/// run wrote one over the other, and the check failed after every run (#2909).
/// The second state is what release 0.21.2 leaves, where one of the two paths
/// holds the text of this release and needs no write.
#[cfg(unix)]
#[test]
fn two_paths_that_lead_to_one_file_and_need_different_text_are_refused_and_named() {
    use std::os::unix::fs::symlink;
    let skill = |name: &str| format!(".claude/skills/{name}/SKILL.md");
    let (orient, sweep) = (skill("headwater-orient"), skill("headwater-sweep"));
    // What the one file holds, where it is there before the run.
    for holds in [None, Some(&orient), Some(&sweep)] {
        for (shape, tool) in [
            ("folder", None),
            ("file", Some("claude-code")),
            ("hard", None),
            ("agent", Some("claude-code")),
        ] {
            let label = format!("{shape}, {holds:?}");
            let state = holds.map_or("fresh", |path| match *path == orient {
                true => "orient",
                false => "sweep",
            });
            let name = format!("one-file-{shape}-{state}");
            let scratch = match holds {
                Some(_) => Scratch::installed(&name),
                None => Scratch::bound(&name),
            };
            let at = |path: &str| scratch.0.join(path);
            if holds.is_none() && shape == "hard" {
                // A hard link needs a file, so only the pair is there.
                scratch.write(&orient, shipped(&orient));
            }
            if let Some(path) = holds {
                let text = scratch.read(path);
                scratch.write(&orient, text);
                std::fs::remove_file(at(&sweep)).expect("the step wrote it");
            }
            let other = match shape {
                "agent" => CLAUDE_AGENT.to_string(),
                _ => sweep.clone(),
            };
            if shape == "agent" && holds.is_some() {
                std::fs::remove_file(at(&other)).expect("the step wrote it");
            }
            let folder = at(&other).parent().expect("a folder").to_path_buf();
            if shape == "folder" {
                let _ = std::fs::remove_dir(&folder);
                std::fs::create_dir_all(folder.parent().expect("a parent")).expect("made");
                symlink("headwater-orient", &folder).expect("linked");
            } else {
                std::fs::create_dir_all(&folder).expect("made");
                match shape {
                    "hard" => std::fs::hard_link(at(&orient), at(&other)),
                    "agent" => symlink("../skills/headwater-orient/SKILL.md", at(&other)),
                    _ => symlink("../headwater-orient/SKILL.md", at(&other)),
                }
                .expect("linked");
            }
            let orient_was_there = at(&orient).parent().expect("a folder").exists();
            let before = scratch.tree();
            let mut arguments = vec!["init", "--harness"];
            arguments.extend(tool.iter().flat_map(|tool| ["--for", tool]));
            let ran = scratch.run(&arguments);
            refused(&ran, &label);
            let said = err(&ran);
            let (first, second) = match said.find(&*orient) < said.find(&*other) {
                true => (&orient, &other),
                false => (&other, &orient),
            };
            assert!(
                said.contains(&format!(
                    "cannot write {first}: it leads to the same file as {second}, and the two \
                     hold different text. The harness step changed no file"
                )),
                "{label}: {said}"
            );
            assert_eq!(out(&ran), "", "{label}");
            assert_eq!(scratch.tree(), before, "{label}: a file moved");
            assert_eq!(
                at(&orient).parent().expect("a folder").exists(),
                orient_was_there,
                "{label}: a folder was made or removed"
            );
        }
    }
}

/// The refusal names both paths in each order of the link, also where the link
/// leads to a directory that only a later write makes, and where one of the two
/// is a JSON file, which takes no text of a skill (#2909).
#[cfg(unix)]
#[test]
fn a_link_in_either_order_and_a_json_path_on_a_skill_are_refused_with_both_paths() {
    use std::os::unix::fs::symlink;
    const SKILL: &str = ".claude/skills/headwater-sweep/SKILL.md";
    let up = |path: &str| "../".repeat(path.matches('/').count());
    let mut rows = Vec::new();
    for skills in [".claude/skills", ".agents/skills"] {
        for (link, target) in [
            ("headwater-orient", "headwater-sweep"),
            ("headwater-sweep", "headwater-orient"),
        ] {
            rows.push((
                None,
                format!("{skills}/{link}"),
                target.to_string(),
                [link, target].map(|name| format!("{skills}/{name}/SKILL.md")),
            ));
        }
    }
    for (json, tool, skill) in [
        (CLAUDE_HOOKS, "claude-code", SKILL),
        (".mcp.json", "claude-code", SKILL),
        (
            COPILOT_HOOKS,
            "copilot-cli",
            ".agents/skills/headwater-sweep/SKILL.md",
        ),
    ] {
        for (link, target) in [(json, skill), (skill, json)] {
            rows.push((
                Some(tool),
                link.to_string(),
                format!("{}{target}", up(link)),
                [link.to_string(), target.to_string()],
            ));
        }
    }
    for (at, (tool, link, target, both)) in rows.iter().enumerate() {
        for installed in [false, true] {
            let label = format!("{link} -> {target}, installed: {installed}");
            let scratch = Scratch::bound(&format!("either-order-{at}-{installed}"));
            if let Some(tool) = tool {
                scratch.select(tool);
            }
            if installed {
                succeeded(&scratch.run(&["init", "--harness"]), &label);
            }
            let from = scratch.0.join(link);
            if from.is_dir() {
                std::fs::remove_file(from.join("SKILL.md")).expect("the step wrote it");
                std::fs::remove_dir(&from).expect("the step made it");
            } else if from.exists() {
                std::fs::remove_file(&from).expect("the step wrote it");
            }
            std::fs::create_dir_all(from.parent().expect("a parent")).expect("made");
            symlink(target, &from).expect("linked");
            let before = scratch.tree();
            let ran = scratch.run(&["init", "--harness"]);
            refused(&ran, &label);
            let said = err(&ran);
            let named = |one: &str, other: &str| {
                said.contains(&format!(
                    "cannot write {one}: it leads to the same file as {other}, and the two hold \
                     different text. The harness step changed no file"
                ))
            };
            assert!(
                named(&both[0], &both[1]) || named(&both[1], &both[0]),
                "{label}: {said}"
            );
            assert_eq!(scratch.tree(), before, "{label}: a file moved");
        }
    }
}

/// The same where the link holds an absolute path and the root is `.`.
#[cfg(unix)]
#[test]
fn an_absolute_link_under_a_relative_root_is_refused_with_both_paths() {
    let scratch = Scratch::bound("absolute-link");
    let skills = scratch.0.join(".claude/skills");
    std::fs::create_dir_all(&skills).expect("made");
    std::os::unix::fs::symlink(
        skills.join("headwater-sweep"),
        skills.join("headwater-orient"),
    )
    .expect("linked");
    let ran = Command::new(env!("CARGO_BIN_EXE_headwater"))
        .args(["init", "--harness", "--root", "."])
        .current_dir(&scratch.0)
        .output()
        .expect("the binary runs");
    refused(&ran, "an absolute link");
    let said = err(&ran);
    for path in ["headwater-sweep/SKILL.md", "headwater-orient/SKILL.md"] {
        assert!(said.contains(path), "{path}: {said}");
    }
}

/// An empty file, or one of the four characters that JSON takes as white
/// space, is an empty object. Any other character is content, so the step
/// does not write over it (#2909).
#[test]
fn a_json_file_of_white_space_alone_is_empty_and_any_other_character_is_not() {
    for (at, (text, empty)) in [
        ("", true),
        (" \t\r\n", true),
        ("\u{c}", false),
        ("\u{b}", false),
        ("\u{a0}", false),
        ("\u{2028}", false),
    ]
    .into_iter()
    .enumerate()
    {
        let scratch = Scratch::bound(&format!("white-space-{at}"));
        scratch.write(CLAUDE_HOOKS, text);
        let before = scratch.tree();
        let ran = scratch.run(&["init", "--harness"]);
        if empty {
            succeeded(&ran, &format!("{text:?}"));
            succeeded(&scratch.check(), &format!("{text:?}"));
            continue;
        }
        refused(&ran, &format!("{text:?}"));
        assert!(
            err(&ran).contains("the step cannot read it as JSON: "),
            "{text:?}: {}",
            err(&ran)
        );
        assert_eq!(scratch.tree(), before, "{text:?}: a file moved");
    }
}

/// The two copies of each skill hold the same text, so one folder can serve
/// both paths, from a repository with no file of the set.
#[cfg(unix)]
#[test]
fn one_folder_of_skills_behind_two_paths_settles_in_one_run() {
    let scratch = Scratch::bound("one-folder");
    std::fs::create_dir_all(scratch.0.join(".agents")).expect("made");
    std::fs::create_dir_all(scratch.0.join(".claude/skills")).expect("made");
    std::os::unix::fs::symlink("../.claude/skills", scratch.0.join(".agents/skills"))
        .expect("linked");
    succeeded(&scratch.run(&["init", "--harness"]), "the first run");
    succeeded(&scratch.check(), "the check");
    let before = scratch.tree();
    succeeded(&scratch.run(&["init", "--harness"]), "the second run");
    assert_eq!(scratch.tree(), before);
}

/// `copilot-cli` leaves the settings file out and selects `.mcp.json`. Where
/// one is a link to the other, the settings file keeps the entries of an
/// earlier `claude-code` install, and the run says why.
#[cfg(unix)]
#[test]
fn a_left_out_settings_file_that_the_server_file_shares_keeps_its_hook_entries() {
    use std::os::unix::fs::symlink;
    for (link, target, real, why) in [
        (
            ".mcp.json",
            CLAUDE_HOOKS,
            CLAUDE_HOOKS,
            "a selected path leads to the same file",
        ),
        (
            CLAUDE_HOOKS,
            "../.mcp.json",
            ".mcp.json",
            "the path goes through a symbolic link",
        ),
    ] {
        let scratch = Scratch::bound(&format!("one-json-left-out-{}", link.len()));
        scratch.write(
            CLAUDE_HOOKS,
            "{\"permissions\":{\"allow\":[\"Bash(ls)\"]}}\n",
        );
        scratch.select("claude-code");
        succeeded(&scratch.run(&["init", "--harness"]), "claude-code");
        // The settings file of the install becomes the one file.
        let installed = scratch.read(CLAUDE_HOOKS);
        assert_eq!(commands(&installed).len(), 7);
        std::fs::remove_file(scratch.0.join(".mcp.json")).expect("the step wrote it");
        std::fs::remove_file(scratch.0.join(CLAUDE_HOOKS)).expect("the step wrote it");
        scratch.write(real, &installed);
        symlink(target, scratch.0.join(link)).expect("linked");

        scratch.select("copilot-cli");
        let line = format!("kept {CLAUDE_HOOKS}, which the selection leaves out: {why}");
        for run in 1..=2 {
            let label = format!("{link} -> {real}, run {run}");
            let ran = scratch.run(&["init", "--harness"]);
            succeeded(&ran, &label);
            assert_eq!(
                out(&ran).lines().filter(|printed| *printed == line).count(),
                1,
                "{label}: {}",
                out(&ran)
            );
            assert!(scratch.0.join(link).is_symlink(), "{label}");
            let held = scratch.read(real);
            assert_eq!(commands(&held).len(), 7 + 1, "{label}: {held}");
            assert_eq!(servers(&held), 1, "{label}: {held}");
            assert!(held.contains("Bash(ls)"), "{label}: {held}");
            assert_eq!(commands(&scratch.read(COPILOT_HOOKS)).len(), 7, "{label}");
            succeeded(&scratch.check(), &format!("{label}, the check"));
        }
    }
}

/// On an unbound repository the step runs after the declaration is written.
#[test]
fn a_selection_on_an_unbound_repository_binds_it_and_then_writes_the_line() {
    let scratch = Scratch::empty("unbound");
    scratch.write("docs/one.md", "# a document\n");
    succeeded(
        &scratch.run(&["init", "--harness", "--for", "copilot-cli"]),
        "the selection",
    );
    let declared = scratch.read(CONSUMER);
    assert!(declared.contains("\ntaxonomy:\n"), "{declared}");
    assert!(declared.ends_with("\nharness: copilot-cli\n"), "{declared}");
    assert_eq!(scratch.harness_files(), set_of("copilot-cli"));
    succeeded(&scratch.check(), "the check");
}

use crate::common;

/// The shipped package has a projection for each tool from 6.0.0, so the line
/// selects a part of the taxonomy (HW-DR-0203). The lock is stale after it, the
/// step names the two commands that are owed, and a resolve makes it current.
#[test]
fn the_line_makes_the_lock_stale_until_a_resolve() {
    let root = common::Root::new("harness-for-lock");
    let ran = root.run(&["init", "--harness", "--for", "claude-code"]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    let said = format!("{}{}", ran.out, ran.err)
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    assert!(
        said.contains("run `headwater taxonomy resolve` and `headwater generate`"),
        "{said}"
    );
    let text = std::fs::read_to_string(root.at.join(CONSUMER)).expect("reads");
    assert!(text.ends_with("\nharness: claude-code\n"));
    // The report also lists every rule it holds, so the case reads the
    // findings, and then shows that an edit of the bundles makes one too.
    let stale = || {
        let ran = root.run(&["check", "--strict", "--format", "json"]);
        let report = headwater_yaml::load(&ran.out).expect("the report is JSON");
        let findings = report
            .value
            .as_map()
            .and_then(|map| map.get("findings"))
            .and_then(|node| node.value.as_seq())
            .expect("the report lists findings");
        findings
            .iter()
            .filter_map(|finding| finding.value.as_map()?.get("rule")?.value.as_scalar())
            .any(|rule| rule.text == "taxonomy.lock.stale")
    };
    assert!(stale(), "the line selects another set of projections");
    let resolved = root.run(&["taxonomy", "resolve"]);
    assert_eq!(resolved.code, Some(0), "{resolved:?}");
    assert!(!stale(), "a resolve makes the lock current");
    let edited = text.replacen(", requirement-verification]", "]", 1);
    assert_ne!(edited, text, "the declaration selects the bundle");
    std::fs::write(root.at.join(CONSUMER), edited).expect("writes");
    assert!(stale(), "an edit of the bundles makes one finding");
}

// The policy file of the adopter (#2612). The declaration names it in one
// line, `harness_policy: <path>`, and the orient skill that the step writes
// then names that path. The engine never opens the file.

const POLICY: &str = "docs/agent-policy.md";
const ORIENT: [&str; 2] = [
    ".claude/skills/headwater-orient/SKILL.md",
    ".agents/skills/headwater-orient/SKILL.md",
];

impl Scratch {
    /// A repository whose declaration ends with `lines`.
    fn declaring(label: &str, lines: &str) -> Scratch {
        let scratch = Scratch::empty(label);
        scratch.write(CONSUMER, format!("{DECLARATION}{lines}"));
        scratch
    }
}

/// The decisive case. A step that writes the reference and still holds the
/// compiled text under `--check` passes the first two parts and fails the
/// third, and the next run of a careless branch then removes the reference.
#[test]
fn the_orient_copies_name_the_policy_file_and_the_check_holds_the_reference_and_not_the_content() {
    let scratch = Scratch::declaring("policy", &format!("harness_policy: {POLICY}\n"));
    scratch.write(POLICY, "# What a departure owes\n\nCorrect the document.\n");
    succeeded(&scratch.run(&["init", "--harness"]), "the install");
    for path in ORIENT {
        let text = scratch.read(path);
        assert!(
            text.contains(&format!("`{POLICY}`")),
            "{path} does not name the policy file:\n{text}"
        );
    }
    succeeded(&scratch.check(), "the check of what the step wrote");

    // The content of the policy file is the adopter's, and the check reads
    // none of it.
    scratch.write(POLICY, "# Another policy\n\nAsk the owner first.\n");
    succeeded(&scratch.check(), "the check after the policy changed");
    std::fs::remove_file(scratch.0.join(POLICY)).expect("removes");
    succeeded(&scratch.check(), "the check with no file at the path");

    // The bytes that this release writes with no policy, with a record line
    // that agrees with them, lack the reference.
    let orient = headwater_cli::harness::SET[0];
    assert_eq!(orient.name, "headwater-orient");
    for path in ORIENT {
        let held = scratch.read(path);
        scratch.write(path, headwater_cli::harness::installed(orient.text));
        let checked = scratch.check();
        refused(&checked, "a copy with no reference");
        assert!(err(&checked).contains(path), "{}", err(&checked));
        let other = ORIENT.iter().find(|other| **other != path).expect("two");
        assert!(!err(&checked).contains(other), "{}", err(&checked));
        scratch.write(path, held);
        succeeded(&scratch.check(), "the copy put back");
    }
}

/// With no `harness_policy` key the set is the compiled set, byte for byte.
/// With the key, the orient copies gain the block and nothing else, and no
/// other file of the set moves.
#[test]
fn the_policy_moves_the_orient_copies_alone_and_no_key_moves_nothing() {
    let plain = Scratch::installed("policy-none");
    let compiled = headwater_cli::harness::files();
    assert_eq!(compiled.len(), 9, "the skills and the agent, at each path");
    for file in &compiled {
        assert_eq!(plain.read(&file.path), file.bytes, "{}", file.path);
    }

    let named = Scratch::declaring("policy-some", &format!("harness_policy: {POLICY}\n"));
    succeeded(&named.run(&["init", "--harness"]), "the install");
    assert_eq!(named.harness_files(), every_path());
    let block = headwater_cli::harness::policy_block(POLICY);
    let record = |text: &str| text.rfind("<!-- installed by").expect("a record line");
    for (path, bytes) in plain.tree() {
        if path == CONSUMER {
            continue;
        }
        let with = named.read(&path);
        let without = String::from_utf8(bytes).expect("text");
        if !ORIENT.contains(&path.as_str()) {
            assert_eq!(with, without, "{path}");
            continue;
        }
        assert_eq!(with.matches(&block).count(), 2, "{path}");
        assert_eq!(
            with[..record(&with)].replace(&block, ""),
            without[..record(&without)],
            "{path}"
        );
        assert_ne!(with[record(&with)..], without[record(&without)..], "{path}");
        let first = with.find(&block).expect("counted");
        let section = |heading: &str| with.find(heading).expect("the heading");
        assert!(section("## Before you change a file") < first);
        assert!(first < section("## Before you answer from a record"));
        assert!(with[..first].ends_with("say that the change departs from that document.\n"));
    }
}

/// A copy with the block cut out by hand is an edited file. The check names
/// it, and the step refuses to write over it.
#[test]
fn an_orient_copy_with_the_reference_cut_out_by_hand_is_reported() {
    let scratch = Scratch::declaring("policy-cut", &format!("harness_policy: {POLICY}\n"));
    succeeded(&scratch.run(&["init", "--harness"]), "the install");
    let block = headwater_cli::harness::policy_block(POLICY);
    for path in ORIENT {
        let held = scratch.read(path);
        for cut in [held.replace(&block, ""), held.replacen(&block, "", 1)] {
            assert_ne!(cut, held);
            scratch.write(path, &cut);
            let before = scratch.tree();
            let checked = scratch.check();
            refused(&checked, "a copy with the block cut out");
            assert!(err(&checked).contains(path), "{}", err(&checked));
            refused(&scratch.run(&["init", "--harness"]), "an edited copy");
            assert_eq!(scratch.tree(), before);
        }
        scratch.write(path, held);
        succeeded(&scratch.check(), "the copy put back");
    }
}

/// A value that the step cannot read is refused, and never read as "no
/// policy": that reading would take the reference out of the skill.
#[test]
fn a_policy_value_that_is_not_one_path_under_the_root_is_refused_and_nothing_moves() {
    let scratch = Scratch::installed("policy-refused");
    for (value, says) in [
        ("", "holds no value"),
        ("\"\"", "holds no value"),
        ("~", "holds no value"),
        ("null", "holds no value"),
        ("[docs/a.md]", "holds a sequence"),
        ("[docs/a.md, docs/b.md]", "holds a sequence"),
        ("{path: docs/a.md}", "holds a mapping"),
        ("/etc/policy.md", "absolute"),
        ("\"\\\\\\\\host\\\\policy.md\"", "absolute"),
        ("C:/policy.md", "absolute"),
        ("c:policy.md", "absolute"),
        ("..", "`..`"),
        ("../policy.md", "`..`"),
        ("docs/../../policy.md", "`..`"),
        ("docs/..", "`..`"),
        ("\"docs\\\\..\\\\policy.md\"", "`..`"),
        ("docs/a`b.md", "backtick"),
        ("\"docs/a\\nb.md\"", "control character"),
        ("\"docs/a\\tb.md\"", "control character"),
        ("|\n  docs/a.md", "control character"),
        // Spaces alone are no value (#2661).
        ("\" \"", "holds no value"),
        ("\"   \"", "holds no value"),
        // A shell reads `~` as a home folder, and the root is not one.
        ("~/policy.md", "home folder"),
        ("\"~\"", "home folder"),
        ("\"~\\\\policy.md\"", "home folder"),
        ("~user/policy.md", "home folder"),
        // A URL is no place under the root.
        ("https://example.com/policy.md", "the URL"),
        ("http://example.com/policy.md", "the URL"),
        ("file:///etc/policy.md", "the URL"),
        ("a-b.c+d://host/policy.md", "the URL"),
        ("HTTPS://example.com/policy.md", "the URL"),
        ("s3://bucket/policy.md", "the URL"),
        // The text of the value names a folder: its last part is empty or
        // is `.`.
        (".", "names a folder"),
        ("./", "names a folder"),
        ("docs/", "names a folder"),
        ("docs/.", "names a folder"),
        ("\"docs\\\\\"", "names a folder"),
        // One space in front walks around the home and the absolute test, and
        // one behind walks around the folder test (#2683).
        ("\" ~/x\"", "a space in front or behind in \" ~/x\""),
        ("\" /abs\"", "a space in front or behind in \" /abs\""),
        ("\"docs/ \"", "a space in front or behind in \"docs/ \""),
        (
            "\" docs/a.md\"",
            "a space in front or behind in \" docs/a.md\"",
        ),
        ("\"docs/a.md \"", "a space in front or behind"),
        ("\"\\u00a0~/x\"", "a space in front or behind"),
        ("\"docs/a.md\\u00a0\"", "a space in front or behind"),
        ("\"/abs \"", "a space in front or behind"),
        ("|-\n  docs/a.md ", "a space in front or behind"),
        ("\" a`b.md\"", "backtick"),
        // A shell reads `$HOME` as a home folder, as it reads `~` (#2683).
        ("$HOME/x.md", "shell variable"),
        ("${HOME}/x.md", "shell variable"),
        ("\"$HOME\\\\x.md\"", "shell variable"),
        ("$PWD/x.md", "shell variable"),
        ("$/x.md", "shell variable"),
        ("$HOME/../x.md", "shell variable"),
        ("$HOME/", "shell variable"),
        // `cmd` on Windows reads `%NAME%` the same way (#2758). The second `%`
        // closes the name, so one part alone is a variable too.
        ("'%USERPROFILE%\\policy.md'", "shell variable"),
        ("'%USERPROFILE%/policy.md'", "shell variable"),
        ("'%HOMEDRIVE%%HOMEPATH%\\x.md'", "shell variable"),
        ("'%ProgramFiles(x86)%\\x.md'", "shell variable"),
        ("'%TEMP%x/policy.md'", "shell variable"),
        ("'%NAME%/../x.md'", "shell variable"),
        ("'%N%/x.md'", "shell variable"),
        ("'%USERPROFILE%'", "shell variable"),
        ("'%NAME%policy.md'", "shell variable"),
    ] {
        scratch.write(CONSUMER, format!("{DECLARATION}harness_policy: {value}\n"));
        let before = scratch.tree();
        for arguments in [
            &["init", "--harness"][..],
            &["init", "--harness", "--check"],
            &["init", "--harness", "--for", "codex"],
            &["init", "--git", "--harness"],
        ] {
            let ran = scratch.run(arguments);
            refused(
                &ran,
                &format!("`harness_policy: {value}` under {arguments:?}"),
            );
            let said = err(&ran);
            assert!(said.contains("`harness_policy`"), "{value}: {said}");
            assert!(said.contains(says), "{value}: {said}");
            assert!(said.contains("it takes one path"), "{value}: {said}");
            assert!(said.contains("Nothing was written"), "{value}: {said}");
            assert_eq!(scratch.tree(), before, "{value}: {arguments:?}");
        }
    }

    // A path is a path: a space, a quoted value, a name with two dots, a
    // name that a number and a colon open, and a quoted word that a plain
    // scalar would read as no value. The step reads the text of the value
    // and never the disk (HW-DR-0188), so `docs` passes where `docs` is a
    // folder. One part that `~` or `$` opens is a legal name of a file, and so
    // is a later part that either one opens. A `%` is a legal character of a
    // name where no `%NAME%` opens the value. A `./` in front is the root, and
    // a scheme with no `://` after it is a name. A scheme opens with a letter,
    // so `1://policy.md` is a path.
    std::fs::create_dir_all(scratch.0.join("docs")).expect("creates");
    assert!(scratch.0.join("docs").is_dir());
    for (value, path) in [
        ("docs", "docs"),
        ("~draft.md", "~draft.md"),
        ("$draft.md", "$draft.md"),
        ("$HOME", "$HOME"),
        ("docs/$HOME/x.md", "docs/$HOME/x.md"),
        ("./$HOME/x.md", "./$HOME/x.md"),
        ("'%draft.md'", "%draft.md"),
        ("'%a/policy.md'", "%a/policy.md"),
        ("100%/policy.md", "100%/policy.md"),
        ("a%b%/policy.md", "a%b%/policy.md"),
        ("'%%/policy.md'", "%%/policy.md"),
        ("'%a/b%/c.md'", "%a/b%/c.md"),
        ("docs/%NAME%/x.md", "docs/%NAME%/x.md"),
        ("./%NAME%/x.md", "./%NAME%/x.md"),
        ("./docs/agent-policy.md", "./docs/agent-policy.md"),
        ("docs/~/policy.md", "docs/~/policy.md"),
        ("https:policy.md", "https:policy.md"),
        ("1://policy.md", "1://policy.md"),
        ("docs/https://policy.md", "docs/https://policy.md"),
        ("POLICY.md", "POLICY.md"),
        ("\"docs/agent policy.md\"", "docs/agent policy.md"),
        ("docs/a..b/policy.md", "docs/a..b/policy.md"),
        ("docs/...", "docs/..."),
        ("1:policy.md", "1:policy.md"),
        ("\"null\"", "null"),
        ("docs/policy.md  # ours", "docs/policy.md"),
        ("  docs/policy.md  ", "docs/policy.md"),
    ] {
        scratch.write(CONSUMER, format!("{DECLARATION}harness_policy: {value}\n"));
        succeeded(&scratch.run(&["init", "--harness"]), value);
        for orient in ORIENT {
            let text = scratch.read(orient);
            assert_eq!(text.matches(&format!("`{path}`")).count(), 2, "{value}");
        }
        succeeded(&scratch.check(), value);
    }

    // The key is one key of the top level.
    scratch.write(CONSUMER, format!("{DECLARATION}  harness_policy: [a]\n"));
    succeeded(&scratch.run(&["init", "--harness"]), "a key under `corpus`");
    assert_eq!(
        scratch.read(ORIENT[0]),
        headwater_cli::harness::files()[0].bytes
    );
}

/// A hook entry prints `engine_source` with no engine and no YAML reader. The
/// step refuses each value that the entry cannot print, and each declaration
/// that the entry and the loader read in two ways, so the author of the line
/// learns of it from the engine. `hook_verb.rs` runs one table through the
/// entry and the step, and this one holds that nothing moves.
#[test]
fn a_source_value_that_a_hook_entry_cannot_print_is_refused_and_nothing_moves() {
    let scratch = Scratch::installed("source-refused");
    let long = "a".repeat(201);
    for (lines, says) in [
        ("engine_source:", "holds no value"),
        ("engine_source: \"\"", "holds no value"),
        ("engine_source: \"   \"", "holds no value"),
        ("engine_source: ' '", "holds no value"),
        ("engine_source: ~", "holds no value"),
        ("engine_source: null", "holds no value"),
        ("engine_source: # nothing", "holds no value"),
        ("engine_source: [https://x.example/hw]", "holds a sequence"),
        (
            "engine_source: {at: https://x.example/hw}",
            "holds a mapping",
        ),
        ("engine_source: say \"hello\"", "holds '\"'"),
        ("engine_source: 'C:\\tools'", "holds '\\\\'"),
        ("engine_source: \"a `b`\"", "holds '`'"),
        ("engine_source: \"caf\u{e9}\"", "holds '\u{e9}'"),
        ("engine_source: a\tb", "holds '\\t'"),
        (long.as_str(), "holds 201 characters"),
        ("engine_source: |\n  https://x.example/hw", "opens with '|'"),
        ("engine_source: -platform", "opens with '-'"),
        ("engine_source:\n  https://x.example/hw", "holds no value"),
        (
            "engine_source: the wiki\n  page Install",
            "an indented line after it",
        ),
        (
            "engine_source: \"the wiki\n  page Install\"",
            "a quote that its line does not close",
        ),
        (
            "\"engine_source\": https://x.example/hw",
            "is not on a line that opens with the key",
        ),
    ] {
        let lines = match lines.strip_prefix('a') {
            Some(_) if lines == long => format!("engine_source: {long}"),
            _ => lines.to_string(),
        };
        scratch.write(CONSUMER, format!("{DECLARATION}{lines}\n"));
        let before = scratch.tree();
        for arguments in [
            &["init", "--harness"][..],
            &["init", "--harness", "--check"],
            &["init", "--harness", "--for", "codex"],
            &["init", "--git", "--harness"],
        ] {
            let ran = scratch.run(arguments);
            refused(&ran, &format!("`{lines}` under {arguments:?}"));
            let said = err(&ran);
            assert!(said.contains("`engine_source`"), "{lines}: {said}");
            assert!(said.contains(says), "{lines}: {said}");
            assert!(
                said.contains("it takes one line of text"),
                "{lines}: {said}"
            );
            assert!(said.contains("at most 200 characters"), "{lines}: {said}");
            assert!(said.contains("Nothing was written"), "{lines}: {said}");
            assert_eq!(scratch.tree(), before, "{lines}: {arguments:?}");
        }
    }

    // One line of text is one line of text, and it changes no file of the set.
    let at_most = "a".repeat(200);
    for lines in [
        "engine_source: https://x.example/hw#install",
        "engine_source: \"ask platform (#eng-tools), or https://x.example/y?a=1&b=2\"",
        "engine_source: 'git@host.example:org/headwater'  # ours",
        "engine_source: 42",
        "engine_source: \"null\"",
        at_most.as_str(),
        // The key is one key of the top level.
        "  engine_source: [a]",
        "x-acme:\n  engine_source: [a]",
    ] {
        let lines = if lines == at_most {
            format!("engine_source: {at_most}")
        } else {
            lines.to_string()
        };
        scratch.write(CONSUMER, format!("{DECLARATION}{lines}\n"));
        let before = scratch.tree();
        succeeded(&scratch.check(), &lines);
        succeeded(&scratch.run(&["init", "--harness"]), &lines);
        assert_eq!(scratch.tree(), before, "{lines}");
    }
}

/// The key selects nothing of the taxonomy, so no resolve is owed after it.
#[test]
fn the_source_line_leaves_the_lock_current() {
    let root = common::Root::new("harness-source-lock");
    let path = root.at.join(CONSUMER);
    let text = std::fs::read_to_string(&path).expect("reads");
    let text = format!("{text}engine_source: https://x.example/hw\n");
    std::fs::write(&path, &text).expect("writes");
    let stale = || {
        let ran = root.run(&["check", "--strict", "--format", "json"]);
        let report = headwater_yaml::load(&ran.out).expect("the report is JSON");
        let findings = report
            .value
            .as_map()
            .and_then(|map| map.get("findings"))
            .and_then(|node| node.value.as_seq())
            .expect("the report lists findings");
        findings
            .iter()
            .filter_map(|finding| finding.value.as_map()?.get("rule")?.value.as_scalar())
            .any(|rule| rule.text == "taxonomy.lock.stale")
    };
    assert!(!stale(), "the line made the lock stale");
    let ran = root.run(&["init", "--harness"]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    assert!(!stale(), "the step made the lock stale");
    let edited = text.replacen(", requirement-verification]", "]", 1);
    assert_ne!(edited, text, "the declaration selects the bundle");
    std::fs::write(&path, edited).expect("writes");
    assert!(stale(), "an edit of the bundles makes one finding");
}

/// A refused value in a repository with no harness set yet writes no file at
/// all, so no orient skill holds a path from it (#2661).
#[test]
fn a_refused_policy_value_writes_no_orient_skill_into_a_repository_with_no_set() {
    for value in [
        "\"   \"",
        "~/policy.md",
        "https://example.com/policy.md",
        "docs/",
        ".",
    ] {
        let scratch = Scratch::declaring("policy-no-set", &format!("harness_policy: {value}\n"));
        let before = scratch.tree();
        refused(&scratch.run(&["init", "--harness"]), value);
        assert_eq!(scratch.tree(), before, "{value}");
        assert_eq!(scratch.harness_files(), BTreeSet::new(), "{value}");
        for path in ORIENT {
            assert!(!scratch.0.join(path).exists(), "{value}: {path}");
        }
    }
}

/// A copy that the step wrote for another value of the key, or for none, is
/// the step's own. The check says what it lacks, and the step writes over it.
#[test]
fn a_changed_or_removed_policy_key_is_written_over_and_is_no_foreign_file() {
    let scratch = Scratch::installed("policy-moves");
    let default = scratch.tree();
    let holds = |path: &str| {
        ORIENT
            .iter()
            .all(|orient| scratch.read(orient).matches(&format!("`{path}`")).count() == 2)
    };
    let stale = |declaration: String, says: &str| {
        scratch.write(CONSUMER, declaration);
        let checked = scratch.check();
        refused(&checked, says);
        let said = err(&checked);
        for orient in ORIENT {
            assert!(said.contains(&format!("{orient} {says}")), "{said}");
        }
        assert_eq!(
            said.matches("SKILL.md").count(),
            2,
            "two copies and no other: {said}"
        );
        let ran = scratch.run(&["init", "--harness"]);
        succeeded(&ran, says);
        succeeded(&scratch.check(), "the check after the step");
        out(&ran)
    };

    let wrote = stale(
        format!("{DECLARATION}harness_policy: {POLICY}\n"),
        "lacks the reference to the policy file",
    );
    assert!(
        wrote.contains("with the reference to the policy file"),
        "{wrote}"
    );
    assert!(holds(POLICY));

    let wrote = stale(
        format!("{DECLARATION}harness_policy: POLICY.md\n"),
        "holds an earlier release, or the reference to another policy file",
    );
    assert!(wrote.contains("names another policy file"), "{wrote}");
    assert!(holds("POLICY.md") && !scratch.read(ORIENT[0]).contains(POLICY));

    let wrote = stale(
        DECLARATION.to_string(),
        "holds a reference to a policy file, and the declaration names none",
    );
    assert!(
        wrote.contains("without the reference to a policy file"),
        "{wrote}"
    );
    assert_eq!(
        scratch.tree(),
        default,
        "the bytes of a repository with no key"
    );
}

/// `--for` adds its line to a declaration that names a policy file, keeps
/// every other byte, and writes the reference into the one orient copy.
#[test]
fn the_flag_keeps_the_policy_line_and_the_selected_copy_names_the_file() {
    let lines = format!("harness_policy: {POLICY}\n");
    let scratch = Scratch::declaring("policy-for", &lines);
    succeeded(
        &scratch.run(&["init", "--harness", "--for", "codex"]),
        "the selection",
    );
    assert_eq!(
        scratch.read(CONSUMER),
        format!("{DECLARATION}{lines}harness: codex\n")
    );
    assert_eq!(scratch.harness_files(), set_of("codex"));
    assert_eq!(scratch.read(ORIENT[1]).matches(POLICY).count(), 2);
    succeeded(&scratch.check(), "the check reads both lines back");

    // The order of the two lines is the adopter's.
    scratch.write(
        CONSUMER,
        format!("harness: claude-code\n{lines}{DECLARATION}"),
    );
    succeeded(&scratch.run(&["init", "--harness"]), "the other tool");
    assert_eq!(scratch.harness_files(), set_of("claude-code"));
    assert_eq!(scratch.read(ORIENT[0]).matches(POLICY).count(), 2);
}

/// The plugin is one text for every repository, so it holds no reference.
#[test]
fn the_plugin_holds_no_reference_to_the_policy_file() {
    let scratch = Scratch::declaring("policy-plugin", &format!("harness_policy: {POLICY}\n"));
    let plugin = scratch.0.join("plugin");
    let plugin = plugin.to_str().expect("a path of this test");
    let ran = scratch.run(&["init", "--harness", "--plugin", plugin]);
    succeeded(&ran, "the plugin");
    let written: Vec<(String, Vec<u8>)> = scratch
        .tree()
        .into_iter()
        .filter(|(path, _)| path != CONSUMER)
        .collect();
    let orient = written
        .iter()
        .find(|(path, _)| path.contains("headwater-orient"))
        .expect("the plugin holds the orient skill");
    assert!(String::from_utf8_lossy(&orient.1).contains(headwater_cli::harness::SET[0].text));
    for (path, bytes) in &written {
        assert!(
            !headwater_cli::harness::names_a_policy(bytes),
            "{path} names a policy file"
        );
        assert!(!String::from_utf8_lossy(bytes).contains(POLICY), "{path}");
    }
}

/// The key selects nothing of the taxonomy, so no resolve is owed after it.
#[test]
fn the_policy_line_leaves_the_lock_current() {
    let root = common::Root::new("harness-policy-lock");
    let path = root.at.join(CONSUMER);
    let text = std::fs::read_to_string(&path).expect("reads");
    let text = format!("{text}harness_policy: {POLICY}\n");
    std::fs::write(&path, &text).expect("writes");
    let stale = || {
        let ran = root.run(&["check", "--strict", "--format", "json"]);
        let report = headwater_yaml::load(&ran.out).expect("the report is JSON");
        let findings = report
            .value
            .as_map()
            .and_then(|map| map.get("findings"))
            .and_then(|node| node.value.as_seq())
            .expect("the report lists findings");
        findings
            .iter()
            .filter_map(|finding| finding.value.as_map()?.get("rule")?.value.as_scalar())
            .any(|rule| rule.text == "taxonomy.lock.stale")
    };
    assert!(!stale(), "the line made the lock stale");
    let ran = root.run(&["init", "--harness"]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    assert!(!stale(), "the step made the lock stale");
    let edited = text.replacen(", requirement-verification]", "]", 1);
    assert_ne!(edited, text, "the declaration selects the bundle");
    std::fs::write(&path, edited).expect("writes");
    assert!(stale(), "an edit of the bundles makes one finding");
}

/// The words about the policy file are for the orient copies alone. A copy of
/// another skill that an earlier release wrote is an earlier release, with
/// the key or without it.
#[test]
fn a_copy_of_another_skill_from_an_earlier_release_is_not_said_to_lack_the_reference() {
    let scratch = Scratch::declaring("policy-other", &format!("harness_policy: {POLICY}\n"));
    succeeded(&scratch.run(&["init", "--harness"]), "the install");
    let other = ".claude/skills/headwater-sweep/SKILL.md";
    let older = headwater_cli::harness::installed("# The sweep of an earlier release\n");
    for path in [other, ORIENT[1]] {
        scratch.write(path, &older);
    }
    let checked = scratch.check();
    refused(&checked, "two copies of an earlier release");
    let said = err(&checked);
    assert!(
        said.contains(&format!("{other} holds an earlier release")),
        "{said}"
    );
    assert!(
        said.contains(&format!(
            "{} lacks the reference to the policy file",
            ORIENT[1]
        )),
        "{said}"
    );
    assert_eq!(said.matches("lacks the reference").count(), 1, "{said}");
    let ran = scratch.run(&["init", "--harness"]);
    succeeded(&ran, "the step writes over both");
    assert!(
        out(&ran).contains(&format!(
            "wrote {other} over the copy an earlier release wrote"
        )),
        "{}",
        out(&ran)
    );
    succeeded(&scratch.check(), "the check after the step");
}

/// What the check says last of a repository that enables the plugin.
const PLUGIN_ENABLED: &str =
    "the repository enables the plugin `headwater` in .claude/settings.json. This check cannot see \
     an installed plugin: `headwater init --harness --check --plugin <dir>` checks the folder that \
     you keep";

/// The line for the files that are not there, `absent` of `total`.
fn not_judged(absent: usize, total: usize, of: &str) -> String {
    format!(
        "{absent} of the {total} files of the harness set{of} are absent or hold no entry of the \
         step, and this check does not judge them: a repository that enables the plugin needs none \
         of them\n{PLUGIN_ENABLED}\n"
    )
}

/// The same text where `files` enables the plugin, and not the settings file of
/// Claude Code alone.
fn enabled_in(files: &str, said: &str) -> String {
    said.replace(
        &format!("in {CLAUDE_HOOKS}. This check"),
        &format!("in {files}. This check"),
    )
}

/// The line after it where the settings file of the Copilot CLI alone enables
/// the plugin, in a repository that Claude Code can also use.
const NOT_FOR_CLAUDE: &str =
    "Claude Code does not read .github/copilot/settings.json: to enable the plugin there too, add \
     the same member to .claude/settings.json\n";

/// A text that enables the plugin.
const ENABLES: &str = "{\"enabledPlugins\": {\"headwater@acme\": true}}\n";

/// What the check says last on standard error where a committed copy is wrong.
const ONE_OR_THE_OTHER: &str =
    "headwater: a repository uses the committed files or the plugin. To keep the plugin, delete by \
     hand each committed copy, and each hook entry and server of the step";

fn enabled(scratch: &Scratch, value: &str) {
    scratch.write(
        CLAUDE_HOOKS,
        format!("{{\"enabledPlugins\": {{{value}}}}}\n"),
    );
}

/// The two streams of a check, with each line as it was printed.
fn streams(output: &Output) -> (String, String) {
    let error = String::from_utf8_lossy(&output.stderr).into_owned();
    (out(output), error)
}

/// A repository that enables the plugin commits no file of the set, and that
/// is no defect (#2987). The check says what it does not judge.
#[test]
fn a_check_of_a_repository_that_enables_the_plugin_calls_no_file_absent() {
    let scratch = Scratch::bound("enabled");
    for key in ["headwater@acme", "headwater"] {
        for (tool, total) in [
            (None, 11),
            (Some("claude-code"), 7),
            (Some("copilot-cli"), 7),
        ] {
            if let Some(tool) = tool {
                scratch.select(tool);
            } else {
                scratch.write(CONSUMER, DECLARATION);
            }
            let of = tool.map_or(String::new(), |tool| format!(" of `{tool}`"));
            enabled(&scratch, &format!("\"x@y\": false, \"{key}\": true"));
            let before = scratch.tree();
            let checked = scratch.check();
            succeeded(&checked, key);
            assert_eq!(
                streams(&checked),
                (not_judged(total, total, &of), String::new()),
                "{key} {tool:?}"
            );
            assert_eq!(scratch.tree(), before);
        }
    }
}

/// The texts of a settings file that read as JSON and enable no such plugin.
const ENABLES_NOTHING: [&str; 15] = [
    "{\"enabledPlugins\": {\"headwater@acme\": false}}",
    "{\"enabledPlugins\": {\"headwater@acme\": [\"1.0.0\"]}}",
    "{\"enabledPlugins\": {\"headwater@acme\": \"true\"}}",
    "{\"enabledPlugins\": {\"headwater@acme\": null}}",
    "{\"enabledPlugins\": {\"headwater-x@m\": true}}",
    "{\"enabledPlugins\": {\"headwaterx\": true}}",
    "{\"enabledPlugins\": {\"x@headwater\": true}}",
    "{\"enabledPlugins\": {\"Headwater@m\": true}}",
    "{\"enabledPlugins\": [\"headwater@acme\"]}",
    "{\"enabledPlugins\": true}",
    "{\"headwater@acme\": true}",
    "{\"plugins\": {\"headwater@acme\": true}}",
    "{\"enabledPlugins\": {\"x-headwater@acme\": true}}",
    "{\"enabledPlugins\": {\"myheadwater@acme\": true}}",
    "{\"x\": {\"enabledPlugins\": {\"headwater@acme\": true}}}",
];

/// No other value enables the plugin, and the check then gives the output of a
/// repository with no such member.
#[test]
fn a_check_of_a_repository_that_enables_no_such_plugin_says_what_it_said() {
    let scratch = Scratch::bound("not-enabled");
    scratch.write(CLAUDE_HOOKS, "{}\n");
    let today = streams(&scratch.check());
    assert_eq!(today.0, "");
    let mut lines: Vec<&str> = today.1.lines().collect();
    assert_eq!(
        lines.pop(),
        Some("headwater: `headwater init --harness` writes the set")
    );
    assert_eq!(lines.len(), 11);
    let lacks = format!("headwater: {CLAUDE_HOOKS} lacks an entry of this release");
    assert!(lines.contains(&lacks.as_str()), "{lines:?}");
    let absent = lines.iter().filter(|line| line.ends_with(" is absent"));
    assert_eq!(absent.count(), 10);
    for text in ENABLES_NOTHING {
        scratch.write(CLAUDE_HOOKS, text);
        let checked = scratch.check();
        refused(&checked, text);
        assert_eq!(streams(&checked), today, "{text}");
    }
    // The settings of one person enable it for that person alone.
    scratch.write(CLAUDE_HOOKS, "{}\n");
    scratch.write(
        ".claude/settings.local.json",
        "{\"enabledPlugins\": {\"headwater@acme\": true}}",
    );
    assert_eq!(streams(&scratch.check()), today);
}

/// Codex reads no plugin, so its files are absent there.
#[test]
fn a_check_under_codex_names_each_absent_file_beside_the_plugin() {
    let scratch = Scratch::bound("enabled-codex");
    scratch.select("codex");
    let today = scratch.check();
    refused(&today, "no file");
    enabled(&scratch, "\"headwater@acme\": true");
    let checked = scratch.check();
    refused(&checked, "no file, beside the plugin");
    assert_eq!(streams(&checked), streams(&today));
    assert!(err(&checked).contains("is absent"));
}

/// A copy that is there is judged beside the plugin as it is with none. No
/// line advises the run that would write the rest of the set.
#[test]
fn a_check_beside_the_plugin_judges_each_copy_that_is_there() {
    const SWEEP: &str = ".claude/skills/headwater-sweep/SKILL.md";
    const MCP: &str = ".mcp.json";
    let scratch = Scratch::installed("enabled-copies");
    let settings = scratch.read(CLAUDE_HOOKS);
    let enables = "\"enabledPlugins\": {\"headwater@acme\": true}";
    let both = settings.replacen('{', &format!("{{{enables},"), 1);
    scratch.write(CLAUDE_HOOKS, &both);

    // The full set.
    let checked = scratch.check();
    succeeded(&checked, "the full set");
    assert_eq!(
        streams(&checked),
        (
            format!(
                "the 11 files of the harness set hold the bytes of this release\n{PLUGIN_ENABLED}\n"
            ),
            String::new()
        )
    );

    // A part of it, and each copy is right.
    let skill = scratch.read(SWEEP);
    for path in every_path() {
        if ![SWEEP, CLAUDE_HOOKS, MCP].contains(&path.as_str()) {
            std::fs::remove_file(scratch.0.join(path)).expect("removes");
        }
    }
    let part = (not_judged(8, 11, ""), String::new());
    let checked = scratch.check();
    succeeded(&checked, "a part of the set");
    assert_eq!(streams(&checked), part);

    // One copy that is wrong, and each way to be it.
    let of_0_18 = include_str!("../fixtures/hooks-0.18.0/settings.json").replacen(
        '{',
        &format!("{{{enables},"),
        1,
    );
    let one_entry_less = both.replacen("Stop", "Stopped", 1);
    for (path, wrong, said) in [
        (
            SWEEP,
            skill.replacen("headwater", "edited", 1),
            format!("{SWEEP} differs from this release, and the step did not write it"),
        ),
        (
            SWEEP,
            headwater_cli::harness::installed("# An earlier release\n"),
            format!("{SWEEP} holds an earlier release"),
        ),
        (
            CLAUDE_HOOKS,
            of_0_18,
            format!("{CLAUDE_HOOKS} holds a hook entry of an earlier release"),
        ),
        (
            CLAUDE_HOOKS,
            one_entry_less,
            format!("{CLAUDE_HOOKS} lacks an entry of this release"),
        ),
        (
            MCP,
            "{\"mcpServers\": {\"headwater\": {\"command\": \"other\"}}}".to_string(),
            format!("{MCP} cannot take the entries of this release, because its `headwater`"),
        ),
        (
            MCP,
            "{not JSON".to_string(),
            format!("{MCP} cannot take the entries of this release, because the step cannot"),
        ),
    ] {
        let was = scratch.read(path);
        scratch.write(path, wrong);
        let before = scratch.tree();
        let checked = scratch.check();
        refused(&checked, &said);
        let (stdout, stderr) = streams(&checked);
        assert_eq!(stdout, part.0, "{said}");
        let lines: Vec<&str> = stderr.lines().collect();
        assert_eq!(lines.len(), 2, "{stderr}");
        assert!(
            lines[0].starts_with(&format!("headwater: {said}")),
            "{stderr}"
        );
        assert_eq!(lines[1], ONE_OR_THE_OTHER);
        assert_eq!(scratch.tree(), before);
        scratch.write(path, was);
    }

    // A hook script of an earlier release, unedited and edited.
    const SCRIPT: &str = ".claude/hooks/intent.sh";
    let of_0_16 = include_str!("../fixtures/hooks-0.16.1/intent.sh");
    scratch.write(SCRIPT, of_0_16);
    let checked = scratch.check();
    refused(&checked, "a script of an earlier release");
    assert_eq!(
        streams(&checked),
        (
            part.0.clone(),
            format!(
                "headwater: {SCRIPT} is a hook script of an earlier release\n{ONE_OR_THE_OTHER}\n"
            )
        )
    );
    scratch.write(SCRIPT, of_0_16.replacen("intent", "edited", 1));
    let checked = scratch.check();
    refused(&checked, "an edited script of an earlier release");
    let (stdout, stderr) = streams(&checked);
    assert_eq!(stdout, part.0);
    assert!(stderr.contains("that somebody edited"), "{stderr}");
    assert!(
        stderr.ends_with(&format!("{ONE_OR_THE_OTHER}\n")),
        "{stderr}"
    );
    std::fs::remove_file(scratch.0.join(SCRIPT)).expect("removes");

    // A JSON file with nothing of the step is no copy, also where the step
    // could not add to it.
    scratch.write(MCP, "{\"mcpServers\": {\"theirs\": {}}}");
    enabled(&scratch, "\"headwater@acme\": true");
    std::fs::remove_file(scratch.0.join(SWEEP)).expect("removes");
    let checked = scratch.check();
    succeeded(&checked, "two files of the adopter");
    assert_eq!(streams(&checked), (not_judged(11, 11, ""), String::new()));
    scratch.write(
        CLAUDE_HOOKS,
        format!("{{{enables}, \"hooks\": [\"theirs\"]}}"),
    );
    let checked = scratch.check();
    succeeded(&checked, "a `hooks` member of another form");
    assert_eq!(streams(&checked), (not_judged(11, 11, ""), String::new()));
}

/// A copy that the selection leaves out is named, and no line sends the person
/// to a run that would also write the set.
#[test]
fn a_check_beside_the_plugin_names_a_left_out_copy_and_advises_no_write() {
    let scratch = Scratch::installed("enabled-left-out");
    for path in set_of("copilot-cli") {
        // The install with no selection did not write each of them.
        let _ = std::fs::remove_file(scratch.0.join(path));
    }
    let settings = scratch.read(CLAUDE_HOOKS);
    let enables = "{\"enabledPlugins\": {\"headwater@acme\": true},";
    scratch.write(CLAUDE_HOOKS, settings.replacen('{', enables, 1));
    scratch.select("copilot-cli");
    let checked = scratch.check();
    succeeded(&checked, "a left-out copy");
    let (stdout, stderr) = streams(&checked);
    assert_eq!(stderr, "");
    let by_hand = "and a repository that enables the plugin does not need it: delete it by hand";
    for line in [
        format!("{CLAUDE_AGENT} is there, {by_hand}\n"),
        format!("{CLAUDE_HOOKS} holds the 7 hook entries of the step, and a repository that enables the plugin does not need them: delete them by hand\n"),
    ] {
        assert!(stdout.contains(&line), "{line}{stdout}");
    }
    assert!(
        stdout.ends_with(&not_judged(7, 7, " of `copilot-cli`")),
        "{stdout}"
    );
    assert!(!stdout.contains("`headwater init --harness`"), "{stdout}");

    // One entry, and a copy that somebody edited, which the step keeps.
    let one = commands(&settings).swap_remove(0);
    let group = format!("{{\"hooks\": [{{\"type\": \"command\", \"command\": {one}}}]}}");
    scratch.write(
        CLAUDE_HOOKS,
        format!("{enables} \"hooks\": {{\"SessionStart\": [{group}]}}}}"),
    );
    scratch.write(CLAUDE_AGENT, "# Ours\n");
    let checked = scratch.check();
    succeeded(&checked, "an edited left-out copy");
    let (stdout, _) = streams(&checked);
    for line in [
        format!("{CLAUDE_HOOKS} holds the hook entry of the step, {by_hand}\n"),
        format!("kept {CLAUDE_AGENT}, which the selection leaves out: "),
    ] {
        assert!(stdout.contains(&line), "{line}{stdout}");
    }
}

/// The Copilot CLI reads a settings file of its own, and a member there enables
/// the plugin as the same member does for Claude Code (#3005). Claude Code does
/// not read that file, and the check says so where the repository can use it.
#[test]
fn a_check_reads_the_settings_file_of_the_copilot_cli_as_it_reads_that_of_claude_code() {
    let scratch = Scratch::bound("copilot-enabled");
    for key in ["headwater@acme", "headwater"] {
        scratch.write(
            COPILOT_SETTINGS,
            format!("{{\"enabledPlugins\": {{\"{key}\": true}}}}"),
        );
        for (tool, total, last) in [
            (None, 11, NOT_FOR_CLAUDE),
            (Some("claude-code"), 7, NOT_FOR_CLAUDE),
            (Some("copilot-cli"), 7, ""),
        ] {
            if let Some(tool) = tool {
                scratch.select(tool);
            } else {
                scratch.write(CONSUMER, DECLARATION);
            }
            let of = tool.map_or(String::new(), |tool| format!(" of `{tool}`"));
            let before = scratch.tree();
            let checked = scratch.check();
            succeeded(&checked, key);
            let said = enabled_in(COPILOT_SETTINGS, &not_judged(total, total, &of));
            assert_eq!(
                streams(&checked),
                (format!("{said}{last}"), String::new()),
                "{key} {tool:?}"
            );
            assert_eq!(scratch.tree(), before);
        }
    }
}

/// Where both files enable the plugin, the check names both.
#[test]
fn a_check_names_both_settings_files_where_both_enable_the_plugin() {
    let scratch = Scratch::bound("both-enabled");
    scratch.write(CLAUDE_HOOKS, ENABLES);
    scratch.write(COPILOT_SETTINGS, ENABLES);
    let checked = scratch.check();
    succeeded(&checked, "both files");
    let both = format!("{CLAUDE_HOOKS} and {COPILOT_SETTINGS}");
    assert_eq!(
        streams(&checked),
        (enabled_in(&both, &not_judged(11, 11, "")), String::new())
    );
}

/// A `false`, a text that is no JSON, and a path that cannot be read do not
/// hide the `true` of the other file, and the check names the `true` alone.
#[test]
fn one_settings_file_does_not_hide_the_plugin_that_the_other_enables() {
    const OFF: &str = "{\"enabledPlugins\": {\"headwater@acme\": false}}";
    const NOT_JSON: &str = "{not JSON";

    let scratch = Scratch::bound("claude-enables");
    scratch.write(CLAUDE_HOOKS, ENABLES);
    let claude = (not_judged(11, 11, ""), String::new());
    for text in [OFF, NOT_JSON] {
        scratch.write(COPILOT_SETTINGS, text);
        let checked = scratch.check();
        succeeded(&checked, text);
        assert_eq!(streams(&checked), claude, "{text}");
    }
    std::fs::remove_file(scratch.0.join(COPILOT_SETTINGS)).expect("removes");
    std::fs::create_dir(scratch.0.join(COPILOT_SETTINGS)).expect("makes a directory");
    let checked = scratch.check();
    succeeded(&checked, "a directory");
    assert_eq!(streams(&checked), claude, "a directory");

    let scratch = Scratch::bound("copilot-enables");
    scratch.write(COPILOT_SETTINGS, ENABLES);
    let copilot = |total, of: &str| enabled_in(COPILOT_SETTINGS, &not_judged(total, total, of));
    scratch.write(CLAUDE_HOOKS, OFF);
    let checked = scratch.check();
    succeeded(&checked, "`false` for Claude Code");
    let said = format!("{}{NOT_FOR_CLAUDE}", copilot(11, ""));
    assert_eq!(streams(&checked), (said, String::new()));

    // The settings file of Claude Code is also a file of the set, so the check
    // judges one that does not read, and it calls no other file absent.
    scratch.write(CLAUDE_HOOKS, NOT_JSON);
    let checked = scratch.check();
    refused(&checked, "no JSON for Claude Code");
    let (stdout, stderr) = streams(&checked);
    let said = enabled_in(COPILOT_SETTINGS, &not_judged(10, 11, ""));
    assert_eq!(stdout, format!("{said}{NOT_FOR_CLAUDE}"));
    let lines: Vec<&str> = stderr.lines().collect();
    assert_eq!(lines.len(), 2, "{stderr}");
    let cannot = format!("headwater: {CLAUDE_HOOKS} cannot take the entries of this release");
    assert!(lines[0].starts_with(&cannot), "{stderr}");
    assert_eq!(lines[1], ONE_OR_THE_OTHER);

    // A path of the set that the step cannot open stops each check.
    std::fs::remove_file(scratch.0.join(CLAUDE_HOOKS)).expect("removes");
    std::fs::create_dir(scratch.0.join(CLAUDE_HOOKS)).expect("makes a directory");
    let checked = scratch.check();
    refused(&checked, "a directory for Claude Code");
    let (stdout, stderr) = streams(&checked);
    assert_eq!(stdout, "");
    let cannot = format!("headwater: cannot read {CLAUDE_HOOKS}: ");
    assert!(stderr.starts_with(&cannot), "{stderr}");
}

/// A settings file of the Copilot CLI that enables no such plugin changes no
/// byte of the output, and neither does the file of one person.
#[test]
fn a_copilot_settings_file_that_enables_no_such_plugin_changes_no_output() {
    let scratch = Scratch::bound("copilot-not-enabled");
    let today = scratch.check();
    refused(&today, "no file");
    let today = streams(&today);
    assert!(today.1.contains("is absent"), "{}", today.1);
    for text in ENABLES_NOTHING.into_iter().chain(["{not JSON", ""]) {
        scratch.write(COPILOT_SETTINGS, text);
        let checked = scratch.check();
        refused(&checked, text);
        assert_eq!(streams(&checked), today, "{text}");
    }
    std::fs::remove_file(scratch.0.join(COPILOT_SETTINGS)).expect("removes");
    scratch.write(".github/copilot/settings.local.json", ENABLES);
    let checked = scratch.check();
    refused(&checked, "the settings of one person");
    assert_eq!(streams(&checked), today);
}

/// Codex reads no plugin, whichever file enables it.
#[test]
fn a_check_under_codex_does_not_ask_the_copilot_settings_file() {
    let scratch = Scratch::bound("copilot-enabled-codex");
    scratch.select("codex");
    let today = scratch.check();
    refused(&today, "no file");
    scratch.write(COPILOT_SETTINGS, ENABLES);
    let checked = scratch.check();
    refused(&checked, "no file, beside the plugin");
    assert_eq!(streams(&checked), streams(&today));
    assert!(err(&checked).contains("is absent"));
}

/// The step writes the set beside either file, as it does with none, and it
/// does not touch the settings file of the Copilot CLI.
#[test]
fn the_step_writes_the_set_beside_each_settings_file_that_enables_the_plugin() {
    for both in [false, true] {
        let scratch = Scratch::bound("copilot-write");
        let plain = Scratch::bound("copilot-write-plain");
        scratch.write(COPILOT_SETTINGS, ENABLES);
        if both {
            scratch.write(CLAUDE_HOOKS, ENABLES);
            plain.write(CLAUDE_HOOKS, ENABLES);
        }
        let wrote = scratch.run(&["init", "--harness"]);
        succeeded(&wrote, "the step");
        let as_plain = plain.run(&["init", "--harness"]);
        succeeded(&as_plain, "the step with no Copilot file");
        assert_eq!(streams(&wrote), streams(&as_plain), "{both}");
        assert_eq!(scratch.read(COPILOT_SETTINGS), ENABLES);
        for path in every_path() {
            assert_eq!(scratch.read(&path), plain.read(&path), "{path}");
        }
        let checked = scratch.check();
        succeeded(&checked, "the check after the step");
        let full = "the 11 files of the harness set hold the bytes of this release";
        let (files, last) = if both {
            (format!("{CLAUDE_HOOKS} and {COPILOT_SETTINGS}"), "")
        } else {
            (COPILOT_SETTINGS.to_string(), NOT_FOR_CLAUDE)
        };
        let said = enabled_in(&files, PLUGIN_ENABLED);
        assert_eq!(
            streams(&checked),
            (format!("{full}\n{said}\n{last}"), String::new())
        );
    }
}

/// A wrong copy fails beside the Copilot settings file too.
#[test]
fn a_check_beside_the_copilot_settings_file_judges_a_copy_that_is_there() {
    const SWEEP: &str = ".claude/skills/headwater-sweep/SKILL.md";
    let scratch = Scratch::bound("copilot-enabled-copy");
    scratch.write(COPILOT_SETTINGS, ENABLES);
    scratch.write(SWEEP, "# Ours\n");
    let checked = scratch.check();
    refused(&checked, "one wrong copy");
    let said = enabled_in(COPILOT_SETTINGS, &not_judged(10, 11, ""));
    assert_eq!(
        streams(&checked),
        (
            format!("{said}{NOT_FOR_CLAUDE}"),
            format!(
                "headwater: {SWEEP} differs from this release, and the step did not write it\n\
                 {ONE_OR_THE_OTHER}\n"
            )
        )
    );
}
