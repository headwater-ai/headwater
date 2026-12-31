// SPDX-License-Identifier: Apache-2.0
//! The hooks that `headwater init --harness` writes, run in a repository that
//! is not this one.
//!
//! # The defect this file exists for
//!
//! [#1871]. The hooks lived only in the checkout of the repository that
//! maintains the engine, and they found the engine under its `engine/`
//! directory, ran its `.githooks/` gate at the end of a turn, and read its
//! `tools/`. A measured hook that depends on something only that repository
//! has measures that repository and not the shipped layer.
//!
//! # What it holds
//!
//! Every case runs the copy that `init --harness` wrote, in a scratch
//! repository that has no `tools/`, no `.githooks/` and no `engine/`, with the
//! binary under test on the `PATH` and nowhere else. The first case is the
//! decisive one: a write the touch hook records, an error on that file that the
//! review hook prints and blocks on, an error on a file the session did not
//! write that it leaves alone, and a second run of the step that writes
//! nothing.
//!
//! [#1871]: https://github.com/headwater-ai/headwater/issues/1871

use std::path::{Path, PathBuf};
use std::process::Output;

use crate::common::hooked;
use hooked::*;

/// The command that the step wrote for `name` into this repository.
fn installed_command(root: &Path, name: &str) -> String {
    let settings = std::fs::read_to_string(root.join(".claude/settings.json"))
        .expect("the step wrote .claude/settings.json");
    command_of(&settings, name)
}

/// Run one hook that the step registered, with `payload` on standard input,
/// the way Claude Code runs it.
fn hook(root: &Path, name: &str, payload: &str) -> Output {
    run_hook(root, name, payload, &[])
}

/// [`hook`] with options for `sh` before the command, such as `-x`, so a case
/// that fails on one host can print each line the hook ran.
fn run_hook(root: &Path, name: &str, payload: &str, options: &[&str]) -> Output {
    run_hook_with(root, name, payload, options, &[])
}

/// [`run_hook`] with extra variables in the environment of the hook, such as
/// `COPILOT_CLI`, which selects the Copilot CLI's channel for a block.
fn run_hook_with(
    root: &Path,
    name: &str,
    payload: &str,
    options: &[&str],
    environment: &[(&str, &str)],
) -> Output {
    let command = installed_command(root, name);
    run_command(
        root,
        &command,
        payload,
        &path_with_the_binary(),
        options,
        environment,
    )
}

/// Run one shipped hook with `path` as its whole `PATH`, so that no
/// `headwater` can be found (#2456).
fn run_hook_without_an_engine(
    root: &Path,
    name: &str,
    payload: &str,
    path: &Path,
    environment: &[(&str, &str)],
) -> Output {
    let command = installed_command(root, name);
    run_command(root, &command, payload, &posix(path), &[], environment)
}

/// Every file under `.claude/` and `.mcp.json`, with its bytes.
fn the_harness(root: &Path) -> Vec<(PathBuf, Vec<u8>)> {
    fn walk(directory: &Path, into: &mut Vec<(PathBuf, Vec<u8>)>) {
        let Ok(entries) = std::fs::read_dir(directory) else {
            return;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                walk(&path, into);
            } else {
                let bytes = std::fs::read(&path).expect("reads");
                into.push((path, bytes));
            }
        }
    }
    let mut found = Vec::new();
    walk(&root.join(".claude"), &mut found);
    found.push((
        root.join(".mcp.json"),
        std::fs::read(root.join(".mcp.json")).expect("the step wrote .mcp.json"),
    ));
    found.sort();
    found
}

#[test]
fn the_shipped_review_hook_blocks_on_an_error_in_a_file_the_session_wrote_and_a_second_run_writes_nothing(
) {
    let scratch = an_adopter("decisive");
    let root = &scratch.0;
    let settings = std::fs::read(root.join(".claude/settings.json")).expect("settings.json");

    // The session writes one answer, and the touch hook records the path.
    let touched = hook(
        root,
        "touch",
        &tool_payload(root, "PreToolUse", "Write", "s1", "docs/answers/bad.md"),
    );
    succeeded(&touched, "the touch hook");
    answer(root, "bad.md", "AC-A-0002", None, "");
    // An error the session did not write.
    answer(root, "other.md", "AC-A-0003", None, "");

    let review = hook(root, "review", &stop_payload(root, "s1", false));
    let stderr = text(&review.stderr);
    if review.status.code() != Some(2) {
        // What the hook read: the session's list of touched paths and the
        // report it filters, so a failure on one host names its own cause.
        let touched = std::fs::read_to_string(root.join(".git/headwater-session/s1/touched"));
        let trace = run_hook(
            root,
            "touch",
            &tool_payload(root, "PreToolUse", "Write", "s9", "docs/answers/bad.md"),
            &["-x"],
        );
        let report = headwater(root, &["check", "--strict", "--no-color"]);
        panic!(
            "the review hook blocks the turn: exit {:?}\n{stderr}\n{}\ntouched: {touched:?}\ncheck exit {:?}:\n{}\nthe touch hook under sh -x:\n{}",
            review.status.code(),
            text(&review.stdout),
            report.status.code(),
            text(&report.stdout),
            text(&trace.stderr)
        );
    }
    assert!(
        stderr.contains("docs/answers/bad.md") && stderr.contains("facet.required.missing"),
        "the review hook prints the error on the file the session wrote:\n{stderr}"
    );
    assert!(
        !stderr.contains("docs/answers/other.md"),
        "the review hook prints an error on a file the session did not write:\n{stderr}"
    );
    assert!(
        !stderr.contains("outside the range"),
        "an engine inside the range is not named as outside it (#2318):\n{stderr}"
    );

    // A session that wrote nothing, and a stop the harness already blocked
    // once, both end the turn.
    let idle = hook(root, "review", &stop_payload(root, "s2", false));
    succeeded(&idle, "the review hook over a session that wrote nothing");
    assert!(idle.stderr.is_empty() && idle.stdout.is_empty());
    let again = hook(root, "review", &stop_payload(root, "s1", true));
    succeeded(&again, "the review hook on a stop it already blocked");

    // A session that wrote only the file with no error ends its turn, though
    // the tree still fails the check.
    succeeded(
        &hook(
            root,
            "touch",
            &tool_payload(root, "PreToolUse", "Edit", "s3", "src/other.rs"),
        ),
        "the touch hook",
    );
    succeeded(
        &hook(root, "review", &stop_payload(root, "s3", false)),
        "the review hook over a session whose files hold no error",
    );

    // A session that wrote a file whose error a directive suppresses ends its
    // turn: the report prints the error and marks it `not reported`.
    succeeded(
        &hook(
            root,
            "touch",
            &tool_payload(root, "PreToolUse", "Write", "s4", "docs/answers/held.md"),
        ),
        "the touch hook",
    );
    answer(root, "held.md", "AC-A-0004", None, "");
    let held = root.join("docs/answers/held.md");
    let mut bytes = std::fs::read_to_string(&held).expect("reads");
    bytes.push_str("\n<!-- headwater allow=facet.required.missing scope=file until=2099-12-31 reason=accepted_deviation note=the fixture holds a suppressed error -->\n");
    std::fs::write(&held, bytes).expect("writes");
    let report = headwater(root, &["check", "--strict", "--no-color"]);
    assert!(
        text(&report.stdout).contains("docs/answers/held.md")
            && text(&report.stdout).contains("not reported ("),
        "the check prints the suppressed error:\n{}",
        text(&report.stdout)
    );
    let suppressed = hook(root, "review", &stop_payload(root, "s4", false));
    succeeded(
        &suppressed,
        "the review hook over a session whose only error is suppressed",
    );

    // An error that the report places at a line and a column has the head
    // `  <path>:<line>:<column> ✗ error`, and the hook still matches it to the
    // path the session wrote (verify of #1871: a missing facet has no position,
    // so the cases above never reached the strip of `:<line>:<column>`).
    succeeded(
        &hook(
            root,
            "touch",
            &tool_payload(root, "PreToolUse", "Write", "s5", "docs/answers/state.md"),
        ),
        "the touch hook",
    );
    std::fs::write(
        root.join("docs/answers/state.md"),
        "---\nid: AC-A-0005\ntitle: AC-A-0005\nstatus: bogus\nsummary: \"a state no vocabulary admits\"\n---\n\n# AC-A-0005\n",
    )
    .expect("the answer writes");
    std::fs::write(
        root.join(".headwater/ids/answer_id/AC-A-0005"),
        "docs/answers/state.md\n",
    )
    .expect("the claim writes");
    let report = headwater(root, &["check", "--strict", "--no-color"]);
    assert!(
        text(&report.stdout).contains("  docs/answers/state.md:4:9 ✗ error"),
        "the check places the error at a line and a column:\n{}",
        text(&report.stdout)
    );
    let placed = hook(root, "review", &stop_payload(root, "s5", false));
    let stderr = text(&placed.stderr);
    assert_eq!(
        placed.status.code(),
        Some(2),
        "the review hook blocks on a placed error in a file the session wrote:\n{stderr}"
    );
    assert!(
        stderr.contains("docs/answers/state.md:4:9")
            && stderr.contains("facet.value.not_permitted"),
        "the review hook prints the placed error:\n{stderr}"
    );
    assert!(
        !stderr.contains("docs/answers/bad.md"),
        "the review hook prints an error on a file this session did not write:\n{stderr}"
    );

    // The second run writes nothing, and settings.json keeps its bytes.
    let before = the_harness(root);
    let second = headwater(root, &["init", "--harness"]);
    succeeded(&second, "the second run");
    assert!(
        !text(&second.stdout).contains("wrote ") && !text(&second.stdout).contains("added "),
        "the second run wrote a file:\n{}",
        text(&second.stdout)
    );
    assert_eq!(
        std::fs::read(root.join(".claude/settings.json")).expect("reads"),
        settings,
        "settings.json moved"
    );
    assert_eq!(the_harness(root), before, "a file of the set moved");
    succeeded(
        &headwater(root, &["init", "--harness", "--check"]),
        "`--check` over what the step wrote",
    );
}

