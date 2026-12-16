// SPDX-License-Identifier: Apache-2.0
//! `headwater check` and `headwater show` finish when a named pipe is in the
//! tree, at a document path or under a `governs` edge (#1269, #1333).
//!
//! A named pipe with no writer blocks a process that opens it to read, and it
//! never returns. The walk reports a pipe as an entry of its own kind, so the
//! census never reads one. An edge that names one, or a wildcard that matches
//! one, hands it to the reader that digests what an edge governs. That reader
//! takes regular files alone, so `check` never opens the pipe. Each case runs
//! the verb under a deadline and fails on it, because a verb that opened the
//! pipe does not end.

#![cfg(unix)]

mod common;
use common::Root;

/// One decision that governs `target` and records no `verified_revision`.
fn decision(target: &str) -> String {
    format!(
        "---\nid: HW-DR-0002\ntitle: The decision that governs a pipe\nstatus: \
         current\nstatus_since: 2026-08-01\nlast_verified: 2026-08-01\nsummary: One \
         decision that governs a named pipe under the tools directory.\nprovenance:\n  \
         warrant: asserted\n  agency: human\n  evidence_basis: unevidenced\nrelations:\n  \
         governs:\n    - {target}\n---\n\n# The decision that governs a pipe\n\n## \
         Context\n\nA fixture.\n\n## Decision\n\nIt governs a named pipe.\n\n## \
         Consequences\n\nThe check reads it.\n"
    )
}

/// The stub root, with a named pipe at `tools/pipe`, a regular file at
/// `tools/a.sh`, and one decision that governs `target`.
fn root(label: &str, target: &str) -> Root {
    let target = target.to_owned();
    Root::shaped(label, move |at| {
        std::fs::write(at.join("tools/a.sh"), "echo a\n").expect("the regular file writes");
        let fifo = std::process::Command::new("mkfifo")
            .arg(at.join("tools/pipe"))
            .status()
            .expect("mkfifo runs");
        assert!(fifo.success(), "the named pipe is made");
        std::fs::write(
            at.join("docs/decisions/0002-the-decision-that-governs-a-pipe.md"),
            decision(&target),
        )
        .expect("the decision writes");
    })
}

/// Run `headwater <args> --root <root>` and fail with `hung` if it has not
/// ended in 60 s, which is how a verb that opened a named pipe with no writer
/// ends. The exit status is not asserted: the stub corpus can carry findings
/// that have nothing to do with the pipe.
///
/// Standard output and standard error are drained on their own threads while
/// the verb runs. `check` prints more than a pipe buffer holds, so a caller
/// that reads only after the exit leaves the verb blocked on its own write,
/// and that hang is the harness's rather than the one this file pins.
fn under_deadline(root: &Root, args: &[&str], hung: &str) -> (String, String) {
    let (_, out, err) = ended(root, args, hung);
    (out, err)
}

/// [`under_deadline`], with the exit status the verb ended on, for a case
/// that pins a refusal (#1366).
fn ended(root: &Root, args: &[&str], hung: &str) -> (std::process::ExitStatus, String, String) {
    use std::io::Read;
    use std::time::{Duration, Instant};

    let mut child = std::process::Command::new(env!("CARGO_BIN_EXE_headwater"))
        .args(args)
        .arg("--root")
        .arg(&root.at)
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .expect("the binary runs");
    let drain = |mut from: Box<dyn Read + Send>| {
        std::thread::spawn(move || {
            let mut bytes = Vec::new();
            from.read_to_end(&mut bytes).expect("the stream reads");
            String::from_utf8_lossy(&bytes).into_owned()
        })
    };
    let out = drain(Box::new(child.stdout.take().expect("stdout is piped")));
    let err = drain(Box::new(child.stderr.take().expect("stderr is piped")));
    let deadline = Instant::now() + Duration::from_secs(60);
    let status = loop {
        if let Some(status) = child.try_wait().expect("the child is there") {
            break status;
        }
        if Instant::now() > deadline {
            child.kill().expect("the child stops");
            child.wait().expect("the child is reaped");
            panic!("{hung}");
        }
        std::thread::sleep(Duration::from_millis(50));
    };
    (
        status,
        out.join().expect("stdout drains"),
        err.join().expect("stderr drains"),
    )
}

/// The words the suspect rule reports a literal that names no regular file
/// with. A named pipe gets no digest, as a directory gets none, so the edge
/// never goes suspect, and a silence would not tell its author (#1333).
const NO_REGULAR_FILE: &str = "names no regular file";

#[test]
fn check_no_cache_finishes_when_a_governs_edge_reaches_a_named_pipe() {
    let root = root("check-governed-pipe", "tools/pipe");
    let (out, err) = under_deadline(
        &root,
        &["check", "--no-cache"],
        "check opened the named pipe a governs edge names, and waited on it",
    );
    assert!(!out.contains("revision"), "no revision finding: {out}");
    assert!(!err.contains("revision"), "no revision error: {err}");
    // A pipe gets no digest, as a directory gets none, but it is not one:
    // the suspect rule must not call it a directory or tell the author to
    // write `tools/pipe/**`, which names nothing.
    assert!(!out.contains("tools/pipe/**"), "no directory remedy: {out}");
    assert!(
        !out.contains("names a directory"),
        "no directory finding: {out}"
    );
    // It reports the edge rather than passing it, because the edge can
    // never age (#1333).
    // At `Info`, the level a directory literal gets: the report says the
    // edge can never age, and nothing about the edge is wrong yet.
    assert!(
        flat(&out).contains(
            "· info relation.target.suspect (OB-REL-6): `HW-DR-0002` declares `governs: \
             tools/pipe`, and `tools/pipe` names no regular file, only a named pipe, a socket \
             or a device, which the source tree never opens, so this edge never goes suspect \
             when what it governs changes"
        ),
        "the edge that can never age is reported at info, in the full sentence (#1366): {out}"
    );
}

