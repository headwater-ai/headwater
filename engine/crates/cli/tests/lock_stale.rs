// SPDX-License-Identifier: Apache-2.0
//! What `check --strict` makes of a lock that its sources no longer resolve to
//! (#1975).
//!
//! # The defect this file exists for
//!
//! `headwater check` takes its taxonomy from `.headwater/taxonomy.lock` alone.
//! An edit to `.headwater/overlay.yml`, to a vendored package file, or to the
//! selection in `.headwater/taxonomy.yml` reached no check until somebody ran
//! `headwater taxonomy resolve`, and `check --strict` passed at exit 0 in the
//! meantime. In the campaign's `change_taxonomy` scenario, 9 of 9 failures
//! edited the overlay and never resolved, and nothing told them.
//!
//! So the rule `taxonomy.lock.stale` holds the lock to its sources on every
//! run: one error on each source whose bytes moved, and one on the consumer
//! declaration where the selection moved. Each case here drives the built
//! binary, because the claim is about an exit status and a report, and both
//! are the caller's.

use crate::common;

use common::Root;
use std::io::{BufRead, BufReader, Write};
use std::path::Path;

const RULE: &str = "taxonomy.lock.stale";
const OVERLAY: &str = ".headwater/overlay.yml";
const CONSUMER: &str = ".headwater/taxonomy.yml";

/// The output with each run of whitespace folded to one space, so a finding
/// reads as one sentence wherever the report wrapped it.
fn flat(out: &str) -> String {
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// One more retired term in the house language regime: a real declaration
/// change, which a resolve would carry into the lock.
fn retire_a_term(at: &Path) {
    let path = at.join(OVERLAY);
    let text = std::fs::read_to_string(&path).expect("the overlay reads");
    let from = "    retired_terms:\n";
    assert!(text.contains(from), "the overlay lists retired terms");
    let to = format!(
        "{from}      - term: synergy\n        reason: it stands in for what the parts do together\n"
    );
    std::fs::write(&path, text.replacen(from, &to, 1)).expect("the overlay writes");
}

/// One finding of a run, as `--format json` writes it.
#[derive(Debug)]
struct Found {
    rule: String,
    severity: String,
    path: String,
    text: String,
}

/// Run `check --strict --format json` and read back its exit status and its
/// findings.
///
/// The scratch root fails strict on its own for reasons this file is not
/// about, so a case reads the errors by rule rather than the exit status
/// alone: the control carries every error the edited root carries except the
/// one this rule adds.
fn strict(root: &Root) -> (Option<i32>, Vec<Found>) {
    let ran = root.run(&["check", "--strict", "--format", "json"]);
    let parsed = headwater_yaml::load(&ran.out).expect("the report is JSON");
    let map = parsed.value.as_map().expect("the report is an object");
    let list = map
        .get("findings")
        .and_then(|node| node.value.as_seq())
        .expect("the report lists findings");
    let field = |finding: &headwater_yaml::Mapping, key: &str| {
        finding
            .get(key)
            .and_then(|node| node.value.as_scalar())
            .map(|scalar| scalar.text.clone())
            .unwrap_or_default()
    };
    let found = list
        .iter()
        .filter_map(|node| node.value.as_map())
        .map(|finding| Found {
            rule: field(finding, "rule"),
            severity: field(finding, "severity"),
            path: field(finding, "path"),
            text: flat(&format!(
                "{} {}",
                field(finding, "message"),
                field(finding, "remediation")
            )),
        })
        .collect();
    (ran.code, found)
}

/// The errors of a run that are not this rule's, by rule and path, so a case
/// can say the edit added this rule's error and nothing else.
fn other_errors(found: &[Found]) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = found
        .iter()
        .filter(|f| f.severity == "error" && f.rule != RULE)
        .map(|f| (f.rule.clone(), f.path.clone()))
        .collect();
    out.sort();
    out
}

fn stale(found: &[Found]) -> Vec<&Found> {
    found.iter().filter(|f| f.rule == RULE).collect()
}