/// The review hook keeps a finding that a `posture: blocking` control
/// discharges, as well as an error. Since #2015 such a finding fails a strict
/// run at any severity, and the report writes it under `blocks a strict run`
/// with a head line `  <path>:<line>:<column>` and no severity. A hook that
/// kept only the ` ✗ error` blocks let the turn end with nothing printed, and
/// the commit gate then refused for a reason the agent never read (#2048).
///
/// The case lives here and not in `.claude/hooks/fixtures.sh`, because every
/// review case there runs in this repository, whose `lib.local.sh` defines
/// `hw_local_review`, so the hook runs `.githooks/pre-commit` and never the
/// shipped filter. This adopter has no `lib.local.sh`, and the hook it runs is
/// the copy that `headwater init --harness` installed.
#[test]
fn the_shipped_review_hook_blocks_on_a_warning_a_blocking_control_discharges_in_a_file_the_session_wrote(
) {
    let taxonomy = format!("{TAXONOMY}{BLOCKING}");
    let scratch = an_adopter_with("blocking", &taxonomy);
    let root = &scratch.0;
    assert!(
        !root.join(".claude/hooks/lib.local.sh").exists(),
        "the adopter has no lib.local.sh, so the shipped filter runs"
    );
    let stale =
        "relations:\n  governs:\n    - to: src/main.rs\n      verified_revision: sha256:0000\n";

    // The session writes one answer whose edge is stale, and the touch hook
    // records the path.
    succeeded(
        &hook(
            root,
            "touch",
            &tool_payload(root, "PreToolUse", "Write", "s1", "docs/answers/stale.md"),
        ),
        "the touch hook",
    );
    answer(
        root,
        "stale.md",
        "AC-A-0002",
        Some("an answer whose edge was verified against a revision main.rs left"),
        stale,
    );
    // The same stale edge in a file the session did not write.
    answer(
        root,
        "elsewhere.md",
        "AC-A-0003",
        Some("a second answer whose edge was verified against a revision main.rs left"),
        stale,
    );

    // The tree reaches the gate: the strict run fails, the finding is a
    // warning, and the control blocks it. No error stands in for it.
    let report = headwater(root, &["check", "--strict", "--no-color"]);
    let stdout = text(&report.stdout);
    assert_eq!(
        report.status.code(),
        Some(1),
        "the strict run fails on the blocked warning:\n{stdout}"
    );
    assert!(
        stdout.contains("blocks a strict run")
            && stdout.contains("relation.target.suspect blocked by CT-AC-1"),
        "the report writes the finding under `blocks a strict run`:\n{stdout}"
    );
    assert!(
        !stdout.contains("✗ error"),
        "the tree holds an error, which would stand in for the gate:\n{stdout}"
    );

    let review = hook(root, "review", &stop_payload(root, "s1", false));
    let stderr = text(&review.stderr);
    assert_eq!(
        review.status.code(),
        Some(2),
        "the review hook blocks the turn on a blocked warning in a file the session wrote:\n{stderr}\n{}",
        text(&review.stdout)
    );
    assert!(
        stderr.contains("docs/answers/stale.md")
            && stderr.contains("relation.target.suspect")
            && stderr.contains("blocked by CT-AC-1"),
        "the review hook names the path, the rule and the control:\n{stderr}"
    );
    // The hook writes the records under the heading the report uses, and the
    // warning itself after the record, so the agent reads why the finding
    // blocks before it reads what the finding says.
    let heading = stderr.find("\nblocks a strict run\n");
    let control = stderr.find("blocked by CT-AC-1");
    let warning = stderr.find("▲ warn");
    assert!(
        heading.is_some() && heading < control && control < warning,
        "the review hook prints the heading, then the record, then the warning with its message:\n{stderr}"
    );
    assert!(
        stderr.contains("a finding a blocking control discharges"),
        "the message names the class of finding it prints:\n{stderr}"
    );
    assert!(
        !stderr.contains("docs/answers/elsewhere.md"),
        "the review hook prints a finding on a file the session did not write:\n{stderr}"
    );

    // A session that wrote neither answer ends its turn, though the tree
    // still fails the strict run.
    succeeded(
        &hook(
            root,
            "touch",
            &tool_payload(root, "PreToolUse", "Edit", "s2", "src/other.rs"),
        ),
        "the touch hook",
    );
    let unrelated = hook(root, "review", &stop_payload(root, "s2", false));
    succeeded(
        &unrelated,
        "the review hook over a session whose files hold no blocked finding",
    );
    assert!(unrelated.stderr.is_empty() && unrelated.stdout.is_empty());

    // A suppressed finding does not fail the check. The report writes it
    // again under a heading of its own after `blocks a strict run`, so a
    // session whose only finding is suppressed ends its turn, though the
    // section still holds the blocked finding of another file. The section
    // ends at the next column-0 line, and the `not reported` mark holds the
    // record as well.
    succeeded(
        &hook(
            root,
            "touch",
            &tool_payload(root, "PreToolUse", "Write", "s3", "docs/answers/held.md"),
        ),
        "the touch hook",
    );
    answer(root, "held.md", "AC-A-0004", None, "");
    let held = root.join("docs/answers/held.md");
    let mut bytes = std::fs::read_to_string(&held).expect("reads");
    bytes.push_str("\n<!-- headwater allow=facet.required.missing scope=file until=2099-12-31 reason=accepted_deviation note=the fixture holds a suppressed error -->\n");
    std::fs::write(&held, bytes).expect("writes");
    let report = text(&headwater(root, &["check", "--strict", "--no-color"]).stdout);
    let after = report
        .split_once("\nblocks a strict run\n")
        .map_or("", |(_, rest)| rest);
    assert!(
        after.contains("docs/answers/held.md"),
        "the report writes the suppressed finding after the section:\n{report}"
    );
    let suppressed = hook(root, "review", &stop_payload(root, "s3", false));
    succeeded(
        &suppressed,
        "the review hook over a session whose only finding is suppressed",
    );
    assert!(
        suppressed.stderr.is_empty() && suppressed.stdout.is_empty(),
        "the review hook read a later section as `blocks a strict run`:\n{}",
        text(&suppressed.stderr)
    );
}

