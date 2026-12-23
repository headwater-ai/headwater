// SPDX-License-Identifier: Apache-2.0
//! `headwater gate` names an allowance whose date falls between the day of
//! the run and the day it is asked about (#2437).
//!
//! An adoption task, a suppression directive, an `allow:` entry of the
//! repository file and a conformance waiver each hold through a date. The
//! runner applies that date after the cache, so no rule reads the clock for it
//! and the read set carried no line for it: a gate asked about the day after
//! the date named none of the four, on a tree where `check --strict` on that
//! day raises `adoption.task.expired`.
//!
//! The exit status is never the assertion here. This repository's barrier
//! rules make `gate` exit 1 on every corpus, so each case reads the lines and
//! holds them against the same gate asked about the last day the allowances
//! hold.

#![cfg(unix)]

mod common;
use common::Root;

/// The last day all four allowances hold.
const D: &str = "2027-03-18";
/// The first day none of them does.
const NEXT: &str = "2027-03-19";
/// The day of the run, before both.
const RUN: &str = "2027-01-01";

/// The decision that carries the directive, and the line the directive is on.
const DECISION: &str = "docs/decisions/0002-a-decision-with-a-directive.md";

/// What the gate says of each allowance, without the date: a `windowed` line
/// of the report prints the day asked about, so a date alone proves nothing.
const NAMED: [&str; 4] = [
    "adoption task AD-7 holds through",
    "the suppression of language.retired_term.used at \
     docs/decisions/0002-a-decision-with-a-directive.md:",
    "the `allow` entry for corpus.identifier.clash between services/a and services/b holds \
     through",
    "the waiver of pin.current holds through",
];

fn decision() -> String {
    format!(
        "---\nid: HW-DR-0002\ntitle: A decision with a directive\nstatus: current\n\
         status_since: 2026-08-01\nlast_verified: 2026-08-01\nsummary: One decision that \
         carries a suppression directive with a date.\nprovenance:\n  warrant: asserted\n  \
         agency: human\n  evidence_basis: unevidenced\n---\n\n# A decision with a \
         directive\n\n## Context\n\nA fixture. <!-- headwater \
         allow=language.retired_term.used scope=block until={D} reason=accepted_deviation \
         note=fixture -->\n\n## Decision\n\nIt is read.\n\n## Consequences\n\nThe gate names \
         its date.\n"
    )
}

/// The adoption block, in the shape `headwater infer --write` produces.
fn adoption() -> String {
    format!(
        "\nadoption:\n  tasks:\n    - id: AD-7\n      statement: \"The debt this fixture \
         declares\"\n      owner: \"a person\"\n      until: {D}\n      pairs:\n        - path: \
         docs/spec/taxonomy-model.md\n          rule: language.retired_term.used\n"
    )
}

fn append(at: &std::path::Path, file: &str, text: &str) {
    let path = at.join(file);
    let mut held = std::fs::read_to_string(&path).unwrap_or_default();
    held.push_str(text);
    std::fs::write(&path, held).expect("the file writes");
}

/// One corpus in a git work tree that holds all four allowances, each with the
/// one date `D`. `conformance` is the block the consumer declaration carries.
fn root(label: &str, conformance: &str) -> Root {
    let root = Root::shaped(label, |at| {
        std::fs::write(at.join(DECISION), decision()).expect("the decision writes");
        // Before the resolve, so the lock is written over the declaration the
        // checks then read and `taxonomy.lock.stale` stays out of the case.
        append(at, ".headwater/taxonomy.yml", conformance);
        append(
            at,
            ".headwater/corpora.yml",
            &format!(
                "allow:\n  - rule: corpus.identifier.clash\n    between: [services/a, \
                 services/b]\n    until: {D}\n    reason: accepted_deviation\n    note: a \
                 fixture\n"
            ),
        );
    });
    // The repository file is read at the git top level alone, so the root is
    // one.
    let made = std::process::Command::new("git")
        .args(["init", "--quiet"])
        .arg(&root.at)
        .status()
        .expect("git runs");
    assert!(made.success(), "git init");
    let lock = root.at.join(".headwater/taxonomy.lock");
    let text = std::fs::read_to_string(&lock).expect("the lock reads");
    assert!(!text.contains("\nadoption:\n"), "no authored block yet");
    std::fs::write(
        &lock,
        text.replacen("\nresolved:\n", &format!("{}\nresolved:\n", adoption()), 1),
    )
    .expect("the lock writes");
    root
}

const WAIVER: &str = "\nconformance:\n  waivers:\n    - rule: pin.current\n      reason: \
                      accepted_deviation\n      owner: a team\n      until: 2027-03-18\n";

