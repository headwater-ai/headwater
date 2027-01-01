// SPDX-License-Identifier: Apache-2.0
//! A key of the consumer declaration that this engine does not read, named on
//! every verb that reads the declaration (#2550).
//!
//! The engine took the keys it knew and never looked at the others. So
//! `overlays:` in place of `overlay:` dropped the whole overlay out of the lock
//! at exit 0, and no message named the key.
//!
//! # The cases
//!
//! The first case is the decisive one: three misspelled keys, one at each level
//! the reading covers, and `check` names each one with the version of the
//! engine while its standard output and its exit status stay as they were. The
//! next case holds the same for each other verb that reads the declaration.
//! The rest hold what gives no line, what gives a line beside a refusal, and
//! the shape of the line.

use crate::common::{copy, repository, root_name, scratch_base, Ran, Root};
use headwater_resolve::release::ENGINE;
use std::path::Path;

const DECLARATION: &str = ".headwater/taxonomy.yml";

/// A clean corpus of two documents, with a published release of the next
/// version of its package under `artifact`, for the verbs that read one.
fn corpus(label: &str) -> Root {
    let at = scratch_base().join(root_name(label));
    let trees = Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/printed/trees");
    copy(&trees.join("base"), &at);
    copy(&trees.join("next"), &at);
    let root = Root { at };
    let from = root.at.join(".next/acme-printed");
    let out = root.at.join("artifact");
    let published = root.run(&[
        "taxonomy",
        "publish",
        "--from",
        from.to_str().expect("the path is text"),
        "--out",
        out.to_str().expect("the path is text"),
    ]);
    assert_eq!(published.code, Some(0), "{published:?}");
    root
}

/// Write the declaration again with each `(from, to)` replaced once.
fn edit(root: &Root, edits: &[(&str, &str)]) {
    let path = root.at.join(DECLARATION);
    let mut text = std::fs::read_to_string(&path).expect("the declaration reads");
    for (from, to) in edits {
        assert!(text.contains(from), "{from:?} is in {text}");
        text = text.replacen(from, to, 1);
    }
    std::fs::write(path, text).expect("the declaration writes");
}

/// One key that the engine does not read, at each level the reading covers.
const MISSPELLED: [(&str, &str); 2] = [
    (
        "  version: 1.0.0\n",
        "  version: 1.0.0\n  overlays: o.yml\n",
    ),
    (
        "  root: docs\n",
        "  root: docs\n  siets: [secret-value]\n\ndeliverd: []\n",
    ),
];

/// The lines of standard error that name a key the engine does not read.
fn named(ran: &Ran) -> Vec<&str> {
    ran.err
        .lines()
        .filter(|line| line.contains("does not read it"))
        .collect()
}

/// The line for one key, as the engine writes it.
fn line(place: &str, key: &str) -> String {
    format!(
        "headwater: {DECLARATION} states the {place} {key}, and engine {ENGINE} does not read it"
    )
}

/// Standard output with the path of the root taken out, and with no digest of
/// the declaration, which the read set of a run records.
fn out(root: &Root, ran: &Ran) -> String {
    ran.out
        .replace(&root.at.display().to_string(), "<root>")
        .lines()
        .filter(|line| !line.contains(DECLARATION) || !line.contains("sha256:"))
        .map(|line| format!("{line}\n"))
        .collect()
}

/// Run `arguments` over `root`, where `<artifact>` is its published release. A
/// publish into that directory is refused, because it is not empty.
fn run(root: &Root, arguments: &[&str]) -> Ran {
    let artifact = root.at.join("artifact").display().to_string();
    let arguments: Vec<&str> = arguments
        .iter()
        .map(|word| match *word {
            "<artifact>" => artifact.as_str(),
            word => word,
        })
        .collect();
    root.run(&arguments)
}

/// Run `arguments` over a corpus without the three keys and over one with them,
/// and hold the second to the first, with one line for each key.
fn held(arguments: &[&str]) {
    let plain = corpus("unread-key-plain");
    let before = run(&plain, arguments);
    assert_eq!(named(&before), Vec::<&str>::new(), "{arguments:?}");

    let root = corpus("unread-key-misspelled");
    edit(&root, &MISSPELLED);
    let after = run(&root, arguments);
    assert_eq!(
        named(&after),
        [
            line("key", "\"taxonomy.overlays\""),
            line("key", "\"corpus.siets\""),
            line("top-level key", "\"deliverd\""),
        ],
        "{arguments:?}: {after:?}"
    );
    assert!(!after.err.contains("secret-value"), "{}", after.err);
    assert_eq!(after.code, before.code, "{arguments:?}: {after:?}");
    assert_eq!(out(&root, &after), out(&plain, &before), "{arguments:?}");
}

/// The decisive case.
#[test]
fn a_check_names_each_key_the_engine_does_not_read_and_changes_nothing_else() {
    held(&["check", "--now", "2026-01-15"]);
}

#[test]
fn a_strict_check_names_each_key_and_keeps_its_exit_status() {
    held(&["check", "--strict", "--now", "2026-01-15"]);
}