#[test]
fn the_shipped_configuration_calls_the_verb_of_the_binary_on_the_path_and_no_script() {
    let scratch = an_adopter("configuration");
    let root = &scratch.0;
    let settings = std::fs::read_to_string(root.join(".claude/settings.json")).expect("reads");
    // The hooks layer of the additive campaign writes this file into a
    // scenario's tree, so its copy holds these bytes (#1872).
    let arms = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../tools/probe/arms/hooks/.claude/settings.json");
    assert_eq!(
        std::fs::read_to_string(&arms).expect("the hooks arms settings file reads"),
        settings,
        "tools/probe/arms/hooks/.claude/settings.json is not what `headwater init --harness` writes"
    );
    for (event, hook) in [
        ("UserPromptSubmit", "intent"),
        ("PreToolUse", "write"),
        ("PreToolUse", "touch"),
        ("PreToolUse", "read"),
        ("PostToolUse", "write"),
        ("Stop", "review"),
    ] {
        assert!(settings.contains(&format!("\"{event}\"")), "{event}");
        assert!(
            settings.contains(&format!("\\\"$hw_e\\\" hook {hook} ")),
            "{hook}"
        );
        assert!(!settings.contains(&format!("{hook}.sh")), "{hook}");
    }
    assert!(
        !root.join(".claude/hooks").exists(),
        "the step writes no file beside `lib.local.sh`"
    );
    let mcp = std::fs::read_to_string(root.join(".mcp.json")).expect("reads");
    assert!(mcp.contains("\"command\": \"headwater\""), "{mcp}");
    assert!(mcp.contains("\"mcp\""), "{mcp}");
    assert!(!mcp.contains("engine/"), "{mcp}");
}

#[test]
fn the_shipped_read_hook_speaks_on_a_governed_path_and_is_silent_on_another() {
    let scratch = an_adopter("read");
    let root = &scratch.0;
    let governed = hook(
        root,
        "read",
        &tool_payload(root, "PreToolUse", "Read", "r1", "src/main.rs"),
    );
    succeeded(&governed, "the read hook on a governed path");
    let out = text(&governed.stdout);
    assert!(
        out.contains("docs/answers/main.md") && out.contains("additionalContext"),
        "{out}"
    );
    let ungoverned = hook(
        root,
        "read",
        &tool_payload(root, "PreToolUse", "Read", "r1", "src/other.rs"),
    );
    succeeded(&ungoverned, "the read hook on an ungoverned path");
    assert!(ungoverned.stdout.is_empty(), "{}", text(&ungoverned.stdout));
}

#[test]
fn the_shipped_write_hook_refuses_a_raw_document_and_names_what_an_edit_affects() {
    let scratch = an_adopter("write");
    let root = &scratch.0;
    let pre = |path: &str| {
        hook(
            root,
            "write",
            &tool_payload(root, "PreToolUse", "Write", "w1", path),
        )
    };

    // A raw new document is refused, and the refusal names the verb.
    let raw = pre("docs/answers/new.md");
    succeeded(&raw, "the write hook on a new document");
    let out = text(&raw.stdout);
    assert!(
        out.contains("\"permissionDecision\":\"deny\"") && out.contains("headwater new"),
        "{out}"
    );

    // A governed code path names the document that governs it, and blocks
    // nothing.
    let governed = pre("src/main.rs");
    let out = text(&governed.stdout);
    assert!(
        out.contains("docs/answers/main.md") && !out.contains("permissionDecision"),
        "{out}"
    );

    // A document names the code paths it governs.
    let dependants = pre("docs/answers/main.md");
    let out = text(&dependants.stdout);
    assert!(
        out.contains("It governs these code paths") && out.contains("src/main.rs"),
        "{out}"
    );

    // A derived file names the command that rebuilds it.
    let derived = pre("exports/control.json");
    let out = text(&derived.stdout);
    assert!(
        out.contains("is a derived artifact") && out.contains("headwater generate"),
        "{out}"
    );

    // A path outside every case is silent.
    let silent = pre("src/other.rs");
    assert!(silent.stdout.is_empty(), "{}", text(&silent.stdout));
}

/// The payload of an edit whose `tool_input` is the text of a patch and not an
/// object, which is what the Copilot CLI sends for a model that edits with a
/// patch (#2576).
fn patch_payload(root: &Path, session: &str, verb: &str, path: &str) -> String {
    format!(
        "{{\"session_id\":{},\"hook_event_name\":\"PreToolUse\",\"tool_name\":\"Edit\",\"cwd\":{},\"tool_input\":\"*** Begin Patch\\n*** {verb} File: {path}\\n+a line\\n*** End Patch\"}}",
        quoted(session),
        quoted(&root.display().to_string())
    )
}