/// The control has no finding of this rule, and the edited root has exactly
/// one, an error on `path` that names the verb that repairs it.
fn assert_one_error_on(control: &[Found], edited: &[Found], path: &str) {
    assert!(
        stale(control).is_empty(),
        "a freshly resolved root reports no stale lock: {:?}",
        stale(control)
    );
    let found = stale(edited);
    assert_eq!(found.len(), 1, "one stale-lock finding: {found:?}");
    assert_eq!(found[0].path, path, "on the moved file: {found:?}");
    assert_eq!(found[0].severity, "error", "and strict fails on it");
    assert!(
        found[0].text.contains("headwater taxonomy resolve"),
        "the finding names the verb that repairs it: {}",
        found[0].text
    );
    assert_eq!(
        other_errors(control),
        other_errors(edited),
        "the edit adds this rule's error and no other"
    );
}

#[test]
fn an_overlay_edit_with_no_resolve_is_an_error_until_resolve_runs() {
    let root = Root::new("lock-stale-overlay");
    let (_, control) = strict(&root);

    retire_a_term(&root.at);
    let (code, edited) = strict(&root);
    assert_one_error_on(&control, &edited, OVERLAY);
    assert_eq!(code, Some(1), "strict fails");
    let digests: Vec<&str> = found_digests(&stale(&edited)[0].text);
    assert_eq!(
        digests.len(),
        2,
        "the message names the recorded and the computed digest: {}",
        stale(&edited)[0].text
    );
    assert_ne!(digests[0], digests[1]);

    let resolved = root.run(&["taxonomy", "resolve"]);
    assert_eq!(resolved.code, Some(0), "the root resolves: {resolved:?}");
    let (_, after) = strict(&root);
    assert!(stale(&after).is_empty(), "a resolve clears the finding");
}

/// Every `sha256:` digest a text names, in order.
fn found_digests(text: &str) -> Vec<&str> {
    text.split(|c: char| c.is_whitespace() || c == '`' || c == ',')
        .filter(|word| word.starts_with("sha256:"))
        .collect()
}

#[test]
fn a_dropped_bundle_is_an_error_on_the_consumer_declaration() {
    let root = Root::new("lock-stale-bundle");
    let (_, control) = strict(&root);
    let path = root.at.join(CONSUMER);
    let text = std::fs::read_to_string(&path).expect("the declaration reads");
    let from = ", requirement-verification]";
    assert!(text.contains(from), "the declaration selects the bundle");
    std::fs::write(&path, text.replacen(from, "]", 1)).expect("the declaration writes");

    let (_, edited) = strict(&root);
    assert_one_error_on(&control, &edited, CONSUMER);
}

#[test]
fn an_edit_that_changes_no_resolution_is_silent() {
    let root = Root::new("lock-stale-silent");
    let (_, control) = strict(&root);
    let path = root.at.join(CONSUMER);
    let text = std::fs::read_to_string(&path).expect("the declaration reads");
    let from = "package content, and a skeleton rather than prose.";
    assert!(text.contains(from), "the declaration carries the exclusion");
    std::fs::write(
        &path,
        text.replacen(from, "package content, and a skeleton and not prose.", 1),
    )
    .expect("the declaration writes");

    let (_, edited) = strict(&root);
    assert!(
        stale(&edited).is_empty(),
        "the reason of an exclusion moves no resolution: {:?}",
        stale(&edited)
    );
    assert_eq!(other_errors(&control), other_errors(&edited));
}

