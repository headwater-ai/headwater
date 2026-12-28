// SPDX-License-Identifier: Apache-2.0
//! A `governs` pattern can open with `**/`, and it is read over the files git
//! tracks (#2461, HW-DR-0074).
//!
//! Every case starts from the stub root, one decision whose `governs` list is
//! the case's own, a tracked `a/x.scala`, and a `target/z.scala` that
//! `.gitignore` covers. The decisive case adds a file in a new top-level
//! folder: before `git add` the edge still reaches one entry, and after it
//! the edge reaches two, with no edit to the decision. That is the folder a
//! pattern written per top-level folder misses.
//!
//! Each git command is fenced at the root's parent, so a `TMPDIR` inside a
//! work tree does not put that work tree above the root (#1192). The engine
//! inherits the same fence from [`Root::command`], so the case with no
//! `git init` is outside every work tree.

use crate::common;
use common::{fence, Root};
use std::process::Command;

/// The decision every case writes.
const DECISION: &str = "docs/decisions/0002-the-decision-that-governs-every-scala-file.md";

/// The decision's identifier.
const ID: &str = "HW-DR-0002";

/// The decision, with one `governs` edge for each of `targets`.
fn decision(targets: &[&str]) -> String {
    let edges: String = targets
        .iter()
        .map(|target| format!("    - to: \"{target}\"\n"))
        .collect();
    format!(
        "---\nid: {ID}\ntitle: The decision that governs every Scala file\nstatus: current\n\
         status_since: 2026-08-01\nlast_verified: 2026-08-01\nsummary: One decision that \
         governs every Scala file.\nprovenance:\n  warrant: asserted\n  agency: human\n  \
         evidence_basis: unevidenced\nrelations:\n  governs:\n{edges}---\n\n# The decision \
         that governs every Scala file\n\n## Context\n\nA fixture.\n\n## Decision\n\nIt \
         governs the Scala files.\n\n## Consequences\n\nThe check reads it.\n"
    )
}

/// The stub root with the decision over `targets`, `a/x.scala`, an ignored
/// `target/z.scala`, and, where `git` is set, a work tree whose index holds
/// every file that is not ignored.
fn root(label: &str, targets: &'static [&'static str], git: bool) -> Root {
    let root = Root::shaped(label, move |at| {
        let claims = at.join(".headwater/ids/decision_id");
        std::fs::create_dir_all(&claims).expect("the claim directory is made");
        std::fs::write(at.join(DECISION), decision(targets)).expect("the decision writes");
        // The claim file, so that `identifier.claim.missing`, an error, does
        // not stand in for the finding a case reads.
        std::fs::write(claims.join(ID), format!("{DECISION}\n")).expect("the claim writes");
        for path in ["a/x.scala", "target/z.scala"] {
            let to = at.join(path);
            std::fs::create_dir_all(to.parent().expect("it has a parent"))
                .expect("the directory is made");
            std::fs::write(to, "object X\n").expect("the source writes");
        }
        std::fs::write(at.join(".gitignore"), "target/\n").expect("the ignore file writes");
    });
    if git {
        run_git(&root, &["init", "-q"]);
        run_git(&root, &["add", "-A"]);
    }
    root
}

