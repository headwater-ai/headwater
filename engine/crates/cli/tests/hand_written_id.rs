// SPDX-License-Identifier: Apache-2.0
//! [#2350](https://github.com/headwater-ai/headwater/issues/2350): a document
//! whose `id` a person wrote by hand owes a claim file, and
//! `headwater check --fix` writes it.
//!
//! # What this file holds
//!
//! The guide for an existing tree tells an adopter what the first check
//! reports after an `id` goes into each page, which command writes the claims,
//! and that the command runs before `headwater infer --write`. The first case
//! reads those statements in the guide. The second reads where the guide puts
//! them: the debt step once, after the front matter step, in a path that is
//! apart from the topics only some trees need (#2623). The others hold each
//! statement at the binary, over the shipped package as `headwater init` leaves it, so a change
//! to the engine that makes the guide false fails here.

use std::path::{Path, PathBuf};
use std::process::Command;

const GUIDE: &str = "docs/how-to/bring-an-existing-docs-tree-under-headwater.md";

fn repository() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../..")
        .canonicalize()
        .expect("the repository root resolves")
}

fn copy(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).expect("the directory is there");
    for entry in std::fs::read_dir(from).expect("the directory reads") {
        let entry = entry.expect("the entry reads");
        let target = to.join(entry.file_name());
        if entry.file_type().expect("the file type reads").is_dir() {
            copy(&entry.path(), &target);
        } else {
            std::fs::copy(entry.path(), &target).expect("the file copies");
        }
    }
}

#[derive(Debug)]
struct Ran {
    code: Option<i32>,
    out: String,
    err: String,
}

impl Ran {
    /// How many findings of `rule` the report prints. A finding opens with the
    /// rule and its obligation in parentheses, and the count of instances
    /// earlier in the report names the rule with no parenthesis.
    fn findings(&self, rule: &str) -> usize {
        self.out.matches(&format!("{rule} (")).count()
    }
}

/// A scratch corpus over the shipped package, with a namespace and a lock. It
/// holds none of this repository's own overlay.
struct Adopter {
    at: PathBuf,
}

impl Adopter {
    fn new(label: &str) -> Adopter {
        Adopter::with_overlay(label, "add: {}")
    }

    /// A corpus whose overlay states `add` in place of the empty one.
    fn with_overlay(label: &str, add: &str) -> Adopter {
        let at = std::env::temp_dir().join(format!(
            "headwater-cli-hand-written-id-{}-{label}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&at);
        std::fs::create_dir_all(at.join("docs/decisions")).expect("the root is made");
        copy(
            &repository().join(".headwater/packages/headwater-standard"),
            &at.join(".headwater/packages/headwater-standard"),
        );
        let adopter = Adopter { at };
        let init = adopter.run(&["init", "--corpus", "docs"]);
        assert_eq!(init.code, Some(0), "init writes: {init:?}");
        let overlay = adopter.at.join(".headwater/overlay.yml");
        let text = std::fs::read_to_string(&overlay).expect("the overlay reads");
        assert!(text.contains("\nadd: {}"), "init writes `add: {{}}`");
        std::fs::write(
            &overlay,
            text.replace("\nadd: {}", &format!("\nnamespace: ACME\n{add}")),
        )
        .expect("the overlay writes");
        let resolved = adopter.run(&["taxonomy", "resolve"]);
        assert_eq!(resolved.code, Some(0), "the overlay resolves: {resolved:?}");
        adopter
    }

    /// Three decisions, each with an `id` of its own and no claim.
    fn with_three_decisions(label: &str) -> Adopter {
        let adopter = Adopter::new(label);
        for number in 1..=3 {
            adopter.decision(&format!("000{number}-a"), &format!("ACME-DR-000{number}"));
        }
        adopter
    }

    fn decision(&self, name: &str, id: &str) {
        self.page("decisions", name, id);
    }

    fn page(&self, shelf: &str, name: &str, id: &str) {
        std::fs::create_dir_all(self.at.join("docs").join(shelf)).expect("the shelf is made");
        std::fs::write(
            self.at.join(format!("docs/{shelf}/{name}.md")),
            format!(
                "---\nid: {id}\ntitle: Decision {name}\nstatus: current\nstatus_since: 2026-12-15\nlast_verified: 2026-12-15\nsummary: A fixture decision whose id a person wrote.\n---\n\n# Decision {name}\n\n## Context\n\nA fixture.\n\n## Decision\n\nA fixture.\n\n## Consequences\n\nA fixture.\n"
            ),
        )
        .expect("the decision writes");
    }

    fn run(&self, arguments: &[&str]) -> Ran {
        let output = Command::new(env!("CARGO_BIN_EXE_headwater"))
            .args(arguments)
            .arg("--root")
            .arg(&self.at)
            .output()
            .expect("the binary runs");
        Ran {
            code: output.status.code(),
            out: String::from_utf8_lossy(&output.stdout).into_owned(),
            err: String::from_utf8_lossy(&output.stderr).into_owned(),
        }
    }

    /// Record every error of the corpus as debt, on a fixed day, in a task
    /// whose last day is `until`.
    fn record_debt_until(&self, until: &str) {
        let recorded = self.run(&[
            "infer",
            "--write",
            "--owner",
            "docs-team",
            "--now",
            "2026-12-20",
            "--until",
            until,
        ]);
        assert_eq!(recorded.code, Some(0), "{recorded:?}");
    }

    /// Every file of the claim store, as its name and its text, in name order.
    fn claims(&self) -> Vec<(String, String)> {
        let store = self.at.join(".headwater/ids");
        if !store.exists() {
            return Vec::new();
        }
        let mut found = Vec::new();
        for scheme in std::fs::read_dir(&store).expect("the store reads") {
            let scheme = scheme.expect("the scheme reads").path();
            for claim in std::fs::read_dir(&scheme).expect("the scheme reads") {
                let claim = claim.expect("the claim reads");
                found.push((
                    claim.file_name().to_string_lossy().into_owned(),
                    std::fs::read_to_string(claim.path()).expect("the claim reads"),
                ));
            }
        }
        found.sort();
        found
    }
}

impl Drop for Adopter {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.at);
    }
}

