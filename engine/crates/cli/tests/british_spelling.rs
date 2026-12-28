// SPDX-License-Identifier: Apache-2.0
//! A team that writes British English states one tag, and a heading that the
//! kind requires is never corrected (#2843, HW-DR-0206).
//!
//! # The defect this file exists for
//!
//! A contract can require a heading whose words a language rule refuses, such
//! as `Behavioural Requirements` under `en-US`. The rule reported the heading,
//! `headwater check --fix` rewrote it, and the next check reported the required
//! section as missing. No text satisfied both rules. A contraction and a
//! retired term did the same thing under any tag.
//!
//! Each case takes the shipped package and reads the findings through the
//! binary. `a_hub_states_british_spelling_for_its_consumers` in
//! `hub_layer.rs` holds the same tag in a published package.

use crate::common;
use crate::declared_namespace::Corpus;
use crate::default_language::{
    adopter, page_without_id, redeclare, styled, CONTROLLED, RETIRED, SPECIFICATION,
};

/// The two pages that show the setting. The cases run the bytes of each block.
const PAGES: [&str; 2] = [
    "docs/spec/taxonomy-model.md",
    "docs/how-to/bring-an-existing-docs-tree-under-headwater.md",
];
const BRITISH: &str = "To write British or Australian English";

/// The British half of the built-in table, one entry for each of its 24 rows.
pub(crate) const WORDS: [&str; 24] = [
    "organisation",
    "organisations",
    "organise",
    "organised",
    "organises",
    "organising",
    "artefact",
    "artefacts",
    "behaviour",
    "behaviours",
    "behavioural",
    "customise",
    "customised",
    "customises",
    "customising",
    "customisation",
    "judgement",
    "judgements",
    "licence",
    "licences",
    "licenced",
    "catalogue",
    "catalogues",
    "catalogued",
];

/// Three headings that a language rule refuses and a contract requires: one
/// for a spelling, one for a contraction and one for a retired term.
const HEADINGS: [&str; 3] = [
    "Behavioural Requirements",
    "What we don't know",
    "Prior to release",
];
const REQUIRE: &str =
    "add_to:\n  kinds.specification.sections.require: [Behavioural Requirements, \
                       \"What we don't know\", Prior to release]\n";

/// One sentence for each of `words`.
pub(crate) fn sentences(words: &[&str]) -> Vec<String> {
    words
        .iter()
        .map(|word| format!("The page names one {word} here."))
        .collect()
}

/// A specification with the headings its kind requires, then `blocks`.
fn specification(corpus: &Corpus, blocks: &[&str]) {
    corpus.write(
        SPECIFICATION,
        &page_without_id(["Scope", "Behavior", ""], blocks),
    );
}

/// The style findings on the specification, one `rule: message` for each.
fn found(corpus: &Corpus) -> Vec<String> {
    styled(corpus, SPECIFICATION)
        .into_iter()
        .map(|(_, rule, message)| format!("{rule}: {message}"))
        .collect()
}

/// Assert that the findings are the parts of `wanted`, in order, and no other.
fn assert_found(corpus: &Corpus, wanted: &[(&str, &str)], under: &str) {
    let found = found(corpus);
    assert_eq!(found.len(), wanted.len(), "{under}: {found:#?}");
    for ((rule, part), line) in wanted.iter().zip(&found) {
        assert!(
            line.starts_with(rule) && line.contains(part),
            "{under}: `{rule}` on `{part}`: {line}"
        );
    }
}

/// Run `check --fix`, and give back the document it left.
fn fixed(corpus: &Corpus) -> String {
    corpus.run(&["check", "--fix"]);
    corpus.read(SPECIFICATION)
}

/// Assert that the report names no required section that is missing.
fn assert_sections_hold(corpus: &Corpus) {
    let report = corpus.run(&["check"]).flat();
    assert!(!report.contains("requires the section"), "{report}");
}

/// **The decisive case.** The contract states the three headings, so the
/// author cannot change them. No word rule reports one, and `--fix` keeps the
/// bytes of each. The same words in another heading and in a sentence under a
/// required heading are still errors.
#[test]
fn a_required_heading_keeps_its_words_under_fix() {
    let corpus = adopter("british-decisive", Some(REQUIRE), &[]);
    let headings = HEADINGS.map(|heading| format!("## {heading}"));
    let text = "The page has one reader.";
    let mut blocks = vec!["## The licence", text];
    for heading in &headings {
        blocks.extend([heading.as_str(), text]);
    }
    specification(&corpus, &blocks);
    assert_found(
        &corpus,
        &[(CONTROLLED, "writes `licence`")],
        "headings alone",
    );
    let after = fixed(&corpus);
    for heading in &headings {
        assert!(after.contains(&format!("\n{heading}\n")), "{after}");
    }
    assert!(after.contains("\n## The license\n"), "{after}");
    assert_found(&corpus, &[], "after the fix");
    assert_sections_hold(&corpus);

    specification(
        &corpus,
        &[
            &headings[0],
            "The behavioural part comes first.",
            &headings[1],
            "The run doesn't read the page.",
            &headings[2],
            "The run starts prior to the merge.",
            "## What we don't read",
            "## Prior to merge",
        ],
    );
    assert_found(
        &corpus,
        &[
            (CONTROLLED, "writes `behavioural`"),
            (CONTROLLED, "writes `doesn't`"),
            (RETIRED, "`prior to`"),
            (CONTROLLED, "writes `don't`"),
            (RETIRED, "`prior to`"),
        ],
        "text and other headings",
    );
}

