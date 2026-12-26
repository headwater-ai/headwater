// SPDX-License-Identifier: Apache-2.0
//! A language regime turns off one check of the controlled language by name
//! (#2794).
//!
//! `language.controlled.not_met` is four checks: sentence length, a semicolon,
//! a contraction and a British spelling. `controlled: none` turns off all four,
//! and until this member no line turned off one. The cases here write the line
//! an adopter writes, `regimes.language.default.exempt: [<name>]`, over a
//! regime that the shipped package declares, and read the findings through the
//! binary.
//!
//! The document breaks each check once and writes one retired term, so an
//! exemption that turned off a second check, or none, or the term, fails here.

use crate::common;
use common::Root;
use headwater_yaml::Value;

/// The fixture decision, which the root copies from
/// `engine/crates/cli/fixtures/change/docs`.
const DECISION: &str = "docs/decisions/0001-the-warrant-a-person-set.md";

const CONTROLLED: &str = "language.controlled.not_met";
const RETIRED: &str = "language.retired_term.used";

/// One paragraph for each check, and the name that exempts it.
const BROKEN: [(&str, &str); 4] = [
    (
        "sentence_length",
        "The run reads every page of the shelf in the order that the index gives and then \
         writes one line for each page that it could not read at all today.",
    ),
    (
        "semicolon",
        "The run reads the page; the hook reads the index.",
    ),
    ("contraction", "The run doesn't read the page."),
    ("spelling", "The behaviour of the page stays the same."),
];

/// The paragraph after the four, which writes a term that `default` retires.
const TERM: &str = "The run starts prior to the merge.";

/// What the report says of each paragraph: a severity, a rule and a part of
/// the message that no other check writes.
const SAID: [(&str, &str, &str); 5] = [
    ("warn", CONTROLLED, "25 words a sentence"),
    ("warn", CONTROLLED, "no semicolon in running prose"),
    ("error", CONTROLLED, "writes `doesn't`"),
    ("error", CONTROLLED, "writes `behaviour`"),
    ("error", RETIRED, "`prior to`"),
];

/// Bind the decision kind to the shipped `default` regime, turn its controlled
/// language on, write `members` under `add:`, and resolve the lock again.
/// Answers whether the lock resolved and what the run said on standard error.
fn declare(root: &Root, members: &str) -> (Option<i32>, String) {
    let overlay = root.at.join(".headwater/overlay.yml");
    let text = std::fs::read_to_string(&overlay).expect("the overlay reads");
    let from = "  kinds.decision.language:            ste_house\n";
    assert!(text.contains(from), "the overlay binds the decision kind");
    let to = format!("  kinds.decision.language: default\n{members}");
    let text = text.replacen(from, &to, 1);
    let block = "\noverride:\n";
    assert!(text.contains(block), "the overlay overrides something");
    let on = format!("{block}  regimes.language.default.controlled: ste-house\n");
    std::fs::write(&overlay, text.replacen(block, &on, 1)).expect("the overlay writes");
    let ran = root.run(&["taxonomy", "resolve"]);
    (ran.code, format!("{}{}", ran.out, ran.err))
}

/// The four broken paragraphs and the retired term, after `before`.
fn prose(before: &str) -> String {
    let paragraphs: Vec<&str> = BROKEN.iter().map(|(_, text)| *text).chain([TERM]).collect();
    format!("{before}\n{}\n", paragraphs.join("\n\n"))
}

/// A root whose decision holds the five paragraphs, under `members`.
fn adopter(label: &str, members: &str) -> Root {
    let root = Root::new(label);
    let decision = root.at.join(DECISION);
    let text = std::fs::read_to_string(&decision).expect("the decision reads");
    std::fs::write(&decision, prose(&text)).expect("the decision writes");
    let (code, said) = declare(&root, members);
    assert_eq!(code, Some(0), "the lock resolves with {members:?}: {said}");
    root
}

fn exempting(names: &str) -> String {
    format!("  regimes.language.default.exempt: [{names}]\n")
}