/// A lock that filled `{root}` into a shelf path records the root it filled
/// (#2340, HW-DR-0146), so a change of the corpus root with no resolve is one
/// error on the consumer declaration: every `{root}` shelf would still read
/// from the old root. The same edit on a corpus with no `{root}` shelf moves
/// no resolution and stays silent, and `./docs` for `docs` is no change.
#[test]
fn a_moved_corpus_root_is_stale_only_where_the_lock_filled_one() {
    let declaration = |root: &Root, from: &str, to: &str| {
        let path = root.at.join(CONSUMER);
        let text = std::fs::read_to_string(&path).expect("the declaration reads");
        assert_eq!(
            text.matches(from).count(),
            1,
            "the declaration carries `{from}`"
        );
        std::fs::write(&path, text.replacen(from, to, 1)).expect("the declaration writes");
    };
    let filled = Root::new("lock-stale-root-filled");
    let path = filled.at.join(OVERLAY);
    let text = std::fs::read_to_string(&path).expect("the overlay reads");
    std::fs::write(
        &path,
        text.replacen(
            "\nadd:\n",
            "\nadd:\n  shelves.shared_proposals:\n    path: \"{root}/proposals/**\"\n    homogeneous: false\n    discriminator: doc_type\n    kinds: [review_record]\n",
            1,
        ),
    )
    .expect("the overlay writes");
    let resolved = filled.run(&["taxonomy", "resolve"]);
    assert_eq!(resolved.code, Some(0), "the root resolves: {resolved:?}");
    let (_, control) = strict(&filled);
    assert!(stale(&control).is_empty(), "{:?}", stale(&control));

    declaration(&filled, "  root: docs\n", "  root: ./docs/\n");
    let (_, same) = strict(&filled);
    assert!(
        stale(&same).is_empty(),
        "one root in two spellings: {:?}",
        stale(&same)
    );

    declaration(&filled, "  root: ./docs/\n", "  root: docs/decisions\n");
    let (code, edited) = strict(&filled);
    let found = stale(&edited);
    assert_eq!(found.len(), 1, "one stale-lock finding: {found:?}");
    assert_eq!(found[0].path, CONSUMER, "on the declaration: {found:?}");
    assert_eq!(found[0].severity, "error");
    assert!(
        found[0].text.contains("`docs/decisions`") && found[0].text.contains("`docs`"),
        "it names the root now and the root the lock filled: {}",
        found[0].text
    );
    assert_eq!(code, Some(1), "strict fails");

    // A root added to the list, and one taken from it: the lock holds one path
    // for each root it was resolved under (HW-DR-0207).
    declaration(
        &filled,
        "  root: docs/decisions\n",
        "  roots:\n    - docs\n    - svc/b/docs\n",
    );
    let (_, added) = strict(&filled);
    assert_eq!(stale(&added).len(), 1, "{:?}", stale(&added));
    let resolved = filled.run(&["taxonomy", "resolve"]);
    assert_eq!(resolved.code, Some(0), "the root resolves: {resolved:?}");
    let (_, control) = strict(&filled);
    assert!(stale(&control).is_empty(), "{:?}", stale(&control));
    declaration(&filled, "    - svc/b/docs\n", "");
    let (_, removed) = strict(&filled);
    assert_eq!(stale(&removed).len(), 1, "{:?}", stale(&removed));

    let plain = Root::new("lock-stale-root-plain");
    declaration(&plain, "  root: docs\n", "  root: docs/decisions\n");
    let (_, edited) = strict(&plain);
    assert!(
        stale(&edited).is_empty(),
        "a lock that filled no root is not moved by the root: {:?}",
        stale(&edited)
    );
}

/// A version the lock was not resolved from is named against the lock, and
/// not only as a package that does not resolve.
#[test]
fn a_moved_version_names_the_version_the_lock_was_resolved_from() {
    let root = Root::new("lock-stale-version");
    let (_, control) = strict(&root);
    let path = root.at.join(CONSUMER);
    let text = std::fs::read_to_string(&path).expect("the declaration reads");
    let from = "  version: 1.0.0\n";
    assert!(text.contains(from), "the declaration takes 1.0.0: {text}");
    std::fs::write(&path, text.replacen(from, "  version: 9.9.9\n", 1))
        .expect("the declaration writes");

    let (_, edited) = strict(&root);
    assert_one_error_on(&control, &edited, CONSUMER);
    let found = &stale(&edited)[0].text;
    assert!(
        found.contains("9.9.9")
            && found.contains("the lock was resolved from headwater/standard 1.0.0"),
        "{found}"
    );
}

/// A deleted overlay is one finding, on the overlay. The selection is not read
/// again over a source that is gone, which would report the same edit twice.
#[test]
fn a_deleted_overlay_is_one_error_on_the_overlay() {
    let root = Root::new("lock-stale-deleted");
    let (_, control) = strict(&root);
    std::fs::remove_file(root.at.join(OVERLAY)).expect("the overlay is removed");

    let (_, edited) = strict(&root);
    assert_one_error_on(&control, &edited, OVERLAY);
    assert!(stale(&edited)[0].text.contains("no digest"));
}

