// SPDX-License-Identifier: Apache-2.0
//! The interface page for `headwater check`, held to the JSON shape this crate
//! writes (#1451).
//!
//! A consumer of `headwater check --format json` holds no clone of this
//! repository, so the page is the only statement of the shape it gets. Before
//! #1451 the only record of what each version added was the doc comment on
//! [`headwater_adapter::json::VERSION`], which that consumer never reads. The
//! first two cases here fail when the constant or the members move and the page
//! does not. The third holds the order of the page's Description (#2625), which
//! reads no report.
//!
//! The members come from `tests/fixture.json` and `tests/fixture.scoped.json`,
//! which `fixtures.rs` re-records from a real run, rather than from a second run
//! here. Between them the two reach every member the table names: the scoped
//! one writes `change`, and the full one writes `compared` on the two rules that
//! carry it.

use std::path::PathBuf;

/// The heading on the interface page that the member table sits under.
const MEMBER_TABLE: &str = "### The JSON report, member by member";

/// The page this suite holds.
const PAGE: &str = "docs/interfaces/headwater-check.md";

fn repository() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

fn page() -> String {
    let path = repository().join(PAGE);
    std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()))
}

/// The version the page states as current, from the sentence that states it.
fn page_version(page: &str) -> Option<String> {
    let (_, after) = page.split_once("The current version is `")?;
    let (version, _) = after.split_once('`')?;
    Some(version.to_string())
}

/// The member column of each row of the table under [`MEMBER_TABLE`].
fn page_members(page: &str) -> Vec<String> {
    let mut rows = Vec::new();
    for line in page
        .lines()
        .skip_while(|line| *line != MEMBER_TABLE)
        .skip(1)
        .take_while(|line| !line.starts_with('#'))
    {
        let Some(row) = line.strip_prefix("| `") else {
            continue;
        };
        let Some((member, _)) = row.split_once("` |") else {
            continue;
        };
        rows.push(member.to_string());
    }
    rows
}

/// The members of one recorded report that the table accounts for: every
/// top-level member, and every member of `taxonomy`, of `change`, of `filter` and of an
/// entry of `rules`. The table names `coverage`, `findings` and `read_set` as
/// top-level members and sends the reader elsewhere for their insides.
fn written_members(fixture: &str, into: &mut Vec<String>) {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join(fixture);
    let text = std::fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("{}: {error}", path.display()));
    let value = headwater_yaml::load(&text)
        .unwrap_or_else(|errors| panic!("{} does not parse: {errors:?}", path.display()))
        .value;
    let top = value.as_map().expect("the report is an object");
    let mut push = |member: String| {
        if !into.contains(&member) {
            into.push(member);
        }
    };
    for entry in top.entries() {
        let key = entry.key.value.clone();
        match key.as_str() {
            "taxonomy" | "change" | "filter" => {
                let inner = entry.value.value.as_map().expect("an object");
                for member in inner.entries() {
                    push(format!("{key}.{}", member.key.value));
                }
            }
            "rules" => {
                let entries = entry.value.value.as_seq().expect("an array");
                for rule in entries {
                    let rule = rule.value.as_map().expect("a rules entry is an object");
                    for member in rule.entries() {
                        push(format!("rules[].{}", member.key.value));
                    }
                }
            }
            _ => {}
        }
        push(key);
    }
}

/// The heading on the interface page that the version history sits under.
const HISTORY: &str = "### Raising the version";

/// The history under [`HISTORY`]: one `(version, what it added)` pair for each
/// list item that opens with a version in a code span, as `` - `1.3` added ``.
/// A version named anywhere else on the page does not count, so a sentence
/// that mentions a version cannot stand in for the entry that says what it
/// added.
fn page_history(page: &str) -> Vec<(String, String)> {
    let mut entries = Vec::new();
    for line in page
        .lines()
        .skip_while(|line| *line != HISTORY)
        .skip(1)
        .take_while(|line| !line.starts_with('#'))
    {
        let Some(item) = line.strip_prefix("- `") else {
            continue;
        };
        let Some((version, rest)) = item.split_once('`') else {
            continue;
        };
        entries.push((version.to_string(), rest.trim().to_string()));
    }
    entries
}