/// A wildcard that matches the named pipe and nothing else binds, as a
/// literal does, and gets the same report. The walk reports the pipe as an
/// entry of its own kind, and the resolver keeps that kind among what a
/// pattern matches, so the edge is not refused as matching nothing (#1333).
#[test]
fn a_wildcard_that_matches_only_a_named_pipe_is_reported_like_the_literal() {
    let root = root("check-governed-pipe-only-wildcard", "tools/pip*");
    let (out, _) = under_deadline(
        &root,
        &["check", "--no-cache"],
        "check opened the named pipe a governs wildcard matches, and waited on it",
    );
    let out = flat(&out);
    assert!(
        out.contains("`tools/pip*` names no regular file"),
        "the wildcard over only a pipe is reported: {out}"
    );
    assert!(
        !out.contains("no entry in the source tree matches"),
        "{out}"
    );
}

/// A wildcard over a regular file and a named pipe digests the file alone,
/// so the moved-digest finding counts the one entry the digest covers and
/// not the two the pattern matched (#1333).
#[test]
fn a_moved_wildcard_over_a_named_pipe_counts_only_what_its_digest_covers() {
    let root = root(
        "check-governed-pipe-count",
        "to: tools/**\n      verified_revision: sha256:0000",
    );
    let (out, _) = under_deadline(
        &root,
        &["check", "--no-cache"],
        "check opened the named pipe a governs wildcard matches, and waited on it",
    );
    let out = flat(&out);
    // The stub root holds other regular files under `tools/`, so the count
    // is read off the tree: every entry under it but the pipe.
    let regular = regular_files(&root.at.join("tools"));
    assert!(
        out.contains(&format!("the {regular} regular files it covers now read")),
        "the count is the {regular} entries the digest covers: {out}"
    );
    assert!(
        !out.contains(&format!("the {} regular files", regular + 1)),
        "the pipe is not counted: {out}"
    );
    assert!(!flat(&out).contains(NO_REGULAR_FILE), "{out}");
}

/// How many regular files are under `dir`, at any depth.
fn regular_files(dir: &std::path::Path) -> usize {
    std::fs::read_dir(dir)
        .expect("the directory reads")
        .map(|entry| entry.expect("the entry reads").path())
        .map(|path| match std::fs::symlink_metadata(&path) {
            Ok(meta) if meta.is_dir() => regular_files(&path),
            Ok(meta) if meta.is_file() => 1,
            _ => 0,
        })
        .sum()
}

/// A named pipe at a path the census reads as a document. The census opens
/// no named pipe, so `check` and `census` end, and the row says what the
/// entry is rather than calling it untyped or unreadable text (#1333).
fn document_pipe(label: &str) -> Root {
    Root::shaped(label, |at| {
        let fifo = std::process::Command::new("mkfifo")
            .arg(at.join("docs/x.md"))
            .status()
            .expect("mkfifo runs");
        assert!(fifo.success(), "the named pipe is made");
    })
}

/// `text` with every run of white space made one space, because the report
/// wraps a finding across lines wherever its width falls.
fn flat(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[test]
fn check_no_cache_finishes_when_a_named_pipe_takes_a_document_path() {
    let root = document_pipe("check-document-pipe");
    let (out, _) = under_deadline(
        &root,
        &["check", "--no-cache"],
        "check opened the named pipe at docs/x.md, and waited on it",
    );
    let out = flat(&out);
    assert!(
        out.contains(
            "docs/x.md unwalkable: a named pipe, a socket or a device, which the census never opens"
        ),
        "the census row says what the entry is: {out}"
    );
}

/// `derived` walks the tree itself, not through the census, and reads each
/// file it finds. It lists no named pipe, so it ends (#1333, verify round 1).
#[test]
fn derived_finishes_when_a_named_pipe_takes_a_document_path() {
    let root = document_pipe("derived-document-pipe");
    under_deadline(
        &root,
        &["derived"],
        "derived opened the named pipe at docs/x.md, and waited on it",
    );
}

/// The same, with the named pipe reached through a symlink at the document
/// path. `derived` follows a link, so it must ask what the link names, not
/// what the link is (#1333, verify round 2).
#[test]
fn derived_finishes_when_a_symlink_at_a_document_path_names_a_named_pipe() {
    let root = Root::shaped("derived-document-link-to-pipe", |at| {
        let fifo = std::process::Command::new("mkfifo")
            .arg(at.join("tools/pipe"))
            .status()
            .expect("mkfifo runs");
        assert!(fifo.success(), "the named pipe is made");
        std::os::unix::fs::symlink("../tools/pipe", at.join("docs/x.md"))
            .expect("the link is made");
    });
    under_deadline(
        &root,
        &["derived"],
        "derived followed the link at docs/x.md to the named pipe, and waited on it",
    );
}

/// `show` reads the bytes of a document, and the census it finds the
/// document in is the walk that met the pipe. The row is not a document, so
/// `show` refuses it rather than opening it.
#[test]
fn show_finishes_and_refuses_a_named_pipe_at_a_document_path() {
    let root = document_pipe("show-document-pipe");
    let (status, out, err) = ended(
        &root,
        &["show", "docs/x.md"],
        "show opened the named pipe at docs/x.md, and waited on it",
    );
    assert_eq!(status.code(), Some(1), "show refuses: {out}{err}");
    assert!(out.is_empty(), "show prints nothing of a named pipe: {out}");
    assert_eq!(
        flat(&err),
        "headwater: `docs/x.md` is a named pipe, a socket or a device, which the census never \
         opens, so `show` prints nothing",
    );
}

/// `show` refuses every row `explain` refuses, in `explain`'s sentence with
/// the verb changed (`docs/interfaces/headwater-show.md`, #1366). A symlink
/// row, whose link target the sentence names, and a directory the walk could
/// not read, which `show` once called a document that could not be read.
#[test]
fn show_and_explain_refuse_an_unwalkable_row_in_one_sentence() {
    use std::os::unix::fs::PermissionsExt;

    let root = Root::shaped("show-explain-unwalkable", |at| {
        std::fs::write(at.join("docs/real.md"), "# Real\n").expect("the file writes");
        std::os::unix::fs::symlink("real.md", at.join("docs/link.md")).expect("the link is made");
        std::fs::create_dir_all(at.join("docs/locked")).expect("the directory is made");
        std::fs::write(at.join("docs/locked/y.md"), "# Y\n").expect("the file writes");
    });
    let locked = root.at.join("docs/locked");
    std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o000))
        .expect("the mode is set");
    let unreadable = std::fs::read_dir(&locked).is_err();

    let mut rows = vec!["docs/link.md"];
    // A process that a mode-000 directory does not stop, such as root, walks
    // it, so the directory is no row of its own there.
    if unreadable {
        rows.push("docs/locked");
    }
    for row in rows {
        let (explain_status, _, explain) = ended(&root, &["explain", row], "explain did not end");
        let (show_status, out, show) = ended(&root, &["show", row], "show did not end");
        assert_eq!(explain_status.code(), Some(1), "explain refuses {row}");
        assert_eq!(show_status.code(), Some(1), "show refuses {row}");
        assert!(out.is_empty(), "show prints nothing of {row}: {out}");
        let explain = flat(&explain);
        assert!(explain.contains("so `explain` prints nothing"), "{explain}");
        assert_eq!(
            flat(&show),
            explain.replace("so `explain` prints nothing", "so `show` prints nothing"),
            "show refuses {row} in explain's sentence"
        );
    }
    std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o755))
        .expect("the mode is restored");
}

