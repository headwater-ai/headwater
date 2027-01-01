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
//! One answer departs from release 0.16.1, by the ruling of the owner on
//! #2684: with an engine, `write` prints one line for a payload that it
//! cannot read, where 0.16.1 printed nothing. The decisive case holds that
//! departure to the 8 runs that the ruling names, and a case of its own holds
//! the line.
//!
//! `docs/interfaces/headwater-hook.md` is the contract, and the case over its
//! table of outputs reads that page.

use std::path::Path;
use std::process::Output;

use crate::common::hooked;
use hooked::*;

/// The five moments, in the order the contract lists them.
const MOMENTS: [&str; 5] = ["intent", "read", "write", "touch", "review"];

/// The settings that `init --harness` of this release wrote, whose every hook
/// entry calls the verb and no script.
fn new_settings(root: &Path) -> String {
    let settings = std::fs::read_to_string(root.join(".claude/settings.json")).expect("reads");
    for moment in MOMENTS {
        let command = command_of(&settings, moment);
        assert!(
            command.contains(&format!("hook {moment}"))
                && !command.contains(&format!("{moment}.sh")),
            "the entry of `{moment}` calls the verb and no script: {command}"
        );
    }
    settings
}

/// What one run shows: both streams with the root of the repository written as
/// `ROOT`, the exit status, and the record of the paths the session wrote.
#[derive(Clone, Debug, PartialEq, Eq)]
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
            root.join(".git/headwater-session")
                .join(session)
                .join("touched"),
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
        (
            "intent",
            "a prompt",
            prompt(root, session, "change src/main.rs"),
        ),
        ("intent", "not JSON", garbage.clone()),
        ("intent", "empty", String::new()),
        (
            "write",
            "a new document",
            tool("PreToolUse", "Write", "docs/answers/new.md"),
        ),
        (
            "write",
            "an edit of governed code",
            tool("PreToolUse", "Edit", "src/main.rs"),
        ),
        (
            "write",
            "an edit of a document",
            tool("PreToolUse", "Edit", "docs/answers/main.md"),
        ),
        (
            "write",
            "after an edit",
            tool("PostToolUse", "Edit", "src/main.rs"),
        ),
        ("write", "not JSON", garbage.clone()),
        ("write", "empty", String::new()),
        (
            "touch",
            "an edit of a document",
            tool("PreToolUse", "Edit", "docs/answers/main.md"),
        ),
        ("touch", "not JSON", garbage.clone()),
        ("touch", "empty", String::new()),
        (
            "read",
            "a read of a document",
            tool("PreToolUse", "Read", "docs/answers/main.md"),
        ),
        (
            "read",
            "a read of governed code",
            tool("PreToolUse", "Read", "src/main.rs"),
        ),
        ("read", "a read with no path", no_path),
        (
            "review",
            "the end of a turn",
            stop_payload(root, session, false),
        ),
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
///
/// 136 runs match release 0.16.1. The other 8 are the departure that #2684
/// rules: `write` on the 2 payloads that are no JSON document, with the engine
/// on the `PATH`, x `COPILOT_CLI` or not x the 2 trees. There 0.16.1 printed
/// nothing, and the verb prints the line for a payload that it cannot read.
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
    let mut departures = 0;
    let (mut exit_two, mut decision_block) = (0, 0);
    for tree in ["clean", "a broken link"] {
        if tree != "clean" {
            for root in [&old.0, &new.0] {
                let at = root.join("docs/answers/main.md");
                let body = std::fs::read_to_string(&at).expect("reads");
                std::fs::write(&at, format!("{body}\nSee [the other](gone.md).\n"))
                    .expect("writes");
            }
        }
        for (reach, path) in paths() {
            for copilot in [false, true] {
                let environment: &[(&str, &str)] = if copilot {
                    &[("COPILOT_CLI", "1")]
                } else {
                    &[]
                };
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
                    let unreadable = moment == "write"
                        && matches!(what, "not JSON" | "empty")
                        && reach == "the engine on PATH";
                    if unreadable {
                        // The departure from 0.16.1: silence then, the line
                        // now, and nothing else moves.
                        let silent = Seen {
                            out: String::new(),
                            err: String::new(),
                            code: Some(0),
                            touched: None,
                        };
                        let line = unreadable_line(&after.out, copilot);
                        if before == silent
                            && after
                                == (Seen {
                                    out: after.out.clone(),
                                    ..silent
                                })
                            && line.is_some()
                        {
                            departures += 1;
                        } else {
                            differ.push(format!(
                                "{moment} on {what}, {reach}, COPILOT_CLI {copilot}, {tree}, \
                                 where 0.16.1 is silent and the verb prints the line:\n  \
                                 0.16.1 {before:?}\n  now    {after:?}"
                            ));
                        }
                    } else if before != after {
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
    assert_eq!(
        departures, 8,
        "8 of {runs} runs depart from 0.16.1 by the ruling of #2684"
    );
    // The comparison is no comparison of silence with silence.
    assert!(exit_two >= 1, "no run blocks with exit 2");
    assert!(decision_block >= 1, "no run blocks with a decision");
}

/// The two parts of the object that `write` prints for a payload it cannot
/// read, around `<line>`, as the contract states them for that harness.
fn unreadable_shape(copilot: bool) -> (String, String) {
    let page =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../docs/interfaces/headwater-hook.md");
    let page = std::fs::read_to_string(&page).expect("the contract reads");
    let section = page
        .split("### The output for a payload that the verb cannot read")
        .nth(1)
        .and_then(|rest| rest.split("\n### ").next())
        .expect("the section is there");
    let harness = if copilot {
        "Copilot CLI"
    } else {
        "Claude Code and Codex"
    };
    let rows: Vec<Vec<&str>> = section
        .lines()
        .filter(|line| line.starts_with("| `"))
        .map(|line| {
            line.trim_matches('|')
                .split(" | ")
                .map(|cell| cell.trim().trim_matches('`'))
                .collect()
        })
        .collect();
    assert_eq!(rows.len(), 2, "one moment, two forms: {rows:?}");
    let row = rows
        .iter()
        .find(|row| row[..2] == ["write", harness])
        .unwrap_or_else(|| panic!("the section has a row of `write` for {harness}"));
    let (open, close) = row[2].split_once("<line>").expect("the shape holds <line>");
    (open.to_string(), close.to_string())
}

/// The line inside `out`, when `out` is the one object that the contract
/// states for a payload that `write` cannot read, and the line is one that a
/// JSON string holds as it is.
fn unreadable_line(out: &str, copilot: bool) -> Option<String> {
    let (open, close) = unreadable_shape(copilot);
    let line = out
        .strip_suffix('\n')?
        .strip_prefix(open.as_str())?
        .strip_suffix(close.as_str())?;
    let plain = line.starts_with("Headwater: ")
        && !line.contains('"')
        && !line.contains('\\')
        && !line.chars().any(char::is_control);
    plain.then(|| line.to_string())
}

/// A `Write` of a new document before the edit, whose `content` member holds
/// `content` as it is written here, with no escape added.
fn write_payload(root: &Path, session: &str, content: &str) -> String {
    format!(
        "{{\"session_id\":{},\"hook_event_name\":\"PreToolUse\",\"tool_name\":\"Write\",\"cwd\":{},\"tool_input\":{{\"file_path\":{},\"content\":\"{content}\"}}}}",
        quoted(session),
        quoted(&root.display().to_string()),
        quoted(&root.join("docs/answers/new.md").display().to_string())
    )
}

/// The ruling of #2684: with an engine, `write` prints one line for a payload
/// that it cannot read, and the edit goes on. One lone half of a surrogate
/// pair in the text of a new document makes such a payload, and without the
/// half the same payload is the new document that `write` refuses.
#[test]
fn write_prints_one_line_for_a_payload_that_it_cannot_read_and_denies_nothing() {
    let scratch = an_adopter("unreadable");
    let root = &scratch.0;
    let settings = new_settings(root);
    let path = path_with_the_binary();
    // The six characters of the escape, and no character that Rust made.
    let half = ["\\", "ud83d"].concat();
    assert_eq!(half.len(), 6);
    let readable = write_payload(root, "u", "zebra quagga");
    let unreadable = write_payload(root, "u", &format!("zebra {half}quagga"));
    assert_eq!(unreadable.len(), readable.len() + 6);

    for copilot in [false, true] {
        let environment: &[(&str, &str)] = if copilot {
            &[("COPILOT_CLI", "1")]
        } else {
            &[]
        };
        let run = |moment: &str, payload: &str| {
            let output = run_command(
                root,
                &command_of(&settings, moment),
                payload,
                &path,
                &[],
                environment,
            );
            seen(root, "u", &output)
        };
        let silent = Seen {
            out: String::new(),
            err: String::new(),
            code: Some(0),
            touched: None,
        };

        // Without the half, this is the document that the hook refuses.
        let refused = run("write", &readable);
        assert!(
            refused.out.contains("\"permissionDecision\":\"deny\""),
            "the readable payload is a new document that `write` refuses: {refused:?}"
        );

        // With the half: the line, and no refusal.
        let answer = run("write", &unreadable);
        assert_eq!(
            (answer.code, answer.err.as_str(), &answer.touched),
            (Some(0), "", &None),
            "COPILOT_CLI {copilot}: {answer:?}"
        );
        assert!(
            !answer.out.contains("permissionDecision"),
            "an unreadable payload denies nothing: {answer:?}"
        );
        let line = unreadable_line(&answer.out, copilot).unwrap_or_else(|| {
            panic!(
                "COPILOT_CLI {copilot}: `write` prints {:?}, and the page states {:?}",
                answer.out,
                unreadable_shape(copilot)
            )
        });
        assert_eq!(answer.out.lines().count(), 1, "one line: {answer:?}");
        // The harness is the next reader, and it reads the object as JSON.
        let steps: &[&str] = if copilot {
            &["additionalContext"]
        } else {
            &["hookSpecificOutput", "additionalContext"]
        };
        let steps: Vec<String> = steps.iter().map(|step| step.to_string()).collect();
        assert_eq!(
            headwater_yaml::json::field(&answer.out, &steps).as_deref(),
            Some(line.as_str()),
            "the object is JSON that holds the line: {answer:?}"
        );
        for said in ["could not read", "not checked", "could not refuse"] {
            assert!(line.contains(said), "the line says `{said}`: {line}");
        }
        // The line holds no text of the payload.
        for kept in ["ud83d", "zebra", "quagga", "new.md"] {
            assert!(!line.contains(kept), "the line holds `{kept}`: {line}");
        }

        // The hook cannot read the event or the tool of such a payload, so
        // neither changes the answer: the same object after an edit, and
        // the same object for an `Edit` of a document that is there.
        let after_the_edit = unreadable.replace("\"PreToolUse\"", "\"PostToolUse\"");
        let an_edit = unreadable
            .replace("\"tool_name\":\"Write\"", "\"tool_name\":\"Edit\"")
            .replace("new.md", "main.md");
        assert!(after_the_edit.contains("\"hook_event_name\":\"PostToolUse\""));
        assert!(an_edit.contains("\"tool_name\":\"Edit\"") && an_edit.contains("main.md"));
        assert!(root.join("docs/answers/main.md").is_file());
        for (what, payload) in [("after the edit", &after_the_edit), ("an edit", &an_edit)] {
            assert!(payload.contains(&half), "{what} holds the half");
            assert_eq!(
                run("write", payload),
                answer,
                "`write` on the unreadable payload of {what} prints the same object"
            );
        }
        // The entry after the edit tells the verb its event (#2890), so the
        // object names it. The Copilot CLI reads an object with no event.
        let mut after = answer.clone();
        after.out = after.out.replace("\"PreToolUse\"", "\"PostToolUse\"");
        assert_eq!(after == answer, copilot, "{answer:?}");
        assert_eq!(run(AFTER, &after_the_edit), after);

        // Each payload on which the root count fails is unreadable: a
        // document that does not parse, and a root that is a scalar.
        for payload in ["", "this is not JSON {", "\"x\"", "7", "null"] {
            let answer = run("write", payload);
            assert!(
                unreadable_line(&answer.out, copilot).is_some(),
                "`write` on {payload:?} prints the line: {answer:?}"
            );
            assert_eq!((answer.code, answer.err.as_str()), (Some(0), ""));
        }

        // A payload that parses and lacks a member stays silent.
        let no_path = format!(
            "{{\"session_id\":\"u\",\"hook_event_name\":\"PreToolUse\",\"tool_name\":\"Write\",\"cwd\":{},\"tool_input\":{{}}}}",
            quoted(&root.display().to_string())
        );
        let outside = tool_payload(Path::new("/nowhere"), "PreToolUse", "Write", "u", "a.md");
        for payload in ["{}", "[]", no_path.as_str(), outside.as_str()] {
            assert_eq!(
                run("write", payload),
                silent,
                "`write` on {payload} stays silent"
            );
        }

        // The other moments that read a path or a prompt stay silent, and
        // `touch` records no path.
        for moment in ["read", "touch", "intent"] {
            assert_eq!(
                run(moment, &unreadable),
                silent,
                "`{moment}` on the unreadable payload stays silent"
            );
        }
    }
}

/// A `lib.local.sh` that defines the three functions of the extension. Each
/// one leaves a file, so a function that never ran is not one that agreed.
fn an_extension(root: &Path, engine: Option<&str>, review: &str) {
    an_extension_in(root, ".claude/hooks", engine, review);
}

/// [`an_extension`] in `folder`, the place of the file under one selection.
fn an_extension_in(root: &Path, folder: &str, engine: Option<&str>, review: &str) {
    let engine = engine.map_or(String::new(), |body| {
        format!("hw_engine() {{\n{body}\n}}\n")
    });
    std::fs::create_dir_all(root.join(folder)).expect("made");
    std::fs::write(
        root.join(folder).join("lib.local.sh"),
        format!(
            "{engine}hw_local_intent() {{\n    printf '%s|%s' \"$task\" \"$injected\" > \"$hw_root/ran-intent\"\n}}\n\
             hw_local_review() {{\n    printf ran > \"$hw_root/ran-review\"\n{review}\n}}\n"
        ),
    )
    .expect("writes");
}

/// The `PATH` with `git` and the tools of `sh`, and no engine.
fn no_engine() -> String {
    let [_, (_, without)] = paths();
    without
}

/// The three functions of `lib.local.sh` run through the verb as they ran
/// through the scripts, with an engine that only `hw_engine` knows.
#[test]
fn a_repository_extends_the_verb_with_the_file_that_extended_the_scripts() {
    let old = an_old_adopter("extension-old");
    let new = an_adopter("extension-new");
    std::fs::create_dir_all(new.0.join(".claude/hooks")).expect("made");
    let engine = format!("    printf '%s' '{}'", shell(Path::new(binary())));
    let settings = [frozen("settings.json"), new_settings(&new.0)];
    for (status, now) in [(2, 2), (0, 0)] {
        let mut answers = Vec::new();
        for (root, settings) in [&old.0, &new.0].into_iter().zip(&settings) {
            let review =
                format!("    echo 'the review of the repository' >&2\n    return {status}");
            an_extension(root, Some(&engine), &review);
            let session = format!("e{status}");
            let mut answer = Vec::new();
            for (moment, payload) in [
                ("intent", prompt(root, &session, "change src/main.rs")),
                ("review", stop_payload(root, &session, false)),
            ] {
                let output = run_command(
                    root,
                    &command_of(settings, moment),
                    &payload,
                    &no_engine(),
                    &[],
                    &[],
                );
                let ran = std::fs::read_to_string(root.join(format!("ran-{moment}")))
                    .unwrap_or_else(|error| panic!("hw_local_{moment} did not run: {error}"));
                std::fs::remove_file(root.join(format!("ran-{moment}"))).expect("removes");
                answer.push((seen(root, &session, &output), ran));
            }
            assert!(
                !answer[0].0.out.is_empty(),
                "the route has pointers: {answer:?}"
            );
            assert_eq!(answer[1].0.code, Some(now), "{answer:?}");
            answers.push(answer);
        }
        assert_eq!(answers[0], answers[1], "a review that returns {status}");
    }
    // A status that is no block never leaves the verb.
    an_extension(&new.0, Some(&engine), "    return 1");
    let output = run_command(
        &new.0,
        &command_of(&settings[1], "review"),
        &stop_payload(&new.0, "e1", false),
        &no_engine(),
        &[],
        &[],
    );
    assert_eq!(output.status.code(), Some(0));
    assert!(new.0.join("ran-review").exists(), "hw_local_review ran");
}

/// #2692, the decisive case of the place: a repository that selects the
/// Copilot CLI alone keeps `lib.local.sh` beside the hook file, and holds no
/// folder of another tool. The entry and the verb read that one file, with and
/// without `COPILOT_CLI`, and neither reads a file under `.claude/hooks/`.
#[test]
fn a_copilot_cli_repository_extends_the_entry_and_the_verb_from_the_folder_of_its_hook_file() {
    let new = an_adopter("extension-copilot");
    succeeded(
        &headwater(&new.0, &["init", "--harness", "--for", "copilot-cli"]),
        "`headwater init --harness --for copilot-cli`",
    );
    assert!(!new.0.join(".claude").exists(), "no folder of another tool");
    let hooks = std::fs::read_to_string(new.0.join(".github/hooks/headwater.json")).expect("reads");
    let commands: Vec<&str> = hooks
        .lines()
        .filter(|line| line.trim_start().starts_with("\"command\": "))
        .collect();
    assert_eq!(commands.len(), 7, "{hooks}");
    for command in &commands {
        assert!(!command.contains(".claude"), "{command}");
        assert!(
            command.contains("hw_hooks=\\\"${CLAUDE_PROJECT_DIR:-.}/.github/hooks\\\"; "),
            "{command}"
        );
    }
    assert!(!hooks.contains(".claude"), "{hooks}");

    let engine = format!("    printf '%s' '{}'", shell(Path::new(binary())));
    let ran = |moment: &str| new.0.join(format!("ran-{moment}"));
    let run = |moment: &str, session: &str, copilot: &[(&str, &str)]| {
        let payload = match moment {
            "intent" => prompt(&new.0, session, "change src/main.rs"),
            _ => stop_payload(&new.0, session, false),
        };
        run_command(
            &new.0,
            &command_of(&hooks, moment),
            &payload,
            &no_engine(),
            &[],
            copilot,
        )
    };
    for (at, copilot) in [&[][..], &[("COPILOT_CLI", "1")][..]]
        .into_iter()
        .enumerate()
    {
        for (status, now) in [(2, 2), (0, 0), (1, 0)] {
            let review =
                format!("    echo 'the review of the repository' >&2\n    return {status}");
            an_extension_in(&new.0, ".github/hooks", Some(&engine), &review);
            let session = format!("c{at}{status}");
            let routed = run("intent", &session, copilot);
            assert!(
                !routed.stdout.is_empty(),
                "`hw_engine` of the new place found the engine, so the route has pointers: {}",
                text(&routed.stderr)
            );
            assert!(ran("intent").exists(), "hw_local_intent ran: {copilot:?}");
            let reviewed = run("review", &session, copilot);
            assert!(ran("review").exists(), "hw_local_review ran: {copilot:?}");
            assert_eq!(
                reviewed.status.code(),
                Some(now),
                "a review that returns {status}"
            );
            for moment in ["intent", "review"] {
                std::fs::remove_file(ran(moment)).expect("removes");
            }
        }
    }

    // A file at the place of another selection is not read: not by the entry,
    // whose engine it would hide, and not by the verb.
    std::fs::create_dir_all(new.0.join(".claude/hooks")).expect("made");
    std::fs::write(
        new.0.join(".claude/hooks/lib.local.sh"),
        "printf loaded >> \"$hw_root/ran-other\"\n\
         hw_engine() {\n    printf entry >> \"$hw_root/ran-other\"\n    return 1\n}\n\
         hw_local_intent() {\n    printf intent >> \"$hw_root/ran-other\"\n}\n\
         hw_local_review() {\n    printf review >> \"$hw_root/ran-other\"\n}\n",
    )
    .expect("writes");
    for copilot in [&[][..], &[("COPILOT_CLI", "1")][..]] {
        assert!(!run("intent", "other", copilot).stdout.is_empty());
        run("review", "other", copilot);
        assert!(ran("intent").exists() && ran("review").exists());
        assert!(
            !ran("other").exists(),
            "{:?}",
            std::fs::read_to_string(ran("other"))
        );
    }
}

/// `lib.local.sh` loads in the shell of the entry, so an option that it sets
/// or a function that exits must not end the entry with a status of its own.
#[test]
fn an_option_that_the_layer_of_the_repository_sets_changes_no_answer() {
    let new = an_adopter("options");
    let root = &new.0;
    let hooks = root.join(".claude/hooks");
    std::fs::create_dir_all(&hooks).expect("made");
    let settings = new_settings(root);
    let older = hooks.join("older");
    std::fs::write(&older, "#!/bin/sh\nexit 1\n").expect("writes");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&older, std::fs::Permissions::from_mode(0o755)).expect("runs");
    }
    // JSON would have to escape the name of this one, so the line leaves it out.
    let named = if cfg!(windows) {
        "older $x"
    } else {
        "older \"x\""
    };
    let odd = hooks.join(named);
    std::fs::copy(&older, &odd).expect("copies");
    let odd_engine = format!("    printf '%s' '{}'", shell(&odd));
    let old_engine = format!("    printf '%s' '{}'", shell(&older));
    let engine = format!("    printf '%s' '{}'", shell(Path::new(binary())));
    let layer = hooks.join("lib.local.sh");
    let line = "hw_no_engine_line() { printf 'a line of ours'; }\n";
    let run = |moment: &str, environment: &[(&str, &str)]| {
        let payload = match moment {
            "review" => stop_payload(root, "options", false),
            _ => tool_payload(root, "PreToolUse", "Edit", "options", "src/main.rs"),
        };
        run_command(
            root,
            &command_of(&settings, moment),
            &payload,
            &no_engine(),
            &[],
            environment,
        )
    };
    for option in ["", "set -e\n", "set -eu\n"] {
        for (engine, own_line, said) in [
            (&*old_engine, "", "has no hook verb"),
            (
                &*odd_engine,
                "",
                "engine that this hook found has no hook verb",
            ),
            ("    return 1", "", "no headwater engine was found"),
            ("    return 1", line, "a line of ours"),
            ("    exit 1", line, "no headwater engine was found"),
        ] {
            let text_of_layer = format!("hw_engine() {{\n{engine}\n}}\n{own_line}{option}");
            std::fs::write(&layer, &text_of_layer).expect("writes");
            for copilot in [&[][..], &[("COPILOT_CLI", "1")][..]] {
                for moment in ["write", "review"] {
                    let output = run(moment, copilot);
                    let what = format!("{moment} {copilot:?}\n{text_of_layer}{output:?}");
                    assert_eq!(output.status.code(), Some(0), "{what}");
                    assert!(output.stderr.is_empty(), "{what}");
                    let out = text(&output.stdout);
                    assert_eq!(out.lines().count(), 1, "{what}");
                    assert!(out.contains(said), "{what}");
                }
            }
        }
        // A review that blocks gives its reason.
        std::fs::write(
            &layer,
            format!(
                "hw_engine() {{\n{engine}\n}}\nhw_local_review() {{ echo 'the reason' >&2; return 2; }}\n{option}"
            ),
        )
        .expect("writes");
        let output = run("review", &[]);
        assert_eq!(output.status.code(), Some(2), "{option}{output:?}");
        assert!(
            text(&output.stderr).contains("the reason"),
            "{option}{output:?}"
        );
    }
}

/// The decisive case of #2757. The file of the repository loads, and it leaves
/// an option of the shell on. Each moment then answers byte for byte as it
/// answers with an empty file: a pipeline that ends on a failing command ended
/// `write` and `review` under `set -e`, and no reader got a word of it.
#[test]
fn an_option_that_the_layer_leaves_on_silences_no_moment() {
    let scratch = a_committed_adopter("options-left-on");
    let root = &scratch.0;
    let settings = new_settings(root);
    let layer = root.join(".claude/hooks/lib.local.sh");
    std::fs::create_dir_all(root.join(".claude/hooks")).expect("made");
    // The review has a governed file that changed, and a recorded document
    // with an error for one session of the two.
    std::fs::write(root.join("lib/a.rs"), "fn a() { b() }\n").expect("writes");
    let main = root.join("docs/answers/main.md");
    let body = std::fs::read_to_string(&main).expect("reads");
    std::fs::write(&main, format!("{body}\nSee [the other](gone.md).\n")).expect("writes");
    let held = root.join(".git/headwater-session/held");
    std::fs::create_dir_all(&held).expect("made");
    std::fs::write(held.join("touched"), "docs/answers/main.md\n").expect("writes");

    let write = tool_payload(root, "PreToolUse", "Write", "left", "docs/answers/new.md");
    let edit = tool_payload(root, "PreToolUse", "Edit", "left", "src/main.rs");
    let read = tool_payload(root, "PreToolUse", "Read", "left", "src/main.rs");
    let asked = prompt(root, "left", "change src/main.rs");
    let advises = stop_payload(root, "left", false);
    let blocks = stop_payload(root, "held", false);
    let pair = "lib/a.rs — docs/answers/wild.md";
    let answers = |option: &str| -> Vec<(String, Option<i32>, String, String)> {
        std::fs::write(&layer, format!("{option}\n")).expect("writes");
        let mut found = Vec::new();
        for copilot in [&[][..], &[("COPILOT_CLI", "1")][..]] {
            for (moment, payload, said) in [
                ("intent", &asked, "docs/answers/main.md"),
                ("read", &read, "docs/answers/main.md"),
                ("write", &edit, "docs/answers/main.md"),
                ("write", &write, "headwater new"),
                ("review", &advises, pair),
                ("review", &blocks, "gone.md"),
            ] {
                let output = run_command(
                    root,
                    &command_of(&settings, moment),
                    payload,
                    &path_with_the_binary(),
                    &[],
                    copilot,
                );
                let (out, err) = (text(&output.stdout), text(&output.stderr));
                let what = format!("`{option}`, {moment} {copilot:?} says {said}");
                assert!(
                    out.contains(said) || err.contains(said),
                    "{what}\n{out}\n{err}"
                );
                found.push((what.replace(option, ""), output.status.code(), out, err));
            }
        }
        found
    };
    let control = answers(":");
    assert!(control[3].2.contains("\"deny\""), "{}", control[3].2);
    assert_eq!(control[5].1, Some(2));
    for option in ["set -e", "set -eu", "set -C", "set -a"] {
        assert_eq!(answers(option), control, "{option}");
    }

    // A review of the repository says with its return alone whether the turn
    // ends, so a command in it that exits 2 blocks nothing under `set -e`.
    for (last, status) in [("return 0", 0), ("return 2", 2)] {
        std::fs::write(
            &layer,
            format!("hw_local_review() {{\n    sh -c 'exit 2'\n    {last}\n}}\nset -e\n"),
        )
        .expect("writes");
        let output = review(root, "left", false);
        assert_eq!(output.status.code(), Some(status), "{last}: {output:?}");
    }

    // `set -a` ends a moment only where the variables of a corpus outgrow the
    // environment of a command, and this one is small. So a variable that is
    // set after the load is asked for here, in a command that a review runs.
    std::fs::write(
        &layer,
        "hw_local_review() {\n    hw_left=1\n    sh -c '[ -z \"$hw_left\" ]' || return 2\n}\nset -a\n",
    )
    .expect("writes");
    let output = review(root, "left", false);
    assert_eq!(output.status.code(), Some(0), "exported: {output:?}");
}

/// The verb reads `lib.local.sh` again, so it meets the same failure where the
/// entry went on past it. A 2 of the shell there was a block of the harness.
/// The verb prints what the entry prints, and it exits 0 (#2605).
#[test]
fn a_layer_that_does_not_load_blocks_nothing_from_the_verb_and_the_verb_names_the_file() {
    let new = an_adopter("verb-fails");
    let root = &new.0;
    for (folder, tool) in [
        (".claude/hooks", &[][..]),
        (
            ".github/hooks",
            &[("HEADWATER_HOOK_FOR", "copilot-cli")][..],
        ),
    ] {
        std::fs::create_dir_all(root.join(folder)).expect("made");
        let layer = root.join(folder).join("lib.local.sh");
        for (why, layer_text) in LAYERS_THAT_DO_NOT_LOAD {
            std::fs::write(&layer, layer_text).expect("writes");
            for moment in ["intent", "read", "write", "touch", "review"] {
                // An empty variable is not the Copilot CLI.
                for (copilot, is_copilot) in [
                    (&[][..], false),
                    (&[("COPILOT_CLI", "")][..], false),
                    (&[("COPILOT_CLI", "1")][..], true),
                ] {
                    let output = run_command(
                        root,
                        &format!("'{}' hook {moment}", shell(Path::new(binary()))),
                        &payload_for(root, moment),
                        &path_with_the_binary(),
                        &[],
                        &[tool, copilot].concat(),
                    );
                    said(
                        &output,
                        &said_of_a_layer_that_does_not_load(moment, is_copilot),
                        &format!("{moment}, {why}, {copilot:?}, {folder}"),
                    );
                }
            }
        }
        // A file that ends with 0 is an off switch, and the verb is silent too.
        std::fs::write(&layer, "exit 0\n").expect("writes");
        for moment in ["intent", "read", "write", "touch", "review"] {
            let output = run_command(
                root,
                &format!("'{}' hook {moment}", shell(Path::new(binary()))),
                &payload_for(root, moment),
                &path_with_the_binary(),
                &[],
                tool,
            );
            said(&output, "", &format!("{moment}, exit 0, {folder}"));
        }
        std::fs::remove_file(&layer).expect("removes");
    }
}

/// A harness can start a hook from a directory below the project, and a
/// program that a moment starts gets no variable that carries the text.
#[test]
fn a_moment_finds_the_layer_of_the_project_and_leaves_no_text_in_the_environment() {
    let new = an_adopter("below");
    std::fs::create_dir_all(new.0.join(".claude/hooks")).expect("made");
    let engine = format!("    printf '%s' '{}'", shell(Path::new(binary())));
    let review = "    env > \"$hw_root/ran-review\"\n    return 0";
    an_extension(&new.0, Some(&engine), review);
    let project = new.0.to_string_lossy().into_owned();
    let output = run_command(
        &new.0.join(".claude"),
        &command_of(&new_settings(&new.0), "review"),
        &stop_payload(&new.0, "below", false),
        &no_engine(),
        &[],
        &[("CLAUDE_PROJECT_DIR", &project)],
    );
    assert_eq!(output.status.code(), Some(0));
    let env = std::fs::read_to_string(new.0.join("ran-review")).expect("hw_local_review ran");
    assert!(env.contains("CLAUDE_PROJECT_DIR="), "{env}");
    for name in ["HEADWATER_HOOK_TEXT", "HEADWATER_HOOK_ENGINE"] {
        assert!(!env.contains(name), "{name} is still set:\n{env}");
    }
}

/// Where `lib.local.sh` defines `hw_engine`, that function alone decides. An
/// engine on the `PATH` is not a second answer when it fails.
#[test]
fn a_repository_whose_own_lookup_finds_no_engine_gets_the_line_and_no_engine_from_the_path() {
    let old = an_old_adopter("lookup-old");
    let new = an_adopter("lookup-new");
    std::fs::create_dir_all(new.0.join(".claude/hooks")).expect("made");
    let settings = [frozen("settings.json"), new_settings(&new.0)];
    for moment in MOMENTS {
        let mut answers = Vec::new();
        for (root, settings) in [&old.0, &new.0].into_iter().zip(&settings) {
            an_extension(root, Some("    return 1"), "    return 2");
            let payload = match moment {
                "intent" => prompt(root, "l", "change src/main.rs"),
                "review" => stop_payload(root, "l", false),
                "read" => tool_payload(root, "PreToolUse", "Read", "l", "src/main.rs"),
                _ => tool_payload(root, "PreToolUse", "Edit", "l", "src/main.rs"),
            };
            let output = run_command(
                root,
                &command_of(settings, moment),
                &payload,
                &path_with_the_binary(),
                &[],
                &[],
            );
            assert_eq!(output.status.code(), Some(0), "{moment}");
            assert!(
                output.stderr.is_empty(),
                "{moment}: {}",
                text(&output.stderr)
            );
            answers.push(text(&output.stdout));
        }
        assert_eq!(answers[0], answers[1], "{moment}");
        assert_eq!(
            answers[1].contains("no headwater engine was found"),
            ["write", "review"].contains(&moment),
            "{moment}: {}",
            answers[1]
        );
        assert!(
            !new.0.join(format!("ran-{moment}")).exists(),
            "{moment} runs nothing"
        );
    }
}

/// Release 0.16.1 answers `hook` with exit 1, and the Copilot CLI denies an
/// edit when a hook before it fails. So no entry passes that status on.
#[test]
fn an_engine_that_is_older_than_the_verb_blocks_nothing_and_is_named_once() {
    let scratch = an_adopter("older");
    let root = &scratch.0;
    let settings = new_settings(root);
    let older = root.join("older engine");
    std::fs::create_dir_all(&older).expect("made");
    let stub = older.join("headwater");
    std::fs::write(
        &stub,
        "#!/bin/sh\necho 'unrecognized subcommand hook' >&2\nexit \"${HW_STUB_EXIT:-1}\"\n",
    )
    .expect("writes");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&stub, std::fs::Permissions::from_mode(0o755)).expect("runs");
    }
    let path = format!("{}:/usr/bin:/bin", posix(&older));
    for status in ["1", "101", "127"] {
        for copilot in [false, true] {
            for moment in MOMENTS {
                let mut environment = vec![("HW_STUB_EXIT", status)];
                if copilot {
                    environment.push(("COPILOT_CLI", "1"));
                }
                let payload = tool_payload(root, "PreToolUse", "Edit", "o", "src/main.rs");
                let output = run_command(
                    root,
                    &command_of(&settings, moment),
                    &payload,
                    &path,
                    &[],
                    &environment,
                );
                let what = format!("{moment}, exit {status}, COPILOT_CLI {copilot}");
                let out = text(&output.stdout);
                assert_eq!(output.status.code(), Some(0), "{what}");
                assert!(output.stderr.is_empty(), "{what}: {}", text(&output.stderr));
                if ["write", "review"].contains(&moment) {
                    assert_eq!(out.lines().count(), 1, "{what}: {out}");
                    assert!(out.contains("older engine/headwater"), "{what}: {out}");
                    assert!(
                        !out.contains("no headwater engine was found"),
                        "{what}: {out}"
                    );
                    assert_ne!(
                        headwater_yaml::json::count(&out, &[]),
                        None,
                        "{what}: {out}"
                    );
                    assert!(
                        !out.contains("deny") && !out.contains("block"),
                        "{what}: {out}"
                    );
                } else {
                    assert_eq!(out, "", "{what}");
                }
            }
        }
    }
}