/// Run git at the root, fenced at its parent, and require it to succeed.
fn run_git(root: &Root, arguments: &[&str]) {
    let mut command = Command::new("git");
    command.arg("-C").arg(&root.at).args(arguments);
    fence(&mut command, &root.at);
    let output = command.output().expect("git runs");
    assert!(
        output.status.success(),
        "git {arguments:?}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

/// A scalar of a JSON finding, as text.
fn text(map: &headwater_yaml::Mapping, key: &str) -> String {
    let value = &map
        .get(key)
        .unwrap_or_else(|| panic!("the finding has `{key}`: {map:?}"))
        .value;
    let scalar = value
        .as_scalar()
        .unwrap_or_else(|| panic!("`{key}` is a scalar: {value:?}"));
    headwater_yaml::core_schema::as_str(scalar).to_string()
}

/// The message of every `relation.target.unresolved` finding of `check`, as
/// `severity: message`.
fn unresolved(root: &Root) -> Vec<String> {
    let ran = root.run(&["check", "--format", "json"]);
    assert!(
        matches!(ran.code, Some(0 | 1)),
        "check reports rather than refuses: {ran:?}"
    );
    let report = headwater_yaml::load(&ran.out)
        .unwrap_or_else(|errors| panic!("stdout is one JSON document: {errors:?}\n{ran:?}"))
        .value;
    report
        .as_map()
        .and_then(|map| map.get("findings"))
        .and_then(|findings| findings.value.as_seq())
        .expect("the report has a list of findings")
        .iter()
        .filter_map(|finding| finding.value.as_map())
        .filter(|finding| text(finding, "rule") == "relation.target.unresolved")
        .map(|finding| {
            format!(
                "{}: {}",
                text(finding, "severity"),
                text(finding, "message")
            )
        })
        .collect()
}

/// The line `explain` prints for the decision's edge onto `pattern`.
fn edge(root: &Root, pattern: &str) -> String {
    let ran = root.run(&["explain", ID]);
    assert_eq!(ran.code, Some(0), "{}{}", ran.out, ran.err);
    ran.out
        .lines()
        .find(|line| line.contains(pattern))
        .unwrap_or_else(|| panic!("explain names no edge onto `{pattern}`:\n{}", ran.out))
        .to_string()
}

/// The decisive case. The pattern binds over the tracked files. A file in a
/// new top-level folder is not reached until git tracks it, and then it is,
/// with no edit to the decision. The ignored `target/z.scala` is never
/// counted.
#[test]
fn a_leading_globstar_reaches_a_new_top_level_folder_once_git_tracks_it() {
    let root = root("globstar-new-folder", &["**/*.scala"], true);
    assert_eq!(unresolved(&root), Vec::<String>::new());
    let before = edge(&root, "**/*.scala");
    assert!(before.contains("(reaches 1 entry)"), "{before}");

    let added = root.at.join("newtop/y.scala");
    std::fs::create_dir_all(added.parent().expect("it has a parent")).expect("the folder is made");
    std::fs::write(&added, "object Y\n").expect("the source writes");
    let untracked = edge(&root, "**/*.scala");
    assert!(untracked.contains("(reaches 1 entry)"), "{untracked}");

    run_git(&root, &["add", "newtop/y.scala"]);
    let tracked = edge(&root, "**/*.scala");
    assert!(tracked.contains("(reaches 2 entries)"), "{tracked}");

    let file = root.run(&["explain", "newtop/y.scala"]);
    assert!(
        file.out.contains(ID) || file.out.contains(DECISION),
        "explain of the new file names no governing decision:\n{}{}",
        file.out,
        file.err
    );
}

/// A `**/` pattern that matches no tracked file is unresolved, an error,
/// and the finding names the pattern.
#[test]
fn a_leading_globstar_that_matches_no_tracked_file_is_unresolved() {
    let root = root("globstar-no-match", &["**/*.nomatch"], true);
    let lines = unresolved(&root);
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert!(lines[0].starts_with("error: "), "{lines:?}");
    assert!(lines[0].contains("**/*.nomatch"), "{lines:?}");
    assert!(lines[0].contains("no file git tracks matches"), "{lines:?}");
}

/// Outside every work tree a `**/` pattern does not bind, and its finding
/// names git. A pattern with a literal prefix in the same list still binds
/// by a walk, as it does today.
#[test]
fn outside_git_a_leading_globstar_is_unresolved_and_a_literal_prefix_still_binds() {
    let root = root("globstar-outside-git", &["**/*.scala", "a/**"], false);
    let lines = unresolved(&root);
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert!(lines[0].starts_with("error: "), "{lines:?}");
    assert!(lines[0].contains("**/*.scala"), "{lines:?}");
    assert!(lines[0].contains("no git work tree"), "{lines:?}");
    assert!(!lines.iter().any(|line| line.contains("a/**")), "{lines:?}");
}

/// The forms the ruling does not admit keep today's refusal: a pattern that
/// opens with `*`, and `**` with nothing after it. A bare `**` and a bare `*`
/// name the form that matches every file, and `*/x.scala` does not, because
/// `**/*` is not what its author means (#2556).
#[test]
fn a_single_star_lead_and_a_bare_globstar_are_still_refused() {
    let root = root("globstar-refused", &["*/x.scala", "**", "*", "./**"], true);
    let lines = unresolved(&root);
    assert_eq!(lines.len(), 4, "{lines:?}");
    // `./**` is `**` in its normal form, and the edge keeps what its author
    // wrote, so the finding is found by that.
    let dotted = lines.iter().find(|line| line.contains("`governs: ./**`"));
    assert!(
        dotted.is_some_and(|line| line.contains("write `**/*`")),
        "{lines:?}"
    );
    for (pattern, names_the_form) in [("*/x.scala", false), ("**", true), ("*", true)] {
        let opening = format!("`{pattern}` opens with a wildcard");
        let line = lines
            .iter()
            .find(|line| line.contains(&opening))
            .unwrap_or_else(|| panic!("{pattern}: {lines:?}"));
        assert_eq!(line.contains("write `**/*`"), names_the_form, "{line}");
        assert!(
            line.contains("a literal directory before the first `*` or `**`"),
            "{line}"
        );
    }
}