#[test]
fn the_shipped_write_hook_reads_a_patch_that_is_the_whole_tool_input() {
    let scratch = an_adopter("patch-write");
    let root = &scratch.0;
    let copilot = [("COPILOT_CLI", "1")];
    let refused = run_hook_with(
        root,
        "write",
        &patch_payload(root, "p1", "Add", "docs/answers/new.md"),
        &[],
        &copilot,
    );
    let out = text(&refused.stdout);
    assert!(
        out.contains("\"permissionDecision\":\"deny\"") && out.contains("docs/answers/new.md"),
        "a patch that adds a document is refused: {out}"
    );
    let advised = run_hook_with(
        root,
        "write",
        &patch_payload(root, "p1", "Update", "src/main.rs"),
        &[],
        &copilot,
    );
    let out = text(&advised.stdout);
    assert!(
        out.contains("docs/answers/main.md") && !out.contains("deny"),
        "a patch of governed code gets the advisory: {out}"
    );
}

#[test]
fn the_shipped_touch_hook_records_the_path_of_a_patch_that_is_the_whole_tool_input() {
    let scratch = an_adopter("patch-touch");
    let root = &scratch.0;
    let touched = run_hook_with(
        root,
        "touch",
        &patch_payload(root, "p2", "Update", "docs/answers/main.md"),
        &[],
        &[("COPILOT_CLI", "1")],
    );
    succeeded(&touched, "the touch hook");
    let record = std::fs::read_to_string(root.join(".git/headwater-session/p2/touched"));
    assert_eq!(record.ok().as_deref(), Some("docs/answers/main.md\n"));
}

/// A space or a tab at the end of a patch header is not part of the path that
/// a moment reads. The contract of `headwater hook` states this limit (#2700).
#[test]
fn a_patch_header_that_ends_in_a_space_names_the_path_without_it() {
    let scratch = an_adopter("patch-last-space");
    let root = &scratch.0;
    let copilot = [("COPILOT_CLI", "1")];
    // The tab is in the JSON form that a payload holds.
    for (session, end) in [("p3", " "), ("p4", "\\t"), ("p5", " \\t ")] {
        let payload = patch_payload(root, session, "Update", &format!("src/main.rs{end}"));
        assert!(
            payload.contains(&format!("Update File: src/main.rs{end}\\n")),
            "{payload}"
        );
        let advised = run_hook_with(root, "write", &payload, &[], &copilot);
        let out = text(&advised.stdout);
        assert!(out.contains("docs/answers/main.md"), "{end:?}: {out}");
        let touched = run_hook_with(root, "touch", &payload, &[], &copilot);
        succeeded(&touched, "the touch hook");
        let record =
            std::fs::read_to_string(root.join(format!(".git/headwater-session/{session}/touched")));
        assert_eq!(record.ok().as_deref(), Some("src/main.rs\n"), "{end:?}");
    }
}

/// An edit to a source of the lock names the resolve and the skill, and
/// counts the documents that govern the file rather than listing them, so the
/// author reads what the edit needs and not a list of decisions (#1975).
#[test]
fn the_shipped_write_hook_names_the_resolve_on_a_source_of_the_lock() {
    let scratch = an_adopter("write-lock-source");
    let root = &scratch.0;
    assert!(
        root.join(".headwater/overlay.yml").is_file(),
        "init writes an overlay"
    );
    answer(
        root,
        "overlay.md",
        "AC-A-0002",
        Some("the overlay states what this repository adds"),
        "relations:\n  governs:\n    - .headwater/overlay.yml\n",
    );
    let pre = |path: &str| {
        hook(
            root,
            "write",
            &tool_payload(root, "PreToolUse", "Edit", "w2", path),
        )
    };

    for source in [".headwater/overlay.yml", ".headwater/taxonomy.yml"] {
        let ran = pre(source);
        succeeded(&ran, "the write hook on a source of the lock");
        let out = text(&ran.stdout);
        for needle in [
            "headwater taxonomy resolve",
            "headwater-taxonomy",
            "taxonomy.lock.stale",
        ] {
            assert!(out.contains(needle), "{source}: {needle}: {out}");
        }
        assert!(!out.contains("permissionDecision"), "{source}: {out}");
        assert!(!out.contains("docs/answers/overlay.md"), "{source}: {out}");
    }
    let overlay = text(&pre(".headwater/overlay.yml").stdout);
    assert!(
        overlay.contains("1 document(s)")
            && overlay.contains("headwater explain .headwater/overlay.yml"),
        "{overlay}"
    );

    // A governed code path is not a source, and still lists its document.
    let governed = text(&pre("src/main.rs").stdout);
    assert!(
        governed.contains("docs/answers/main.md") && !governed.contains("taxonomy resolve"),
        "{governed}"
    );
}

#[test]
fn the_shipped_intent_hook_routes_a_task_and_is_silent_on_a_notification() {
    let scratch = an_adopter("intent");
    let root = &scratch.0;
    let prompt = |task: &str| {
        hook(
            root,
            "intent",
            &format!(
                "{{\"session_id\":\"i1\",\"hook_event_name\":\"UserPromptSubmit\",\"cwd\":{},\"prompt\":{}}}",
                quoted(&root.display().to_string()),
                quoted(task)
            ),
        )
    };
    let routed = prompt("why is main the entry point of the program");
    succeeded(&routed, "the intent hook");
    assert!(
        text(&routed.stdout).contains("docs/answers/main.md"),
        "{}",
        text(&routed.stdout)
    );
    assert!(
        !text(&routed.stdout).starts_with('{'),
        "Claude Code reads plain text: {}",
        text(&routed.stdout)
    );
    let notification = prompt("<task-notification>main is the entry</task-notification>");
    succeeded(&notification, "the intent hook on a notification");
    assert!(notification.stdout.is_empty());
}

/// The one member of the object the intent hook writes under the Copilot CLI,
/// read as JSON, and `None` where standard output is not one object whose only
/// member is `additionalContext` (#2455).
fn copilot_context(stdout: &[u8]) -> Option<String> {
    let out = text(stdout);
    let document = out.trim();
    let path = |step: &str| vec![step.to_owned()];
    match headwater_yaml::json::count(document, &[]) {
        Some(1) => headwater_yaml::json::field(document, &path("additionalContext")),
        _ => None,
    }
}