/// The argument names the moment. A payload that names another event moves
/// nothing.
#[test]
fn the_word_picks_the_moment_and_the_payload_never_does() {
    let scratch = an_adopter("dispatch");
    let root = &scratch.0;
    let settings = new_settings(root);
    let at = root.join("docs/answers/main.md");
    let body = std::fs::read_to_string(&at).expect("reads");
    std::fs::write(&at, format!("{body}\nSee [the other](gone.md).\n")).expect("writes");
    let run = |moment: &str, payload: &str| {
        run_command(
            root,
            &command_of(&settings, moment),
            payload,
            &path_with_the_binary(),
            &[],
            &[],
        )
    };
    let edit = |event| tool_payload(root, event, "Edit", "d", "docs/answers/main.md");
    succeeded(&run("touch", &edit("PreToolUse")), "touch");
    // Every event a harness has, given to the review: each one is a stop.
    for event in ["Stop", "PreToolUse", "UserPromptSubmit"] {
        assert_eq!(
            run("review", &edit(event)).status.code(),
            Some(2),
            "{event}"
        );
    }
    // A stop given to each other moment blocks nothing and checks nothing.
    let stop = stop_payload(root, "d", false);
    for moment in ["intent", "read", "write", "touch"] {
        let output = run(moment, &stop);
        assert_eq!(output.status.code(), Some(0), "{moment}");
        assert_eq!(text(&output.stdout) + &text(&output.stderr), "", "{moment}");
    }
    let asked = prompt(root, "d", "change src/main.rs");
    let answer = run("intent", &asked).stdout;
    assert!(!answer.is_empty());
    assert_eq!(
        answer,
        run("intent", &asked.replace("UserPromptSubmit", "Stop")).stdout
    );
}

/// `touch collect` is the one other thing a script did.
#[test]
fn touch_collect_removes_the_record_of_a_session_that_ended_as_the_script_did() {
    let old = an_old_adopter("collect-old");
    let new = an_adopter("collect-new");
    let collect = |root: &Path, script: bool| {
        let jobs = root.join("jobs");
        for (job, session, state) in [("a", "ended", "done"), ("b", "live", "running")] {
            std::fs::create_dir_all(jobs.join(job)).expect("made");
            std::fs::write(
                jobs.join(job).join("state.json"),
                format!("{{\"sessionId\":\"{session}\",\"state\":\"{state}\"}}"),
            )
            .expect("writes");
            let record = root.join(".git/headwater-session").join(session);
            std::fs::create_dir_all(&record).expect("made");
            std::fs::write(record.join("touched"), "a\n").expect("writes");
            // The base revision of the session, and that of a linked work
            // tree, are files of the same directory (#2652).
            std::fs::write(record.join("base"), "0\n").expect("writes");
            std::fs::write(record.join("base.side"), "0\n").expect("writes");
        }
        let command = if script {
            "sh .claude/hooks/touch.sh collect"
        } else {
            "headwater hook touch collect"
        };
        let jobs = shell(&jobs);
        let environment = [("HEADWATER_JOBS_ROOT", jobs.as_str())];
        let output = run_command(
            root,
            command,
            "",
            &path_with_the_binary(),
            &[],
            &environment,
        );
        let left: Vec<bool> = ["ended", "live"]
            .iter()
            .map(|session| root.join(".git/headwater-session").join(session).exists())
            .collect();
        assert_eq!(left, [false, true]);
        seen(root, "live", &output)
    };
    let answer = collect(&new.0, false);
    assert_eq!(answer, collect(&old.0, true));
    assert!(answer.out.contains("COLLECTED: ended"), "{answer:?}");
}

/// A word that names no moment is a mistake in an entry, and it is the one
/// exit 1. The status 2 of `clap` would be a block.
#[test]
fn a_word_that_names_no_moment_exits_1_and_never_2() {
    let scratch = Scratch::new("no-moment");
    for words in [
        &["hook"][..],
        &["hook", "stop"],
        &["hook", "Intent"],
        &["hook", "touch", "all"],
        &["hook", "read", "more"],
        &["hook", "review", "--fast"],
    ] {
        let output = headwater(&scratch.0, words);
        assert_eq!(
            output.status.code(),
            Some(1),
            "{words:?}: {}",
            text(&output.stderr)
        );
        assert!(output.stdout.is_empty(), "{words:?}");
        assert!(!output.stderr.is_empty(), "{words:?}");
    }
}