/// `explain` finds the row `show` refuses, and the row is not a document: the
/// census never opened the entry, so it knows no kind and no requirement to
/// state. `explain` refuses it in `show`'s shape, and `--json` writes nothing,
/// as a refusal under `--json` does (HW-DR-0043, #1366).
#[test]
fn explain_refuses_a_named_pipe_at_a_document_path() {
    let root = document_pipe("explain-document-pipe");
    for args in [
        &["explain", "docs/x.md"][..],
        &["explain", "docs/x.md", "--json"],
    ] {
        let (status, out, err) = ended(
            &root,
            args,
            "explain opened the named pipe at docs/x.md, and waited on it",
        );
        assert_eq!(status.code(), Some(1), "{args:?} refuses: {out}{err}");
        assert!(
            out.is_empty(),
            "{args:?} prints nothing of a named pipe: {out}"
        );
        let err = flat(&err);
        assert!(err.contains("the census never opens"), "{args:?}: {err}");
        assert!(
            err.contains("so `explain` prints nothing"),
            "{args:?}: {err}"
        );
    }
}

/// A named pipe at a document path that `corpus.exclude` names. The census
/// tests the exclusion before what the walk found, so the row reads
/// `excluded`, and no verb may read an excluded row's bytes on that account:
/// `check --no-cache`, `show`, `explain`, `derived` and `sweep plan` each end
/// under the deadline (#1737).
fn excluded_pipe(label: &str) -> Root {
    Root::shaped(label, |at| {
        let declaration = at.join(".headwater/taxonomy.yml");
        let text = std::fs::read_to_string(&declaration).expect("the declaration reads");
        let from = "  exclude:\n";
        assert!(text.contains(from), "the declaration has an exclude block");
        std::fs::write(
            &declaration,
            text.replacen(
                from,
                "  exclude:\n    - path: docs/x.md\n      reason: a named pipe, not a document\n",
                1,
            ),
        )
        .expect("the declaration writes");
        fifo(&at.join("docs/x.md"));
    })
}

#[test]
fn every_verb_finishes_when_an_excluded_named_pipe_takes_a_document_path() {
    let root = excluded_pipe("excluded-document-pipe");
    let (out, _) = under_deadline(
        &root,
        &["check", "--no-cache", "--verbose"],
        "check opened the excluded named pipe at docs/x.md, and waited on it",
    );
    let out = flat(&out);
    assert!(
        out.contains("docs/x.md excluded: docs/x.md"),
        "the row reads excluded: {out}"
    );
    assert!(!out.contains("census.entry.unread: "), "no finding: {out}");
    for (args, hung) in [
        (&["show", "docs/x.md"][..], "show"),
        (&["explain", "docs/x.md"][..], "explain"),
        (&["explain", "docs/x.md", "--json"][..], "explain --json"),
        (&["derived"][..], "derived"),
        (&["sweep", "plan"][..], "sweep plan"),
    ] {
        ended(
            &root,
            args,
            &format!("{hung} opened the excluded named pipe at docs/x.md, and waited on it"),
        );
    }
}

/// A cached verdict over a directory literal does not survive the directory
/// being replaced by a named pipe of the same name. Both get no digest, so a
/// cache key that states only the digest names the two states alike, and a
/// warm check would repeat the directory finding and its `/**` remedy about
/// a path that is now a pipe. The warm run must say what a cold run says.
#[test]
fn a_cached_directory_verdict_does_not_outlive_the_directory_becoming_a_pipe() {
    let root = Root::shaped("check-governed-dir-to-pipe", |at| {
        std::fs::create_dir_all(at.join("tools/thing")).expect("the directory is made");
        std::fs::write(
            at.join("docs/decisions/0002-the-decision-that-governs-a-pipe.md"),
            decision("tools/thing"),
        )
        .expect("the decision writes");
    });
    let (before, _) = under_deadline(
        &root,
        &["check"],
        "check waited on the directory, which it cannot open as a pipe",
    );
    assert!(
        before.contains("`tools/thing` names a directory"),
        "the directory literal is reported first: {before}"
    );

    std::fs::remove_dir(root.at.join("tools/thing")).expect("the directory goes");
    let fifo = std::process::Command::new("mkfifo")
        .arg(root.at.join("tools/thing"))
        .status()
        .expect("mkfifo runs");
    assert!(fifo.success(), "the named pipe is made");

    let (warm, _) = under_deadline(
        &root,
        &["check"],
        "a warm check opened the named pipe that replaced the directory",
    );
    let (cold, _) = under_deadline(
        &root,
        &["check", "--no-cache"],
        "a cold check opened the named pipe that replaced the directory",
    );
    assert!(!cold.contains("tools/thing/**"), "{cold}");
    assert!(
        !warm.contains("tools/thing/**"),
        "the cached directory verdict outlived the directory: {warm}"
    );
    assert!(flat(&cold).contains(NO_REGULAR_FILE), "{cold}");
    assert!(flat(&warm).contains(NO_REGULAR_FILE), "{warm}");
}

