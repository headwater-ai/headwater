// SPDX-License-Identifier: Apache-2.0
//! The words inside a web address, a mail address (#2861) or a file path (#2891)
//! are not prose.
//!
//! # The defect this file exists for
//!
//! The spelling, contraction and retired-term checks read the words of
//! `https://example.org/behaviour`, and `headwater check --fix` wrote
//! `https://example.org/behavior`, which is a different page. An address in
//! `<…>` got the finding and a patch that the applier refused.
//!
//! The same run wrote `docs/behavior.md` for `docs/behaviour.md`, which is no
//! file.
//!
//! This file also holds the word that `check --fix` changes where a longer word
//! of the same sentence holds the same letters (#2899). `widget-maker sells a
//! widget` is a finding on the second word, and the patch went to the first.
//!
//! Each case drives the binary on the shipped package. The table of where an
//! address or a path starts and ends is in `sentences.rs` of `headwater-doc`.

use crate::declared_namespace::Corpus;
use crate::default_language::{
    adopter, page_without_id, styled, CONTROLLED, DECISION, RETIRED, SPECIFICATION,
};

/// Two retired terms with a replacement, one of two words. The shipped regime carries `en-US`.
const RETIRE: &str = "add_to:\n  regimes.language.default.retired_terms:\n    \
                      - {term: whitelist, replacement: allowlist, reason: a test retires it}\n    \
                      - {term: white list, replacement: allowlist, reason: a test retires it}\n";

/// One line, the rule and the word of its one finding, and the line after
/// `check --fix`. An empty rule is no finding.
type Row<'a> = (&'a str, &'a str, &'a str, &'a str);

/// A corpus whose specification holds `paragraphs`, one line for each, and
/// whose overlay is `overlay`.
fn corpus(label: &str, overlay: &str, paragraphs: &[&str]) -> Corpus {
    let corpus = adopter(&format!("web-address-{label}"), Some(overlay), &[]);
    corpus.write(
        SPECIFICATION,
        &page_without_id(["Scope", "Behavior", ""], paragraphs),
    );
    corpus.passes(&["generate"]);
    corpus
}

/// Assert that `source` gets one finding of `rule` that names `word`, or none
/// where `rule` is empty, and that `check --fix` leaves `after`.
fn assert_rows(label: &str, rows: &[Row]) {
    assert_rows_with(label, RETIRE, rows);
}

/// [`assert_rows`] on a corpus with this overlay. A finding that `--fix` does
/// not repair stands after it, and one that it repairs is gone. A second
/// `--fix` moves no byte.
fn assert_rows_with(label: &str, overlay: &str, rows: &[Row]) {
    let sources: Vec<&str> = rows.iter().map(|row| row.0).collect();
    let corpus = corpus(label, overlay, &sources);
    let found: Vec<String> = styled(&corpus, SPECIFICATION)
        .into_iter()
        .map(|(_, rule, message)| format!("{rule}: {message}"))
        .collect();
    let wanted: Vec<_> = rows.iter().filter(|row| !row.1.is_empty()).collect();
    assert_eq!(found.len(), wanted.len(), "{label}: {found:#?}");
    for ((source, rule, word, _), line) in wanted.iter().zip(&found) {
        assert!(
            line.starts_with(rule) && line.contains(&format!("`{word}`")),
            "{label}: `{source}` wants `{rule}` on `{word}`: {line}"
        );
    }
    let by_hand = wanted.iter().filter(|row| row.0 == row.3).count();
    let ran = corpus.run(&["check"]);
    assert_eq!(ran.flat().matches(BY_HAND).count(), by_hand, "{label}");
    let before = corpus.read(SPECIFICATION);
    let ran = corpus.run(&["check", "--fix"]);
    assert_eq!(ran.code, Some(0), "{label}: {}", ran.flat());
    let mut expected = before;
    for (source, _, _, after) in rows {
        expected = expected.replacen(&format!("\n{source}\n"), &format!("\n{after}\n"), 1);
    }
    assert_eq!(corpus.read(SPECIFICATION), expected, "{label}");
    assert_eq!(styled(&corpus, SPECIFICATION).len(), by_hand, "{label}");
    let ran = corpus.run(&["check", "--fix"]);
    assert_eq!(ran.code, Some(0), "{label}: {}", ran.flat());
    assert_eq!(corpus.read(SPECIFICATION), expected, "{label}: second run");
}

