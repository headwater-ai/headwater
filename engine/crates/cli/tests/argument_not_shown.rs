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
//! #2760 made it one rule at the standard error writer, so the walk below
//! takes its verbs, operands and options from the parser and lists none.
//!
//! `no_fetch.rs` holds the rows of `vendor` and `releases` again, in the build
//! without the `fetch` feature. No row here opens a connection.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use crate::common::Root;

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

/// Every command line of the parser: the root, each verb, and each second word.
/// The root and a verb with second words take an unknown word as an operand.
fn every_line() -> Vec<(Vec<String>, clap::Command)> {
    fn walk(line: &[String], command: &clap::Command, out: &mut Vec<(Vec<String>, clap::Command)>) {
        out.push((line.to_vec(), command.clone()));
        for word in command.get_subcommands() {
            let next = [line, &[word.get_name().to_string()]].concat();
            walk(&next, word, out);
        }
    }
    let mut root = headwater_cli::command();
    root.build();
    let mut out = Vec::new();
    walk(&[], &root, &mut out);
    out
}

/// The runs of one command line, with `{}` for the address: it is each
/// operand, and it is the value of each option that takes one.
fn lines(leaf: &[String], command: &clap::Command) -> Vec<Vec<String>> {
    let mut tails: Vec<Vec<String>> = [1, 2, 4].map(|count| vec!["{}".to_string(); count]).into();
    for option in command.get_arguments() {
        let (Some(long), true) = (option.get_long(), option.get_action().takes_values()) else {
            continue;
        };
        let count = option
            .get_num_args()
            .map_or(1, |range| range.min_values().max(1));
        for (before, value) in [("", "{}"), ("x", "{}"), ("{}", "{}"), ("x", "a={}")] {
            let mut tail: Vec<String> = before.split_whitespace().map(String::from).collect();
            tail.push(format!("--{long}"));
            tail.extend(std::iter::repeat_n(value.to_string(), count));
            tails.push(tail);
        }
    }
    let line = leaf.join(" ");
    // The two old verbs that can open a connection. `releases` asks a live
    // host with no index, and `vendor` with no operand reads the declared
    // location. A new verb needs no line here.
    if line == "taxonomy vendor" {
        tails.retain(|tail| !tail[0].starts_with("--"));
    }
    for tail in &mut tails {
        if line == "releases" && !tail.iter().any(|word| word == "--index") {
            tail.extend(["--index", "./none"].map(String::from));
        }
    }
    tails
        .into_iter()
        .map(|tail| [leaf, &tail[..]].concat())
        .collect()
}

/// A corpus with a lock, in a repository with one commit, so that a verb which
/// asks git goes on to read its arguments.
fn a_repository(label: &str) -> Root {
    let root = Root::new(label);
    for line in [
        &["init", "--quiet"][..],
        &["add", "--all"],
        &["commit", "--quiet", "--message", "one"],
    ] {
        let made = Command::new("git")
            .args(["-c", "user.name=t", "-c", "user.email=t@h.test"])
            .args(["-c", "commit.gpgsign=false", "-c", "core.hooksPath=none"])
            .args(line)
            .current_dir(&root.at)
            .status()
            .expect("git runs");
        assert!(made.success(), "git {line:?}");
    }
    root
}

/// Run the binary in `root` with nothing on standard input.
fn told_in(root: &Root, arguments: &[String]) -> (Option<i32>, String, String) {
    let output = root
        .command()
        .current_dir(&root.at)
        .args(arguments)
        .stdin(Stdio::null())
        .output()
        .expect("the binary runs");
    (
        output.status.code(),
        String::from_utf8_lossy(&output.stdout).into_owned(),
        String::from_utf8_lossy(&output.stderr).into_owned(),
    )
}

/// The path and the rest of an address whose query and fragment hold a part of
/// the credential behind each separator, so that a verb which splits a value
/// anywhere and prints one part alone prints `SECRET`. A verb that writes the
/// value in another form, such as a slug, prints the letters of `Signed-Word9`.
const DENSE: &str = "a?s=SECRET1/SECRET2*x/[SECRET3]/SECRET4.md&t=SECRET5=SECRET6,SECRET7:\
                     SECRET8@SECRET9;{SECRET10}/Signed-Word9#SECRET11/SECRET12*/SECRET13";

/// Whether a stream holds a part of the credential of the walk or the table, as
/// typed or as letters and digits alone.
fn leaks(stream: &str) -> bool {
    stream.contains("SECRET") || reduced(stream).contains("signedword9")
}

/// The letters and digits of a text, in lower case.
fn reduced(text: &str) -> String {
    let kept = text.chars().filter(|c| c.is_alphanumeric());
    kept.flat_map(char::to_lowercase).collect()
}