/// A cached verdict over a named pipe does not survive the pipe being
/// replaced by a regular file the process cannot read. Neither gets a
/// digest, and neither is a directory, but the rule reports the pipe and
/// passes the unreadable file, so the cache key has to tell them apart
/// (#1333). The case needs a process that a mode-000 file stops, so it
/// returns early when run as root.
#[test]
fn a_cached_pipe_verdict_does_not_outlive_the_pipe_becoming_an_unreadable_file() {
    use std::os::unix::fs::PermissionsExt;

    let root = root("check-governed-pipe-to-locked", "tools/pipe");
    let (before, _) = under_deadline(&root, &["check"], "check opened the named pipe");
    assert!(flat(&before).contains(NO_REGULAR_FILE), "{before}");

    let locked = root.at.join("tools/pipe");
    std::fs::remove_file(&locked).expect("the pipe goes");
    std::fs::write(&locked, "echo locked\n").expect("the file writes");
    std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o000))
        .expect("the mode is set");
    if std::fs::read(&locked).is_ok() {
        return;
    }

    let (warm, _) = under_deadline(&root, &["check"], "a warm check did not end");
    let (cold, _) = under_deadline(&root, &["check", "--no-cache"], "a cold check did not end");
    assert!(!flat(&cold).contains(NO_REGULAR_FILE), "{cold}");
    assert!(
        !flat(&warm).contains(NO_REGULAR_FILE),
        "the cached pipe verdict outlived the pipe: {warm}"
    );
}

/// The same swap, with the directory replaced by a regular file that the
/// process cannot read. That file has no digest either, and it is not a
/// directory, so a warm check must not repeat the cached directory finding
/// (#1269, verify round 1). The case needs a process that a mode-000 file
/// stops, so it returns early when run as root.
#[test]
fn a_cached_directory_verdict_does_not_outlive_the_directory_becoming_an_unreadable_file() {
    use std::os::unix::fs::PermissionsExt;

    let root = Root::shaped("check-governed-dir-to-locked", |at| {
        std::fs::create_dir_all(at.join("tools/thing")).expect("the directory is made");
        std::fs::write(
            at.join("docs/decisions/0002-the-decision-that-governs-a-pipe.md"),
            decision("tools/thing"),
        )
        .expect("the decision writes");
    });
    let (before, _) = under_deadline(&root, &["check"], "check did not end over a directory");
    assert!(
        before.contains("`tools/thing` names a directory"),
        "the directory literal is reported first: {before}"
    );

    let locked = root.at.join("tools/thing");
    std::fs::remove_dir(&locked).expect("the directory goes");
    std::fs::write(&locked, "echo locked\n").expect("the file writes");
    std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o000))
        .expect("the mode is set");
    if std::fs::read(&locked).is_ok() {
        return;
    }

    let (warm, _) = under_deadline(&root, &["check"], "a warm check did not end");
    let (cold, _) = under_deadline(&root, &["check", "--no-cache"], "a cold check did not end");
    assert!(!cold.contains("tools/thing/**"), "{cold}");
    assert!(
        !warm.contains("tools/thing/**"),
        "the cached directory verdict outlived the directory: {warm}"
    );
}

/// A named pipe in the identifier claim store, where a claim file belongs.
/// `check` and `new` both read the store, and a reader that opened the pipe
/// would wait on it for ever. The store reads the entry as a claim that names
/// nobody, and `check` reports it at the claim's path, so the entry is not
/// dropped in silence (#1366).
#[test]
fn check_and_new_finish_when_a_claim_file_is_a_named_pipe() {
    let root = Root::shaped("claim-pipe", |at| {
        let scheme = at.join(".headwater/ids/decision_id");
        std::fs::create_dir_all(&scheme).expect("the scheme directory is made");
        let fifo = std::process::Command::new("mkfifo")
            .arg(scheme.join("HW-DR-9990"))
            .status()
            .expect("mkfifo runs");
        assert!(fifo.success(), "the named pipe is made");
    });
    let (out, _) = under_deadline(
        &root,
        &["check", "--no-cache"],
        "check opened the named pipe in the claim store, and waited on it",
    );
    assert!(
        flat(&out).contains(".headwater/ids/decision_id/HW-DR-9990"),
        "check names the pipe in the claim store: {out}"
    );
    assert!(
        flat(&out).contains("is a named pipe, a socket or a device, so it names no document"),
        "check says what the entry is: {out}"
    );
    assert!(
        !flat(&out).contains("write the path of the document whose"),
        "check never asks for a write into the pipe: {out}"
    );
    under_deadline(
        &root,
        &["new", "decision", "--title", "After the pipe"],
        "new opened the named pipe in the claim store, and waited on it",
    );
}

/// `sweep plan` reads the text of every document it briefs, and a named pipe
/// at a document path is a row of the census that it must not open. It ends
/// under the deadline and writes its briefing (#1366). `neighbors` over the
/// same root needs the pinned model, so its case below runs only where
/// `HEADWATER_MODEL_DIR` names the fetched files.
#[test]
fn sweep_plan_finishes_when_a_named_pipe_takes_a_document_path() {
    let root = document_pipe("neighbors-sweep-document-pipe");
    let (plan, _) = under_deadline(
        &root,
        &["sweep", "plan"],
        "sweep plan opened the named pipe at docs/x.md, and waited on it",
    );
    assert!(
        plan.contains("## The slice"),
        "sweep plan wrote its briefing: {plan}"
    );
}