/// The part of a remediation that says that the finding has no patch. The text
/// after it says why, and `outside_root.rs` of the check crate holds that text.
const BY_HAND: &str = "by hand";

/// A line with no finding, which `check --fix` leaves.
fn silent(line: &str) -> Row<'_> {
    (line, "", "", line)
}

/// A line where the retired `term` is reported and `check --fix` leaves it.
fn by_hand<'a>(line: &'a str, term: &'a str) -> Row<'a> {
    (line, RETIRED, term, line)
}

/// Assert that no line gets a finding and that `check --fix` moves no byte.
fn assert_silent(label: &str, sources: &[&str]) {
    let rows: Vec<_> = sources.iter().map(|line| silent(line)).collect();
    assert_rows(label, &rows);
}

/// **The decisive case.** Each check has its word in a bare address and in one
/// between angle brackets, and the page has one ordinary misspelled word. That
/// word is the one finding of a strict run and the one word that `--fix`
/// changes, and nothing is refused. The page is a decision, because a
/// specification of the shipped package has no identifier scheme and fails a
/// strict run by itself.
#[test]
fn an_address_keeps_its_bytes_and_the_word_beside_it_is_corrected() {
    let corpus = adopter(
        "web-address-decisive",
        Some(RETIRE),
        &[
            "See https://example.org/behaviour for more.",
            "See <https://example.org/behaviour> for more.",
            "See https://example.org/don't for more.",
            "See <https://example.org/don't> for more.",
            "See https://example.org/whitelist for more.",
            "See <https://example.org/whitelist> for more.",
            "The behaviour is stable.",
        ],
    );
    let found = styled(&corpus, DECISION);
    assert_eq!(found.len(), 1, "{found:#?}");
    assert_eq!(found[0].1, CONTROLLED);
    assert!(found[0].2.contains("writes `behaviour`"), "{found:#?}");
    let strict = corpus.run(&["check", "--strict"]);
    assert_eq!(strict.code, Some(1), "{}", strict.flat());

    let before = corpus.read(DECISION);
    let ran = corpus.run(&["check", "--fix"]);
    assert_eq!(ran.code, Some(0), "{}", ran.flat());
    assert_eq!(
        corpus.read(DECISION),
        before.replace("The behaviour is stable.", "The behavior is stable.")
    );
    let strict = corpus.run(&["check", "--strict"]);
    assert_eq!(strict.code, Some(0), "{}", strict.flat());
}

/// **The decisive case of #2891.** A path in prose keeps its bytes, a pair of
/// words with a slash is still prose, and a retired term that is itself a path
/// or an address is found. It is replaced where it stands alone, and a longer
/// path or address that holds it is left for the author.
#[test]
fn a_path_keeps_its_bytes_and_a_retired_path_is_still_replaced() {
    const ENTRIES: &str = "add_to:\n  regimes.language.default.retired_terms:\n    \
        - {term: whitelist, replacement: allowlist, reason: a test retires it}\n    \
        - {term: docs/old.md, replacement: docs/new.md, reason: a test retires it}\n    \
        - {term: www.old.example, replacement: www.new.example, reason: a test retires it}\n";
    let (c, r) = (CONTROLLED, RETIRED);
    assert_rows_with(
        "path-decisive",
        ENTRIES,
        &[
            silent("See docs/behaviour.md here."),
            silent("See behaviour.md."),
            silent("Look in src/behaviour/ here."),
            silent("See C:\\docs\\behaviour.md here."),
            silent("See docs/whitelist.md here."),
            (
                "The behaviour and/or shade is stable.",
                c,
                "behaviour",
                "The behavior and/or shade is stable.",
            ),
            (
                "One reads and/or behaviour here.",
                c,
                "behaviour",
                "One reads and/or behavior here.",
            ),
            (
                "See docs/behaviour.md for the behaviour.",
                c,
                "behaviour",
                "See docs/behaviour.md for the behavior.",
            ),
            (
                "See docs/old.md here.",
                r,
                "docs/old.md",
                "See docs/new.md here.",
            ),
            (
                "Go to www.old.example now.",
                r,
                "www.old.example",
                "Go to www.new.example now.",
            ),
            by_hand("See a/docs/old.md here.", "docs/old.md"),
            by_hand("Go to https://www.old.example/page now.", "www.old.example"),
        ],
    );
}