/// #2760: no verb prints an operand or an option value that can be a signed
/// address, on standard error at any exit status, or on standard output of a
/// run that fails.
///
/// The host of the address is new in each run, because a verb can make a
/// directory at the address, and a path that something is at is named in full.
/// The address has one slash, so no verb reads it as a location.
#[test]
fn no_verb_of_the_command_line_prints_an_address_in_a_refusal() {
    let root = a_repository("walk");
    let (mut runs, mut hidden, mut printed) = (0, 0, Vec::new());
    let mut reached = Vec::new();
    for (leaf, command) in every_line() {
        for line in lines(&leaf, &command) {
            for shape in ["a?sig=SECRET", DENSE] {
                runs += 1;
                let address = format!("https:/h{runs}.example.org/{shape}");
                let arguments: Vec<String> = line
                    .iter()
                    .map(|word| word.replace("{}", &address))
                    .collect();
                let (code, stdout, stderr) = told_in(&root, &arguments);
                assert!(
                    matches!(code, Some(0 | 1)),
                    "{arguments:?} ends with {code:?}:\n{stderr}"
                );
                hidden += usize::from(stderr.contains("[not shown]"));
                if leaks(&stderr) || (code != Some(0) && leaks(&stdout)) {
                    printed.push(format!("{arguments:?}:\n{stdout}{stderr}"));
                }
            }
        }
        reached.push(leaf.join(" "));
    }
    println!(
        "{hidden} of {runs} runs hid a value, over {} command lines",
        reached.len()
    );
    assert!(
        printed.is_empty(),
        "{} of {runs} runs printed the address:\n{}",
        printed.len(),
        printed.join("\n")
    );
    // The walk is not vacuous: it reached the verbs, and refusals hid a value.
    for verb in ["explain", "gate", "taxonomy vendor", "probe record"] {
        assert!(
            reached.iter().any(|leaf| leaf == verb),
            "{verb}: {reached:?}"
        );
    }
    assert!(
        reached.len() >= 56 && hidden * 3 > runs,
        "{} command lines, and {hidden} of {runs} runs hid a value",
        reached.len()
    );
}

/// The register that `split` reads in the two cases below.
fn a_register(root: &Root) {
    std::fs::write(
        root.at.join("register.md"),
        "# R\n\n| ID | Title |\n|---|---|\n| Q1 | One |\n",
    )
    .expect("the register writes");
}