/// The three claims that `--fix` writes for `with_three_decisions`.
fn three_claims() -> Vec<(String, String)> {
    (1..=3)
        .map(|number| {
            (
                format!("ACME-DR-000{number}"),
                format!("docs/decisions/000{number}-a.md\n"),
            )
        })
        .collect()
}

/// The heading that opens the core path of the guide, and the heading that
/// opens the topics a reader may meet.
const CORE_PATH: &str = "The core path";
const TOPICS: &str = "When you meet one of these cases";

/// The level of a heading line, or `None` for a line that is no heading.
fn heading_level(line: &str) -> Option<usize> {
    let level = line.bytes().take_while(|byte| *byte == b'#').count();
    (level > 0 && line[level..].starts_with(' ')).then_some(level)
}

/// The byte at which the line of `heading` opens in the guide, the byte
/// after that line, and the level of the heading. A line inside a fenced
/// block is no heading.
fn heading(guide: &str, heading: &str) -> (usize, usize, usize) {
    let mut fenced = false;
    let mut at = 0;
    for line in guide.split_inclusive('\n') {
        let text = line.trim_end();
        if text.starts_with("```") {
            fenced = !fenced;
        } else if !fenced {
            match heading_level(text) {
                Some(level) if text[level + 1..] == *heading => {
                    return (at, at + line.len(), level);
                }
                _ => {}
            }
        }
        at += line.len();
    }
    panic!("the guide holds a heading `{heading}`")
}

/// The text of the section of the guide that `name` opens. The section ends
/// at the next heading of the same level or of a higher one.
fn section(guide: &str, name: &str) -> String {
    let (_, start, level) = heading(guide, name);
    let mut fenced = false;
    let mut end = start;
    for line in guide[start..].split_inclusive('\n') {
        let text = line.trim_end();
        if text.starts_with("```") {
            fenced = !fenced;
        } else if !fenced && heading_level(text).is_some_and(|next| next <= level) {
            break;
        }
        end += line.len();
    }
    guide[start..end].to_string()
}

/// Where `needle` first stands in `text`, or a panic that names it.
fn place(text: &str, needle: &str) -> usize {
    text.find(needle)
        .unwrap_or_else(|| panic!("the section of the guide says `{needle}`\n{text}"))
}

