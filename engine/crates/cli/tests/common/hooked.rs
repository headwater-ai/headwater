// SPDX-License-Identifier: Apache-2.0
//! A repository that is not this one, with the harness set written, and the
//! way a harness runs one hook entry in it.
//!
//! `init_hooks.rs` and `hook_verb.rs` both run the shipped hooks over it. A
//! second copy would be a second adopter, and the two targets would then
//! measure two of them.

#![allow(dead_code)]

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

/// A scratch directory, removed when dropped. `label` names the case, because
/// cargo runs the cases of one target as threads of one process.
pub(crate) struct Scratch(pub(crate) PathBuf);

impl Scratch {
    pub(crate) fn new(label: &str) -> Scratch {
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

pub(crate) fn binary() -> &'static str {
    env!("CARGO_BIN_EXE_headwater")
}

pub(crate) fn headwater(root: &Path, arguments: &[&str]) -> Output {
    Command::new(binary())
        .args(arguments)
        .arg("--root")
        .arg(root)
        .output()
        .expect("the binary runs")
}

pub(crate) fn succeeded(output: &Output, what: &str) {
    assert_eq!(
        output.status.code(),
        Some(0),
        "{what} exits 0:\n{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

/// Run git in `at` with no configuration of the host's that could move a byte.
pub(crate) fn git(at: &Path, arguments: &[&str]) {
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

pub(crate) const PACKAGE: &str = "package: acme/hooked
version: 1.0.0
requires_engine: \">=0.1 <2\"

contents:
  taxonomy: taxonomy.yml
";

/// A taxonomy with one kind, one shelf, a `governs` relation onto code paths
/// and one projection, so every hook has something of its own to say.
pub(crate) const TAXONOMY: &str = "taxonomy: acme/hooked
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
pub(crate) const BLOCKING: &str = "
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
pub(crate) fn answer(root: &Path, file: &str, id: &str, summary: Option<&str>, relations: &str) {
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
pub(crate) fn an_adopter(label: &str) -> Scratch {
    an_adopter_with(label, TAXONOMY)
}

/// [`an_adopter`] over the package taxonomy `taxonomy`.
pub(crate) fn an_adopter_with(label: &str, taxonomy: &str) -> Scratch {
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
pub(crate) fn path_with_the_binary() -> String {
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
pub(crate) fn git_directory() -> Option<std::path::PathBuf> {
    let path = std::env::var_os("PATH")?;
    std::env::split_paths(&path)
        .find(|directory| directory.join("git").is_file() || directory.join("git.exe").is_file())
}

/// `path` with `/` between its parts. A hook finds `lib.sh` beside itself
/// through `${0%/*}`, which cuts at the last `/`, so a hook run by a path
/// that ends `\\hooks\\read.sh` looks for `lib.sh` one directory up (#1601).
/// On a host that writes `/` already, this is the path.
pub(crate) fn shell(path: &Path) -> String {
    path.display().to_string().replace('\\', "/")
}

/// `path` as one entry of the `PATH` that `sh` reads, where `:` separates
/// entries: the MSYS2 shell of Git for Windows reads `D:\\a\\b` as `/d/a/b`
/// (#1601). On a host whose paths open with `/`, this is the path.
pub(crate) fn posix(path: &Path) -> String {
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

/// The command of the entry for `moment` in the text of a `.claude/settings.json`
/// that the step wrote into an empty file. The write hook has an entry on two
/// events: `write` is the one before an edit, and [`AFTER`] the one after.
pub(crate) fn command_of(settings: &str, moment: &str) -> String {
    let (event, group, hook) = match moment {
        "intent" => ("UserPromptSubmit", "0", "0"),
        "write" => ("PreToolUse", "0", "0"),
        AFTER => ("PostToolUse", "0", "0"),
        "touch" => ("PreToolUse", "0", "1"),
        "read" => ("PreToolUse", "1", "0"),
        "review" => ("Stop", "0", "0"),
        // The entry on `SessionStart` calls no moment of the verb.
        "session" => ("SessionStart", "0", "0"),
        other => panic!("no entry answers `{other}`"),
    };
    let path = ["hooks", event, group, "hooks", hook, "command"].map(str::to_string);
    headwater_yaml::json::field(settings, &path)
        .unwrap_or_else(|| panic!("the settings hold a command for `{moment}`:\n{settings}"))
}

/// The name in these tests of the `write` entry on `PostToolUse`. Its moment
/// is `write` ([`moment_of`]), and what it prints names its own event.
pub(crate) const AFTER: &str = "write after the edit";

/// The moment that the entry `entry` of [`commands_of`] calls.
pub(crate) fn moment_of(entry: &str) -> &str {
    if entry == AFTER {
        "write"
    } else {
        entry
    }
}

/// Each of the 7 entries in the text of a file that the step wrote, with the
/// hook that it runs. The hook of the `write` after an edit is [`AFTER`].
pub(crate) fn commands_of(settings: &str) -> Vec<(&'static str, String)> {
    let found: Vec<(&str, String)> = [
        "session", "intent", "write", "touch", "read", "review", AFTER,
    ]
    .into_iter()
    .map(|hook| (hook, command_of(settings, hook)))
    .collect();
    assert_eq!(settings.matches("\"command\": ").count(), found.len());
    found
}

/// A payload that the hook of [`commands_of`] answers, which is a new document
/// for a write.
pub(crate) fn payload_for(root: &Path, hook: &str) -> String {
    let new = "docs/answers/new.md";
    match hook {
        "session" => "{\"hook_event_name\":\"SessionStart\"}".to_string(),
        "intent" => format!(
            "{{\"session_id\":\"l\",\"hook_event_name\":\"UserPromptSubmit\",\"cwd\":{},\"prompt\":\"change src/main.rs\"}}",
            quoted(&root.display().to_string())
        ),
        "read" => tool_payload(root, "PreToolUse", "Read", "l", "src/main.rs"),
        "review" => stop_payload(root, "l", false),
        AFTER => tool_payload(root, "PostToolUse", "Write", "l", new),
        _ => tool_payload(root, "PreToolUse", "Write", "l", new),
    }
}

/// Files `lib.local.sh` that do not load (#2605). Each one ends a POSIX `sh`
/// before its last line ran.
pub(crate) const LAYERS_THAT_DO_NOT_LOAD: [(&str, &str); 11] = [
    ("a command fails under set -e", "set -e\nfalse\n"),
    ("and the last line succeeds", "set -e\nfalse\ntrue\n"),
    ("a syntax error", "if true; then\n"),
    ("a syntax error under set -e", "set -e\nif true; then\n"),
    ("a file that is not there", ". ./no-such-file.sh\n"),
    ("and set -e", "set -e\n. ./no-such-file.sh\n"),
    ("an unset variable", "set -u\n: \"$hw_no_such_name\"\n"),
    ("exit 1", "exit 1\n"),
    ("exit 2", "exit 2\n"),
    ("each option, and a trace", "set -eux\nfalse\n"),
    (
        "words on both streams, and an engine",
        "hw_engine() { printf /no/engine; }\necho out\necho err >&2\nexit 3\n",
    ),
];

/// The whole standard output of a hook whose `lib.local.sh` does not load, as
/// `docs/interfaces/headwater-hook.md` states it.
pub(crate) fn said_of_a_layer_that_does_not_load(hook: &str, copilot: bool) -> String {
    let undone = match hook {
        "session" => "the hooks of this session do not run".to_string(),
        hook => format!("the {} hook did not run", moment_of(hook)),
    };
    let line = format!(
        "Headwater: lib.local.sh beside these hooks did not load, so {undone}. Correct that file or remove it."
    );
    let context = format!("\"additionalContext\":\"{line}\"");
    let said = match (hook, copilot) {
        ("review", true) => format!("{{\"type\":\"progress\",\"message\":\"{line}\"}}"),
        ("review", false) => format!("{{\"systemMessage\":\"{line}\"}}"),
        (_, true) => format!("{{{context}}}"),
        ("intent", false) => line,
        ("session", false) => format!(
            "{{\"systemMessage\":\"{line}\",\"hookSpecificOutput\":{{\"hookEventName\":\"SessionStart\",{context}}}}}"
        ),
        _ => {
            let event = if hook == AFTER {
                "PostToolUse"
            } else {
                "PreToolUse"
            };
            format!("{{\"hookSpecificOutput\":{{\"hookEventName\":\"{event}\",{context}}}}}")
        }
    };
    said + "\n"
}

/// The hook ended with 0, said `stdout` and nothing on standard error.
pub(crate) fn said(output: &Output, stdout: &str, what: &str) {
    assert_eq!(output.status.code(), Some(0), "{what}: {output:?}");
    assert_eq!(text(&output.stdout), stdout, "{what}");
    assert_eq!(text(&output.stderr), "", "{what}");
}

/// Run the command string of one hook entry the way a harness runs it, with
/// `payload` on standard input and `path` as the whole `PATH`.
pub(crate) fn run_command(
    root: &Path,
    command: &str,
    payload: &str,
    path: &str,
    options: &[&str],
    environment: &[(&str, &str)],
) -> Output {
    run_command_in(
        &the_shell(),
        root,
        command,
        payload,
        path,
        options,
        environment,
    )
}

/// [`run_command`] in the shell `sh`.
pub(crate) fn run_command_in(
    sh: &Path,
    root: &Path,
    command: &str,
    payload: &str,
    path: &str,
    options: &[&str],
    environment: &[(&str, &str)],
) -> Output {
    let mut child = Command::new(sh)
        .args(options)
        .arg("-c")
        .arg(command)
        .current_dir(root)
        .env_clear()
        .env("PATH", path)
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
    // A hook that ends before it reads its input closes the pipe, and that is
    // not this test's failure.
    let _ = child
        .stdin
        .take()
        .expect("a stdin")
        .write_all(payload.as_bytes());
    child.wait_with_output().expect("the hook ends")
}

/// The `sh` this test finds on its own `PATH`, by its full path, so that a
/// hook can be started with a `PATH` that holds nothing.
pub(crate) fn the_shell() -> PathBuf {
    let path = std::env::var_os("PATH").expect("the test has a PATH");
    std::env::split_paths(&path)
        .map(|directory| directory.join(if cfg!(windows) { "sh.exe" } else { "sh" }))
        .find(|candidate| candidate.is_file())
        .expect("the test finds sh")
}

pub(crate) fn quoted(text: &str) -> String {
    format!("\"{}\"", text.replace('\\', "\\\\").replace('"', "\\\""))
}

pub(crate) fn tool_payload(
    root: &Path,
    event: &str,
    tool: &str,
    session: &str,
    path: &str,
) -> String {
    format!(
        "{{\"session_id\":{},\"hook_event_name\":{},\"tool_name\":{},\"cwd\":{},\"tool_input\":{{\"file_path\":{}}}}}",
        quoted(session),
        quoted(event),
        quoted(tool),
        quoted(&root.display().to_string()),
        quoted(&root.join(path).display().to_string())
    )
}

pub(crate) fn stop_payload(root: &Path, session: &str, active: bool) -> String {
    format!(
        "{{\"session_id\":{},\"hook_event_name\":\"Stop\",\"stop_hook_active\":{active},\"cwd\":{}}}",
        quoted(session),
        quoted(&root.display().to_string())
    )
}

pub(crate) fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

/// The six files of release 0.16.1 under `.claude/hooks/`.
pub(crate) const SCRIPTS: [&str; 6] = ["intent", "read", "write", "review", "lib", "touch"];

/// One file of `fixtures/hooks-0.16.1/`, which is what `headwater init
/// --harness` of that release wrote.
pub(crate) fn frozen(file: &str) -> String {
    let at = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures/hooks-0.16.1")
        .join(file);
    std::fs::read_to_string(&at).unwrap_or_else(|error| panic!("{}: {error}", at.display()))
}

/// An adopter that holds the hooks of 0.16.1 and none of this release.
pub(crate) fn an_old_adopter(label: &str) -> Scratch {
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
