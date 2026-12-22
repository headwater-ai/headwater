// SPDX-License-Identifier: Apache-2.0
//! [#2352](https://github.com/headwater-ai/headwater/issues/2352): a kind that
//! a relation admits and that declares no identifier scheme is one fact about
//! the taxonomy, and not one defect for each document of the kind.
//!
//! # What this target holds
//!
//! [HW-DR-0183](../../../../docs/decisions/0183-a-kind-with-no-identifier-scheme-is-reported-once-at-the-taxonomy.md)
//! at the binary, over one scratch tree with one kind `page` that declares no
//! scheme. `headwater check` gives one `identifier.unusable` finding on the
//! lock, with the count of the pages that write no `id`, and none on a page.
//! A page whose `relations:` block is lost, and a page whose `id` is a
//! sequence, are still reported where they stand. A kind that declares a
//! scheme still gets one finding for each document, and that arm fails a
//! change that silences the rule. `taxonomy validate` and `taxonomy resolve`
//! name the kind and move no exit status.
//!
//! The binary is the subject, because the four readings share one population
//! and only the CLI calls all of them.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn repository() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../..")
        .canonicalize()
        .expect("the repository root resolves")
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
/// `classify.rs` does and for the reason it states.
fn repoint_bundles(package: &Path) {
    let up = "../".repeat(headwater_resolve::package::PACKAGES.split('/').count() + 1);
    let manifest = package.join(headwater_resolve::package::MANIFEST);
    let text = std::fs::read_to_string(&manifest).expect("the scratch manifest reads");
    let from = "  bundles: ../../docs/taxonomies";
    assert!(text.contains(from), "the authored manifest states `{from}`");
    let to = format!("  bundles: {up}docs/taxonomies");
    std::fs::write(&manifest, text.replace(from, &to)).expect("the scratch manifest writes");
}

const LOCK: &str = ".headwater/taxonomy.lock";

