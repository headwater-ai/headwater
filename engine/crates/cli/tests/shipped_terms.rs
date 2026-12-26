// SPDX-License-Identifier: Apache-2.0
//! `headwater/standard` ships a list of retired terms on
//! `regimes.language.default`, and a corpus takes it with one overlay line
//! (#2633).
//!
//! No kind of the package binds the regime (HW-DR-0056), so the cases here
//! write the line an adopter writes, `kinds.decision.language: default`, and
//! read the findings through the binary. The list holds 39 terms: 15 name a
//! replacement, so they are errors with a patch, and 24 do not, so they are
//! warnings whose reason carries the suggested form.
//!
//! This repository binds its own regime, `ste_house`, and no reference can
//! share a list between two regimes. The overlay holds a copy of the 39
//! entries, and the last case here fails when the copy drifts.

use crate::common;
use common::Root;
use headwater_yaml::Value;

/// The fixture decision, which the root copies from
/// `engine/crates/cli/fixtures/change/docs`.
const DECISION: &str = "docs/decisions/0001-the-warrant-a-person-set.md";

const RULE: &str = "language.retired_term.used";

/// One paragraph for each case, in the order the findings come out.
const FILLER: &str = "The reader simply opens the page.";
const WORDY: &str = "The run starts prior to the merge.";
const EXEMPT: &str = "This is the very page that the run reads.";
const MIXED: &str = "The very page is very long.";
const QUOTED: &str = "The record says \"prior to the run\" and stops there.";

/// Bind `default` on the decision kind, put `removed` first under the
/// `remove_from` block of the overlay, write the five paragraphs and resolve
/// the lock again. Answers the line of the first paragraph.
fn adopt(root: &Root, removed: &str) -> usize {
    let overlay = root.at.join(".headwater/overlay.yml");
    let text = std::fs::read_to_string(&overlay).expect("the overlay reads");
    let from = "  kinds.decision.language:            ste_house\n";
    assert!(text.contains(from), "the overlay binds the decision kind");
    let text = text.replacen(from, "  kinds.decision.language: default\n", 1);
    let block = "\nremove_from:\n";
    assert!(text.contains(block), "the overlay removes something");
    let text = text.replacen(block, &format!("{block}{removed}"), 1);
    std::fs::write(&overlay, text).expect("the overlay writes");

    let decision = root.at.join(DECISION);
    let text = std::fs::read_to_string(&decision).expect("the decision reads");
    let first = text.lines().count() + 2;
    let added = [FILLER, WORDY, EXEMPT, MIXED, QUOTED].join("\n\n");
    std::fs::write(&decision, format!("{text}\n{added}\n")).expect("the decision writes");

    let resolved = root.run(&["taxonomy", "resolve"]);
    assert_eq!(resolved.code, Some(0), "the lock resolves: {resolved:?}");
    first
}

fn member<'a>(value: &'a Value, key: &str) -> Option<&'a Value> {
    value.as_map()?.get(key).map(|node| &node.value)
}

fn text(value: &Value, key: &str) -> String {
    member(value, key)
        .and_then(Value::as_scalar)
        .map(|scalar| scalar.text.clone())
        .unwrap_or_default()
}

/// The findings of the retired-term rule on the decision, one line each:
/// `<line> <severity> <term>, <remediation>`.
fn findings(root: &Root) -> Vec<String> {
    let ran = root.run(&["check", "--no-cache", "--format", "json"]);
    let report = headwater_yaml::load(&ran.out).expect("the report parses");
    member(&report.value, "findings")
        .and_then(Value::as_seq)
        .expect("the report lists its findings")
        .iter()
        .map(|item| &item.value)
        .filter(|finding| text(finding, "rule") == RULE && text(finding, "path") == DECISION)
        .map(|finding| {
            let message = text(finding, "message");
            let (_, rest) = message
                .split_once("`default` retires `")
                .expect("the message names the shipped regime");
            let (term, _) = rest.split_once('`').expect("the message names the term");
            format!(
                "{} {} {term}, {}",
                text(finding, "line"),
                text(finding, "severity"),
                text(finding, "remediation")
            )
        })
        .collect()
}