/// The `write` entry after an edit names its event to the verb in
/// `HEADWATER_HOOK_EVENT` (#2890). The verb prints the event of that variable
/// in each of the three lines that it prints before it can read the payload.
/// One value selects `PostToolUse`. Each other value and none give
/// `PreToolUse`, and no value is printed. No other moment reads it.
#[test]
fn the_verb_names_the_event_of_the_entry_and_prints_no_other_value() {
    let new = an_adopter("verb-event");
    let root = &new.0;
    std::fs::create_dir_all(root.join(".claude/hooks")).expect("made");
    let layer = root.join(".claude/hooks/lib.local.sh");
    let run = |moment: &str, payload: &str, environment: &[(&str, &str)]| {
        let command = format!("'{}' hook {moment}", shell(Path::new(binary())));
        let path = path_with_the_binary();
        let output = run_command(root, &command, payload, &path, &[], environment);
        assert_eq!(output.status.code(), Some(0), "{output:?}");
        text(&output.stdout)
    };
    for (layer_text, says) in [
        ("exit 1\n", "did not load"),
        (
            "hw_engine() { return 1; }\n",
            "no headwater engine was found",
        ),
        ("true\n", "could not read the payload"),
    ] {
        std::fs::write(&layer, layer_text).expect("writes");
        for (value, named) in [
            (None, "PreToolUse"),
            (Some(""), "PreToolUse"),
            (Some("PreToolUse"), "PreToolUse"),
            (Some("PostToolUse"), "PostToolUse"),
            (Some("PostToolUse "), "PreToolUse"),
            (Some("posttooluse"), "PreToolUse"),
            (Some("Stop"), "PreToolUse"),
            (Some("x\",\"permissionDecision\":\"deny"), "PreToolUse"),
        ] {
            let set: Vec<_> = value
                .map(|value| ("HEADWATER_HOOK_EVENT", value))
                .into_iter()
                .collect();
            let out = run("write", "not JSON", &set);
            let open = format!(
                "{{\"hookSpecificOutput\":{{\"hookEventName\":\"{named}\",\"additionalContext\":\"Headwater: "
            );
            assert!(out.starts_with(&open), "{value:?}: {out}");
            assert!(out.contains(says), "{value:?}: {out}");
            let object = ["hookSpecificOutput".to_string()];
            assert_eq!(headwater_yaml::json::count(&out, &object), Some(2), "{out}");
        }
    }
    std::fs::write(&layer, "exit 1\n").expect("writes");
    for moment in ["intent", "read", "touch", "review"] {
        let none = run(moment, "", &[]);
        let after = run(moment, "", &[("HEADWATER_HOOK_EVENT", "PostToolUse")]);
        assert_eq!(none, after, "{moment}");
        assert!(!none.is_empty(), "{moment}");
    }
}

/// The rows of the table under "The output with no engine" of the contract
/// are what the entries print, with `<line>` for the sentence.
#[test]
fn the_entries_print_the_shapes_with_no_engine_that_the_contract_states() {
    let page =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../docs/interfaces/headwater-hook.md");
    let page = std::fs::read_to_string(&page).expect("the contract reads");
    let section = page
        .split("### The output with no engine")
        .nth(1)
        .and_then(|rest| rest.split("\n### ").next())
        .expect("the section is there");
    let rows: Vec<Vec<&str>> = section
        .lines()
        .filter(|line| line.starts_with("| `"))
        .map(|line| {
            line.trim_matches('|')
                .split(" | ")
                .map(|cell| cell.trim().trim_matches('`'))
                .collect()
        })
        .collect();
    assert_eq!(
        rows.len(),
        7,
        "four entries, two forms, one shared: {rows:?}"
    );

    let scratch = an_adopter("shapes");
    let root = &scratch.0;
    let settings = new_settings(root);
    let empty = root.join("empty");
    std::fs::create_dir_all(&empty).expect("made");
    for row in rows {
        let [entry, harness, shape] = row[..] else {
            panic!("{row:?} has three cells")
        };
        let moments: &[&str] = match entry {
            "SessionStart" => &["session"],
            "review" => &["review"],
            "write`, before the edit" => &["write"],
            "write`, after the edit" => &[AFTER],
            "write`, before and after the edit" => &["write", AFTER],
            other => panic!("the page names an entry `{other}`"),
        };
        let environment: &[(&str, &str)] = if harness == "Copilot CLI" {
            &[("COPILOT_CLI", "1")]
        } else {
            &[]
        };
        for moment in moments {
            let output = run_command(
                root,
                &command_of(&settings, moment),
                "",
                &posix(&empty),
                &[],
                environment,
            );
            let out = text(&output.stdout);
            let (open, rest) = shape.split_once("<line>").expect("the shape holds <line>");
            let line = out
                .trim_end_matches('\n')
                .strip_prefix(open)
                .unwrap_or_else(|| {
                    panic!("{moment} for {harness} prints {out}, and the page states {shape}")
                });
            // A shape can hold the line two times, for the person and the model.
            let line = match rest.split_once("<line>") {
                None => line.strip_suffix(rest),
                Some((between, close)) => line
                    .strip_suffix(close)
                    .and_then(|both| both.split_once(between))
                    .and_then(|(first, second)| (first == second).then_some(first)),
            }
            .unwrap_or_else(|| {
                panic!("{moment} for {harness} prints {out}, and the page states {shape}")
            });
            assert!(line.starts_with("Headwater: "), "{line}");
            assert!(!line.contains('"') && !line.contains('\\'), "{line}");
        }
    }
}

/// The address that the line for no engine holds where the declaration states
/// no source.
const PUBLIC: &str = "https://github.com/headwater-ai/headwater#readme";

/// The sentence that an entry prints with no engine, taken out of the JSON
/// object of its harness. The object must parse, and it holds one sentence.
fn line_of(output: &Output, what: &str) -> String {
    assert_eq!(output.status.code(), Some(0), "{what}: {output:?}");
    assert!(output.stderr.is_empty(), "{what}: {output:?}");
    let out = text(&output.stdout);
    assert_eq!(out.lines().count(), 1, "{what}: {out}");
    let loaded =
        headwater_yaml::load(&out).unwrap_or_else(|errors| panic!("{what}: {out}: {errors:?}"));
    fn strings(value: &headwater_yaml::Value, into: &mut Vec<String>) {
        match value {
            headwater_yaml::Value::Scalar(scalar) => into.push(scalar.text.clone()),
            headwater_yaml::Value::Seq(items) => {
                items.iter().for_each(|item| strings(&item.value, into));
            }
            headwater_yaml::Value::Map(map) => {
                map.iter()
                    .for_each(|entry| strings(&entry.value.value, into));
            }
        }
    }
    let mut found = Vec::new();
    strings(&loaded.value, &mut found);
    found.retain(|text| text.starts_with("Headwater: "));
    found.dedup();
    assert_eq!(found.len(), 1, "{what}: {out}");
    let line = found.remove(0);
    assert!(out.contains(&line), "{what}: no escape is in {out}");
    assert!(
        !line.contains('"') && !line.contains('\\'),
        "{what}: {line}"
    );
    line
}

/// The declaration of `an_adopter` with `more` after its last line.
fn declare(root: &Path, declaration: &str, more: &[u8]) {
    let mut bytes = declaration.as_bytes().to_vec();
    bytes.extend_from_slice(more);
    std::fs::write(root.join(".headwater/taxonomy.yml"), bytes).expect("writes");
}

/// The three entries that speak with no engine, under each harness form, with
/// a `PATH` of one empty directory. Each run gives one sentence.
fn spoken(root: &Path, settings: &str) -> Vec<(String, String)> {
    let empty = root.join("empty");
    std::fs::create_dir_all(&empty).expect("made");
    let mut lines = Vec::new();
    for moment in ["write", "review", "session"] {
        for copilot in [&[][..], &[("COPILOT_CLI", "1")][..]] {
            let what = format!("{moment} {copilot:?}");
            let output = run_command(
                root,
                &command_of(settings, moment),
                "",
                &posix(&empty),
                &[],
                copilot,
            );
            lines.push((line_of(&output, &what), what));
        }
    }
    lines
}

/// The decisive case of #2613. A declaration that states where the engine
/// comes from puts that text in the line, and the public address is not in
/// it. A declaration that states nothing gives the line of release 0.17.0,
/// compared as a whole string.
#[test]
fn an_entry_with_no_engine_names_the_source_that_the_declaration_states() {
    let scratch = an_adopter("source");
    let root = &scratch.0;
    let settings = new_settings(root);
    let declaration = std::fs::read_to_string(root.join(".headwater/taxonomy.yml")).expect("reads");
    let undone = [
        "this edit was not checked, and this hook could not refuse a new document",
        "the review at the end of this turn did not run",
        "the hooks of this session check nothing until an engine is installed",
    ];

    let stated = "https://git.example.org/platform/headwater-pinned#install";
    declare(
        root,
        &declaration,
        format!("engine_source: {stated}\n").as_bytes(),
    );
    for (at, (line, what)) in spoken(root, &settings).into_iter().enumerate() {
        assert!(line.ends_with(&format!(": {stated}")), "{what}: {line}");
        assert!(
            !line.contains("github.com/headwater-ai/headwater"),
            "{what}: {line}"
        );
        assert!(
            line.contains("engine_source of .headwater/taxonomy.yml"),
            "{what}: {line}"
        );
        assert!(line.contains("this repository states"), "{what}: {line}");
        assert!(line.contains(undone[at / 2]), "{what}: {line}");
    }

    declare(root, &declaration, b"");
    for (at, (line, what)) in spoken(root, &settings).into_iter().enumerate() {
        assert_eq!(
            line,
            format!(
                "Headwater: no headwater engine was found, so {}. Install headwater on the PATH \
                 ({PUBLIC}), or define hw_engine in lib.local.sh beside these hooks.",
                undone[at / 2]
            ),
            "{what}"
        );
    }
    // The two entries of release 0.17.0 that spoke gave that same line.
    let frozen = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/hooks-0.17.0/settings.json"),
    )
    .expect("the settings of 0.17.0 read");
    let now = spoken(root, &settings);
    let empty = root.join("empty");
    for (at, moment) in ["write", "review"].into_iter().enumerate() {
        let output = run_command(
            root,
            &command_of(&frozen, moment),
            "",
            &posix(&empty),
            &[],
            &[],
        );
        assert_eq!(line_of(&output, moment), now[at * 2].0, "{moment}");
    }
}

/// What one declaration gives: the value that each reader prints, or that
/// none prints one, or that no reader finds the key.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Source {
    Stated(&'static str),
    NotPrinted,
    Absent,
}

/// One table of declarations for the three readers of `engine_source`: the
/// hook entry, the verb, and `init --harness --check`. The entry and the verb
/// give one sentence for each row. The step refuses each row that an entry
/// cannot print, so no author of the line learns of it from a hook. It also
/// refuses each row that the loader reads as another text than the entry
/// prints, and those rows are marked.
#[test]
fn the_entry_the_verb_and_the_step_read_one_source_in_each_declaration() {
    use headwater_cli::harness_selection::{source_line, SourceLine};
    use Source::{Absent, NotPrinted, Stated};
    let scratch = an_adopter("source-table");
    let root = &scratch.0;
    let settings = new_settings(root);
    let declaration = std::fs::read_to_string(root.join(".headwater/taxonomy.yml")).expect("reads");
    let crlf = declaration.replace('\n', "\r\n");
    let marked = format!("\u{feff}{declaration}");
    let long = "a".repeat(201);
    let at_most: &'static str = "a".repeat(200).leak();
    let hooks = root.join(".claude/hooks");
    std::fs::create_dir_all(&hooks).expect("made");
    let empty = root.join("empty");
    std::fs::create_dir_all(&empty).expect("made");

    // The text after the declaration, what each reader gives, and whether the
    // step accepts the declaration.
    let rows: Vec<(&str, String, Source, bool)> = vec![
        (
            "",
            "engine_source: https://x.example/hw\n".into(),
            Stated("https://x.example/hw"),
            true,
        ),
        (
            "",
            "engine_source: \"ask platform (#eng-tools), or https://x.example/y?a=1&b=2\"\n".into(),
            Stated("ask platform (#eng-tools), or https://x.example/y?a=1&b=2"),
            true,
        ),
        (
            "",
            "engine_source: 'git@host.example:org/headwater'  # ours\n".into(),
            Stated("git@host.example:org/headwater"),
            true,
        ),
        (
            "crlf",
            "engine_source: https://x.example/hw\r\n".into(),
            Stated("https://x.example/hw"),
            true,
        ),
        (
            "bom",
            "engine_source: https://x.example/hw\n".into(),
            Stated("https://x.example/hw"),
            true,
        ),
        (
            "",
            "engine_source: the wiki, page Install   # see #2613\nx-acme: 1\n".into(),
            Stated("the wiki, page Install"),
            true,
        ),
        (
            "",
            "engine_source:   ~/tools/headwater (the 0.17 build) 100%\n\n# a comment\n".into(),
            Stated("~/tools/headwater (the 0.17 build) 100%"),
            true,
        ),
        (
            "",
            "engine_source: \" two  spaces \"".into(),
            Stated(" two  spaces "),
            true,
        ),
        (
            "",
            format!("engine_source: {at_most}\n"),
            Stated("AT_MOST"),
            true,
        ),
        // What an entry cannot print.
        (
            "",
            "engine_source: say \"hello\"\n".into(),
            NotPrinted,
            false,
        ),
        ("", "engine_source: \"a\\\\b\"\n".into(), NotPrinted, false),
        ("", "engine_source: 'C:\\tools'\n".into(), NotPrinted, false),
        ("", format!("engine_source: {long}\n"), NotPrinted, false),
        ("", "engine_source:\n".into(), NotPrinted, false),
        ("", "engine_source: \n".into(), NotPrinted, false),
        ("", "engine_source: \"\"\n".into(), NotPrinted, false),
        // Spaces alone are no value, in either pair of quotes.
        ("", "engine_source: \"   \"\n".into(), NotPrinted, false),
        ("", "engine_source: ' '\n".into(), NotPrinted, false),
        // A line that a tab indents continues the value.
        ("", "engine_source: a\n\tb\n".into(), NotPrinted, false),
        // A comment that a tab indents continues nothing.
        (
            "",
            "engine_source: a\n\t# b\nx: 1\n".into(),
            Stated("a"),
            true,
        ),
        ("", "engine_source: ~\n".into(), NotPrinted, false),
        ("", "engine_source: null\n".into(), NotPrinted, false),
        (
            "",
            "engine_source: # only a comment\n".into(),
            NotPrinted,
            false,
        ),
        (
            "",
            "engine_source: [https://x.example/hw]\n".into(),
            NotPrinted,
            false,
        ),
        (
            "",
            "engine_source: {at: https://x.example/hw}\n".into(),
            NotPrinted,
            false,
        ),
        (
            "",
            "engine_source: |\n  https://x.example/hw\n".into(),
            NotPrinted,
            false,
        ),
        (
            "",
            "engine_source: >-\n  https://x.example/hw\n".into(),
            NotPrinted,
            false,
        ),
        (
            "",
            "engine_source:\n  https://x.example/hw\n".into(),
            NotPrinted,
            false,
        ),
        (
            "",
            "engine_source: see the wiki\n  at https://x.example/hw\n".into(),
            NotPrinted,
            false,
        ),
        (
            "",
            "engine_source: see the wiki\n\n  at https://x.example/hw\n".into(),
            NotPrinted,
            false,
        ),
        (
            "",
            "engine_source: \"see the wiki\n  at https://x.example/hw\"\n".into(),
            NotPrinted,
            false,
        ),
        ("", "engine_source: caf\u{e9}\n".into(), NotPrinted, false),
        ("", "engine_source: a\tb\n".into(), NotPrinted, false),
        (
            "",
            "engine_source:\thttps://x.example/hw\n".into(),
            NotPrinted,
            false,
        ),
        (
            "",
            "engine_source: \"$(id) `id`\"\n".into(),
            NotPrinted,
            false,
        ),
        ("", "engine_source: <b>x</b>\n".into(), NotPrinted, false),
        (
            "",
            "engine_source: 'it''s here'\n".into(),
            NotPrinted,
            false,
        ),
        (
            "",
            "engine_source: \"a\" # b\nengine_source: c\n".into(),
            Stated("a"),
            false,
        ),
        ("", "engine_source: here; there\n".into(), NotPrinted, false),
        ("", "engine_source: !!str x\n".into(), NotPrinted, false),
        ("", "engine_source: &a x\n".into(), NotPrinted, false),
        ("", "engine_source: \"x\"y\n".into(), NotPrinted, false),
        ("", "engine_source: \"x\"#y\n".into(), NotPrinted, false),
        // What the loader does not read as one line of text, where the entry
        // has a line to print or finds none. The step refuses each.
        ("", "engine_source: see: here\n".into(), NotPrinted, false),
        ("", "engine_source: here:\n".into(), NotPrinted, false),
        ("", "engine_source: - a\n".into(), NotPrinted, false),
        ("", "engine_source: @platform\n".into(), NotPrinted, false),
        ("", "engine_source:x\n".into(), NotPrinted, false),
        (
            "",
            "\"engine_source\": https://x.example/hw\n".into(),
            Absent,
            false,
        ),
        (
            "",
            "? engine_source\n: https://x.example/hw\n".into(),
            Absent,
            false,
        ),
        // No key of the top level, and no line that an entry reads as one.
        ("", "  engine_source: [a]\n".into(), Absent, true),
        (
            "",
            "x-acme: |\n  engine_source: https://x.example/hw\n".into(),
            Absent,
            true,
        ),
        (
            "",
            "x-acme:\n  engine_source: https://x.example/hw\n".into(),
            Absent,
            true,
        ),
        (
            "",
            "engine_sources: https://x.example/hw\n".into(),
            Absent,
            true,
        ),
        (
            "",
            "x-engine_source: https://x.example/hw\n".into(),
            Absent,
            true,
        ),
        (
            "",
            "# engine_source: https://x.example/hw\n".into(),
            Absent,
            true,
        ),
        ("", String::new(), Absent, true),
        // The byte order mark is dropped on the first line of the file alone.
        ("", "x: 1\n\u{feff}engine_source: a\n".into(), Absent, true),
    ];
    // Each character of ASCII that prints: the class of the value holds it, or
    // no reader prints a value with it.
    let mut rows = rows;
    let marks = headwater_cli::harness_selection::SOURCE_MARKS;
    let mut outside = 0;
    for character in ' '..='~' {
        let inside = character.is_ascii_alphanumeric() || marks.contains(character);
        outside += usize::from(!inside);
        let quote = if character == '"' { '\'' } else { '"' };
        let value: &'static str = format!("a{character}b").leak();
        rows.push((
            "",
            format!("engine_source: {quote}{value}{quote}\n"),
            if inside { Stated(value) } else { NotPrinted },
            inside,
        ));
    }
    assert_eq!(
        outside, 16,
        "of the 95 characters, {marks:?} and 62 more are inside"
    );
    for (form, more, expected, accepted) in rows {
        let base = match form {
            "crlf" => &crlf,
            "bom" => &marked,
            _ => &declaration,
        };
        declare(root, base, more.as_bytes());
        let what = format!("{form} {more:?}");
        let expected = match expected {
            Stated("AT_MOST") => Stated(at_most),
            other => other,
        };

        // The entry, with no engine and no other program.
        let _ = std::fs::remove_file(hooks.join("lib.local.sh"));
        let entry = spoken(root, &settings);
        let read = |line: &str| {
            let stated = line.split_once("states where its engine comes from: ");
            match stated {
                Some((_, value)) => (Some(value.to_string()), false),
                None => (None, line.contains("this hook cannot print that value")),
            }
        };
        for (line, moment) in &entry {
            let found = read(line);
            let what = format!("{what} at {moment}: {line}");
            match expected {
                Stated(value) => assert_eq!(found, (Some(value.to_string()), false), "{what}"),
                NotPrinted => assert_eq!(found, (None, true), "{what}"),
                Absent => assert_eq!(found, (None, false), "{what}"),
            }
            assert_eq!(line.contains(PUBLIC), expected == Absent, "{what}");
            assert!(line.contains("Install headwater on the PATH"), "{what}");
        }

        // The verb, where an engine answers and the lookup of the repository
        // finds none.
        an_extension(root, Some("    return 1"), "    return 2");
        for (at, moment) in ["write", "review"].into_iter().enumerate() {
            let payload = match moment {
                "review" => stop_payload(root, "s", false),
                _ => tool_payload(root, "PreToolUse", "Edit", "s", "src/main.rs"),
            };
            for (form, copilot) in [&[][..], &[("COPILOT_CLI", "1")][..]]
                .into_iter()
                .enumerate()
            {
                let output = run_command(
                    root,
                    &format!("headwater hook {moment}"),
                    &payload,
                    &path_with_the_binary(),
                    &[],
                    copilot,
                );
                let line = line_of(&output, &format!("the verb: {what} at {moment}"));
                assert_eq!(line, entry[at * 2 + form].0, "the verb: {what} at {moment}");
            }
        }
        let _ = std::fs::remove_file(hooks.join("lib.local.sh"));

        // The step.
        let text_of = String::from_utf8_lossy(
            &std::fs::read(root.join(".headwater/taxonomy.yml")).expect("reads"),
        )
        .into_owned();
        let ported = source_line(&text_of);
        match expected {
            Stated(value) => assert_eq!(ported, SourceLine::Value(value.to_string()), "{what}"),
            NotPrinted => assert!(
                matches!(ported, SourceLine::Unquotable(_)),
                "{what}: {ported:?}"
            ),
            Absent => assert_eq!(ported, SourceLine::Absent, "{what}"),
        }
        let before = std::fs::read(root.join(".claude/settings.json")).expect("reads");
        for arguments in [
            &["init", "--harness", "--check"][..],
            &["init", "--harness"],
        ] {
            let output = headwater(root, arguments);
            let said = text(&output.stderr);
            assert_eq!(
                output.status.code(),
                Some(i32::from(!accepted)),
                "{what} under {arguments:?}: {said}"
            );
            if !accepted {
                assert!(said.contains("Nothing was written"), "{what}: {said}");
                assert!(
                    said.contains("`engine_source`") || said.contains("does not load"),
                    "{what}: {said}"
                );
            }
        }
        assert_eq!(
            std::fs::read(root.join(".claude/settings.json")).expect("reads"),
            before,
            "{what}"
        );
        // A row that an entry cannot print is one that the step refuses.
        assert!(expected != NotPrinted || !accepted, "{what}");
    }
}

