// SPDX-License-Identifier: Apache-2.0
//! `headwater/standard` 6.0.0 reads the prose of every governed kind by
//! default, and one overlay line turns that off (#2794, HW-DR-0203).
//!
//! The package binds its `default` language regime on `governed_document`, and
//! a kind inherits the binding. Before 6.0.0 no kind of the package bound the
//! regime, so a repository that took the package and declared nothing got no
//! style finding at all. Each case here takes the shipped package and writes
//! the overlay that the documentation shows, and reads the findings through
//! the binary.

use crate::common;
use crate::declared_namespace::{Corpus, DECLARATION, OVERLAY};
use headwater_yaml::Value;

pub(crate) const CONTROLLED: &str = "language.controlled.not_met";
pub(crate) const RETIRED: &str = "language.retired_term.used";

pub(crate) const DECISION: &str = "docs/decisions/0001-the-run-reads-the-page.md";
pub(crate) const SPECIFICATION: &str = "docs/specifications/the-run.md";

/// The two pages that show a reader how to turn the default off. The cases run
/// the bytes of each block, so a block that drifted from the package fails here
/// and not at the reader.
const PAGES: [&str; 2] = [
    "docs/spec/taxonomy-model.md",
    "taxonomy-source/headwater-standard/doctrine/starter.md",
];
const ALL_OFF: &str = "To turn all of it off";
const ONE_KIND_OFF: &str = "To turn it off for one kind";

/// One paragraph for each of the five things that the regime reads, with the
/// severity, the rule, a part of the message, and the overlay that turns that
/// one off and no other.
const BROKEN: [(&str, &str, &str, &str, &str); 5] = [
    (
        "The run reads every page of the shelf in the order that the index gives and then \
         writes one line for each page that it could not read at all today.",
        "warn",
        CONTROLLED,
        "25 words a sentence",
        "add: {regimes.language.default.exempt: [sentence_length]}\n",
    ),
    (
        "The run reads the page; the hook reads the index.",
        "warn",
        CONTROLLED,
        "no semicolon in running prose",
        "add: {regimes.language.default.exempt: [semicolon]}\n",
    ),
    (
        "The run doesn't read the page.",
        "error",
        CONTROLLED,
        "writes `doesn't`",
        "add: {regimes.language.default.exempt: [contraction]}\n",
    ),
    (
        "The behaviour of the page stays the same.",
        "error",
        CONTROLLED,
        "writes `behaviour`",
        "add: {regimes.language.default.exempt: [spelling]}\n",
    ),
    (
        "The run starts prior to the merge.",
        "error",
        RETIRED,
        "`prior to`",
        "remove: [regimes.language.default.retired_terms]\n",
    ),
];

/// The prose of a document whose own text breaks nothing, then `paragraphs`.
fn page(id: &str, sections: [&str; 3], paragraphs: &[&str]) -> String {
    let [first, second, third] = sections;
    let mut text = format!(
        "---\nid: {id}\nstatus: draft\nstatus_since: 2026-12-01\nsummary: The run reads each page \
         one time.\nlast_verified: 2026-12-01\nprovenance:\n  warrant: asserted\n  drafted_by: \
         a-test\n---\n\n# The run reads the page\n\n## {first}\n\nOne run reads one page.\n\n\
         ## {second}\n\nThe run reads each page one time.\n"
    );
    if !third.is_empty() {
        text.push_str(&format!("\n## {third}\n\nA page has one reader.\n"));
    }
    for paragraph in paragraphs {
        text.push_str(&format!("\n{paragraph}\n"));
    }
    text
}

/// A document of a kind that has no identifier scheme.
pub(crate) fn page_without_id(sections: [&str; 3], paragraphs: &[&str]) -> String {
    page("", sections, paragraphs).replacen("id: \n", "", 1)
}

fn decision(paragraphs: &[&str]) -> String {
    page(
        "ACME-DR-0001",
        ["Context", "Decision", "Consequences"],
        paragraphs,
    )
}

/// A corpus on the shipped package with one decision, resolved under `overlay`.
/// `None` is a repository that declares no overlay at all.
pub(crate) fn adopter(label: &str, overlay: Option<&str>, paragraphs: &[&str]) -> Corpus {
    let corpus = Corpus::new(&format!("default-language-{label}"), Some("ACME"), overlay);
    std::fs::remove_file(corpus.0.join("docs/a.md")).expect("the page of the pattern goes");
    corpus.write(DECISION, &decision(paragraphs));
    corpus.write(
        ".headwater/ids/decision_id/ACME-DR-0001",
        &format!("{DECISION}\n"),
    );
    corpus.passes(&["taxonomy", "resolve"]);
    corpus.passes(&["generate"]);
    corpus
}