/// The kind of the trial: `infer` proposes this shape, and names no scheme.
/// `loose` has no scheme either, and no relation admits it, so nothing asks
/// its documents for an identifier.
const PAGES: &str = "
  kinds.page:
    is_a: governed_document
    purpose: rationale
    voice: declarative
    lifecycle: standard
    language: ste_house

  kinds.loose:
    purpose: rationale

  shelves.pages:
    title: The pages
    path: docs/pages/**
    homogeneous: true
    kind: page

  shelves.loose:
    title: The loose notes
    path: docs/loose/**
    homogeneous: true
    kind: loose
";

/// A page with `extra` lines in its front matter, which is where a case writes
/// an `id` or a `relations:` block.
fn page(title: &str, extra: &str) -> String {
    format!(
        "---\n{extra}title: {title}\nstatus: current\nstatus_since: 2026-12-15\nlast_verified: 2026-12-15\nsummary: A fixture page.\n---\n\n# {title}\n\nA fixture.\n"
    )
}

/// Three pages that write no `id`, one that does, and one loose note.
fn trial() -> Vec<(&'static str, String)> {
    vec![
        ("docs/pages/one.md", page("One", "")),
        ("docs/pages/two.md", page("Two", "")),
        ("docs/pages/three.md", page("Three", "")),
        ("docs/pages/named.md", page("Named", "id: named\n")),
        ("docs/loose/note.md", page("Note", "")),
    ]
}

/// A scratch corpus over this repository's own taxonomy source, with
/// `declared` added to the overlay and `files` written in.
struct Root {
    at: PathBuf,
}

impl Root {
    fn new(label: &str, declared: &str, files: &[(&str, String)]) -> Root {
        let at = std::env::temp_dir().join(format!(
            "headwater-cli-schemeless-kind-{}-{label}",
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
        std::fs::copy(
            repository.join(".headwater/taxonomy.yml"),
            at.join(".headwater/taxonomy.yml"),
        )
        .expect("the declaration copies");
        let overlay = std::fs::read_to_string(repository.join(".headwater/overlay.yml"))
            .expect("the overlay reads");
        assert!(
            overlay.contains("\nadd:\n"),
            "the overlay opens its additions with `add:`, where the scratch kind goes"
        );
        std::fs::write(
            at.join(".headwater/overlay.yml"),
            overlay.replacen("\nadd:\n", &format!("\nadd:\n{declared}\n"), 1),
        )
        .expect("the overlay writes");
        for (path, text) in files {
            let path = at.join(path);
            std::fs::create_dir_all(path.parent().expect("it has a parent"))
                .expect("the shelf is made");
            std::fs::write(&path, text).expect("the document writes");
        }

        let root = Root { at };
        let resolved = root.run(&["taxonomy", "resolve"]);
        assert_eq!(
            resolved.status.code(),
            Some(0),
            "the fixture resolves\n{}",
            String::from_utf8_lossy(&resolved.stderr)
        );
        root
    }

    fn run(&self, arguments: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_headwater"))
            .args(arguments)
            .arg("--root")
            .arg(&self.at)
            .output()
            .expect("the binary runs")
    }

    /// The `identifier.unusable` findings of a text report on a warm or a cold
    /// cache, as `(path, the text of the finding)`, sorted.
    /// `Finding::render` writes `<path>:<line>:<column> <severity>` one line
    /// above the rule, and the message can run on over the lines below it.
    fn unusable(&self) -> Vec<(String, String)> {
        let ran = self.run(&["check"]);
        let out = String::from_utf8_lossy(&ran.stdout).into_owned();
        let lines: Vec<&str> = out.lines().collect();
        let mut found = Vec::new();
        for at in 1..lines.len() {
            if !lines[at].trim_start().starts_with("identifier.unusable (") {
                continue;
            }
            let head = lines[at - 1].trim();
            assert!(head.ends_with("error"), "the finding is an error: {head}");
            let path = head
                .split([':', ' '])
                .next()
                .unwrap_or_default()
                .to_string();
            // The message and the remedy wrap, and every line of them is
            // indented further than the line that opens the finding.
            let indent = |line: &str| line.len() - line.trim_start().len();
            let text: Vec<&str> = lines[at..]
                .iter()
                .take_while(|line| indent(line) > indent(lines[at - 1]))
                .map(|line| line.trim())
                .collect();
            found.push((path, text.join(" ")));
        }
        found.sort();
        found
    }
}

impl Drop for Root {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.at);
    }
}

fn paths(found: &[(String, String)]) -> Vec<&str> {
    found.iter().map(|(path, _)| path.as_str()).collect()
}

/// The decisive case, and the shape of the trial. The second run is served
/// from the cache that the first one wrote, and says the same.
#[test]
fn a_kind_with_no_scheme_is_one_finding_on_the_lock_and_none_on_its_documents() {
    let root = Root::new("one", PAGES, &trial());
    let found = root.unusable();
    assert_eq!(paths(&found), [LOCK], "{found:#?}");
    let text = &found[0].1;
    for part in [
        "`page`",
        "3 of the 4 documents",
        "`kinds.page.identifier: {scheme: <name>}`",
        "`id`",
        "A scheme alone does not clear",
    ] {
        assert!(text.contains(part), "the finding says {part}: {text}");
    }
    assert_eq!(root.unusable(), found, "a warm run gives the same findings");
}

/// A defect of one file stays on that file, beside the finding on the kind,
/// and the page that lost its block still counts as one that writes no `id`.
#[test]
fn a_lost_relations_block_and_an_id_that_is_a_sequence_stay_on_their_pages() {
    let mut files = trial();
    files.push((
        "docs/pages/related.md",
        page("Related", "relations:\n  traces_to:\n    - named\n"),
    ));
    files.push(("docs/pages/listed.md", page("Listed", "id: [x, y]\n")));
    let root = Root::new("own", PAGES, &files);
    let found = root.unusable();
    assert_eq!(
        paths(&found),
        [LOCK, "docs/pages/listed.md", "docs/pages/related.md"],
        "{found:#?}"
    );
    assert!(found[0].1.contains("4 of the 6 documents"), "{found:#?}");
    assert!(found[1].1.contains("is not a scalar"), "{found:#?}");
    assert!(found[2].1.contains("`relations:` block"), "{found:#?}");
}

/// HW-DR-0166: an `id` that another tool wrote names a page, so a kind whose
/// pages all write one gets nothing. A generated page is no document that this
/// rule reads, and one with no `id` adds nothing to the count.
#[test]
fn a_kind_whose_documents_all_write_an_id_gets_no_finding() {
    let generated = page(
        "Built",
        &format!("{}\n", headwater_mark::marker_member("shelf_index")),
    );
    let root = Root::new(
        "named",
        PAGES,
        &[
            ("docs/pages/one.md", page("One", "id: one\n")),
            ("docs/pages/two.md", page("Two", "id: two\n")),
            ("docs/pages/built.md", generated),
        ],
    );
    let found = root.unusable();
    assert!(found.is_empty(), "{found:#?}");
}

/// The pages of the decisive case under a kind that declares a scheme, beside
/// two kinds that declare none. Each page is reported at its own path, and the
/// lock names each of the other two kinds with its own count.
#[test]
fn a_kind_with_a_scheme_still_reports_each_document_that_writes_no_id() {
    let mut declared = PAGES.replacen(
        "    language: ste_house\n",
        "    language: ste_house\n    identifier: {scheme: decision_id}\n",
        1,
    );
    let mut files = trial();
    for kind in ["memo", "brief"] {
        declared.push_str(&format!(
            "
  kinds.{kind}:
    is_a: governed_document
    purpose: rationale
    voice: declarative
    lifecycle: standard
    language: ste_house

  shelves.{kind}s:
    title: The {kind} shelf
    path: docs/{kind}s/**
    homogeneous: true
    kind: {kind}
"
        ));
    }
    files.push(("docs/memos/a.md", page("A memo", "")));
    files.push(("docs/briefs/a.md", page("A brief", "")));
    files.push(("docs/briefs/b.md", page("Another brief", "")));
    let root = Root::new("schemed", &declared, &files);
    let found = root.unusable();
    assert_eq!(
        paths(&found),
        [
            LOCK,
            LOCK,
            "docs/pages/one.md",
            "docs/pages/three.md",
            "docs/pages/two.md"
        ],
        "{found:#?}"
    );
    assert!(
        found[0].1.contains("`brief`") && found[0].1.contains("2 of the 2 documents"),
        "{found:#?}"
    );
    assert!(
        found[1].1.contains("`memo`") && found[1].1.contains("1 of the 1 documents"),
        "{found:#?}"
    );
}

/// The two taxonomy verbs name the kind before a document of it exists, and
/// neither refuses. An abstract kind and a kind that no relation admits are
/// not in the list. The stock package's `specification` is (HW-OBL-0107).
#[test]
fn validate_and_resolve_name_the_kind_and_move_no_exit_status() {
    const HEADING: &str = "kinds that a relation admits and that declare no identifier scheme: ";
    let block = |text: &[u8]| -> Vec<String> {
        let text = String::from_utf8_lossy(text).into_owned();
        let from = text
            .find(HEADING)
            .unwrap_or_else(|| panic!("the block prints:\n{text}"));
        text[from + HEADING.len()..]
            .lines()
            .take_while(|line| !line.is_empty())
            .filter(|line| !line.contains(". "))
            .map(|line| line.trim().to_string())
            .collect()
    };

    let root = Root::new("verbs", PAGES, &[]);
    // The scratch package is the authored source and not the vendored bytes, so
    // the digest pin is the one thing `validate` would refuse here.
    let declaration = root.at.join(".headwater/taxonomy.yml");
    let pinned = std::fs::read_to_string(&declaration).expect("the declaration reads");
    let unpinned: Vec<&str> = pinned
        .lines()
        .filter(|line| !line.trim_start().starts_with("digest:"))
        .collect();
    std::fs::write(&declaration, unpinned.join("\n") + "\n").expect("the declaration writes");

    let validate = root.run(&["taxonomy", "validate"]);
    let out = String::from_utf8_lossy(&validate.stdout).into_owned();
    assert_eq!(
        validate.status.code(),
        Some(0),
        "{out}{}",
        String::from_utf8_lossy(&validate.stderr)
    );
    assert_eq!(
        block(&validate.stdout),
        ["2", "kinds.specification", "kinds.page"],
        "{out}"
    );

    std::fs::remove_file(root.at.join(LOCK)).expect("the lock is there");
    let resolve = root.run(&["taxonomy", "resolve"]);
    assert_eq!(resolve.status.code(), Some(0));
    assert_eq!(
        block(&resolve.stderr),
        ["2", "kinds.specification", "kinds.page"]
    );
    assert!(
        !String::from_utf8_lossy(&resolve.stdout).contains(HEADING),
        "standard output carries the verdict alone"
    );
    assert!(root.at.join(LOCK).is_file(), "resolve wrote the lock");
}

/// A taxonomy with no such kind. `validate` prints the count at zero, so a
/// reader can tell a quiet taxonomy from a reading nobody took, and `resolve`
/// says nothing.
#[test]
fn a_taxonomy_with_no_such_kind_prints_a_zero_in_validate_and_nothing_in_resolve() {
    const HEADING: &str = "kinds that a relation admits and that declare no identifier scheme";
    let root = Root::new(
        "zero",
        "
  kinds.specification.identifier: {scheme: decision_id}
",
        &[],
    );
    let validate = root.run(&["taxonomy", "validate"]);
    let out = String::from_utf8_lossy(&validate.stdout).into_owned();
    assert!(out.contains(&format!("{HEADING}: 0\n\n")), "{out}");
    let resolve = root.run(&["taxonomy", "resolve"]);
    let err = String::from_utf8_lossy(&resolve.stderr).into_owned();
    assert_eq!(resolve.status.code(), Some(0), "{err}");
    assert!(!err.contains(HEADING), "{err}");
}