/// The entry on `SessionStart` says one time that no engine was found, and the
/// three moments that run on each prompt, read and edit say nothing. With an
/// engine the entry prints nothing, with a `hook` verb or with none.
#[test]
fn a_session_with_no_engine_hears_of_it_at_the_start_and_at_no_prompt_or_read() {
    let scratch = an_adopter("session");
    let root = &scratch.0;
    let settings = new_settings(root);
    let command = command_of(&settings, "session");
    let empty = root.join("empty");
    std::fs::create_dir_all(&empty).expect("made");
    let start = format!(
        "{{\"session_id\":\"s\",\"hook_event_name\":\"SessionStart\",\"source\":\"startup\",\"cwd\":{}}}",
        quoted(&root.display().to_string())
    );

    // One line at the start, for the person and for the model.
    let output = run_command(root, &command, &start, &posix(&empty), &[], &[]);
    let line = line_of(&output, "the start");
    assert!(line.contains("no headwater engine was found"), "{line}");
    assert!(
        line.contains("the hooks of this session check nothing until an engine is installed"),
        "{line}"
    );
    let out = text(&output.stdout);
    assert_eq!(
        out,
        format!(
            "{{\"systemMessage\":\"{line}\",\"hookSpecificOutput\":{{\"hookEventName\":\"SessionStart\",\"additionalContext\":\"{line}\"}}}}\n"
        )
    );
    let copilot = run_command(
        root,
        &command,
        &start,
        &posix(&empty),
        &[],
        &[("COPILOT_CLI", "1")],
    );
    assert_eq!(
        text(&copilot.stdout),
        format!("{{\"additionalContext\":\"{line}\"}}\n")
    );

    // No line at a prompt, a read or the record of an edit.
    for moment in ["intent", "read", "touch"] {
        let payload = match moment {
            "intent" => prompt(root, "s", "change src/main.rs"),
            "read" => tool_payload(root, "PreToolUse", "Read", "s", "src/main.rs"),
            _ => tool_payload(root, "PreToolUse", "Edit", "s", "src/main.rs"),
        };
        for copilot in [&[][..], &[("COPILOT_CLI", "1")][..]] {
            let output = run_command(
                root,
                &command_of(&settings, moment),
                &payload,
                &posix(&empty),
                &[],
                copilot,
            );
            assert_eq!(output.status.code(), Some(0), "{moment}");
            assert!(output.stdout.is_empty(), "{moment}: {output:?}");
            assert!(output.stderr.is_empty(), "{moment}: {output:?}");
        }
    }

    // With an engine, nothing: this one, and one that has no `hook` verb and
    // answers 2 to each call, which the entry never makes.
    let output = run_command(root, &command, &start, &path_with_the_binary(), &[], &[]);
    assert_eq!(output.status.code(), Some(0));
    assert!(
        output.stdout.is_empty() && output.stderr.is_empty(),
        "{output:?}"
    );
    let hooks = root.join(".claude/hooks");
    std::fs::create_dir_all(&hooks).expect("made");
    let older = hooks.join("older");
    std::fs::write(&older, "#!/bin/sh\necho called >&2\nexit 2\n").expect("writes");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&older, std::fs::Permissions::from_mode(0o755)).expect("runs");
    }
    let layer = hooks.join("lib.local.sh");
    std::fs::write(
        &layer,
        format!("hw_engine() {{\n    printf '%s' '{}'\n}}\n", shell(&older)),
    )
    .expect("writes");
    let output = run_command(root, &command, &start, &no_engine(), &[], &[]);
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    assert!(
        output.stdout.is_empty() && output.stderr.is_empty(),
        "{output:?}"
    );

    // A lookup of the repository that finds none, and its own line.
    for option in ["", "set -eu\n"] {
        std::fs::write(
            &layer,
            format!("hw_engine() {{\n    return 1\n}}\nhw_no_engine_line() {{ printf 'a line of ours'; }}\n{option}"),
        )
        .expect("writes");
        let output = run_command(root, &command, &start, &path_with_the_binary(), &[], &[]);
        assert_eq!(output.status.code(), Some(0), "{output:?}");
        assert!(
            text(&output.stdout).contains("a line of ours"),
            "{output:?}"
        );
        std::fs::write(
            &layer,
            format!("hw_engine() {{\n    return 1\n}}\n{option}"),
        )
        .expect("writes");
        let output = run_command(root, &command, &start, &path_with_the_binary(), &[], &[]);
        assert_eq!(line_of(&output, option), line);
    }
}

/// Commit every file of `root`. `an_adopter` commits nothing, so each file
/// there is untracked, and git reports each one as changed.
fn commit(root: &Path) {
    git(root, &["add", "--all"]);
    git(
        root,
        &[
            "-c",
            "user.name=a case",
            "-c",
            "user.email=case@example.invalid",
            "commit",
            "--quiet",
            "--message",
            "the tree before the session",
        ],
    );
}

/// The work tree as the last commit left it.
fn restore(root: &Path) {
    git(root, &["reset", "--quiet", "--hard"]);
    git(root, &["clean", "--quiet", "-fd"]);
}

/// Run the `review` entry at the end of a turn of `session`.
fn review(root: &Path, session: &str, copilot: bool) -> Output {
    review_of(root, &stop_payload(root, session, false), copilot)
}

/// Run the `review` entry with `payload`.
fn review_of(root: &Path, payload: &str, copilot: bool) -> Output {
    let settings = new_settings(root);
    let environment: &[(&str, &str)] = if copilot {
        &[("COPILOT_CLI", "1")]
    } else {
        &[]
    };
    run_command(
        root,
        &command_of(&settings, "review"),
        payload,
        &path_with_the_binary(),
        &[],
        environment,
    )
}

/// One cell of the row `moment` in the table under "The output" of the
/// contract, up to the ` …` that stands for the text.
fn stated_form(moment: &str, copilot: bool) -> String {
    let page =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../docs/interfaces/headwater-hook.md");
    let page = std::fs::read_to_string(&page).expect("the contract reads");
    let section = page
        .split("### The output\n")
        .nth(1)
        .and_then(|rest| rest.split("\n### ").next())
        .expect("the section is there");
    let row = section
        .lines()
        .find(|line| line.starts_with(&format!("| {moment} |")))
        .unwrap_or_else(|| panic!("the table has a row `{moment}`"));
    let cells: Vec<&str> = row.trim_matches('|').split(" | ").map(str::trim).collect();
    let [_, claude, other] = cells[..] else {
        panic!("{row} has three cells")
    };
    let cell = if copilot { other } else { claude };
    let (open, _) = cell
        .trim_matches('`')
        .split_once(" …")
        .unwrap_or_else(|| panic!("{cell} holds a text"));
    open.to_string()
}

/// The text of an advisory of `review`, which stops nothing: exit status 0,
/// nothing on standard error, no block, and the form the contract states.
fn advisory(output: &Output, copilot: bool) -> String {
    let out = text(&output.stdout);
    assert_eq!(output.status.code(), Some(0), "{out}");
    assert!(output.stderr.is_empty(), "{}", text(&output.stderr));
    assert!(!out.contains("\"decision\""), "{out}");
    let open = stated_form("`review`, an advisory", copilot);
    assert!(
        out.starts_with(&open),
        "COPILOT_CLI {copilot}: the page states {open}, and the moment prints {out}"
    );
    assert_eq!(
        out.matches('\n').count(),
        1,
        "one object on one line: {out}"
    );
    out
}

/// A run of `review` that says nothing and stops nothing.
fn silent(output: &Output, what: &str) {
    assert_eq!(output.status.code(), Some(0), "{what}");
    assert!(output.stdout.is_empty(), "{what}: {}", text(&output.stdout));
    assert!(output.stderr.is_empty(), "{what}: {}", text(&output.stderr));
}

/// The decisive case of #2611. A session changes governed code through a shell
/// command, so no `touch` entry runs and no record of the session exists. The
/// review reads git, and names the file with the document that governs it.
#[test]
fn the_review_names_a_governed_file_that_changed_without_its_document() {
    let scratch = an_adopter("review-git");
    let root = &scratch.0;
    // With no commit there is no `HEAD`, and each file that git does not
    // ignore is new: the staged document, and the code that is not staged.
    git(root, &["add", "docs/answers/main.md"]);
    silent(&review(root, "no commit", false), "a tree with no commit");
    commit(root);
    silent(&review(root, "clean", false), "a tree with no change");

    std::fs::write(root.join("src/main.rs"), "fn main() { run() }\n").expect("writes");
    assert!(
        !root.join(".git/headwater-session").exists(),
        "no entry recorded a path"
    );
    for copilot in [false, true] {
        let out = advisory(&review(root, "shell", copilot), copilot);
        assert!(
            out.contains("src/main.rs — docs/answers/main.md"),
            "the document is beside the path: {out}"
        );
        assert!(!out.contains("src/other.rs"), "{out}");
    }
    // The advisory reads git and no member of the payload.
    let out = advisory(&review_of(root, "", false), false);
    assert!(out.contains("src/main.rs — docs/answers/main.md"), "{out}");
    // The harness already blocked this stop.
    silent(
        &review_of(root, &stop_payload(root, "again", true), false),
        "a stop that the harness already blocked",
    );

    // The document changed too, so the session already read it.
    let page = root.join("docs/answers/main.md");
    let body = std::fs::read_to_string(&page).expect("reads");
    std::fs::write(&page, format!("{body}\nIt calls `run`.\n")).expect("writes");
    for copilot in [false, true] {
        silent(&review(root, "both", copilot), "the document changed too");
    }

    // A file that no document governs.
    restore(root);
    std::fs::write(root.join("src/other.rs"), "fn other() { run() }\n").expect("writes");
    for copilot in [false, true] {
        silent(&review(root, "ungoverned", copilot), "an ungoverned file");
    }

    // The review of the repository replaces the whole moment.
    std::fs::write(root.join("src/main.rs"), "fn main() { run() }\n").expect("writes");
    advisory(&review(root, "before", false), false);
    std::fs::create_dir_all(root.join(".claude/hooks")).expect("made");
    std::fs::write(
        root.join(".claude/hooks/lib.local.sh"),
        "hw_local_review() {\n    return 0\n}\n",
    )
    .expect("writes");
    silent(
        &review(root, "replaced", false),
        "a review of the repository",
    );
}

/// The sentence that the advisory of the review adds when one of its lines
/// names a document that something replaced (#2790).
const LEAVE_THE_REPLACED: &str = "Leave a document that is marked as replaced as it is. Review its replacement instead, unless the mark says that it is not in force.";

/// An adopter whose taxonomy also declares a succession relation, committed
/// with `docs/answers/main.md` in the state `old`. Each of `others` is a file,
/// an identifier, a state and the block of its relations.
fn an_adopter_of_answers(label: &str, old: &str, others: &[(&str, &str, &str, &str)]) -> Scratch {
    an_adopter_of_answers_over(TAXONOMY, label, old, others)
}

/// [`an_adopter_of_answers`] over the package taxonomy `base`.
fn an_adopter_of_answers_over(
    base: &str,
    label: &str,
    old: &str,
    others: &[(&str, &str, &str, &str)],
) -> Scratch {
    let relations = "relations:\n";
    let taxonomy = base.replacen(
        &format!("\n{relations}"),
        &format!(
            "\n{relations}  supersedes:\n    family: succession\n    from: [answer]\n    to: [answer]\n    cardinality: many\n    created_by: author\n    on_target: {{set_state: superseded}}\n"
        ),
        1,
    );
    assert!(taxonomy.contains("supersedes:"));
    let scratch = an_adopter_with(label, &taxonomy);
    let root = &scratch.0;
    let state = |file: &str, state: &str| {
        let at = root.join("docs/answers").join(file);
        let body = std::fs::read_to_string(&at).expect("reads");
        assert_eq!(body.matches("status: current\n").count(), 1, "{body}");
        let body = body.replace("status: current\n", &format!("status: {state}\n"));
        std::fs::write(&at, body).expect("writes");
    };
    state("main.md", old);
    for (file, id, stands, relations) in others {
        answer(
            root,
            file,
            id,
            Some(&format!("what {id} says of the program")),
            relations,
        );
        state(file, stands);
    }
    succeeded(&headwater(root, &["generate"]), "`headwater generate`");
    succeeded(
        &headwater(root, &["check", "--strict"]),
        "`headwater check --strict` over the answers",
    );
    commit(root);
    scratch
}

/// The line of a review that names `document`, in any form of the output.
fn review_line(said: &str, document: &str) -> String {
    let said = said.replace("\\n", "\n");
    let named = format!(" — {document}");
    let lines: Vec<&str> = said.lines().filter(|line| line.contains(&named)).collect();
    assert_eq!(lines.len(), 1, "one line names {document}: {said}");
    lines[0].trim_end_matches(['"', '}']).to_string()
}

const REPLACES_AND_GOVERNS: &str =
    "relations:\n  supersedes:\n    - AC-A-0001\n  governs:\n    - src/main.rs\n";
const REPLACED_MARK: &str = "[superseded: replaced by AC-A-0002, docs/answers/next.md]";

/// The decisive case of #2790: two documents govern one file, and the second
/// replaces the first. The review lists both, marks the first with the text
/// that `headwater route` prints, and says to leave it as it is.
#[test]
fn the_review_marks_a_replaced_document_and_names_its_replacement() {
    let scratch = an_adopter_of_answers(
        "review-replaced",
        "superseded",
        &[("next.md", "AC-A-0002", "current", REPLACES_AND_GOVERNS)],
    );
    let root = &scratch.0;
    std::fs::write(root.join("src/main.rs"), "fn main() { run() }\n").expect("writes");

    let route = headwater(root, &["route", "--path", "src/main.rs"]);
    let route = text(&route.stdout);
    let words = route.split_whitespace().collect::<Vec<_>>().join(" ");
    assert!(words.contains(REPLACED_MARK), "{route}");

    let old = format!("  src/main.rs — docs/answers/main.md (AC-A-0001) {REPLACED_MARK}");
    let new = "  src/main.rs — docs/answers/next.md (AC-A-0002)";
    for copilot in [false, true] {
        let out = advisory(&review(root, "replaced", copilot), copilot);
        assert_eq!(review_line(&out, "docs/answers/main.md"), old, "{out}");
        assert_eq!(review_line(&out, "docs/answers/next.md"), new, "{out}");
        assert_eq!(out.matches(LEAVE_THE_REPLACED).count(), 1, "{out}");
    }

    // The check blocks the turn, and the model reads the same lines.
    let page = root.join("docs/answers/broken.md");
    answer(
        root,
        "broken.md",
        "AC-A-0003",
        Some("a page with a link that resolves to nothing"),
        "",
    );
    let body = std::fs::read_to_string(&page).expect("reads");
    std::fs::write(&page, format!("{body}\nSee [the other](gone.md).\n")).expect("writes");
    let session = root.join(".git/headwater-session/held");
    std::fs::create_dir_all(&session).expect("made");
    std::fs::write(session.join("touched"), "docs/answers/broken.md\n").expect("writes");
    for (copilot, status) in [(false, 2), (true, 0)] {
        let output = review(root, "held", copilot);
        assert_eq!(output.status.code(), Some(status));
        let said = text(&output.stdout) + &text(&output.stderr);
        assert!(said.contains("gone.md"), "the check blocks: {said}");
        assert_eq!(said.contains("\"decision\":\"block\""), copilot, "{said}");
        assert_eq!(review_line(&said, "docs/answers/main.md"), old, "{said}");
        assert_eq!(said.matches(LEAVE_THE_REPLACED).count(), 1, "{said}");
    }
}

/// The control of #2790: with each document live, the advisory is the text it
/// was before the mark, to the byte.
#[test]
fn the_review_of_live_documents_has_no_mark_and_no_added_sentence() {
    let scratch = an_adopter_of_answers(
        "review-live",
        "current",
        &[(
            "next.md",
            "AC-A-0002",
            "current",
            "relations:\n  governs:\n    - src/main.rs\n",
        )],
    );
    let root = &scratch.0;
    std::fs::write(root.join("src/main.rs"), "fn main() { run() }\n").expect("writes");
    let out = advisory(&review(root, "live", false), false);
    assert_eq!(
        out,
        "{\"systemMessage\":\"Headwater: a file changed that a document governs, and the document did not change. Read each document, and change it where the file made it false.\\n  src/main.rs — docs/answers/main.md (AC-A-0001)\\n  src/main.rs — docs/answers/next.md (AC-A-0002)\"}\n"
    );
}

/// The replacement does not always declare the files of the old document. The
/// review then lists the old one, marked, and is never silent.
#[test]
fn the_review_lists_a_replaced_document_that_alone_governs_the_file() {
    for (state, mark) in [
        ("current", REPLACED_MARK.to_string()),
        // Nothing live stands at the end of the chain.
        ("superseded", REPLACED_MARK.replace(']', ", not in force]")),
    ] {
        let scratch = an_adopter_of_answers(
            &format!("review-alone-{state}"),
            "superseded",
            &[(
                "next.md",
                "AC-A-0002",
                state,
                "relations:\n  supersedes:\n    - AC-A-0001\n",
            )],
        );
        let root = &scratch.0;
        std::fs::write(root.join("src/main.rs"), "fn main() { run() }\n").expect("writes");
        let out = advisory(&review(root, "alone", false), false);
        assert_eq!(
            review_line(&out, "docs/answers/main.md"),
            format!("  src/main.rs — docs/answers/main.md (AC-A-0001) {mark}"),
        );
        assert_eq!(out.matches(" — docs/answers/").count(), 1, "{out}");
        assert_eq!(out.matches(LEAVE_THE_REPLACED).count(), 1, "{out}");
    }
}

/// A document that nothing replaced gets its state and no added sentence: a
/// draft is still owed the change. A live document beside it gets no mark.
#[test]
fn the_review_marks_a_document_that_nothing_replaced_and_adds_no_sentence() {
    for state in ["draft", "superseded"] {
        let scratch = an_adopter_of_answers(
            &format!("review-unreplaced-{state}"),
            state,
            &[(
                "next.md",
                "AC-A-0002",
                "current",
                "relations:\n  governs:\n    - src/main.rs\n",
            )],
        );
        let root = &scratch.0;
        std::fs::write(root.join("src/main.rs"), "fn main() { run() }\n").expect("writes");
        let out = advisory(&review(root, "unreplaced", false), false);
        assert_eq!(
            review_line(&out, "docs/answers/main.md"),
            format!("  src/main.rs — docs/answers/main.md (AC-A-0001) [{state}: not live, and no replacement in force is named]"),
        );
        assert!(!review_line(&out, "docs/answers/next.md").contains('['));
        assert!(!out.contains(LEAVE_THE_REPLACED), "{out}");
    }
}