/// **The decisive case of #2899.** The patch goes to the word that the finding
/// names. Each rule passes over some longer word that holds the same letters, and
/// markup inside that word does not make it two.
#[test]
fn the_patch_goes_to_the_word_that_was_reported() {
    const ENTRIES: &str = "add_to:\n  regimes.language.default.retired_terms:\n    \
        - {term: widget, replacement: gadget, reason: a test retires it}\n    \
        - {term: docs/old, replacement: docs/new, reason: a test retires it}\n    \
        - {term: zed, replacement: zee, not_after: [the], reason: a test retires it}\n";
    let row = |rule: &'static str, word: &'static str| {
        move |before: &'static str, after: &'static str| (before, rule, word, after)
    };
    let widget = row(RETIRED, "widget");
    let zed = row(RETIRED, "zed");
    let dont = row(CONTROLLED, "don't");
    let behaviour = row(CONTROLLED, "behaviour");
    assert_rows_with(
        "reported-word",
        ENTRIES,
        &[
            row(RETIRED, "docs/old")(
                "See docs/old-page and docs/old here.",
                "See docs/old-page and docs/new here.",
            ),
            // The check of a term that is a path reads the letters of an address.
            row(RETIRED, "docs/old")(
                "See <https://e.org/x>docs/old and docs/old here.",
                "See <https://e.org/x>docs/old and docs/new here.",
            ),
            widget(
                "A widget-maker sells a widget here.",
                "A widget-maker sells a gadget here.",
            ),
            widget(
                "A sub-widget holds a widget here.",
                "A sub-widget holds a gadget here.",
            ),
            dont(
                "Do the don't-care bits, and don't stop.",
                "Do the don't-care bits, and do not stop.",
            ),
            dont(
                "Do the don't/care bits, and don't stop.",
                "Do the don't/care bits, and do not stop.",
            ),
            dont(
                "Do the don't_care bits, and don't stop.",
                "Do the don't_care bits, and do not stop.",
            ),
            dont(
                "Do the don't\u{2014}care bits, and don't stop.",
                "Do the don't\u{2014}care bits, and do not stop.",
            ),
            behaviour(
                "The behaviour-led one is here.",
                "The behavior-led one is here.",
            ),
            zed("A zed-x is a zed here.", "A zed-x is a zee here."),
            zed("The the-zed is a zed here.", "The the-zed is a zee here."),
            widget(
                "A **widget**-maker sells a widget here.",
                "A **widget**-maker sells a gadget here.",
            ),
            widget(
                "A sub-**widget** sells a widget here.",
                "A sub-**widget** sells a gadget here.",
            ),
            widget(
                "A **widget**s sells a widget here.",
                "A **widget**s sells a gadget here.",
            ),
            widget(
                "A [widget](https://e.org/x)-maker sells a widget here.",
                "A [widget](https://e.org/x)-maker sells a gadget here.",
            ),
            dont(
                "Do the **don't**-care bits, and don't stop.",
                "Do the **don't**-care bits, and do not stop.",
            ),
            behaviour(
                "A **behaviour**ally sound behaviour is here.",
                "A **behaviour**ally sound behavior is here.",
            ),
            behaviour(
                "A **behaviour**\u{e9} behaviour is here.",
                "A **behaviour**\u{e9} behavior is here.",
            ),
            // Right before the change too.
            dont("Do the don't... bits.", "Do the do not... bits."),
            dont(
                "He says 'don't' and we don't stop.",
                "He says 'don't' and we do not stop.",
            ),
            widget(
                "A <https://e.org/x>widget is here.",
                "A <https://e.org/x>gadget is here.",
            ),
        ],
    );
}

