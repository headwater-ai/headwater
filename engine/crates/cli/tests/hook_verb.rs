// SPDX-License-Identifier: Apache-2.0
//! `headwater hook <moment>` against the six scripts it replaces (#1648).
//!
//! # What it holds
//!
//! `fixtures/hooks-0.16.1/` is what `headwater init --harness` of release
//! 0.16.1 wrote: the six scripts and `.claude/settings.json`, byte for byte.
//! The decisive case runs the command string of each old entry over the old
//! scripts, and the command string of each new entry over the verb, in two
//! repositories that differ in nothing else. The two runs give one standard
//! output, one standard error, one exit status and one record of the paths the
//! session wrote. So the change of form is no change of behavior.
//!
//! `docs/interfaces/headwater-hook.md` is the contract, and the case over its
//! table of outputs reads that page.

use std::path::{Path, PathBuf};
use std::process::Output;

#[path = "common/hooked.rs"]
mod hooked;
use hooked::*;

/// The five moments, in the order the contract lists them.
const MOMENTS: [&str; 5] = ["intent", "read", "write", "touch", "review"];

/// The six files of release 0.16.1 under `.claude/hooks/`.
const SCRIPTS: [&str; 6] = ["intent", "read", "write", "review", "lib", "touch"];

fn frozen(file: &str) -> String {
    let at = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures/hooks-0.16.1")
        .join(file);
    std::fs::read_to_string(&at).unwrap_or_else(|error| panic!("{}: {error}", at.display()))
}

/// An adopter that holds the hooks of 0.16.1 and none of this release.
fn an_old_adopter(label: &str) -> Scratch {
    let scratch = an_adopter(label);
    let root = &scratch.0;
    let hooks = root.join(".claude/hooks");
    std::fs::create_dir_all(&hooks).expect("made");
    for script in SCRIPTS {
        let file = format!("{script}.sh");
        std::fs::write(hooks.join(&file), frozen(&file)).expect("writes");
    }
    std::fs::write(root.join(".claude/settings.json"), frozen("settings.json")).expect("writes");
    scratch
}

/// The settings that `init --harness` of this release wrote, whose every hook
/// entry calls the verb and no script.
fn new_settings(root: &Path) -> String {
    let settings = std::fs::read_to_string(root.join(".claude/settings.json")).expect("reads");
    for moment in MOMENTS {
        let command = command_of(&settings, moment);
        assert!(
            command.contains(&format!("hook {moment}")) && !command.contains(&format!("{moment}.sh")),
            "the entry of `{moment}` calls the verb and no script: {command}"
        );
    }
    settings
}

/// What one run shows: both streams with the root of the repository written as
/// `ROOT`, the exit status, and the record of the paths the session wrote.
#[derive(Debug, PartialEq, Eq)]
struct Seen {
    out: String,
    err: String,
    code: Option<i32>,
    touched: Option<String>,
}

fn seen(root: &Path, session: &str, output: &Output) -> Seen {
    let plain = |bytes: &[u8]| {
        let raw = root.display().to_string();
        text(bytes)
            .replace(&raw.replace('\\', "\\\\"), "ROOT")
            .replace(&raw, "ROOT")
            .replace(&shell(root), "ROOT")
    };
    Seen {
        out: plain(&output.stdout),
        err: plain(&output.stderr),
        code: output.status.code(),
        touched: std::fs::read_to_string(
            root.join(".git/headwater-session").join(session).join("touched"),
        )
        .ok(),
    }
}

fn prompt(root: &Path, session: &str, words: &str) -> String {
    format!(
        "{{\"session_id\":{},\"hook_event_name\":\"UserPromptSubmit\",\"cwd\":{},\"prompt\":{}}}",
        quoted(session),
        quoted(&root.display().to_string()),
        quoted(words)
    )
}

