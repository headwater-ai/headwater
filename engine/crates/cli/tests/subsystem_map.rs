// SPDX-License-Identifier: Apache-2.0
//! [the engine architecture](../../../../docs/spec/engine-architecture.md)'s subsystem map names every engine crate once, and a subsystem spec
//! it links governs the crates of its row.
//!
//! [HW-DR-0098](../../../../docs/decisions/0098-an-engine-subsystem-is-described-by-a-technical-design-spec-on-a-shelf-of-its-own-and-its-behavior-stays-where-it-is-already-written.md)
//! rules that every crate under `engine/crates/` belongs to exactly one
//! subsystem, and that [the engine architecture](../../../../docs/spec/engine-architecture.md) keeps the map from each stage to its subsystem
//! spec. The map is a table of prose, so a crate added next month drifts from
//! it with nothing to say so. These cases are that review, read off the
//! directory listing, the table under `### Subsystems` in
//! `docs/spec/engine-architecture.md`, and the front matter of each file
//! under `docs/subsystems/`. The shape follows `verbs.rs`, which holds the
//! same part's CLI grammar block against `VERBS`.

use headwater_census::Pattern;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

const HEADING: &str = "### Subsystems";

/// The repository root, from this crate's manifest directory.
fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

/// One body row of the table: the subsystem cell's link target, if any, and
/// the code spans of the crates cell.
struct Row {
    subsystem: String,
    link: Option<String>,
    crates: Vec<String>,
}

/// Every directory under `engine/crates/` that holds a `Cargo.toml`.
fn workspace_crates() -> BTreeSet<String> {
    let dir = root().join("engine/crates");
    std::fs::read_dir(&dir)
        .unwrap_or_else(|e| panic!("{}: {e}", dir.display()))
        .map(|entry| entry.expect("a directory entry reads").path())
        .filter(|path| path.join("Cargo.toml").is_file())
        .map(|path| {
            path.file_name()
                .expect("a crate directory has a name")
                .to_string_lossy()
                .into_owned()
        })
        .collect()
}

/// The text between each pair of backticks in `cell`.
fn code_spans(cell: &str) -> Vec<String> {
    cell.split('`')
        .skip(1)
        .step_by(2)
        .map(str::to_string)
        .collect()
}

/// The target of the first Markdown link in `cell`.
fn link_target(cell: &str) -> Option<String> {
    let (_, after) = cell.split_once("](")?;
    let (target, _) = after.split_once(')')?;
    Some(target.to_string())
}

fn cells(line: &str) -> Vec<String> {
    line.trim()
        .trim_start_matches('|')
        .trim_end_matches('|')
        .split('|')
        .map(|cell| cell.trim().to_string())
        .collect()
}

/// The body rows of the one table under `### Subsystems` in [the engine architecture](../../../../docs/spec/engine-architecture.md). The
/// columns are found by their header names `subsystem` and `crates`, so a
/// column added later for the reason of a row moves nothing here.
fn spec_six_rows() -> Vec<Row> {
    let path = root().join("docs/spec/engine-architecture.md");
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let (_, after_heading) = text
        .split_once(&format!("\n{HEADING}\n"))
        .unwrap_or_else(|| panic!("{}: no '{HEADING}' heading", path.display()));
    let section = after_heading
        .split("\n#")
        .next()
        .expect("split yields at least one piece");
    let mut table = section
        .lines()
        .skip_while(|line| !line.starts_with('|'))
        .take_while(|line| line.starts_with('|'));
    let header = cells(
        table
            .next()
            .unwrap_or_else(|| panic!("{}: no table under '{HEADING}'", path.display())),
    );
    let column = |name: &str| {
        header
            .iter()
            .position(|cell| cell.eq_ignore_ascii_case(name))
            .unwrap_or_else(|| {
                panic!(
                    "{}: the table under '{HEADING}' has no '{name}' column",
                    path.display()
                )
            })
    };
    let (subsystem, crates) = (column("subsystem"), column("crates"));
    table
        .skip(1)
        .map(|line| {
            let row = cells(line);
            Row {
                subsystem: row[subsystem].clone(),
                link: link_target(&row[subsystem]),
                crates: code_spans(&row[crates]),
            }
        })
        .collect()
}

