// SPDX-License-Identifier: Apache-2.0
//! Something is at an output path, and the engine cannot read it
//! ([#2603](https://github.com/headwater-ai/headwater/issues/2603)).
//!
//! A read that fails for a reason other than an absent file is not an absent
//! file. `headwater generate` took the one for the other, and it wrote over an
//! authored file that is not UTF-8. Each case runs the built binary over a
//! scratch copy of the `answered-export` fixture and compares the bytes at
//! the path, read as bytes, with the bytes the case put there.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT: AtomicU64 = AtomicU64::new(0);

/// The path the engine defines, which no declaration names.
const DESCRIPTOR: &str = ".headwater/corpus.json";
/// A declared `graph_export` output of the fixture.
const DECLARED: &str = "exports/control.json";
/// A second generated file. Each case removes it, so that the run has a write
/// to make and the case can see that the run did not make it.
const OTHER: &str = "exports/filtered.json";

const WITHHELD: &str = "not written, because the run refused before it wrote this file";

/// Latin-1: `é` is the one byte `0xe9`, which is not UTF-8.
const LATIN_1: &[u8] = b"caf\xe9 authored\n";
/// UTF-16, little endian, with a byte order mark: `hi\n`.
const UTF_16: &[u8] = b"\xff\xfeh\x00i\x00\n\x00";

/// A directory that is removed when this value is dropped.
struct Scratch(PathBuf);

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

impl std::ops::Deref for Scratch {
    type Target = Path;
    fn deref(&self) -> &Path {
        &self.0
    }
}

fn scratch() -> Scratch {
    let suffix = NEXT.fetch_add(1, Ordering::Relaxed);
    let path = std::env::temp_dir().join(format!(
        "headwater-cli-generate-unreadable-{}-{suffix}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&path);
    std::fs::create_dir_all(&path).expect("the scratch directory is made");
    Scratch(path)
}

fn copy_tree(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).expect("the directory is made");
    for entry in std::fs::read_dir(from).expect("the directory reads") {
        let entry = entry.expect("the entry reads");
        let target = to.join(entry.file_name());
        match entry.path().is_dir() {
            true => copy_tree(&entry.path(), &target),
            false => {
                std::fs::copy(entry.path(), &target).expect("the file copies");
            }
        }
    }
}

/// The exit status and both streams of one verb over `root`.
fn run(root: &Path, args: &[&str]) -> (Option<i32>, String) {
    let output = Command::new(env!("CARGO_BIN_EXE_headwater"))
        .args(args)
        .arg("--root")
        .arg(root)
        .output()
        .expect("the binary runs");
    (
        output.status.code(),
        format!(
            "{}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        ),
    )
}

/// The closing sentence of a verb that exits 1: its standard error alone,
/// because a line of the report can hold the same words.
fn closing(root: &Path, args: &[&str]) -> String {
    let output = Command::new(env!("CARGO_BIN_EXE_headwater"))
        .args(args)
        .arg("--root")
        .arg(root)
        .output()
        .expect("the binary runs");
    let said = String::from_utf8_lossy(&output.stderr).into_owned();
    assert_eq!(
        output.status.code(),
        Some(1),
        "`{}` said:\n{said}",
        args.join(" ")
    );
    said
}

/// Run a verb and hold its exit status, and give what it said.
fn exits(root: &Path, args: &[&str], code: i32) -> String {
    let (found, said) = run(root, args);
    assert_eq!(found, Some(code), "`{}` said:\n{said}", args.join(" "));
    said
}

/// The fixture with a resolved lock and every projection generated.
fn generated() -> Scratch {
    let root = scratch();
    copy_tree(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/answered-export"),
        &root,
    );
    std::fs::rename(root.join("packages"), root.join(".headwater/packages"))
        .expect("the package moves");
    exits(&root, &["taxonomy", "resolve"], 0);
    exits(&root, &["generate"], 0);
    root
}

/// The line the report prints under `path`.
fn under<'a>(said: &'a str, path: &str) -> &'a str {
    said.split_once(path)
        .and_then(|(_, rest)| rest.lines().nth(1))
        .unwrap_or_default()
}