/// The entries of the two tests of #2913.
const APOSTROPHE: &str = "add_to:\n  regimes.language.default.retired_terms:\n    \
    - {term: can, replacement: may, reason: a test retires it}\n    \
    - {term: let, replacement: allow, reason: a test retires it}\n    \
    - {term: widget, replacement: gadget, reason: a test retires it}\n    \
    - {term: docs/old.md, replacement: docs/new.md, reason: a test retires it}\n    \
    - {term: how, replacement: by what means, reason: a test retires it}\n    \
    - {term: know-how, replacement: expertise, reason: a test retires it}\n    \
    - {term: where, replacement: wherein, reason: a test retires it}\n    \
    - {term: libfoo.so, replacement: libbar.so, reason: a test retires it}\n    \
    - {term: docs/how, replacement: docs/guide, reason: a test retires it}\n    \
    - {term: acme_now, replacement: acme_live, reason: a test retires it}\n    \
    - {term: then, replacement: later, reason: a test retires it}\n    \
    - {term: say so, replacement: tell it, reason: a test retires it}\n    \
    - {term: zed, replacement: zee, not_after: [the], reason: a test retires it}\n";

/// **The decisive case of #2913.** A possessive is the word and its ending, so
/// `--fix` corrects the word. A retired term inside a contraction is not that
/// term. A named replacement that `--fix` cannot write is left by hand.
#[test]
fn a_word_beside_an_apostrophe_is_corrected_or_left_by_hand() {
    let (c, r) = (CONTROLLED, RETIRED);
    let row = |before, rule, word, after| (before, rule, word, after);
    assert_rows_with(
        "apostrophe",
        APOSTROPHE,
        &[
            row(
                "The behaviour's end is here.",
                c,
                "behaviour",
                "The behavior's end is here.",
            ),
            row(
                "The behaviour\u{2019}s end is here.",
                c,
                "behaviour",
                "The behavior\u{2019}s end is here.",
            ),
            row(
                "The behaviours' names are here.",
                c,
                "behaviours",
                "The behaviors' names are here.",
            ),
            row(
                "The 'behaviour' is here.",
                c,
                "behaviour",
                "The 'behavior' is here.",
            ),
            row(
                "The **behaviour**'s end is here.",
                c,
                "behaviour",
                "The **behavior**'s end is here.",
            ),
            row(
                "The widget's end is here.",
                r,
                "widget",
                "The gadget's end is here.",
            ),
            row("We can't go.", c, "can't", "We cannot go."),
            row("We can\u{2019}t go.", c, "can\u{2019}t", "We cannot go."),
            row("The can is here.", r, "can", "The may is here."),
            // A word with no possessive, which the contraction check passes over.
            silent("Where\u{2019}s the page?"),
            silent("Ask how's it going."),
            row("Ask where it is.", r, "where", "Ask wherein it is."),
            // A compound that ends in one of those words has a possessive.
            row(
                "The know-how's owner is here.",
                r,
                "know-how",
                "The expertise's owner is here.",
            ),
            row(
                "The know-how\u{2019}s owner is here.",
                r,
                "know-how",
                "The expertise\u{2019}s owner is here.",
            ),
            // A file name, a path and a name of two parts have one too.
            // The ending is in the address, as in `docs/a.md's`, so no patch.
            by_hand("The libfoo.so's symbols moved.", "libfoo.so"),
            by_hand("The libfoo.so\u{2019}s symbols moved.", "libfoo.so"),
            row(
                "Read docs/how's first page.",
                r,
                "docs/how",
                "Read docs/guide's first page.",
            ),
            row(
                "Read docs/how\u{2019}s first page.",
                r,
                "docs/how",
                "Read docs/guide\u{2019}s first page.",
            ),
            row(
                "The acme_now's owner left.",
                r,
                "acme_now",
                "The acme_live's owner left.",
            ),
            row(
                "The acme_now\u{2019}s owner left.",
                r,
                "acme_now",
                "The acme_live\u{2019}s owner left.",
            ),
            row(
                "The acme_then's owner left.",
                r,
                "then",
                "The acme_later's owner left.",
            ),
            row(
                "The acme_then\u{2019}s owner left.",
                r,
                "then",
                "The acme_later\u{2019}s owner left.",
            ),
            // The last word of a term decides, and `so` has none.
            silent("They say so's the page."),
            silent("They say so\u{2019}s the page."),
            row("They say so here.", r, "say so", "They tell it here."),
            // A digit before the apostrophe joins the word too.
            silent("The 2'widget end."),
            by_hand(
                "The word \u{130}x stands by docs/old.md here.",
                "docs/old.md",
            ),
        ],
    );
}

