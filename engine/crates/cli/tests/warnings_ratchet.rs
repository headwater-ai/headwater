// SPDX-License-Identifier: Apache-2.0
//! A blocking control that spares `existing` blocks only a finding that the
//! change added (#2103).
//!
//! Every arm starts from one tree: the stub root, with CT-LANG-1
//! (`language.controlled.not_met`, a document-scoped warning) promoted to
//! `blocking` by an overlay `override` and `spares: [existing]` added by an
//! overlay `add`. One decision holds one sentence past the 25-word limit of
//! `ste_house`. Each arm edits the decision and hands `check --strict
//! --change` a manifest written by hand, whose `prior` line names a file of
//! the bytes before the edit.
//!
//! Arms A and B are the decisive pair. In A the long sentence stood and moved
//! down the document, and the run passes. In B the change adds a second long
//! sentence to the same document, and the run fails. The adoption block holds
//! a `(document, rule)` pair, so it would absorb B, and B is the case the
//! issue exists for.

use crate::common;
use common::Root;

/// The decision every arm edits, and the path a finding stands at.
const DOCUMENT: &str = "docs/decisions/0002-the-decision-that-holds-a-long-sentence.md";

/// One sentence of 31 words, past the 25-word limit of `ste_house`.
const LONG: &str = "The engine reads every document of the corpus once and then reports each \
                    finding that a declared rule raises against the document with its line and \
                    its column and its remedy.";

/// The override that promotes CT-LANG-1, as an adopter writes it.
const PROMOTE: &str = "  controls.CT-LANG-1.posture: blocking\n";

/// The `add` that makes CT-LANG-1 spare a finding that stood.
const SPARE: &str = "  controls.CT-LANG-1.spares: [existing]\n";

/// The decision with `context` as its Context section and `decision` as its
/// Decision section.
fn decision(context: &str, decision: &str) -> String {
    format!(
        "---\nid: HW-DR-0002\ntitle: The decision that holds a long sentence\nstatus: \
         current\nstatus_since: 2026-08-01\nlast_verified: 2026-08-01\nsummary: One decision \
         that holds a long sentence.\nprovenance:\n  warrant: asserted\n  agency: human\n  \
         evidence_basis: unevidenced\n---\n\n# The decision that holds a long sentence\n\n## \
         Context\n\n{context}\n\n## Decision\n\n{decision}\n\n## Consequences\n\nThe check \
         reads it.\n"
    )
}

/// The decision before every change.
fn before() -> String {
    decision(LONG, "It holds one sentence.")
}

/// The stub root with the decision, CT-LANG-1 promoted, and `spare` added to
/// the overlay's `add` block. The decision passes `--strict` before CT-LANG-1
/// is promoted, so no error stands in for the gate this file reads.
fn root(label: &str, rule_control: &str, spare: &str) -> Root {
    let spare = spare.to_string();
    let promote = rule_control.to_string();
    let root = Root::shaped(label, move |at| {
        std::fs::write(at.join(DOCUMENT), before()).expect("the decision writes");
        // The claim file, so that `identifier.claim.missing`, an error, does
        // not stand in for the gate this file reads.
        let claims = at.join(".headwater/ids/decision_id");
        std::fs::create_dir_all(&claims).expect("the claim directory is made");
        std::fs::write(claims.join("HW-DR-0002"), format!("{DOCUMENT}\n"))
            .expect("the claim writes");
        let file = at.join(".headwater/overlay.yml");
        let source = std::fs::read_to_string(&file).expect("the overlay reads");
        let source = source.replacen("\nadd:\n", &format!("\nadd:\n{spare}"), 1);
        std::fs::write(&file, with_override(&source, &promote)).expect("the overlay writes");
    });
    // The other claim files the stub root lacks, so that no error of
    // `identifier.claim.missing` fails a strict run in place of the gate.
    let fixed = root.run(&["check", "--fix"]);
    assert_eq!(fixed.code, Some(0), "{fixed:?}");
    assert_eq!(
        std::fs::read_to_string(root.at.join(DOCUMENT)).expect("the decision reads"),
        before(),
        "`--fix` wrote nothing into the decision"
    );
    root
}

/// Write `before` as the prior version of the decision and `after` as the
/// current one, and return the manifest that names the change.
fn change(root: &Root, before: &str, after: &str) -> String {
    let prior = root.at.join("prior");
    std::fs::create_dir_all(&prior).expect("the prior directory is made");
    let source = prior.join("decision.md");
    std::fs::write(&source, before).expect("the prior version writes");
    std::fs::write(root.at.join(DOCUMENT), after).expect("the decision writes");
    manifest(
        root,
        &format!("prior\t{DOCUMENT}\t{}\n", source.to_string_lossy()),
    )
}