/// A verb prints some values in another spelling than the typed one: an escape
/// as text, `\` as `/`, a path with its empty segments gone, one line or one
/// segment alone, or one half of a pair.
#[test]
fn no_other_spelling_of_an_address_is_printed() {
    let root = a_repository("spelling");
    a_register(&root);
    let rows = [
        "explain {}",
        "show {}",
        "neighbors {}",
        "import {}",
        "json field {}",
        "sweep report {}",
        "probe record {}",
        "gate --read-set {}",
        "conformance --level {}",
        "export --format {}",
        "export --profile {}",
        "infer --headers {}",
        "infer --move {} {}",
        "split {} --kind decision --title Title",
        "split register.md --kind {} --title Title",
        "split register.md --kind decision --title {}",
        "split register.md --kind decision --title Title --into {}",
        "split register.md --kind decision --title Title --field {}",
        "split register.md --kind decision --title Title --field Title={}",
        "new decision --title T --directory {}",
        "new decision --title T --relates cites={}",
        "new decision --title T --relates {}=x",
        "new decision --title T --relates governs={}",
        "new decision --title T --relates governs={}#region",
        "new decision --title T --facet status={}",
        "new decision --title T --facet {}",
        "new {} --title T",
        "change {}",
        "observe --commit {}",
        "check --read-set {}",
        "check --register {}",
        // The parser refuses these, and it names one half of the first.
        "check --{}",
        "check --now {}",
        // A document that one of these writes is in the report of a later
        // `check`, so they are last.
        "new decision --title {} --directory docs/elsewhere",
        "new decision --title {} --file-name README",
        "new decision --title {}",
    ];
    let shapes = [
        "ftp://h{}.example.org//a/./?sig=SECRET",
        "u:SECRET@h{}.example.org/a/",
        "https:/h{}.example.org/\u{1b}[31ma\nb?sig=SECRET",
        "https:/h{}.example.org/a?sig=\nSECRET",
        "https:\\h{}.example.org\\a?sig=SECRET",
        "https:/h{}.example.org/a?s=\"q\"\\&sig=SECRET.x,y",
        "https:/h{}.example.org/a\u{202e}b\t?sig=SECRET",
        "https:/h{}.example.org/a?sig=ab/SECRET",
        "https:/h{}.example.org/a?sig=ab/SECRET.md#f/g.md",
        " https:/h{}.example.org/a?sig=SECRET ",
        "::h{}.example.org/a\n?sig=SECRET",
        "?SECRET",
        // The anchor of `governs` is split at its last `#`, and a message names
        // a region alone where the path before it is a pattern.
        "https:/h{}.example.org/a?x=1#SECRET",
        "https:/h{}.example.org/a?x=1#eyJhbGci.SECRET.c2ln",
        "https:/h{}.example.org/a*#SECRET-tok_en",
        "https:/h{}.example.org/a?x=1#b#SECRET",
        "https:/h{}.example.org/a?sig=SECRET#b",
        "https:/h{}.example.org/a#SECRET#b",
        // `new --directory` names one segment alone where it holds a glob
        // character.
        "https:/h{}.example.org/a#access_token=ab/ZqXj*SECRET",
        "https:/h{}.example.org/a?sig=ab/SECRET*",
        "https:/h{}.example.org/a?sig=ab/[SECRET]/b",
        "https:/u:ab/SECRET*/b@h{}.example.org/a",
        &format!("https:/h{{}}.example.org/{DENSE}"),
        "https:/h{}.example.org/a?sig=\nSigned-Word9",
        "https:/Signed_Word9:@h{}.example.org/a",
        "Signed.Word9@h{}.example.org/a",
        "pw:Signed-Word9=x@h{}.example.org",
    ];
    let (mut runs, mut printed) = (0, Vec::new());
    for row in rows {
        for shape in shapes {
            runs += 1;
            let address = shape.replace("{}", &runs.to_string());
            let arguments: Vec<String> = row
                .split(' ')
                .map(|word| word.replace("{}", &address))
                .collect();
            let (code, stdout, stderr) = told_in(&root, &arguments);
            if leaks(&stderr) || (code != Some(0) && leaks(&stdout)) {
                printed.push(format!("{arguments:?}:\n{stdout}{stderr}"));
            }
        }
    }
    assert!(
        printed.is_empty(),
        "{} of {runs} runs printed the address:\n{}",
        printed.len(),
        printed.join("\n")
    );
}

/// A document at a path that holds the slug of `title`, and then a second one
/// at the same path, which the verb refuses. It returns the refusal.
fn refused_twice(root: &Root, title: &str) -> String {
    let line = ["new", "interface_contract", "--title", title].map(String::from);
    let (code, stdout, stderr) = told_in(root, &line);
    assert_eq!(code, Some(0), "{title:?}:\n{stderr}");
    let at = stdout.lines().next().unwrap_or_default().to_string();
    let (code, _, stderr) = told_in(root, &line);
    assert_eq!(code, Some(1), "{title:?}:\n{at}\n{stderr}");
    assert!(stderr.contains("is already there"), "{title:?}:\n{stderr}");
    stderr
}

/// The slug of a title that is a signed address is no spelling of the address,
/// and it holds each letter and digit of the signature.
#[test]
fn the_slug_of_a_signed_address_is_not_printed() {
    let root = a_repository("slug");
    for (n, query) in [
        "X-Amz-Signature=deadbeefcafe0123",
        "sig=Ab_9-Xy.Zq~77-KpLm",
        "sig=Zz/11+Yy/22+Xx/33==&b=1",
    ]
    .into_iter()
    .enumerate()
    {
        let title = format!("https:/h{n}.example.org/a?{query}");
        let stderr = refused_twice(&root, &title);
        let start = format!("docs/interfaces/https-h{n}-example-org-a-[not shown].md is");
        assert!(stderr.contains(&start), "{title:?}:\n{stderr}");
    }
}

/// The opposite direction: a title that is no address leaves the names that a
/// refusal needs, and so does an anchor whose text is in no other word.
#[test]
fn a_title_with_a_mark_leaves_the_names_of_a_refusal() {
    let root = a_repository("title");
    let title = "Is this done? The interface contract stays";
    let stderr = refused_twice(&root, title);
    let path = "docs/interfaces/is-this-done-the-interface-contract-stays.md";
    assert!(stderr.contains(path), "{stderr}");
    // The path of the refusal has seven letters of the anchor, `interfa`.
    let stderr = refused_twice(&root, "docs/none.md#interfax");
    let path = "docs/interfaces/docs-none-md-";
    assert!(stderr.contains(path), "{stderr}");
    for title in ["C# decisions", "Why? #27 in docs/decisions/x"] {
        let line = ["new", "decision", "--title", title, "--directory", "docs/x"];
        let (code, _, stderr) = told_in(&root, &line.map(String::from));
        assert_eq!(code, Some(1), "{title:?}:\n{stderr}");
        assert!(stderr.contains("the shelf `decisions`"), "{stderr}");
        assert!(!stderr.contains("[not shown]"), "{title:?}:\n{stderr}");
    }
    let absent = "docs/none.md#the-warrant";
    let (code, _, stderr) = told_in(&root, &["explain", absent].map(String::from));
    assert_eq!(code, Some(1), "{stderr}");
    assert!(stderr.contains("[not shown]"), "{stderr}");
    assert!(!stderr.contains("warrant"), "{stderr}");
}