/// A root that holds the lock and not the package has nothing to hold the
/// lock to, so the rule is silent there, as the pin rule is silent where
/// nothing is pinned.
#[test]
fn a_root_with_the_lock_and_no_package_is_silent() {
    let root = Root::new("lock-stale-lock-only");
    std::fs::remove_dir_all(root.at.join(".headwater/packages/headwater-standard"))
        .expect("the package is removed");
    let (_, found) = strict(&root);
    assert!(stale(&found).is_empty(), "{:?}", stale(&found));
}

/// `headwater mcp` reruns the binary for its `check` tool, and keeps the
/// findings on files changed since it started. An overlay edited after the
/// server started is one of them, so the answer names the rule and the verb.
#[test]
fn the_mcp_check_tool_names_the_stale_lock_on_an_overlay_edited_after_start() {
    let root = Root::new("lock-stale-mcp");
    let mut child = root
        .command()
        .args(["mcp", "--now", "2026-11-25", "--root"])
        .arg(&root.at)
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::null())
        .spawn()
        .expect("the server runs");
    let mut stdin = child.stdin.take().expect("the standard input is piped");
    let mut stdout = BufReader::new(child.stdout.take().expect("the output is piped"));
    stdin
        .write_all(b"{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"initialize\",\"params\":{}}\n")
        .expect("the request writes");
    let mut line = String::new();
    stdout.read_line(&mut line).expect("the server answers");
    assert!(line.contains("\"id\":1"), "initialize answers: {line}");

    // A modification time the server reads as after its start.
    std::thread::sleep(std::time::Duration::from_millis(1100));
    retire_a_term(&root.at);
    stdin
        .write_all(
            b"{\"jsonrpc\":\"2.0\",\"id\":2,\"method\":\"tools/call\",\"params\":\
              {\"name\":\"check\",\"arguments\":{\"format\":\"text\"}}}\n",
        )
        .expect("the request writes");
    drop(stdin);
    let mut answer = String::new();
    stdout.read_line(&mut answer).expect("the server answers");
    let _ = child.wait();
    assert!(answer.contains("\"id\":2"), "the call answers: {answer}");
    assert!(answer.contains(RULE), "the answer names the rule: {answer}");
    assert!(
        answer.contains("headwater taxonomy resolve"),
        "the answer names the verb that repairs it: {answer}"
    );
    // The walk the server holds is stale, and `_meta` says so. The check ran
    // over the tree as it is now, so its answer carries no notice that it is
    // old (#2195).
    assert!(
        answer.contains("\"stale\":{\"changed\":[\".headwater/overlay.yml\"]"),
        "the walk names the overlay as changed: {answer}"
    );
    assert!(
        !answer.contains("Call `refresh`"),
        "a check over the tree as it is now carries no stale notice: {answer}"
    );
}

/// The rule is never cached, so what keeps `headwater gate` honest is the read
/// set: the overlay joins it with its digest, and a gate over a later tree
/// names the overlay as moved.
#[test]
fn the_read_set_carries_the_overlay_and_a_gate_sees_it_move() {
    let root = Root::new("lock-stale-read-set");
    let read_set = root.at.join("clean.readset");
    let path = read_set.to_str().expect("the read set path is UTF-8");
    let ran = root.run(&["check", "--read-set", path]);
    assert!(ran.code.is_some(), "{ran:?}");
    let recorded = std::fs::read_to_string(&read_set).expect("the read set reads");
    for needle in [OVERLAY, CONSUMER] {
        assert!(
            recorded.contains(needle),
            "the read set lists `{needle}`: {recorded}"
        );
    }
    let unmoved = root.run(&["gate", "--read-set", path]);
    assert!(!unmoved.out.contains(OVERLAY), "{}", unmoved.out);

    retire_a_term(&root.at);
    let moved = root.run(&["gate", "--read-set", path]);
    assert!(
        moved.out.contains(OVERLAY),
        "a gate over the edited tree names the overlay: {}",
        moved.out
    );
}