/// The line under an output that the engine cannot read: it says so, it gives
/// a reason, and it claims neither that nothing is there nor that the engine
/// read a marker.
fn holds_the_refusal(said: &str, path: &str, case: &str) {
    let line = under(said, path);
    assert!(
        line.contains("this engine cannot read"),
        "{case} says {line:?}:\n{said}"
    );
    assert!(!line.contains("not committed"), "{case} says {line:?}");
    assert!(
        !line.contains("carries no generated-file marker"),
        "{case} says {line:?}"
    );
    match path {
        DECLARED => assert!(
            line.contains("The `graph_export` declaration with output `exports/control.json`"),
            "{case} names no declaration: {line:?}"
        ),
        _ => assert!(
            line.contains("The engine defines this path itself"),
            "{case} does not say whose path it is: {line:?}"
        ),
    }
}

/// Two encodings at two paths. `generate` leaves the bytes as they were and
/// writes no other file, and it and `generate --check` both exit 1 with the
/// same line.
#[test]
fn generate_leaves_a_file_that_is_not_utf_8_as_it_was() {
    for (encoding, bytes) in [("Latin-1", LATIN_1), ("UTF-16", UTF_16)] {
        for path in [DECLARED, DESCRIPTOR] {
            let case = format!("{encoding} at {path}");
            let root = generated();
            std::fs::write(root.join(path), bytes).expect("the bytes are written");
            std::fs::remove_file(root.join(OTHER)).expect("the other file goes");

            let (code, said) = run(&root, &["generate"]);
            assert_eq!(
                std::fs::read(root.join(path)).expect("the path still reads as bytes"),
                bytes,
                "{case}: the run wrote over the file:\n{said}"
            );
            assert_eq!(code, Some(1), "{case}:\n{said}");
            assert!(
                !root.join(OTHER).exists(),
                "{case}: the run wrote {OTHER} before it refused:\n{said}"
            );
            holds_the_refusal(&said, path, &case);
            assert!(
                under(&said, OTHER).contains(WITHHELD),
                "{case}: {OTHER} says {:?}:\n{said}",
                under(&said, OTHER)
            );

            let (code, said) = run(&root, &["generate", "--check"]);
            assert_eq!(code, Some(1), "{case}, under --check:\n{said}");
            holds_the_refusal(&said, path, &format!("{case}, under --check"));
        }
    }
}

/// A marked file that has gone corrupt is refused too: the engine reads no
/// marker out of bytes that it cannot decode.
#[test]
fn generate_leaves_a_marked_file_with_one_bad_byte_as_it_was() {
    let root = generated();
    let mut bytes = std::fs::read(root.join(DECLARED)).expect("the generated file reads");
    bytes.extend_from_slice(b"\xff\n");
    std::fs::write(root.join(DECLARED), &bytes).expect("the bytes are written");

    let said = exits(&root, &["generate"], 1);
    assert_eq!(
        std::fs::read(root.join(DECLARED)).expect("the path still reads as bytes"),
        bytes,
        "the run wrote over the file:\n{said}"
    );
    holds_the_refusal(&said, DECLARED, "a marked file with one bad byte");
}

/// A directory at an output path is something the engine cannot read, and
/// the run writes nothing.
#[test]
fn generate_refuses_a_directory_at_an_output_path_before_it_writes() {
    let root = generated();
    std::fs::remove_file(root.join(DECLARED)).expect("the file goes");
    std::fs::create_dir(root.join(DECLARED)).expect("the directory is made");
    std::fs::remove_file(root.join(OTHER)).expect("the other file goes");

    let said = exits(&root, &["generate", "--check"], 1);
    holds_the_refusal(&said, DECLARED, "a directory, under --check");
    let said = exits(&root, &["generate"], 1);
    holds_the_refusal(&said, DECLARED, "a directory");
    assert!(root.join(DECLARED).is_dir(), "the directory is gone");
    assert!(!root.join(OTHER).exists(), "the run wrote {OTHER}:\n{said}");
}

/// Nothing at the path is still an absent file: a write makes it, and a check
/// says that the run would.
#[test]
fn an_absent_output_is_still_written() {
    let root = generated();
    std::fs::remove_file(root.join(DECLARED)).expect("the file goes");
    let said = exits(&root, &["generate", "--check"], 1);
    assert!(
        under(&said, DECLARED).contains("not committed, and this run would write it"),
        "{said}"
    );
    let said = exits(&root, &["generate"], 0);
    assert_eq!(under(&said, DECLARED).trim(), "written", "{said}");
    assert!(root.join(DECLARED).is_file());
}