/// The `governs` list under the `relations:` block of a document's front
/// matter, read with the YAML loader the engine reads it with, so a comment, a
/// blank line or a flow list reads as the engine reads it. It reads the three
/// forms of an entry that the engine binds (`engine/crates/graph/src/edges.rs`):
/// a scalar, a list anchor (`- [a, b]`), and a mapping whose `to` key is a
/// scalar or a list anchor, with every other key an attribute. A `governs`
/// that is one value and not a list is one entry. Each entry comes back as
/// text: a scalar as written, and a list anchor as `[a, b]` for `patterns_of`.
/// A mapping with no `to` binds no edge in the engine, so it gives no entry.
/// A `governs:` key anywhere else declares no edge, and `headwater route`
/// reads nothing from it, so it is not read here.
fn governs(path: &Path) -> Vec<String> {
    let text = std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let front = text
        .strip_prefix("---\n")
        .and_then(|rest| rest.split_once("\n---").map(|(front, _)| front))
        .unwrap_or_else(|| panic!("{}: no front matter", path.display()));
    let root = headwater_yaml::load(front)
        .unwrap_or_else(|e| panic!("{}: the front matter does not load: {e:?}", path.display()));
    let Some(list) = root
        .value
        .as_map()
        .and_then(|front| front.get("relations"))
        .and_then(|relations| relations.value.as_map())
        .and_then(|relations| relations.get("governs"))
    else {
        return Vec::new();
    };
    // A list anchor as text, or `None` where a member is not a scalar or the
    // list is empty: the engine binds no edge from either.
    let anchor = |members: &[headwater_yaml::Spanned<headwater_yaml::Value>]| -> Option<String> {
        let members: Option<Vec<String>> = members
            .iter()
            .map(|member| member.value.as_scalar().map(|scalar| scalar.text.clone()))
            .collect();
        members
            .filter(|members| !members.is_empty())
            .map(|members| format!("[{}]", members.join(", ")))
    };
    let entry = |node: &headwater_yaml::Spanned<headwater_yaml::Value>| -> Option<String> {
        if let Some(scalar) = node.value.as_scalar() {
            return Some(scalar.text.clone());
        }
        if let Some(members) = node.value.as_seq() {
            return Some(anchor(members).unwrap_or_else(|| {
                panic!(
                    "{}: a list anchor is empty or has a member that is not a scalar",
                    path.display()
                )
            }));
        }
        // The mapping form: the engine binds the `to` key, a scalar or a list
        // anchor, and reads every other key as an attribute. A mapping with no
        // usable `to` binds nothing.
        let to = node.value.as_map()?.get("to")?;
        match to.value.as_scalar() {
            Some(scalar) => Some(scalar.text.clone()),
            None => anchor(to.value.as_seq()?),
        }
    };
    match list.value.as_seq() {
        Some(entries) => entries.iter().filter_map(entry).collect(),
        None => entry(list).into_iter().collect(),
    }
}

/// The patterns of one `governs` entry, normalized the way the `source-tree`
/// resolver normalizes them. A block entry `- [a, b]` is a list anchor
/// ([HW-DR-0074](../../../../docs/decisions/0074-a-code-path-anchor-is-a-pattern-over-the-tree-and-it-binds-when-the-pattern-matches-at-least-one-entry.md))
/// and gives each member. A value that does not normalize binds nothing, so
/// it reaches no crate and is left out.
fn patterns_of(entry: &str) -> Vec<String> {
    entry
        .trim()
        .trim_start_matches('[')
        .trim_end_matches(']')
        .split(',')
        .map(|member| member.trim().trim_matches('"').trim_matches('\''))
        .filter_map(|member| headwater_graph::anchors::normalize(member).ok())
        .collect()
}

/// Every pattern the `governs` list of the spec at `path` holds, each entry
/// normalized through `patterns_of`. The corpus case reads a spec through this
/// function and nothing else, so the case below holds what the corpus case
/// sees.
fn governed_patterns(path: &Path) -> BTreeSet<String> {
    governs(path)
        .iter()
        .flat_map(|entry| patterns_of(entry))
        .collect()
}

