// SPDX-License-Identifier: Apache-2.0
//! The text report of `headwater check` counts, for each lexical pattern set,
//! how many of its entries produced a finding (HW-OBL-0168).
//!
//! Two rules read a curated pattern set: `voice.forbidden_construction` reads
//! one set per category, and `language.retired_term.used` reads one list of
//! terms per regime. A zero from either rule says nothing by itself: it is a
//! clean corpus, or a set whose entries match nothing that authors write. The
//! report separates the two by printing, for each set, the entries that
//! produced a finding against the entries the set declares, and by naming a
//! set where no entry did. `docs/interfaces/headwater-check.md` states the
//! contract, and these cases hold it.
//!
//! The fixture root copies this repository's overlay, so its decision kind
//! binds the package's `declarative` voice regime (`future_intent`,
//! `change_narration`, `phased_rollout`) and the `ste_house` language regime.
//! The case replaces the house list of retired terms with two terms, so the
//! declared count of that list is a fact of this file and not of the overlay.
//! The root also copies the doctrine pages, whose prose writes patterns of its
//! own, so each case reads the `future_intent` count of the root before it
//! adds its sentence and holds the count after it to one more.

use crate::common;
use common::Root;

/// The fixture decision, which the root copies from
/// `engine/crates/cli/fixtures/change/docs`.
const DECISION: &str = "docs/decisions/0001-the-warrant-a-person-set.md";

/// The sentence the case appends to the decision. It writes one
/// `future_intent` pattern, `at a later date`, and no other forbidden pattern
/// and no retired term. The copied doctrine pages do not write that pattern,
/// which the count before the sentence shows.
const FUTURE: &str = "The record names its reader at a later date.";

/// The two terms the case retires. No copied page writes either.
const TERMS: &str = "    retired_terms:\n      - term: lighthouse\n        reason: a test retires it\n      - term: windmill\n        reason: a test retires it\n";

/// Replace the house list of retired terms with [`TERMS`] and resolve the lock
/// again.
fn retire_two(root: &Root) {
    let overlay = root.at.join(".headwater/overlay.yml");
    let text = std::fs::read_to_string(&overlay).expect("the overlay reads");
    let from = text
        .find("    retired_terms:\n")
        .expect("the overlay lists retired terms");
    let to = text[from..]
        .find("    # The front-door prose")
        .map(|at| from + at)
        .expect("the house list ends before the outside-root comment");
    let rewritten = format!("{}{TERMS}{}", &text[..from], &text[to..]);
    std::fs::write(&overlay, rewritten).expect("the overlay writes");
    let resolved = root.run(&["taxonomy", "resolve"]);
    assert_eq!(
        resolved.code,
        Some(0),
        "the lock resolves again: {resolved:?}"
    );
}

/// Write [`FUTURE`] into the decision, followed by `directive` when one is
/// given.
fn write_future(root: &Root, directive: Option<&str>) {
    let decision = root.at.join(DECISION);
    let mut text = std::fs::read_to_string(&decision).expect("the decision reads");
    text.push('\n');
    text.push_str(FUTURE);
    if let Some(directive) = directive {
        text.push(' ');
        text.push_str(directive);
    }
    text.push('\n');
    std::fs::write(&decision, text).expect("the decision writes");
}

