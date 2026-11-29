// SPDX-License-Identifier: Apache-2.0
//! An overlay extends the British-spelling table of a language regime (#1471).
//!
//! The rule `language.controlled.not_met` carries a built-in table of 24
//! British spellings, which it reads under an `en-US` tag. The owner ruled on
//! 2026-11-30 that the table is extensible by overlay: the built-in words stay,
//! and a `spellings` map under the regime adds words. The case here holds that
//! through the binary: an added word raises the finding, `--fix` writes the
//! American form, and a built-in word still reports beside it.
//!
//! It costs four runs of `check` and two of `taxonomy resolve` over the small
//! fixture root.

mod common;
use common::Root;

/// The fixture decision, which a kind that binds `ste_house` governs.
const DOCUMENT: &str = "docs/decisions/0001-the-warrant-a-person-set.md";

/// A sentence that writes the added word twice. `colour` is in neither the
/// built-in table nor this repository's overlay (a probe oracle needs it to
/// pass there), so only the declaration below makes it a finding.
const COLOUR: &str = "Colour is a property of the page, and the colour of this one is blue.";

/// A sentence that writes a word of the built-in table.
const BEHAVIOUR: &str = "The behaviour of the page stays the same.";

/// The finding the regime raises for a British spelling.
const RULE: &str = "language.controlled.not_met";

/// Add `colour: color` to the house regime and resolve the lock again.
fn declare(root: &Root) {
    let overlay = root.at.join(".headwater/overlay.yml");
    let text = std::fs::read_to_string(&overlay).expect("the overlay reads");
    let from = "    source_form: one_line_per_block\n";
    assert!(text.contains(from), "the overlay declares the house regime");
    let to = format!("{from}    spellings:\n      colour: color\n");
    std::fs::write(&overlay, text.replacen(from, &to, 1)).expect("the overlay writes");
    let resolved = root.run(&["taxonomy", "resolve"]);
    assert_eq!(
        resolved.code,
        Some(0),
        "the lock resolves with a declared spelling: {resolved:?}"
    );
}

/// A report with every run of white space collapsed to one space, because the
/// human format wraps a finding over several lines.
fn flat(report: &str) -> String {
    report.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[test]
fn an_overlay_spelling_raises_the_language_finding_and_fix_writes_it() {
    let root = Root::new("spellings-overlay");
    let path = root.at.join(DOCUMENT);
    let text = std::fs::read_to_string(&path).expect("the document reads");
    std::fs::write(&path, format!("{text}\n{COLOUR}\n\n{BEHAVIOUR}\n"))
        .expect("the document writes");

    // The added sentence is the second line after the old text, and the
    // built-in one the fourth.
    let line = text.lines().count() + 2;
    let colour_at = format!("{DOCUMENT}:{line}:1 ✗ error {RULE} (OB-LANG-1): `ste_house` declares the tag `en-US`, and this sentence writes `Colour` fix (mechanical): write `Color`");
    let behaviour_at = format!("{DOCUMENT}:{}:1 ✗ error {RULE} (OB-LANG-1): `ste_house` declares the tag `en-US`, and this sentence writes `behaviour` fix (mechanical): write `behavior`", line + 2);

    let before = flat(&root.run(&["check"]).out);
    assert!(
        !before.to_lowercase().contains("colour"),
        "`colour` is in neither the built-in table nor the copied overlay, so nothing reports it:\n{before}"
    );
    assert!(
        before.contains(&behaviour_at),
        "the built-in table reports `behaviour` before the change:\n{before}"
    );

    declare(&root);

    let declared = flat(&root.run(&["check", "--no-cache"]).out);
    assert!(
        declared.contains(&colour_at),
        "the declared word raises `{RULE}` at error on its sentence, with its American form:\n{declared}"
    );
    assert_eq!(
        declared.matches("writes `Colour`").count() + declared.matches("writes `colour`").count(),
        1,
        "one finding for the sentence, which names its first British word:\n{declared}"
    );
    assert!(
        declared.contains(&behaviour_at),
        "a declared table adds to the built-in one and does not replace it:\n{declared}"
    );

    let fixed = root.run(&["check", "--fix"]);
    assert_eq!(fixed.code, Some(0), "the fix run succeeds: {fixed:?}");
    let once = std::fs::read_to_string(&path).expect("the document reads");
    assert!(
        once.contains("Color is a property of the page, and the colour of this one is blue."),
        "the first fix writes the first British word of the sentence, in its case:\n{once}"
    );
    assert!(
        once.contains("The behavior of the page"),
        "the fix writes the built-in word as well:\n{once}"
    );

    root.run(&["check", "--fix"]);
    let twice = std::fs::read_to_string(&path).expect("the document reads");
    assert!(
        twice.contains("Color is a property of the page, and the color of this one is blue."),
        "the second fix writes the second British word:\n{twice}"
    );
    let after = flat(&root.run(&["check"]).out).to_lowercase();
    assert!(
        !after.contains("colour") && !after.contains("behaviour"),
        "nothing reports once both words are fixed:\n{after}"
    );
}