/// The committed embedding pin, copied into a stub root so that `neighbors`
/// reads past `.headwater/embedding.yml` to the model files it names.
fn pin_into(at: &std::path::Path) {
    let pin =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../.headwater/embedding.yml");
    std::fs::create_dir_all(at.join(".headwater")).expect("the directory is made");
    std::fs::copy(pin, at.join(".headwater/embedding.yml")).expect("the pin copies");
}

/// Make a named pipe at `at`.
fn fifo(at: &std::path::Path) {
    let made = std::process::Command::new("mkfifo")
        .arg(at)
        .status()
        .expect("mkfifo runs");
    assert!(made.success(), "the named pipe is made");
}

/// `neighbors` reads the model file itself, and a named pipe there is a model
/// file that is missing, as `docs/interfaces/headwater-neighbors.md` says. The
/// verb refuses before it opens the pipe, so it needs no model bytes, and it
/// is the case `.claude/hooks/intent.sh` would hit on every prompt (#1366).
#[test]
fn neighbors_refuses_a_named_pipe_at_the_model_file() {
    let root = Root::shaped("neighbors-model-pipe", |at| {
        pin_into(at);
        std::fs::create_dir_all(at.join("model")).expect("the model directory is made");
        std::fs::write(at.join("model/vocab.txt"), "[PAD]\n").expect("the vocabulary writes");
        fifo(&at.join("model/model.onnx"));
    });
    let model = root.at.join("model");
    let model = model.to_str().expect("the path is UTF-8");
    let (status, out, err) = ended(
        &root,
        &["neighbors", "--model", model, "a", "task"],
        "neighbors opened the named pipe at model.onnx, and waited on it",
    );
    assert_eq!(status.code(), Some(1), "neighbors refuses: {err}");
    assert!(out.is_empty(), "neighbors prints nothing: {out}");
    assert!(flat(&err).contains("model.onnx"), "{err}");
    assert!(flat(&err).contains("is not a regular file"), "{err}");
}

/// A named pipe at `.headwater/embedding.yml` is a pin that could not be read,
/// and `neighbors` refuses in one sentence that names it (#1366).
#[test]
fn neighbors_refuses_a_named_pipe_at_the_pin() {
    let root = Root::shaped("neighbors-pin-pipe", |at| {
        std::fs::create_dir_all(at.join(".headwater")).expect("the directory is made");
        fifo(&at.join(".headwater/embedding.yml"));
    });
    let (status, out, err) = ended(
        &root,
        &["neighbors", "a", "task"],
        "neighbors opened the named pipe at .headwater/embedding.yml, and waited on it",
    );
    assert_eq!(status.code(), Some(1), "neighbors refuses: {err}");
    assert!(out.is_empty(), "neighbors prints nothing: {out}");
    assert!(flat(&err).contains(".headwater/embedding.yml"), "{err}");
    assert!(flat(&err).contains("is not a regular file"), "{err}");
}

/// The file-type test follows a link, so a pin that is a link to a regular
/// file is read, and the run goes on to refuse the missing model file rather
/// than the pin (#1366, verify round 1).
#[test]
fn neighbors_reads_a_pin_that_is_a_link_to_a_regular_file() {
    let root = Root::shaped("neighbors-linked-pin", |at| {
        let pin = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../../.headwater/embedding.yml");
        std::fs::copy(pin, at.join("pin.yml")).expect("the pin copies");
        std::fs::create_dir_all(at.join(".headwater")).expect("the directory is made");
        std::os::unix::fs::symlink("../pin.yml", at.join(".headwater/embedding.yml"))
            .expect("the link is made");
    });
    let (status, out, err) = ended(
        &root,
        &["neighbors", "a", "task"],
        "neighbors did not end on a linked pin",
    );
    assert_eq!(status.code(), Some(1), "neighbors refuses: {err}");
    assert!(out.is_empty(), "neighbors prints nothing: {out}");
    assert!(flat(&err).contains("model.onnx"), "{err}");
    assert!(!flat(&err).contains("embedding.yml"), "{err}");
}

/// `neighbors` ranks the summaries the census parsed, and a named pipe at a
/// document path is a row that holds none, so the verb ends and never ranks
/// it (#1366). The model files are 90MB and fetched, so a run with no
/// `HEADWATER_MODEL_DIR` says it skipped rather than passing.
#[test]
fn neighbors_finishes_when_a_named_pipe_takes_a_document_path() {
    let Some(model) = std::env::var_os("HEADWATER_MODEL_DIR") else {
        eprintln!("skipped: set HEADWATER_MODEL_DIR to the fetched model files");
        return;
    };
    let root = Root::shaped("neighbors-document-pipe", |at| {
        pin_into(at);
        fifo(&at.join("docs/x.md"));
    });
    let model = model.to_str().expect("the path is UTF-8");
    let (status, out, err) = ended(
        &root,
        &["neighbors", "--model", model, "a", "task"],
        "neighbors opened the named pipe at docs/x.md, and waited on it",
    );
    assert_eq!(status.code(), Some(0), "neighbors ends: {err}");
    assert!(
        out.contains("summarized documents"),
        "neighbors ranked: {out}"
    );
    assert!(
        !out.contains("docs/x.md"),
        "the pipe is never ranked: {out}"
    );
}

/// The walk makes no row under a directory that is a symlink, so a path
/// through one holds no document, and `show` refuses it in the sentence
/// `explain` writes for such a path, as `docs/interfaces/headwater-show.md`
/// says (#1366, verify round 1).
#[test]
fn show_refuses_a_path_through_a_linked_directory_as_a_path_with_no_document() {
    let root = Root::shaped("show-linked-directory", |at| {
        std::os::unix::fs::symlink("decisions", at.join("docs/linkdir")).expect("the link is made");
    });
    let target = "docs/linkdir/0001-the-warrant-a-person-set.md";
    assert!(
        root.at.join(target).is_file(),
        "the link reaches a real document"
    );
    let (explain_status, _, explain) = ended(&root, &["explain", target], "explain did not end");
    let (show_status, out, show) = ended(&root, &["show", target], "show did not end");
    assert_eq!(explain_status.code(), Some(1), "explain refuses: {explain}");
    assert_eq!(show_status.code(), Some(1), "show refuses: {show}");
    assert!(out.is_empty(), "show prints nothing: {out}");
    assert!(
        flat(&show).contains("with no document written there yet"),
        "{show}"
    );
    assert_eq!(flat(&show), flat(&explain), "one sentence for both verbs");
}