/// The Copilot CLI parses the whole standard output of a hook as one JSON
/// object and drops plain text, so under `COPILOT_CLI` the intent hook writes
/// `{"additionalContext": ...}`, which the CLI adds to the prompt (#2455).
#[test]
fn the_shipped_intent_hook_writes_one_json_object_under_the_copilot_cli() {
    let scratch = an_adopter("intent-copilot");
    let root = &scratch.0;
    let prompt = |task: &str| {
        run_hook_with(
            root,
            "intent",
            &format!(
                "{{\"session_id\":\"c1\",\"hook_event_name\":\"UserPromptSubmit\",\"cwd\":{},\"prompt\":{}}}",
                quoted(&root.display().to_string()),
                quoted(task)
            ),
            &[],
            &[("COPILOT_CLI", "1")],
        )
    };
    let routed = prompt("why is main the entry point of the program");
    succeeded(&routed, "the intent hook under the Copilot CLI");
    let context = copilot_context(&routed.stdout)
        .unwrap_or_else(|| panic!("one additionalContext object: {}", text(&routed.stdout)));
    assert!(
        context.contains("docs/answers/main.md") && context.contains("Headwater routed this task"),
        "{context}"
    );
    // An empty `COPILOT_CLI` is not the Copilot CLI: the plain form, as with
    // no variable at all.
    let empty = run_hook_with(
        root,
        "intent",
        &format!(
            "{{\"session_id\":\"c2\",\"hook_event_name\":\"UserPromptSubmit\",\"cwd\":{},\"prompt\":{}}}",
            quoted(&root.display().to_string()),
            quoted("why is main the entry point of the program")
        ),
        &[],
        &[("COPILOT_CLI", "")],
    );
    succeeded(&empty, "the intent hook under an empty COPILOT_CLI");
    let plain = text(&empty.stdout);
    assert!(
        plain.starts_with("Headwater routed this task") && plain.contains("docs/answers/main.md"),
        "{plain}"
    );
    let notification = prompt("<task-notification>main is the entry</task-notification>");
    succeeded(
        &notification,
        "the intent hook on a notification under the Copilot CLI",
    );
    assert!(
        notification.stdout.is_empty(),
        "{}",
        text(&notification.stdout)
    );
    // A task the route answers with no pointer, under an engine inside the
    // range, has nothing to say, and says it with no object at all.
    let unrouted = prompt("zzqx");
    succeeded(&unrouted, "the intent hook on a task nothing answers");
    assert!(unrouted.stdout.is_empty(), "{}", text(&unrouted.stdout));
}

