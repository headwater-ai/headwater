// SPDX-License-Identifier: Apache-2.0
//! [#2281](https://github.com/headwater-ai/headwater/issues/2281): a register
//! table, or a file of headed sections, splits into one document per entry
//! with its identifiers kept.
//!
//! # What this target holds
//!
//! Each case builds a scratch corpus over this repository's own taxonomy, as
//! `former_identifier.rs` does, and splits a register into documents of the
//! kind `requirement`, whose scheme is `HW-REQ-NNNN` and whose shelf takes a
//! claim for each identifier. The committed registers are under
//! `fixtures/split/`.
//!
//! The scratch corpus copies the package source rather than a published
//! artifact, so `headwater check --strict` reports one error about the pin
//! before any split. So each case compares the errors of a strict run before
//! and after the split, and holds that the split adds none.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn repository() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../..")
        .canonicalize()
        .expect("the repository root resolves")
}

fn fixture(name: &str) -> String {
    std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("fixtures/split")
            .join(name),
    )
    .expect("the fixture reads")
}

fn copy(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).expect("the directory is there");
    for entry in std::fs::read_dir(from).expect("the fixture directory reads") {
        let entry = entry.expect("the entry reads");
        let target = to.join(entry.file_name());
        match entry.file_type().expect("the file type reads").is_dir() {
            true => copy(&entry.path(), &target),
            false => {
                std::fs::copy(entry.path(), &target).expect("the fixture copies");
            }
        }
    }
}

/// Repoint `contents.bundles` in a scratch copy of the authored manifest, as
/// `former_identifier.rs` does and for the reason it states.
fn repoint_bundles(package: &Path) {
    let up = "../".repeat(headwater_resolve::package::PACKAGES.split('/').count() + 1);
    let manifest = package.join(headwater_resolve::package::MANIFEST);
    let text = std::fs::read_to_string(&manifest).expect("the scratch manifest reads");
    let from = "  bundles: ../../docs/taxonomies";
    assert!(text.contains(from), "the authored manifest states `{from}`");
    let to = format!("  bundles: {up}docs/taxonomies");
    std::fs::write(&manifest, text.replace(from, &to)).expect("the scratch manifest writes");
}

const NOW: &str = "2026-12-06";

/// The flags that map `fixtures/split/register.md`.
const TABLE: &[&str] = &[
    "--kind",
    "requirement",
    "--id",
    "ID",
    "--title",
    "Title",
    "--field",
    "Summary=summary",
    "--section",
    "Requirement",
    "--section",
    "Verification",
    "--now",
    NOW,
];

struct Root {
    at: PathBuf,
}

impl Root {
    fn new(label: &str, files: &[(&str, String)]) -> Root {
        let at = std::env::temp_dir().join(format!(
            "headwater-cli-split-{}-{label}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&at);
        std::fs::create_dir_all(&at).expect("the root is made");
        let repository = repository();
        copy(
            &repository.join("taxonomy-source/headwater-standard"),
            &at.join(".headwater/packages/headwater-standard"),
        );
        repoint_bundles(&at.join(".headwater/packages/headwater-standard"));
        copy(
            &repository.join("docs/taxonomies"),
            &at.join("docs/taxonomies"),
        );
        for name in ["taxonomy.yml", "overlay.yml"] {
            std::fs::copy(
                repository.join(".headwater").join(name),
                at.join(".headwater").join(name),
            )
            .expect("the declaration copies");
        }
        let root = Root { at };
        for (path, text) in files {
            root.write(path, text);
        }
        let resolved = root.run(&["taxonomy", "resolve"]);
        assert_eq!(
            resolved.status.code(),
            Some(0),
            "the fixture resolves\n{}",
            String::from_utf8_lossy(&resolved.stderr)
        );
        root
    }

    fn write(&self, path: &str, text: &str) {
        let path = self.at.join(path);
        std::fs::create_dir_all(path.parent().expect("it has a parent"))
            .expect("the shelf is made");
        std::fs::write(&path, text).expect("the file writes");
    }

    fn run(&self, arguments: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_headwater"))
            .args(arguments)
            .arg("--root")
            .arg(&self.at)
            .output()
            .expect("the binary runs")
    }

    fn split(&self, file: &str, flags: &[&str], extra: &[&str]) -> Output {
        let mut arguments = vec!["split", file];
        arguments.extend_from_slice(flags);
        arguments.extend_from_slice(extra);
        self.run(&arguments)
    }

    /// Every file under the root but the taxonomy sources, with its bytes.
    fn tree(&self) -> BTreeMap<String, Vec<u8>> {
        fn walk(root: &Path, at: &Path, out: &mut BTreeMap<String, Vec<u8>>) {
            for entry in std::fs::read_dir(at).expect("the directory reads") {
                let entry = entry.expect("the entry reads");
                let path = entry.path();
                let relative = path
                    .strip_prefix(root)
                    .expect("under the root")
                    .to_string_lossy()
                    .replace('\\', "/");
                // The check cache is the strict run's own, and no split writes it.
                if relative.starts_with(".headwater/packages")
                    || relative.starts_with(".headwater/cache")
                    || relative.starts_with("docs/taxonomies")
                {
                    continue;
                }
                match entry.file_type().expect("the type reads").is_dir() {
                    true => {
                        out.insert(format!("{relative}/"), Vec::new());
                        walk(root, &path, out);
                    }
                    false => {
                        out.insert(relative, std::fs::read(&path).expect("the file reads"));
                    }
                }
            }
        }
        let mut out = BTreeMap::new();
        walk(&self.at, &self.at, &mut out);
        out
    }

    /// The documents on the requirement shelf.
    fn requirements(&self) -> Vec<String> {
        let mut out: Vec<String> = self
            .tree()
            .into_keys()
            .filter(|path| path.starts_with("docs/requirements/") && path.ends_with(".md"))
            .collect();
        out.sort();
        out
    }

    fn read(&self, path: &str) -> String {
        std::fs::read_to_string(self.at.join(path)).expect("the file reads")
    }

    /// The lines of a strict run that open an error finding.
    fn errors(&self) -> Vec<String> {
        let checked = self.run(&["check", "--strict"]);
        let stdout = String::from_utf8_lossy(&checked.stdout);
        // The comparison is worth something only over a run that reported, and
        // the pin error of the scratch corpus is the one every run carries.
        assert!(
            stdout.contains("taxonomy.pin.diverged"),
            "the strict run reported its findings\n{}",
            text(&checked)
        );
        let errors: Vec<String> = stdout
            .lines()
            .filter(|line| line.trim_end().ends_with("✗ error"))
            .map(|line| line.trim().to_string())
            .collect();
        assert!(
            !errors
                .iter()
                .any(|line| line.starts_with("docs/requirements")),
            "no split document carries an error: {errors:?}"
        );
        errors
    }
}

impl Drop for Root {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.at);
    }
}