/// `headwater export --into` runs the same pass over the published
/// directory, so it leaves the same file as it was and writes nothing. It
/// writes the projections that the tree does not commit, so the case states
/// `committed: false` on both graph exports.
#[test]
fn export_into_leaves_a_file_that_is_not_utf_8_as_it_was() {
    let root = scratch();
    copy_tree(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/answered-export"),
        &root,
    );
    std::fs::rename(root.join("packages"), root.join(".headwater/packages"))
        .expect("the package moves");
    let package = root.join(".headwater/packages/acme-answered-export/taxonomy.yml");
    let declared = std::fs::read_to_string(&package).expect("the package reads");
    let stated = declared.replace(
        "    format: json\n",
        "    format: json\n    committed: false\n",
    );
    assert_eq!(stated.matches("committed: false").count(), 2, "{stated}");
    std::fs::write(&package, stated).expect("the package is written");
    exits(&root, &["taxonomy", "resolve"], 0);

    let into = scratch();
    let at = into.to_string_lossy().into_owned();
    exits(&root, &["export", "--into", &at], 0);
    assert!(
        into.join(DECLARED).is_file(),
        "the export publishes {DECLARED}"
    );
    assert!(into.join(OTHER).is_file(), "the export publishes {OTHER}");
    std::fs::write(into.join(DECLARED), LATIN_1).expect("the bytes are written");
    std::fs::remove_file(into.join(OTHER)).expect("the other file goes");

    let (code, said) = run(&root, &["export", "--into", &at]);
    assert_eq!(
        std::fs::read(into.join(DECLARED)).expect("the path still reads as bytes"),
        LATIN_1,
        "the export wrote over the file:\n{said}"
    );
    assert_eq!(code, Some(1), "{said}");
    assert!(
        !into.join(OTHER).exists(),
        "the export wrote {OTHER} before it refused:\n{said}"
    );
    holds_the_refusal(&said, DECLARED, "export --into");
}

/// A file with no read permission is something the engine cannot read, and
/// it is not an absent file. A process that reads the file anyway, as root
/// does, skips the case.
#[cfg(unix)]
#[test]
fn generate_refuses_a_file_with_no_read_permission_before_it_writes() {
    use std::os::unix::fs::PermissionsExt;
    let root = generated();
    let at = root.join(DECLARED);
    std::fs::write(&at, "mine\n").expect("the file is written");
    std::fs::set_permissions(&at, std::fs::Permissions::from_mode(0o000)).expect("the mode is set");
    if std::fs::read(&at).is_ok() {
        return;
    }
    std::fs::remove_file(root.join(OTHER)).expect("the other file goes");

    let said = exits(&root, &["generate"], 1);
    holds_the_refusal(&said, DECLARED, "no read permission");
    assert!(!root.join(OTHER).exists(), "the run wrote {OTHER}:\n{said}");
    let said = exits(&root, &["generate", "--check"], 1);
    holds_the_refusal(&said, DECLARED, "no read permission, under --check");
}

/// A regular file where the directory of an output belongs is not an absent
/// file. `--check` does not call the output `not committed`, and a write
/// refuses before it writes anything. The descriptor is the one output that is
/// not below the file, so it is the one that can show a write.
///
/// Linux gives this read an error kind of its own, and Windows gives the kind
/// of an absent file. So a run that asks the error kind alone fails this case
/// on Windows and passes it on Linux.
#[test]
fn an_output_below_a_regular_file_is_unread_and_stops_the_write() {
    const FILE: &str = "a file, and not a directory\n";
    let root = generated();
    std::fs::remove_dir_all(root.join("exports")).expect("the directory goes");
    std::fs::write(root.join("exports"), FILE).expect("the file is written");
    std::fs::remove_file(root.join(DESCRIPTOR)).expect("the descriptor goes");

    let said = exits(&root, &["generate", "--check"], 1);
    holds_the_refusal(&said, DECLARED, "below a regular file, under --check");

    let said = exits(&root, &["generate"], 1);
    holds_the_refusal(&said, DECLARED, "below a regular file");
    assert!(
        !root.join(DESCRIPTOR).exists(),
        "the run wrote {DESCRIPTOR}:\n{said}"
    );
    assert_eq!(
        std::fs::read_to_string(root.join("exports")).expect("the file reads"),
        FILE
    );
}

/// The instruction that `generate --check` gives for drift.
const RUN_GENERATE: &str = "Run `headwater generate`";
const GENERATE_REFUSES: &str = "`headwater generate` refuses";