/// Each crate of `crates` outside `row` that `pattern` can reach: some path
/// under `engine/crates/<crate>/` that the pattern admits. So `engine/**`,
/// `engine/crates/**` and `./engine/crates/check/src/**` each reach `check`,
/// and `engine/crates/graph/src/**` reaches no crate but `graph`.
fn foreign_crates(pattern: &str, row: &[String], crates: &BTreeSet<String>) -> Vec<String> {
    let pattern = Pattern::new(pattern);
    crates
        .iter()
        .filter(|krate| !row.contains(krate))
        .filter(|krate| pattern.overlaps(&Pattern::new(&format!("engine/crates/{krate}/**"))))
        .cloned()
        .collect()
}

/// Every `.md` file under `dir` and its subdirectories except `README.md`,
/// as a path relative to `dir`.
fn specs_under(dir: &Path, prefix: &str, out: &mut BTreeSet<String>) {
    let entries = std::fs::read_dir(dir).unwrap_or_else(|e| panic!("{}: {e}", dir.display()));
    for entry in entries {
        let entry = entry.expect("a directory entry reads");
        let name = entry.file_name().to_string_lossy().into_owned();
        let path = entry.path();
        if path.is_dir() {
            specs_under(&path, &format!("{prefix}{name}/"), out);
        } else if name.ends_with(".md") && name != "README.md" {
            out.insert(format!("{prefix}{name}"));
        }
    }
}

/// Every crate directory is in the map, and in one row only.
///
/// Watched failing three ways before it passed: with no `### Subsystems`
/// heading, with the `graph` row's crate removed (the message named
/// `graph`), and with `hash` written into a second row.
#[test]
fn every_crate_is_in_exactly_one_row_of_spec_6s_subsystem_map() {
    let mut rows_of: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for row in spec_six_rows() {
        for krate in row.crates {
            rows_of
                .entry(krate)
                .or_default()
                .push(row.subsystem.clone());
        }
    }
    let twice: Vec<String> = rows_of
        .iter()
        .filter(|(_, rows)| rows.len() > 1)
        .map(|(krate, rows)| format!("`{krate}` in {}", rows.join(" and ")))
        .collect();
    assert!(
        twice.is_empty(),
        "the engine architecture '{HEADING}' writes a crate in more than one row: {}",
        twice.join("; ")
    );
    let mapped: BTreeSet<String> = rows_of.into_keys().collect();
    let crates = workspace_crates();
    let missing: Vec<&String> = crates.difference(&mapped).collect();
    assert!(
        missing.is_empty(),
        "engine/crates/ has a crate that no row of the engine architecture '{HEADING}' names: {missing:?}"
    );
    let unknown: Vec<&String> = mapped.difference(&crates).collect();
    assert!(
        unknown.is_empty(),
        "the engine architecture '{HEADING}' names a crate that engine/crates/ does not have: {unknown:?}"
    );
}