fn text(value: &Value, key: &str) -> String {
    value
        .as_map()
        .and_then(|map| map.get(key))
        .and_then(|node| node.value.as_scalar())
        .map(|scalar| scalar.text.clone())
        .unwrap_or_default()
}

/// The findings of the two rules on `path`, as `(severity, rule, message)`, in
/// the order of the report.
fn findings(root: &Root, path: &str) -> Vec<(String, String, String)> {
    let ran = root.run(&["check", "--no-cache", "--format", "json"]);
    let report = headwater_yaml::load(&ran.out).expect("the report parses");
    let mut found: Vec<(usize, String, String, String)> = report
        .value
        .as_map()
        .and_then(|map| map.get("findings"))
        .and_then(|node| node.value.as_seq())
        .expect("the report lists its findings")
        .iter()
        .map(|item| &item.value)
        .filter(|finding| text(finding, "path") == path)
        .filter(|finding| [CONTROLLED, RETIRED].contains(&text(finding, "rule").as_str()))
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

/// Assert that the report on `path` is exactly the entries of [`SAID`] at
/// `kept`, in order.
fn assert_said(root: &Root, path: &str, kept: &[usize], under: &str) {
    let found = findings(root, path);
    assert_eq!(found.len(), kept.len(), "under {under}: {found:#?}");
    for (at, (severity, rule, message)) in kept.iter().zip(&found) {
        let (wanted, by, part) = SAID[*at];
        assert_eq!((wanted, by), (severity.as_str(), rule.as_str()), "{under}");
        assert!(message.contains(part), "under {under}: {message}");
    }
}

#[test]
fn an_absent_member_runs_all_four_checks() {
    let root = adopter("exempt-none", "");
    assert_said(&root, DECISION, &[0, 1, 2, 3, 4], "no exemption");
}

/// The decisive case: each name turns off its own check, and every other
/// finding of the document stays.
#[test]
fn each_name_turns_off_its_own_check_and_no_other() {
    for (at, (name, _)) in BROKEN.iter().enumerate() {
        let root = adopter(&format!("exempt-{name}"), &exempting(name));
        let kept: Vec<usize> = (0..SAID.len()).filter(|other| *other != at).collect();
        assert_said(&root, DECISION, &kept, name);
    }
}

#[test]
fn all_four_names_leave_the_retired_term() {
    let all = BROKEN.map(|(name, _)| name).join(", ");
    let root = adopter("exempt-all", &exempting(&all));
    assert_said(&root, DECISION, &[4], &all);
}

/// `spelling` turns off the words that the regime declares as well as the
/// built-in table.
#[test]
fn an_exempt_spelling_covers_the_words_the_regime_declares() {
    let spellings = "  regimes.language.default.spellings: {merge: join}\n";
    let count = |root: &Root| {
        findings(root, DECISION)
            .iter()
            .filter(|(_, _, message)| message.contains("declares the tag"))
            .count()
    };
    let read = adopter("exempt-declared-read", spellings);
    assert_eq!(count(&read), 2, "the built-in word and the declared one");
    let exempt = adopter(
        "exempt-declared",
        &format!("{spellings}{}", exempting("spelling")),
    );
    assert_eq!(count(&exempt), 0, "neither word is a finding");
}

#[test]
fn a_name_outside_the_set_is_refused_at_resolve() {
    for name in ["retired_terms", "semicolons"] {
        let root = Root::new("exempt-unknown");
        let (code, said) = declare(&root, &exempting(name));
        assert_eq!(code, Some(1), "`{name}` is refused: {said}");
        assert!(said.contains(name), "the refusal names it: {said}");
        assert!(
            said.contains("sentence_length"),
            "the refusal lists the set: {said}"
        );
    }
}

/// A path outside the corpus root answers to the regime that lists it, on the
/// same terms as a document (HW-DR-0084).
#[test]
fn an_exemption_reaches_a_path_outside_the_corpus_root() {
    let listed = "  regimes.language.default.outside_root: [NOTES.md]\n";
    let root = adopter(
        "exempt-outside",
        &format!("{listed}{}", exempting("semicolon")),
    );
    std::fs::write(root.at.join("NOTES.md"), prose("# Notes\n")).expect("the page writes");
    assert_said(&root, "NOTES.md", &[0, 2, 3, 4], "an outside path");
}

/// An exemption on one regime moves nothing for a kind that binds another.
#[test]
fn an_exemption_belongs_to_its_regime() {
    let root = adopter("exempt-other-regime", &exempting("semicolon"));
    let overlay = root.at.join(".headwater/overlay.yml");
    let text = std::fs::read_to_string(&overlay).expect("the overlay reads");
    let bound = "kinds.decision.language: default\n";
    let back = text.replacen(bound, "kinds.decision.language: ste_house\n", 1);
    std::fs::write(&overlay, back).expect("the overlay writes");
    assert_eq!(root.run(&["taxonomy", "resolve"]).code, Some(0));
    assert_said(&root, DECISION, &[0, 1, 2, 3, 4], "`ste_house`");
}

/// The paragraph of `headwater new` that states what the check reads, with
/// each run of white space as one space.
fn answers_to(root: &Root) -> String {
    let made = root.run(&["new", "decision", "--title", "A scratch ruling"]);
    assert_eq!(made.code, Some(0), "the verb writes: {made:?}");
    assert!(
        made.out
            .contains("  it grades no other rule of the controlled language,"),
        "an exempt check is one the engine can grade and does not: {}",
        made.out
    );
    made.out
        .lines()
        .find(|line| line.trim_start().starts_with("`headwater check`"))
        .expect("the report states what the check reads")
        .trim()
        .to_string()
}

#[test]
fn headwater_new_names_the_checks_that_run() {
    let cases = [
        (
            "",
            "sentence length, a semicolon in running prose, a contraction and a British \
             spelling mechanically, plus 39 retired terms this taxonomy names",
        ),
        (
            "semicolon",
            "sentence length, a contraction and a British spelling mechanically, plus 39 \
             retired terms this taxonomy names",
        ),
        (
            "sentence_length, contraction",
            "a semicolon in running prose and a British spelling mechanically, plus 39 \
             retired terms this taxonomy names",
        ),
        (
            "sentence_length, semicolon, contraction",
            "a British spelling mechanically, plus 39 retired terms this taxonomy names",
        ),
        (
            "sentence_length, semicolon, contraction, spelling",
            "39 retired terms this taxonomy names, and runs no check of the controlled language",
        ),
    ];
    for (names, reads) in cases {
        let root = Root::new("exempt-new");
        let (code, said) = declare(&root, &exempting(names));
        assert_eq!(code, Some(0), "the lock resolves: {said}");
        assert_eq!(
            answers_to(&root),
            format!("`headwater check` reads {reads}"),
            "under [{names}]"
        );
    }
}

/// The built-in spelling table is read under `en-US` alone, so a regime with
/// another tag runs the check only for the words it declares.
#[test]
fn headwater_new_names_the_spelling_check_only_where_it_has_a_table() {
    let terms = "mechanically, plus 39 retired terms this taxonomy names";
    let three = "sentence length, a semicolon in running prose";
    let cases = [
        ("", format!("{three} and a contraction {terms}")),
        (
            "  regimes.language.default.spellings: {merge: join}\n",
            format!("{three}, a contraction and a British spelling {terms}"),
        ),
    ];
    for (members, reads) in cases {
        let root = Root::new("exempt-new-en-gb");
        let overlay = root.at.join(".headwater/overlay.yml");
        let text = std::fs::read_to_string(&overlay).expect("the overlay reads");
        let tagged = "\noverride:\n  regimes.language.default.tag: en-GB\n";
        std::fs::write(&overlay, text.replacen("\noverride:\n", tagged, 1))
            .expect("the overlay writes");
        let (code, said) = declare(&root, members);
        assert_eq!(code, Some(0), "the lock resolves: {said}");
        assert_eq!(
            answers_to(&root),
            format!("`headwater check` reads {reads}"),
            "under {members:?}"
        );
    }
}