/// The added sentence speaks of the lines that are printed. A replaced
/// document whose every line is past the bound of 20 does not cause it, and
/// the count of the lines that the list does not name does not change.
#[test]
fn a_replaced_document_past_the_bound_of_the_review_adds_no_sentence() {
    let scratch = an_adopter_of_answers(
        "review-replaced-bound",
        "superseded",
        &[(
            "early.md",
            "AC-A-0002",
            "current",
            "relations:\n  supersedes:\n    - AC-A-0001\n  governs:\n    - src/*.rs\n",
        )],
    );
    let root = &scratch.0;
    let write = |count: usize| {
        for at in 0..count {
            std::fs::write(root.join(format!("src/f{at:02}.rs")), "fn f() {}\n").expect("writes");
        }
    };
    std::fs::write(root.join("src/main.rs"), "fn main() { run() }\n").expect("writes");

    // The live document has one line for each file and one for `main.rs`.
    write(18);
    let out = advisory(&review(root, "within", false), false);
    assert!(out.contains(" — docs/answers/main.md"), "{out}");
    assert_eq!(out.matches(LEAVE_THE_REPLACED).count(), 1, "{out}");
    assert!(!out.contains("more that this list"), "{out}");

    write(19);
    let out = advisory(&review(root, "past", false), false);
    assert_eq!(out.matches(" — docs/answers/early.md").count(), 20, "{out}");
    assert!(!out.contains("docs/answers/main.md"), "{out}");
    assert!(!out.contains(LEAVE_THE_REPLACED), "{out}");
    assert!(out.contains("and 1 more that this list"), "{out}");
}

/// The bound of 20 is on the lines that are printed, and not on the documents
/// that `route` names. Twenty documents that changed too stand before the
/// replaced one and print no line, so its line still has its name, its mark
/// and the added sentence.
#[test]
fn a_replaced_document_behind_twenty_changed_ones_keeps_its_mark() {
    let governs = "relations:\n  governs:\n    - src/main.rs\n";
    let changed: Vec<(String, String)> = (0..20)
        .map(|at| (format!("a{at:02}.md"), format!("AC-A-{:04}", at + 100)))
        .collect();
    let mut others: Vec<(&str, &str, &str, &str)> = changed
        .iter()
        .map(|(file, id)| (file.as_str(), id.as_str(), "current", governs))
        .collect();
    others.push((
        "next.md",
        "AC-A-0002",
        "current",
        "relations:\n  supersedes:\n    - AC-A-0001\n",
    ));
    let scratch = an_adopter_of_answers("review-replaced-behind", "superseded", &others);
    let root = &scratch.0;

    let route = headwater(root, &["route", "--json", "--path", "src/main.rs"]);
    let route = text(&route.stdout);
    let place = |file: &str| {
        let path = format!("\"path\":\"docs/answers/{file}\"");
        let route = route.replace("\": \"", "\":\"");
        route
            .find(&path)
            .unwrap_or_else(|| panic!("`route` names {file}: {route}"))
    };
    for (file, _) in &changed {
        assert!(place(file) < place("main.md"), "{file} stands first");
    }

    std::fs::write(root.join("src/main.rs"), "fn main() { run() }\n").expect("writes");
    for (file, _) in &changed {
        let at = root.join("docs/answers").join(file);
        let body = std::fs::read_to_string(&at).expect("reads");
        std::fs::write(&at, format!("{body}\nIt calls `run`.\n")).expect("writes");
    }
    let out = advisory(&review(root, "behind", false), false);
    assert_eq!(
        review_line(&out, "docs/answers/main.md"),
        format!("  src/main.rs — docs/answers/main.md (AC-A-0001) {REPLACED_MARK}")
    );
    assert_eq!(out.matches(" — docs/answers/").count(), 1, "{out}");
    assert_eq!(out.matches(LEAVE_THE_REPLACED).count(), 1, "{out}");
}

/// Two documents can replace one. The line names both, and the sentence is
/// there once.
#[test]
fn the_review_names_each_of_two_replacements() {
    let supersedes = "relations:\n  supersedes:\n    - AC-A-0001\n";
    let scratch = an_adopter_of_answers(
        "review-two-replacements",
        "superseded",
        &[
            ("next.md", "AC-A-0002", "current", supersedes),
            ("other.md", "AC-A-0003", "current", supersedes),
        ],
    );
    let root = &scratch.0;
    std::fs::write(root.join("src/main.rs"), "fn main() { run() }\n").expect("writes");
    let out = advisory(&review(root, "two", false), false);
    assert_eq!(
        review_line(&out, "docs/answers/main.md"),
        "  src/main.rs — docs/answers/main.md (AC-A-0001) [superseded: replaced by AC-A-0002, docs/answers/next.md; AC-A-0003, docs/answers/other.md]"
    );
    assert_eq!(out.matches(LEAVE_THE_REPLACED).count(), 1, "{out}");
}

/// The mark does not depend on the name: a replaced document whose kind gives
/// it no name has its path and its mark.
#[test]
fn the_review_marks_a_replaced_document_that_has_no_name() {
    let named = "    role: name\n    required: true\n";
    assert_eq!(TAXONOMY.matches(named).count(), 1);
    let scratch = an_adopter_of_answers_over(
        &TAXONOMY.replace(named, "    required: true\n"),
        "review-replaced-unnamed",
        "superseded",
        &[("next.md", "AC-A-0002", "current", REPLACES_AND_GOVERNS)],
    );
    let root = &scratch.0;
    std::fs::write(root.join("src/main.rs"), "fn main() { run() }\n").expect("writes");
    let out = advisory(&review(root, "unnamed", false), false);
    assert_eq!(
        review_line(&out, "docs/answers/main.md"),
        format!("  src/main.rs — docs/answers/main.md {REPLACED_MARK}")
    );
    assert_eq!(out.matches(LEAVE_THE_REPLACED).count(), 1, "{out}");
}

/// The sentence stands beside the count of the paths past the bound of 100.
#[test]
fn the_review_adds_the_sentence_when_it_did_not_ask_about_each_path() {
    let scratch = an_adopter_of_answers(
        "review-replaced-skipped",
        "superseded",
        &[("next.md", "AC-A-0002", "current", REPLACES_AND_GOVERNS)],
    );
    let root = &scratch.0;
    // Git reports the tracked file before the 101 new ones.
    std::fs::write(root.join("src/main.rs"), "fn main() { run() }\n").expect("writes");
    for at in 0..101 {
        std::fs::write(root.join(format!("src/n{at:03}.rs")), "fn n() {}\n").expect("writes");
    }
    let out = advisory(&review(root, "skipped", false), false);
    assert!(
        review_line(&out, "docs/answers/main.md").ends_with(REPLACED_MARK),
        "{out}"
    );
    assert_eq!(out.matches(LEAVE_THE_REPLACED).count(), 1, "{out}");
    assert!(
        out.contains("the review did not ask about 2 changed paths"),
        "{out}"
    );
}

/// A new link to a governed file makes `route` name the file, and the file did
/// not change. Its replaced document gets no line, so it causes no sentence,
/// neither for itself nor for the live document that `route` names after it.
#[cfg(unix)]
#[test]
fn a_replaced_document_of_a_file_that_only_a_link_reaches_adds_no_sentence() {
    let scratch = an_adopter_of_answers(
        "review-replaced-link",
        "superseded",
        &[(
            "next.md",
            "AC-A-0002",
            "current",
            "relations:\n  supersedes:\n    - AC-A-0001\n  governs:\n    - src/other.rs\n",
        )],
    );
    let root = &scratch.0;
    std::os::unix::fs::symlink("main.rs", root.join("src/link.rs")).expect("the link is made");
    std::fs::write(root.join("src/other.rs"), "fn other() { run() }\n").expect("writes");
    // The review asks about a recorded path first, so the replaced document
    // is the pointer before the live one.
    let session = root.join(".git/headwater-session/link");
    std::fs::create_dir_all(&session).expect("made");
    std::fs::write(session.join("touched"), "src/link.rs\n").expect("writes");
    let route = headwater(root, &["route", "--path", "src/link.rs"]);
    let route = text(&route.stdout);
    assert!(route.contains("docs/answers/main.md"), "{route}");
    let out = advisory(&review(root, "link", false), false);
    assert_eq!(
        review_line(&out, "docs/answers/next.md"),
        "  src/other.rs — docs/answers/next.md (AC-A-0002)"
    );
    assert!(!out.contains("docs/answers/main.md"), "{out}");
    assert!(!out.contains(LEAVE_THE_REPLACED), "{out}");
}

/// A document whose kind gives it no name gets its path alone, and no empty
/// brackets.
#[test]
fn the_review_names_a_document_with_no_name_by_its_path_alone() {
    let named = "    role: name\n    required: true\n";
    assert_eq!(TAXONOMY.matches(named).count(), 1);
    let scratch = an_adopter_with(
        "review-unnamed",
        &TAXONOMY.replace(named, "    required: true\n"),
    );
    let root = &scratch.0;
    commit(root);
    std::fs::write(root.join("src/main.rs"), "fn main() { run() }\n").expect("writes");
    let out = advisory(&review(root, "unnamed", false), false);
    assert_eq!(
        review_line(&out, "docs/answers/main.md"),
        "  src/main.rs — docs/answers/main.md",
        "{out}"
    );
}

/// The decisive case of #2649: a hook hands the engine a path whole. A file
/// whose name has a space is governed by one document, and the sibling whose
/// name is the text before the space is governed by another. The read hook
/// and the write hook name the first document and never the second. A write
/// of a new file with a space, which nothing governs and no tree holds, names
/// neither: no reading against the tree could decide that one.
#[test]
fn a_hook_reads_a_path_with_a_space_as_one_path_and_never_as_its_sibling() {
    // The adopter, with `src/**` as its governed scope, so that the write
    // hook has an account to give of a path that nothing governs.
    let resolver = "  code_path: {resolver: source-tree}\n";
    assert_eq!(TAXONOMY.matches(resolver).count(), 1);
    let scoped = TAXONOMY.replace(
        resolver,
        "  code_path:\n    resolver: source-tree\n    scope:\n      - src/**\n",
    );
    let scratch = an_adopter_with("spaced-path", &scoped);
    let root = &scratch.0;
    std::fs::write(root.join("src/a b.rs"), "fn a() {}\n").expect("writes");
    std::fs::write(root.join("src/a"), "a\n").expect("writes");
    answer(
        root,
        "spaced.md",
        "AC-A-0002",
        Some("the file whose name has a space"),
        "relations:\n  governs:\n    - to: \"src/a b.rs\"\n      verified_revision: sha256:0000\n",
    );
    answer(
        root,
        "sibling.md",
        "AC-A-0003",
        Some("the file whose name is the text before the space"),
        "relations:\n  governs:\n    - src/a\n",
    );
    succeeded(&headwater(root, &["generate"]), "`headwater generate`");
    succeeded(
        &headwater(root, &["check", "--strict"]),
        "`headwater check --strict` over the adopter",
    );
    let settings = new_settings(root);
    let run_at = |event: &str, moment: &str, tool: &str, path: &str| {
        let output = run_command(
            root,
            &command_of(&settings, moment),
            &tool_payload(root, event, tool, "spaced", path),
            &path_with_the_binary(),
            &[],
            &[],
        );
        assert_eq!(output.status.code(), Some(0), "{moment} of {path}");
        text(&output.stdout) + &text(&output.stderr)
    };
    let run = |moment: &str, tool: &str, path: &str| run_at("PreToolUse", moment, tool, path);
    let (spaced, sibling) = ("docs/answers/spaced.md", "docs/answers/sibling.md");
    for (moment, tool) in [("read", "Read"), ("write", "Write"), ("write", "Edit")] {
        let said = run(moment, tool, "src/a b.rs");
        assert!(said.contains(spaced), "{moment} {tool}: {said}");
        assert!(!said.contains(sibling), "{moment} {tool}: {said}");
        assert!(said.contains("`src/a b.rs`"), "{moment} {tool}: {said}");
    }
    // The sibling still gets its own document, so the fixture can tell them
    // apart in both directions.
    let said = run("read", "Read", "src/a");
    assert!(said.contains(sibling) && !said.contains(spaced), "{said}");
    // A new file: the tree holds no `src/a c.rs`, and nothing governs it.
    for (moment, tool) in [("read", "Read"), ("write", "Write")] {
        let said = run(moment, tool, "src/a c.rs");
        assert!(!said.contains(sibling), "{moment} {tool}: {said}");
        assert!(!said.contains(spaced), "{moment} {tool}: {said}");
    }
    // The write hook gives the account of the new file as one path in the
    // governed scope, and proposes the edge onto that path whole.
    let said = run("write", "Write", "src/a c.rs");
    assert!(
        said.contains("src/a c.rs is in the governed scope, and nothing governs it"),
        "{said}"
    );
    assert!(said.contains("- src/a c.rs"), "{said}");
    // After an edit, the suspect edge that is named is the edge onto the
    // path with the space. The sibling has no suspect edge, so a route that
    // read `src/a` would say nothing here.
    let said = run_at("PostToolUse", "write", "Edit", "src/a b.rs");
    assert!(
        said.contains(&format!(
            "the edge of {spaced} onto src/a b.rs (verified at sha256:0000"
        )),
        "{said}"
    );
    assert!(
        said.contains("this edit left 1 governing edge suspect: the edge")
            && said.contains(" reports it under relation.target.suspect."),
        "{said}"
    );
    // A space at the end of a name is part of the name: `src/a ` is not the
    // sibling `src/a`, and nothing governs it. Windows refuses such a name.
    if cfg!(not(windows)) {
        std::fs::write(root.join("src/a "), "a\n").expect("writes");
        for (moment, tool) in [("read", "Read"), ("write", "Write"), ("write", "Edit")] {
            let said = run(moment, tool, "src/a ");
            assert!(!said.contains(sibling), "{moment} {tool}: {said}");
            assert!(!said.contains(spaced), "{moment} {tool}: {said}");
        }
        let said = run("write", "Write", "src/a ");
        assert!(
            said.contains("src/a  is in the governed scope, and nothing governs it"),
            "{said}"
        );
        // A target written as this path is read as the sibling, so the hook
        // proposes no edge and says why (#2700).
        assert!(
            said.contains(
                "    no edge is proposed, because a target written as this path is read as src/a, which is another path"
            ) && said.contains("    a pattern that matches this path can govern it"),
            "{said}"
        );
        assert!(
            !said.contains("governs:") && !said.contains("- src/a "),
            "{said}"
        );
        // A target loses a last tab and a last non-breaking space too, so the
        // reason does not depend on which white space ends the name.
        for path in ["src/t\t", "src/t\u{a0}"] {
            std::fs::write(root.join(path), "t\n").expect("writes");
            let said = run("write", "Write", path);
            assert!(
                said.contains(
                    "    no edge is proposed, because a target written as this path is read as src/t, which is another path"
                ),
                "{path:?}: {said}"
            );
            assert!(!said.contains("governs:"), "{path:?}: {said}");
        }
        // The advice holds: a document that declares such a pattern governs
        // the path with the space, and not the sibling.
        answer(
            root,
            "pattern.md",
            "AC-A-0004",
            Some("the file whose name ends in a space"),
            "relations:\n  governs:\n    - \"src/a?\"\n",
        );
        succeeded(&headwater(root, &["generate"]), "`headwater generate`");
        let pattern = "docs/answers/pattern.md";
        let said = run("write", "Write", "src/a ");
        assert!(said.contains(pattern) && !said.contains(sibling), "{said}");
        let said = run("write", "Write", "src/a");
        assert!(said.contains(sibling) && !said.contains(pattern), "{said}");
    }
}

/// An adopter whose documents can cite each other, whose governed scope is
/// `src/**`, and that holds `edges` more documents. Each one cites
/// `docs/answers/main.md`, governs `src/main.rs` at a revision that it does
/// not have, and names a choice in its summary, a term of the one
/// purpose of the taxonomy. One document governs `edges`
/// files, each by its own path, and `edges` patterns.
#[cfg(unix)]
fn an_adopter_with_edges(label: &str, edges: usize) -> Scratch {
    let relations = "relations:\n";
    let resolver = "  code_path: {resolver: source-tree}\n";
    assert_eq!(TAXONOMY.matches(resolver).count(), 1);
    let taxonomy = TAXONOMY
        .replacen(
            &format!("\n{relations}"),
            &format!(
                "\n{relations}  cites:\n    family: association\n    from: [answer]\n    to: [answer]\n    cardinality: many\n    created_by: author\n"
            ),
            1,
        )
        .replace(
            resolver,
            "  code_path:\n    resolver: source-tree\n    scope:\n      - src/**\n",
        );
    assert!(taxonomy.contains("  cites:\n"));
    let scratch = an_adopter_with(label, &taxonomy);
    let root = &scratch.0;
    let mut governed = String::from("relations:\n  governs:\n");
    for at in 0..edges {
        answer(
            root,
            &format!("cites-{at}.md"),
            &format!("AC-A-{:04}", 100 + at),
            Some(&format!("what number {at} says of the choice")),
            "relations:\n  cites:\n    - AC-A-0001\n  governs:\n    - to: src/main.rs\n      verified_revision: sha256:0000\n",
        );
        // A term that half of the corpus holds separates nothing, so a route
        // reaches no document by it.
        for more in [1000, 2000] {
            let id = format!("AC-A-{:04}", more + at);
            answer(root, &format!("{id}.md"), &id, Some("no such word"), "");
        }
        let folder = root.join(format!("lib/many-{at}"));
        std::fs::create_dir_all(&folder).expect("made");
        std::fs::write(folder.join("a.rs"), "fn a() {}\n").expect("writes");
        std::fs::write(folder.join("b.rs"), "fn b() {}\n").expect("writes");
        std::fs::write(root.join(format!("lib/one-{at}.rs")), "fn c() {}\n").expect("writes");
        governed.push_str(&format!("    - lib/one-{at}.rs\n    - lib/many-{at}/**\n"));
    }
    answer(root, "many.md", "AC-A-0002", Some("the library"), &governed);
    std::fs::write(root.join("src/choice.rs"), "fn choice() {}\n").expect("writes");
    succeeded(&headwater(root, &["generate"]), "`headwater generate`");
    scratch
}

/// What the write moment prints for one path, and how many engine processes it
/// starts. The shipped text runs from two files, because the verb pins the
/// binary that it is, and here the pin is a program that adds one line to a
/// file for each call and then runs the binary.
#[cfg(unix)]
fn a_counted_write(root: &Path, event: &str, path: &str) -> (String, usize) {
    use std::os::unix::fs::PermissionsExt;
    let hooks = Path::new(env!("CARGO_MANIFEST_DIR")).join("harness/hooks");
    let counted = root.join(".git/counted");
    std::fs::create_dir_all(&counted).expect("made");
    for file in ["lib.sh", "write.sh"] {
        std::fs::copy(hooks.join(file), counted.join(file)).expect("copies");
    }
    let calls = counted.join("calls");
    std::fs::write(&calls, "").expect("writes");
    let shim = counted.join("shim");
    std::fs::write(
        &shim,
        format!(
            "#!/bin/sh\nprintf 'call %s\\n' \"$1\" >> '{}'\nexec '{}' \"$@\"\n",
            calls.display(),
            binary()
        ),
    )
    .expect("writes");
    std::fs::set_permissions(&shim, std::fs::Permissions::from_mode(0o755)).expect("runs");
    let output = run_command(
        root,
        &format!("sh '{}'", counted.join("write.sh").display()),
        &tool_payload(root, event, "Edit", "counted", path),
        &path_with_the_binary(),
        &[],
        &[("hw_engine_pin", &shim.display().to_string())],
    );
    assert_eq!(output.status.code(), Some(0), "{event} {path}: {output:?}");
    let said = text(&output.stdout);
    let advisory = match said.is_empty() {
        true => said,
        false => headwater_yaml::json::field(
            &said,
            &[
                "hookSpecificOutput".to_string(),
                "additionalContext".to_string(),
            ],
        )
        .unwrap_or_else(|| panic!("{event} {path}: {said}")),
    };
    let calls = std::fs::read_to_string(&calls).expect("reads");
    (advisory, calls.lines().count())
}