/// A root whose file at `path` under `.headwater/` is replaced by a named pipe.
/// The pipe goes in after [`Root::shaped`] has resolved the root, because that
/// resolve reads the same files with no deadline over it.
fn declaration_pipe(label: &str, path: &str) -> Root {
    // The pin, so that `neighbors` reaches the lock rather than refusing a
    // missing pin first.
    let root = Root::shaped(label, pin_into);
    let at = root.at.join(".headwater").join(path);
    std::fs::remove_file(&at).expect("the file is there to replace");
    fifo(&at);
    root
}

/// Every verb that loads the taxonomy reads `.headwater/taxonomy.lock`, and
/// `taxonomy resolve` reads `.headwater/taxonomy.yml` first. A named pipe at
/// either path is refused in one sentence that names it, before anything
/// opens it, so no verb waits on the pipe for ever (#1366).
#[test]
fn check_show_and_explain_finish_when_a_named_pipe_takes_the_lock_or_the_consumer_declaration() {
    let document = "docs/decisions/0001-the-warrant-a-person-set.md";
    for (label, path) in [
        ("lock-pipe", "taxonomy.lock"),
        ("consumer-pipe", "taxonomy.yml"),
    ] {
        let root = declaration_pipe(label, path);
        let named = format!(".headwater/{path}");
        for args in [
            vec!["check", "--no-cache"],
            vec!["show", document],
            vec!["explain", document],
            vec!["neighbors", "a", "task"],
            vec!["taxonomy", "resolve", "--check"],
            vec!["taxonomy", "resolve"],
        ] {
            let hung = format!(
                "{} opened the named pipe at {named}, and waited on it",
                args.join(" ")
            );
            let (status, out, err) = ended(&root, &args, &hung);
            assert_eq!(status.code(), Some(1), "{args:?} refuses at {named}: {err}");
            assert!(out.is_empty(), "{args:?} prints nothing at {named}: {out}");
            assert!(flat(&err).contains(&named), "{args:?} names {named}: {err}");
            assert!(
                flat(&err).contains("not a regular file"),
                "{args:?} says why at {named}: {err}"
            );
        }
    }
}

/// `taxonomy resolve` reads the overlay and every package file as taxonomy
/// sources, so a named pipe at either is refused in the same sentence, in
/// both modes (#1366).
#[test]
fn taxonomy_resolve_finishes_when_a_named_pipe_takes_the_overlay_or_a_package_source() {
    for (label, path) in [
        ("overlay-pipe", "overlay.yml"),
        ("package-pipe", "packages/headwater-standard/taxonomy.yml"),
    ] {
        let root = declaration_pipe(label, path);
        let named = format!(".headwater/{path}");
        for args in [
            vec!["taxonomy", "resolve", "--check"],
            vec!["taxonomy", "resolve"],
        ] {
            let hung = format!(
                "{} opened the named pipe at {named}, and waited on it",
                args.join(" ")
            );
            let (status, out, err) = ended(&root, &args, &hung);
            assert_eq!(status.code(), Some(1), "{args:?} refuses at {named}: {err}");
            assert!(out.is_empty(), "{args:?} prints nothing at {named}: {out}");
            assert!(flat(&err).contains(&named), "{args:?} names {named}: {err}");
            assert!(
                flat(&err).contains("not a regular file"),
                "{args:?} says why at {named}: {err}"
            );
        }
    }
}

/// The file-type test follows a link, so a lock, a consumer declaration or an
/// overlay that is a link to a regular file still reads. `check` and
/// `taxonomy resolve --check` both run to their end on it (#1366, verify
/// round 1: a `symlink_metadata` in the guard survived every other case).
#[test]
fn check_and_resolve_read_a_lock_declaration_or_overlay_that_is_a_link_to_a_regular_file() {
    for (label, name) in [
        ("linked-lock", "taxonomy.lock"),
        ("linked-consumer", "taxonomy.yml"),
        ("linked-overlay", "overlay.yml"),
    ] {
        let root = Root::shaped(label, |_| {});
        let at = &root.at;
        let target = format!("{name}.target");
        std::fs::rename(at.join(".headwater").join(name), at.join(&target))
            .expect("the file moves");
        std::os::unix::fs::symlink(format!("../{target}"), at.join(".headwater").join(name))
            .expect("the link is made");
        for args in [
            vec!["check", "--no-cache"],
            vec!["taxonomy", "resolve", "--check"],
        ] {
            let (status, _, err) = ended(&root, &args, "the verb did not end on a linked file");
            assert_eq!(
                status.code(),
                Some(0),
                "{args:?} reads the linked .headwater/{name}: {err}"
            );
        }
    }
}

/// A root that carries this repository's own `.headwater/`, whose consumer
/// declaration pins a digest over the vendored package, and one document.
/// [`Root::shaped`] takes its package from source and declares no pin, so it
/// never reaches the reader that hashes the vendored files.
fn pinned(label: &str) -> Root {
    let at =
        common::scratch_base().join(format!("headwater-cli-root-{}-{label}", std::process::id()));
    let _ = std::fs::remove_dir_all(&at);
    let repository = common::repository();
    std::fs::create_dir_all(at.join(".headwater")).expect("the directory is made");
    for name in ["taxonomy.yml", "taxonomy.lock", "overlay.yml"] {
        std::fs::copy(
            repository.join(".headwater").join(name),
            at.join(".headwater").join(name),
        )
        .expect("the declaration copies");
    }
    common::copy(
        &repository.join(".headwater/packages"),
        &at.join(".headwater/packages"),
    );
    std::fs::create_dir_all(at.join("docs")).expect("the corpus directory is made");
    std::fs::write(at.join("docs/a.md"), "# A\n\nText.\n").expect("the document writes");
    Root { at }
}