/// Each error that names a replacement and has no patch says so, whatever the
/// cause is (#2913). The list is of examples, and no document promises it.
#[test]
fn a_named_replacement_that_the_run_cannot_write_is_left_by_hand() {
    let sources = [
        "A beha**viour** is here.",
        "A behavi&#111;ur is here.",
        "The the zed and a zed.",
        "It was catalogue'd here.",
        "We do**n't** go.",
    ];
    let corpus = corpus("no-patch", APOSTROPHE, &sources);
    let ran = corpus.run(&["check"]);
    let flat = ran.flat();
    for (named, count) in [
        ("write `behavior`", 2),
        ("write `zee`", 1),
        ("write `catalog`", 1),
        ("write `do not`", 1),
    ] {
        let by_hand = format!("{named}, by hand: `--fix` makes no change here");
        assert_eq!(flat.matches(named).count(), count, "{named}: {flat}");
        assert_eq!(flat.matches(&by_hand).count(), count, "{named}: {flat}");
    }
    // No replacement is named here, so the remediation asks for a rewrite.
    assert!(flat.contains("write `catalogue'd` out in full"), "{flat}");
    assert_eq!(flat.matches(BY_HAND).count(), sources.len(), "{flat}");
    let before = corpus.read(SPECIFICATION);
    let ran = corpus.run(&["check", "--fix"]);
    assert_eq!(ran.code, Some(0), "{}", ran.flat());
    assert_eq!(corpus.read(SPECIFICATION), before);
}

/// The text of `[widget's]` is also the label that names the definition, so a
/// change there breaks the link, and the writer refuses the whole file. The word
/// is left by hand, and the rest of the file is corrected (#2913).
#[test]
fn a_word_that_is_the_label_of_a_link_is_left_by_hand() {
    assert_rows_with(
        "label",
        APOSTROPHE,
        &[
            by_hand("Read the [widget's] page.", "widget"),
            by_hand("Read the [widget's][] page.", "widget"),
            by_hand("See ![widget's] here.", "widget"),
            (
                "Read the [widget's][widget's] page.",
                RETIRED,
                "widget",
                "Read the [gadget's][widget's] page.",
            ),
            (
                "Of a widget is [the `x` page].",
                RETIRED,
                "widget",
                "Of a gadget is [the `x` page].",
            ),
            silent("[widget's]: https://e.org/x"),
            silent("[the `x` page]: https://e.org/y"),
        ],
    );
}

/// Two corrections can cover the same bytes, because a retired term can hold a
/// British word or another term. The longer one is written, and a retired term
/// comes before a spelling of the same length. The rest of the file is
/// corrected in the same run (#2913).
#[test]
fn two_corrections_of_one_text_do_not_stop_the_run() {
    const ENTRIES: &str = "add_to:\n  regimes.language.default.retired_terms:\n    \
        - {term: behaviour pattern, replacement: habit, reason: a test retires it}\n    \
        - {term: licence, replacement: permit, reason: a test retires it}\n    \
        - {term: list, replacement: roll, reason: a test retires it}\n    \
        - {term: white list, replacement: allowlist, reason: a test retires it}\n    \
        - {term: red blue, replacement: purple, reason: a test retires it}\n    \
        - {term: blue green, replacement: teal, reason: a test retires it}\n";
    let rows = [
        ("The behaviour pattern's end.", "The habit's end."),
        ("The behaviour pattern end.", "The habit end."),
        ("The licence's end.", "The permit's end."),
        ("The white list's end.", "The allowlist's end."),
        ("The red blue green's end.", "The red teal's end."),
        // Two corrections of one sentence with no byte in common both land.
        ("The red blue licence.", "The purple permit."),
        ("The catalogue's end.", "The catalog's end."),
    ];
    let sources = rows.map(|(before, _)| before);
    let corpus = corpus("two-corrections", ENTRIES, &sources);
    let mut expected = corpus.read(SPECIFICATION);
    for (before, after) in rows {
        expected = expected.replacen(before, after, 1);
    }
    for _ in 0..2 {
        let ran = corpus.run(&["check", "--fix"]);
        assert_eq!(ran.code, Some(0), "{}", ran.flat());
        assert_eq!(corpus.read(SPECIFICATION), expected);
    }
    assert!(styled(&corpus, SPECIFICATION).is_empty());
}