/// Move the `engine` line of the adopter's consumer to `">=1.9 <2"`, a range
/// this engine is outside and the package still overlaps, and resolve, so
/// every verb from here on refuses on version (#1600).
fn ask_for_an_engine_this_is_not(root: &Path) {
    let consumer = root.join(".headwater/taxonomy.yml");
    let source = std::fs::read_to_string(&consumer).expect("the consumer reads");
    let moved: String = source
        .lines()
        .map(|line| {
            if line.starts_with("engine:") {
                "engine: \">=1.9 <2\"".to_owned()
            } else {
                line.to_owned()
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
        + "\n";
    assert_ne!(moved, source, "the consumer declares an engine range");
    std::fs::write(&consumer, moved).expect("the consumer writes");
    succeeded(
        &headwater(root, &["taxonomy", "resolve"]),
        "`headwater taxonomy resolve` on a range that overlaps the package",
    );
}

/// An engine outside the range the corpus asks for says so on standard error,
/// and the intent hook carries that line into the agent's context ahead of the
/// pointers, rather than discarding it with the rest of standard error (#1600).
#[test]
fn the_shipped_intent_hook_names_an_engine_outside_the_corpus_range() {
    let scratch = an_adopter("intent-engine");
    let root = &scratch.0;
    ask_for_an_engine_this_is_not(root);
    let routed = hook(
        root,
        "intent",
        &format!(
            "{{\"session_id\":\"i2\",\"hook_event_name\":\"UserPromptSubmit\",\"cwd\":{},\"prompt\":{}}}",
            quoted(&root.display().to_string()),
            quoted("why is main the entry point of the program")
        ),
    );
    succeeded(&routed, "the intent hook under an engine outside the range");
    let out = text(&routed.stdout);
    let first = out.lines().next().unwrap_or_default();
    assert!(
        first.contains("this corpus asks for engine \">=1.9 <2\"")
            && first.contains(headwater_resolve::release::ENGINE),
        "{out}"
    );
    assert!(out.contains("docs/answers/main.md"), "{out}");

    // A route with no pointer still says so, because the warning matters more
    // than the pointers.
    let unrouted = hook(
        root,
        "intent",
        &format!(
            "{{\"session_id\":\"i3\",\"hook_event_name\":\"UserPromptSubmit\",\"cwd\":{},\"prompt\":{}}}",
            quoted(&root.display().to_string()),
            quoted("zzqx")
        ),
    );
    succeeded(&unrouted, "the intent hook on a task nothing answers");
    let out = text(&unrouted.stdout);
    assert_eq!(out.lines().count(), 1, "{out}");
    assert!(
        out.contains("this corpus asks for engine \">=1.9 <2\""),
        "{out}"
    );

    // Under the Copilot CLI the engine's line is inside the one object, and
    // nothing is written outside it (#2455).
    for (session, task, routes) in [
        ("i4", "why is main the entry point of the program", true),
        ("i5", "zzqx", false),
    ] {
        let copilot = run_hook_with(
            root,
            "intent",
            &format!(
                "{{\"session_id\":\"{session}\",\"hook_event_name\":\"UserPromptSubmit\",\"cwd\":{},\"prompt\":{}}}",
                quoted(&root.display().to_string()),
                quoted(task)
            ),
            &[],
            &[("COPILOT_CLI", "1")],
        );
        succeeded(
            &copilot,
            "the intent hook under the Copilot CLI and a stale engine",
        );
        let context = copilot_context(&copilot.stdout)
            .unwrap_or_else(|| panic!("one additionalContext object: {}", text(&copilot.stdout)));
        assert!(
            context
                .lines()
                .next()
                .unwrap_or_default()
                .contains("this corpus asks for engine \">=1.9 <2\""),
            "{context}"
        );
        assert_eq!(
            context.contains("docs/answers/main.md"),
            routes,
            "{context}"
        );
    }
}

/// An engine outside the range the corpus asks for fails `check --strict`
/// with no finding, and says so on standard error alone. The review hook
/// blocks the turn on that line, through the channel it uses for a finding,
/// rather than ending the turn with no word (#2318). The line comes first,
/// and the findings on the files the session wrote follow it.
#[test]
fn the_shipped_review_hook_blocks_on_an_engine_outside_the_corpus_range() {
    let scratch = an_adopter("review-engine");
    let root = &scratch.0;
    ask_for_an_engine_this_is_not(root);
    let asks = "this corpus asks for engine \">=1.9 <2\"";

    // The refusal alone: the session wrote a file with no finding, so the
    // version is the only reason the strict run fails.
    succeeded(
        &hook(
            root,
            "touch",
            &tool_payload(root, "PreToolUse", "Edit", "e1", "src/other.rs"),
        ),
        "the touch hook",
    );
    let review = hook(root, "review", &stop_payload(root, "e1", false));
    let stderr = text(&review.stderr);
    assert_eq!(
        review.status.code(),
        Some(2),
        "the review hook blocks the turn on the engine's refusal:\n{stderr}\n{}",
        text(&review.stdout)
    );
    assert!(
        stderr.contains(asks) && stderr.contains(headwater_resolve::release::ENGINE),
        "the review hook carries the engine's line verbatim:\n{stderr}"
    );
    assert!(
        !stderr.contains("on a file this session wrote"),
        "a refusal with no finding names no finding:\n{stderr}"
    );
    assert!(review.stdout.is_empty(), "{}", text(&review.stdout));

    // A stop the harness already blocked once ends the turn, so a range the
    // agent cannot change in the turn blocks once and does not loop.
    let again = hook(root, "review", &stop_payload(root, "e1", true));
    succeeded(&again, "the review hook on a second stop of the turn");
    assert!(again.stdout.is_empty() && again.stderr.is_empty());

    // A session that wrote nothing still ends its turn with no check.
    let idle = hook(root, "review", &stop_payload(root, "e9", false));
    succeeded(&idle, "the review hook over a session that wrote nothing");
    assert!(idle.stdout.is_empty() && idle.stderr.is_empty());

    // The refusal with a finding: the line of the engine first, then the
    // error on the file the session wrote.
    succeeded(
        &hook(
            root,
            "touch",
            &tool_payload(root, "PreToolUse", "Write", "e2", "docs/answers/bad.md"),
        ),
        "the touch hook",
    );
    answer(root, "bad.md", "AC-A-0002", None, "");
    let both = hook(root, "review", &stop_payload(root, "e2", false));
    let stderr = text(&both.stderr);
    assert_eq!(both.status.code(), Some(2), "{stderr}");
    let line = stderr.find(asks);
    let finding = stderr.find("facet.required.missing");
    assert!(
        matches!((line, finding), (Some(line), Some(finding)) if line < finding),
        "the engine's line comes before the finding:\n{stderr}"
    );
    assert!(
        stderr.contains("docs/answers/bad.md") && stderr.contains("on a file this session wrote"),
        "{stderr}"
    );

    // The Copilot CLI blocks on a JSON object on standard output at exit 0,
    // and the same message is its reason.
    let copilot = run_hook_with(
        root,
        "review",
        &stop_payload(root, "e1", false),
        &[],
        &[("COPILOT_CLI", "1")],
    );
    succeeded(&copilot, "the review hook under the Copilot CLI");
    let out = text(&copilot.stdout);
    assert!(
        out.contains("\"decision\":\"block\"")
            && out.contains("this corpus asks for engine \\\">=1.9 <2\\\""),
        "{out}"
    );
}

/// An engine in the range and without the build label that the corpus asks for
/// blocks the turn too, and the hook does not say that the engine is outside
/// the range (#2734). The one sentence after the engine's line serves both
/// facts, so it names both lines of the declaration.
#[test]
fn the_shipped_review_hook_names_no_range_when_the_build_label_alone_is_unmet() {
    let scratch = an_adopter("review-label");
    let root = &scratch.0;
    let consumer = root.join(".headwater/taxonomy.yml");
    let declared = std::fs::read_to_string(&consumer).expect("the consumer declaration reads");
    std::fs::write(
        &consumer,
        format!("{declared}\nengine_label: a-label-no-build-has\n"),
    )
    .expect("the consumer declaration writes");
    succeeded(
        &hook(
            root,
            "touch",
            &tool_payload(root, "PreToolUse", "Edit", "e1", "src/other.rs"),
        ),
        "the touch hook",
    );
    let review = hook(root, "review", &stop_payload(root, "e1", false));
    let stderr = text(&review.stderr);
    assert_eq!(review.status.code(), Some(2), "{stderr}");
    assert!(
        stderr.contains("this corpus asks for engine build \"a-label-no-build-has\""),
        "the engine's line comes through verbatim:\n{stderr}"
    );
    assert!(
        !stderr.contains("range"),
        "the engine is in the range, so nothing names one:\n{stderr}"
    );
    assert!(
        stderr.contains("`engine` or `engine_label` line"),
        "the remedy names the line that is unmet:\n{stderr}"
    );
}

/// #2456: with no engine, the write hook and the review hook each say so in
/// one line, in the channel each harness shows, and let the session go on. The
/// intent, read and touch hooks stay silent, because they run on every prompt
/// or every read. Each hook runs twice: with a `PATH` that is one empty
/// directory, and with a `PATH` that holds the tools a hook calls and no
/// `headwater`, so that a silent hook is silent on standard error as well.
#[test]
fn a_hook_with_no_binary_on_the_path_says_so_once_and_lets_the_session_go_on() {
    let scratch = an_adopter("no-binary");
    let root = &scratch.0;
    let empty = root.join("empty-path");
    std::fs::create_dir_all(&empty).expect("the empty PATH directory is made");
    let tools = root.join("tools-path");
    std::fs::create_dir_all(&tools).expect("the tools directory is made");
    let system = std::env::var_os("PATH").expect("the test has a PATH");
    for tool in [
        "cat", "sed", "awk", "git", "mkdir", "tr", "head", "grep", "rm", "date",
    ] {
        let found = std::env::split_paths(&system)
            .flat_map(|directory| [directory.join(tool), directory.join(format!("{tool}.exe"))])
            .find(|candidate| candidate.is_file());
        if let Some(found) = found {
            write_a_wrapper(&tools.join(tool), &found);
        }
    }
    for directory in [&empty, &tools] {
        assert!(
            !directory.join("headwater").exists(),
            "the PATH {} holds no engine",
            directory.display()
        );
    }
    let field = |document: &str, path: &[&str]| {
        headwater_yaml::json::field(
            document,
            &path
                .iter()
                .map(|step| (*step).to_owned())
                .collect::<Vec<_>>(),
        )
    };
    let members = |document: &str, path: &[&str]| {
        headwater_yaml::json::count(
            document,
            &path
                .iter()
                .map(|step| (*step).to_owned())
                .collect::<Vec<_>>(),
        )
    };
    let prompt = format!(
        "{{\"session_id\":\"n1\",\"hook_event_name\":\"UserPromptSubmit\",\"cwd\":{},\"prompt\":\"change src/main.rs\"}}",
        quoted(&root.display().to_string())
    );
    let read = tool_payload(root, "PreToolUse", "Read", "n1", "src/main.rs");
    let pre = tool_payload(root, "PreToolUse", "Write", "n1", "docs/answers/new.md");
    let post = tool_payload(root, "PostToolUse", "Write", "n1", "docs/answers/new.md");
    let stop = stop_payload(root, "n1", false);
    let stop_again = stop_payload(root, "n1", true);
    let cases: [(&str, &str, &str); 8] = [
        ("intent", "a prompt", &prompt),
        ("read", "a read", &read),
        ("touch", "a write", &post),
        ("write", "the call before a write", &pre),
        (AFTER, "the call after a write", &post),
        ("review", "a stop", &stop),
        ("review", "a stop the harness already blocked", &stop_again),
        ("write", "the call before a write, again", &pre),
    ];
    for path in [&empty, &tools] {
        for copilot in [false, true] {
            let environment: &[(&str, &str)] = if copilot {
                &[("COPILOT_CLI", "1")]
            } else {
                &[]
            };
            for (name, what, payload) in cases {
                let output = run_hook_without_an_engine(root, name, payload, path, environment);
                let what = format!(
                    "the {name} hook on {what}, with PATH {}, COPILOT_CLI {}",
                    path.display(),
                    if copilot { "set" } else { "unset" }
                );
                succeeded(&output, &what);
                let out = text(&output.stdout);
                match name {
                    "intent" | "read" | "touch" => {
                        assert!(output.stdout.is_empty(), "{what} prints nothing: {out}");
                        assert!(output.stderr.is_empty(), "{what}: {}", text(&output.stderr));
                    }
                    _ => {
                        assert!(output.stderr.is_empty(), "{what}: {}", text(&output.stderr));
                        assert_eq!(out.lines().count(), 1, "{what} prints one line: {out}");
                        // One member, or the two of a Copilot `progress` line:
                        // never a `decision` or a `permissionDecision`.
                        let expected = if name == "review" && copilot { 2 } else { 1 };
                        assert_eq!(
                            members(&out, &[]),
                            Some(expected),
                            "{what} blocks nothing: {out}"
                        );
                        let line = match (name, copilot) {
                            ("write" | AFTER, false) => {
                                // Claude Code refuses an object that names
                                // another event than the one that ran (#2890).
                                let event = field(payload, &["hook_event_name"]);
                                assert!(event.is_some(), "{payload}");
                                assert_eq!(
                                    field(&out, &["hookSpecificOutput", "hookEventName"]),
                                    event,
                                    "{what}: {out}"
                                );
                                assert_eq!(
                                    members(&out, &["hookSpecificOutput"]),
                                    Some(2),
                                    "{what} denies nothing: {out}"
                                );
                                field(&out, &["hookSpecificOutput", "additionalContext"])
                            }
                            ("write" | AFTER, true) => field(&out, &["additionalContext"]),
                            ("review", false) => field(&out, &["systemMessage"]),
                            _ => {
                                assert_eq!(
                                    field(&out, &["type"]).as_deref(),
                                    Some("progress"),
                                    "{what}: {out}"
                                );
                                field(&out, &["message"])
                            }
                        };
                        let line = line
                            .unwrap_or_else(|| panic!("{what} names the missing engine: {out}"));
                        assert!(
                            line.contains("no headwater engine was found"),
                            "{what}: {line}"
                        );
                        assert!(
                            line.contains("https://github.com/headwater-ai/headwater"),
                            "{what} says how to install it: {line}"
                        );
                    }
                }
            }
        }
    }
}

/// The two repositories that hold a `lib.local.sh` in this file: one with the
/// settings file, and one with the hook file of the Copilot CLI. Each comes
/// with its 7 entries and with the path of its `lib.local.sh`.
#[allow(clippy::type_complexity)]
fn the_two_forms(label: &str) -> [(Scratch, Vec<(&'static str, String)>, PathBuf); 2] {
    [
        ("claude-code", ".claude/settings.json", ".claude/hooks"),
        (
            "copilot-cli",
            ".github/hooks/headwater.json",
            ".github/hooks",
        ),
    ]
    .map(|(tool, file, folder)| {
        let new = an_adopter(&format!("{label}-{tool}"));
        succeeded(
            &headwater(&new.0, &["init", "--harness", "--for", tool]),
            tool,
        );
        let written = std::fs::read_to_string(new.0.join(file)).expect("the step wrote the file");
        std::fs::create_dir_all(new.0.join(folder)).expect("made");
        let layer = new.0.join(folder).join("lib.local.sh");
        (new, commands_of(&written), layer)
    })
}

/// #2605, the decisive case: a `lib.local.sh` that does not load gave each
/// entry a status of its own. The Copilot CLI reads a 1 before an edit as a
/// refusal, and each harness reads a 2 as a block. Now each of the 7 entries
/// exits 0 and prints one line that names the file, in the settings form and
/// in the form of the hook file, for each harness, with an engine and with an
/// empty `PATH`.
#[test]
fn a_layer_of_the_repository_that_does_not_load_stops_no_entry_and_each_entry_names_the_file() {
    for (new, commands, layer) in the_two_forms("fails") {
        let root = &new.0;
        let empty = root.join("empty-path");
        std::fs::create_dir_all(&empty).expect("made");
        for (why, layer_text) in LAYERS_THAT_DO_NOT_LOAD {
            std::fs::write(&layer, layer_text).expect("writes");
            for (hook, command) in &commands {
                for path in [path_with_the_binary(), posix(&empty)] {
                    for copilot in [&[][..], &[("COPILOT_CLI", "1")][..]] {
                        let payload = payload_for(root, hook);
                        let output = run_command(root, command, &payload, &path, &[], copilot);
                        said(
                            &output,
                            &said_of_a_layer_that_does_not_load(hook, !copilot.is_empty()),
                            &format!("{hook}, {why}, {copilot:?}, PATH {path}"),
                        );
                    }
                }
            }
        }
    }
}

/// An engine with no `hook` verb is the third reason that `write` speaks, and
/// each entry names its own event there too (#2890).
#[test]
fn a_write_entry_with_an_engine_that_has_no_hook_verb_names_its_own_event() {
    for (new, commands, layer) in the_two_forms("no-verb-event") {
        let root = &new.0;
        std::fs::write(&layer, "hw_engine() { echo false; }\n").expect("writes");
        for (hook, event) in [("write", "PreToolUse"), (AFTER, "PostToolUse")] {
            let (_, command) = commands.iter().find(|(name, _)| *name == hook).expect(hook);
            let payload = payload_for(root, hook);
            let path = path_with_the_binary();
            let output = run_command(root, command, &payload, &path, &[], &[]);
            let out = text(&output.stdout);
            assert_eq!(output.status.code(), Some(0), "{output:?}");
            assert!(out.contains("has no hook verb"), "{out}");
            let named = ["hookSpecificOutput", "hookEventName"].map(str::to_string);
            let named = headwater_yaml::json::field(&out, &named);
            assert_eq!(named.as_deref(), Some(event), "{out}");
        }
    }
}

/// `bash` outside its POSIX mode goes on after a syntax error and after a
/// missing file, so the entry goes on too and the verb prints the line. No
/// entry gives another status than 0, with an engine or without one.
#[cfg(unix)]
#[test]
fn a_layer_that_does_not_load_stops_no_entry_that_bash_runs() {
    let path = std::env::var_os("PATH").expect("a PATH");
    let Some(bash) = std::env::split_paths(&path)
        .map(|directory| directory.join("bash"))
        .find(|candidate| candidate.is_file())
    else {
        eprintln!("this host has no bash");
        return;
    };
    for (new, commands, layer) in the_two_forms("bash") {
        let root = &new.0;
        let empty = root.join("empty-path");
        std::fs::create_dir_all(&empty).expect("made");
        for (why, layer_text) in LAYERS_THAT_DO_NOT_LOAD {
            std::fs::write(&layer, layer_text).expect("writes");
            let goes_on = ["a syntax error", "a file that is not there"].contains(&why);
            for (hook, command) in &commands {
                for copilot in [&[][..], &[("COPILOT_CLI", "1")][..]] {
                    let payload = payload_for(root, hook);
                    let run = |path: &str| {
                        run_command_in(&bash, root, command, &payload, path, &[], copilot)
                    };
                    let what = format!("{hook}, {why}, {copilot:?}");
                    let line = said_of_a_layer_that_does_not_load(hook, !copilot.is_empty());
                    // This entry calls no verb, so nothing prints the line.
                    let silent = goes_on && *hook == "session";
                    let expected = if silent { "" } else { &line };
                    said(&run(&path_with_the_binary()), expected, &what);
                    let without = run(&posix(&empty));
                    assert_eq!(without.status.code(), Some(0), "{what}: {without:?}");
                    if !goes_on {
                        said(&without, &line, &what);
                    }
                }
            }
        }
    }
}

/// The file can leave `set -e` on, and then a line that the guard cannot write
/// would end it with 1, which the Copilot CLI reads as a refusal.
#[cfg(target_os = "linux")]
#[test]
fn a_layer_that_does_not_load_stops_nothing_where_the_line_cannot_be_written() {
    for (new, commands, layer) in the_two_forms("full") {
        let root = &new.0;
        std::fs::write(&layer, "set -e\nfalse\n").expect("writes");
        for (hook, command) in &commands {
            let output = run_command(
                root,
                &format!("exec >/dev/full; {command}"),
                &payload_for(root, hook),
                &path_with_the_binary(),
                &[],
                &[("COPILOT_CLI", "1")],
            );
            said(&output, "", hook);
        }
    }
}

/// The `sh` of several hosts is `bash` in its POSIX mode. It ends an entry and
/// the verb on each failure, and after a syntax error under `set -e` it runs
/// the trap with standard output still on `/dev/null`. So the line goes to
/// descriptor 6 there. `bash` before release 4 ends that load with status 0,
/// which no trap can tell from an `exit 0`, so this case does not read it.
#[cfg(unix)]
#[test]
fn a_layer_that_does_not_load_is_named_where_sh_is_bash() {
    let path = std::env::var_os("PATH").expect("a PATH");
    let bash = std::env::split_paths(&path)
        .map(|directory| directory.join("bash"))
        .find(|candidate| candidate.is_file());
    let new_enough = |bash: &PathBuf| {
        std::process::Command::new(bash)
            .args(["-c", "[ \"${BASH_VERSINFO[0]}\" -ge 4 ]"])
            .status()
            .is_ok_and(|status| status.success())
    };
    let Some(bash) = bash.filter(new_enough) else {
        eprintln!("this host has no bash of release 4 or later");
        return;
    };
    for (new, commands, layer) in the_two_forms("bash-sh") {
        let root = &new.0;
        let first = root.join("bash-as-sh");
        std::fs::create_dir_all(&first).expect("made");
        let sh = first.join("sh");
        std::os::unix::fs::symlink(&bash, &sh).expect("links");
        let path = format!("{}:{}", posix(&first), path_with_the_binary());
        let settings = layer.ends_with(".claude/hooks/lib.local.sh");
        for (why, layer_text) in LAYERS_THAT_DO_NOT_LOAD {
            std::fs::write(&layer, layer_text).expect("writes");
            for (hook, command) in &commands {
                let payload = payload_for(root, hook);
                let line = said_of_a_layer_that_does_not_load(hook, false);
                let what = format!("{hook}, {why}");
                let run =
                    |command: &str| run_command_in(&sh, root, command, &payload, &path, &[], &[]);
                said(&run(command), &line, &what);
                if settings && *hook != "session" {
                    // The verb alone reads no event, so it names the first.
                    let moment = moment_of(hook);
                    let line = said_of_a_layer_that_does_not_load(moment, false);
                    let verb = format!("'{}' hook {moment}", shell(Path::new(binary())));
                    said(&run(&verb), &line, &format!("the verb, {what}"));
                }
            }
        }
    }
}

/// A harness can hold descriptor 6 open and can have a variable with a name
/// that the guard uses. Neither one hides the line.
#[test]
fn a_descriptor_and_a_variable_of_the_harness_do_not_hide_a_layer_that_does_not_load() {
    for (new, commands, layer) in the_two_forms("inherits") {
        let root = &new.0;
        let settings = layer.ends_with(".claude/hooks/lib.local.sh");
        std::fs::write(&layer, "exit 1\n").expect("writes");
        for (hook, command) in &commands {
            let verb = format!("'{}' hook {hook}", shell(Path::new(binary())));
            let is_a_verb = settings && !["session", AFTER].contains(hook);
            for command in [Some(command), is_a_verb.then_some(&verb)]
                .into_iter()
                .flatten()
            {
                let output = run_command(
                    root,
                    &format!("exec 6>other; {command}"),
                    &payload_for(root, hook),
                    &path_with_the_binary(),
                    &[],
                    &[("hw_ok", "1"), ("hw_s", "0")],
                );
                said(
                    &output,
                    &said_of_a_layer_that_does_not_load(hook, false),
                    hook,
                );
                let other = std::fs::read_to_string(root.join("other")).expect("reads");
                assert_eq!(other, "", "{hook}");
            }
        }
    }
}

/// The other side of the rule: a file that loads extends the hooks, whatever
/// the status of its last line is, and its own `EXIT` trap still runs. A file
/// that ends with 0 turns each hook off and says nothing.
#[test]
fn a_layer_whose_last_line_fails_loads_and_one_that_exits_0_is_silent() {
    for (new, commands, layer) in the_two_forms("loads") {
        let root = &new.0;
        let engine = shell(Path::new(binary()));
        let path = path_with_the_binary();
        let review = &commands.iter().find(|(hook, _)| *hook == "review");
        let (_, review) = review.expect("the review");
        for end in [
            "true",
            "false",
            "return 1",
            "return 2",
            "set -e",
            "trap 'echo ours >> \"$hw_root/ran-trap\"' EXIT",
        ] {
            let text_of_layer = format!(
                "hw_engine() {{ printf '%s' '{engine}'; }}\n\
                 hw_local_review() {{ echo 'the reason' >&2; return 2; }}\n{end}\n"
            );
            std::fs::write(&layer, text_of_layer).expect("writes");
            let output = run_command(root, review, &payload_for(root, "review"), &path, &[], &[]);
            assert_eq!(output.status.code(), Some(2), "{end}: {output:?}");
            assert_eq!(text(&output.stderr), "the reason\n", "{end}");
            assert_eq!(text(&output.stdout), "", "{end}");
        }
        // The entry and the verb each load the file.
        let ran = std::fs::read_to_string(root.join("ran-trap")).expect("the trap ran");
        assert_eq!(ran, "ours\nours\n");

        std::fs::write(&layer, "exit 0\n").expect("writes");
        for (hook, command) in &commands {
            for copilot in [&[][..], &[("COPILOT_CLI", "1")][..]] {
                let payload = payload_for(root, hook);
                let output = run_command(root, command, &payload, &path, &[], copilot);
                said(&output, "", hook);
            }
        }
    }
}

/// A script at `at` that runs `tool` with its arguments, which a `PATH` entry
/// can hold where a symbolic link is not available.
fn write_a_wrapper(at: &Path, tool: &Path) {
    std::fs::write(at, format!("#!/bin/sh\nexec '{}' \"$@\"\n", shell(tool)))
        .expect("the wrapper writes");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(at, std::fs::Permissions::from_mode(0o755))
            .expect("the wrapper is executable");
    }
}
