// SPDX-License-Identifier: Apache-2.0
//! #2719: a verb that finds nothing at an argument does not print the argument
//! where it can be a signed address.
//!
//! `taxonomy vendor`, `taxonomy diff`, `taxonomy migrate` and `releases
//! --index` each read an argument as a path unless it is a location that the
//! verb takes, and a message about a path names the path whole. The query of a
//! signed address is a credential, and an address with a mistyped scheme is
//! read as a path.
//!
//! The first table holds the addresses and the second table holds the paths.
//! Each row of the first is read for the parts of the argument and not for
//! the argument, because `vendor` printed a normalized copy too: `x:/h/a?..`
//! for `x://h/a?..`.
//!
//! #2735 widened the rule to `taxonomy publish`, to a stray argument, to
//! `--root` and to the names that `releases` takes. The last three cases hold
//! those, in both directions.
//!
//! `no_fetch.rs` holds the rows of `vendor` and `releases` again, in the build
//! without the `fetch` feature. No row here opens a connection.

use std::path::{Path, PathBuf};
use std::process::Command;

/// A digest of the right shape, so that `vendor` reaches its argument.
const PIN: &str = "sha256:0000000000000000000000000000000000000000000000000000000000000000";

const VERBS: [&str; 4] = ["vendor", "diff", "migrate", "releases"];

/// A scratch path that is removed when this value is dropped, so a test that
/// panics leaves no tree in the temporary directory (#2164).
struct Scratch(PathBuf);