/// The `summary` facet has the same reading of an apostrophe, and each finding
/// there is left by hand (#2913).
#[test]
fn a_contraction_in_a_summary_holds_no_retired_term() {
    let corpus = corpus("summary-apostrophe", APOSTROPHE, &[]);
    let page = corpus.read(SPECIFICATION);
    for (summary, rule, remediation) in [
        ("We can't go.", CONTROLLED, "write `cannot`"),
        ("It's here.", CONTROLLED, "write `It's` out in full"),
        ("The behaviour's end.", CONTROLLED, "write `behavior`"),
        ("The widget's end.", RETIRED, "write `gadget`"),
    ] {
        corpus.write(
            SPECIFICATION,
            &page.replace(
                "The run reads each page one time.\nlast",
                &format!("{summary}\nlast"),
            ),
        );
        let found = styled(&corpus, SPECIFICATION);
        assert_eq!(found.len(), 1, "{summary}: {found:#?}");
        assert_eq!(found[0].1, rule, "{summary}");
        let ran = corpus.run(&["check"]);
        let by_hand = format!("{remediation}, by hand: no patch of this engine edits front matter");
        assert!(ran.flat().contains(&by_hand), "{summary}: {}", ran.flat());
    }
}

/// The word can be in any part of an address, and the parser cuts an address
/// into several runs at a `_`, a `&`, an entity and a mark of emphasis.
#[test]
fn no_part_of_an_address_is_read() {
    assert_silent(
        "parts",
        &[
            "See https://behaviour.example.org/a for more.",
            "See https://example.org/organise/behaviour/a for more.",
            "See https://example.org/?q=behaviour for more.",
            "See https://example.org/a#behaviour for more.",
            "See https://example.org/my_behaviour_page for more.",
            "See https://example.org/_behaviour_ for more.",
            "See https://example.org/?a=1&behaviour=2 for more.",
            "See https://example.org/?a=1&amp;behaviour=2 for more.",
            "See https://example.org/a\\_behaviour for more.",
            "See **https://example.org/behaviour** for more.",
            "See https://example.org/a_(behaviour) for more.",
            "See HTTPS://example.org/behaviour for more.",
            "See git+https://example.org/behaviour for more.",
            "See www.example.org/behaviour for more.",
            "Write to behaviour@example.org for more.",
            "Write to <behaviour@example.org> for more.",
            "See https://example.org/my_whitelist_page for more.",
            "See https://example.org/my_page_we_don't for more.",
        ],
    );
}