#[test]
fn the_guide_names_the_missing_claim_and_the_command_that_writes_it() {
    let guide = std::fs::read_to_string(repository().join(GUIDE)).expect("the guide reads");

    // After the step that writes an `id`, and in one paragraph, because the
    // finding with no remedy beside it is what stopped the adopter.
    let pages = section(&guide, "Add front matter to each existing page");
    let written = place(&pages, "Write an `id`");
    let paragraph = pages[written..]
        .split("\n\n")
        .find(|paragraph| paragraph.contains("`identifier.claim.missing`"))
        .unwrap_or_else(|| panic!("the guide names the finding after the `id` step\n{pages}"));
    place(paragraph, "`headwater check --fix`");
    place(paragraph, "`.headwater/ids/`");
    // Which pages owe a claim, as the case over the three kinds measures it.
    let rest = &pages[written..];
    place(
        rest,
        "Where the scheme sets `allocation: reconcile-first`, or the shelf declares a `layout`, each identifier needs a claim file",
    );
    place(
        rest,
        "a kind with no scheme, such as `guides` above, needs no claim",
    );
    place(
        rest,
        "gets no claim and no `identifier.claim.missing` error. Each of the two pages keeps an `identifier.claimed_twice` error",
    );

    // The guide sends the reader to `infer --write` in one place, and that
    // place names the fix first. The order is the fact: a reader who runs
    // `infer --write` first ends with no claim, as the last case shows.
    let debt = section(&guide, "Record the rest as adoption debt");
    assert!(
        place(&debt, "Run `headwater check --fix` before")
            < place(&debt, "`headwater infer --write --owner <name>`"),
        "the guide puts the fix before the command that records debt\n{debt}"
    );
    // And it says until when the fix writes nothing for a held claim.
    place(
        &debt,
        "While that task is open, `--fix` writes no claim for the page. The `until` date of the task is the last day that it is open. After that date, `--fix` writes the claim.",
    );
}

/// #2623: the debt step uses "claim file" and "debt", which the front matter
/// step defines. So the step that declares a shelf does not state it, and the
/// topics that only some trees need stand apart from the path.
#[test]
fn the_guide_states_the_debt_step_once_and_after_the_front_matter_step() {
    let guide = std::fs::read_to_string(repository().join(GUIDE)).expect("the guide reads");

    let fragment = section(&guide, "Declare a shelf and a kind from the fragment");
    // No sentence of the guide is about the list that names it (B1).
    assert!(
        !guide.contains("consumer surface"),
        "the guide says `consumer surface`, which is no fact for its reader"
    );

    // `--write` alone, so that the flags in another order are held too.
    for early in ["headwater infer --write", "--write", "claim file"] {
        assert!(
            !fragment.contains(early),
            "the step that declares a shelf says `{early}` before the guide defines it\n{fragment}"
        );
    }
    let command = "`headwater infer --write --owner <name>`";
    assert_eq!(
        guide.matches(command).count(),
        1,
        "the guide gives {command} in one place"
    );
    let debt = section(&guide, "Record the rest as adoption debt");
    assert!(
        place(&debt, "Run `headwater check --fix` before") < place(&debt, command),
        "the guide puts the fix before the command that records debt\n{debt}"
    );
    // The site declaration is a topic after the path, so the debt step sends
    // a reader with such links there first. Without it, links that work on
    // the site go into the debt.
    assert!(
        place(&debt, "(#declare-how-your-site-reads-links) first") < place(&debt, command),
        "the guide sends a reader to the site declaration before the debt\n{debt}"
    );

    // The path, in the order a reader does it.
    let (core, _, group) = heading(&guide, CORE_PATH);
    let (topics, _, topics_level) = heading(&guide, TOPICS);
    assert_eq!(group, topics_level, "the two groups are siblings");
    let mut before = core;
    for step in [
        "See what is broken first",
        "Start the corpus in the right order",
        "Declare a shelf and a kind from the fragment",
        "Add front matter to each existing page",
        "If your pages already have an `id` key",
        "Exclude what is not a document",
        "Record the rest as adoption debt",
    ] {
        let (at, _, level) = heading(&guide, step);
        assert!(level > group, "`{step}` is a step of a group");
        assert!(
            before < at && at < topics,
            "`{step}` is in the core path, in its order"
        );
        before = at;
    }
    for topic in [
        "Split a register table into one document per row",
        "Split headed sections into one document per heading",
        "Declare how your site reads links",
        "Mark a deliberate exception in the page",
        "See which code no document governs",
        "Declare a facet that only a person reads",
        "Move an authored file off a generated path",
    ] {
        let (at, _, level) = heading(&guide, topic);
        assert!(level > group, "`{topic}` is a topic of a group");
        assert!(topics < at, "`{topic}` is no step of the core path");
    }

    // The cases of an `id` that is already there move with their two records.
    let ids = section(&guide, "If your pages already have an `id` key");
    for record in ["HW-DR-0183", "HW-DR-0166"] {
        place(&ids, record);
        assert!(
            !fragment.contains(record),
            "the step that declares a shelf cites {record}, which the `id` section owns"
        );
    }

    // The refusal that the guide shows is the one for the case it describes,
    // an authored `README.md` where a shelf index writes.
    let generated = section(&guide, "Move an authored file off a generated path");
    place(&generated, "  shelf_index docs/decisions/README.md\n");
    place(
        &generated,
        "The `shelf_index` declaration with output `{shelf}/README.md` owns this path",
    );

    // The last section asks for nothing that only a topic produces.
    let worked = section(&guide, "How to know it worked");
    // No step of the path runs `headwater generate`, and `--check` fails
    // before the first run of it. So the section names the writer first.
    assert!(
        place(&worked, "`headwater generate` writes")
            < place(&worked, "`headwater generate --check`"),
        "the last section names `headwater generate` as the writer before its check\n{worked}"
    );
    for bullet in worked
        .lines()
        .filter(|line| line.contains("taxonomy audit"))
    {
        assert!(
            bullet
                .starts_with("- If you declared a scope in *See which code no document governs*,"),
            "the audit is asked of a reader who declared a scope\n{bullet}"
        );
    }
}