/// Every other verb that reads the declaration, each through its own entry.
/// `check --fix` loads the corpus twice in one process, and prints once.
#[test]
fn every_verb_that_reads_the_declaration_names_each_key_once() {
    for arguments in [
        &["check", "--fix", "--now", "2026-01-15"][..],
        &["taxonomy", "validate"],
        &["taxonomy", "resolve"],
        &["taxonomy", "resolve", "--check"],
        &["taxonomy", "audit", "--now", "2026-01-15"],
        &["taxonomy", "publish", "--out", "<artifact>"],
        &["taxonomy", "vendor"],
        &["route", "recovery"],
        &["explain", "docs/answers/context.md"],
        &["generate", "--check"],
        &["conformance", "--now", "2026-01-15"],
        &["infer", "--now", "2026-01-15"],
        &["import"],
        &["mcp", "--now", "2026-01-15"],
        &["init", "--harness", "--check"],
        &["init", "--harness"],
        &["init", "--git"],
    ] {
        held(arguments);
    }
}

/// The two verbs that take a published artifact, and that load the corpus a
/// second time under the candidate taxonomy.
#[test]
fn diff_and_migrate_name_each_key_once() {
    for verb in ["diff", "migrate"] {
        let root = corpus("unread-key-artifact");
        let arguments = [
            "taxonomy",
            verb,
            "<artifact>",
            "--to",
            "2.0.0",
            "--now",
            "2026-01-15",
        ];
        let before = run(&root, &arguments);
        assert_eq!(before.code, Some(0), "{verb}: {before:?}");
        edit(&root, &MISSPELLED);
        let after = run(&root, &arguments);
        assert_eq!(named(&after).len(), 3, "{verb}: {after:?}");
        assert_eq!(after.code, before.code, "{verb}: {after:?}");
        assert_eq!(out(&root, &after), out(&root, &before), "{verb}");
    }
}

/// A misspelled required key gives the line and the refusal of the missing key
/// together, on each verb that reads the declaration by an entry of its own.
#[test]
fn a_misspelled_required_key_is_named_beside_the_refusal() {
    for arguments in [
        &["check"][..],
        &["taxonomy", "validate"],
        &["taxonomy", "resolve"],
        &["taxonomy", "publish", "--out", "<artifact>"],
        &["taxonomy", "vendor"],
        &["taxonomy", "diff", "<artifact>"],
        &["route", "recovery"],
    ] {
        let root = corpus("unread-key-required");
        edit(&root, &[("  package:", "  packge:")]);
        let ran = run(&root, arguments);
        assert_eq!(ran.code, Some(1), "{arguments:?}: {ran:?}");
        assert_eq!(
            named(&ran),
            [line("key", "\"taxonomy.packge\"")],
            "{arguments:?}: {ran:?}"
        );
        assert!(
            ran.err.contains("`taxonomy.package` names the package"),
            "{arguments:?}: {}",
            ran.err
        );
    }
}

/// `import` reads its own block before it loads the corpus, and refuses there
/// when the block is not one it reads.
#[test]
fn an_import_with_a_misspelled_block_names_the_key_beside_the_refusal() {
    let root = corpus("unread-key-import");
    edit(&root, &[("\nimports:", "\nimport:")]);
    let ran = root.run(&["import"]);
    assert_eq!(ran.code, Some(1), "{ran:?}");
    assert_eq!(
        named(&ran),
        [line("top-level key", "\"import\"")],
        "{ran:?}"
    );
    assert!(ran.err.contains("declares no import"), "{}", ran.err);
}

/// A top-level key that starts with a lower-case `x-` belongs to the adopter
/// (HW-DR-0185), and the promise covers no other key.
#[test]
fn an_adopter_key_gives_no_line_at_the_top_level_in_lower_case_alone() {
    let root = corpus("unread-key-adopter");
    edit(
        &root,
        &[(
            "  root: docs\n",
            "  root: docs\n  x-inside: 1\n\nx-acme:\n  siets: {deliverd: [1]}\nx-: 2\nX-acme: 3\nxacme: 4\n",
        )],
    );
    let ran = root.run(&["check", "--now", "2026-01-15"]);
    assert_eq!(
        named(&ran),
        [
            line("key", "\"corpus.x-inside\""),
            line("top-level key", "\"X-acme\""),
            line("top-level key", "\"xacme\""),
        ],
        "{ran:?}"
    );
}

/// A control character in a quoted key is written as an escape, so the line
/// stays one line.
#[test]
fn a_key_with_a_newline_in_it_is_named_on_one_line() {
    let root = corpus("unread-key-newline");
    edit(
        &root,
        &[("  root: docs\n", "  root: docs\n  \"si\\net\\e[2Js\": 1\n")],
    );
    let ran = root.run(&["check", "--now", "2026-01-15"]);
    assert_eq!(
        named(&ran),
        [line("key", "\"corpus.si\\net\\u{1b}[2Js\"")],
        "{ran:?}"
    );
}

/// This repository's own declaration states no key that the engine does not
/// read.
#[test]
fn this_repository_states_no_key_the_engine_does_not_read() {
    let ran = Root {
        at: repository_copy(),
    }
    .run(&["taxonomy", "validate"]);
    assert!(ran.err.contains("headwater: "), "the verb refused: {ran:?}");
    assert_eq!(named(&ran), Vec::<&str>::new(), "{ran:?}");
}

/// The declaration of this repository alone. `validate` refuses the copy for
/// the package it does not hold, after it has read the declaration.
fn repository_copy() -> std::path::PathBuf {
    let at = scratch_base().join(root_name("unread-key-repository"));
    std::fs::create_dir_all(at.join(".headwater")).expect("the directory is made");
    std::fs::copy(repository().join(DECLARATION), at.join(DECLARATION))
        .expect("the declaration copies");
    at
}