/// The decisive fixture. One run before `D` reads all four allowances. A gate
/// asked about `D` names none of them, and a gate asked about the next day
/// names every one with its kind, what it is and `D`.
#[test]
fn a_gate_names_each_allowance_on_the_day_after_its_date_and_not_on_the_date() {
    let root = root("gate-expiries", WAIVER);
    let file = root.at.join("run.readset");
    let file = file.to_str().expect("the read set path is UTF-8");
    let ran = root.run(&["check", "--no-cache", "--now", RUN, "--read-set", file]);
    assert!(ran.code.is_some(), "{ran:?}");
    assert!(
        !ran.out.contains("taxonomy.lock.stale") && !ran.out.contains("refused"),
        "the fixture reads clean of the two findings that would confuse it: {ran:?}"
    );

    // The artifact: one line for each allowance the run read.
    let recorded = std::fs::read_to_string(file).expect("the read set reads");
    let expires: Vec<&str> = recorded
        .lines()
        .filter(|line| line.starts_with("expires "))
        .collect();
    assert_eq!(
        expires,
        [
            "expires adoption 2027-03-18 AD-7",
            "expires suppression 2027-03-18 language.retired_term.used \
             docs/decisions/0002-a-decision-with-a-directive.md:18",
            "expires allow 2027-03-18 corpus.identifier.clash services/a services/b",
            "expires waiver 2027-03-18 pin.current",
        ],
        "{recorded}"
    );

    // The control: the last day each one holds.
    let on = root.run(&["gate", "--read-set", file, "--now", D]);
    assert!(
        !on.err.contains("does not read as a read set"),
        "the gate reads the artifact: {on:?}"
    );
    assert!(on.out.contains("gate "), "the gate reported: {on:?}");
    for named in NAMED {
        assert!(
            !on.out.contains(named),
            "`{named}` is not named on {D}: {on:?}"
        );
    }
    assert!(!on.out.contains("has lapsed"), "{on:?}");

    // The day after.
    let after = root.run(&["gate", "--read-set", file, "--now", NEXT]);
    for named in NAMED {
        let line = after
            .out
            .lines()
            .find(|line| line.contains(named))
            .unwrap_or_else(|| panic!("`{named}` is named on {NEXT}: {after:?}"));
        assert!(
            line.contains(&format!("holds through {D}: it was in force on {RUN}"))
                && line.contains(&format!("it has lapsed on {NEXT}")),
            "{line}"
        );
    }
    assert!(
        after
            .out
            .contains("A waiver bears on `headwater conformance --level` and on no check"),
        "{after:?}"
    );

    // The machine form of the same answer.
    let json = root.run(&["gate", "--read-set", file, "--now", NEXT, "--json"]);
    assert_eq!(
        json.out.matches("\"reason\": \"expiry_crossed\"").count(),
        3,
        "the three allowances that void: {json:?}"
    );
    for member in [
        "\"version\": \"1.1\"",
        "\"kind\": \"adoption\"",
        "\"task\": \"AD-7\"",
        "\"kind\": \"suppression\"",
        "\"kind\": \"allow\"",
        "\"rule\": \"pin.current\"",
        "\"until\": \"2027-03-18\"",
    ] {
        assert!(json.out.contains(member), "{member}: {json:?}");
    }
    let quiet = root.run(&["gate", "--read-set", file, "--now", D, "--json"]);
    assert!(!quiet.out.contains("expiry_crossed"), "{quiet:?}");
    assert!(quiet.out.contains("\"waivers\": []"), "{quiet:?}");
}

/// The `--verbose` block of the report and the `--read-set` file are the same
/// bytes, so the waiver lines the CLI adds are in both.
#[test]
fn the_verbose_block_lists_the_expiries_the_file_lists() {
    let root = root("gate-expiries-verbose", WAIVER);
    let file = root.at.join("run.readset");
    let file = file.to_str().expect("the read set path is UTF-8");
    let ran = root.run(&[
        "check",
        "--no-cache",
        "--now",
        RUN,
        "--verbose",
        "--read-set",
        file,
    ]);
    let recorded = std::fs::read_to_string(file).expect("the read set reads");
    let expires: Vec<&str> = recorded
        .lines()
        .filter(|line| line.starts_with("expires "))
        .collect();
    assert_eq!(expires.len(), 4, "{recorded}");
    for line in expires {
        assert!(
            ran.out.lines().any(|printed| printed.trim() == line),
            "the report prints `{line}`: {}",
            ran.out
        );
    }
}

/// A `conformance` block that does not read moves no finding and no exit
/// status of `check`. Where a read set was asked for, one sentence on standard
/// error says that it lists no waiver, and the other three kinds are still
/// listed.
#[test]
fn a_conformance_block_that_does_not_read_is_said_once_and_moves_no_verdict() {
    const SENTENCE: &str = "the read set lists no waiver";
    let sound = root("gate-expiries-sound", WAIVER);
    let broken = root("gate-expiries-broken", "\nconformance:\n  level: 3\n");
    let file = broken.at.join("run.readset");
    let file = file.to_str().expect("the read set path is UTF-8");

    let plain = broken.run(&["check", "--no-cache", "--now", RUN]);
    assert!(
        !plain.err.contains(SENTENCE),
        "nothing is said where no read set was asked for: {plain:?}"
    );
    let asked = broken.run(&["check", "--no-cache", "--now", RUN, "--read-set", file]);
    assert_eq!(asked.err.matches(SENTENCE).count(), 1, "{asked:?}");
    assert_eq!(asked.code, plain.code, "the exit status does not move");
    assert_eq!(asked.out, plain.out, "the report does not move");

    let reference = sound.run(&["check", "--no-cache", "--now", RUN]);
    assert!(!reference.err.contains(SENTENCE), "{reference:?}");
    assert_eq!(
        plain.code, reference.code,
        "the block that does not read moves no exit status"
    );
    let strict = broken.run(&["check", "--no-cache", "--now", RUN, "--strict"]);
    let strict_reference = sound.run(&["check", "--no-cache", "--now", RUN, "--strict"]);
    assert_eq!(strict.code, strict_reference.code, "{strict:?}");

    let recorded = std::fs::read_to_string(file).expect("the read set is still written");
    let kinds: Vec<&str> = recorded
        .lines()
        .filter_map(|line| line.strip_prefix("expires "))
        .filter_map(|rest| rest.split(' ').next())
        .collect();
    assert_eq!(kinds, ["adoption", "suppression", "allow"], "{recorded}");
}