/// `generate --check` tells a reader to run `headwater generate` only where
/// that command repairs the finding (#2720). It refuses on a file that it
/// cannot read and on an unmarked file, with or without a drift beside them.
#[test]
fn the_closing_sentence_of_a_check_names_generate_only_where_it_repairs() {
    for (label, bytes) in [("unread", LATIN_1), ("occupied", b"mine\n")] {
        for drift in [false, true] {
            let root = generated();
            std::fs::write(root.join(DECLARED), bytes).expect("the bytes are written");
            if drift {
                std::fs::remove_file(root.join(OTHER)).expect("the other file goes");
            }
            let said = closing(&root, &["generate", "--check"]);
            assert!(
                said.contains(GENERATE_REFUSES) && !said.contains(RUN_GENERATE),
                "{label}, drift {drift}: {said}"
            );
            // The sentence is true: the command it names does refuse.
            exits(&root, &["generate"], 1);
        }
    }

    let root = generated();
    let mut stale = std::fs::read(root.join(DECLARED)).expect("the generated file reads");
    stale.extend_from_slice(b"\n");
    std::fs::write(root.join(DECLARED), stale).expect("the bytes are written");
    let said = closing(&root, &["generate", "--check"]);
    assert!(
        said.contains(RUN_GENERATE) && !said.contains(GENERATE_REFUSES),
        "stale: {said}"
    );
    exits(&root, &["generate"], 0);
}

/// `export --check` claims a difference only for an export that it compared
/// (#2720).
#[test]
fn export_check_says_that_it_did_not_read_an_export() {
    const DIFFERS: &str = "is not what this corpus and this lock produce";
    const NOT_READ: &str = "did not read";
    let root = generated();
    std::fs::write(root.join(DECLARED), LATIN_1).expect("the bytes are written");
    let said = closing(&root, &["export", "--check"]);
    assert!(
        said.contains(NOT_READ) && !said.contains(DIFFERS),
        "unread alone: {said}"
    );

    std::fs::remove_file(root.join(OTHER)).expect("the other file goes");
    let said = closing(&root, &["export", "--check"]);
    assert!(
        said.contains(NOT_READ) && said.contains(DIFFERS),
        "unread and missing: {said}"
    );

    std::fs::remove_file(root.join(DECLARED)).expect("the unreadable file goes");
    let said = closing(&root, &["export", "--check"]);
    assert!(
        said.contains(DIFFERS) && !said.contains(NOT_READ),
        "missing alone: {said}"
    );
}

/// The line names the declaration that owns the path by its own kind and by
/// its `output` as the taxonomy writes it, which for a shelf index is a
/// template and not the path.
#[test]
fn the_refusal_names_a_shelf_index_by_its_kind_and_its_template() {
    const INDEX: &str = "docs/answers/README.md";
    let root = scratch();
    copy_tree(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/answered-export"),
        &root,
    );
    std::fs::rename(root.join("packages"), root.join(".headwater/packages"))
        .expect("the package moves");
    let package = root.join(".headwater/packages/acme-answered-export/taxonomy.yml");
    let declared = std::fs::read_to_string(&package).expect("the package reads");
    assert!(declared.contains("projections:\n"), "{declared}");
    let with_index = declared.replace(
        "projections:\n",
        "projections:\n  - {kind: shelf_index, for: [answers], output: \"{shelf}/README.md\"}\n",
    );
    std::fs::write(&package, with_index).expect("the package is written");
    exits(&root, &["taxonomy", "resolve"], 0);
    exits(&root, &["generate"], 0);
    assert!(root.join(INDEX).is_file(), "the fixture has no shelf index");
    std::fs::write(root.join(INDEX), LATIN_1).expect("the bytes are written");

    let said = exits(&root, &["generate"], 1);
    assert_eq!(
        std::fs::read(root.join(INDEX)).expect("the path still reads as bytes"),
        LATIN_1,
        "the run wrote over the file:\n{said}"
    );
    let line = under(&said, INDEX);
    assert!(
        line.contains("this engine cannot read"),
        "{line:?}:\n{said}"
    );
    assert!(
        line.contains("The `shelf_index` declaration"),
        "the line names another kind: {line:?}"
    );
    assert!(
        line.contains("with output `{shelf}/README.md`"),
        "the line does not name the output as the taxonomy writes it: {line:?}"
    );
}