#[test]
fn one_overlay_line_turns_the_shipped_list_on() {
    let root = Root::new("shipped-terms");
    let first = adopt(&root, "");
    assert_eq!(
        findings(&root),
        [
            format!("{first} warn simply, rewrite the sentence without `simply`"),
            format!("{} error prior to, write `before`", first + 2),
            format!("{} warn very, rewrite the sentence without `very`", first + 6),
        ],
        "one finding for the filler word, one for the wordy phrase, one for the \
         sentence that writes both `the very` and `is very`, and none for \
         `the very` alone or for the quotation"
    );

    let fixed = root.run(&["check", "--fix"]);
    assert_eq!(fixed.code, Some(0), "the fix run succeeds: {fixed:?}");
    let after = std::fs::read_to_string(root.at.join(DECISION)).expect("the decision reads");
    assert!(
        after.contains("The run starts before the merge."),
        "the fix writes the replacement:\n{after}"
    );
    for kept in [FILLER, EXEMPT, MIXED, QUOTED] {
        assert!(after.contains(kept), "the fix leaves `{kept}`:\n{after}");
    }
}

/// The changelog tells an adopter to copy the whole entry under `remove_from`.
#[test]
fn an_overlay_turns_one_shipped_term_off() {
    let root = Root::new("shipped-terms-off");
    let first = adopt(
        &root,
        "  regimes.language.default.retired_terms:\n    \
         - {term: simply, reason: it adds nothing to the sentence}\n",
    );
    let found = findings(&root);
    assert_eq!(found.len(), 2, "`simply` alone goes: {found:?}");
    assert!(found[0].starts_with(&format!("{} error prior to", first + 2)));
}

/// The entries of one regime in the committed lock of this repository.
fn entries(regime: &str) -> Vec<Value> {
    let lock = common::repository().join(".headwater/taxonomy.lock");
    let text = std::fs::read_to_string(lock).expect("the lock reads");
    let lock = headwater_yaml::load(&text).expect("the lock parses");
    ["taxonomy", "regimes", "language", regime, "retired_terms"]
        .iter()
        .try_fold(&lock.value, |at, key| member(at, key))
        .and_then(Value::as_seq)
        .unwrap_or_default()
        .iter()
        .map(|item| item.value.clone())
        .collect()
}

/// One entry as text, so that two entries compare without their spans.
fn row(entry: &Value) -> String {
    let not_after: Vec<String> = member(entry, "not_after")
        .and_then(Value::as_seq)
        .unwrap_or_default()
        .iter()
        .filter_map(|word| Some(word.value.as_scalar()?.text.clone()))
        .collect();
    format!(
        "{} -> {:?} not after {not_after:?}: {}",
        text(entry, "term"),
        text(entry, "replacement"),
        text(entry, "reason"),
    )
}

#[test]
fn the_package_ships_39_terms_and_15_of_them_name_a_replacement() {
    let shipped = entries("default");
    let replaced: Vec<String> = shipped
        .iter()
        .filter(|entry| member(entry, "replacement").is_some())
        .map(|entry| format!("{} -> {}", text(entry, "term"), text(entry, "replacement")))
        .collect();
    assert_eq!(
        replaced,
        [
            "in order to -> to",
            "all of the -> all the",
            "due to the fact that -> because",
            "because of the fact that -> because",
            "at the present time -> now",
            "prior to -> before",
            "subsequent to -> after",
            "in spite of the fact that -> although",
            "has the ability to -> can",
            "is able to -> can",
            "are able to -> can",
            "each and every -> every",
            "on a regular basis -> regularly",
            "in close proximity to -> near",
            "take into account -> consider",
        ]
    );
    assert_eq!(shipped.len(), 39);
}

#[test]
fn the_house_list_of_this_repository_holds_every_shipped_entry() {
    let house: Vec<String> = entries("ste_house").iter().map(row).collect();
    let shipped: Vec<String> = entries("default").iter().map(row).collect();
    assert!(!shipped.is_empty(), "the package ships a list");
    let absent: Vec<&String> = shipped.iter().filter(|row| !house.contains(row)).collect();
    assert!(
        absent.is_empty(),
        "`regimes.language.ste_house` in `.headwater/overlay.yml` copies each entry of \
         `regimes.language.default`, and these are absent or differ: {absent:#?}"
    );
}