fn text(output: &Output) -> String {
    format!(
        "status {:?}\nstdout:\n{}\nstderr:\n{}",
        output.status.code(),
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    )
}

/// The decisive case. A dry run writes nothing, `--write` writes exactly one
/// document per row, every row identifier resolves to a different new file,
/// the off-scheme one through `former_ids`, the split adds no error, a second
/// `--write` writes nothing, and a ragged row refuses with the tree unchanged.
#[test]
fn a_table_splits_into_one_document_per_row_and_every_row_identifier_resolves() {
    let root = Root::new("table", &[("register.md", fixture("register.md"))]);
    let before = root.tree();
    let errors = root.errors();

    let planned = root.split("register.md", TABLE, &[]);
    assert_eq!(planned.status.code(), Some(0), "{}", text(&planned));
    assert!(
        String::from_utf8_lossy(&planned.stdout).contains("5 documents to write"),
        "{}",
        text(&planned)
    );
    assert_eq!(root.tree(), before, "a dry run writes nothing");

    let written = root.split("register.md", TABLE, &["--write"]);
    assert_eq!(written.status.code(), Some(0), "{}", text(&written));
    let documents = root.requirements();
    assert_eq!(documents.len(), 5, "{documents:?}");
    assert_eq!(
        root.read("register.md"),
        fixture("register.md"),
        "the register is never changed"
    );

    let mut named = Vec::new();
    for id in [
        "HW-REQ-0001",
        "HW-REQ-0002",
        "PUMP-7",
        "HW-REQ-0004",
        "HW-REQ-0005",
    ] {
        let explained = root.run(&["explain", id]);
        assert_eq!(
            explained.status.code(),
            Some(0),
            "{id}\n{}",
            text(&explained)
        );
        let stdout = String::from_utf8_lossy(&explained.stdout).to_string();
        let path = documents
            .iter()
            .find(|path| stdout.contains(path.as_str()))
            .unwrap_or_else(|| panic!("`explain {id}` names a new document\n{stdout}"))
            .clone();
        named.push(path);
    }
    named.sort();
    named.dedup();
    assert_eq!(
        named.len(),
        5,
        "each row identifier names a different file: {named:?}"
    );

    let fault = root.read("docs/requirements/0006-the-pump-reports-a-fault.md");
    assert!(fault.starts_with("---\nid: HW-REQ-0006\n"), "{fault}");
    assert!(fault.contains("former_ids:\n  - \"PUMP-7\"\n"), "{fault}");
    assert!(
        fault.contains("summary: \"The pump tells the operator about a fault.\"\n"),
        "{fault}"
    );
    assert!(
        fault.contains("## Requirement\n\nThe pump raises an alarm when its motor overheats.\n"),
        "{fault}"
    );
    assert!(
        fault.contains("## Verification\n\nHeat the motor sensor and read the alarm.\n"),
        "{fault}"
    );
    let escaped = root.read("docs/requirements/0004-the-pump-runs-or-rests.md");
    assert!(
        escaped.contains("title: \"The pump runs | or rests\"\n"),
        "{escaped}"
    );
    for id in [
        "HW-REQ-0001",
        "HW-REQ-0002",
        "HW-REQ-0004",
        "HW-REQ-0005",
        "HW-REQ-0006",
    ] {
        let claim = root.read(&format!(".headwater/ids/requirement_id/{id}"));
        assert!(
            claim.contains("docs/requirements/"),
            "the claim of {id} names its document: {claim}"
        );
    }
    assert_eq!(root.errors(), errors, "the split adds no error");

    let after = root.tree();
    let again = root.split("register.md", TABLE, &["--write"]);
    assert_eq!(again.status.code(), Some(0), "{}", text(&again));
    assert!(
        String::from_utf8_lossy(&again.stdout).contains("Nothing to write"),
        "{}",
        text(&again)
    );
    assert_eq!(root.tree(), after, "a second --write writes nothing");

    let ragged = Root::new(
        "ragged",
        &[("register-ragged.md", fixture("register-ragged.md"))],
    );
    let before = ragged.tree();
    let refused = ragged.split("register-ragged.md", TABLE, &["--write"]);
    assert_eq!(refused.status.code(), Some(1), "{}", text(&refused));
    assert!(
        String::from_utf8_lossy(&refused.stderr)
            .contains("register-ragged.md:6: this row has 4 cells and the header has 5"),
        "{}",
        text(&refused)
    );
    assert_eq!(
        ragged.tree(),
        before,
        "a refused split leaves the tree byte for byte as it was"
    );
}

/// Each heading at the level is one document, and its body is the section's
/// bytes without the heading line. The off-scheme heading identifier resolves
/// through `former_ids`, and a heading inside a fence opens no entry.
#[test]
fn a_file_of_headed_blocks_splits_into_one_document_per_heading_with_its_bytes() {
    let root = Root::new("blocks", &[("blocks.md", fixture("blocks.md"))]);
    let errors = root.errors();
    let flags = [
        "--kind",
        "requirement",
        "--heading",
        "2",
        "--heading-id",
        "--now",
        NOW,
    ];
    let written = root.split("blocks.md", &flags, &["--write"]);
    assert_eq!(written.status.code(), Some(0), "{}", text(&written));
    assert_eq!(root.requirements().len(), 3, "{:?}", root.requirements());

    let source = fixture("blocks.md");
    let sections = [
        (
            "docs/requirements/0001-the-pump-starts-on-demand.md",
            "## HW-REQ-0001 The pump starts on demand\n",
            "## PUMP-2",
        ),
        (
            "docs/requirements/0004-the-pump-stops-at-low-level.md",
            "## PUMP-2: The pump stops at low level\n",
            "## HW-REQ-0003",
        ),
        (
            "docs/requirements/0003-the-pump-reports-a-fault.md",
            "## HW-REQ-0003 The pump reports a fault\n",
            "",
        ),
    ];
    for (path, heading, next) in sections {
        let from = source.find(heading).expect("the heading is in the source") + heading.len();
        let to = match next {
            "" => source.len(),
            next => source
                .find(next)
                .expect("the next heading is in the source"),
        };
        let bytes = &source[from..to];
        let document = root.read(path);
        let body = document
            .splitn(3, "---\n")
            .nth(2)
            .unwrap_or_else(|| panic!("{path} has front matter"));
        assert!(
            body.starts_with(bytes),
            "{path}: the body opens with the section's bytes\n{body}"
        );
    }
    let explained = root.run(&["explain", "PUMP-2"]);
    assert!(
        String::from_utf8_lossy(&explained.stdout)
            .contains("docs/requirements/0004-the-pump-stops-at-low-level.md"),
        "{}",
        text(&explained)
    );
    assert_eq!(root.errors(), errors, "the split adds no error");

    let after = root.tree();
    let again = root.split("blocks.md", &flags, &["--write"]);
    assert_eq!(again.status.code(), Some(0), "{}", text(&again));
    assert_eq!(root.tree(), after, "a second --write writes nothing");
}