impl std::ops::Deref for Scratch {
    type Target = Path;
    fn deref(&self) -> &Path {
        &self.0
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// A new, empty directory for one case. Each case passes its own label,
/// because cargo runs the cases as threads of one process.
fn scratch(label: &str) -> Scratch {
    let dir =
        Scratch(std::env::temp_dir().join(format!("hw-argument-{label}-{}", std::process::id())));
    let _ = std::fs::remove_dir_all(&*dir);
    std::fs::create_dir_all(&*dir).expect("the scratch directory is made");
    dir
}

/// Run `verb` on `argument` in `root`: the exit code and the two streams.
fn run(root: &Path, verb: &str, argument: &str, json: bool) -> (Option<i32>, String, String) {
    let mut command = Command::new(env!("CARGO_BIN_EXE_headwater"));
    command.current_dir(root);
    match verb {
        "vendor" => command.args(["taxonomy", "vendor", argument, "--expect", PIN]),
        "releases" => command.args(["releases", "--index", argument]),
        _ => command.args(["taxonomy", verb, argument]),
    };
    if json {
        command.arg("--json");
    }
    let output = command
        .arg("--root")
        .arg(root)
        .output()
        .expect("the binary runs");
    (
        output.status.code(),
        String::from_utf8_lossy(&output.stdout).into_owned(),
        String::from_utf8_lossy(&output.stderr).into_owned(),
    )
}

/// Every address with nothing at it is refused by each verb, and no stream
/// holds a part of it. The first two rows are the two that the issue names. The
/// last row goes through a file, so on Unix the error is not that nothing was
/// found.
#[test]
fn an_address_that_is_read_as_a_path_is_refused_and_no_part_of_it_is_printed() {
    let root = scratch("address");
    std::fs::write(root.join("file"), "").expect("the file writes");
    let mut printed = Vec::new();
    for argument in [
        "ftp://h.test/a?sig=SEC",
        "https:/h.test/a?sig=SEC",
        "ftp:/h.test/a?sig=SEC",
        "//h.test/a?sig=SEC",
        "x://h.test/a?sig=SEC",
        "https//h.test/a?sig=SEC",
        "https:h.test/a#SEC",
        "h.test/a?sig=SEC",
        "https:/u:SEC@h.test/a",
        "u:SEC@h.test/a",
        "u:SEC@h",
        " https://h.test/a?sig=SEC",
        "file/h.test/a?sig=SEC",
        "SEC@h.test/a",
        "x://SEC@h.test/a",
        "x://SEC@h.test",
    ] {
        for verb in VERBS {
            let (code, stdout, stderr) = run(&root, verb, argument, false);
            assert_eq!(code, Some(1), "{verb} {argument:?}:\n{stderr}");
            assert_eq!(stdout, "", "{verb} {argument:?}");
            if ["SEC", "sig", "h.test"]
                .iter()
                .any(|part| stderr.contains(part))
            {
                printed.push(format!("{verb} {argument:?}:\n{stderr}"));
            }
        }
    }
    assert!(
        printed.is_empty(),
        "{} runs printed a part of the argument:\n{}",
        printed.len(),
        printed.join("\n")
    );
    // `--to` does not move the refusal: it is decided before a version is read.
    for verb in ["diff", "migrate"] {
        let output = Command::new(env!("CARGO_BIN_EXE_headwater"))
            .current_dir(&*root)
            .args(["taxonomy", verb, "https:/h.test/a?sig=SEC", "--to", ">=1"])
            .arg("--root")
            .arg(&*root)
            .output()
            .expect("the binary runs");
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert_eq!(output.status.code(), Some(1), "{verb} --to:\n{stderr}");
        assert!(output.stdout.is_empty(), "{verb} --to printed an answer");
        for part in ["SEC", "sig", "h.test"] {
            assert!(
                !stderr.contains(part),
                "{verb} --to printed {part:?}:\n{stderr}"
            );
        }
    }
}

/// `diff` and `migrate` take no location, so a well-formed `https://` address
/// is refused there as every other address is. `vendor` and `releases` fetch
/// it, and `vendor_fetch.rs` and `releases.rs` hold what they print.
#[test]
fn a_well_formed_location_is_not_printed_by_a_verb_that_takes_none() {
    let root = scratch("location");
    for argument in ["https://h.test/a?sig=SEC", "HTTP://u:SEC@h.test/a"] {
        for verb in ["diff", "migrate"] {
            // A refusal under `--json` writes no document (HW-DR-0043).
            for json in [false, true] {
                let (code, stdout, stderr) = run(&root, verb, argument, json);
                assert_eq!(code, Some(1), "{verb} {argument:?}:\n{stderr}");
                assert_eq!(stdout, "", "{verb} {argument:?}");
                for part in ["SEC", "sig", "h.test"] {
                    assert!(
                        !stderr.contains(part),
                        "{verb} {argument:?} printed {part:?}:\n{stderr}"
                    );
                }
                assert!(
                    stderr.contains("takes a directory") && stderr.contains("and no location"),
                    "the refusal does not say what the verb takes:\n{stderr}"
                );
            }
        }
    }
}

/// The refusal says why the argument is absent from it, and how to have a path
/// named.
#[test]
fn the_refusal_names_the_way_to_have_a_path_named_in_full() {
    let root = scratch("remedy");
    for verb in VERBS {
        let (_, _, stderr) = run(&root, verb, "h.test/a?sig=SEC", false);
        for part in [
            "Nothing opens at this argument",
            "an address can hold a credential",
            "open the path with `./`",
        ] {
            assert!(
                stderr.contains(part),
                "{verb} does not say {part:?}:\n{stderr}"
            );
        }
        assert!(
            !stderr.contains("release.yml") && !stderr.contains("does not open"),
            "{verb} read the argument as a path:\n{stderr}"
        );
    }
}

/// The opposite direction: a path that something is at is named in full, and
/// so is an absent path that opens with `./`. A Windows file name cannot hold
/// a `?`, so the rows that hold one run on Unix alone.
#[test]
fn a_real_path_and_an_explicit_path_are_named_in_full() {
    let root = scratch("path");
    let mut real = vec!["real#f", "u@h/a"];
    let mut named = vec![
        "./no#x",
        "../no#x",
        "plain",
        "dist/@acme/pkg@1.2",
        "@acme/pkg",
        "pkg@1.2",
    ];
    if cfg!(unix) {
        real.extend(["real?q=1#f", "u:q@h"]);
        named.extend(["./no?x", "/no-such-root/no?x"]);
    }
    for path in &real {
        std::fs::create_dir_all(root.join(path)).expect("the directory is made");
    }
    for argument in real.into_iter().chain(named) {
        for verb in VERBS {
            let (code, _, stderr) = run(&root, verb, argument, false);
            assert_eq!(code, Some(1), "{verb} {argument:?}:\n{stderr}");
            assert!(
                stderr.contains(argument),
                "{verb} does not name {argument:?}:\n{stderr}"
            );
        }
    }
}

/// Run the binary in `root` with `arguments` and no `--root` of its own.
fn told(root: &Path, arguments: &[&str]) -> (Option<i32>, String, String) {
    let output = Command::new(env!("CARGO_BIN_EXE_headwater"))
        .current_dir(root)
        .args(arguments)
        .output()
        .expect("the binary runs");
    (
        output.status.code(),
        String::from_utf8_lossy(&output.stdout).into_owned(),
        String::from_utf8_lossy(&output.stderr).into_owned(),
    )
}

/// A release index that opens and lists one package with no release.
fn an_index(root: &Path) {
    std::fs::write(
        root.join("index.json"),
        r#"{"format":1,"engine":[],"packages":{"a/b":[]}}"#,
    )
    .expect("the index writes");
}

/// #2735: `{}` in each row is the argument. Every row is run with each address,
/// and every offender is collected before the assertion.
#[test]
fn no_argument_of_the_shape_of_an_address_is_printed_by_publish_the_parser_or_the_root() {
    let root = scratch("every-verb");
    an_index(&root);
    let rows = [
        "taxonomy publish --out out --from {}",
        "taxonomy publish --out out --assembly {}",
        "taxonomy publish --out out --package {}",
        "taxonomy publish --out out --clear-killed --from {}",
        "taxonomy publish --check --from {}",
        "taxonomy publish --out out --assembly x --from {}",
        "taxonomy publish --out out --package a/b --root {}",
        "check {}",
        "taxonomy vendor a {}",
        "check --{}",
        "check -- -{}",
        "{}",
        "{} more",
        "taxonomy {}",
        "taxonomy {} more",
        "hook {}",
        "probe {}",
        "sweep {}",
        "json {}",
        "help {}",
        "help taxonomy {}",
        "check --now {}",
        "check --strict={}",
        "completions {}",
        "check --root {}",
        "taxonomy resolve --root {}",
        "mcp --root {}",
        "init --root {}",
        "derived --root {}",
        "releases {} --index index.json",
        "releases a/b --index index.json --range {}",
    ];
    let mut printed = Vec::new();
    for row in rows {
        for address in [
            "https:/h.test/a?sig=SEC",
            "https://h.test/a?sig=SEC",
            "SEC@h.test/a",
            "x://SEC@h.test/a",
            // `clap` drops an escape sequence from the text that it renders,
            // and a refusal is split at a newline.
            "https:/h.test/\u{1b}[31ma\nb?sig=SEC",
        ] {
            let arguments: Vec<String> = row
                .split(' ')
                .map(|word| word.replace("{}", address))
                .collect();
            let arguments: Vec<&str> = arguments.iter().map(String::as_str).collect();
            let (code, stdout, stderr) = told(&root, &arguments);
            assert_eq!(code, Some(1), "{arguments:?}:\n{stderr}");
            assert_eq!(stdout, "", "{arguments:?}");
            assert!(!stderr.is_empty(), "{arguments:?} says nothing");
            // `init` refuses an absent root and does not print it, so the text
            // alone says that the guard decided and not the verb.
            assert!(
                !row.contains("--root") || stderr.contains("`--root` takes"),
                "{arguments:?} reached the verb:\n{stderr}"
            );
            if ["SEC", "sig", "h.test"]
                .iter()
                .any(|part| stderr.contains(part))
            {
                printed.push(format!("{arguments:?}:\n{stderr}"));
            }
        }
    }
    assert!(
        printed.is_empty(),
        "{} runs printed a part of the argument:\n{}",
        printed.len(),
        printed.join("\n")
    );
    assert!(!root.join("out").exists(), "a refused publish wrote");
}

/// The opposite direction of the case above: the rest of each refusal stays,
/// and a value that cannot be an address is named in full.
#[test]
fn an_ordinary_argument_is_named_by_publish_the_parser_and_the_root() {
    let root = scratch("ordinary");
    an_index(&root);
    std::fs::create_dir_all(root.join("r#1/.headwater")).expect("the root is made");
    for (row, says) in [
        ("check docs", "'docs'"),
        ("check --nonsense", "'--nonsense'"),
        ("check --now soon", "'soon'"),
        ("check --now h/a?sig=SEC", "for '--now <"),
        ("check --now h/a?sig=SEC", "a date written `YYYY-MM-DD`"),
        ("chekc", "`chekc` is not a verb"),
        ("taxonomy reslove", "`taxonomy reslove` is not a verb"),
        ("hook wirte", "`hook wirte` is not a verb"),
        ("help chekc", "`chekc` is not a verb"),
        ("taxonomy publish --out out --from absent", "absent"),
        ("taxonomy publish --out out --from ./no#x", "./no#x"),
        ("taxonomy publish --out out --assembly ./no#x", "./no#x"),
        ("taxonomy publish --check --from ./no#x", "./no#x"),
        ("check --root absent", "absent"),
        ("check --root ./no#x", "./no#x"),
        // Something is at this root, so a message names it.
        ("taxonomy resolve --root r#1", "r#1"),
        ("releases no/such --index index.json", "`no/such`"),
        // A `\` ends the segment after `//`, so the `@` is not in its place.
        (
            "releases dir//a\\pkg@1.2 --index index.json",
            "`dir//a\\pkg@1.2`",
        ),
        ("releases a/b --index index.json --range soon", "soon"),
        // The space after the colon opens the reason.
        (
            "releases a/b --index index.json --range zz",
            "`--range zz` does not read as a requirement range: ",
        ),
    ] {
        let arguments: Vec<&str> = row.split(' ').collect();
        let (code, _, stderr) = told(&root, &arguments);
        assert_eq!(code, Some(1), "{row}:\n{stderr}");
        assert!(
            stderr.contains(says),
            "{row} does not say {says}:\n{stderr}"
        );
    }
}

/// A verb that reads no root answers as it did, because a hook that fails must
/// not stop its session. The runs start inside a git repository, because git
/// names a directory that it cannot enter, and only a verb that asks git shows
/// it: `derived` printed the root there and not in a plain directory.
#[test]
fn a_verb_that_reads_no_root_is_not_refused_for_an_absent_one() {
    let root = scratch("no-root");
    an_index(&root);
    let made = Command::new("git")
        .args(["init", "--quiet"])
        .current_dir(&*root)
        .status()
        .expect("git runs");
    assert!(made.success(), "the repository is made");
    for row in [
        "completions bash",
        "help check",
        "hook intent",
        "hook read",
        "hook write",
        "hook touch",
        "hook review",
        "releases --index index.json",
    ] {
        let mut arguments = vec!["--root", "absent#SEC"];
        arguments.extend(row.split(' '));
        let (code, stdout, stderr) = told(&root, &arguments);
        assert_eq!(code, Some(0), "{row}:\n{stderr}");
        assert!(!stderr.contains("SEC"), "{row}:\n{stderr}");
        assert!(!stdout.contains("SEC"), "{row}:\n{stdout}");
    }
    // These refuse for a reason of their own, and not for the root. `--root` is
    // first in each row, because an unknown word takes every word after it.
    for row in ["json field", "nonsense", "merge-driver o a b nothing.md"] {
        let mut arguments = vec!["--root", "absent#SEC"];
        arguments.extend(row.split(' '));
        let (_, _, stderr) = told(&root, &arguments);
        assert!(
            !stderr.contains("SEC") && !stderr.contains("`--root` takes"),
            "{row}:\n{stderr}"
        );
    }
}