/// The decisive case of #2602. The write moment started five processes for
/// each edge, and each one parsed the whole document again, so its cost grew
/// with the square of the edges: 17 s of CPU at 345 edges. The count of the
/// processes is the ceiling, because it is the same on a slow machine. Each
/// case also asks that the output names every edge, because a reader that
/// dropped lines would hold the count.
#[cfg(unix)]
#[test]
fn the_write_moment_starts_the_same_number_of_engine_processes_for_three_edges_and_for_sixty() {
    /// The most engine processes one write moment starts, whatever it reads.
    const CEILING: usize = 16;
    let (few, many) = (3, 60);
    let small = an_adopter_with_edges("few-edges", few);
    let large = an_adopter_with_edges("many-edges", many);
    // Each case is an event, a path, and the texts it prints for edge `n`.
    type Named = fn(usize) -> Vec<String>;
    let cases: [(&str, &str, Named); 5] = [
        ("PreToolUse", "docs/answers/main.md", |n| {
            vec![format!("\n  docs/answers/cites-{n}.md (cites of)\n")]
        }),
        ("PreToolUse", "docs/answers/many.md", |n| {
            vec![
                format!("\n  lib/one-{n}.rs\n"),
                format!(
                    "\n  lib/many-{n}/** (2 files):\n    lib/many-{n}/a.rs\n    lib/many-{n}/b.rs\n"
                ),
            ]
        }),
        ("PreToolUse", "src/main.rs", |n| {
            vec![format!(
                "\n  docs/answers/cites-{n}.md (AC-A-{:04}) — what number {n} says of the choice\n",
                100 + n
            )]
        }),
        ("PostToolUse", "src/main.rs", |n| {
            vec![format!(
                "the edge of docs/answers/cites-{n}.md onto src/main.rs (verified at sha256:0000, now at sha256:"
            )]
        }),
        // The route bounds how many documents the terms of a path reach, so
        // this case asks for no edge and holds the block and the count.
        ("PreToolUse", "src/choice.rs", |_| {
            vec!["The route reached these documents by the terms of the path".to_string()]
        }),
    ];
    for (event, path, named) in cases {
        let (said_few, calls_few) = a_counted_write(&small.0, event, path);
        let (said_many, calls_many) = a_counted_write(&large.0, event, path);
        for (said, edges) in [(&said_few, few), (&said_many, many)] {
            for text in (0..edges).flat_map(named) {
                assert!(
                    said.contains(&text),
                    "{event} {path}: no `{text}` in {said}"
                );
            }
        }
        if event == "PostToolUse" {
            let opens =
                format!("Headwater: this edit left {many} governing edges suspect: the edge");
            assert!(said_many.starts_with(&opens), "{said_many}");
            // The edges are apart by a comma, and nothing else is between two.
            let between = said_many
                .matches(", the edge of docs/answers/cites-")
                .count();
            assert_eq!(between, many - 1, "{said_many}");
            let ends = ". `headwater check` reports each one under relation.target.suspect.";
            assert!(said_many.ends_with(ends), "{said_many}");
        }
        assert!(calls_few > 3, "{event} {path}: {calls_few} calls counted");
        assert_eq!(
            calls_few, calls_many,
            "{event} {path}: the processes for {few} edges and for {many}"
        );
        assert!(calls_many <= CEILING, "{event} {path}: {calls_many} calls");
    }
}

/// What a document governs, line for line: a path as it is, a pattern with the
/// files it matched, and a pattern past the bound of 20 with its count alone.
/// The heading counts each file one time, where two patterns reach it.
#[test]
fn the_write_moment_lists_each_file_of_a_pattern_up_to_the_bound() {
    let scratch = an_adopter("governed-patterns");
    let root = &scratch.0;
    for (folder, files) in [("at", 20), ("past", 21), ("one", 1)] {
        std::fs::create_dir_all(root.join("lib").join(folder)).expect("made");
        for at in 0..files {
            let file = format!("lib/{folder}/f{at:02}.rs");
            std::fs::write(root.join(file), "fn f() {}\n").expect("writes");
        }
    }
    answer(
        root,
        "patterns.md",
        "AC-A-0002",
        Some("the library"),
        "relations:\n  governs:\n    - lib/past/**\n    - lib/past/f00.rs\n    - lib/at/**\n    - lib/one/*\n",
    );
    succeeded(&headwater(root, &["generate"]), "`headwater generate`");
    let output = run_command(
        root,
        &command_of(&new_settings(root), "write"),
        &tool_payload(
            root,
            "PreToolUse",
            "Edit",
            "governed",
            "docs/answers/patterns.md",
        ),
        &path_with_the_binary(),
        &[],
        &[],
    );
    let said = headwater_yaml::json::field(
        &text(&output.stdout),
        &[
            "hookSpecificOutput".to_string(),
            "additionalContext".to_string(),
        ],
    )
    .expect("the advisory reads");
    let listed: String = (0..20)
        .map(|at| format!("    lib/at/f{at:02}.rs\n"))
        .collect();
    let expected = format!(
        "\n\nIt governs these code paths (42):\n  lib/past/** (21 files, not listed past 20)\n  lib/past/f00.rs\n  lib/at/** (20 files):\n{listed}  lib/one/* (1 file):\n    lib/one/f00.rs\n\nThis is advisory."
    );
    assert!(said.contains(&expected), "{said}");
}

/// The write moment and the read moment give the pointer of a replaced
/// document its mark, and give a live one none.
#[test]
fn the_write_and_the_read_moment_mark_a_replaced_document() {
    let scratch = an_adopter_of_answers(
        "moments-replaced",
        "superseded",
        &[("next.md", "AC-A-0002", "current", REPLACES_AND_GOVERNS)],
    );
    let root = &scratch.0;
    let settings = new_settings(root);
    for moment in ["read", "write"] {
        let output = run_command(
            root,
            &command_of(&settings, moment),
            &tool_payload(root, "PreToolUse", "Edit", "marked", "src/main.rs"),
            &path_with_the_binary(),
            &[],
            &[],
        );
        let said = text(&output.stdout).replace("\\n", "\n");
        let line = |file: &str| {
            let opens = format!("  docs/answers/{file} (");
            let lines: Vec<&str> = said.lines().filter(|l| l.starts_with(&opens)).collect();
            assert_eq!(lines.len(), 1, "{moment} {file}: {said}");
            lines[0].to_string()
        };
        assert!(line("main.md").ends_with(REPLACED_MARK), "{moment}: {said}");
        assert!(!line("next.md").contains('['), "{moment}: {said}");
    }
}

/// A shelf that declares `comment:` types a file of another extension as a
/// document (HW-DR-0149), so the write moment gives that file the same two
/// lists as a Markdown one.
#[test]
fn the_write_moment_lists_the_edges_of_a_document_that_is_not_markdown() {
    let taxonomy = TAXONOMY
        .replacen(
            "\nrelations:\n",
            "\nrelations:\n  cites:\n    family: association\n    from: [answer]\n    to: [answer]\n    cardinality: many\n    created_by: author\n",
            1,
        )
        .replacen(
            "\nshelves:\n",
            "\nshelves:\n  scenarios:\n    path: docs/scenarios/**\n    homogeneous: true\n    kind: answer\n    comment: hash\n",
            1,
        );
    assert!(taxonomy.contains("  cites:\n") && taxonomy.contains("comment: hash\n"));
    let scratch = an_adopter_with("comment-header", &taxonomy);
    let root = &scratch.0;
    std::fs::create_dir_all(root.join("docs/scenarios")).expect("made");
    std::fs::write(
        root.join("docs/scenarios/login.feature"),
        "# ---\n# id: AC-A-0002\n# title: AC-A-0002\n# status: current\n# summary: how a person logs in\n# relations:\n#   governs:\n#     - src/other.rs\n# ---\nFeature: login\n",
    )
    .expect("writes");
    std::fs::write(
        root.join(".headwater/ids/answer_id/AC-A-0002"),
        "docs/scenarios/login.feature\n",
    )
    .expect("the claim writes");
    answer(
        root,
        "citer.md",
        "AC-A-0003",
        Some("a page that cites the scenario"),
        "relations:\n  cites:\n    - AC-A-0002\n",
    );
    succeeded(&headwater(root, &["generate"]), "`headwater generate`");
    let output = run_command(
        root,
        &command_of(&new_settings(root), "write"),
        &tool_payload(
            root,
            "PreToolUse",
            "Edit",
            "scenario",
            "docs/scenarios/login.feature",
        ),
        &path_with_the_binary(),
        &[],
        &[],
    );
    let said = text(&output.stdout).replace("\\n", "\n");
    let lists = "\n\nIt governs these code paths (1):\n  src/other.rs\n\nThese documents declare an edge onto it (1):\n  docs/answers/citer.md (cites of)\n\nThis is advisory.";
    assert!(said.contains(lists), "{said}");
}

/// The reader of `json list` in the hooks puts back each character that a
/// line of it writes as an escape, and adds no meaning to any other one: `&`
/// and `\` are the two that a replacement of `awk` reads, and `%` is the one
/// that `printf` reads.
#[test]
fn the_write_moment_prints_a_summary_character_for_character() {
    let scratch = an_adopter("odd-summary");
    let root = &scratch.0;
    let odd = r#"a\\b \\n \\\\t \"q\" & \\& %s 100% — 🚀 'x' `y` $z \r CR"#;
    answer(
        root,
        "a-odd.md",
        "AC-A-0002",
        Some(&format!("{odd}\\tTAB\\nLINE\\n\\n")),
        "relations:\n  governs:\n    - src/main.rs\n",
    );
    succeeded(&headwater(root, &["generate"]), "`headwater generate`");
    let settings = new_settings(root);
    for moment in ["read", "write"] {
        let output = run_command(
            root,
            &command_of(&settings, moment),
            &tool_payload(root, "PreToolUse", "Edit", "odd", "src/main.rs"),
            &path_with_the_binary(),
            &[],
            &[],
        );
        let said = headwater_yaml::json::field(
            &text(&output.stdout),
            &[
                "hookSpecificOutput".to_string(),
                "additionalContext".to_string(),
            ],
        )
        .expect("the advisory reads");
        let plain = odd
            .replace("\\\"", "\"")
            .replace("\\r CR", "\r CR")
            .replace("\\\\", "\\");
        // The newlines at the end of a value go, as `$(...)` drops them.
        assert!(
            said.contains(&format!(
                "(AC-A-0002) — {plain}\tTAB\nLINE\n  docs/answers/main.md"
            )),
            "{moment}: {said}"
        );
    }
}

/// [`an_adopter`] with two more answers and a commit: one governs each entry
/// under `lib/` by a pattern, and one is a second document over `src/main.rs`.
fn a_committed_adopter(label: &str) -> Scratch {
    let scratch = an_adopter(label);
    let root = &scratch.0;
    std::fs::create_dir_all(root.join("lib")).expect("made");
    std::fs::write(root.join("lib/a.rs"), "fn a() {}\n").expect("writes");
    std::fs::write(root.join("lib/b.rs"), "fn b() {}\n").expect("writes");
    answer(
        root,
        "wild.md",
        "AC-A-0002",
        Some("each file of the library"),
        "relations:\n  governs:\n    - lib/**\n",
    );
    answer(
        root,
        "second.md",
        "AC-A-0003",
        Some("main is also where the arguments are read"),
        "relations:\n  governs:\n    - src/main.rs\n",
    );
    // Paths that a sentence would not hold as they are: as a word of a task,
    // each would lose the punctuation at its ends. The review gives each one
    // to `route` whole, with `--path` (#2649).
    // `_lib/a.rs` is the twin of `lib/a.rs`, and no document governs it.
    for at in ["__tests__", "_lib"] {
        std::fs::create_dir_all(root.join(at)).expect("made");
    }
    std::fs::write(root.join("_config.yml"), "a: 1\n").expect("writes");
    // Each part of this path is one character, so a route for it has no term.
    std::fs::write(root.join("x.c"), "int x;\n").expect("writes");
    std::fs::write(root.join("@app.ts"), "export {};\n").expect("writes");
    std::fs::write(root.join("__tests__/a.js"), "test();\n").expect("writes");
    std::fs::write(root.join("_lib/a.rs"), "fn a() {}\n").expect("writes");
    // A name that a task would read as `lib/a.rs` once this file is gone.
    std::fs::write(root.join("lib/a.rs's"), "fn a() {}\n").expect("writes");
    answer(
        root,
        "odd.md",
        "AC-A-0004",
        Some("the configuration, the tests and the application"),
        "relations:\n  governs:\n    - _config.yml\n    - x.c\n    - __tests__/**\n    - \"@app.ts\"\n",
    );
    succeeded(&headwater(root, &["generate"]), "`headwater generate`");
    succeeded(
        &headwater(root, &["check", "--strict"]),
        "`headwater check --strict` over the adopter",
    );
    commit(root);
    scratch
}

/// Run the `intent` entry for one prompt of `session`, with `words` as the
/// prompt. It never blocks a prompt and it prints nothing on standard error.
fn intent(root: &Path, session: &str, words: &str) -> Output {
    let settings = new_settings(root);
    let output = run_command(
        root,
        &command_of(&settings, "intent"),
        &prompt(root, session, words),
        &path_with_the_binary(),
        &[],
        &[],
    );
    assert_eq!(output.status.code(), Some(0), "{}", text(&output.stdout));
    assert!(output.stderr.is_empty(), "{}", text(&output.stderr));
    output
}

/// The object name of the commit that `HEAD` names in `root`.
fn head_of(root: &Path) -> String {
    let output = std::process::Command::new("git")
        .args(["rev-parse", "--verify", "HEAD"])
        .current_dir(root)
        .output()
        .expect("git runs");
    succeeded(&output, "git rev-parse HEAD");
    text(&output.stdout).trim().to_string()
}

/// The decisive case of #2652. A session changes governed code through a shell
/// command and commits it before the stop, so git reports no change against
/// `HEAD` and no `touch` entry ran. The `intent` entry recorded the commit
/// that `HEAD` named at the first prompt, the review reads the changed set
/// against that commit, and it names the file with the document that governs
/// it.
#[test]
fn the_review_names_a_governed_file_that_the_session_committed() {
    let scratch = a_committed_adopter("review-committed");
    let root = &scratch.0;
    let wild = "docs/answers/wild.md";
    let record = root.join(".git/headwater-session/told/base");
    let before = head_of(root);

    intent(root, "told", "what is next");
    assert_eq!(
        std::fs::read_to_string(&record).expect("the base is recorded"),
        format!("{before}\n")
    );

    // A plain write, so no `touch` entry runs, and then a commit.
    std::fs::write(root.join("lib/a.rs"), "fn a() { b() }\n").expect("writes");
    commit(root);
    assert_ne!(head_of(root), before);
    let out = advisory(&review(root, "told", false), false);
    assert!(out.contains(&format!("lib/a.rs — {wild}")), "{out}");
    assert_eq!(out.matches(" — ").count(), 1, "{out}");

    // A session with no record reads against `HEAD`, as before. So the line
    // above came from the record and from nothing else.
    silent(
        &review(root, "untold", false),
        "a session that recorded no base",
    );
    assert!(!root.join(".git/headwater-session/untold").exists());

    // A later prompt of the session does not move the base.
    intent(root, "told", "and then");
    assert_eq!(
        std::fs::read_to_string(&record).expect("reads"),
        format!("{before}\n")
    );
    let out = advisory(&review(root, "told", false), false);
    assert!(out.contains(&format!("lib/a.rs — {wild}")), "{out}");

    // A record that names no commit of this repository says that nobody
    // observed the start of the session. The review reads against `HEAD`
    // then: it is silent, it exits 0 and it writes nothing on standard error.
    // It never reads such a record as "nothing changed": a change that is
    // not committed still gets its line, and the committed one gets none.
    let short = &before[..12];
    let upper = before.to_uppercase();
    let padded = format!(" {before}");
    // The name of a tree is an object of this repository and no commit. It
    // is the tree of the base, so a diff against it would name `lib/a.rs`.
    let tree = {
        let output = std::process::Command::new("git")
            .args(["rev-parse", "--verify", &format!("{before}^{{tree}}")])
            .current_dir(root)
            .output()
            .expect("git runs");
        succeeded(&output, "git rev-parse <base>^{tree}");
        text(&output.stdout)
    };
    for (what, value) in [
        ("an empty record", ""),
        ("an empty line", "\n"),
        (
            "a commit that is not here",
            "0123456789abcdef0123456789abcdef01234567\n",
        ),
        ("text that is no revision", "not a revision\n"),
        ("the name of a ref", "HEAD\n"),
        ("an expression over a ref", "HEAD~1\n"),
        ("an option", "--cached\n"),
        ("an abbreviated name", short),
        ("a name in upper case", upper.as_str()),
        ("a name after a space", padded.as_str()),
        ("the name of a tree", tree.as_str()),
    ] {
        std::fs::write(&record, value).expect("writes");
        silent(&review(root, "told", false), what);
        std::fs::write(root.join("lib/b.rs"), "fn b() { a() }\n").expect("writes");
        let out = advisory(&review(root, "told", false), false);
        assert!(out.contains(&format!("lib/b.rs — {wild}")), "{what}: {out}");
        assert_eq!(out.matches(" — ").count(), 1, "{what}: {out}");
        restore(root);
    }
    // With no record at all the review is silent too, and it writes none.
    std::fs::remove_file(&record).expect("removes");
    silent(&review(root, "told", false), "a record that is gone");
    assert!(!record.exists());
    // The record as `intent` wrote it gives the line again. A record with no
    // line end is read too.
    for value in [format!("{before}\n"), before.clone()] {
        std::fs::write(&record, value).expect("writes");
        let out = advisory(&review(root, "told", false), false);
        assert!(out.contains(&format!("lib/a.rs — {wild}")), "{out}");
    }

    // An uncommitted change after the commit is in the same set, once.
    std::fs::write(root.join("lib/b.rs"), "fn b() { a() }\n").expect("writes");
    let out = advisory(&review(root, "told", false), false);
    assert!(out.contains(&format!("lib/a.rs — {wild}")), "{out}");
    assert!(out.contains(&format!("lib/b.rs — {wild}")), "{out}");
    assert_eq!(out.matches(" — ").count(), 2, "{out}");
    restore(root);

    // The governing document changed in the same session, in a commit of its
    // own, so the change reached it and the review says nothing.
    let page = root.join(wild);
    let body = std::fs::read_to_string(&page).expect("reads");
    std::fs::write(&page, format!("{body}\nIt calls `b`.\n")).expect("writes");
    commit(root);
    silent(
        &review(root, "told", false),
        "a document committed in the session",
    );

    // A file that the session committed and then removed in a second commit
    // is a deleted path against the base, and the pattern governs it.
    intent(root, "removes", "remove it");
    std::fs::remove_file(root.join("lib/b.rs")).expect("removes");
    commit(root);
    let out = advisory(&review(root, "removes", false), false);
    assert!(out.contains(&format!("lib/b.rs — {wild}")), "{out}");
    assert_eq!(out.matches(" — ").count(), 1, "{out}");
    // The first session still reads from its own base, where the document
    // changed too.
    silent(&review(root, "told", false), "the first session");
}

