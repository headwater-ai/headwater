// SPDX-License-Identifier: Apache-2.0
//! The hooks that `headwater init --harness` writes, run in a repository that
//! is not this one.
//!
//! # The defect this target exists for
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

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

/// A scratch directory, removed when dropped. `label` names the case, because
/// cargo runs the cases of one target as threads of one process.
struct Scratch(PathBuf);

impl Scratch {
    fn new(label: &str) -> Scratch {
        let at = std::env::temp_dir().join(format!(
            "headwater-cli-init-hooks-{}-{label}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&at);
        std::fs::create_dir_all(&at).expect("the scratch directory is made");
        // Without the `\\?\` prefix Windows gives a canonical path: `sh`
        // reads its `?` as a pattern and finds no hook by it (#1601).
        Scratch(headwater_census::walk::canonical(&at).expect("the scratch directory resolves"))
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn binary() -> &'static str {
    env!("CARGO_BIN_EXE_headwater")
}

fn headwater(root: &Path, arguments: &[&str]) -> Output {
    Command::new(binary())
        .args(arguments)
        .arg("--root")
        .arg(root)
        .output()
        .expect("the binary runs")
}

fn succeeded(output: &Output, what: &str) {
    assert_eq!(
        output.status.code(),
        Some(0),
        "{what} exits 0:\n{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

/// Run git in `at` with no configuration of the host's that could move a byte.
fn git(at: &Path, arguments: &[&str]) {
    let output = Command::new("git")
        .args(["-c", "core.hooksPath=/dev/null"])
        .args(arguments)
        .current_dir(at)
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .output()
        .expect("git runs");
    succeeded(&output, &format!("git {}", arguments.join(" ")));
}

const PACKAGE: &str = "package: acme/hooked
version: 1.0.0
requires_engine: \">=0.1 <2\"

contents:
  taxonomy: taxonomy.yml
";

/// A taxonomy with one kind, one shelf, a `governs` relation onto code paths
/// and one projection, so every hook has something of its own to say.
const TAXONOMY: &str = "taxonomy: acme/hooked
version: 1.0.0

purposes:
  rationale: {intent: explain why a choice was made and what it forecloses}

vocabularies:
  lifecycle_state:
    - {value: draft, role: initial}
    - {value: current, role: live}
    - {value: superseded, role: terminal-retained}

facets:
  status:
    role: state
    values: $vocabularies.lifecycle_state
    required: true
    volatility: mutable
    guidance:
      draft: it is being argued over, and nothing may rely on it
      current: it states what holds now
      superseded: a later decision replaced it
  summary:
    role: scent
    required: true
    volatility: mutable
  title:
    role: name
    required: true
    volatility: stable

regimes:
  lifecycle:
    standard:
      initial: draft
      transitions: {draft: [current], current: [superseded]}
      retain_terminal: true

kinds:
  governed_document:
    abstract: true
    facets: {require: [status, summary, title]}
  answer:
    is_a: governed_document
    purpose: rationale
    lifecycle: standard
    identifier: {scheme: answer_id}

identifier_schemes:
  answer_id: {pattern: \"{namespace}-A-{seq:04d}\", allocation: reconcile-first, namespace: AC}

relations:
  governs:
    family: governance
    from: [answer]
    to: [code_path]
    cardinality: many
    created_by: author

anchors:
  code_path: {resolver: source-tree}

shelves:
  answers:
    path: docs/answers/**
    homogeneous: true
    kind: answer

core:
  requires:
    - facet_role: state

projections:
  - kind: graph_export
    profile: control
    format: json
    output: exports/control.json
";

/// The obligation and the control that [`TAXONOMY`] appends for the adopter
/// whose stale edge fails a strict run with no error: `relation.target.suspect`
/// reports at `warn`, and a control at `posture: blocking` discharges it, so
/// since #2015 the finding fails a strict run (#2048). The shape is `OB-REL-6`
/// and `CT-REL-6` of the standard package, with the posture promoted.
const BLOCKING: &str = "
obligations:
  OB-AC-1:
    statement: An edge names its target at the revision the edge was verified against
    rationale: A target that moved under an edge leaves the claim checked against a state the target has left
    class: cohesion
    prevents: content.inconsistent
    severity: medium

controls:
  CT-AC-1:
    mechanism: check:relation.target.suspect
    discharges: [OB-AC-1]
    trigger: pull_request
    posture: blocking
    acts: detective
";

/// One answer, with its claim. `summary` is left out where `summary` is
/// `None`, which `headwater check --strict` reports as an error.
fn answer(root: &Path, file: &str, id: &str, summary: Option<&str>, relations: &str) {
    let summary = summary.map_or(String::new(), |text| format!("summary: \"{text}\"\n"));
    std::fs::write(
        root.join("docs/answers").join(file),
        format!("---\nid: {id}\ntitle: {id}\nstatus: current\n{summary}{relations}---\n\n# {id}\n"),
    )
    .expect("the answer writes");
    let claims = root.join(".headwater/ids/answer_id");
    std::fs::create_dir_all(&claims).expect("the claim directory is made");
    std::fs::write(claims.join(id), format!("docs/answers/{file}\n")).expect("the claim writes");
}

/// A repository bound to `acme/hooked`, with one answer that governs
/// `src/main.rs`, a generated export, a clean strict check, and the harness
/// set written. It has no `tools/`, no `.githooks/` and no `engine/`.
fn an_adopter(label: &str) -> Scratch {
    an_adopter_with(label, TAXONOMY)
}

/// [`an_adopter`] over the package taxonomy `taxonomy`.
fn an_adopter_with(label: &str, taxonomy: &str) -> Scratch {
    let scratch = Scratch::new(label);
    let root = &scratch.0;
    git(root, &["init", "--quiet"]);
    let package = root.join(".headwater/packages/acme-hooked");
    std::fs::create_dir_all(&package).expect("the package directory is made");
    std::fs::write(package.join("package.yml"), PACKAGE).expect("writes");
    std::fs::write(package.join("taxonomy.yml"), taxonomy).expect("writes");
    std::fs::create_dir_all(root.join("docs/answers")).expect("made");
    std::fs::create_dir_all(root.join("src")).expect("made");
    std::fs::write(root.join("src/main.rs"), "fn main() {}\n").expect("writes");
    std::fs::write(root.join("src/other.rs"), "fn other() {}\n").expect("writes");
    answer(
        root,
        "main.md",
        "AC-A-0001",
        Some("main is the entry point of the program"),
        "relations:\n  governs:\n    - src/main.rs\n",
    );
    succeeded(
        &headwater(root, &["init", "--package", "acme/hooked"]),
        "`headwater init`",
    );
    succeeded(
        &headwater(root, &["taxonomy", "resolve"]),
        "`headwater taxonomy resolve`",
    );
    succeeded(&headwater(root, &["generate"]), "`headwater generate`");
    succeeded(
        &headwater(root, &["check", "--strict"]),
        "`headwater check --strict` over the adopter",
    );
    succeeded(
        &headwater(root, &["init", "--harness"]),
        "`headwater init --harness`",
    );
    for local in ["tools", ".githooks", "engine"] {
        assert!(!root.join(local).exists(), "the adopter has no {local}");
    }
    scratch
}

/// A `PATH` that holds the binary under test and the system directories, and
/// no other `headwater`.
fn path_with_the_binary() -> String {
    let directory = Path::new(binary())
        .parent()
        .expect("the binary has a directory");
    match git_directory() {
        Some(git) => format!("{}:{}:/usr/bin:/bin", posix(directory), posix(&git)),
        None => format!("{}:/usr/bin:/bin", posix(directory)),
    }
}

/// The directory of the `git` this test finds on its own `PATH`. Git for
/// Windows keeps `git.exe` in `/mingw64/bin` and `/cmd` and not in
/// `/usr/bin`, so a hook with only `/usr/bin:/bin` finds no `git`, and
/// every hook that reads the git dir fails open and records nothing (#1601).
fn git_directory() -> Option<std::path::PathBuf> {
    let path = std::env::var_os("PATH")?;
    std::env::split_paths(&path)
        .find(|directory| directory.join("git").is_file() || directory.join("git.exe").is_file())
}

/// `path` with `/` between its parts. A hook finds `lib.sh` beside itself
/// through `${0%/*}`, which cuts at the last `/`, so a hook run by a path
/// that ends `\\hooks\\read.sh` looks for `lib.sh` one directory up (#1601).
/// On a host that writes `/` already, this is the path.
fn shell(path: &Path) -> String {
    path.display().to_string().replace('\\', "/")
}

/// `path` as one entry of the `PATH` that `sh` reads, where `:` separates
/// entries: the MSYS2 shell of Git for Windows reads `D:\\a\\b` as `/d/a/b`
/// (#1601). On a host whose paths open with `/`, this is the path.
fn posix(path: &Path) -> String {
    let spelled = shell(path);
    match spelled.as_bytes() {
        [drive, b':', b'/', ..] if drive.is_ascii_alphabetic() => format!(
            "/{}{}",
            char::from(drive.to_ascii_lowercase()),
            &spelled[2..]
        ),
        _ => spelled,
    }
}

/// Run one hook that the step wrote, with `payload` on standard input, the way
/// Claude Code runs it.
fn hook(root: &Path, name: &str, payload: &str) -> Output {
    run_hook(root, name, payload, &[])
}

/// [`hook`] with options for `sh` before the script, such as `-x`, so a case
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
    let mut child = Command::new("sh")
        .args(options)
        .arg(shell(
            &root.join(".claude/hooks").join(format!("{name}.sh")),
        ))
        .current_dir(root)
        .env_clear()
        .env("PATH", path_with_the_binary())
        .env("HOME", root)
        .env("CLAUDE_PROJECT_DIR", root)
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .envs(environment.iter().copied())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("the hook runs");
    child
        .stdin
        .take()
        .expect("a stdin")
        .write_all(payload.as_bytes())
        .expect("the payload writes");
    child.wait_with_output().expect("the hook ends")
}

fn quoted(text: &str) -> String {
    format!("\"{}\"", text.replace('\\', "\\\\").replace('"', "\\\""))
}

fn tool_payload(root: &Path, event: &str, tool: &str, session: &str, path: &str) -> String {
    format!(
        "{{\"session_id\":{},\"hook_event_name\":{},\"tool_name\":{},\"cwd\":{},\"tool_input\":{{\"file_path\":{}}}}}",
        quoted(session),
        quoted(event),
        quoted(tool),
        quoted(&root.display().to_string()),
        quoted(&root.join(path).display().to_string())
    )
}

fn stop_payload(root: &Path, session: &str, active: bool) -> String {
    format!(
        "{{\"session_id\":{},\"hook_event_name\":\"Stop\",\"stop_hook_active\":{active},\"cwd\":{}}}",
        quoted(session),
        quoted(&root.display().to_string())
    )
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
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
fn the_shipped_configuration_calls_the_shipped_scripts_and_the_binary_on_the_path() {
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
            settings.contains(&format!("/.claude/hooks/{hook}.sh")),
            "{hook}"
        );
    }
    let mcp = std::fs::read_to_string(root.join(".mcp.json")).expect("reads");
    assert!(mcp.contains("\"command\": \"headwater\""), "{mcp}");
    assert!(mcp.contains("\"mcp\""), "{mcp}");
    assert!(!mcp.contains("engine/"), "{mcp}");
    for script in ["intent", "read", "write", "review", "lib", "touch"] {
        let body = std::fs::read_to_string(root.join(format!(".claude/hooks/{script}.sh")))
            .expect("the script reads");
        assert!(
            body.lines()
                .last()
                .is_some_and(|line| line
                    .starts_with("# installed by headwater init --harness, digest sha256:")),
            "{script} ends with its record"
        );
    }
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

/// The `sh` this test finds on its own `PATH`, by its full path, so that a
/// hook can be started with a `PATH` that holds nothing.
fn the_shell() -> PathBuf {
    let path = std::env::var_os("PATH").expect("the test has a PATH");
    std::env::split_paths(&path)
        .map(|directory| directory.join(if cfg!(windows) { "sh.exe" } else { "sh" }))
        .find(|candidate| candidate.is_file())
        .expect("the test finds sh")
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
    let mut child = Command::new(the_shell())
        .arg(shell(
            &root.join(".claude/hooks").join(format!("{name}.sh")),
        ))
        .current_dir(root)
        .env_clear()
        .env("PATH", posix(path))
        .env("HOME", root)
        .env("CLAUDE_PROJECT_DIR", root)
        .envs(environment.iter().copied())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("the hook runs");
    // A hook that ends before it reads its input closes the pipe, and that is
    // not this test's failure.
    let _ = child
        .stdin
        .take()
        .expect("a stdin")
        .write_all(payload.as_bytes());
    child.wait_with_output().expect("the hook ends")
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
        ("write", "the call after a write", &post),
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
                        if path == &tools {
                            assert!(output.stderr.is_empty(), "{what}: {}", text(&output.stderr));
                        }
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
                            ("write", false) => {
                                assert_eq!(
                                    field(&out, &["hookSpecificOutput", "hookEventName"])
                                        .as_deref(),
                                    Some("PreToolUse"),
                                    "{what}: {out}"
                                );
                                assert_eq!(
                                    members(&out, &["hookSpecificOutput"]),
                                    Some(2),
                                    "{what} denies nothing: {out}"
                                );
                                field(&out, &["hookSpecificOutput", "additionalContext"])
                            }
                            ("write", true) => field(&out, &["additionalContext"]),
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