#[test]
fn fix_writes_one_claim_for_each_hand_written_id_and_the_next_check_is_clean() {
    let adopter = Adopter::with_three_decisions("each");
    let first = adopter.run(&["check"]);
    assert_eq!(first.findings("identifier.claim.missing"), 3, "{first:?}");
    assert_eq!(
        adopter.claims(),
        [],
        "a check with no `--fix` writes nothing"
    );

    let fixed = adopter.run(&["check", "--fix"]);
    assert!(
        fixed.err.contains("made 3 files under `.headwater/ids`"),
        "{fixed:?}"
    );
    assert_eq!(adopter.claims(), three_claims());

    let next = adopter.run(&["check", "--strict"]);
    assert_eq!(next.findings("identifier.claim.missing"), 0, "{next:?}");
    assert_eq!(next.code, Some(0), "{next:?}");
}

#[test]
fn an_id_that_two_pages_share_gets_no_claim_until_one_of_them_changes() {
    let adopter = Adopter::with_three_decisions("shared");
    adopter.decision("0004-a", "ACME-DR-0004");
    adopter.decision("0005-a", "ACME-DR-0004");

    let first = adopter.run(&["check"]);
    assert_eq!(first.findings("identifier.claim.missing"), 3, "{first:?}");
    adopter.run(&["check", "--fix"]);
    assert_eq!(adopter.claims(), three_claims());
    let held = adopter.run(&["check", "--strict"]);
    assert_eq!(held.findings("identifier.claimed_twice"), 2, "{held:?}");
    assert_eq!(held.code, Some(1), "{held:?}");

    // The remedy the guide gives: correct one of the two, and run it again.
    adopter.decision("0005-a", "ACME-DR-0005");
    adopter.run(&["check", "--fix"]);
    let mut every = three_claims();
    for number in 4..=5 {
        every.push((
            format!("ACME-DR-000{number}"),
            format!("docs/decisions/000{number}-a.md\n"),
        ));
    }
    assert_eq!(adopter.claims(), every);
    let next = adopter.run(&["check", "--strict"]);
    assert_eq!(next.code, Some(0), "{next:?}");
}