/// Change the overlay of `corpus` and resolve again.
pub(crate) fn redeclare(corpus: &Corpus, overlay: &str) {
    corpus.write(OVERLAY, overlay);
    corpus.declare(Some("ACME"), true);
    corpus.passes(&["taxonomy", "resolve"]);
    corpus.passes(&["generate"]);
}

fn text(value: &Value, key: &str) -> String {
    value
        .as_map()
        .and_then(|map| map.get(key))
        .and_then(|node| node.value.as_scalar())
        .map(|scalar| scalar.text.clone())
        .unwrap_or_default()
}

/// The style findings on `path`, or on every document where `path` is empty, as
/// `(severity, rule, message)`, by line.
pub(crate) fn styled(corpus: &Corpus, path: &str) -> Vec<(String, String, String)> {
    let ran = corpus.run(&["check", "--no-cache", "--format", "json"]);
    let report = headwater_yaml::load(&ran.out).expect("the report parses");
    let mut found: Vec<(usize, String, String, String)> = report
        .value
        .as_map()
        .and_then(|map| map.get("findings"))
        .and_then(|node| node.value.as_seq())
        .expect("the report lists its findings")
        .iter()
        .map(|item| &item.value)
        .filter(|finding| path.is_empty() || text(finding, "path") == path)
        .filter(|finding| text(finding, "rule").starts_with("language."))
        .map(|finding| {
            (
                text(finding, "line").parse().expect("a line number"),
                text(finding, "severity"),
                text(finding, "rule"),
                text(finding, "message"),
            )
        })
        .collect();
    found.sort();
    found
        .into_iter()
        .map(|(_, severity, rule, message)| (severity, rule, message))
        .collect()
}

/// Assert that the style findings on the decision are the entries of
/// [`BROKEN`] at `kept`, in order, and no other.
fn assert_kept(corpus: &Corpus, kept: &[usize], under: &str) {
    let found = styled(corpus, DECISION);
    assert_eq!(found.len(), kept.len(), "under {under}: {found:#?}");
    for (at, (severity, rule, message)) in kept.iter().zip(&found) {
        let (_, wanted, by, part, _) = BROKEN[*at];
        assert_eq!((wanted, by), (severity.as_str(), rule.as_str()), "{under}");
        assert!(message.contains(part), "`{part}` under {under}: {message}");
    }
}

fn paragraphs() -> Vec<&'static str> {
    BROKEN.iter().map(|broken| broken.0).collect()
}

/// **The decisive case.** A repository that takes the package and declares
/// nothing has its prose read, a strict run fails on it, and the one line
/// turns all of it off.
#[test]
fn a_new_repository_reads_its_prose_and_one_line_turns_it_off() {
    let corpus = adopter(
        "decisive",
        None,
        &[
            "The run doesn't read the page.",
            "The run starts prior to the merge.",
        ],
    );
    let strict = corpus.run(&["check", "--strict"]);
    let report = strict.flat();
    assert_eq!(
        strict.code,
        Some(1),
        "the default reads the prose: {report}"
    );
    for rule in [CONTROLLED, RETIRED] {
        assert!(report.contains(rule), "{rule}: {report}");
    }

    for page in PAGES {
        redeclare(&corpus, &common::printed(page, ALL_OFF));
        corpus.passes(&["check", "--strict"]);
        assert_eq!(styled(&corpus, DECISION), [], "{page}");
    }
}

/// The five things that the default reads, and the severity of each. The errors
/// are the ones that a person can correct with no judgment.
#[test]
fn the_default_reads_five_things_and_three_of_them_are_errors() {
    let corpus = adopter("five", None, &paragraphs());
    assert_kept(&corpus, &[0, 1, 2, 3, 4], "no overlay");
}

/// Each switch that the documentation shows turns off its own check. A switch
/// that took a second check with it, or none, fails here.
#[test]
fn each_switch_turns_off_its_own_check_and_no_other() {
    for (at, (_, _, _, _, overlay)) in BROKEN.iter().enumerate() {
        let corpus = adopter(&format!("switch-{at}"), Some(overlay), &paragraphs());
        let kept: Vec<usize> = (0..BROKEN.len()).filter(|other| *other != at).collect();
        assert_kept(&corpus, &kept, overlay);
    }
}