/// Under a pin, every vendored file is hashed against the pin before anything
/// is read as a declaration, and `conformance` reads the package's rule set.
/// A named pipe at a vendored file, at the rule set or at the release record
/// is refused before it is opened, so no verb waits on it (#1366, verify
/// round 1).
#[test]
fn every_verb_finishes_when_a_named_pipe_takes_a_file_of_a_pinned_package() {
    for name in ["taxonomy.yml", "conformance.yml", "release.yml"] {
        let root = pinned(&format!("pinned-{name}"));
        let named = format!(".headwater/packages/headwater-standard/{name}");
        let at = root.at.join(&named);
        std::fs::remove_file(&at).expect("the vendored file is there to replace");
        fifo(&at);
        for args in [
            vec!["check", "--no-cache"],
            vec!["show", "docs/a.md"],
            vec!["conformance"],
            vec!["taxonomy", "audit"],
            vec!["taxonomy", "resolve", "--check"],
        ] {
            let hung = format!(
                "{} opened the named pipe at {named}, and waited on it",
                args.join(" ")
            );
            ended(&root, &args, &hung);
        }
    }
    // The two refusals a reader sees in words: `check` reports the pin, and
    // `conformance` refuses the rule set.
    let root = pinned("pinned-said");
    let vendored = root
        .at
        .join(".headwater/packages/headwater-standard/taxonomy.yml");
    std::fs::remove_file(&vendored).expect("the vendored file is there to replace");
    fifo(&vendored);
    let (_, out, _) = ended(&root, &["check", "--no-cache"], "check did not end");
    assert!(
        flat(&out).contains("headwater-standard/taxonomy.yml is not a regular file"),
        "check names the pipe in the pinned package: {out}"
    );
    let rules = root
        .at
        .join(".headwater/packages/headwater-standard/conformance.yml");
    std::fs::remove_file(&rules).expect("the rule set is there to replace");
    fifo(&rules);
    let (status, _, err) = ended(&root, &["conformance"], "conformance did not end");
    assert_eq!(status.code(), Some(1), "conformance refuses: {err}");
    assert!(
        flat(&err).contains("headwater-standard/conformance.yml is not a regular file"),
        "{err}"
    );

    // The device half: a device is not a named pipe, so a guard narrowed to
    // `is_fifo` opens it, and `/dev/zero` never ends a read (#1366, verify of
    // PR #1502). The link names `/dev/null`, which the guard refuses for the
    // same reason. A guard narrowed to `is_fifo` then reads it as an empty
    // file and says nothing about a device, so this case fails on the words
    // and not on the deadline, and a mutant run never fills the host's memory
    // from `/dev/zero`.
    let root = pinned("pinned-device");
    let package = root.at.join(".headwater/packages/headwater-standard");
    let device = |name: &str| {
        std::fs::remove_file(package.join(name)).expect("the vendored file is there to replace");
        std::os::unix::fs::symlink("/dev/null", package.join(name)).expect("the link is made");
    };
    device("taxonomy.yml");
    let (_, out, _) = ended(
        &root,
        &["check", "--no-cache"],
        "check read the device at the vendored taxonomy.yml",
    );
    assert!(
        flat(&out).contains("headwater-standard/taxonomy.yml is not a regular file"),
        "check names the device in the pinned package: {out}"
    );
    device("conformance.yml");
    let (status, _, err) = ended(
        &root,
        &["conformance"],
        "conformance read the device at conformance.yml",
    );
    assert_eq!(
        status.code(),
        Some(1),
        "conformance refuses the device: {err}"
    );
    assert!(
        flat(&err).contains("headwater-standard/conformance.yml is not a regular file"),
        "{err}"
    );
}

/// The base of a scratch tree that binds a socket. A socket path holds at
/// most 103 bytes on macOS and 107 on Linux, and a runner's `TMPDIR` can be
/// longer than that by itself. So the base is `TMPDIR` when `room` more
/// bytes still fit under it, and `/tmp` only when they do not (#2164).
fn socket_base(room: usize) -> std::path::PathBuf {
    let tmp = std::env::temp_dir();
    if tmp.as_os_str().len() + room <= 103 {
        tmp
    } else {
        std::path::PathBuf::from("/tmp")
    }
}

/// `socket_base` takes `TMPDIR` where the socket still fits under it, and
/// `/tmp` where it does not (#2164).
#[cfg(unix)]
#[test]
fn socket_base_takes_tmpdir_where_the_socket_fits_and_tmp_where_it_does_not() {
    // `TMPDIR` as `std::env::temp_dir` reads it on Unix. Unset, both answers
    // are `/tmp`, so run this with `TMPDIR` set to tell them apart.
    let set = std::env::var_os("TMPDIR").filter(|tmp| !tmp.is_empty() && tmp.len() <= 103);
    if let Some(tmp) = set {
        assert_eq!(socket_base(0), std::path::Path::new(&tmp));
    }
    assert_eq!(socket_base(104), std::path::Path::new("/tmp"));
}