/// The eighteen pairs of a moment and a payload.
fn pairs(root: &Path, session: &str) -> Vec<(&'static str, &'static str, String)> {
    let tool = |event, tool, path| tool_payload(root, event, tool, session, path);
    let no_path = format!(
        "{{\"session_id\":{},\"hook_event_name\":\"PreToolUse\",\"tool_name\":\"Read\",\"cwd\":{},\"tool_input\":{{}}}}",
        quoted(session),
        quoted(&root.display().to_string())
    );
    let garbage = "this is not JSON {".to_string();
    vec![
        ("intent", "a prompt", prompt(root, session, "change src/main.rs")),
        ("intent", "not JSON", garbage.clone()),
        ("intent", "empty", String::new()),
        ("write", "a new document", tool("PreToolUse", "Write", "docs/answers/new.md")),
        ("write", "an edit of governed code", tool("PreToolUse", "Edit", "src/main.rs")),
        ("write", "an edit of a document", tool("PreToolUse", "Edit", "docs/answers/main.md")),
        ("write", "after an edit", tool("PostToolUse", "Edit", "src/main.rs")),
        ("write", "not JSON", garbage.clone()),
        ("write", "empty", String::new()),
        ("touch", "an edit of a document", tool("PreToolUse", "Edit", "docs/answers/main.md")),
        ("touch", "not JSON", garbage.clone()),
        ("touch", "empty", String::new()),
        ("read", "a read of a document", tool("PreToolUse", "Read", "docs/answers/main.md")),
        ("read", "a read of governed code", tool("PreToolUse", "Read", "src/main.rs")),
        ("read", "a read with no path", no_path),
        ("review", "the end of a turn", stop_payload(root, session, false)),
        ("review", "not JSON", garbage),
        ("review", "empty", String::new()),
    ]
}

/// The `PATH` with the engine, and the same `PATH` without it.
fn paths() -> [(&'static str, String); 2] {
    let with = path_with_the_binary();
    let engine = posix(Path::new(binary()).parent().expect("a directory"));
    let without = with
        .strip_prefix(&format!("{engine}:"))
        .expect("the PATH opens with the directory of the binary")
        .to_string();
    [("the engine on PATH", with), ("no engine", without)]
}

/// The decisive case: 144 runs = 18 pairs x engine or none x `COPILOT_CLI` or
/// not x a clean tree or an edited document whose link is broken.
#[test]
fn the_verb_answers_every_payload_as_the_scripts_of_0_16_1_did() {
    let old = an_old_adopter("parity-old");
    let new = an_adopter("parity-new");
    for script in SCRIPTS {
        assert!(
            !new.0.join(format!(".claude/hooks/{script}.sh")).exists(),
            "this release writes no {script}.sh"
        );
    }
    let old_settings = frozen("settings.json");
    let new_settings = new_settings(&new.0);

    let mut runs = 0;
    let mut differ = Vec::new();
    let (mut exit_two, mut decision_block) = (0, 0);
    for tree in ["clean", "a broken link"] {
        if tree != "clean" {
            for root in [&old.0, &new.0] {
                let at = root.join("docs/answers/main.md");
                let body = std::fs::read_to_string(&at).expect("reads");
                std::fs::write(&at, format!("{body}\nSee [the other](gone.md).\n")).expect("writes");
            }
        }
        for (reach, path) in paths() {
            for copilot in [false, true] {
                let environment: &[(&str, &str)] =
                    if copilot { &[("COPILOT_CLI", "1")] } else { &[] };
                for at in 0..pairs(&old.0, "x").len() {
                    let session = format!("s{runs}");
                    let run = |root: &Path, settings: &str| {
                        let (moment, _, payload) = pairs(root, &session).swap_remove(at);
                        if moment == "review" {
                            // The session wrote the document, so the review
                            // has a path to hold.
                            let record = root.join(".git/headwater-session").join(&session);
                            std::fs::create_dir_all(&record).expect("made");
                            std::fs::write(record.join("touched"), "docs/answers/main.md\n")
                                .expect("writes");
                        }
                        let command = command_of(settings, moment);
                        let output = run_command(root, &command, &payload, &path, &[], environment);
                        seen(root, &session, &output)
                    };
                    let before = run(&old.0, &old_settings);
                    let after = run(&new.0, &new_settings);
                    let (moment, what, _) = pairs(&old.0, &session).swap_remove(at);
                    exit_two += u32::from(after.code == Some(2));
                    decision_block += u32::from(after.out.contains("\"decision\":\"block\""));
                    if before != after {
                        differ.push(format!(
                            "{moment} on {what}, {reach}, COPILOT_CLI {copilot}, {tree}:\n  \
                             0.16.1 {before:?}\n  now    {after:?}"
                        ));
                    }
                    runs += 1;
                }
            }
        }
    }
    assert!(
        differ.is_empty(),
        "{} of {runs} runs differ:\n{}",
        differ.len(),
        differ.join("\n")
    );
    assert_eq!(runs, 144);
    // The comparison is no comparison of silence with silence.
    assert!(exit_two >= 1, "no run blocks with exit 2");
    assert!(decision_block >= 1, "no run blocks with a decision");
}