/// Write a manifest whose lines after the header are `lines`.
fn manifest(root: &Root, lines: &str) -> String {
    let manifest = root.at.join("manifest");
    std::fs::write(&manifest, format!("headwater change 1\n{lines}")).expect("the manifest writes");
    manifest.to_string_lossy().into_owned()
}

/// The JSON report of `check` over the root, narrowed to the decision. The
/// stub root also holds `docs/taxonomies/README.md`, whose long sentences
/// stand unchanged in every arm, so a count over the whole report would count
/// them too.
fn report(root: &Root, change: Option<&str>) -> String {
    let mut args = vec!["check", "--format", "json", "--path", DOCUMENT];
    if let Some(manifest) = change {
        args.extend_from_slice(&["--change", manifest]);
    }
    let report = root.run(&args);
    assert_eq!(report.code, Some(0), "{report:?}");
    report.out
}

/// How many findings of a JSON report carry `member` with the value
/// CT-LANG-1. The report is read with its white space taken out, so the count
/// does not depend on the layout.
fn carrying(report: &str, member: &str) -> usize {
    let compact: String = report.chars().filter(|c| !c.is_whitespace()).collect();
    compact
        .matches(&format!("\"{member}\":\"CT-LANG-1\""))
        .count()
}

/// The `language.controlled.not_met` findings of a JSON report.
fn long_count(report: &str) -> usize {
    let compact: String = report.chars().filter(|c| !c.is_whitespace()).collect();
    compact
        .matches("\"rule\":\"language.controlled.not_met\",\"severity\"")
        .count()
}

/// Arm A: three short paragraphs land above the long sentence, and another
/// sentence of the document is edited. The long sentence stood, so the run
/// passes, and the finding is still reported at its new line, spared by
/// CT-LANG-1.
#[test]
fn a_finding_that_stood_and_moved_passes_a_control_that_spares_existing() {
    let root = root("ratchet-stood", PROMOTE, SPARE);
    let after = decision(
        &format!("A first note.\n\nA second note.\n\nA third note.\n\n{LONG}"),
        "It holds one long sentence.",
    );
    let manifest = change(&root, &before(), &after);
    let checked = root.run(&["check", "--strict", "--change", &manifest]);
    assert_eq!(checked.code, Some(0), "{}{}", checked.out, checked.err);
    let report = report(&root, Some(&manifest));
    assert_eq!(long_count(&report), 1, "{report}");
    // The finding stands at the line the sentence moved to.
    let line = 1 + after
        .lines()
        .position(|text| text == LONG)
        .expect("the long sentence is in the document");
    let compact: String = report.chars().filter(|c| !c.is_whitespace()).collect();
    assert!(compact.contains(&format!("\"line\":{line},")), "{report}");
    assert_eq!(carrying(&report, "spared_by"), 1, "{report}");
    assert_eq!(carrying(&report, "blocked_by"), 0, "{report}");
}

/// Arm B: the change adds a second long sentence to the same document. The
/// prior version held one, so one finding is new and blocks, and the other
/// stood and is spared.
#[test]
fn a_second_finding_in_the_same_document_fails_a_control_that_spares_existing() {
    let root = root("ratchet-new", PROMOTE, SPARE);
    let after = decision(&format!("{LONG}\n\n{LONG}"), "It holds one sentence.");
    let manifest = change(&root, &before(), &after);
    let checked = root.run(&["check", "--strict", "--change", &manifest]);
    assert_eq!(checked.code, Some(1), "{}{}", checked.out, checked.err);
    let report = report(&root, Some(&manifest));
    assert_eq!(long_count(&report), 2, "{report}");
    assert_eq!(carrying(&report, "blocked_by"), 1, "{report}");
    assert_eq!(carrying(&report, "spared_by"), 1, "{report}");
}

/// Arm C: the change adds the document. Nothing stood at its path, so its
/// long sentence is new and blocks.
#[test]
fn a_finding_in_an_added_document_fails_a_control_that_spares_existing() {
    let root = root("ratchet-added", PROMOTE, SPARE);
    let manifest = manifest(&root, &format!("added\t{DOCUMENT}\n"));
    let checked = root.run(&["check", "--strict", "--change", &manifest]);
    assert_eq!(checked.code, Some(1), "{}{}", checked.out, checked.err);
    let report = report(&root, Some(&manifest));
    assert_eq!(carrying(&report, "blocked_by"), 1, "{report}");
    assert_eq!(carrying(&report, "spared_by"), 0, "{report}");
}

/// A prior version that does not parse holds no finding that is known to
/// have stood, so the finding blocks: the comparison fails closed.
#[test]
fn a_prior_version_that_does_not_parse_fails_a_control_that_spares_existing() {
    let root = root("ratchet-unread", PROMOTE, SPARE);
    let manifest = change(&root, "---\nid: [unclosed\n---\n", &before());
    let checked = root.run(&["check", "--strict", "--change", &manifest]);
    assert_eq!(checked.code, Some(1), "{}{}", checked.out, checked.err);
    let report = report(&root, Some(&manifest));
    assert_eq!(carrying(&report, "blocked_by"), 1, "{report}");
}