/// The words before, after and against an address are still checked, and the
/// patch goes to the prose where the address holds the same word.
#[test]
fn the_prose_around_an_address_is_still_checked() {
    let c = CONTROLLED;
    let r = RETIRED;
    let b = "behaviour";
    assert_rows(
        "prose",
        &[
            (
                "See (https://example.org/a), behaviour.",
                c,
                b,
                "See (https://example.org/a), behavior.",
            ),
            (
                "See https://example.org/behaviour for the behaviour here.",
                c,
                b,
                "See https://example.org/behaviour for the behavior here.",
            ),
            (
                "The behaviour is at https://example.org/behaviour now.",
                c,
                b,
                "The behavior is at https://example.org/behaviour now.",
            ),
            (
                "See https://example.org/whitelist for the whitelist here.",
                r,
                "whitelist",
                "See https://example.org/whitelist for the allowlist here.",
            ),
            (
                "See https://example.org/don't if you don't know.",
                c,
                "don't",
                "See https://example.org/don't if you do not know.",
            ),
            (
                "See (https://example.org/behaviour)behaviour here.",
                c,
                b,
                "See (https://example.org/behaviour)behavior here.",
            ),
            (
                "See <https://example.org/behaviour>behaviour here.",
                c,
                b,
                "See <https://example.org/behaviour>behavior here.",
            ),
            (
                "See https://example.org/behaviour. Behaviour is next.",
                c,
                "Behaviour",
                "See https://example.org/behaviour. Behavior is next.",
            ),
            (
                "See **https://example.org/behaviour**, behaviour.",
                c,
                b,
                "See **https://example.org/behaviour**, behavior.",
            ),
            (
                "See https://example.org/a\u{2014}behaviour here.",
                c,
                b,
                "See https://example.org/a\u{2014}behavior here.",
            ),
            (
                "See https://example.org/behaviour (we don't) here.",
                c,
                "don't",
                "See https://example.org/behaviour (we do not) here.",
            ),
            (
                "Behaviour of WWW.example.org/behaviour is next.",
                c,
                "Behaviour",
                "Behavior of WWW.example.org/behaviour is next.",
            ),
            // The forms that are no address: a scheme with no `://`, and names
            // with a separator that have no mark of a path.
            ("See docs/behaviour here.", c, b, "See docs/behavior here."),
            (
                "See doi:10.1000/behaviour here.",
                c,
                b,
                "See doi:10.1000/behavior here.",
            ),
        ],
    );
}

/// The word can be in any part of a path, and the parser cuts a path as it cuts
/// an address.
#[test]
fn no_part_of_a_path_is_read() {
    assert_silent(
        "path-parts",
        &[
            "See ./behaviour for more.",
            "See ../behaviour/a for more.",
            "See ~/behaviour for more.",
            "See .config/behaviour for more.",
            "See /etc/behaviour for more.",
            "See docs\\\\behaviour.md for more.",
            "See docs/a.md#behaviour for more.",
            "See docs/my_behaviour_page.md for more.",
            "See **docs/behaviour.md** for more.",
            "See \"docs/behaviour.md\" and 'docs/behaviour.md' for more.",
            "See [docs/behaviour.md](https://example.org/x) for more.",
            "See docs/we_don't.md for more.",
            "- docs/whitelist.md",
        ],
    );
}

/// A term with a period or a separator in it is still found in plain text, and
/// inside an address or a path where it names one.
#[test]
fn a_term_with_the_shape_of_an_address_or_a_path_is_still_found() {
    let entry = |term: &str, replacement: &str| {
        format!("    - {{term: {term}, replacement: {replacement}, reason: a test retires it}}\n")
    };
    let overlay = format!(
        "add_to:\n  regimes.language.default.retired_terms:\n{}{}{}{}{}",
        entry("e.g.", "for example"),
        entry("old.example", "new.example"),
        entry("Node.js", "Deno"),
        entry("docs/old", "docs/new"),
        entry("a/b.md", "a/c.md"),
    );
    let r = RETIRED;
    assert_rows_with(
        "terms",
        &overlay,
        &[
            (
                "Use a tool, e.g. this one.",
                r,
                "e.g.",
                "Use a tool, for example this one.",
            ),
            (
                "Go to old.example now.",
                r,
                "old.example",
                "Go to new.example now.",
            ),
            by_hand("Go to https://old.example/page now.", "old.example"),
            by_hand("Write to x@old.example now.", "old.example"),
            (
                "It runs on Node.js now.",
                r,
                "node.js",
                "It runs on Deno now.",
            ),
            ("See docs/old here.", r, "docs/old", "See docs/new here."),
            by_hand("See docs/old/page.md here.", "docs/old"),
            ("See (a/b.md) here.", r, "a/b.md", "See (a/c.md) here."),
            (
                "See it (a/b.md here).",
                r,
                "a/b.md",
                "See it (a/c.md here).",
            ),
            (
                "See **a/b.md**, then stop.",
                r,
                "a/b.md",
                "See **a/c.md**, then stop.",
            ),
            (
                "See [a/b.md](x.md) here.",
                r,
                "a/b.md",
                "See [a/c.md](x.md) here.",
            ),
            by_hand("See a/b.md#part here.", "a/b.md"),
            by_hand("See docs/old-page and docs/old/x.md.", "docs/old"),
        ],
    );
}