/// With no identifier column, `--mint` takes one value per entry from one
/// reconcile, above every value the corpus already spends, with one claim each.
/// Without it, every row is refused by its line.
#[test]
fn a_register_with_no_identifiers_mints_one_value_per_entry_through_the_claim_store() {
    let register = "| Title | Summary |\n|---|---|\n| The first need | One. |\n| The second need | Two. |\n| The third need | Three. |\n";
    let spent = "---\nid: HW-REQ-0007\nstatus: draft\nstatus_since: 2026-12-06\nsummary: \"A requirement already here.\"\nlast_verified: 2026-12-06\ntitle: \"Already here\"\n---\n\n# Already here\n\n## Context\n\nA fixture.\n\n## Requirement\n\nA fixture.\n\n## Verification\n\nA fixture.\n";
    let root = Root::new(
        "mint",
        &[
            ("register.md", register.to_string()),
            ("docs/requirements/0007-already-here.md", spent.to_string()),
            (
                ".headwater/ids/requirement_id/HW-REQ-0007",
                "docs/requirements/0007-already-here.md\n".to_string(),
            ),
        ],
    );
    let flags = [
        "--kind",
        "requirement",
        "--title",
        "Title",
        "--field",
        "Summary=summary",
        "--now",
        NOW,
    ];

    let before = root.tree();
    let refused = root.split("register.md", &flags, &["--write"]);
    assert_eq!(refused.status.code(), Some(1), "{}", text(&refused));
    let stderr = String::from_utf8_lossy(&refused.stderr).to_string();
    for line in [3, 4, 5] {
        assert!(
            stderr.contains(&format!(
                "register.md:{line}: this entry carries no identifier"
            )),
            "{stderr}"
        );
    }
    assert_eq!(root.tree(), before);

    let written = root.split("register.md", &flags, &["--mint", "--write"]);
    assert_eq!(written.status.code(), Some(0), "{}", text(&written));
    for (seq, slug) in [
        (8, "the-first-need"),
        (9, "the-second-need"),
        (10, "the-third-need"),
    ] {
        let id = format!("HW-REQ-{seq:04}");
        let path = format!("docs/requirements/{seq:04}-{slug}.md");
        assert!(
            root.read(&path).starts_with(&format!("---\nid: {id}\n")),
            "{path}"
        );
        let claim = root.read(&format!(".headwater/ids/requirement_id/{id}"));
        assert!(!claim.trim().is_empty(), "a claim is never empty");
        assert!(claim.contains(&path), "{claim}");
    }

    let after = root.tree();
    let again = root.split("register.md", &flags, &["--mint", "--write"]);
    assert_eq!(again.status.code(), Some(0), "{}", text(&again));
    assert_eq!(root.tree(), after, "a second minting run writes nothing");
}

/// An identifier two rows carry, and a target that already holds other bytes,
/// are each refused by line, and nothing is written.
#[test]
fn a_duplicate_identifier_and_a_taken_target_are_refused_by_line() {
    let register = "| ID | Title | Summary | Requirement | Verification |\n|---|---|---|---|---|\n| HW-REQ-0001 | One | One. | One. | One. |\n| HW-REQ-0001 | Two | Two. | Two. | Two. |\n| HW-REQ-0003 | Three | Three. | Three. | Three. |\n";
    let root = Root::new(
        "duplicate",
        &[
            ("register.md", register.to_string()),
            (
                "docs/requirements/0003-three.md",
                "somebody else's file\n".to_string(),
            ),
        ],
    );
    let before = root.tree();
    let refused = root.split("register.md", TABLE, &["--write"]);
    assert_eq!(refused.status.code(), Some(1), "{}", text(&refused));
    let stderr = String::from_utf8_lossy(&refused.stderr).to_string();
    assert!(
        stderr.contains("register.md:4: the identifier `HW-REQ-0001` is carried by line 3 too"),
        "{stderr}"
    );
    assert!(
        stderr.contains("register.md:5: docs/requirements/0003-three.md already holds other bytes"),
        "{stderr}"
    );
    assert_eq!(root.tree(), before);
}

/// Two `--field` flags that name one facet are refused before anything is
/// written, whether two columns or one column twice map to it. Before #2385
/// the document held the facet's key twice, the run exited 0, and the next
/// check could not read the document.
///
/// The second register maps two columns to two facets, so the refusal is the
/// repeat's and not the second flag's.
#[test]
fn two_fields_that_map_to_one_facet_are_refused_and_nothing_is_written() {
    let register =
        "| ID | Title | Short | Long | Requirement | Verification |\n|---|---|---|---|---|---|\n| HW-REQ-0001 | One | Same. | Same. | One. | One. |\n| HW-REQ-0002 | Two | Short. | Long. | Two. | Two. |\n";
    let root = Root::new("one-facet", &[("register.md", register.to_string())]);
    let flags = |first: &'static str, second: &'static str| {
        let mut flags: Vec<&str> = TABLE
            .iter()
            .copied()
            .filter(|flag| !matches!(*flag, "--field" | "Summary=summary"))
            .collect();
        flags.extend(["--field", first, "--field", second]);
        flags
    };
    let before = root.tree();
    for (first, second, named) in [
        // `headwater new` writes `summary` and it does not write `owner`, and
        // the key was doubled on both routes.
        (
            "Short=summary",
            "Long=summary",
            "`--field Short=summary` and `--field Long=summary` both map to the facet `summary`",
        ),
        (
            "Short=owner",
            "Long=owner",
            "`--field Short=owner` and `--field Long=owner` both map to the facet `owner`",
        ),
        (
            "Short=summary",
            "Short=summary",
            "`--field Short=summary` and `--field Short=summary` both map to the facet `summary`",
        ),
    ] {
        let mut asked = flags(first, second);
        if first.split('=').next() == second.split('=').next() {
            asked.extend(["--section", "Long"]);
        }
        for extra in [&["--write"][..], &[]] {
            let refused = root.split("register.md", &asked, extra);
            assert_eq!(refused.status.code(), Some(1), "{}", text(&refused));
            let stderr = String::from_utf8_lossy(&refused.stderr).to_string();
            assert!(stderr.contains(named), "{stderr}");
            assert_eq!(root.tree(), before);
        }
    }

    // A repeat with another field between, so that a reader of the field
    // before alone does not see it.
    let mut apart = flags("Short=summary", "Long=owner");
    apart.extend(["--field", "Short=summary"]);
    let refused = root.split("register.md", &apart, &["--write"]);
    assert_eq!(refused.status.code(), Some(1), "{}", text(&refused));
    let stderr = String::from_utf8_lossy(&refused.stderr).to_string();
    assert!(
        stderr.contains(
            "`--field Short=summary` and `--field Short=summary` both map to the facet `summary`"
        ),
        "{stderr}"
    );
    assert_eq!(root.tree(), before);

    let written = root.split(
        "register.md",
        &flags("Short=summary", "Long=owner"),
        &["--write"],
    );
    assert_eq!(written.status.code(), Some(0), "{}", text(&written));
    let two = root.read("docs/requirements/0002-two.md");
    assert!(two.contains("summary: \"Short.\""), "{two}");
    assert!(two.contains("owner: \"Long.\""), "{two}");
}