/// The page states the version the engine writes, and its history under
/// [`HISTORY`] holds exactly one entry for each version from `1.0` to it, in
/// order, each saying what it added. Bump [`headwater_adapter::json::VERSION`]
/// and leave the history, and this fails naming the new version, whatever the
/// sentence that states the current version says.
#[test]
fn the_check_interface_page_names_every_version_of_the_json_shape() {
    let page = page();
    let stated = page_version(&page).unwrap_or_else(|| panic!("{PAGE} states no current version"));
    let current = headwater_adapter::json::VERSION;
    assert_eq!(
        stated, current,
        "the engine writes JSON shape {current} and {PAGE} states {stated} as current"
    );
    let minor: u32 = current
        .strip_prefix("1.")
        .and_then(|minor| minor.parse().ok())
        .unwrap_or_else(|| {
            panic!("json::VERSION {current} is not `1.<minor>`: the page test reads only a first major")
        });
    let expected: Vec<String> = (0..=minor).map(|k| format!("1.{k}")).collect();
    let history = page_history(&page);
    let listed: Vec<String> = history.iter().map(|(version, _)| version.clone()).collect();
    assert_eq!(
        listed, expected,
        "the history under `{HISTORY}` in {PAGE} must hold one entry for each version of the JSON shape from 1.0 to {current}, in order"
    );
    let silent: Vec<&String> = history
        .iter()
        .filter(|(_, added)| added.is_empty())
        .map(|(version, _)| version)
        .collect();
    assert!(
        silent.is_empty(),
        "these entries of the history in {PAGE} do not say what the version added: {silent:?}"
    );
}

/// Every member of a `rules` entry that a run writes is a row of the member
/// table, and every row is a member some run writes, so a stale row fails too.
/// The same holds for the top-level members and those of `taxonomy` and
/// `change`.
#[test]
fn every_member_of_a_rules_entry_is_named_on_the_check_page() {
    let mut written = Vec::new();
    written_members("fixture.json", &mut written);
    written_members("fixture.scoped.json", &mut written);
    written_members("fixture.filtered.json", &mut written);
    assert!(
        written.iter().any(|member| member == "rules[].compared"),
        "neither fixture writes `compared`, so this case no longer reaches the conditional member"
    );

    let page = page();
    let named = page_members(&page);
    let unnamed: Vec<&String> = written
        .iter()
        .filter(|member| !named.contains(member))
        .collect();
    assert!(
        unnamed.is_empty(),
        "the JSON report writes members that {PAGE} does not name under `{MEMBER_TABLE}`: {unnamed:?}"
    );
    let unseen: Vec<&String> = named
        .iter()
        .filter(|member| !written.contains(member))
        .collect();
    assert!(
        unseen.is_empty(),
        "{PAGE} names members under `{MEMBER_TABLE}` that no recorded report writes: {unseen:?}"
    );
}

/// The heading that opens the Description, and the heading that ends it.
const DESCRIPTION: &str = "## Description";
const AFTER_DESCRIPTION: &str = "## Preconditions";

/// The subsection of the Description that states the advisory default and
/// `--strict`, and the one that holds the palette and the two streams.
const ADVISORY_AND_STRICT: &str = "### An advisory run and a strict run";
const FORMATS_AND_STREAMS: &str = "### Output formats and the two streams";

/// The subsections of the Description, in the order a new reader needs them
/// (#2625). A paragraph that a later change adds goes under one of these.
const DESCRIPTION_ORDER: [&str; 9] = [
    "### What a run reads and reports",
    ADVISORY_AND_STRICT,
    "### What `--fix` writes",
    "### The lock and what makes it stale",
    "### The directive that suppresses a finding",
    "### A run with `--path` or `--change`",
    FORMATS_AND_STREAMS,
    "### Verification stamps and the source-tree digest",
    "### Rules that a declared surface or projection adds",
];

/// The lines of the page between [`DESCRIPTION`] and [`AFTER_DESCRIPTION`].
fn description(page: &str) -> Vec<&str> {
    let mut lines = page.lines().skip_while(|line| *line != DESCRIPTION);
    assert_eq!(
        lines.next(),
        Some(DESCRIPTION),
        "{PAGE} has no `{DESCRIPTION}` heading"
    );
    let body: Vec<&str> = lines
        .by_ref()
        .take_while(|line| *line != AFTER_DESCRIPTION)
        .collect();
    assert!(
        page.lines().any(|line| line == AFTER_DESCRIPTION),
        "{PAGE} has no `{AFTER_DESCRIPTION}` heading to end the Description"
    );
    body
}