/// Arm D: the same tree with no `--change`. A run without a change holds no
/// new finding, so it passes, and the text report says why.
#[test]
fn a_run_without_a_change_passes_and_says_why() {
    let root = root("ratchet-unscoped", PROMOTE, SPARE);
    let checked = root.run(&["check", "--strict"]);
    assert_eq!(checked.code, Some(0), "{}{}", checked.out, checked.err);
    let report = report(&root, None);
    assert_eq!(long_count(&report), 1, "{report}");
    assert_eq!(carrying(&report, "spared_by"), 1, "{report}");
    // The text report wraps its lines, so the words are compared and the
    // breaks are not.
    let words = checked.out.split_whitespace().collect::<Vec<_>>().join(" ");
    assert!(
        words.contains(
            "spares existing: no change was given, so no finding of \
             language.controlled.not_met is new and none blocks"
        ),
        "{}",
        checked.out
    );
}

/// The gate in its third direction: the same tree and the same change as arm
/// A, with CT-LANG-1 promoted and sparing nothing. The finding that stood
/// blocks, so the spare is what opened the gate in arm A.
#[test]
fn a_finding_that_stood_still_fails_a_control_that_spares_nothing() {
    let root = root("ratchet-no-spare", PROMOTE, "");
    let after = decision(
        &format!("A first note.\n\nA second note.\n\nA third note.\n\n{LONG}"),
        "It holds one long sentence.",
    );
    let manifest = change(&root, &before(), &after);
    let checked = root.run(&["check", "--strict", "--change", &manifest]);
    assert_eq!(checked.code, Some(1), "{}{}", checked.out, checked.err);
    let report = report(&root, Some(&manifest));
    assert_eq!(carrying(&report, "blocked_by"), 1, "{report}");
    assert_eq!(carrying(&report, "spared_by"), 0, "{report}");
}

/// Arm F: severity decides on its own path. CT-FACET-2
/// (`facet.value.not_permitted`, a document-scoped error) is promoted and
/// spares `existing`, and a status outside the regime stood before a change
/// that edits the body alone. The control spares the finding, and the run
/// still fails `--strict`, because the finding is an error.
#[test]
fn an_error_that_stood_still_fails_strict() {
    let root = root(
        "ratchet-error",
        "  controls.CT-FACET-2.posture: blocking\n",
        "  controls.CT-FACET-2.spares: [existing]\n",
    );
    let stood = before().replace("status: current", "status: unheard_of");
    let after = stood.replace("It holds one sentence.", "It holds one sentence, edited.");
    let manifest = change(&root, &stood, &after);
    let checked = root.run(&["check", "--strict", "--change", &manifest]);
    assert_eq!(checked.code, Some(1), "{}{}", checked.out, checked.err);
    let whole = root.run(&["check", "--format", "json", "--change", &manifest]);
    let compact: String = whole.out.chars().filter(|c| !c.is_whitespace()).collect();
    // No finding of the run is blocked, so the error alone fails the run.
    assert!(!compact.contains("\"blocked_by\":"), "{}", whole.out);
    assert!(
        compact.contains(&format!(
            "\"rule\":\"facet.value.not_permitted\",\"severity\":\"error\",\"obligation\":\
             \"OB-FACET-2\",\"path\":\"{DOCUMENT}\""
        )) && compact.contains("\"spared_by\":\"CT-FACET-2\""),
        "{}",
        whole.out
    );
}

/// Arm E:`spares: [existing]` on CT-REL-6, whose rule reads one edge at a
/// time, is refused when the taxonomy resolves, and the refusal names the
/// control, the rule and its scope.
#[test]
fn existing_on_an_edge_scoped_rule_is_refused_at_resolve() {
    let root = Root::shaped("ratchet-edge", |_| {});
    let file = root.at.join(".headwater/overlay.yml");
    let source = std::fs::read_to_string(&file).expect("the overlay reads");
    let source = source.replacen(
        "\nadd:\n",
        "\nadd:\n  controls.CT-REL-6.spares: [existing]\n",
        1,
    );
    std::fs::write(&file, source).expect("the overlay writes");
    let resolved = root.run(&["taxonomy", "resolve"]);
    assert_ne!(resolved.code, Some(0), "{resolved:?}");
    let said = format!("{}{}", resolved.out, resolved.err);
    assert!(
        said.contains("`CT-REL-6`")
            && said.contains("`relation.target.suspect`")
            && said.contains("one edge at a time"),
        "{said}"
    );
}

fn with_override(overlay: &str, entries: &str) -> String {
    match overlay.lines().position(|line| line == "override:") {
        Some(_) => format!("{}\n{entries}", overlay.trim_end()),
        None => format!("{overlay}\noverride:\n{entries}"),
    }
}