/// A write that stops part way leaves nothing. The last target is a directory,
/// so its create fails after every claim and four documents are on disk, and
/// the run removes all nine.
#[test]
fn a_split_whose_write_stops_part_way_leaves_nothing() {
    let root = Root::new("stops", &[("register.md", fixture("register.md"))]);
    std::fs::create_dir_all(
        root.at
            .join("docs/requirements/0005-the-pump-logs-each-start.md"),
    )
    .expect("a directory in the way");
    let before = root.tree();
    let stopped = root.split("register.md", TABLE, &["--write"]);
    assert_eq!(stopped.status.code(), Some(1), "{}", text(&stopped));
    let stderr = String::from_utf8_lossy(&stopped.stderr).to_string();
    assert!(
        stderr.contains("the 9 files this run had created were removed, so the tree is as it was"),
        "{stderr}"
    );
    assert_eq!(root.tree(), before, "nothing the run created stays");
}

/// The trial's two shapes at their size: a table of 1,900 rows and a file of
/// 523 headed blocks write exactly that many documents, and the split adds no
/// error to a strict run.
#[test]
fn a_register_of_1900_rows_and_a_file_of_523_blocks_split_whole() {
    let mut table = String::from(
        "| ID | Title | Summary | Requirement | Verification |\n|---|---|---|---|---|\n",
    );
    for n in 1..=1900 {
        table.push_str(&format!(
            "| HW-REQ-{n:04} | Requirement number {n} | Requirement {n} holds. | The unit meets need {n}. | Test need {n}. |\n"
        ));
    }
    let root = Root::new("scale-table", &[("register.md", table)]);
    let errors = root.errors();
    let written = root.split("register.md", TABLE, &["--write"]);
    assert_eq!(written.status.code(), Some(0), "{}", text(&written));
    assert_eq!(root.requirements().len(), 1900);
    assert_eq!(
        root.errors(),
        errors,
        "the split of 1,900 rows adds no error"
    );

    let mut blocks = String::from("# Register\n\n");
    for n in 1..=523 {
        blocks.push_str(&format!(
            "## HW-REQ-{n:04} Block number {n}\n\nThe unit meets need {n}.\n\n"
        ));
    }
    let root = Root::new("scale-blocks", &[("blocks.md", blocks)]);
    let errors = root.errors();
    let flags = [
        "--kind",
        "requirement",
        "--heading",
        "2",
        "--heading-id",
        "--now",
        NOW,
    ];
    let written = root.split("blocks.md", &flags, &["--write"]);
    assert_eq!(written.status.code(), Some(0), "{}", text(&written));
    assert_eq!(root.requirements().len(), 523);
    assert_eq!(
        root.errors(),
        errors,
        "the split of 523 blocks adds no error"
    );
}

/// The round trip. A `shelf_sections` projection over the split shelf writes
/// one section for each former row, and `headwater generate --check` holds it.
#[test]
fn a_shelf_sections_projection_rebuilds_the_register_from_the_split_documents() {
    let root = Root::new("round-trip", &[("register.md", fixture("register.md"))]);
    let overlay = root.read(".headwater/overlay.yml");
    let from = "\n  projections:\n";
    assert!(overlay.contains(from), "the overlay declares projections");
    root.write(
        ".headwater/overlay.yml",
        &overlay.replacen(
            from,
            "\n  projections:\n    - kind: shelf_sections\n      for: [verified_requirements]\n      output: docs/registers/requirements.md\n",
            1,
        ),
    );
    let resolved = root.run(&["taxonomy", "resolve"]);
    assert_eq!(resolved.status.code(), Some(0), "{}", text(&resolved));
    let written = root.split("register.md", TABLE, &["--write"]);
    assert_eq!(written.status.code(), Some(0), "{}", text(&written));

    let generated = root.run(&["generate"]);
    assert_eq!(generated.status.code(), Some(0), "{}", text(&generated));
    let page = root.read("docs/registers/requirements.md");
    let sections: Vec<&str> = page
        .lines()
        .filter(|line| line.starts_with("## "))
        .collect();
    assert_eq!(sections.len(), 5, "one section for each former row\n{page}");
    for title in [
        "The pump starts on demand",
        "The pump stops at low level",
        "The pump reports a fault",
        "The pump runs | or rests",
        "The pump logs each start",
    ] {
        assert!(
            sections.iter().any(|line| line.contains(title)),
            "{title}\n{page}"
        );
    }
    let held = root.run(&["generate", "--check"]);
    assert_eq!(held.status.code(), Some(0), "{}", text(&held));

    // The page is derived, not a snapshot: a retitled document makes it stale.
    let retitled = root
        .requirements()
        .into_iter()
        .find(|path| root.read(path).contains("The pump logs each start"))
        .expect("a document holds the last row");
    let edited = root
        .read(&retitled)
        .replace("The pump logs each start", "The pump logs every start");
    root.write(&retitled, &edited);
    let stale = root.run(&["generate", "--check"]);
    assert_ne!(
        stale.status.code(),
        Some(0),
        "a retitled document leaves the register page stale\n{}",
        text(&stale)
    );
}