/// Every row links a subsystem spec that exists, and that file governs
/// exactly `engine/crates/<crate>/src/**` for each crate of the row, one
/// pattern per crate and nothing else ([HW-DR-0074]). It governs no crate the
/// row does not name, because every crate belongs to exactly one subsystem
/// (HW-DR-0098).
///
/// Watched failing two ways over the Command surface row before it passed
/// (#1288): with the spec on disk and the row not linked yet (the message
/// named "Command surface (no spec yet, #1288)"), and with
/// `engine/crates/audit/fixtures/**` added to the Taxonomy distribution and
/// audit spec, which the earlier `contains` loop let through (the message
/// named that pattern).
///
/// Watched failing two ways over the Taxonomy resolution row before it passed
/// (#1288): with the row linked and no spec on disk, and with the spec's
/// `governs` missing `engine/crates/hash/src/**` (the message named `hash`).
/// Watched failing the same two ways over the Parse and census row: with the
/// row linked and no spec on disk, and with the spec's `governs` missing
/// `engine/crates/vcs/src/**` (the message named `vcs`).
/// Watched failing the same two ways over the Measurement row: with the row
/// linked and no spec on disk, and with the spec's `governs` missing
/// `engine/crates/sweep/src/**` (the message named `sweep`).
///
/// [HW-DR-0074]: ../../../../docs/decisions/0074-a-code-path-anchor-is-a-pattern-over-the-tree-and-it-binds-when-the-pattern-matches-at-least-one-entry.md
#[test]
fn a_row_that_links_a_subsystem_spec_is_governed_by_it() {
    let spec_six = root().join("docs/spec");
    let crates = workspace_crates();
    let mut linked = 0;
    for row in spec_six_rows() {
        let Some(link) = row.link else { continue };
        linked += 1;
        let path = spec_six.join(&link);
        assert!(
            path.is_file(),
            "the engine architecture '{HEADING}' row {} links {link}, which does not exist",
            row.subsystem
        );
        let governed = governed_patterns(&path);
        let foreign: Vec<String> = governed
            .iter()
            .flat_map(|pattern| {
                foreign_crates(pattern, &row.crates, &crates)
                    .into_iter()
                    .map(move |krate| format!("{pattern} reaches `{krate}`"))
            })
            .collect();
        assert!(
            foreign.is_empty(),
            "{link} governs a crate that its row of the engine architecture '{HEADING}' does not name: {}",
            foreign.join("; ")
        );
        for krate in &row.crates {
            let pattern = format!("engine/crates/{krate}/src/**");
            assert!(
                governed.contains(&pattern),
                "{link} is the spec of the row that names `{krate}`, and its `governs` does not hold {pattern} (it holds {governed:?})"
            );
        }
        // One pattern per crate and nothing else: a pattern that stays inside
        // the row's crates but outside `src/`, such as
        // `engine/crates/audit/fixtures/**`, passes the two assertions above.
        let expected: BTreeSet<String> = row
            .crates
            .iter()
            .map(|krate| format!("engine/crates/{krate}/src/**"))
            .collect();
        let extra: Vec<&String> = governed.difference(&expected).collect();
        assert!(
            extra.is_empty(),
            "{link} governs more than `engine/crates/<crate>/src/**` for the crates of its row of the engine architecture '{HEADING}': {extra:?}"
        );
    }
    let unlinked: Vec<String> = spec_six_rows()
        .into_iter()
        .filter(|row| row.link.is_none())
        .map(|row| row.subsystem)
        .collect();
    assert!(
        unlinked.is_empty(),
        "every row of the engine architecture '{HEADING}' links its subsystem spec, and these do not: {unlinked:?}"
    );
    assert!(
        linked > 0,
        "no row of the engine architecture '{HEADING}' links a subsystem spec"
    );
}

/// Which crates a `governs` entry of the Graph build row reaches outside that
/// row. A spelling the resolver normalizes (`./`, `..`) and a pattern whose
/// literal prefix stops above one crate directory each reach the crates they
/// would govern, which is what `headwater route` reports for a file there.
///
/// Watched failing two ways before it passed (#1288): with `foreign_crates`
/// narrowed to `engine/crates/<crate>/src/**` (the `check/tests/**` row went
/// red), and with `overlaps` replaced by a match of `src/lib.rs` alone (the
/// `check/src/main.rs` row went red once the `check/tests/**` row was out).
#[test]
fn a_governs_pattern_that_reaches_outside_its_row_is_foreign() {
    let row = vec!["graph".to_string()];
    let crates: BTreeSet<String> = ["check", "graph", "hash"]
        .into_iter()
        .map(str::to_string)
        .collect();
    let reach = |entry: &str| -> Vec<String> {
        patterns_of(entry)
            .iter()
            .flat_map(|pattern| foreign_crates(pattern, &row, &crates))
            .collect::<BTreeSet<String>>()
            .into_iter()
            .collect()
    };
    let cases: [(&str, &[&str]); 13] = [
        ("engine/crates/graph/src/**", &[]),
        ("engine/crates/check/tests/**", &["check"]),
        ("engine/crates/check/src/main.rs", &["check"]),
        ("engine/crates/hash/src/deep/mod.rs", &["hash"]),
        ("./engine/crates/graph/src/**", &[]),
        ("engine/crates/graph/tests/**", &[]),
        ("engine/crates/check/../graph/src/**", &[]),
        ("docs/spec/**", &[]),
        ("./engine/crates/check/src/**", &["check"]),
        ("engine/**", &["check", "hash"]),
        ("engine/crates/**", &["check", "hash"]),
        ("engine/crates/*/src/lib.rs", &["check", "hash"]),
        (
            "[engine/crates/graph/src/lib.rs, engine/crates/hash/src/lib.rs]",
            &["hash"],
        ),
    ];
    for (entry, expected) in cases {
        assert_eq!(
            reach(entry),
            expected,
            "the crates `{entry}` reaches outside its row"
        );
    }
}