/// The base is recorded before `intent` decides whether the prompt is a task,
/// and a payload that names no session records nothing (#2652).
#[test]
fn intent_records_the_base_for_every_prompt_that_names_a_session() {
    let scratch = a_committed_adopter("intent-base");
    let root = &scratch.0;
    let sessions = root.join(".git/headwater-session");
    let head = head_of(root);

    // The closing report of an agent is no task, and it is a prompt.
    let output = intent(
        root,
        "report",
        "<task-notification>done</task-notification>",
    );
    assert!(output.stdout.is_empty(), "{}", text(&output.stdout));
    assert_eq!(
        std::fs::read_to_string(sessions.join("report/base")).expect("recorded"),
        format!("{head}\n")
    );
    // The record changes nothing that `intent` prints.
    let first = intent(root, "prints", "change src/main.rs");
    let second = intent(root, "prints", "change src/main.rs");
    assert!(!first.stdout.is_empty());
    assert_eq!(text(&first.stdout), text(&second.stdout));

    // No session, no record.
    let settings = new_settings(root);
    let payload = format!(
        "{{\"hook_event_name\":\"UserPromptSubmit\",\"cwd\":{},\"prompt\":\"what is next\"}}",
        quoted(&root.display().to_string())
    );
    let output = run_command(
        root,
        &command_of(&settings, "intent"),
        &payload,
        &path_with_the_binary(),
        &[],
        &[],
    );
    assert_eq!(output.status.code(), Some(0));
    assert!(output.stderr.is_empty(), "{}", text(&output.stderr));
    let mut recorded: Vec<String> = std::fs::read_dir(&sessions)
        .expect("reads")
        .map(|entry| {
            entry
                .expect("an entry")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    recorded.sort();
    assert_eq!(recorded, ["prints", "report"]);

    // A directory that `intent` cannot write changes nothing that it prints.
    std::fs::write(sessions.join("blocked"), "a file where a directory goes\n").expect("writes");
    let output = intent(root, "blocked", "change src/main.rs");
    assert_eq!(text(&output.stdout), text(&first.stdout));
}

/// Each linked work tree has a `HEAD` of its own, so it has a base of its own
/// (#2652). A session that starts in the main work tree and moves to a linked
/// one reads there against the base that it recorded there, and against
/// `HEAD` where it recorded none. It never reads the commits between the two
/// work trees as its own change.
#[test]
fn a_linked_work_tree_has_a_base_of_its_own() {
    let scratch = a_committed_adopter("review-work-tree");
    let root = &scratch.0;
    let wild = "docs/answers/wild.md";
    let sessions = root.join(".git/headwater-session/moves");

    intent(root, "moves", "what is next");
    let main_base = head_of(root);
    // The main work tree moves on, and a linked one starts from there.
    std::fs::write(root.join("lib/b.rs"), "fn b() { a() }\n").expect("writes");
    commit(root);
    let side = Scratch::new("review-work-tree-side");
    let linked = &side.0;
    git(
        root,
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            "side",
            &linked.display().to_string(),
        ],
    );
    let name = linked
        .file_name()
        .expect("a name")
        .to_string_lossy()
        .into_owned();

    // No moment that records a base ran in the linked work tree yet: the
    // review there reads against `HEAD`, and `lib/b.rs` is no change of this
    // work tree. The review records no base itself.
    silent(
        &review(linked, "moves", false),
        "a linked work tree where no moment recorded a base",
    );
    assert!(!sessions.join(format!("base.{name}")).exists());
    intent(linked, "moves", "and here");
    assert_eq!(
        std::fs::read_to_string(sessions.join(format!("base.{name}"))).expect("recorded"),
        format!("{}\n", head_of(linked))
    );
    assert_eq!(
        std::fs::read_to_string(sessions.join("base")).expect("reads"),
        format!("{main_base}\n")
    );
    std::fs::write(linked.join("lib/a.rs"), "fn a() { b() }\n").expect("writes");
    commit(linked);
    let out = advisory(&review(linked, "moves", false), false);
    assert!(out.contains(&format!("lib/a.rs — {wild}")), "{out}");
    assert_eq!(out.matches(" — ").count(), 1, "{out}");
    // The main work tree still reads from its own base.
    let out = advisory(&review(root, "moves", false), false);
    assert!(out.contains(&format!("lib/b.rs — {wild}")), "{out}");
    assert_eq!(out.matches(" — ").count(), 1, "{out}");
    git(
        root,
        &[
            "worktree",
            "remove",
            "--force",
            &linked.display().to_string(),
        ],
    );
}

/// A linked work tree that is removed and made again under one name is another
/// work tree (#2757). The record of the first one is no base of the second:
/// the review would read each commit between the two as a change of the
/// session. A record of the work tree that is there still does not move.
#[test]
fn a_work_tree_made_again_under_one_name_gets_a_new_base() {
    let scratch = a_committed_adopter("review-made-again");
    let root = &scratch.0;
    let side = Scratch::new("review-made-again-side");
    let linked = &side.0;
    let at = linked.display().to_string();
    let add = || git(root, &["worktree", "add", "--quiet", "--detach", &at]);
    let read = || {
        let payload = tool_payload(linked, "PreToolUse", "Read", "again", "lib/a.rs");
        before_a_tool(root, "read", &payload);
    };
    let name = linked
        .file_name()
        .expect("a name")
        .to_string_lossy()
        .into_owned();
    let record = root.join(format!(".git/headwater-session/again/base.{name}"));
    let recorded = || std::fs::read_to_string(&record).ok();

    intent(root, "again", "what is next");
    add();
    let first = format!("{}\n", head_of(linked));
    read();
    assert_eq!(recorded(), Some(first.clone()));
    // A commit in the work tree that is there moves nothing.
    std::fs::write(linked.join("lib/a.rs"), "fn a() { b() }\n").expect("writes");
    commit(linked);
    read();
    assert_eq!(recorded(), Some(first.clone()));
    let stop = stop_payload(linked, "again", false);
    let out = advisory(&review_of(root, &stop, false), false);
    assert!(out.contains("lib/a.rs — docs/answers/wild.md"), "{out}");

    git(root, &["worktree", "remove", "--force", &at]);
    std::fs::write(root.join("lib/b.rs"), "fn b() { a() }\n").expect("writes");
    commit(root);
    // Some shells compare whole seconds, and this case is faster than one.
    let earlier = std::time::SystemTime::now() - std::time::Duration::from_secs(60);
    std::fs::File::options()
        .write(true)
        .open(&record)
        .and_then(|file| file.set_modified(earlier))
        .expect("the record gets an earlier time");
    add();
    let second = format!("{}\n", head_of(linked));
    assert_ne!(first, second);
    assert_eq!(recorded(), Some(first.clone()));

    // No moment ran in the new work tree, so the review reads against `HEAD`.
    silent(
        &review_of(root, &stop, false),
        "a work tree made again where no moment recorded a base",
    );
    read();
    assert_eq!(recorded(), Some(second.clone()));
    std::fs::write(linked.join("lib/a.rs"), "fn a() { c() }\n").expect("writes");
    commit(linked);
    read();
    assert_eq!(recorded(), Some(second));
    let out = advisory(&review_of(root, &stop, false), false);
    assert!(out.contains("lib/a.rs — docs/answers/wild.md"), "{out}");
    assert_eq!(out.matches(" — ").count(), 1, "{out}");
    // The base of the main work tree is not touched by any of it.
    assert_eq!(
        std::fs::read_to_string(root.join(".git/headwater-session/again/base")).expect("reads"),
        first
    );
    git(root, &["worktree", "remove", "--force", &at]);
}

/// A linked work tree that git moves is the same work tree, so its record
/// stays (#2757). `git worktree move` writes the `gitdir` file of the work
/// tree again and leaves `commondir` alone, and the age of a record is read
/// against `commondir`.
#[test]
fn a_work_tree_that_git_moves_keeps_its_base() {
    let scratch = a_committed_adopter("review-moved");
    let root = &scratch.0;
    let side = Scratch::new("review-moved-side");
    let linked = &side.0;
    let target = Scratch::new("review-moved-to");
    let moved = target.0.join("to");
    let at = linked.display().to_string();
    let to = moved.display().to_string();
    git(root, &["worktree", "add", "--quiet", "--detach", &at]);
    let name = linked
        .file_name()
        .expect("a name")
        .to_string_lossy()
        .into_owned();
    let admin = root.join(".git/worktrees").join(&name);
    let record = root.join(format!(".git/headwater-session/moved/base.{name}"));
    let read = |tree: &Path| {
        let payload = tool_payload(tree, "PreToolUse", "Read", "moved", "lib/a.rs");
        before_a_tool(root, "read", &payload);
    };

    read(linked);
    let first = format!("{}\n", head_of(linked));
    assert_eq!(std::fs::read_to_string(&record).ok(), Some(first.clone()));
    std::fs::write(linked.join("lib/a.rs"), "fn a() { b() }\n").expect("writes");
    commit(linked);

    // The work tree is older than its record, and the record is older than
    // the move, each by more than the second that some shells compare.
    let now = std::time::SystemTime::now();
    let earlier = |path: &Path, seconds: u64| {
        std::fs::File::options()
            .write(true)
            .open(path)
            .and_then(|file| file.set_modified(now - std::time::Duration::from_secs(seconds)))
            .expect("the file gets an earlier time");
    };
    earlier(&admin.join("commondir"), 120);
    earlier(&admin.join("gitdir"), 120);
    earlier(&record, 60);
    git(root, &["worktree", "move", &at, &to]);

    read(&moved);
    assert_ne!(first, format!("{}\n", head_of(&moved)));
    assert_eq!(std::fs::read_to_string(&record).ok(), Some(first));
    git(root, &["worktree", "remove", "--force", &to]);
}

/// Run the `read` or the `touch` entry with `payload`. Neither one blocks a
/// tool call, and neither prints anything on standard error.
fn before_a_tool(root: &Path, moment: &str, payload: &str) -> String {
    let settings = new_settings(root);
    let output = run_command(
        root,
        &command_of(&settings, moment),
        payload,
        &path_with_the_binary(),
        &[],
        &[],
    );
    assert_eq!(output.status.code(), Some(0), "{moment}");
    assert!(output.stderr.is_empty(), "{}", text(&output.stderr));
    text(&output.stdout)
}

/// The decisive case of #2715. A session sends its one prompt in the main work
/// tree, enters a linked one, and commits a governed file there. No `intent`
/// runs in the linked work tree, so the first `read` or `touch` there records
/// the base, and the review names the file. Each moment has a session of its
/// own, because the first one that records hides a second one that does not.
/// Each entry starts in the main work tree, as a harness starts it, so the
/// `cwd` of the payload alone names the linked one.
#[test]
fn a_work_tree_that_the_session_enters_after_its_prompt_has_a_base() {
    let scratch = a_committed_adopter("review-entered");
    let root = &scratch.0;
    let outside = root.join("lib/a.rs").display().to_string();
    // A `touch` puts its path in the changed set, so no `touch` here names
    // the file that is committed: the line can come from the base alone. A
    // path outside the work tree records the base too, and so does a path that
    // no document governs. The empty path stands for an empty `tool_input`.
    let cases = [
        ("read", "Read", "lib/a.rs"),
        ("read", "Read", outside.as_str()),
        ("read", "Read", "_lib/a.rs"),
        ("touch", "Edit", "_lib/a.rs"),
        ("touch", "Write", outside.as_str()),
        ("touch", "Write", ""),
    ];
    let main_base = head_of(root);
    for at in 0..cases.len() {
        intent(root, &format!("enters-{at}"), "what is next");
    }
    // The main work tree moves on, and the linked one starts from there.
    std::fs::write(root.join("lib/b.rs"), "fn b() { a() }\n").expect("writes");
    commit(root);
    let side = Scratch::new("review-entered-side");
    let linked = &side.0;
    let at = linked.display().to_string();
    git(root, &["worktree", "add", "--quiet", "-b", "side", &at]);
    let name = linked
        .file_name()
        .expect("a name")
        .to_string_lossy()
        .into_owned();

    for (at, (moment, tool, path)) in cases.into_iter().enumerate() {
        let session = format!("enters-{at}");
        let label = format!("{moment} of {path}");
        let sessions = root.join(".git/headwater-session").join(&session);
        let record = sessions.join(format!("base.{name}"));
        let mut payload = tool_payload(linked, "PreToolUse", tool, &session, path);
        if path.is_empty() {
            let (open, _) = payload.split_once("\"tool_input\":").expect("a member");
            payload = format!("{open}\"tool_input\":{{}}}}");
        }
        let entered = format!("{}\n", head_of(linked));

        before_a_tool(root, moment, &payload);
        assert_eq!(
            std::fs::read_to_string(&record).ok(),
            Some(entered.clone()),
            "{label} records the base"
        );
        assert_eq!(
            std::fs::read_to_string(sessions.join("base")).expect("reads"),
            format!("{main_base}\n"),
            "{label} leaves the base of the main work tree"
        );

        // A plain write, so no entry runs for it, and then a commit.
        std::fs::write(linked.join("lib/a.rs"), format!("fn a() {{ {at} }}\n")).expect("writes");
        commit(linked);
        // A later call of the same moment does not move the base.
        before_a_tool(root, moment, &payload);
        assert_eq!(
            std::fs::read_to_string(&record).expect("reads"),
            entered,
            "{label} records once"
        );
        // One line: `lib/b.rs`, which changed between the two work trees, is
        // no change of this session.
        let stop = stop_payload(linked, &session, false);
        let out = advisory(&review_of(root, &stop, false), false);
        assert!(
            out.contains("lib/a.rs — docs/answers/wild.md"),
            "{label}: {out}"
        );
        assert_eq!(out.matches(" — ").count(), 1, "{label}: {out}");
    }
    git(root, &["worktree", "remove", "--force", &at]);
}

/// The record of the base changes nothing that `read` prints: with a session,
/// with none, and with a directory of the session that it cannot write
/// (#2715). With no session it records nothing.
#[test]
fn a_read_prints_the_same_with_a_session_and_with_none() {
    let scratch = a_committed_adopter("read-no-session");
    let root = &scratch.0;
    let sessions = root.join(".git/headwater-session");
    let named = tool_payload(root, "PreToolUse", "Read", "reads", "lib/a.rs");
    let bare = named.replace("\"session_id\":\"reads\",", "");
    assert_ne!(named, bare);

    let without = before_a_tool(root, "read", &bare);
    assert!(without.contains("docs/answers/wild.md"), "{without}");
    assert!(!sessions.exists(), "no session, so no record");

    assert_eq!(before_a_tool(root, "read", &named), without);
    assert_eq!(
        std::fs::read_to_string(sessions.join("reads/base")).expect("recorded"),
        format!("{}\n", head_of(root))
    );

    std::fs::write(sessions.join("blocked"), "a file where a directory goes\n").expect("writes");
    let blocked = named.replace("\"reads\"", "\"blocked\"");
    assert_ne!(named, blocked);
    assert_eq!(before_a_tool(root, "read", &blocked), without);
}

/// Each way a path changes, and each limit the contract states for the read.
#[test]
fn the_review_reads_each_kind_of_change_that_git_reports() {
    let scratch = a_committed_adopter("review-kinds");
    let root = &scratch.0;
    let wild = "docs/answers/wild.md";

    std::fs::write(root.join("lib/a.rs"), "fn a() { b() }\n").expect("writes");
    let out = advisory(&review(root, "modified", false), false);
    assert!(out.contains(&format!("lib/a.rs — {wild}")), "{out}");
    assert!(!out.contains("lib/b.rs"), "{out}");
    assert!(!out.contains("docs/answers/main.md"), "{out}");

    git(root, &["add", "lib/a.rs"]);
    let out = advisory(&review(root, "staged", false), false);
    assert!(out.contains(&format!("lib/a.rs — {wild}")), "{out}");

    restore(root);
    std::fs::write(root.join("lib/new.rs"), "fn new() {}\n").expect("writes");
    let out = advisory(&review(root, "untracked", false), false);
    assert!(out.contains(&format!("lib/new.rs — {wild}")), "{out}");

    restore(root);
    std::fs::remove_file(root.join("lib/b.rs")).expect("removes");
    let out = advisory(&review(root, "deleted", false), false);
    assert!(out.contains(&format!("lib/b.rs — {wild}")), "{out}");

    // A first character that is no letter stays in the path that is asked,
    // and `x.c` gets its line with no word beside it to give the route a term.
    for path in ["_config.yml", "@app.ts", "__tests__/a.js", "x.c"] {
        restore(root);
        std::fs::write(root.join(path), "changed\n").expect("writes");
        let out = advisory(&review(root, "odd", false), false);
        assert!(
            out.contains(&format!("{path} — docs/answers/odd.md")),
            "{path}: {out}"
        );
        assert_eq!(out.matches(" — ").count(), 1, "{path}: {out}");
    }

    // A change to the twin names no file that did not change.
    restore(root);
    std::fs::write(root.join("_lib/a.rs"), "fn a() { b() }\n").expect("writes");
    silent(&review(root, "twin", false), "an ungoverned twin");

    // A last character that is no letter or digit stays in the path too.
    // The pattern governs `lib/a.rs,` as written, and no line names
    // `lib/a.rs`, which did not change.
    restore(root);
    std::fs::write(root.join("lib/a.rs,"), "fn a() {}\n").expect("writes");
    let out = advisory(&review(root, "trailing", false), false);
    assert!(out.contains(&format!("lib/a.rs, — {wild}")), "{out}");
    assert_eq!(out.matches(" — ").count(), 1, "{out}");
    assert!(!out.contains("did not ask"), "{out}");

    // A file whose path holds the path of the document is not the document.
    restore(root);
    std::fs::write(root.join("src/main.rs"), "fn main() { run() }\n").expect("writes");
    std::fs::write(root.join("docs/answers/main.md.bak"), "a copy\n").expect("writes");
    let out = advisory(&review(root, "a longer path", false), false);
    assert!(out.contains("src/main.rs — docs/answers/main.md "), "{out}");

    // A path that the session recorded and git reports is one path: with 100
    // new files the set holds 101 paths, 100 are asked and 1 is not.
    restore(root);
    std::fs::write(root.join("lib/a.rs"), "fn a() { b() }\n").expect("writes");
    let record = root.join(".git/headwater-session/once");
    std::fs::create_dir_all(&record).expect("made");
    std::fs::write(record.join("touched"), "lib/a.rs\n").expect("writes");
    std::fs::create_dir_all(root.join("junk")).expect("made");
    for at in 0..100 {
        std::fs::write(root.join(format!("junk/{at:03}.txt")), "x\n").expect("writes");
    }
    let out = advisory(&review(root, "once", false), false);
    assert!(out.contains(&format!("lib/a.rs — {wild}")), "{out}");
    assert!(out.contains("did not ask about 1 changed path."), "{out}");

    // A deleted file whose name ends in a possessive is asked about as
    // written. The pattern governs that path, which is the limit the contract
    // states for a deleted file under a pattern, so one line names it. No
    // line names `lib/a.rs`, which did not change.
    restore(root);
    std::fs::remove_file(root.join("lib/a.rs's")).expect("removes");
    let out = advisory(&review(root, "possessive", false), false);
    assert!(out.contains(&format!("lib/a.rs's — {wild}")), "{out}");
    assert_eq!(out.matches(" — ").count(), 1, "{out}");
    assert!(!out.contains("did not ask"), "{out}");

    // A rename is its old path and its new one, and the old one is governed.
    restore(root);
    git(root, &["mv", "lib/b.rs", "src/b.rs"]);
    let out = advisory(&review(root, "renamed", false), false);
    assert!(out.contains(&format!("lib/b.rs — {wild}")), "{out}");

    // Git writes a name that is not ASCII as it is, and not in quotes.
    restore(root);
    std::fs::write(root.join("lib/été.rs"), "fn e() {}\n").expect("writes");
    let out = advisory(&review(root, "not ascii", false), false);
    assert!(out.contains(&format!("lib/été.rs — {wild}")), "{out}");
    // Once it is staged, the diff against `HEAD` reads it, and no longer the
    // list of new files.
    git(root, &["add", "lib/été.rs"]);
    let out = advisory(&review(root, "not ascii, staged", false), false);
    assert!(out.contains(&format!("lib/été.rs — {wild}")), "{out}");

    // A deleted file gets a line for each document that names its exact path
    // (#2652). The edge of each one binds nothing now, and the path that it
    // names is still the path that the session removed.
    restore(root);
    std::fs::remove_file(root.join("src/main.rs")).expect("removes");
    let out = advisory(&review(root, "deleted exact", false), false);
    assert!(out.contains("src/main.rs — docs/answers/main.md "), "{out}");
    assert!(
        out.contains("src/main.rs — docs/answers/second.md "),
        "{out}"
    );
    assert_eq!(out.matches(" — ").count(), 2, "{out}");
    // One of the two documents changed with the removal, and it gets no line.
    let page = root.join("docs/answers/second.md");
    let body = std::fs::read_to_string(&page).expect("reads");
    std::fs::write(&page, format!("{body}\nThe file is gone.\n")).expect("writes");
    let out = advisory(&review(root, "deleted exact, one told", false), false);
    assert!(out.contains("src/main.rs — docs/answers/main.md "), "{out}");
    assert_eq!(out.matches(" — ").count(), 1, "{out}");
    // Both changed, and the review says nothing.
    let page = root.join("docs/answers/main.md");
    let body = std::fs::read_to_string(&page).expect("reads");
    std::fs::write(&page, format!("{body}\nThe file is gone.\n")).expect("writes");
    silent(
        &review(root, "deleted exact, both told", false),
        "a deleted exact path whose documents changed",
    );

    // Two documents govern the file, and one of them changed.
    restore(root);
    std::fs::write(root.join("src/main.rs"), "fn main() { run() }\n").expect("writes");
    let page = root.join("docs/answers/second.md");
    let body = std::fs::read_to_string(&page).expect("reads");
    std::fs::write(&page, format!("{body}\nIt calls `run`.\n")).expect("writes");
    let out = advisory(&review(root, "two", false), false);
    assert!(out.contains("src/main.rs — docs/answers/main.md"), "{out}");
    assert!(!out.contains("— docs/answers/second.md"), "{out}");

    // A file that git ignores is not a change.
    restore(root);
    std::fs::write(root.join(".git/info/exclude"), "lib/ignored.rs\n").expect("writes");
    std::fs::write(root.join("lib/ignored.rs"), "fn ignored() {}\n").expect("writes");
    silent(&review(root, "ignored", false), "an ignored file");
    std::fs::remove_file(root.join("lib/ignored.rs")).expect("removes");

    // A path with a space is one path, as it is for the read and the write
    // hooks (#2649). `lib/c` is the text before the space, and it is a file
    // that did not change: no line names it.
    std::fs::write(root.join("lib/c"), "c\n").expect("writes");
    commit(root);
    std::fs::write(root.join("lib/c d.rs"), "fn c() {}\n").expect("writes");
    let out = advisory(&review(root, "a space", false), false);
    assert!(out.contains(&format!("lib/c d.rs — {wild}")), "{out}");
    assert_eq!(out.matches(" — ").count(), 1, "{out}");
    assert!(!out.contains("did not ask"), "{out}");
    // A space at the end of a name stays too: the pattern governs `lib/x `
    // as written, and the review asks about it. Windows refuses such a name.
    if cfg!(not(windows)) {
        restore(root);
        std::fs::write(root.join("lib/x "), "fn x() {}\n").expect("writes");
        let out = advisory(&review(root, "a last space", false), false);
        assert!(out.contains(&format!("lib/x  — {wild}")), "{out}");
        assert_eq!(out.matches(" — ").count(), 1, "{out}");
        assert!(!out.contains("did not ask"), "{out}");
    }
    // A path that opens with `-` is a value of the option and no option.
    restore(root);
    std::fs::write(root.join("-x.rs"), "fn x() {}\n").expect("writes");
    std::fs::write(root.join("lib/a.rs"), "fn a() { b() }\n").expect("writes");
    let out = advisory(&review(root, "a dash", false), false);
    assert!(out.contains(&format!("lib/a.rs — {wild}")), "{out}");

    // A new link to a governed file. `route` names the file that the link
    // reaches as an anchor too (#1433), and that file did not change: a line
    // is printed only for a path that was asked about.
    #[cfg(unix)]
    {
        restore(root);
        std::os::unix::fs::symlink("../src/main.rs", root.join("lib/link.rs")).expect("links");
        let out = advisory(&review(root, "a link", false), false);
        assert!(out.contains(&format!("lib/link.rs — {wild}")), "{out}");
        assert_eq!(out.matches(" — ").count(), 1, "{out}");
    }

    // Git prints a name in quotes when it holds a double quote, a backslash or
    // an ASCII control character, and the moment reads the name whole (#2725). The
    // list of new files reads it first, and the diff reads it once it is
    // staged. The second of each pair is the name as the JSON output holds
    // it. Windows refuses such a file name.
    if cfg!(not(windows)) {
        for (name, shown) in [
            ("lib/a\"b.rs", "lib/a\\\"b.rs"),
            ("lib/a\\b.rs", "lib/a\\\\b.rs"),
            ("lib/a\tb.rs", "lib/a?b.rs"),
        ] {
            restore(root);
            std::fs::write(root.join(name), "fn a() {}\n").expect("writes");
            for state in ["new", "staged"] {
                let out = advisory(&review(root, "quoted", false), false);
                assert!(
                    out.contains(&format!("  {shown} — {wild}")),
                    "{state} {name:?}: {out}"
                );
                assert_eq!(out.matches(" — ").count(), 1, "{state} {name:?}: {out}");
                assert!(!out.contains("did not ask"), "{state} {name:?}: {out}");
                git(root, &["add", "--all"]);
            }
        }
    }

    // One route answers for 100 paths. The tracked change comes first, then
    // 101 new files: 102 paths, 100 asked, 2 not asked.
    restore(root);
    std::fs::write(root.join("lib/a.rs"), "fn a() { b() }\n").expect("writes");
    std::fs::create_dir_all(root.join("junk")).expect("made");
    for at in 0..101 {
        std::fs::write(root.join(format!("junk/{at:03}.txt")), "x\n").expect("writes");
    }
    let out = advisory(&review(root, "many", false), false);
    assert!(out.contains(&format!("lib/a.rs — {wild}")), "{out}");
    assert!(out.contains("did not ask about 2 changed paths"), "{out}");

    // 25 new files that one document governs: 20 lines, and the count of
    // the 5 that are left.
    restore(root);
    for at in 0..25 {
        std::fs::write(root.join(format!("lib/n{at:02}.rs")), "fn n() {}\n").expect("writes");
    }
    let out = advisory(&review(root, "lines", false), false);
    assert_eq!(out.matches(&format!(" — {wild}")).count(), 20, "{out}");
    assert!(out.contains("and 5 more"), "{out}");

    // Git shows no change that the session committed. The record of the
    // session still holds the path, and both documents that govern it are
    // named.
    restore(root);
    std::fs::write(root.join("src/main.rs"), "fn main() { run() }\n").expect("writes");
    commit(root);
    silent(&review(root, "committed", false), "a committed change");
    let record = root.join(".git/headwater-session/recorded");
    std::fs::create_dir_all(&record).expect("made");
    std::fs::write(record.join("touched"), "src/main.rs\n").expect("writes");
    let out = advisory(&review(root, "recorded", false), false);
    assert!(out.contains("src/main.rs — docs/answers/main.md"), "{out}");
    assert!(
        out.contains("src/main.rs — docs/answers/second.md"),
        "{out}"
    );

    // Outside a git work tree there is no changed set to read.
    restore(root);
    std::fs::write(root.join("lib/a.rs"), "fn a() { b() }\n").expect("writes");
    std::fs::rename(root.join(".git"), root.join("no-git")).expect("moves");
    silent(&review(root, "no git", false), "no git work tree");
}

/// The names that git prints in quotes, past the three that
/// `the_review_reads_each_kind_of_change_that_git_reports` holds (#2725): each
/// escape that git writes, a name that an edge states exactly, a name that the
/// session recorded too, and a document with such a name. Windows refuses each
/// of these file names.
#[cfg(not(windows))]
#[test]
fn the_review_reads_a_name_whole_however_git_prints_it() {
    let scratch = a_committed_adopter("review-quoted");
    let root = &scratch.0;
    let wild = "docs/answers/wild.md";
    // `path` is a new file, `shown` is how the JSON output holds its name, and
    // `documents` are the ones that govern it.
    let new_file = |path: &str, shown: &str, documents: &[&str]| {
        restore(root);
        std::fs::write(root.join(path), "fn a() {}\n").expect("writes");
        let out = advisory(&review(root, "quoted", false), false);
        for document in documents {
            assert!(
                out.contains(&format!("  {shown} — {document}")),
                "{path:?}: {out}"
            );
        }
        assert_eq!(
            out.matches(" — ").count(),
            documents.len(),
            "{path:?}: {out}"
        );
        assert!(!out.contains("did not ask"), "{path:?}: {out}");
    };

    // More than one character in a name, beside a letter that is not ASCII.
    // The letter after a backslash is no escape here, and the digit after an
    // escape character is no part of it.
    new_file("lib/\\n\"é\u{1b}7\t\\", "lib/\\\\n\\\"é?7?\\\\", &[wild]);
    // Two line breaks both go back into the path, and the line shows a `?` for
    // each control character of two bytes too.
    new_file("lib/a\nb\nc.rs", "lib/a?b?c.rs", &[wild]);
    new_file("lib/a\u{85}b\u{9b}.rs", "lib/a?b?.rs", &[wild]);
    // A line break at the end of a name is a part of it.
    new_file("lib/a.rs\n", "lib/a.rs?", &[wild]);

    // Each letter that git writes after a backslash, the octal form, and a
    // control character of two bytes, which git does not quote. An edge states
    // each name exactly, and the name opens with the number of its character,
    // so the question holds that character and no other. The line
    // shows `?` for it, so none reaches a terminal.
    let controls = [
        '\u{1}', '\u{7}', '\u{8}', '\t', '\n', '\u{b}', '\u{c}', '\r', '\u{1b}', '\u{1f}',
        '\u{7f}', '\u{80}', '\u{9f}',
    ];
    let mut edges = String::from("relations:\n  governs:\n    - \"\\\"top\\\".rs\"\n");
    for control in controls {
        edges.push_str(&format!(
            "    - \"src/{0:02x}\\x{0:02x}b.rs\"\n",
            control as u32
        ));
    }
    answer(
        root,
        "exact.md",
        "AC-A-0005",
        Some("the files with the odd names"),
        &edges,
    );
    commit(root);
    let exact = "docs/answers/exact.md";
    new_file("\"top\".rs", "\\\"top\\\".rs", &[exact]);
    for control in controls {
        let number = control as u32;
        new_file(
            &format!("src/{number:02x}{control}b.rs"),
            &format!("src/{number:02x}?b.rs"),
            &[exact],
        );
    }

    // The locale of the person changes nothing: these are bytes to each step.
    restore(root);
    std::fs::write(root.join("lib/é\"\u{9b}\n.rs"), "fn a() {}\n").expect("writes");
    let out = run_command(
        root,
        &command_of(&new_settings(root), "review"),
        &stop_payload(root, "quoted", false),
        &path_with_the_binary(),
        &[],
        &[("LC_ALL", "C.UTF-8")],
    );
    let out = advisory(&out, false);
    assert!(out.contains(&format!("  lib/é\\\"??.rs — {wild}")), "{out}");
    assert_eq!(out.matches(" — ").count(), 1, "{out}");

    // A path that the session recorded and git reports is one path. The
    // record holds the name as it is, so a double quote that opens a recorded
    // name is a part of it. Git does not report the second path here.
    restore(root);
    let record = root.join(".git/headwater-session/quoted");
    std::fs::create_dir_all(&record).expect("made");
    std::fs::write(record.join("touched"), "lib/a\"b.rs\n\"top\".rs\n").expect("writes");
    std::fs::write(root.join("lib/a\"b.rs"), "fn a() {}\n").expect("writes");
    let out = advisory(&review(root, "quoted", false), false);
    assert!(out.contains(&format!("  lib/a\\\"b.rs — {wild}")), "{out}");
    assert!(
        out.contains(&format!("  \\\"top\\\".rs — {exact}")),
        "{out}"
    );
    assert_eq!(out.matches(" — ").count(), 2, "{out}");
    std::fs::remove_file(record.join("touched")).expect("removes");

    // A document with such a name is in the set when it changed, so the
    // change already reached it.
    for (at, name) in ["a\"b.md", "a\nb.md"].into_iter().enumerate() {
        restore(root);
        answer(
            root,
            name,
            &format!("AC-A-001{at}"),
            Some("the file of the twin"),
            "relations:\n  governs:\n    - _lib/a.rs\n",
        );
        commit(root);
        std::fs::write(root.join("_lib/a.rs"), format!("fn a{at}() {{}}\n")).expect("writes");
        let shown = ["a\\\"b.md", "a?b.md"][at];
        let out = advisory(&review(root, "a named document", false), false);
        assert!(
            out.contains(&format!("  _lib/a.rs — docs/answers/{shown}")),
            "{out}"
        );
        assert_eq!(out.matches(" — ").count(), 1, "{out}");
        let page = root.join("docs/answers").join(name);
        let body = std::fs::read_to_string(&page).expect("reads");
        std::fs::write(&page, format!("{body}\nIt changed.\n")).expect("writes");
        silent(&review(root, "a named document", false), name);
        git(
            root,
            &["rm", "--quiet", "--force", &format!("docs/answers/{name}")],
        );
        commit(root);
    }
}

/// With no commit there is no `HEAD`, and git lists the files with one call of
/// its own. The moment reads a name that git prints in quotes there too
/// (#2725).
#[cfg(not(windows))]
#[test]
fn the_review_reads_a_quoted_name_in_a_repository_with_no_commit() {
    let scratch = an_adopter("review-quoted-no-commit");
    let root = &scratch.0;
    answer(
        root,
        "main.md",
        "AC-A-0001",
        Some("the file with the odd name"),
        "relations:\n  governs:\n    - \"src/a\\\"b.rs\"\n",
    );
    // The set holds each file of a tree with no commit, so the document is
    // ignored: what is not in the set is what a line can name.
    std::fs::write(root.join(".git/info/exclude"), "docs/\n").expect("writes");
    std::fs::write(root.join("src/a\"b.rs"), "fn a() {}\n").expect("writes");
    let out = advisory(&review(root, "no commit", false), false);
    assert!(
        out.contains("  src/a\\\"b.rs — docs/answers/main.md"),
        "{out}"
    );
    assert_eq!(out.matches(" — ").count(), 1, "{out}");
}

/// What blocks does not widen: the strict check runs for a recorded path
/// alone, and a path that only git reports gets the advisory and no block.
/// When the check blocks, the advisory is part of the message the model reads.
#[test]
fn the_advisory_joins_a_block_and_a_path_that_only_git_reports_blocks_nothing() {
    let scratch = a_committed_adopter("review-block");
    let root = &scratch.0;
    let broken = |file: &str| {
        let at = root.join("docs/answers").join(file);
        let body = std::fs::read_to_string(&at).expect("reads");
        std::fs::write(&at, format!("{body}\nSee [the other](gone.md).\n")).expect("writes");
    };
    let record = |session: &str, path: &str| {
        let at = root.join(".git/headwater-session").join(session);
        std::fs::create_dir_all(&at).expect("made");
        std::fs::write(at.join("touched"), format!("{path}\n")).expect("writes");
    };
    std::fs::write(root.join("lib/a.rs"), "fn a() { b() }\n").expect("writes");
    let pair = "lib/a.rs — docs/answers/wild.md";

    // The error is in a document that only git reports as changed, and the
    // session recorded another one.
    broken("main.md");
    record("git-only", "docs/answers/second.md");
    for copilot in [false, true] {
        let out = advisory(&review(root, "git-only", copilot), copilot);
        assert!(out.contains(pair), "{out}");
        assert!(!out.contains("gone.md"), "{out}");
    }
    // With no record at all, the check does not run.
    let out = advisory(&review(root, "no-record", false), false);
    assert!(out.contains(pair), "{out}");

    // The session recorded the document that holds the error.
    record("held", "docs/answers/main.md");
    let output = review(root, "held", false);
    assert_eq!(output.status.code(), Some(2));
    assert!(output.stdout.is_empty(), "{}", text(&output.stdout));
    let err = text(&output.stderr);
    assert!(err.contains("gone.md") && err.contains(pair), "{err}");

    let output = review(root, "held", true);
    assert_eq!(output.status.code(), Some(0));
    assert!(output.stderr.is_empty(), "{}", text(&output.stderr));
    let out = text(&output.stdout);
    assert!(
        out.starts_with("{\"decision\":\"block\",\"reason\":"),
        "{out}"
    );
    assert!(out.contains("gone.md") && out.contains(pair), "{out}");
    assert_eq!(out.matches('\n').count(), 1, "{out}");
}

/// The help of `headwater hook <word>`, with each run of white space as one
/// space, because the help wraps.
fn help_of(word: &str) -> String {
    let output = std::process::Command::new(binary())
        .args(["hook", word, "--help"])
        .output()
        .expect("the binary runs");
    succeeded(&output, &format!("`headwater hook {word} --help`"));
    text(&output.stdout)
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// The first member of the JSON object that `out` is.
fn first_member(out: &str) -> &str {
    out.strip_prefix("{\"")
        .and_then(|rest| rest.split('"').next())
        .unwrap_or_else(|| panic!("an object: {out}"))
}

/// The help of `read` and `write` names the form that each one prints, and
/// says that `COPILOT_CLI` does not change it (#2611). The help of the verb
/// said that the variable selects the form of every moment, and an adopter
/// built a parser on that sentence.
#[test]
fn the_help_of_read_and_write_names_the_form_that_each_prints() {
    let scratch = an_adopter("help-forms");
    let root = &scratch.0;
    let settings = new_settings(root);
    let same = "The object is the same where `COPILOT_CLI` has a value and where it has none.";
    for (word, event, tool) in [
        ("read", "PreToolUse", "Read"),
        ("write", "PreToolUse", "Edit"),
        ("write", "PreToolUse", "Write"),
    ] {
        let help = help_of(word);
        assert!(help.contains(same), "{word}: {help}");
        // A raw write of a new document is the refusal, and each other
        // payload is an advisory.
        let path = if tool == "Write" {
            "docs/answers/new.md"
        } else {
            "src/main.rs"
        };
        let payload = tool_payload(root, event, tool, "help", path);
        let run = |environment: &[(&str, &str)]| {
            let output = run_command(
                root,
                &command_of(&settings, word),
                &payload,
                &path_with_the_binary(),
                &[],
                environment,
            );
            assert_eq!(output.status.code(), Some(0));
            text(&output.stdout)
        };
        let unset = run(&[]);
        let set = run(&[("COPILOT_CLI", "1")]);
        assert!(!unset.is_empty(), "{word} on {event} of {tool} speaks");
        assert_eq!(unset, set, "{word} on {event} of {tool}");
        let member = first_member(&unset);
        assert!(
            help.contains(&format!("the member `{member}`")),
            "{word} prints `{member}`, and its help names another: {help}"
        );
    }

    // The two moments whose form the variable does select say so, and the
    // help of the verb names them and not every moment.
    let verb = help_of("--help").replace("hook --help", "hook");
    assert!(
        verb.contains("`intent` and `review` write the form of the Copilot CLI where `COPILOT_CLI` has a value")
            && verb.contains("`read` and `write` write one form"),
        "{verb}"
    );
    let review = help_of("review");
    for member in ["decision", "systemMessage", "message"] {
        assert!(
            review.contains(&format!("the member `{member}`")),
            "{review}"
        );
    }
}

/// The help of each moment that records the base revision says so, and the
/// help of the two others does not (#2757).
#[test]
fn the_help_of_each_moment_that_records_the_base_revision_says_so() {
    for word in ["intent", "read", "touch"] {
        let help = help_of(word);
        assert!(help.contains("base revision of the session"), "{help}");
    }
    for word in ["write", "review"] {
        let help = help_of(word);
        assert!(!help.contains("base revision"), "{help}");
    }
}

/// The corpus is a directory below the top of the git tree. Git then names a
/// path from the corpus root, which is where `route` reads it from.
#[test]
fn the_review_names_a_path_from_the_corpus_root_below_the_top_of_the_git_tree() {
    let scratch = an_adopter("review-below");
    let top = &scratch.0;
    let root = top.join("corpus");
    std::fs::create_dir_all(&root).expect("made");
    for entry in std::fs::read_dir(top).expect("reads") {
        let entry = entry.expect("an entry");
        let name = entry.file_name();
        if name != ".git" && name != "corpus" {
            std::fs::rename(entry.path(), root.join(&name)).expect("moves");
        }
    }
    commit(top);
    silent(&review(&root, "clean", false), "a tree with no change");
    std::fs::write(root.join("src/main.rs"), "fn main() { run() }\n").expect("writes");
    let out = advisory(&review(&root, "below", false), false);
    assert!(
        out.contains("  src/main.rs — docs/answers/main.md"),
        "the path is from the corpus root: {out}"
    );
    assert!(!out.contains("corpus/src/main.rs"), "{out}");
}