/// The British half. The package requires `Behavior` of a specification, and a
/// team that declares the pair refuses that word everywhere else.
#[test]
fn a_required_american_heading_keeps_its_words_under_a_british_tag() {
    let overlay = "add: {regimes.language.default.spellings: {behavior: behaviour}}\n\
                   override: {regimes.language.default.tag: en-GB}\n";
    let corpus = adopter("british-heading", Some(overlay), &[]);
    specification(
        &corpus,
        &["The behavior stays the same.", "## The behavior of a page"],
    );
    let refused = (CONTROLLED, "writes `behavior`");
    assert_found(&corpus, &[refused, refused], "en-GB with the pair");
    let after = fixed(&corpus);
    for line in [
        "## Behavior",
        "The behaviour stays the same.",
        "## The behaviour of a page",
    ] {
        assert!(after.contains(&format!("\n{line}\n")), "{line}: {after}");
    }
    assert_sections_hold(&corpus);
}

/// Every form in which a heading satisfies a contract is the form that the
/// word rules pass over, and so is a section that is not owed now or that a
/// parent kind requires. A heading that names a longer section is not one, and
/// neither is a heading that only another kind requires.
#[test]
fn each_way_to_name_a_required_section_is_left_alone() {
    let when = "add: {kinds.specification.sections.require_when: {Behavioural Requirements: \
                {status: deprecated}}}\n";
    let parent = "add: {kinds.governed_document.sections: {require: [Behavioural \
                  Requirements, Prior to release]}}\n";
    let other = "add_to:\n  kinds.decision.sections.require: [Behavioural Requirements]\n";
    let other_term = "add_to:\n  kinds.decision.sections.require: [Prior to release]\n";
    for (label, overlay, heading, wanted) in [
        ("id", REQUIRE, "## Behavioural requirements {#br}", &[][..]),
        (
            "comment",
            REQUIRE,
            "## Behavioural <!-- a note --> requirements",
            &[],
        ),
        (
            "setext",
            REQUIRE,
            "Behavioural Requirements\n------------------------",
            &[],
        ),
        ("not-owed-now", when, "## Behavioural Requirements", &[]),
        ("inherited", parent, "### Behavioural Requirements", &[]),
        ("inherited-term", parent, "### Prior to release", &[]),
        (
            "text-on-the-next-line",
            REQUIRE,
            "## Behavioural Requirements\nThe licence is on this page.",
            &[(CONTROLLED, "writes `licence`")],
        ),
        (
            "another-kind",
            other,
            "## Behavioural Requirements",
            &[(CONTROLLED, "writes `Behavioural`")],
        ),
        (
            "another-kind-term",
            other_term,
            "## Prior to release",
            &[(RETIRED, "`prior to`")],
        ),
        (
            "longer",
            REQUIRE,
            "## Behavioural Requirements of a page",
            &[(CONTROLLED, "writes `Behavioural`")],
        ),
    ] {
        let corpus = adopter(&format!("british-{label}"), Some(overlay), &[]);
        specification(&corpus, &[heading, "The page has one reader."]);
        assert_found(&corpus, wanted, label);
        if wanted.is_empty() {
            let after = fixed(&corpus);
            assert!(after.contains(&format!("\n{heading}\n")), "{after}");
        }
    }
}

/// The setting that both pages show, over each word of the built-in table. The
/// first half shows that each word is an error with no overlay, so the second
/// half cannot pass on a word that nothing reads. `en-AU` is the tag that both
/// pages name for Australian English, in the place of `en-GB`, and `en-NZ`
/// stands for a tag that neither page names.
#[test]
fn the_documented_overlay_accepts_each_british_word_of_the_table() {
    let written = sentences(&WORDS);
    let blocks: Vec<&str> = written.iter().map(String::as_str).collect();
    let corpus = adopter("british-words", None, &[]);
    specification(&corpus, &blocks);
    let refused = WORDS.map(|word| format!("writes `{word}`"));
    let refused: Vec<(&str, &str)> = refused
        .iter()
        .map(|part| (CONTROLLED, part.as_str()))
        .collect();
    assert_found(&corpus, &refused, "en-US");

    for page in PAGES {
        let british = common::printed(page, BRITISH);
        assert!(british.contains("tag: en-GB\n"), "{page}: {british}");
        for tag in ["en-GB", "en-AU", "en-NZ"] {
            redeclare(&corpus, &british.replacen("en-GB", tag, 1));
            assert_found(&corpus, &[], &format!("{page} at {tag}"));
        }
    }
}

/// The British tag reports no American form, because 18 of the 24 are correct
/// in some British use. A team that refuses one declares the pair, and the
/// pair is one finding with a correction.
#[test]
fn a_british_tag_reports_an_american_form_only_where_the_regime_declares_it() {
    let american = ["behavior", "organization", "license", "judgment", "catalog"];
    let written = sentences(&american);
    let blocks: Vec<&str> = written.iter().map(String::as_str).collect();
    let tag = common::printed(PAGES[0], BRITISH);
    let corpus = adopter("british-american", Some(&tag), &[]);
    specification(&corpus, &blocks);
    assert_found(&corpus, &[], "en-GB");

    redeclare(
        &corpus,
        &format!("add: {{regimes.language.default.spellings: {{behavior: behaviour}}}}\n{tag}"),
    );
    assert_found(
        &corpus,
        &[(CONTROLLED, "writes `behavior`")],
        "en-GB with one pair",
    );
    let after = fixed(&corpus);
    assert!(after.contains("one behaviour here"), "{after}");
    assert!(after.contains("one organization here"), "{after}");
}
