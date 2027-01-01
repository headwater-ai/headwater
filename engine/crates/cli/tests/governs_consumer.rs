// SPDX-License-Identifier: Apache-2.0
//! A `governs` pattern can open with `{consumer}/`, and it is then a pattern
//! of the repositories that take this corpus (#2988).
//!
//! # The defect this file exists for
//!
//! A hub publishes its rule files to other repositories, and holds no code of
//! its own. A decision for Java tests governs `**/src/test/**`, which matches
//! nothing in the hub. So a strict run of the hub failed, and `generate` left
//! the pattern out of the rule file with no message. The hub held sample files
//! so that each pattern matched one.
//!
//! # How each case is built
//!
//! Each case starts from the stub root, one decision whose `governs` block is
//! the case's own, a tracked `tools/run.py`, and a second `agent_rules`
//! projection for GitHub Copilot, so that both forms are read.

use crate::common;
use common::{fence, Ran, Root};
use std::path::Path;
use std::process::Command;

const STEM: &str = "0002-the-decision-for-the-consumers";
const DECISION: &str = "docs/decisions/0002-the-decision-for-the-consumers.md";
const ID: &str = "HW-DR-0002";
const COPILOT: &str = ".github/instructions/{name}.instructions.md";
const CODEX: &str = "{dir}/AGENTS.md";

/// The decision, with `relations` as the lines below `relations:`.
fn decision(relations: &str) -> String {
    format!(
        "---\nid: {ID}\ntitle: The decision for the consumers\nstatus: current\n\
         status_since: 2026-08-01\nlast_verified: 2026-08-01\nsummary: One decision that \
         governs the code of each consumer.\nprovenance:\n  warrant: asserted\n  \
         agency: human\n  evidence_basis: unevidenced\nrelations:\n{relations}---\n\n# The \
         decision for the consumers\n\n## Context\n\nA fixture.\n\n## Decision\n\nIt governs \
         the code.\n\n## Consequences\n\nThe check reads it.\n"
    )
}

/// One `governs` edge for each of `targets`.
fn governs(targets: &[&str]) -> String {
    let edges: String = targets
        .iter()
        .map(|target| format!("    - \"{target}\"\n"))
        .collect();
    format!("  governs:\n{edges}")
}

fn write(at: &Path, path: &str, text: &str) {
    let to = at.join(path);
    std::fs::create_dir_all(to.parent().expect("it has a parent")).expect("the directory is made");
    std::fs::write(to, text).expect("the file writes");
}

fn read(root: &Root, path: &str) -> String {
    std::fs::read_to_string(root.at.join(path)).unwrap_or_else(|why| panic!("{path}: {why}"))
}

/// The stub root with the decision, `tools/run.py`, and one more
/// `agent_rules` projection at `output`. A work tree where `git` is set.
fn root_with(label: &str, relations: &str, output: &str, git: bool) -> Root {
    let text = decision(relations);
    let projection = format!(
        "\n  projections:\n    - kind: agent_rules\n      output: \"{output}\"\n      budget: \
         {{per_file: 4096, aggregate: 163840}}\n"
    );
    let root = Root::shaped(label, move |at| {
        let overlay = at.join(".headwater/overlay.yml");
        let was = std::fs::read_to_string(&overlay).expect("the overlay reads");
        assert!(was.contains("\n  projections:\n"), "{was}");
        std::fs::write(
            &overlay,
            was.replacen("\n  projections:\n", &projection, 1),
        )
        .expect("the overlay writes");
        write(at, DECISION, &text);
        // The claim file, so that `identifier.claim.missing`, an error, does
        // not stand in for the finding a case reads.
        write(
            at,
            &format!(".headwater/ids/decision_id/{ID}"),
            &format!("{DECISION}\n"),
        );
        write(at, "tools/run.py", "print()\n");
    });
    if git {
        run_git(&root, &["init", "-q"]);
        run_git(&root, &["add", "-A"]);
    }
    root
}

fn root(label: &str, targets: &[&str]) -> Root {
    root_with(label, &governs(targets), COPILOT, true)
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

fn ok(ran: Ran) -> Ran {
    assert_eq!(ran.code, Some(0), "{}{}", ran.out, ran.err);
    ran
}

/// `text` with each run of white space as one space, because a report wraps.
fn flat(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The `applyTo` line of the Copilot rule, and the `paths` of the Claude rule.
fn forms(root: &Root) -> (String, Vec<String>) {
    let copilot = read(root, &COPILOT.replace("{name}", STEM));
    let claude = read(root, &format!(".claude/rules/{STEM}.md"));
    (
        copilot
            .lines()
            .find(|line| line.starts_with("applyTo:"))
            .unwrap_or_else(|| panic!("{copilot}"))
            .to_string(),
        claude
            .lines()
            .filter_map(|line| line.strip_prefix("  - "))
            .map(str::to_string)
            .collect(),
    )
}

/// The decisive case. No Java file is in the hub. A strict run passes, and
/// both forms hold both patterns, without the mark.
#[test]
fn a_page_whose_patterns_all_match_nothing_here_ships_every_pattern() {
    let root = root(
        "consumer-all",
        &["{consumer}/**/src/test/**", "{consumer}/**/*Test.java"],
    );
    ok(root.run(&["check", "--strict", "--no-cache"]));
    ok(root.run(&["generate"]));
    assert_eq!(
        forms(&root),
        (
            "applyTo: \"**/src/test/**,**/*Test.java\"".to_string(),
            vec!["'**/src/test/**'".to_string(), "'**/*Test.java'".to_string()]
        )
    );
}