/// The opposite direction: a value that names a path or a word is named, and a
/// text on standard output is not changed.
#[test]
fn a_value_that_names_a_path_or_a_word_is_named_by_a_verb_that_refuses_it() {
    let root = a_repository("named");
    std::fs::write(root.at.join("r#1"), "{").expect("the file writes");
    let document = "docs/decisions/0001-the-warrant-a-person-set.md#x";
    for (row, says) in [
        ("explain no/such", "no/such"),
        ("conformance --level L9", "L9"),
        ("gate --read-set ./no#x", "./no#x"),
        ("gate --read-set=./no#x", "./no#x"),
        ("gate --read-set r#1", "r#1"),
        (&format!("explain {document}"), document),
    ] {
        let arguments: Vec<String> = row.split(' ').map(String::from).collect();
        let (code, _, stderr) = told_in(&root, &arguments);
        assert_eq!(code, Some(1), "{row}:\n{stderr}");
        assert!(stderr.contains(says), "{row} does not name it:\n{stderr}");
        assert!(!stderr.contains("[not shown]"), "{row}:\n{stderr}");
    }
    let (code, stdout, _) = told_in(&root, &["route".into(), "why? #27".into()]);
    assert_eq!(code, Some(0), "{stdout}");
    assert!(stdout.contains("why? #27"), "{stdout}");
}

/// A value that something is at is named, whether that is below `--root` or
/// below the working directory.
#[test]
fn a_value_that_something_is_at_below_either_directory_is_named() {
    let root = a_repository("two-roots");
    std::fs::write(root.at.join("r#1"), "{").expect("the file writes");
    let elsewhere = scratch("elsewhere");
    std::fs::write(elsewhere.join("r#2"), "{").expect("the file writes");
    for (value, shown) in [("r#1", true), ("r#2", true), ("r#3", false)] {
        let output = root
            .command()
            .current_dir(&*elsewhere)
            .args(["explain", value, "--root"])
            .arg(&root.at)
            .output()
            .expect("the binary runs");
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert_eq!(output.status.code(), Some(1), "{stderr}");
        assert_eq!(stderr.contains(value), shown, "{value}:\n{stderr}");
        assert_eq!(stderr.contains("[not shown]"), !shown, "{value}:\n{stderr}");
    }
}

/// Every writer of standard error in this crate applies the rule. `main.rs`
/// shadows the macros, so each of its lines reaches `emit`, and the one line
/// with the standard macro is in `vendor_argument::complain`.
#[test]
fn no_module_writes_to_standard_error_past_the_rule() {
    fn files(at: &Path, out: &mut Vec<PathBuf>) {
        for entry in std::fs::read_dir(at).expect("the directory reads") {
            let path = entry.expect("the entry reads").path();
            match path.is_dir() {
                true => files(&path, out),
                false => out.push(path),
            }
        }
    }
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut all = Vec::new();
    files(&source, &mut all);
    let mut writers = Vec::new();
    for path in all {
        let name = path
            .strip_prefix(&source)
            .expect("it is below")
            .display()
            .to_string();
        let text = std::fs::read_to_string(&path).expect("the source reads");
        for line in text.lines().map(str::trim) {
            // `paint.rs` asks whether the stream is a terminal, and writes nothing.
            let writes = line.contains("std::eprint")
                || (line.contains("io::stderr") && !line.contains("is_terminal"))
                || (name != "main.rs" && ["eprint!", "eprintln!"].iter().any(|m| line.contains(m)));
            if writes && !line.starts_with("//") {
                writers.push(format!("{name}: {line}"));
            }
        }
    }
    writers.sort();
    assert_eq!(
        writers,
        [
            "main.rs: let mut stream = std::io::stderr().lock();",
            "main.rs: let mut stream = std::io::stderr().lock();",
            "vendor_argument.rs: eprintln!(\"headwater: {}\", without_addresses(&why));",
        ],
        "each writer of standard error calls `without_addresses`, so add none past it"
    );
}