/// `split` names no value for a facet the shelf path binds to a folder, so it
/// refuses every entry of such a shelf rather than writing the placeholder as
/// a literal folder, where no shelf reads the document (#2358). `new` takes
/// the folder from `--facet`, and `split` has no such flag.
#[test]
fn a_shelf_that_binds_a_folder_is_refused_and_no_placeholder_folder_is_written() {
    let root = Root::new("bound", &[("register.md", fixture("register.md"))]);
    let overlay = root.read(".headwater/overlay.yml");
    let path = "  shelves.verified_requirements.path: docs/requirements/**\n";
    assert!(
        overlay.contains(path),
        "the overlay overrides the shelf path"
    );
    root.write(
        ".headwater/overlay.yml",
        &overlay
            .replacen(
                path,
                "  shelves.verified_requirements.path: docs/requirements/{zone}/**\n",
                1,
            )
            .replacen(
                "\nadd:\n",
                "\nadd:\n  facets.zone:\n    type: string\n    required: false\n    volatility: stable\n",
                1,
            ),
    );
    let resolved = root.run(&["taxonomy", "resolve"]);
    assert_eq!(resolved.status.code(), Some(0), "{}", text(&resolved));

    let before = root.tree();
    let refused = root.split("register.md", TABLE, &["--write"]);
    assert_eq!(refused.status.code(), Some(1), "{}", text(&refused));
    let stderr = String::from_utf8_lossy(&refused.stderr).to_string();
    assert!(
        stderr.contains("`split` names no folder for an entry")
            && !stderr.contains("Name the folder with"),
        "{stderr}"
    );
    assert_eq!(root.tree(), before);
}