/// One kind goes off on a regime that checks nothing, and every other kind of
/// the corpus stays on.
#[test]
fn one_kind_goes_off_on_a_regime_of_its_own_and_the_others_stay_on() {
    for (at, page) in PAGES.iter().enumerate() {
        let overlay = common::printed(page, ONE_KIND_OFF);
        let corpus = adopter(&format!("one-kind-{at}"), Some(&overlay), &paragraphs());
        corpus.write(
            SPECIFICATION,
            &page_without_id(["Scope", "Behavior", ""], &paragraphs()),
        );
        corpus.passes(&["generate"]);
        assert_eq!(styled(&corpus, DECISION), [], "{page}");
        assert_eq!(styled(&corpus, SPECIFICATION).len(), BROKEN.len(), "{page}");
    }
}

/// A kind that an adopter declares under `governed_document` is read, with no
/// line about its language. A kind that names its own regime answers to that
/// one alone, and a kind with no `is_a` inherits nothing, so nothing reads it.
#[test]
fn a_declared_kind_inherits_the_default_unless_it_names_a_regime_or_has_no_parent() {
    let kind = |parent: &str, more: &str| {
        format!(
            "add:\n  kinds.runbook: {{{parent}purpose: behavior, write_when: a task repeats, \
             lifecycle: standard{more}}}\n  shelves.runbooks: {{title: Runbooks, path: \
             \"docs/runbooks/**\", homogeneous: true, kind: runbook}}\n"
        )
    };
    let own = ", language: house";
    let house = "  regimes.language.house: {tag: en-US, controlled: none, retired_terms: \
                 [{term: lighthouse, reason: a test retires it}]}\n";
    let path = "docs/runbooks/restart.md";
    let mut broken = paragraphs();
    broken.push("The page names a lighthouse.");
    for (label, overlay, expected) in [
        ("inherits", kind("is_a: governed_document, ", ""), 5),
        (
            "own-regime",
            kind("is_a: governed_document, ", own) + house,
            1,
        ),
        ("no-parent", kind("", ""), 0),
    ] {
        let corpus = adopter(label, Some(&overlay), &[]);
        corpus.write(path, &page_without_id(["Scope", "Behavior", ""], &broken));
        corpus.passes(&["generate"]);
        let found = styled(&corpus, path);
        assert_eq!(found.len(), expected, "{label}: {found:#?}");
        if label == "own-regime" {
            assert!(found[0].2.contains("lighthouse"), "{found:#?}");
        }
    }
}

/// The default is not a wall in front of a new repository: a document that
/// `headwater new` writes for each kind of the starter selection gets no style
/// finding, so the first strict run passes. A kind with no identifier scheme
/// takes the two overlay lines that its refusal prints.
#[test]
fn a_new_document_of_each_starter_kind_passes_a_strict_run() {
    let corpus = Corpus::new(
        "default-language-starter",
        Some("ACME"),
        Some("add:\n  identifier_schemes.decision_id.namespace: ACME\n"),
    );
    std::fs::remove_file(corpus.0.join("docs/a.md")).expect("the page of the pattern goes");
    let declared = corpus.read(DECLARATION);
    let bundles = "  bundles: [design-spec, evidence-and-obligation, decision-record]\n";
    corpus.write(
        DECLARATION,
        &declared.replacen("corpus:\n", &format!("{bundles}corpus:\n"), 1),
    );
    corpus.passes(&["taxonomy", "resolve"]);
    for (kind, more) in [
        ("decision", &[][..]),
        ("specification", &[]),
        ("design_spec", &[]),
        ("decision_register", &[]),
        ("evaluation", &[]),
        ("obligation_record", &["--facet", "waiting_on=build"]),
        ("obligation_register", &[]),
        ("review_prompt", &[]),
        ("review_record", &[]),
    ] {
        let title = format!("The {} of the run", kind.replace('_', " "));
        let mut new = vec!["new", kind, "--title", &title];
        new.extend_from_slice(more);
        let first = corpus.run(&new);
        if first.code != Some(0) {
            let printed: String = first
                .err
                .lines()
                .filter(|line| {
                    let line = line.trim_start();
                    line.starts_with("identifier_schemes.") || line.starts_with("kinds.")
                })
                .map(|line| format!("  {}\n", line.trim_start()))
                .collect();
            assert!(!printed.is_empty(), "{kind}: {}", first.flat());
            corpus.write(OVERLAY, &(corpus.read(OVERLAY) + &printed));
            corpus.passes(&["taxonomy", "resolve"]);
            corpus.passes(&new);
        }
    }
    corpus.passes(&["generate"]);
    corpus.passes(&["check", "--strict"]);
    assert_eq!(styled(&corpus, ""), []);
}