/// The report with every run of white space read as one space. The text
/// report is laid out at the width of the run, so one line of the projection
/// can wrap onto two.
fn flat(report: &str) -> String {
    report.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The count the report prints for one set: the entries that produced a
/// finding and the entries the set declares. `name` is the rule and the set,
/// as in `voice.forbidden_construction future_intent`.
fn count(report: &str, name: &str) -> (usize, usize) {
    let flat = flat(report);
    let prefix = format!("pattern set {name}: ");
    let at = flat
        .find(&prefix)
        .unwrap_or_else(|| panic!("the report prints the set `{name}`:\n{report}"));
    let mut words = flat[at + prefix.len()..].split(' ');
    let matched = words.next().and_then(|word| word.parse().ok());
    let of = words.next();
    let declared = words.next().and_then(|word| word.parse().ok());
    match (matched, of, declared) {
        (Some(matched), Some("of"), Some(declared)) => (matched, declared),
        _ => panic!("the set `{name}` prints `<n> of <m>`:\n{report}"),
    }
}

/// The warning a set where no entry produced a finding carries.
const ZERO: &str = "produced a finding, so a zero here does not show a clean corpus";

/// Each set prints its count, and a set where no entry produced a finding is
/// named as a zero that shows no clean corpus.
#[test]
fn each_pattern_set_prints_the_entries_that_produced_a_finding() {
    let root = Root::new("saturation-counts");
    retire_two(&root);
    let before = root.run(&["check"]);
    let (base, declared) = count(&before.out, "voice.forbidden_construction future_intent");
    assert_eq!(declared, 14, "future_intent declares 14 patterns");

    write_future(&root, None);
    let report = root.run(&["check"]);
    assert!(
        flat(&report.out).contains("writes `at a later date`"),
        "the fixture sentence produces its finding:\n{}",
        report.out
    );
    assert_eq!(
        count(&report.out, "voice.forbidden_construction future_intent"),
        (base + 1, 14),
        "the sentence adds one pattern to future_intent:\n{}",
        report.out
    );
    assert_eq!(
        count(&report.out, "voice.forbidden_construction phased_rollout"),
        (0, 13)
    );
    assert_eq!(
        count(&report.out, "language.retired_term.used ste_house"),
        (0, 2)
    );
    for name in [
        "voice.forbidden_construction phased_rollout: 0 of 13 patterns",
        "language.retired_term.used ste_house: 0 of 2 terms",
    ] {
        assert!(
            flat(&report.out).contains(&format!("pattern set {name} {ZERO}")),
            "the report names `{name}` as a zero that shows no clean corpus:\n{}",
            report.out
        );
    }
}

/// A category that reads a shape of a sentence declares no entries, so the
/// contract gives it no line: `0 of 0 patterns` would name an empty set as a
/// zero that shows no clean corpus, and a count of the words each finding
/// quotes would pass the entries declared. Its finding is in the report, and
/// the lines of the other categories do not move (#2632).
#[test]
fn a_category_that_reads_a_shape_gets_no_pattern_set_line() {
    let root = Root::new("saturation-shape");
    retire_two(&root);
    let before = root.run(&["check"]);
    let sets = |report: &str| {
        ["future_intent", "change_narration", "phased_rollout"]
            .map(|name| count(report, &format!("voice.forbidden_construction {name}")))
    };

    let decision = root.at.join(DECISION);
    let mut text = std::fs::read_to_string(&decision).expect("the decision reads");
    text.push_str("\nThe file is read by the engine.\n");
    std::fs::write(&decision, text).expect("the decision writes");
    let report = root.run(&["check"]);
    assert!(
        flat(&report.out).contains("forbids agent_passive, and this sentence writes `is read by`"),
        "the fixture sentence produces its finding:\n{}",
        report.out
    );
    assert!(
        !flat(&report.out).contains("pattern set voice.forbidden_construction agent_passive"),
        "a category that reads a shape has no pattern set line:\n{}",
        report.out
    );
    assert_eq!(
        sets(&report.out),
        sets(&before.out),
        "the finding of a shape moves no count of a curated set:\n{}",
        report.out
    );
}

/// A finding a directive suppresses still shows that its pattern is live, so
/// the count reads the findings before the filters remove it.
#[test]
fn a_suppressed_finding_still_counts_its_pattern() {
    let root = Root::new("saturation-suppressed");
    retire_two(&root);
    let before = root.run(&["check"]);
    let (base, _) = count(&before.out, "voice.forbidden_construction future_intent");

    write_future(
        &root,
        Some(
            "<!-- headwater allow=voice.forbidden_construction scope=block until=2099-12-31 reason=accepted_deviation note=the case suppresses its own finding -->",
        ),
    );
    let report = root.run(&["check"]);
    assert!(
        flat(&report.out).contains("0 migration-pending, 1 suppressed"),
        "the directive suppresses the fixture finding:\n{}",
        report.out
    );
    assert_eq!(
        count(&report.out, "voice.forbidden_construction future_intent"),
        (base + 1, 14),
        "the suppressed finding still counts its pattern:\n{}",
        report.out
    );
}

/// Two sentences on one source line, each of which writes the
/// `change_narration` pattern `no longer`, with a directive written after the
/// first. A block is a range of lines, so `scope=block` reaches both sentences,
/// and `scope=sentence` reaches the one before the comment alone (#2107).
fn no_longer(scope: &str) -> String {
    format!(
        "An item that no longer holds must be withdrawn. <!-- headwater allow=voice.forbidden_construction scope={scope} until=2099-12-31 reason=false_positive note=states a rule, narrates nothing --> The record no longer names its reader."
    )
}

/// Append `paragraph` to the decision and return the line it sits on and the
/// column its comment opens at.
fn write_paragraph(root: &Root, paragraph: &str) -> (usize, usize) {
    let decision = root.at.join(DECISION);
    let mut text = std::fs::read_to_string(&decision).expect("the decision reads");
    text.push('\n');
    text.push_str(paragraph);
    text.push('\n');
    std::fs::write(&decision, &text).expect("the decision writes");
    let line = text
        .lines()
        .position(|line| line == paragraph)
        .expect("the paragraph is one line")
        + 1;
    let column = paragraph.find("<!--").expect("a comment") + 1;
    (line, column)
}

fn member(value: &headwater_yaml::Value, key: &str) -> Option<headwater_yaml::Value> {
    value
        .as_map()
        .and_then(|map| map.get(key))
        .map(|spanned| spanned.value.clone())
}

fn scalar(value: Option<headwater_yaml::Value>) -> String {
    value
        .as_ref()
        .and_then(headwater_yaml::Value::as_scalar)
        .map(headwater_yaml::core_schema::as_str)
        .expect("a scalar")
        .to_string()
}

/// The line and the column of every `voice.forbidden_construction` finding
/// that the JSON report places on the decision and that no escape removed.
fn voice_on_decision(root: &Root) -> Vec<(usize, usize)> {
    let ran = root.run(&["check", "--format", "json"]);
    let report = headwater_yaml::load(&ran.out).expect("the report parses");
    member(&report.value, "findings")
        .expect("a findings member")
        .as_seq()
        .expect("findings is a list")
        .iter()
        .map(|finding| &finding.value)
        .filter(|finding| {
            scalar(member(finding, "rule")) == "voice.forbidden_construction"
                && scalar(member(finding, "path")) == DECISION
                && scalar(member(finding, "escape")) == "none"
        })
        .map(|finding| {
            (
                scalar(member(finding, "line")).parse().expect("a line"),
                scalar(member(finding, "column")).parse().expect("a column"),
            )
        })
        .collect()
}

/// `scope=sentence` hides the sentence before its comment and leaves the
/// sentence after it reported, where `scope=block` on the same line hides
/// both. `docs/interfaces/headwater-check.md` states the reach, and HW-DR-0143
/// records why the comment's place picks the sentence.
#[test]
fn a_sentence_scoped_directive_hides_its_sentence_and_not_the_next() {
    let root = Root::new("saturation-sentence-scope");
    let before = voice_on_decision(&root);

    let (line, column) = write_paragraph(&root, &no_longer("sentence"));
    let after = voice_on_decision(&root);
    let added: Vec<_> = after.iter().filter(|at| !before.contains(at)).collect();
    assert_eq!(
        added,
        vec![&(line, column)],
        "the second sentence alone is reported, at the column where it starts, which is the comment's"
    );
    let report = root.run(&["check"]);
    let flat = flat(&report.out);
    assert!(
        flat.contains("0 migration-pending, 1 suppressed"),
        "the directive hides one finding:\n{}",
        report.out
    );
    assert!(
        flat.contains("1 findings hidden by 1 of 1 directives read"),
        "the suppressions block counts the sentence directive with the others:\n{}",
        report.out
    );
}

/// The discriminating half of the case above: the same paragraph with
/// `scope=block` hides both sentences, because both sit on the one line.
#[test]
fn a_block_scoped_directive_on_the_same_line_hides_both_sentences() {
    let root = Root::new("saturation-block-scope");
    let before = voice_on_decision(&root);

    write_paragraph(&root, &no_longer("block"));
    let report = root.run(&["check"]);
    let flat = flat(&report.out);
    assert_eq!(
        voice_on_decision(&root),
        before,
        "no finding is added:\n{}",
        report.out
    );
    assert!(
        flat.contains("0 migration-pending, 2 suppressed"),
        "the directive hides both findings:\n{}",
        report.out
    );
    assert!(
        flat.contains("2 findings hidden by 1 of 1 directives read"),
        "{}",
        report.out
    );
}

/// A set is a set that a binding reads: a category no bound regime forbids
/// gets no line, and a regime that only paths outside the corpus root bind
/// gets one.
///
/// The case narrows the package's `declarative` regime to two categories, and
/// the `requirement_prospective` regime of a copied bundle to one, with an
/// overlay `override`. So no bound regime forbids `change_narration`. It adds a language regime that retires one term and
/// binds `NOTICE.md` alone, through `outside_root`, and no kind.
#[test]
fn a_set_is_counted_only_where_a_binding_reads_it() {
    let root = Root::new("saturation-bindings");
    let overlay = root.at.join(".headwater/overlay.yml");
    let text = std::fs::read_to_string(&overlay).expect("the overlay reads");
    assert!(text.contains("\nadd:\n"), "the overlay has an add block");
    assert!(
        text.contains("\noverride:\n"),
        "the overlay has an override block"
    );
    let front_door = "\nadd:\n  regimes.language.front_door:\n    tag: en-US\n    controlled: none\n    retired_terms:\n      - term: lantern\n        reason: a test retires it\n    outside_root:\n      - NOTICE.md\n";
    let narrowed = "\noverride:\n  regimes.voice.declarative.forbid: [future_intent, phased_rollout]\n  regimes.voice.requirement_prospective.forbid: [phased_rollout]\n";
    let text = text
        .replacen("\nadd:\n", front_door, 1)
        .replacen("\noverride:\n", narrowed, 1);
    std::fs::write(&overlay, text).expect("the overlay writes");
    std::fs::write(
        root.at.join("NOTICE.md"),
        "# A front door\n\nThis page names no term.\n",
    )
    .expect("the front door writes");
    let resolved = root.run(&["taxonomy", "resolve"]);
    assert_eq!(
        resolved.code,
        Some(0),
        "the lock resolves again: {resolved:?}"
    );

    let report = root.run(&["check"]);
    assert!(
        !flat(&report.out).contains("pattern set voice.forbidden_construction change_narration"),
        "no bound regime forbids change_narration, so it has no line:\n{}",
        report.out
    );
    assert_eq!(
        count(&report.out, "voice.forbidden_construction phased_rollout"),
        (0, 13)
    );
    assert_eq!(
        count(&report.out, "language.retired_term.used front_door"),
        (0, 1),
        "a regime that binds only a path outside the root has its line:\n{}",
        report.out
    );
}

/// Add `hedging`, a category this engine has no pattern set for, to the
/// package's `declarative` voice regime and resolve the lock again.
fn forbid_hedging(root: &Root) {
    let overlay = root.at.join(".headwater/overlay.yml");
    let text = std::fs::read_to_string(&overlay).expect("the overlay reads");
    assert!(
        text.contains("\nadd_to:\n"),
        "the overlay has an add_to block"
    );
    let text = text.replacen(
        "\nadd_to:\n",
        "\nadd_to:\n  regimes.voice.declarative.forbid: [hedging]\n",
        1,
    );
    std::fs::write(&overlay, text).expect("the overlay writes");
    let resolved = root.run(&["taxonomy", "resolve"]);
    assert_eq!(
        resolved.code,
        Some(0),
        "the lock resolves again: {resolved:?}"
    );
}

/// The count of the skip class whose reason is `reason`, read from the
/// `coverage.skips` of a JSON report, and nothing where no class has it.
fn json_skip(report: &str, reason: &str) -> Option<usize> {
    let report = headwater_yaml::load(report).expect("the report parses");
    let coverage = member(&report.value, "coverage").expect("a coverage member");
    member(&coverage, "skips")
        .expect("a skips member")
        .as_seq()
        .expect("skips is a list")
        .iter()
        .find(|skip| scalar(member(&skip.value, "reason")) == reason)
        .map(|skip| {
            scalar(member(&skip.value, "instances"))
                .parse()
                .expect("a count")
        })
}

/// A regime that forbids a category this engine reads and one it does not
/// names the second in the text report and in `coverage.skips` of the JSON
/// report. It keeps each finding of the first, and a strict run exits as it did
/// (#2666).
#[test]
fn an_unread_category_beside_a_readable_one_is_named_in_each_report() {
    const REASON: &str = "`declarative` forbids hedging, and this engine has no pattern set for it";
    let root = Root::new("saturation-unread");
    // The copied decision holds no claim on its identifier, which is an error,
    // and a strict run that fails on it would say nothing about the skip.
    let claims = root.at.join(".headwater/ids/decision_id");
    std::fs::create_dir_all(&claims).expect("the claim directory");
    std::fs::write(claims.join("HW-DR-0001"), format!("{DECISION}\n")).expect("the claim writes");
    write_future(&root, None);
    let findings = voice_on_decision(&root);
    assert!(
        !findings.is_empty(),
        "the fixture sentence produces a finding"
    );
    let strict = root.run(&["check", "--strict"]);
    let json = root.run(&["check", "--format", "json"]);
    assert_eq!(json_skip(&json.out, REASON), None);

    forbid_hedging(&root);
    let report = root.run(&["check"]);
    let json = root.run(&["check", "--format", "json"]);
    let count = json_skip(&json.out, REASON)
        .unwrap_or_else(|| panic!("the JSON report names `hedging`:\n{}", json.out));
    assert!(count > 0);
    assert!(
        flat(&report.out).contains(&format!("{count} skipped: {REASON}")),
        "the text report names `hedging`:\n{}",
        report.out
    );
    assert_eq!(
        voice_on_decision(&root),
        findings,
        "the unread category moves no finding"
    );
    let after = root.run(&["check", "--strict"]);
    assert_eq!(strict.code, Some(0), "{}", strict.out);
    assert_eq!(
        after.code, strict.code,
        "a strict run does not fail on the skip:\n{}",
        after.out
    );
}
