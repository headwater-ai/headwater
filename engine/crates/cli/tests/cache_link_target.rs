// SPDX-License-Identifier: Apache-2.0
//! A warm `check` gives the cold verdict on a link whose target is not a
//! document of the corpus, after that target appears or goes (#2454).
//!
//! The corpus-scoped instance of `link.path.unresolved` reads every census row
//! that carries a document. A link to a file outside the corpus root, or to an
//! untyped file inside it, binds by asking the tree whether the file exists,
//! and no row of that read set carries the answer. Before #2454 a warm run
//! served the verdict the cache held, so a finding stayed after its target
//! was created and a pass stayed after its target was deleted. The binding of
//! every link now joins the key as a `resolution` line, and these cases hold
//! that through the binary, which `crates/check/tests/` cannot reach.

use crate::common;
use common::Root;

/// The fixture decision, which every case gives the links it needs.
const DECISION: &str = "docs/decisions/0001-the-warrant-a-person-set.md";

/// What a report says of a link whose path reaches nothing.
const UNRESOLVED: &str = "link.path.unresolved";

/// Append a paragraph that writes `links` to the fixture decision.
fn cite(root: &Root, links: &str) {
    let path = root.at.join(DECISION);
    let text = std::fs::read_to_string(&path).expect("the decision reads");
    std::fs::write(&path, format!("{text}\nThe test cites {links}.\n"))
        .expect("the decision writes");
}

/// Write `body` at `path` under the root, with its parent directories.
fn place(root: &Root, path: &str, body: &str) {
    let to = root.at.join(path);
    std::fs::create_dir_all(to.parent().expect("it has a parent")).expect("the directory is made");
    std::fs::write(to, body).expect("the file writes");
}

/// Run `check` warm and cold, assert that the two agree, and return the
/// warm report.
fn agree(root: &Root, step: &str) -> String {
    let warm = root.run(&["check"]);
    let cold = root.run(&["check", "--no-cache"]);
    assert_eq!(
        warm.out, cold.out,
        "{step}: a warm `check` served a verdict the tree no longer gives"
    );
    assert_eq!(
        warm.code, cold.code,
        "{step}: the warm and cold runs exit alike"
    );
    warm.out
}

/// The finding lines of a report that `rule` wrote. A finding opens with the
/// rule and its obligation in parentheses, and the census line that counts
/// the rule's instances does not.
fn findings<'a>(report: &'a str, rule: &str) -> Vec<&'a str> {
    let opening = format!("{rule} (");
    report
        .lines()
        .filter(|line| line.trim_start().starts_with(&opening))
        .collect()
}

/// The three steps of the issue: a link to a folder outside the corpus root
/// is unresolved, the folder is created, and a warm run reports nothing.
#[test]
fn a_warm_check_drops_an_unresolved_link_once_its_target_appears() {
    let root = Root::new("cache-link-appears");
    cite(&root, "[the scripts](../../scripts/)");

    let first = agree(&root, "before the target exists");
    assert_eq!(
        findings(&first, UNRESOLVED).len(),
        1,
        "the link to a missing folder is unresolved:\n{first}"
    );

    place(&root, "scripts/run.sh", "#!/bin/sh\n");
    let warm = agree(&root, "after the target appears");
    assert!(
        findings(&warm, UNRESOLVED).is_empty(),
        "the link resolves once its folder exists:\n{warm}"
    );
}

/// The reverse: a link that resolves passes warm, its target is deleted, and
/// a warm run reports it.
#[test]
fn a_warm_check_reports_a_link_once_its_target_is_removed() {
    let root = Root::new("cache-link-removed");
    place(&root, "scripts/run.sh", "#!/bin/sh\n");
    cite(&root, "[the runner](../../scripts/run.sh)");

    let first = agree(&root, "while the target exists");
    assert!(
        findings(&first, UNRESOLVED).is_empty(),
        "the link resolves while its file exists:\n{first}"
    );

    std::fs::remove_file(root.at.join("scripts/run.sh")).expect("the target is removed");
    let warm = agree(&root, "after the target is removed");
    assert_eq!(
        findings(&warm, UNRESOLVED).len(),
        1,
        "the link is unresolved once its file is gone:\n{warm}"
    );
}

/// A link to a folder and a link to a file that is not Markdown, both outside
/// the corpus root, and a link to an untyped file inside it, which binds to a
/// census row that carries no document and so is in no read set either.
/// Each of the three moves from unresolved to resolved with its target, and
/// a repeat run over an unchanged tree still serves from the cache.
#[test]
fn a_warm_check_follows_a_folder_a_file_and_an_untyped_file() {
    let root = Root::new("cache-link-kinds");
    cite(
        &root,
        "[the scripts](../../scripts/), [the runner](../../scripts/run.sh) and [the notes](../notes.txt)",
    );

    let first = agree(&root, "before any target exists");
    assert_eq!(
        findings(&first, UNRESOLVED).len(),
        3,
        "the three links are unresolved:\n{first}"
    );

    place(&root, "scripts/run.sh", "#!/bin/sh\n");
    let outside = agree(&root, "after the folder and the file appear");
    let left = findings(&outside, UNRESOLVED);
    assert_eq!(
        left.len(),
        1,
        "the folder and the file outside the root resolve:\n{outside}"
    );
    assert!(
        left[0].contains("notes.txt"),
        "the untyped file is still missing:\n{outside}"
    );

    place(&root, "docs/notes.txt", "notes\n");
    let inside = agree(&root, "after the untyped file appears");
    assert!(
        findings(&inside, UNRESOLVED).is_empty(),
        "every link resolves:\n{inside}"
    );

    // The key names the bindings and not the run, so a tree that did not
    // move serves every verdict from the cache.
    let repeat = root.run(&["check"]);
    assert_eq!(repeat.out, inside, "a repeat run reports the same");
    assert!(
        repeat.err.contains(" 0 evaluated"),
        "a repeat run over an unchanged tree evaluates nothing:\n{}",
        repeat.err
    );
}