/// A scratch path that is removed when this value is dropped, so a test that
/// panics leaves no tree in the temporary directory (#2164).
struct Scratch(std::path::PathBuf);

impl std::ops::Deref for Scratch {
    type Target = std::path::Path;
    fn deref(&self) -> &std::path::Path {
        &self.0
    }
}

impl AsRef<std::path::Path> for Scratch {
    fn as_ref(&self) -> &std::path::Path {
        &self.0
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// `governed_patterns` over a temporary spec file whose text is `text`. The
/// file name carries the pid, the thread id and a counter, because cargo runs
/// the cases of one target as threads of one process.
fn governed_patterns_of_text(text: &str) -> BTreeSet<String> {
    static SEQ: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let dir = Scratch(std::env::temp_dir().join(format!(
        "subsystem_map-governed_patterns-{}-{:?}-{}",
        std::process::id(),
        std::thread::current().id(),
        SEQ.fetch_add(1, std::sync::atomic::Ordering::SeqCst)
    )));
    std::fs::create_dir_all(&dir).expect("the temp dir is written");
    let spec = dir.join("spec.md");
    std::fs::write(&spec, text).expect("the temp spec is written");
    let governed = governed_patterns(&spec);
    std::fs::remove_dir_all(&dir).expect("the temp dir is removed");
    governed
}

/// A comment line or a blank line inside the `governs` list, or between the
/// keys of `relations:`, hides no entry. The engine reads the front matter as
/// YAML and binds every entry after either one, so a reader that stopped
/// there would pass a spec that governs a crate outside its row.
///
/// Watched failing before it passed (#1288, verify round 2): over the line
/// reader that `governs` replaced, which stopped at the comment line and
/// dropped the graph entry. With the loader, a comment and the graph entry in
/// the Taxonomy resolution spec turned the corpus case red, as it must.
#[test]
fn a_comment_or_a_blank_line_in_the_governs_list_hides_no_entry() {
    let cases = [
        (
            "a comment line",
            "---\nid: HW-SPEC-temp\nrelations:\n  governs:\n    - engine/crates/hash/src/**\n    # the graph crate as well\n    - engine/crates/graph/src/**\n---\n\n# Temp\n",
        ),
        (
            "a blank line",
            "---\nid: HW-SPEC-temp\nrelations:\n  governs:\n    - engine/crates/hash/src/**\n\n    - engine/crates/graph/src/**\n---\n\n# Temp\n",
        ),
        (
            "a blank line before the key",
            "---\nid: HW-SPEC-temp\nrelations:\n  traces_to:\n    - HW-SPEC-engine-architecture\n\n  governs:\n    - engine/crates/graph/src/**\n---\n\n# Temp\n",
        ),
    ];
    for (shape, text) in cases {
        let governed = governed_patterns_of_text(text);
        assert!(
            governed.contains("engine/crates/graph/src/**"),
            "with {shape} in `relations:`, governed_patterns does not hold engine/crates/graph/src/** (it holds {governed:?})"
        );
    }
}

/// The corpus case reads a spec's `governs` through `governed_patterns`, so a
/// spelling the resolver normalizes and a member of a list anchor each reach
/// the crate they would govern. The spec here is a temporary file written in
/// the shape `headwater new` writes, so the case holds the read path of the
/// corpus case and not a copy of it.
///
/// Watched failing before it passed (#1288): with `governed_patterns`
/// returning the raw entries and not calling `patterns_of`, it named the
/// unnormalized `./` entry and the list anchor.
#[test]
fn a_spec_read_through_governed_patterns_reaches_the_crates_it_names() {
    let governed = governed_patterns_of_text(
        "---\nid: HW-SPEC-temp\nrelations:\n  governs:\n    - ./engine/crates/check/src/**\n    - [engine/crates/graph/src/lib.rs, engine/crates/check/src/lib.rs]\n  traces_to:\n    - HW-SPEC-engine-architecture\n---\n\n# Temp\n",
    );
    let row = vec!["graph".to_string()];
    let crates: BTreeSet<String> = ["check", "graph", "hash"]
        .into_iter()
        .map(str::to_string)
        .collect();
    for pattern in [
        "engine/crates/check/src/**",
        "engine/crates/check/src/lib.rs",
    ] {
        assert!(
            governed.contains(pattern),
            "governed_patterns does not hold {pattern} (it holds {governed:?})"
        );
        assert_eq!(
            foreign_crates(pattern, &row, &crates),
            ["check"],
            "the crates `{pattern}` reaches outside its row"
        );
    }
}

/// A `governs` entry in the mapping form, `- to: <pattern>` or `- to: [a, b]`
/// with other keys beside `to`, binds its `to` as the engine binds it
/// (`target_of` in `engine/crates/graph/src/edges.rs`), and the other keys are
/// attributes that bind nothing. A mapping with no `to` binds nothing, because
/// the engine reports it and binds no edge. The `note` key comes before `to`,
/// so a reader that took the first value of the mapping reads `x`, which
/// reaches no crate. The mapping with no `to` comes first, so a reader that
/// stopped at the first entry that binds nothing would drop every entry after
/// it.
///
/// Watched failing before it passed (#1288 clause 8): over the reader that
/// read only a scalar or a list anchor, it panicked with "a `governs` entry is
/// a mapping". Watched failing again (verify round 1) with `filter_map`
/// changed to `map_while`, once the mapping with no `to` moved first.
#[test]
fn a_governs_entry_in_the_mapping_form_binds_its_to() {
    let governed = governed_patterns_of_text(
        "---\nid: HW-SPEC-temp\nrelations:\n  governs:\n    - note: a mapping with no to\n    - note: x\n      to: engine/crates/check/src/**\n    - note: x\n      to: [engine/crates/graph/src/lib.rs, engine/crates/hash/src/lib.rs]\n---\n\n# Temp\n",
    );
    for pattern in [
        "engine/crates/check/src/**",
        "engine/crates/graph/src/lib.rs",
        "engine/crates/hash/src/lib.rs",
    ] {
        assert!(
            governed.contains(pattern),
            "governed_patterns does not hold {pattern} (it holds {governed:?})"
        );
    }
    assert_eq!(
        governed.len(),
        3,
        "governed_patterns holds an entry that no `to` names: {governed:?}"
    );
    let row = vec!["graph".to_string(), "hash".to_string()];
    let crates: BTreeSet<String> = ["check", "graph", "hash"]
        .into_iter()
        .map(str::to_string)
        .collect();
    assert_eq!(
        foreign_crates("engine/crates/check/src/**", &row, &crates),
        ["check"],
        "the crates the mapping entry's `to` reaches outside its row"
    );
}

/// A `governs` whose value is one scalar, not a list, is one entry. The engine
/// reads a value that is not a sequence as one item, so a spec that wrote
/// `governs: engine/crates/check/src/**` governs that crate.
///
/// Watched failing before it passed (#1288 clause 8, mutant M1 of verify round
/// 3): with the non-list arm of `governs` returning no entry, the set was
/// empty.
#[test]
fn a_governs_that_is_one_scalar_is_one_entry() {
    let governed = governed_patterns_of_text(
        "---\nid: HW-SPEC-temp\nrelations:\n  governs: engine/crates/check/src/**\n---\n\n# Temp\n",
    );
    assert!(
        governed.contains("engine/crates/check/src/**"),
        "governed_patterns does not hold engine/crates/check/src/** (it holds {governed:?})"
    );
}

/// Every subsystem spec on the shelf, in a subdirectory too, is linked from
/// exactly one row. With the case above, no spec on the shelf claims a crate
/// the map does not give it.
#[test]
fn a_subsystem_spec_is_named_by_a_row() {
    let shelf = root().join("docs/subsystems");
    let mut linked: BTreeMap<String, usize> = BTreeMap::new();
    for row in spec_six_rows() {
        if let Some(link) = row.link {
            if let Some(file) = link.strip_prefix("../subsystems/") {
                *linked.entry(file.to_string()).or_default() += 1;
            }
        }
    }
    let mut specs = BTreeSet::new();
    specs_under(&shelf, "", &mut specs);
    for spec in &specs {
        let count = linked.get(spec).copied().unwrap_or(0);
        assert_eq!(
            count, 1,
            "docs/subsystems/{spec} is linked from {count} rows of the engine architecture '{HEADING}', not one"
        );
    }
}

/// The first `.rs` file, by sorted name, directly under `engine/crates/<krate>/src/`.
fn first_source_file(krate: &str) -> String {
    let dir = root().join(format!("engine/crates/{krate}/src"));
    let mut files: Vec<String> = std::fs::read_dir(&dir)
        .unwrap_or_else(|e| panic!("{}: {e}", dir.display()))
        .map(|entry| entry.expect("a directory entry reads").path())
        .filter(|path| path.is_file() && path.extension().is_some_and(|ext| ext == "rs"))
        .map(|path| {
            path.file_name()
                .expect("a file has a name")
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    files.sort();
    let first = files
        .first()
        .unwrap_or_else(|| panic!("{} holds no .rs file", dir.display()));
    format!("engine/crates/{krate}/src/{first}")
}

/// `headwater route` over one source file of each row names the row's spec as
/// a document that governs that file (#1288, Done-when 5).
///
/// It runs the built binary over this repository, one file per row: the first
/// `.rs` file by name under the `src/` of the row's first crate. A row with no
/// link fails `a_row_that_links_a_subsystem_spec_is_governed_by_it` and is
/// skipped here. Watched failing before it passed: with the Command surface
/// spec's `engine/crates/cli/src/**` misspelled, the message named
/// `engine/crates/cli/src/lib.rs` and the spec it did not reach.
#[test]
fn route_names_the_spec_of_each_row_for_a_file_of_its_crates() {
    let repository = root().canonicalize().expect("the repository root resolves");
    for row in spec_six_rows() {
        let Some(link) = row.link else { continue };
        let spec = format!(
            "docs/{}",
            link.strip_prefix("../").unwrap_or_else(|| panic!(
                "row {} links {link}, which is not on a sibling shelf of docs/spec",
                row.subsystem
            ))
        );
        let krate = row
            .crates
            .first()
            .unwrap_or_else(|| panic!("row {} names no crate", row.subsystem));
        let file = first_source_file(krate);
        let ran = std::process::Command::new(env!("CARGO_BIN_EXE_headwater"))
            .args(["route", "edit", &file, "--root"])
            .arg(&repository)
            .output()
            .expect("the binary runs");
        let out = String::from_utf8_lossy(&ran.stdout);
        assert!(
            ran.status.success(),
            "route over {file} exited {:?}: {}",
            ran.status.code(),
            String::from_utf8_lossy(&ran.stderr)
        );
        let named = out
            .find(&format!("{spec} ("))
            .unwrap_or_else(|| panic!("route over {file} does not name {spec}:\n{out}"));
        // The spec's own entry: its first line and the lines indented under
        // it, so a `governs` line of a later entry cannot answer for it.
        let entry: Vec<&str> = out[named..]
            .lines()
            .enumerate()
            .take_while(|(at, line)| *at == 0 || line.starts_with("    "))
            .map(|(_, line)| line)
            .collect();
        assert!(
            entry
                .iter()
                .any(|line| line.trim() == format!("governs {file}")),
            "route over {file} names {spec} but not as governing {file}:\n{out}"
        );
    }
}