/// A shelf with a glob before its last glob, as an adopter keeps
/// `docs/specifications/<name>/technical.md` (#2457), with its own kind,
/// declared as `new_into_a_folder.rs` declares it.
const SPEC_SHELF: &str = "
  identifier_schemes.spec_doc_id: {pattern: \"{namespace}-SPC-{seq:04d}\", namespace: HW, allocation: reconcile-first}

  kinds.spec_doc:
    is_a: governed_document
    purpose: rationale
    voice: declarative
    lifecycle: standard
    language: ste_house
    identifier: {scheme: spec_doc_id}

  shelves.spec_docs:
    title: The specifications
    path: docs/specifications/*/*.md
    homogeneous: true
    kind: spec_doc
";

/// One specification cut into its parts, one part to a `##` heading.
const SPEC_REGISTER: &str = "# The pump specification

## Technical

The pump starts within 2 s of a demand signal.

## Functional

The pump keeps the sump below the high mark.
";

const SPEC_FLAGS: &[&str] = &[
    "--kind",
    "spec_doc",
    "--heading",
    "2",
    "--mint",
    "--drafted-by",
    "t",
    "--now",
    NOW,
];

/// A scratch corpus with the specification shelf added and resolved.
fn spec_root(label: &str) -> Root {
    shelf_root(label, SPEC_SHELF)
}

/// A scratch corpus with the specification register and `declared` added
/// under the overlay's `add:`, resolved.
fn shelf_root(label: &str, declared: &str) -> Root {
    let root = Root::new(label, &[("spec.md", SPEC_REGISTER.to_string())]);
    let overlay = root.read(".headwater/overlay.yml");
    assert!(
        overlay.contains("\nadd:\n"),
        "the overlay has an `add:` block"
    );
    root.write(
        ".headwater/overlay.yml",
        &overlay.replacen("\nadd:\n", &format!("\nadd:\n{declared}\n"), 1),
    );
    let resolved = root.run(&["taxonomy", "resolve"]);
    assert_eq!(resolved.status.code(), Some(0), "{}", text(&resolved));
    root
}

/// The documents on the specification shelf.
fn specifications(root: &Root) -> Vec<String> {
    root.tree()
        .into_keys()
        .filter(|path| path.starts_with("docs/specifications/") && path.ends_with(".md"))
        .collect()
}

/// `split --directory docs/specifications/alpha` onto a
/// `docs/specifications/*/*.md` shelf writes each entry at `alpha/<slug>.md`,
/// and without the flag it refuses with a flag that `split --help` lists
/// (#2495). A directory that the pattern does not match is refused, and
/// nothing is written.
#[test]
fn a_directory_places_every_entry_on_a_shelf_with_a_glob_before_a_glob() {
    let root = spec_root("directory");
    let errors = root.errors();
    let before = root.tree();

    // Without the flag: refused, and every flag the refusal names is one
    // that `split` accepts.
    let refused = root.split("spec.md", SPEC_FLAGS, &["--write"]);
    assert_eq!(refused.status.code(), Some(1), "{}", text(&refused));
    assert_eq!(root.tree(), before, "a refused split writes nothing");
    let stderr = String::from_utf8_lossy(&refused.stderr).to_string();
    let help = root.run(&["split", "--help"]);
    assert_eq!(help.status.code(), Some(0), "{}", text(&help));
    let help = String::from_utf8_lossy(&help.stdout).to_string();
    let named: Vec<&str> = stderr
        .split(|c: char| !(c.is_ascii_alphanumeric() || c == '-'))
        .filter(|word| word.starts_with("--") && word.len() > 2)
        .collect();
    assert!(
        named.contains(&"--directory"),
        "the refusal names the flag that places the entries\n{stderr}"
    );
    for flag in named {
        assert!(
            help.contains(flag),
            "the refusal names `{flag}`, which `split --help` does not list\n{stderr}"
        );
    }

    // A directory the pattern does not match: refused, nothing written.
    let deeper = root.split(
        "spec.md",
        SPEC_FLAGS,
        &["--directory", "docs/specifications/alpha/deeper", "--write"],
    );
    assert_eq!(deeper.status.code(), Some(1), "{}", text(&deeper));
    assert!(
        String::from_utf8_lossy(&deeper.stderr).contains("is not a path the pattern matches"),
        "{}",
        text(&deeper)
    );
    assert_eq!(root.tree(), before, "a refused split writes nothing");

    // With the flag: each entry at `alpha/<slug>.md`, and no new error.
    let written = root.split(
        "spec.md",
        SPEC_FLAGS,
        &["--directory", "docs/specifications/alpha", "--write"],
    );
    assert_eq!(written.status.code(), Some(0), "{}", text(&written));
    assert_eq!(
        specifications(&root),
        [
            "docs/specifications/alpha/functional.md",
            "docs/specifications/alpha/technical.md",
        ],
        "{}",
        text(&written)
    );
    let after = root.errors();
    assert!(
        !after
            .iter()
            .any(|line| line.starts_with("docs/specifications")),
        "no split document carries an error: {after:?}"
    );
    assert_eq!(after, errors, "the split adds no error");
}

/// A minted entry is already split when a document of the kind ends in its
/// slug. With `--directory`, only a document in that directory counts, so the
/// same register split into a second directory writes both parts there, and a
/// second run into the first writes nothing (#2495).
#[test]
fn a_split_into_a_second_directory_is_not_a_second_run() {
    let root = spec_root("second-directory");
    let alpha = root.split(
        "spec.md",
        SPEC_FLAGS,
        &["--directory", "docs/specifications/alpha", "--write"],
    );
    assert_eq!(alpha.status.code(), Some(0), "{}", text(&alpha));

    let beta = root.split(
        "spec.md",
        SPEC_FLAGS,
        &["--directory", "docs/specifications/beta", "--write"],
    );
    assert_eq!(beta.status.code(), Some(0), "{}", text(&beta));
    assert!(
        !String::from_utf8_lossy(&beta.stdout).contains("(already split"),
        "{}",
        text(&beta)
    );
    assert_eq!(
        specifications(&root),
        [
            "docs/specifications/alpha/functional.md",
            "docs/specifications/alpha/technical.md",
            "docs/specifications/beta/functional.md",
            "docs/specifications/beta/technical.md",
        ],
        "{}",
        text(&beta)
    );

    let after = root.tree();
    let again = root.split(
        "spec.md",
        SPEC_FLAGS,
        &["--directory", "docs/specifications/alpha", "--write"],
    );
    assert_eq!(again.status.code(), Some(0), "{}", text(&again));
    assert_eq!(
        root.tree(),
        after,
        "a second run into one directory writes nothing"
    );
}

/// One kind on two shelves.
const TWO_SHELVES: &str = "
  identifier_schemes.component_doc_id: {pattern: \"{namespace}-CMP-{seq:04d}\", namespace: HW, allocation: reconcile-first}

  kinds.component_doc:
    is_a: governed_document
    purpose: rationale
    voice: declarative
    lifecycle: standard
    language: ste_house
    identifier: {scheme: component_doc_id}

  shelves.component_a:
    title: The first component
    path: docs/component-a/**
    homogeneous: true
    kind: component_doc

  shelves.component_b:
    title: The second component
    path: docs/component-b/**
    homogeneous: true
    kind: component_doc
";

/// `split` has no `--shelf`, so its refusal of a kind on two shelves names the
/// shelves and gives the flag only as part of a `headwater new` command
/// (#2349).
#[test]
fn a_kind_on_two_shelves_is_refused_without_offering_a_flag_split_does_not_take() {
    let root = shelf_root("two-shelves", TWO_SHELVES);
    let before = root.tree();
    let mut flags = SPEC_FLAGS.to_vec();
    flags[1] = "component_doc";
    let refused = root.split("spec.md", &flags, &["--write"]);
    assert_eq!(refused.status.code(), Some(1), "{}", text(&refused));
    let stderr = String::from_utf8_lossy(&refused.stderr).to_string();
    for named in [
        "`component_a`",
        "`component_b`",
        "`headwater split` takes a kind with one shelf",
        "`headwater new component_doc --shelf <name>`",
    ] {
        assert!(stderr.contains(named), "{named}: {}", text(&refused));
    }
    assert_eq!(
        stderr.matches("--shelf").count(),
        1,
        "the flag is named only in the `headwater new` command: {}",
        text(&refused)
    );
    assert_eq!(root.tree(), before, "a refused split writes nothing");
}

/// Three shelves besides the specification shelf: a glob last, a fixed file
/// name after a glob, and one file. Each has a kind of its own, because a
/// kind on two shelves is refused before any placement is read.
const OTHER_SHELVES: &str = "
  identifier_schemes.standard_doc_id: {pattern: \"{namespace}-STD-{seq:04d}\", namespace: HW, allocation: reconcile-first}
  identifier_schemes.module_doc_id: {pattern: \"{namespace}-MOD-{seq:04d}\", namespace: HW, allocation: reconcile-first}
  identifier_schemes.index_doc_id: {pattern: \"{namespace}-IDX-{seq:04d}\", namespace: HW, allocation: reconcile-first}

  kinds.standard_doc:
    is_a: governed_document
    purpose: rationale
    voice: declarative
    lifecycle: standard
    language: ste_house
    identifier: {scheme: standard_doc_id}

  kinds.module_doc:
    is_a: governed_document
    purpose: rationale
    voice: declarative
    lifecycle: standard
    language: ste_house
    identifier: {scheme: module_doc_id}

  kinds.index_doc:
    is_a: governed_document
    purpose: rationale
    voice: declarative
    lifecycle: standard
    language: ste_house
    identifier: {scheme: index_doc_id}

  shelves.standard_docs:
    title: The standards
    path: docs/standards/**
    homogeneous: true
    kind: standard_doc

  shelves.module_docs:
    title: The modules
    path: docs/modules/*/README.md
    homogeneous: true
    kind: module_doc

  shelves.index_docs:
    title: The index
    path: docs/INDEX.md
    homogeneous: true
    kind: index_doc
";

/// `--directory` is optional where the last segment is a glob and must sit
/// under the shelf's folder there, puts every entry on one path where the
/// shelf fixes the file name, and is refused where the shelf is one file
/// (#2495). Each refusal writes nothing.
#[test]
fn a_directory_is_taken_where_the_shelf_leaves_it_open_and_refused_elsewhere() {
    let root = shelf_root("directory-shelves", OTHER_SHELVES);
    let before = root.tree();
    let flags = |kind: &'static str| -> Vec<&'static str> {
        let mut flags = SPEC_FLAGS.to_vec();
        flags[1] = kind;
        flags
    };
    let stderr = |output: &Output| String::from_utf8_lossy(&output.stderr).to_string();

    // A glob last: a directory off the shelf's folder is refused.
    let off = root.split(
        "spec.md",
        &flags("standard_doc"),
        &["--directory", "docs/elsewhere", "--write"],
    );
    assert_eq!(off.status.code(), Some(1), "{}", text(&off));
    assert!(
        stderr(&off).contains("docs/elsewhere is not `docs/standards` or a directory under it"),
        "{}",
        text(&off)
    );
    assert_eq!(root.tree(), before, "a refused split writes nothing");

    // A fixed file name after a glob: the second entry is refused by line.
    let one_path = root.split(
        "spec.md",
        &flags("module_doc"),
        &["--directory", "docs/modules/pump", "--write"],
    );
    assert_eq!(one_path.status.code(), Some(1), "{}", text(&one_path));
    assert!(
        stderr(&one_path).contains(
            "spec.md:7: this entry would be written to docs/modules/pump/README.md, which \
             line 3 is written to too"
        ),
        "{}",
        text(&one_path)
    );
    assert_eq!(root.tree(), before, "a refused split writes nothing");

    // One file: the flag is refused, not dropped.
    let file = root.split(
        "spec.md",
        &flags("index_doc"),
        &["--directory", "docs", "--write"],
    );
    assert_eq!(file.status.code(), Some(1), "{}", text(&file));
    assert!(
        stderr(&file).contains("`--directory docs` names a directory"),
        "{}",
        text(&file)
    );
    assert_eq!(root.tree(), before, "a refused split writes nothing");

    // A glob last: a directory under the folder takes every entry.
    let under = root.split(
        "spec.md",
        &flags("standard_doc"),
        &["--directory", "docs/standards/pumps", "--write"],
    );
    assert_eq!(under.status.code(), Some(0), "{}", text(&under));
    let standards: Vec<String> = root
        .tree()
        .into_keys()
        .filter(|path| path.starts_with("docs/standards/") && path.ends_with(".md"))
        .collect();
    assert_eq!(
        standards,
        [
            "docs/standards/pumps/functional.md",
            "docs/standards/pumps/technical.md",
        ],
        "{}",
        text(&under)
    );

    // Without the flag, a document of the kind in any directory counts, so a
    // run into the shelf's folder after one into a directory under it writes
    // nothing.
    let after = root.tree();
    let again = root.split("spec.md", &flags("standard_doc"), &["--write"]);
    assert_eq!(again.status.code(), Some(0), "{}", text(&again));
    assert_eq!(
        root.tree(),
        after,
        "an entry split anywhere is already split"
    );
}

/// A corpus with `register` at `docs/registers/deep/register.md`, which is
/// deeper than `docs/requirements/`, and the files its links reach.
fn linked_root(label: &str, register: String) -> Root {
    Root::new(
        label,
        &[
            ("docs/registers/deep/register.md", register),
            (
                "docs/registers/deep/sibling.md",
                "# Sibling\n\n## Part one\n\nText.\n".to_string(),
            ),
            ("docs/registers/deep/pic.png", "a picture\n".to_string()),
            ("docs/other/far.md", "# Far\n\nText.\n".to_string()),
        ],
    )
}

const REGISTER: &str = "docs/registers/deep/register.md";

/// Each path of `text` that a link or an `href` names, held to stand on disk
/// when it is read from `docs/requirements/`.
fn every_relative_link_resolves(root: &Root, text: &str) {
    let mut seen = 0;
    for opener in ["](<", "](", "href=\""] {
        for (at, _) in text.match_indices(opener) {
            let rest = &text[at + opener.len()..];
            let end = rest
                .find([')', '>', '"', ' ', '#'])
                .expect("the destination ends");
            let path = &rest[..end];
            if path.starts_with(['<', '/']) || path.is_empty() || path.contains("://") {
                continue;
            }
            seen += 1;
            assert!(
                root.at.join("docs/requirements").join(path).exists(),
                "`{path}` resolves from the new document\n{text}"
            );
        }
    }
    assert!(seen > 0, "the document holds a relative link\n{text}");
}

/// The decisive case of #2351. Every relative link of a row, in each form and
/// in each mapped cell, reaches the same file from the new document, and an
/// absolute path, an external URL and a code span keep their bytes.
#[test]
fn a_relative_link_in_a_cell_reaches_the_same_file_from_the_new_document() {
    let root = linked_root("links", fixture("register-links.md"));
    let errors = root.errors();
    let written = root.split(REGISTER, TABLE, &["--write"]);
    assert_eq!(written.status.code(), Some(0), "{}", text(&written));
    let checked = root.run(&["check", "--strict"]);
    assert!(
        !String::from_utf8_lossy(&checked.stdout).contains("link.path.unresolved ("),
        "every link of the new documents resolves\n{}",
        text(&checked)
    );
    assert_eq!(root.errors(), errors, "the split adds no error");
    assert!(
        !String::from_utf8_lossy(&written.stdout).contains("left as written"),
        "every link was rewritten or is right as it stands\n{}",
        text(&written)
    );
    // An entry whose links are rewritten is still named by its own row.
    let plan = String::from_utf8_lossy(&written.stdout).to_string();
    for expected in [
        format!(
            "  {REGISTER}:7 -> docs/requirements/0001-the-pump-starts-on-demand.md (HW-REQ-0001)\n"
        ),
        format!(
            "  {REGISTER}:8 -> docs/requirements/0002-pump-two-sibling-md-stops.md (HW-REQ-0002)\n"
        ),
    ] {
        assert!(plan.contains(&expected), "{expected}\n{plan}");
    }

    let first = root.read("docs/requirements/0001-the-pump-starts-on-demand.md");
    for expected in [
        "summary: \"The pump starts as [the sibling](../registers/deep/sibling.md) says.\"\n",
        "See [part one](../registers/deep/sibling.md#part-one) and [the far file](../other/far.md \"Far\").\n",
        "Read [a | b](<../registers/deep/sibling.md>), ![the picture](../registers/deep/pic.png), [the far one](../other/far.md 'Far | file'), [far](../other/far.md 'Far | file'), [far](../other/far.md 'Far | file') and <a href=\"../registers/deep/sibling.md\">the tag</a>.\n",
    ] {
        assert!(first.contains(expected), "{expected}\n{first}");
    }
    every_relative_link_resolves(&root, &first);

    // The slug is the one of the title as the register writes it, and the
    // facet and the H1 hold one title.
    let second = root.read("docs/requirements/0002-pump-two-sibling-md-stops.md");
    for expected in [
        "title: \"Pump [two](../registers/deep/sibling.md) stops\"\n",
        "\n# Pump [two](../registers/deep/sibling.md) stops\n",
        "See [the root path](/docs/other/far.md), [the web](https://example.com/a.md), [the web again](https://example.com/c.md) and <https://example.com/b>.\n",
        "Type `[code](sibling.md)` and read `docs/registers/deep/`.\n",
    ] {
        assert!(second.contains(expected), "{expected}\n{second}");
    }
    assert_eq!(
        root.read(REGISTER),
        fixture("register-links.md"),
        "the register is never changed"
    );

    let after = root.tree();
    let again = root.split(REGISTER, TABLE, &["--write"]);
    assert!(
        String::from_utf8_lossy(&again.stdout).contains("Nothing to write"),
        "{}",
        text(&again)
    );
    assert_eq!(root.tree(), after, "a second --write writes nothing");

    // The path of the register is the caller's to spell, and each spelling
    // gives one plan.
    for absolute in [false, true] {
        let fresh = linked_root("links-spelled", fixture("register-links.md"));
        let spelled = match absolute {
            true => fresh.at.join(REGISTER).to_string_lossy().to_string(),
            false => "./docs/other/../registers/deep/register.md".to_string(),
        };
        let written = fresh.split(&spelled, TABLE, &["--write"]);
        assert_eq!(written.status.code(), Some(0), "{}", text(&written));
        assert_eq!(
            fresh.read("docs/requirements/0001-the-pump-starts-on-demand.md"),
            first,
            "{spelled}"
        );
    }
}

/// A link the split leaves is named with its line and the reason, and it stops
/// nothing: a heading of the register, a path above the root, a link in the
/// identifier cell and an `href` with a character reference. A heading the new
/// document has is not named.
#[test]
fn a_link_the_split_leaves_is_named_with_its_line() {
    let register = "# R\n\n## Local\n\n| ID | Title | Summary | Requirement | Verification |\n|---|---|---|---|---|\n| HW-REQ-0001 | One | One. | See [here](#local) and [this](#verification). | One. |\n| [P-2](sibling.md) | Two | Two. | See [up](../../../../up.md). | <a href=\"sibling.md?a&amp;b\">x</a> |\n";
    let root = linked_root("left", register.to_string());
    let written = root.split(REGISTER, TABLE, &["--write"]);
    assert_eq!(written.status.code(), Some(0), "{}", text(&written));
    let stdout = String::from_utf8_lossy(&written.stdout).to_string();
    // Each entry is followed by the links it leaves, in the order they stand.
    let row = |links: &[(usize, &str, &str)]| -> String {
        links
            .iter()
            .map(|(line, link, why)| {
                format!("    {REGISTER}:{line}: {link} is left as written: {why}\n")
            })
            .collect()
    };
    let first = format!(
        "  {REGISTER}:7 -> docs/requirements/0001-one.md (HW-REQ-0001)\n{}",
        row(&[(
            7,
            "[here](#local)",
            "the new document has no heading for it"
        )])
    );
    let second = row(&[
        (8, "[P-2](sibling.md)", "it is in the identifier"),
        (
            8,
            "[up](../../../../up.md)",
            "its path climbs above the root",
        ),
        (
            8,
            "href=\"sibling.md?a&amp;b\"",
            "the split cannot rewrite its markup",
        ),
    ]);
    for expected in [first, second] {
        assert!(stdout.contains(&expected), "{expected}\n{stdout}");
    }
    assert_eq!(stdout.matches("is left as written").count(), 4, "{stdout}");
    let one = root.read("docs/requirements/0001-one.md");
    assert!(
        one.contains("See [here](#local) and [this](#verification).\n"),
        "{one}"
    );
    let two = root.read("docs/requirements/0002-two.md");
    for expected in [
        "former_ids:\n  - \"[P-2](sibling.md)\"\n",
        "See [up](../../../../up.md).\n",
        "<a href=\"sibling.md?a&amp;b\">x</a>\n",
    ] {
        assert!(two.contains(expected), "{expected}\n{two}");
    }
}

/// A headed section keeps every byte, CRLF line ends included, apart from the
/// destination of each relative link. A `#note` that the section itself holds
/// is right in the new document, and one that names another section is named
/// with its own line.
#[test]
fn a_headed_section_keeps_its_bytes_apart_from_its_relative_links() {
    let source = "# R\n\n## HW-REQ-0001 One [t](sibling.md)\n\nSee [s](sibling.md) and\n[n](#note), [g](#block-two).\n\n### Note\n\n[own][o] and [other][x].\n\n[o]: ../../other/far.md \"Far\"\n\n## HW-REQ-0002 Block two\n\nText.\n\n[x]: sibling.md\n".replace('\n', "\r\n");
    let root = linked_root("headed-links", source);
    let flags = [
        "--kind",
        "requirement",
        "--heading",
        "2",
        "--heading-id",
        "--now",
        NOW,
    ];
    let written = root.split(REGISTER, &flags, &["--write"]);
    assert_eq!(written.status.code(), Some(0), "{}", text(&written));
    let stdout = String::from_utf8_lossy(&written.stdout).to_string();
    assert!(
        stdout.contains(&format!(
            "    {REGISTER}:6: [g](#block-two) is left as written: the new document has no heading for it\n"
        )),
        "{stdout}"
    );
    assert!(
        stdout.contains(&format!(
            "  {REGISTER}:3 -> docs/requirements/0001-one-t-sibling-md.md (HW-REQ-0001)\n"
        )),
        "{stdout}"
    );
    assert_eq!(stdout.matches("is left as written").count(), 1, "{stdout}");
    let one = root.read("docs/requirements/0001-one-t-sibling-md.md");
    assert!(
        one.contains("title: \"One [t](../registers/deep/sibling.md)\"\n"),
        "{one}"
    );
    let body = "\r\nSee [s](../registers/deep/sibling.md) and\r\n[n](#note), [g](#block-two).\r\n\r\n### Note\r\n\r\n[own][o] and [other](../registers/deep/sibling.md).\r\n\r\n[o]: ../other/far.md \"Far\"\r\n\r\n";
    assert!(one.contains(&format!("---\n{body}")), "{one}");
}

/// A register with front matter, and one whose front matter does not load,
/// which the split has always read, have their links rewritten too.
#[test]
fn a_register_with_front_matter_has_its_links_rewritten() {
    for (label, front) in [
        ("front", "---\ntitle: \"R\"\n---\n\n"),
        ("front-bad", "---\ntitle: [\n---\n\n"),
    ] {
        let source = format!("{front}{}", fixture("register-links.md"));
        let root = linked_root(label, source);
        let written = root.split(REGISTER, TABLE, &["--write"]);
        assert_eq!(written.status.code(), Some(0), "{}", text(&written));
        let first = root.read("docs/requirements/0001-the-pump-starts-on-demand.md");
        assert!(
            first.contains("See [part one](../registers/deep/sibling.md#part-one) and [the far file](../other/far.md \"Far\").\n"),
            "{label}\n{first}"
        );
        every_relative_link_resolves(&root, &first);
    }
}

/// The plan names a heading alone by the anchors the declared site gives, so
/// it agrees with what `link.fragment.unresolved` reports after the split.
#[test]
fn a_link_to_a_heading_alone_is_read_under_the_site_of_the_new_document() {
    let register = "## HW-REQ-0001 One\n\n[github](#20-release) and [vitepress](#_2-0-release).\n\n### 2.0 Release\n\nText.\n";
    let root = linked_root("left-site", register.to_string());
    let declared = root.read(".headwater/taxonomy.yml");
    root.write(
        ".headwater/taxonomy.yml",
        &declared.replacen(
            "\n  root: docs\n",
            "\n  root: docs\n  sites:\n    - root: docs\n      anchors: vitepress\n",
            1,
        ),
    );
    let flags = [
        "--kind",
        "requirement",
        "--heading",
        "2",
        "--heading-id",
        "--now",
        NOW,
    ];
    let written = root.split(REGISTER, &flags, &["--write"]);
    assert_eq!(written.status.code(), Some(0), "{}", text(&written));
    let stdout = String::from_utf8_lossy(&written.stdout).to_string();
    assert!(
        stdout.contains("[github](#20-release) is left as written")
            && !stdout.contains("[vitepress]"),
        "{stdout}"
    );
}