/// Two kinds that the guide says owe no claim, beside a third that owes one.
/// `guides` declares no scheme. `notes` declares one that is minted once, on a
/// shelf with no `layout`. `plans` has the scheme of `notes`, and its shelf
/// declares a `layout`.
const KINDS: &str = "add:
  identifier_schemes.note_id: {pattern: \"{namespace}-NOTE-{slug}\", allocation: minted-once}
  kinds.guides: {is_a: governed_document, purpose: rationale}
  kinds.notes: {is_a: governed_document, purpose: rationale, identifier: {scheme: note_id}}
  kinds.plans: {is_a: governed_document, purpose: rationale, identifier: {scheme: note_id}}
  shelves.guides: {title: Guides, path: docs/guides/**, homogeneous: true, kind: guides}
  shelves.notes: {title: Notes, path: docs/notes/**, homogeneous: true, kind: notes}
  shelves.plans: {title: Plans, path: docs/plans/**, homogeneous: true, kind: plans, layout: \"{slug}.md\"}
";

#[test]
fn only_a_sequence_scheme_or_a_shelf_with_a_layout_owes_a_claim() {
    let adopter = Adopter::with_overlay("kinds", KINDS);
    adopter.page("guides", "install", "install");
    adopter.page("notes", "cache", "ACME-NOTE-cache");
    adopter.page("plans", "move", "ACME-NOTE-move");
    adopter.decision("0001-a", "ACME-DR-0001");

    let first = adopter.run(&["check"]);
    assert_eq!(first.findings("identifier.claim.missing"), 2, "{first:?}");
    assert!(
        first.out.contains("4 typed\n"),
        "every page is typed: {first:?}"
    );
    adopter.run(&["check", "--fix"]);
    assert_eq!(
        adopter.claims(),
        [
            ("ACME-DR-0001", "docs/decisions/0001-a.md\n"),
            ("ACME-NOTE-move", "docs/plans/move.md\n"),
        ]
        .map(|(id, path)| (id.to_string(), path.to_string()))
    );
}

/// The guide tells the reader to run `check --fix` before `infer --write`,
/// because the second records a missing claim as debt and the first then
/// writes nothing for it while the adoption task is open. A change that makes `--fix` write a held claim fails
/// this case, and the sentence in the guide under "Record the rest as adoption
/// debt" is then stale: change both together.
#[test]
fn a_missing_claim_that_infer_recorded_as_debt_is_not_written_by_fix() {
    let adopter = Adopter::with_three_decisions("debt");
    let recorded = adopter.run(&["infer", "--write", "--owner", "docs-team"]);
    assert_eq!(recorded.code, Some(0), "{recorded:?}");
    assert!(recorded.out.contains("3 pairs of debt"), "{recorded:?}");

    let fixed = adopter.run(&["check", "--fix"]);
    assert_eq!(fixed.findings("identifier.claim.missing"), 0, "{fixed:?}");
    assert_eq!(adopter.claims(), [], "{fixed:?}");
    assert_eq!(adopter.run(&["check", "--strict"]).code, Some(0));
}

/// The `until` date is the last day that an adoption task holds a finding, so
/// `--fix` writes no claim on that day and every claim on the day after.
/// The guide states this under "Record the rest as adoption debt", and the
/// contract of the verb states it for every rule under "What `--fix` writes".
#[test]
fn fix_writes_a_claim_held_as_debt_only_after_the_until_date_of_the_task() {
    let adopter = Adopter::with_three_decisions("debt-until");
    adopter.record_debt_until("2027-01-01");

    let held = adopter.run(&["check", "--fix", "--now", "2027-01-01"]);
    assert_eq!(held.findings("identifier.claim.missing"), 0, "{held:?}");
    assert_eq!(adopter.claims(), [], "{held:?}");

    let past = adopter.run(&["check", "--fix", "--now", "2027-01-02"]);
    assert_eq!(adopter.claims(), three_claims(), "{past:?}");
    // The write corrects the findings and leaves the lapsed task an error.
    let strict = adopter.run(&["check", "--strict", "--now", "2027-01-02"]);
    assert_eq!(strict.code, Some(1), "{strict:?}");
    assert_eq!(strict.findings("adoption.task.expired"), 1, "{strict:?}");
}

/// The contract of the verb promises for every rule what the cases beside this
/// one measure for two, next to its promise on a suppressed finding.
#[test]
fn the_contract_says_when_fix_reaches_a_finding_held_as_debt() {
    let contract = std::fs::read_to_string(repository().join("docs/interfaces/headwater-check.md"))
        .expect("the contract reads");
    let paragraph = contract
        .lines()
        .find(|line| line.contains("It does not reach a suppressed finding either"))
        .expect("the contract speaks of a suppressed finding");
    assert!(
        paragraph.contains(
            "The same is true of a finding of any rule that an open adoption task holds as debt. The `until` date of the task is the last day that it is open. After that date, the task does not hold the finding, and `--fix` can reach it again. `--fix` then corrects the finding only where it carries a patch."
        ),
        "{paragraph}"
    );
}

/// The same rule for a patch to the text of a page, because the contract
/// states it for every rule and not for a claim alone.
#[test]
fn fix_expands_a_contraction_held_as_debt_only_after_the_until_date_of_the_task() {
    let adopter = Adopter::new("debt-contraction");
    adopter.decision("0001-a", "ACME-DR-0001");
    let page = adopter.at.join("docs/decisions/0001-a.md");
    let contracted = std::fs::read_to_string(&page)
        .expect("the page reads")
        .replace("## Context\n\nA fixture.", "## Context\n\nIt doesn't hold.");
    assert!(contracted.contains("It doesn't hold."), "{contracted}");
    std::fs::write(&page, &contracted).expect("the page writes");
    adopter.record_debt_until("2027-01-01");
    let text = || std::fs::read_to_string(&page).expect("the page reads");

    let held = adopter.run(&["check", "--fix", "--now", "2027-01-01"]);
    assert_eq!(text(), contracted, "{held:?}");

    let past = adopter.run(&["check", "--fix", "--now", "2027-01-02"]);
    assert_eq!(
        text(),
        contracted.replace("doesn't", "does not"),
        "{past:?}"
    );
}