/// The Description of the page is in the order of [`DESCRIPTION_ORDER`], and
/// not in the order its paragraphs arrived (#2625). Before that issue the rule
/// that a run is advisory without `--strict` stood after the palette, the
/// control characters and the directive grammar. Three things hold the order:
/// the subsections are the nine and in sequence, no bold paragraph stands
/// above the first of them, and the advisory subsection stands before the one
/// on formats, whatever a later edit does to the array.
#[test]
fn the_description_of_the_check_page_keeps_its_order_of_importance() {
    let page = page();
    let body = description(&page);

    let headings: Vec<&str> = body
        .iter()
        .copied()
        .filter(|line| line.starts_with('#'))
        .collect();
    assert_eq!(
        headings, DESCRIPTION_ORDER,
        "the subsections under `{DESCRIPTION}` in {PAGE} must be these nine, in this order"
    );

    let above: Vec<&str> = body
        .iter()
        .copied()
        .take_while(|line| !line.starts_with('#'))
        .filter(|line| line.starts_with("**"))
        .collect();
    assert!(
        above.is_empty(),
        "{PAGE} has a bold paragraph between `{DESCRIPTION}` and its first subsection, so it stands above the order. Move it under the subsection it belongs to: {above:?}"
    );

    let opening: Vec<&str> = body
        .iter()
        .copied()
        .take_while(|line| !line.starts_with('#'))
        .filter(|line| !line.is_empty())
        .collect();
    assert_eq!(
        opening.len(),
        1,
        "{PAGE} must have exactly one paragraph between `{DESCRIPTION}` and its first subsection, the one that says what the verb does. Move every other block under the subsection it belongs to: {opening:?}"
    );

    let place = |heading: &str| {
        body.iter()
            .position(|line| *line == heading)
            .unwrap_or_else(|| panic!("{PAGE} has no `{heading}` under `{DESCRIPTION}`"))
    };
    assert!(
        place(ADVISORY_AND_STRICT) < place(FORMATS_AND_STREAMS),
        "`{ADVISORY_AND_STRICT}` must stand before `{FORMATS_AND_STREAMS}` in {PAGE}: a new reader needs the exit rule before the palette"
    );
}

/// The lines of the Description under one subsection heading, to the next
/// heading of any level.
fn under<'a>(body: &[&'a str], heading: &str) -> Vec<&'a str> {
    let mut lines = body.iter().copied().skip_while(|line| *line != heading);
    assert_eq!(
        lines.next(),
        Some(heading),
        "{PAGE} has no `{heading}` under `{DESCRIPTION}`"
    );
    lines.take_while(|line| !line.starts_with('#')).collect()
}

/// The paragraph that states the advisory default, and the one on the palette,
/// by the bold words each opens with.
const ADVISORY_PARAGRAPH: &str = "**The run is advisory unless `--strict` is passed.**";
const PALETTE_PARAGRAPH: &str = "**The `text` format renders the palette";

/// The order of the headings is not the order of the page: a heading can stay
/// while the paragraph it exists for moves away (#2625). So three blocks are
/// held under their subsections. The advisory rule stands under its own
/// heading, the palette stands under the one on formats, and the first
/// subsection keeps its sample of a finding with a `fix (mechanical):` line.
#[test]
fn the_subsections_of_the_check_page_hold_the_paragraphs_they_are_named_for() {
    let page = page();
    let body = description(&page);

    let advisory = under(&body, ADVISORY_AND_STRICT);
    assert!(
        advisory
            .iter()
            .any(|line| line.starts_with(ADVISORY_PARAGRAPH)),
        "the paragraph that opens `{ADVISORY_PARAGRAPH}` must stand under `{ADVISORY_AND_STRICT}` in {PAGE}"
    );

    let formats = under(&body, FORMATS_AND_STREAMS);
    assert!(
        formats
            .iter()
            .any(|line| line.starts_with(PALETTE_PARAGRAPH)),
        "the paragraph that opens `{PALETTE_PARAGRAPH}` must stand under `{FORMATS_AND_STREAMS}` in {PAGE}"
    );

    let first = under(&body, DESCRIPTION_ORDER[0]);
    assert!(
        first
            .iter()
            .any(|line| line.starts_with("    ") && line.contains("fix (mechanical):")),
        "`{}` in {PAGE} must hold the sample of a `text` report: an indented line that contains `fix (mechanical):`",
        DESCRIPTION_ORDER[0]
    );
}