/// A root under `socket_base`, because a socket path must be shorter than 108
/// bytes and a runner's temporary directory can be longer than that by
/// itself. It carries the declaration and the vendored package that
/// [`pinned`] carries, the maintained package source at
/// `taxonomy-source/headwater-standard`, and the bundle library that source
/// names at `docs/taxonomies`. Cargo runs a target's cases as threads of one
/// process, so `label` and not the pid alone keys the directory.
fn publishing(label: &str) -> Root {
    let name = format!("hw-pub-{}-{label}", std::process::id());
    // The deepest socket is `notes.md` in the package source.
    let room = 1 + name.len() + "/taxonomy-source/headwater-standard/notes.md".len();
    let at = socket_base(room).join(name);
    let _ = std::fs::remove_dir_all(&at);
    let repository = common::repository();
    std::fs::create_dir_all(at.join(".headwater")).expect("the directory is made");
    for name in ["taxonomy.yml", "taxonomy.lock", "overlay.yml"] {
        std::fs::copy(
            repository.join(".headwater").join(name),
            at.join(".headwater").join(name),
        )
        .expect("the declaration copies");
    }
    for tree in [
        ".headwater/packages",
        "taxonomy-source/headwater-standard",
        "docs/taxonomies",
    ] {
        common::copy(&repository.join(tree), &at.join(tree));
    }
    Root { at }
}

/// Make a member that is not a regular file at `at`: a named pipe, or a
/// socket, whose file stays after its listener is dropped.
fn special(kind: &str, at: &std::path::Path) {
    match kind {
        "pipe" => fifo(at),
        _ => drop(std::os::unix::net::UnixListener::bind(at).expect("the socket is bound")),
    }
}

/// `publish` reads every file under the package source, whether a manifest
/// key names it or not, and `vendor` and `diff` read every member of the
/// artifact they are given. A named pipe or a socket in either place is
/// refused before it is opened: the verb ends with exit 1 and names the
/// member, and `publish` writes nothing at `--out` (#1366, clause 12).
#[test]
fn taxonomy_publish_vendor_and_diff_finish_when_a_named_pipe_or_socket_is_a_member() {
    for kind in ["pipe", "socket"] {
        let root = publishing(&format!("refuse-{kind}"));
        let source = root.at.join("taxonomy-source/headwater-standard");
        let member = source.join("notes.md");
        special(kind, &member);
        let out = root.at.join("out");
        let publish = [
            "taxonomy",
            "publish",
            "--from",
            source.to_str().expect("utf-8"),
            "--out",
            out.to_str().expect("utf-8"),
        ];
        let (status, _, err) = ended(
            &root,
            &publish,
            &format!("taxonomy publish opened the {kind} at notes.md, and waited on it"),
        );
        assert_eq!(status.code(), Some(1), "publish refuses the {kind}: {err}");
        assert!(
            flat(&err).contains(&format!("{} is not a regular file", member.display())),
            "publish names the {kind}: {err}"
        );
        assert!(
            !out.exists(),
            "publish writes nothing at --out for a {kind}"
        );

        // The guard follows a link, so a link to a regular file inside the
        // package publishes as the file it names.
        std::fs::remove_file(&member).expect("the member is there to take out");
        std::os::unix::fs::symlink(source.join("package.yml"), &member).expect("the link is made");
        let linked = root.at.join("linked");
        let (status, _, err) = ended(
            &root,
            &[
                "taxonomy",
                "publish",
                "--from",
                source.to_str().expect("utf-8"),
                "--out",
                linked.to_str().expect("utf-8"),
            ],
            "taxonomy publish did not end on a link to a regular file",
        );
        assert_eq!(status.code(), Some(0), "a linked member publishes: {err}");
        assert_eq!(
            std::fs::read(linked.join("notes.md")).expect("the linked member is published"),
            std::fs::read(source.join("package.yml")).expect("the manifest reads"),
            "a link to a regular file inside the package publishes as that file"
        );

        // A clean publish, whose digest is the pin, then the same member
        // planted inside the artifact.
        std::fs::remove_file(&member).expect("the link is there to take out");
        let (status, _, err) = ended(
            &root,
            &publish,
            "taxonomy publish did not end on a clean source",
        );
        assert_eq!(status.code(), Some(0), "the clean source publishes: {err}");
        special(kind, &out.join("notes.md"));
        let artifact = out.to_str().expect("utf-8");
        for args in [
            vec!["taxonomy", "vendor", artifact],
            vec!["taxonomy", "diff", artifact, "--now", "2026-08-01"],
            vec!["taxonomy", "migrate", artifact, "--now", "2026-08-01"],
        ] {
            let verb = args.join(" ");
            let (status, _, err) = ended(
                &root,
                &args,
                &format!("{verb} opened the {kind} in the artifact, and waited on it"),
            );
            assert_eq!(status.code(), Some(1), "{verb} refuses the {kind}: {err}");
            assert!(
                flat(&err).contains("notes.md is not a regular file"),
                "{verb} names the {kind}: {err}"
            );
            // The member is not the release record, so the refusal does
            // not blame the record (#1567).
            assert!(
                !flat(&err).contains("release record"),
                "{verb} does not blame the release record for a member: {err}"
            );
            // `diff` and `migrate` read the artifact through one function,
            // which heads a member it cannot read as unreadable and never as
            // a divergence from the record.
            if args[1] != "vendor" {
                assert!(
                    flat(&err).contains(&format!("{artifact} cannot be read"))
                        && !flat(&err).contains("is not what its own"),
                    "{verb} heads an unreadable member as unreadable: {err}"
                );
            }
        }

        // The same file at `release.yml` is the record itself, so there
        // the refusal names the record.
        std::fs::remove_file(out.join("notes.md")).expect("the member is there to take out");
        std::fs::remove_file(out.join("release.yml")).expect("the record is there to take out");
        special(kind, &out.join("release.yml"));
        for args in [
            vec!["taxonomy", "vendor", artifact],
            vec!["taxonomy", "diff", artifact, "--now", "2026-08-01"],
        ] {
            let verb = args.join(" ");
            let (status, _, err) = ended(
                &root,
                &args,
                &format!("{verb} opened the {kind} at release.yml, and waited on it"),
            );
            assert_eq!(
                status.code(),
                Some(1),
                "{verb} refuses the {kind} record: {err}"
            );
            assert!(
                flat(&err).contains("the release record")
                    && flat(&err).contains("release.yml is not a regular file"),
                "{verb} names the record when the {kind} is the record: {err}"
            );
        }
    }
}