/// Where one sentence holds a part of a longer path and then the whole one, the
/// patch goes to the whole one. The next run reports the part that is left, and
/// has no patch for it.
#[test]
fn the_patch_goes_to_the_whole_path_and_not_to_a_part_of_a_longer_one() {
    let corpus = corpus(
        "path-second",
        "add_to:\n  regimes.language.default.retired_terms:\n    \
        - {term: docs/old.md, replacement: docs/new.md, reason: a test retires it}\n",
        &["See a/docs/old.md or docs/old.md."],
    );
    assert_eq!(styled(&corpus, SPECIFICATION).len(), 1);
    assert!(!corpus.run(&["check"]).flat().contains(BY_HAND));
    let before = corpus.read(SPECIFICATION);
    let after = before.replace("or docs/old.md.", "or docs/new.md.");
    assert_ne!(before, after);
    for _ in 0..2 {
        let ran = corpus.run(&["check", "--fix"]);
        assert_eq!(ran.code, Some(0), "{}", ran.flat());
        assert_eq!(corpus.read(SPECIFICATION), after);
        assert!(corpus.run(&["check"]).flat().contains(BY_HAND));
    }
}

/// A term of two words can end inside an address and start before it. That
/// occurrence is no finding, and the patch goes to the next one.
#[test]
fn a_term_that_runs_into_an_address_is_passed_over() {
    assert_rows(
        "overlap",
        &[(
            "Send a white list@e.org or a white list now.",
            RETIRED,
            "white list",
            "Send a white list@e.org or a allowlist now.",
        )],
    );
}

/// The four forms that Markdown itself separates from prose read as before.
#[test]
fn a_link_target_and_a_code_span_stay_silent_and_link_text_is_prose() {
    assert_rows(
        "markdown",
        &[
            (
                "See [a page](https://example.org/behaviour) here.",
                "",
                "",
                "See [a page](https://example.org/behaviour) here.",
            ),
            (
                "See `https://example.org/behaviour` here.",
                "",
                "",
                "See `https://example.org/behaviour` here.",
            ),
            ("See [the page][b] here.", "", "", "See [the page][b] here."),
            (
                "[b]: https://example.org/behaviour",
                "",
                "",
                "[b]: https://example.org/behaviour",
            ),
            (
                "See [behaviour](https://example.org/behaviour) here.",
                CONTROLLED,
                "behaviour",
                "See [behavior](https://example.org/behaviour) here.",
            ),
            (
                "See [whitelist](https://example.org/whitelist) here.",
                RETIRED,
                "whitelist",
                "See [allowlist](https://example.org/whitelist) here.",
            ),
        ],
    );
}

/// The `summary` facet is read through the same splitter. No patch of this
/// engine edits front matter, so `--fix` moves nothing there.
#[test]
fn an_address_in_a_summary_is_not_read_and_the_word_beside_it_is() {
    let corpus = corpus("summary", RETIRE, &[]);
    let page = corpus.read(SPECIFICATION);
    let with = |summary: &str| {
        corpus.write(
            SPECIFICATION,
            &page.replace("The run reads each page one time.\nlast", summary),
        );
        styled(&corpus, SPECIFICATION)
    };
    for address in [
        "https://example.org/behaviour",
        "<https://example.org/behaviour>",
        "https://example.org/don't",
        "<https://example.org/don't>",
        "https://example.org/whitelist",
        "<https://example.org/whitelist>",
        "docs/behaviour.md",
        "src/don't/",
        "./whitelist",
    ] {
        let found = with(&format!("See {address} for more.\nlast"));
        assert!(found.is_empty(), "{address}: {found:#?}");
    }
    for (word, rule) in [
        ("behaviour", CONTROLLED),
        ("don't", CONTROLLED),
        ("whitelist", RETIRED),
    ] {
        let found = with(&format!(
            "See https://example.org/{word} for the {word}.\nlast"
        ));
        assert_eq!(found.len(), 1, "{word}: {found:#?}");
        assert_eq!(found[0].1, rule);
        assert!(found[0].2.contains(&format!("`{word}`")), "{found:#?}");
    }
}
