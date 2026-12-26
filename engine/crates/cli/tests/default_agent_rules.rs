// SPDX-License-Identifier: Apache-2.0
//! `headwater/standard` 6.0.0 writes agent rule files by default, in the form
//! that the selected agent tool reads (#2791, HW-DR-0203).
//!
//! `harness_projection.rs` holds the `harness:` member over entries that a
//! test writes. The cases here take the shipped package with no edit and hold
//! what its own three entries write, and each overlay that
//! `docs/interfaces/headwater-generate.md` shows a reader.

use crate::common;
use crate::declared_namespace::{Corpus, DECLARATION, OVERLAY};

const CLAUDE_FILE: &str = ".claude/rules/ACME-DR-0001.md";
const COPILOT_FILE: &str = ".github/instructions/ACME-DR-0001.instructions.md";
const CODEX_FILE: &str = "src/api/AGENTS.md";

/// A corpus on the shipped package whose one decision governs `target`, or
/// governs nothing.
fn governed(label: &str, overlay: Option<&str>, target: Option<&str>) -> Corpus {
    let corpus = Corpus::new(&format!("default-rules-{label}"), Some("ACME"), overlay);
    std::fs::remove_file(corpus.0.join("docs/a.md")).expect("the page of the pattern goes");
    let path = "docs/decisions/0001-the-api-answers-in-json.md";
    let relations = target.map_or(String::new(), |target| {
        format!("relations:\n  governs:\n    - {target}\n")
    });
    corpus.write(
        path,
        &format!(
            "---\nid: ACME-DR-0001\nstatus: draft\nstatus_since: 2026-12-01\nsummary: Every \
             handler under the API folder answers in JSON.\nlast_verified: 2026-12-01\n\
             provenance:\n  warrant: asserted\n  drafted_by: a-test\n{relations}---\n\n\
             # The API answers in JSON\n\n## Context\n\nTwo clients read the API.\n\n\
             ## Decision\n\nEach handler answers in JSON.\n\n## Consequences\n\nA client needs \
             one parser.\n"
        ),
    );
    corpus.write(
        ".headwater/ids/decision_id/ACME-DR-0001",
        &format!("{path}\n"),
    );
    corpus.write("src/api/a.rs", "fn main() {}\n");
    corpus
}

/// Select `tool` in the declaration, or no tool.
fn select(corpus: &Corpus, tool: Option<&str>) {
    if let Some(tool) = tool {
        let text = corpus.read(DECLARATION);
        corpus.write(DECLARATION, &format!("{text}harness: {tool}\n"));
    }
}

/// Every file of the corpus that an agent tool reads as rules.
fn rules(corpus: &Corpus) -> Vec<String> {
    let mut found = Vec::new();
    let mut open = vec![corpus.0.clone()];
    while let Some(at) = open.pop() {
        for entry in std::fs::read_dir(at).expect("the directory reads") {
            let path = entry.expect("the entry reads").path();
            if path.is_dir() {
                open.push(path);
                continue;
            }
            let path = path
                .strip_prefix(&corpus.0)
                .expect("it is in the corpus")
                .to_string_lossy()
                .replace('\\', "/");
            if path.starts_with(".claude/")
                || path.starts_with(".github/")
                || path.ends_with("AGENTS.md")
            {
                found.push(path);
            }
        }
    }
    found.sort();
    found
}

/// Resolve and generate, and hold the tree to a second look.
fn settle(corpus: &Corpus) {
    corpus.passes(&["taxonomy", "resolve"]);
    corpus.passes(&["generate"]);
    corpus.passes(&["generate", "--check"]);
    corpus.passes(&["check", "--strict"]);
}

/// **The decisive case.** The shipped package with no overlay gives a
/// governing decision one rule file, in the form of the selected tool alone.
#[test]
fn the_shipped_package_writes_the_rule_file_of_the_selected_tool_alone() {
    for (label, tool, file) in [
        ("none", None, CLAUDE_FILE),
        ("claude", Some("claude-code"), CLAUDE_FILE),
        ("copilot", Some("copilot-cli"), COPILOT_FILE),
        ("codex", Some("codex"), CODEX_FILE),
    ] {
        let corpus = governed(label, None, Some("src/api/a.rs"));
        select(&corpus, tool);
        settle(&corpus);
        assert_eq!(rules(&corpus), [file], "{label}");
        let text = corpus.read(file);
        assert!(
            text.contains("docs/decisions/0001-the-api-answers-in-json.md"),
            "{label}: {text}"
        );
    }
}

/// A repository where no document governs code gets no rule file from the
/// default, under each selection.
#[test]
fn a_repository_where_nothing_governs_code_gets_no_rule_file() {
    for tool in [
        None,
        Some("claude-code"),
        Some("copilot-cli"),
        Some("codex"),
    ] {
        let corpus = governed("nothing", None, None);
        select(&corpus, tool);
        settle(&corpus);
        assert_eq!(rules(&corpus), [""; 0], "{tool:?}");
    }
}

/// One overlay block of the contract. The cases run the bytes that a reader
/// copies, so a block that drifted from the package fails here.
fn printed(opening: &str) -> String {
    common::printed("docs/interfaces/headwater-generate.md", opening)
}

#[test]
fn the_overlay_that_the_contract_shows_turns_the_default_off() {
    let overlay = printed("**To turn the default off**");
    for tool in [
        None,
        Some("claude-code"),
        Some("copilot-cli"),
        Some("codex"),
    ] {
        let corpus = governed("off", Some(&overlay), Some("src/api/a.rs"));
        select(&corpus, tool);
        settle(&corpus);
        assert_eq!(rules(&corpus), [""; 0], "{tool:?}");
    }
}

/// The changed budget is read: 200 bytes hold no pointer, so the same overlay
/// with that figure writes nothing.
#[test]
fn the_overlay_that_the_contract_shows_changes_the_budget() {
    let overlay = printed("**To change the budget**");
    let corpus = governed("budget", Some(&overlay), Some("src/api/a.rs"));
    settle(&corpus);
    assert_eq!(rules(&corpus), [CLAUDE_FILE]);

    let small = overlay.replacen("per_file: 4096", "per_file: 200", 1);
    assert_ne!(small, overlay, "the block states the figure: {overlay}");
    corpus.write(OVERLAY, &small);
    corpus.passes(&["taxonomy", "resolve"]);
    corpus.passes(&["generate"]);
    assert_eq!(rules(&corpus), [""; 0]);
}

#[test]
fn the_overlay_that_the_contract_shows_writes_the_copilot_form_beside_the_other() {
    let overlay = printed("**To write the Copilot form beside the Claude Code form**");
    let corpus = governed("beside", Some(&overlay), Some("src/api/a.rs"));
    settle(&corpus);
    assert_eq!(rules(&corpus), [CLAUDE_FILE, COPILOT_FILE]);
}
