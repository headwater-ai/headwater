// SPDX-License-Identifier: Apache-2.0
//! The overlay fragment `headwater infer` proposes from a tree, held to the
//! one test that matters: put in the overlay unchanged, it resolves and it
//! types the documents it read.
//!
//! # The defect this file exists for
//!
//! [Distribution and federation](../../../../docs/spec/distribution-and-federation.md) and HW-DR-0012 say one read of a tree gives three artifacts: an
//! overlay, a report of what no proposed shelf or kind explains, and the
//! adoption payload. Until #2019 the verb gave the payload alone, and an
//! outside trial typed 0 of 76 documents on its first run. A fragment that
//! prints and does not resolve, or resolves and types nothing, is that same 0
//! with more text in front of it, so the decisive case below resolves the
//! fragment and asks the engine what each document became.
//!
//! The setup copies the shape of `tests/init.rs` rather than importing it,
//! because one test target cannot name another's helpers, and each test file
//! was a target of its own when this one was written (#2637).

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn repository() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../..")
        .canonicalize()
        .expect("the repository root resolves")
}

/// A scratch repository, removed when the case ends.
///
/// `label` names the case rather than the process, because cargo runs the
/// cases of one target as threads of one process.
struct Root {
    at: PathBuf,
    /// The overlay `init` wrote, which every `overlay` call starts from.
    written: String,
}

impl Drop for Root {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.at);
    }
}

fn copy_tree(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).expect("the directory is there");
    for entry in std::fs::read_dir(from).expect("the package reads") {
        let entry = entry.expect("the entry reads");
        let target = to.join(entry.file_name());
        match entry.path().is_dir() {
            true => copy_tree(&entry.path(), &target),
            false => {
                std::fs::copy(entry.path(), &target).expect("the file copies");
            }
        }
    }
}

impl Root {
    /// A tree with the shipped package vendored, so that `init` pins a version
    /// that `taxonomy resolve` can read, and the files `files` names.
    fn over(label: &str, files: &[(&str, &str)]) -> Root {
        let at = std::env::temp_dir().join(format!(
            "headwater-cli-infer-proposal-{}-{label}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&at);
        for (path, text) in files {
            let path = at.join(path);
            std::fs::create_dir_all(path.parent().expect("a file has a parent"))
                .expect("the directory is there");
            std::fs::write(path, text).expect("the document writes");
        }
        copy_tree(
            &repository().join(".headwater/packages/headwater-standard"),
            &at.join(".headwater/packages/headwater-standard"),
        );
        let mut root = Root {
            at,
            written: String::new(),
        };
        let init = root.run(&["init"]);
        assert_eq!(init.status.code(), Some(0), "init: {}", text(&init.stderr));
        root.written = std::fs::read_to_string(root.at.join(".headwater/overlay.yml"))
            .expect("init wrote the overlay");
        root
    }

    fn run(&self, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_headwater"))
            .args(args)
            .arg("--root")
            .arg(&self.at)
            .output()
            .expect("the binary runs")
    }

    /// Replace the `add: {}` that `init` writes with `add:` and `lines`. The
    /// package leaves the namespace of `decision_id` to the corpus, so a
    /// resolvable overlay states one before anything else.
    fn overlay(&self, lines: &str) {
        let path = self.at.join(".headwater/overlay.yml");
        let head = self
            .written
            .strip_suffix("add: {}\n")
            .expect("init ends the overlay with `add: {}`");
        let body = format!("{head}add:\n  identifier_schemes.decision_id.namespace: ACME\n{lines}");
        std::fs::write(&path, body).expect("the overlay writes");
    }

    fn resolve(&self) {
        let resolve = self.run(&["taxonomy", "resolve"]);
        assert_eq!(
            resolve.status.code(),
            Some(0),
            "`headwater taxonomy resolve` accepts the overlay:\n{}\n{}",
            text(&resolve.stdout),
            text(&resolve.stderr)
        );
    }

    fn infer(&self) -> String {
        let infer = self.run(&["infer", "--now", "2026-01-15"]);
        assert_eq!(
            infer.status.code(),
            Some(0),
            "infer: {}",
            text(&infer.stderr)
        );
        text(&infer.stdout)
    }
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

/// The fragment, cut out of the report as a reader would cut it: the lines
/// between the line that introduces it and the first blank line after it.
fn fragment(report: &str) -> String {
    let mut lines = report
        .lines()
        .skip_while(|line| !line.contains("under the `add:` key"));
    lines.next().expect("the report introduces a fragment");
    lines
        .take_while(|line| !line.trim().is_empty())
        .map(|line| format!("{line}\n"))
        .collect()
}

/// The report section that names what no proposed shelf or kind explains.
fn leftovers(report: &str) -> Vec<String> {
    report
        .lines()
        .skip_while(|line| !line.contains("no proposed shelf or kind explains"))
        .skip(1)
        .take_while(|line| line.starts_with("    "))
        .map(|line| line.trim().to_owned())
        .collect()
}

/// Its `Steps` heading ends in an explicit id, and the proposal names the
/// section `Steps` all the same, because the id is no part of the section
/// name (HW-DR-0167).
const RUNBOOK: &str = "---\ntitle: Restart the API\nowner: ops\nservice: api\n---\n\n# Restart the API\n\n## Steps {#steps}\n\nRestart it.\n\n## Rollback\n\nStart the old build.\n";
const RUNBOOK_NO_SERVICE: &str = "---\ntitle: Rotate a key\nowner: ops\n---\n\n# Rotate a key\n\n## Steps\n\nRotate it.\n\n## Rollback\n\nRestore the old key.\n";

/// Its headings carry HTML comments, and a comment is no part of the section
/// a heading gives (#2535). The second one leaves two spaces when the comment
/// goes, and the proposal writes one.
const RUNBOOK_COMMENTS: &str = "---\ntitle: Drain a node\nowner: ops\n---\n\n# Drain a node\n\n## Steps <!-- note -->\n\nDrain it.\n\n## Rollback <!-- n --> plan\n\nUndrain it.\n";
const RUNBOOK_PLAIN: &str = "---\ntitle: Rotate a key\nowner: ops\n---\n\n# Rotate a key\n\n## Steps\n\nRotate it.\n\n## Rollback plan\n\nRestore the old key.\n";

/// The proposal names the section without the comment, whichever document
/// carries it: the headings come from the first document, so the comment is
/// in the first file in one corpus and in a later file in the other.
#[test]
fn a_comment_in_a_heading_is_in_no_section_infer_proposes() {
    for (name, first, later) in [
        ("comment-first", RUNBOOK_COMMENTS, RUNBOOK_PLAIN),
        ("comment-later", RUNBOOK_PLAIN, RUNBOOK_COMMENTS),
    ] {
        let root = Root::over(
            name,
            &[("docs/runbooks/a.md", first), ("docs/runbooks/b.md", later)],
        );
        root.overlay("");
        root.resolve();
        let report = root.infer();
        let proposed = fragment(&report);
        assert!(
            !proposed.contains("<!--"),
            "{name}: no comment in the proposal:\n{proposed}"
        );
        root.overlay(&proposed);
        root.resolve();
        for runbook in ["a", "b"] {
            let explained = text(
                &root
                    .run(&["explain", &format!("docs/runbooks/{runbook}.md")])
                    .stdout,
            );
            assert!(
                explained.contains("requires the sections Steps, Rollback plan\n"),
                "{name}: the sections without their comments:\n{explained}"
            );
        }
        let check = text(&root.run(&["check", "--format", "json"]).stdout);
        assert!(
            !check.contains("\"rule\": \"section.required.missing\",\n      \"severity\""),
            "{name}: each runbook meets the contract the proposal wrote:\n{check}"
        );
    }
}

/// A heading that holds a comment and nothing else has an empty title, and
/// an empty title is no section: the proposal requires the headings with a
/// name and writes no empty one, although every runbook has the heading. A
/// heading inside a footnote is none either (#2817).
#[test]
fn a_heading_that_is_only_a_comment_is_no_section_infer_proposes() {
    const FIRST: &str = "---\ntitle: Drain a node\nowner: ops\n---\n\n# Drain a node\n\n## <!-- x -->\n\nA note[^1].\n\n[^1]: ## Aside\n\n## Steps\n\nDrain it.\n";
    const SECOND: &str = "---\ntitle: Rotate a key\nowner: ops\n---\n\n# Rotate a key\n\n## <!-- x -->\n\nA note[^1].\n\n[^1]: ## Aside\n\n## Steps\n\nRotate it.\n";
    let root = Root::over(
        "comment-only-heading",
        &[
            ("docs/runbooks/a.md", FIRST),
            ("docs/runbooks/b.md", SECOND),
        ],
    );
    root.overlay("");
    root.resolve();
    let proposed = fragment(&root.infer());
    let require: Vec<&str> = proposed
        .lines()
        .skip_while(|line| line.trim() != "sections:")
        .skip(1)
        .take(1)
        .collect();
    assert_eq!(
        require.len(),
        1,
        "the proposal requires sections:\n{proposed}"
    );
    assert!(
        require[0].contains("Steps"),
        "the heading with a name is required:\n{proposed}"
    );
    for empty in ["\"\"", "''", "[,", ", ,", ",]", ", ]"] {
        assert!(
            !require[0].contains(empty),
            "no empty section name, `{empty}`:\n{proposed}"
        );
    }
    root.overlay(&proposed);
    root.resolve();
    let explained = text(&root.run(&["explain", "docs/runbooks/a.md"]).stdout);
    assert!(
        explained.contains("requires the sections Steps\n"),
        "the sections with a name and no other:\n{explained}"
    );
}

/// A heading inside a footnote is in no section contract that `infer` proposes
/// (#2817). In `each`, every note has it in a footnote. In `first`, the later
/// notes have it as a heading of the page, and the first note, whose headings
/// the proposal starts from, does not. So a contract that names it would refuse
/// the first note.
#[test]
fn a_heading_in_a_footnote_is_in_no_section_infer_proposes() {
    const NOTE: &str =
        "---\ntitle: A note\nowner: ops\n---\n\n## Real\n\nText[^1].\n\n[^1]: ## Aside\n";
    const PAGE: &str =
        "---\ntitle: A note\nowner: ops\n---\n\n## Real\n\nText.\n\n## Aside\n\nMore.\n";
    let mut wrong = Vec::new();
    for (name, later) in [("each", NOTE), ("first", PAGE)] {
        let root = Root::over(
            &format!("footnote-heading-{name}"),
            &[
                ("docs/notes/a.md", NOTE),
                ("docs/notes/b.md", later),
                ("docs/notes/c.md", later),
            ],
        );
        root.overlay("");
        root.resolve();
        let proposed = fragment(&root.infer());
        if !proposed.contains("require: [\"Real\"]") || proposed.contains("Aside") {
            wrong.push(format!("{name}:\n{proposed}"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn the_fragment_infer_proposes_types_the_documents_it_read() {
    let root = Root::over(
        "types",
        &[
            ("docs/runbooks/a.md", RUNBOOK),
            ("docs/runbooks/b.md", RUNBOOK),
            ("docs/runbooks/c.md", RUNBOOK_NO_SERVICE),
            (
                "docs/notes/lone.md",
                "---\ntitle: A lone note\n---\n\n# A lone note\n",
            ),
            ("docs/plain/x.md", "# X\n"),
            ("docs/plain/y.md", "# Y\n"),
            // An empty block is no front matter either, and a runbook that
            // has none stays left over when the runbooks shelf claims it.
            ("docs/plain/z.md", "---\n---\n\n# Z\n"),
            ("docs/runbooks/draft.md", "# A draft\n"),
        ],
    );
    root.overlay("");
    root.resolve();

    // Before: the bound taxonomy types none of the three runbooks.
    let before = root.infer();
    for runbook in ["a", "b", "c"] {
        let explained = text(
            &root
                .run(&["explain", &format!("docs/runbooks/{runbook}.md")])
                .stdout,
        );
        assert!(
            !explained.contains("\n  kind "),
            "the base types no runbook:\n{explained}"
        );
    }

    let proposed = fragment(&before);
    // The covered count is the documents the fragment's shelves claim: the
    // three runbooks with front matter, and not the draft without it, the
    // lone note or the plain files.
    assert!(
        before.contains("this fragment proposes a shelf and a kind for 3 of them."),
        "the fragment covers the 3 runbooks:\n{before}"
    );
    assert!(
        proposed.contains("  shelves.runbooks:\n"),
        "a shelf for the runbooks:\n{before}"
    );
    assert!(
        proposed.contains("  kinds.runbooks:\n"),
        "a kind for the runbooks:\n{before}"
    );
    assert!(
        !proposed.contains("notes"),
        "a lone file is no evidence of a kind:\n{proposed}"
    );
    assert!(
        !proposed.contains("plain"),
        "a file with no front matter is none:\n{proposed}"
    );
    assert!(
        proposed.contains("  # docs/runbooks: 3 documents"),
        "the evidence:\n{proposed}"
    );

    // The fragment goes in unchanged, and resolves.
    root.overlay(&proposed);
    root.resolve();

    for runbook in ["a", "b", "c"] {
        let explained = text(
            &root
                .run(&["explain", &format!("docs/runbooks/{runbook}.md")])
                .stdout,
        );
        assert!(
            explained.contains("\n  kind runbooks\n"),
            "{runbook} is a runbook:\n{explained}"
        );
        let required = explained
            .lines()
            .find(|line| line.contains("requires the facets"))
            .expect("the kind requires facets");
        assert!(
            required.contains("owner"),
            "every runbook writes `owner`: {required}"
        );
        assert!(
            !required.contains("service"),
            "`c` writes no `service`: {required}"
        );
        assert!(
            explained.contains("requires the sections Steps, Rollback"),
            "the headings every runbook writes:\n{explained}"
        );
    }

    // What the check still finds is the debt of the base kind and nothing the
    // fragment caused: each runbook lacks the four facets `governed_document`
    // requires, and the `id` that none of them writes, which no scheme can
    // supply. A missing section, or a required key the fragment named wrong,
    // is a finding more.
    let check = text(&root.run(&["check", "--format", "json"]).stdout);
    let findings = check
        .split("\"findings\": [")
        .nth(1)
        .expect("the report lists findings");
    let mut rules: Vec<&str> = findings
        .lines()
        .filter_map(|line| line.trim().strip_prefix("\"rule\": \""))
        .map(|rule| rule.trim_end_matches(['"', ',']))
        .collect();
    rules.sort_unstable();
    rules.dedup_by(|a, b| a == b);
    assert_eq!(
        rules,
        ["facet.required.missing", "identifier.unusable"],
        "{findings}"
    );
    assert_eq!(
        findings.matches("\"facet.required.missing\"").count(),
        12,
        "{findings}"
    );

    let after = root.infer();
    let left = leftovers(&after);
    assert_eq!(
        left,
        [
            "docs/notes/lone.md  alone in its directory",
            "docs/plain/x.md  no front matter",
            "docs/plain/y.md  no front matter",
            "docs/plain/z.md  no front matter",
            "docs/runbooks/draft.md  no front matter",
        ],
        "{after}"
    );
    assert_eq!(
        left,
        leftovers(&before),
        "the report before the fragment names the same files"
    );
}

/// The block of the guide that declares the `guides` shelf, as the page prints
/// it and without its own `add:` line, which `Root::overlay` writes. It is read
/// from the page, because a copy here stays green when the page loses a line.
fn guide_block() -> String {
    let page = repository().join("docs/how-to/bring-an-existing-docs-tree-under-headwater.md");
    let page = std::fs::read_to_string(page).expect("the guide reads");
    let blocks: Vec<&str> = page
        .split("```yaml\n")
        .skip(1)
        .filter_map(|rest| rest.split("```").next())
        .filter(|block| block.contains("  kinds.guides:\n"))
        .collect();
    assert_eq!(blocks.len(), 1, "one block declares the kind: {blocks:?}");
    blocks[0]
        .strip_prefix("add:\n")
        .expect("the block opens with `add:`")
        .to_owned()
}

/// Two pages of `docs/guides`, both at `current`, where the second replaces
/// the first. The dates differ, so the date the old page ends with names the
/// page it came from.
fn replaced_page(label: &str) -> Root {
    let page = |id: &str, since: &str, relations: &str| {
        format!(
            "---\nid: {id}\ntitle: \"{id}\"\nstatus: current\nstatus_since: {since}\nsummary: \"How to do {id}.\"\nlast_verified: 2026-01-15\n{relations}---\n\n# {id}\n\nDo it.\n"
        )
    };
    Root::over(
        label,
        &[
            ("docs/guides/g1.md", &page("G-1", "2026-01-02", "")),
            (
                "docs/guides/g2.md",
                &page("G-2", "2026-01-15", "relations:\n  supersedes: [G-1]\n"),
            ),
        ],
    )
}

/// Resolve `lines`, run `check --fix`, and hold the old page to the end of the
/// supersession: the state, the link back and the date of the page that
/// replaced it, with a strict check that then passes.
fn the_old_page_ends_superseded(root: &Root, lines: &str) {
    root.overlay(lines);
    root.resolve();
    let fix = root.run(&["check", "--fix", "--now", "2026-01-20"]);
    let old = std::fs::read_to_string(root.at.join("docs/guides/g1.md")).expect("it reads");
    assert!(
        old.contains("\nstatus: superseded\n"),
        "the old page is at `superseded`:\n{old}\n{}{}",
        text(&fix.stdout),
        text(&fix.stderr)
    );
    assert!(old.contains("superseded_by"), "{old}");
    assert!(old.contains("G-2"), "{old}");
    assert!(old.contains("\nstatus_since: 2026-01-15\n"), "{old}");
    let strict = root.run(&["check", "--strict", "--now", "2026-01-20"]);
    assert_eq!(strict.status.code(), Some(0), "{}", text(&strict.stdout));
}

/// The block that the guide tells an adopter to paste marks a replaced page
/// (#2819). Without its `lifecycle: standard` line the fix writes the link
/// back, the status stays `current`, and nothing reports it.
#[test]
fn the_block_of_the_guide_marks_a_page_that_another_page_replaces() {
    let root = replaced_page("guide-lifecycle");
    the_old_page_ends_superseded(&root, &guide_block());
}

/// The fragment, pasted unchanged, does the same as the block of the guide.
#[test]
fn the_fragment_marks_a_page_that_another_page_replaces() {
    let root = replaced_page("fragment-lifecycle");
    root.overlay("");
    root.resolve();
    let proposed = fragment(&root.infer());
    assert!(
        proposed.contains("    lifecycle: standard\n") && !proposed.contains("no lifecycle"),
        "{proposed}"
    );
    the_old_page_ends_superseded(&root, &proposed);
}

/// Where the base kind binds a lifecycle, the proposed kind inherits it. A
/// line of the fragment would override what the adopter chose, so there is
/// none, and no comment says that the lifecycle is absent.
#[test]
fn the_fragment_leaves_a_lifecycle_that_the_base_kind_binds() {
    const BASE: &str = "  kinds.governed_document.lifecycle: standard\n";
    let root = replaced_page("inherited-lifecycle");
    root.overlay(BASE);
    root.resolve();
    let proposed = fragment(&root.infer());
    assert!(proposed.contains("  kinds.guides:\n"), "{proposed}");
    assert!(!proposed.contains("lifecycle"), "{proposed}");
    the_old_page_ends_superseded(&root, &format!("{BASE}{proposed}"));
}

/// Any kind below the base proves that `standard` resolves, and not only a
/// kind of the package. Here the overlay moves both kinds of the package to
/// `obligation`, so the kind that the overlay adds is the only proof.
#[test]
fn the_fragment_names_the_lifecycle_that_only_a_kind_of_the_overlay_proves() {
    const ADDED: &str = "  kinds.zz_page:\n    is_a: governed_document\n    purpose: rationale\n    lifecycle: standard\n  shelves.zz:\n    title: \"Zz\"\n    path: \"docs/zz/**\"\n    homogeneous: true\n    kind: zz_page\n";
    const MOVED: &str = "override:\n  kinds.decision.lifecycle: obligation\n  kinds.specification.lifecycle: obligation\n";
    let root = replaced_page("overlay-lifecycle");
    root.overlay(&format!("{ADDED}{MOVED}"));
    root.resolve();
    let proposed = fragment(&root.infer());
    let kind = proposed
        .split("  kinds.guides:\n")
        .nth(1)
        .and_then(|rest| rest.split("  shelves.guides:\n").next())
        .expect("the fragment proposes the kind and its shelf");
    assert!(kind.contains("    lifecycle: standard\n"), "{proposed}");
    assert!(!proposed.contains("no lifecycle"), "{proposed}");
    the_old_page_ends_superseded(&root, &format!("{ADDED}{proposed}{MOVED}"));
}

/// Where no kind of the bound taxonomy proves that a lifecycle resolves, the
/// fragment names none and says what follows, in one comment. The comment is
/// then what `check --fix` does: the link is there and the status is not moved.
#[test]
fn the_fragment_says_that_a_kind_has_no_lifecycle_where_the_taxonomy_gives_none() {
    use crate::common::hooked::{headwater, succeeded, Scratch, PACKAGE, TAXONOMY};
    let taxonomy = TAXONOMY.replace("    lifecycle: standard\n", "").replace(
        "relations:\n",
        "relations:\n  supersedes:\n    family: succession\n    from: [governed_document]\n    to: [governed_document]\n    inverse: superseded_by\n    reciprocal: required\n    on_target: {set_state: superseded}\n    created_by: author\n",
    );
    let page = |id: &str, relations: &str| {
        format!("---\nid: {id}\ntitle: \"{id}\"\nstatus: current\nsummary: \"How.\"\n{relations}---\n\n# {id}\n")
    };
    let scratch = Scratch::new("no-lifecycle");
    let root = &scratch.0;
    let package = root.join(".headwater/packages/acme-hooked");
    std::fs::create_dir_all(&package).expect("made");
    std::fs::create_dir_all(root.join("docs/guides")).expect("made");
    let old = root.join("docs/guides/g1.md");
    let new = page("G-2", "relations:\n  supersedes: [G-1]\n");
    for (path, text) in [
        (package.join("package.yml"), PACKAGE),
        (package.join("taxonomy.yml"), taxonomy.as_str()),
        (old.clone(), page("G-1", "").as_str()),
        (root.join("docs/guides/g2.md"), new.as_str()),
    ] {
        std::fs::write(path, text).expect("writes");
    }
    succeeded(
        &headwater(root, &["init", "--package", "acme/hooked"]),
        "init",
    );
    succeeded(&headwater(root, &["taxonomy", "resolve"]), "resolve");
    let run = headwater(root, &["infer", "--now", "2026-01-15"]);
    succeeded(&run, "infer");
    let proposed = fragment(&text(&run.stdout));
    assert_eq!(
        proposed.matches("  # The kind has no lifecycle.").count(),
        1,
        "{proposed}"
    );
    assert!(!proposed.contains("lifecycle:"), "{proposed}");

    let overlay = root.join(".headwater/overlay.yml");
    let written = std::fs::read_to_string(&overlay).expect("init wrote the overlay");
    let head = written
        .strip_suffix("add: {}\n")
        .expect("init ends the overlay with `add: {}`");
    std::fs::write(&overlay, format!("{head}add:\n{proposed}")).expect("writes");
    succeeded(&headwater(root, &["taxonomy", "resolve"]), "resolve");
    let fix = headwater(root, &["check", "--fix", "--now", "2026-01-20"]);
    let old = std::fs::read_to_string(old).expect("it reads");
    assert!(
        old.contains("superseded_by") && old.contains("\nstatus: current\n"),
        "{old}\n{}",
        text(&fix.stdout)
    );
}

/// The rules of the findings a check reports, each once, sorted.
fn rules_found(check: &str) -> Vec<String> {
    let findings = check
        .split("\"findings\": [")
        .nth(1)
        .expect("the report lists findings");
    let mut rules: Vec<String> = findings
        .lines()
        .filter_map(|line| line.trim().strip_prefix("\"rule\": \""))
        .map(|rule| rule.trim_end_matches(['"', ',']).to_owned())
        .collect();
    rules.sort_unstable();
    rules.dedup();
    rules
}

/// The slug rule's three steps, and the keys a fragment must not name, on one
/// tree. Two directories end in `notes`, so each takes its whole path. The
/// base package declares `decisions`, so a `decisions` directory outside its
/// shelf takes its whole path too. Every document writes `relations`, which
/// holds edges, and a key with a dot, which no dotted overlay path can name,
/// and a heading that YAML would read as a mapping if it went unquoted.
#[test]
fn the_fragment_names_each_directory_once_and_resolves_where_names_collide() {
    const NOTE: &str = "---\ntitle: A note\nrelations:\n  traces_to: [ACME-1]\n\"odd.key\": 1\n\"bad\\nkey\": 1\ntags: [x, y]\n---\n\n## Why: \"this\" heading\n\nBecause.\n";
    const OLD: &str = "---\ntitle: An old decision\n---\n\n## Context\n\nThen.\n";
    const SETEXT: &str = "---\ntitle: Two lines\n---\n\nWhy this\nheading\n===\n\nText.\n";
    let root = Root::over(
        "collide",
        &[
            ("docs/a/notes/1.md", NOTE),
            ("docs/a/notes/2.md", NOTE),
            ("docs/b/notes/1.md", NOTE),
            ("docs/b/notes/2.md", NOTE),
            ("docs/old/decisions/1.md", OLD),
            ("docs/old/decisions/2.md", OLD),
            ("docs/My-Guides/1.md", OLD),
            ("docs/My-Guides/2.md", OLD),
            ("docs/r1.md", OLD),
            ("docs/r2.md", OLD),
            ("docs/lone/x.md", "---\ntitle: Lone\n---\n\n# Lone\n"),
            ("docs/setext/1.md", SETEXT),
            ("docs/setext/2.md", SETEXT),
        ],
    );
    root.overlay("");
    root.resolve();
    let report = root.infer();
    // Six directories of two documents each, and the lone file is not one.
    assert!(
        report.contains("this fragment proposes a shelf and a kind for 12 of them."),
        "the fragment covers 12 documents in 6 directories:\n{report}"
    );
    let proposed = fragment(&report);
    for name in [
        "docs_a_notes",
        "docs_b_notes",
        "docs_old_decisions",
        "my_guides",
        "setext",
        "docs",
    ] {
        assert!(
            proposed.contains(&format!("  kinds.{name}:\n")),
            "{name}:\n{proposed}"
        );
        assert!(
            proposed.contains(&format!("  shelves.{name}:\n")),
            "{name}:\n{proposed}"
        );
    }
    assert_eq!(
        proposed.matches("  facets.tags:").count(),
        1,
        "one declaration:\n{proposed}"
    );
    assert_eq!(
        proposed.matches("    lifecycle: standard\n").count(),
        6,
        "one line in the kind of each directory:\n{proposed}"
    );
    assert!(!proposed.contains("facets.relations"), "{proposed}");
    // The facet lists quote each key, so a quoted `relations` anywhere is the
    // key in a list.
    assert!(proposed.contains("require: [\"title\""), "{proposed}");
    assert!(!proposed.contains("\"relations\""), "{proposed}");
    assert!(!proposed.contains("facets.odd"), "{proposed}");
    assert!(
        proposed.contains("It leaves out relations, odd.key"),
        "{proposed}"
    );

    root.overlay(&proposed);
    root.resolve();
    for (path, kind) in [
        ("docs/a/notes/1.md", "docs_a_notes"),
        ("docs/b/notes/2.md", "docs_b_notes"),
        ("docs/old/decisions/1.md", "docs_old_decisions"),
        ("docs/My-Guides/2.md", "my_guides"),
    ] {
        let explained = text(&root.run(&["explain", path]).stdout);
        assert!(
            explained.contains(&format!("\n  kind {kind}\n")),
            "{path}:\n{explained}"
        );
    }
    let check = text(&root.run(&["check", "--format", "json"]).stdout);
    assert_eq!(
        rules_found(&check),
        ["facet.required.missing", "identifier.unusable"],
        "{check}"
    );
    // The corpus root's own shelf claims its own files and no subdirectory, so
    // the lone file below it stays left over rather than typed and failing
    // the root kind's section contract.
    assert!(proposed.contains("    path: \"docs/*.md\"\n"), "{proposed}");
    let after = root.infer();
    assert_eq!(
        leftovers(&after),
        ["docs/lone/x.md  alone in its directory"],
        "{after}"
    );
}

/// #2250: a directory named for a YAML word keeps its name through resolve.
///
/// A plain `null` in the place of a string is YAML's null and has no text to
/// fall back to, so before #2250 the pasted fragment failed to resolve. A plain
/// `true`, `2024` or `0x1f` resolved only because the resolver types a scalar
/// by the meta-schema; the textual assertions hold those, because the resolve
/// alone passed for them.
#[test]
fn a_directory_named_null_true_or_a_year_keeps_its_name_through_resolve() {
    const OLD: &str = "---\ntitle: An old decision\n---\n\n## Context\n\nThen.\n";
    const NAMES: [&str; 4] = ["null", "true", "2024", "0x1f"];
    let files: Vec<(String, &str)> = NAMES
        .iter()
        .flat_map(|name| {
            [
                (format!("docs/{name}/1.md"), OLD),
                (format!("docs/{name}/2.md"), OLD),
            ]
        })
        .collect();
    // A front-matter key is a name the facet lists carry, so a key named
    // `null` in every document and `true` and `2024` in one of them reach
    // `require` and `optional` the same way.
    const KEYS_ALL: &str =
        "---\ntitle: Keys\nnull: a\ntrue: b\n2024: c\n---\n\n## Context\n\nThen.\n";
    const KEYS_ONE: &str = "---\ntitle: Keys\nnull: a\n---\n\n## Context\n\nThen.\n";
    let mut files: Vec<(&str, &str)> = files.iter().map(|(p, t)| (p.as_str(), *t)).collect();
    files.push(("docs/keys/1.md", KEYS_ALL));
    files.push(("docs/keys/2.md", KEYS_ONE));
    let root = Root::over("yaml-words", &files);
    root.overlay("");
    root.resolve();
    let proposed = fragment(&root.infer());
    for name in NAMES {
        for table in ["purposes", "kinds", "shelves"] {
            assert!(
                proposed.contains(&format!("  {table}.{name}:\n")),
                "{table}.{name}:\n{proposed}"
            );
        }
        assert!(
            proposed.contains(&format!("    purpose: \"{name}\"\n")),
            "{name}:\n{proposed}"
        );
        assert!(
            proposed.contains(&format!("    kind: \"{name}\"\n")),
            "{name}:\n{proposed}"
        );
    }
    assert!(
        proposed.contains("      require: [\"title\", \"null\"]\n"),
        "{proposed}"
    );
    assert!(
        proposed.contains("      optional: [\"true\", \"2024\"]\n")
            || proposed.contains("      optional: [\"2024\", \"true\"]\n"),
        "{proposed}"
    );

    root.overlay(&proposed);
    root.resolve();
    let explained = text(&root.run(&["explain", "docs/keys/1.md"]).stdout);
    assert!(explained.contains("\n  kind keys\n"), "{explained}");
    for name in NAMES {
        let explained = text(&root.run(&["explain", &format!("docs/{name}/1.md")]).stdout);
        assert!(
            explained.contains(&format!("\n  kind {name}\n")),
            "{name}:\n{explained}"
        );
    }
}

#[test]
fn infer_proposes_nothing_where_every_file_is_shelved() {
    let root = Root::over(
        "shelved",
        &[(
            "docs/decisions/0001-one.md",
            "---\nstatus: current\nstatus_since: 2026-01-01\nlast_verified: 2026-01-01\nsummary: One choice.\n---\n\n# One\n\n## Context\n\nA.\n\n## Decision\n\nB.\n\n## Consequences\n\nC.\n",
        )],
    );
    root.overlay("");
    root.resolve();
    let report = root.infer();
    assert!(
        report.contains("every file the census walked classified, so there is nothing to propose"),
        "{report}"
    );
    assert!(!report.contains("under the `add:` key"), "{report}");
}

/// A document a declared shelf reaches but cannot type is left over with the
/// reason resolution stopped on, and no fragment claims it, although each one
/// carries front matter and the three share a directory. Each of the three
/// discriminator stops is here: no value, a value the shelf does not admit,
/// and a sequence. The other two stops on a shelf, a tie and an abstract kind,
/// are refused by `taxonomy resolve`, so `propose.rs` holds them in-process.
#[test]
fn a_shelved_file_the_census_cannot_type_is_left_with_its_own_reason() {
    const DOC: &str = "---\ntitle: A page\nowner: ops\n---\n\n# A page\n";
    let root = Root::over(
        "shelved-untyped",
        &[
            ("docs/mixed/none.md", DOC),
            (
                "docs/mixed/other.md",
                "---\ntitle: A page\ntier: nonsense\n---\n\n# A page\n",
            ),
            (
                "docs/mixed/seq.md",
                "---\ntitle: A page\ntier: [decision]\n---\n\n# A page\n",
            ),
        ],
    );
    root.overlay(concat!(
        "  facets.tier: {volatility: mutable}\n",
        "  shelves.mixed: {path: \"docs/mixed/*.md\", homogeneous: false, discriminator: tier, kinds: [decision]}\n",
    ));
    root.resolve();
    let report = root.infer();
    assert!(!report.contains("under the `add:` key"), "{report}");
    assert_eq!(
        leftovers(&report),
        [
            "docs/mixed/none.md  discriminator",
            "docs/mixed/other.md  discriminator",
            "docs/mixed/seq.md  discriminator",
        ],
        "{report}"
    );
}

/// Each finding a check reports under `rule`, as its path and its `escape`,
/// sorted. A finding of the JSON report is one object of flat members, so
/// the members read between two braces belong to one finding, and an object
/// of another section that names no `rule` belongs to none.
fn findings_under(check: &str, rule: &str) -> Vec<(String, String)> {
    let mut found = Vec::new();
    let (mut current, mut path, mut escape) = (String::new(), String::new(), String::new());
    let member = |line: &str, key: &str| {
        line.strip_prefix(&format!("\"{key}\": \""))
            .map(|value| value.trim_end_matches(['"', ',']).to_owned())
    };
    for line in check.lines() {
        let line = line.trim();
        if line.starts_with(['{', '}']) {
            if current == rule && !path.is_empty() {
                found.push((path.clone(), escape.clone()));
            }
            current.clear();
            path.clear();
            escape.clear();
        } else if let Some(value) = member(line, "rule") {
            current = value;
        } else if let Some(value) = member(line, "path") {
            path = value;
        } else if let Some(value) = member(line, "escape") {
            escape = value;
        }
    }
    found.sort_unstable();
    found
}

/// A proposed kind declares no identifier scheme, because a scheme names no
/// document: only an `id` value does, and the engine allocates none. So a
/// proposed kind with a document that writes no `id` fails
/// `identifier.unusable` once the fragment resolves, in one finding on the lock
/// (#2352). The fragment says so on the block, with the count, and names the
/// second `infer --write` run that records each such pair as adoption debt.
/// Without the comment, an adopter who pastes the fragment meets an error that
/// nothing told them about (#2062). An `id` that is a sequence names no
/// document either, so the count reads it as none, and the check reports it on
/// its own path.
#[test]
fn the_fragment_names_the_documents_that_write_no_id_and_the_run_that_records_them() {
    const GUIDE: &str = "---\nid: G-1\ntitle: A guide\n---\n\n# A guide\n";
    const GUIDE_TWO: &str = "---\nid: G-2\ntitle: Another guide\n---\n\n# Another guide\n";
    const LISTED: &str = "---\nid: [M-1]\ntitle: A memo\n---\n\n# A memo\n";
    const NAMED: &str = "---\nid: M-2\ntitle: Another memo\n---\n\n# Another memo\n";
    let root = Root::over(
        "identifiers",
        &[
            ("docs/runbooks/a.md", RUNBOOK),
            ("docs/runbooks/b.md", RUNBOOK),
            ("docs/runbooks/c.md", RUNBOOK_NO_SERVICE),
            ("docs/guides/one.md", GUIDE),
            ("docs/guides/two.md", GUIDE_TWO),
            ("docs/memos/listed.md", LISTED),
            ("docs/memos/named.md", NAMED),
        ],
    );
    root.overlay("");
    root.resolve();
    let report = root.infer();
    let proposed = fragment(&report);

    // The comment line sits directly under the evidence line of each block
    // that holds a document with no usable `id`, and under no other.
    let lines: Vec<&str> = proposed.lines().collect();
    let evidence = |at: &str| {
        lines
            .iter()
            .position(|line| line.starts_with(&format!("  # {at}: ")))
            .unwrap_or_else(|| panic!("a block for {at}:\n{proposed}"))
    };
    let named = lines[evidence("docs/runbooks") + 1];
    assert!(
        named.starts_with("  # 3 of the 3 documents write no `id` that is one value"),
        "the runbooks block names the gap:\n{proposed}"
    );
    assert!(
        named.contains("identifier.unusable") && named.contains("headwater infer --write"),
        "the comment names the rule and the run:\n{proposed}"
    );
    assert!(
        lines[evidence("docs/memos") + 1]
            .starts_with("  # 1 of the 2 documents writes no `id` that is one value"),
        "the memo with a sequence for its `id` is counted:\n{proposed}"
    );
    assert!(
        !lines[evidence("docs/guides") + 1].starts_with("  #"),
        "every guide writes `id`, so its block names no gap:\n{proposed}"
    );
    assert_eq!(
        proposed.matches("no `id` that is one value").count(),
        2,
        "two blocks have the gap:\n{proposed}"
    );
    assert!(
        report.contains("and run `headwater infer --write --owner <name>` again"),
        "the report names the second run:\n{report}"
    );

    // The fragment goes in unchanged and resolves, and the check reports the
    // gap the comment named: the runbooks as one finding on the lock, the
    // listed memo on its own path, and no guide.
    root.overlay(&proposed);
    root.resolve();
    let check = text(&root.run(&["check", "--format", "json"]).stdout);
    let unnamed = |escape: &str| {
        [".headwater/taxonomy.lock", "docs/memos/listed.md"]
            .map(|path| (path.to_owned(), escape.to_owned()))
            .to_vec()
    };
    assert_eq!(
        findings_under(&check, "identifier.unusable"),
        unnamed("none"),
        "{check}"
    );
    assert!(
        check.contains("3 of the 3 documents of the kind write no `id`"),
        "the finding on the lock counts the runbooks:\n{check}"
    );
    // The finding names the key the fragment left the adopter to supply.
    assert!(
        check.contains("write one identifier of this document under the `id` key"),
        "{check}"
    );

    // The second run the comment names records each pair as debt, and the
    // strict check then passes. The run takes today's date, because a task
    // dated in the past expires against the check's clock and fails it.
    let write = root.run(&["infer", "--write", "--owner", "t"]);
    assert_eq!(
        write.status.code(),
        Some(0),
        "infer --write: {}",
        text(&write.stderr)
    );
    let strict = root.run(&["check", "--strict", "--format", "json"]);
    let held = text(&strict.stdout);
    assert_eq!(strict.status.code(), Some(0), "{held}");
    assert_eq!(
        findings_under(&held, "identifier.unusable"),
        unnamed("migration-pending"),
        "an adoption task holds each pair:\n{held}"
    );
}

// `infer --headers`: a header proposed for each existing file (#2785).

const NYGARD: &str = "# 1. Use a \"flat\" file\n\nDate: 2024-02-03\n\n## Status\n\nAccepted\n\n## Context\n\nA.\n\n## Decision\n\nB.\n\n## Consequences\n\nC.\n";
const INLINE: &str = "# ADR 002: Keep one queue\n\nStatus: Proposed\nDate: 2024-03-04\n\n## Context\n\nA.\n\n## Decision\n\nB.\n\n## Consequences\n\nC.\n";
const BULLETS: &str = "# Name each host\n\n* **Status**: approved\n* **Date**: 2024-05-06\n\n## Context\n\nA.\n\n## Decision\n\nB.\n\n## Consequences\n\nC.\n";

/// The tree of `files` over the shipped package, with a namespace and a lock.
fn shelved(label: &str, files: &[(&str, &str)]) -> Root {
    let root = Root::over(label, files);
    root.overlay("");
    root.resolve();
    root
}

impl Root {
    fn read(&self, path: &str) -> String {
        std::fs::read_to_string(self.at.join(path)).expect("the file reads")
    }

    /// Run `infer --headers docs/decisions` with `more`, and require exit 0.
    fn headers(&self, more: &[&str]) -> String {
        let mut args = vec!["infer", "--headers", "docs/decisions"];
        args.extend(more);
        let run = self.run(&args);
        assert_eq!(run.status.code(), Some(0), "{}", text(&run.stderr));
        text(&run.stdout)
    }

    /// The exit status of a strict run, and each `rule path` it fails on.
    fn strict(&self) -> (Option<i32>, Vec<String>) {
        let status = self.run(&["check", "--strict"]).status.code();
        let json = self.run(&["check", "--format", "json"]);
        let mut errors: Vec<String> = Vec::new();
        for finding in text(&json.stdout).split("\"rule\":").skip(1) {
            let field = |name: &str| {
                let rest = finding.split(&format!("\"{name}\":")).nth(1)?;
                rest.split('"').nth(1).map(str::to_string)
            };
            if field("severity").as_deref() == Some("error") {
                let rule = finding.split('"').nth(1).expect("a rule");
                errors.push(format!(
                    "{rule} {} {}",
                    field("path").unwrap_or_default(),
                    field("message").unwrap_or_default()
                ));
            }
        }
        errors.sort();
        (status, errors)
    }
}

/// The decisive case of #2785: a folder of plain decision records gets a
/// header that a strict run passes once a person has accepted it, or once the
/// missing values are held as debt, and not before.
#[test]
fn infer_headers_a_folder_of_plain_decision_records_and_strict_passes_after_acceptance() {
    let paths = [
        "docs/decisions/0001-flat-file.md",
        "docs/decisions/0002-one-queue.md",
        "docs/decisions/adr-003-host-names.md",
    ];
    let files = [(paths[0], NYGARD), (paths[1], INLINE), (paths[2], BULLETS)];
    let root = shelved("headers-decisive", &files);

    let plan = root.headers(&[]);
    assert!(plan.contains("nothing was written"), "{plan}");
    for (path, before) in files {
        assert_eq!(
            root.read(path),
            before,
            "{path} is unchanged with no --write"
        );
    }

    root.headers(&["--write"]);
    let header = |id, title, status, since| {
        format!(
            "---\nid: {id} # proposed, from the file name\ntitle: {title} # proposed, from the first heading\nstatus: {status} # proposed, from the status line\nstatus_since: {since} # proposed, from the date line\nprovenance:\n  warrant: asserted\n---\n\n"
        )
    };
    let written = [
        header(
            "ACME-DR-0001",
            r#""Use a \"flat\" file""#,
            "current",
            "2024-02-03",
        ) + NYGARD,
        header("ACME-DR-0002", "\"Keep one queue\"", "draft", "2024-03-04") + INLINE,
        header(
            "ACME-DR-0003",
            "\"Name each host\"",
            "current",
            "2024-05-06",
        ) + BULLETS,
    ];
    for (path, now) in paths.iter().zip(&written) {
        assert_eq!(&root.read(path), now, "{path}");
    }

    let fix = root.run(&["check", "--fix"]);
    assert_eq!(fix.status.code(), Some(0), "{}", text(&fix.stderr));
    for (path, now) in paths.iter().zip(&written) {
        assert_eq!(&root.read(path), now, "`--fix` keeps the marks of {path}");
    }
    let (status, errors) = root.strict();
    assert_eq!(status, Some(1), "{errors:?}");
    assert_eq!(errors.len(), 6, "{errors:#?}");
    for path in paths {
        for facet in ["summary", "last_verified"] {
            assert!(
                errors.iter().any(|error| error
                    .starts_with(&format!("facet.required.missing {path} "))
                    && error.contains(&format!("`{facet}`"))),
                "{path} {facet}: {errors:#?}"
            );
        }
    }

    // One end: a person reads each document and accepts it.
    let debt = shelved("headers-decisive-debt", &files);
    for (path, now) in paths.iter().zip(&written) {
        let accepted: String = now
            .lines()
            .map(|line| match line.split_once(" # proposed, from ") {
                Some((value, _)) => format!("{value}\n"),
                None if line == "  warrant: asserted" => "  warrant: accepted\n  accepted_by: j.doe\nsummary: \"One choice, with its reason.\"\nlast_verified: 2024-06-01\n".to_string(),
                None => format!("{line}\n"),
            })
            .collect();
        assert!(!accepted.contains("# proposed"), "{accepted}");
        std::fs::write(root.at.join(path), accepted).expect("the acceptance writes");
    }
    assert_eq!(root.strict(), (Some(0), Vec::new()));

    // The other end: the missing values become adoption debt.
    debt.headers(&["--write"]);
    debt.run(&["check", "--fix"]);
    let infer = debt.run(&["infer", "--write", "--owner", "t"]);
    assert_eq!(infer.status.code(), Some(0), "{}", text(&infer.stderr));
    assert_eq!(debt.strict().0, Some(0));
    assert_eq!(
        debt.read(".headwater/taxonomy.lock")
            .matches("rule: facet.required.missing")
            .count(),
        3,
        "one pair for each record"
    );
}

/// The part of a report that is about one file.
fn about<'a>(report: &'a str, path: &str) -> &'a str {
    report
        .split("\n\n")
        .find(|part| part.starts_with(&format!("{path}  kind ")))
        .unwrap_or_else(|| panic!("{path} has no header in\n{report}"))
}

/// Each row is one page, what its header holds, and what it leaves. A value
/// the page does not state on its own terms is left out with the reason.
#[test]
fn infer_headers_leaves_out_each_value_a_page_does_not_state() {
    let page = |status: &str, date: &str| format!("# T\n\nDate: {date}\n\n## Status\n\n{status}\n");
    let rows: Vec<(&str, String, &[&str], &[&str])> = vec![
        // The identifier.
        ("0010-a.md", page("Accepted", "2024-01-02"), &["id: ACME-DR-0010 #", "status: current #", "status_since: 2024-01-02 #"], &[]),
        ("0011-a.md", page("Accepted", "2024-01-02"), &["id: docs/decisions/0011-b.md has the same number"], &["ACME-DR-0011 #"]),
        ("0011-b.md", page("Accepted", "2024-01-02"), &["id: docs/decisions/0011-a.md has the same number"], &["ACME-DR-0011 #"]),
        ("0015-a.md", "# T\n".into(), &["id: two files of this run get ACME-DR-0015"], &["ACME-DR-0015 #"]),
        ("old/0015-a.md", "# T\n".into(), &["id: two files of this run get ACME-DR-0015"], &["ACME-DR-0015 #"]),
        ("0012-spent.md", "# T\n".into(), &["id: ACME-DR-0012 is already used, by docs/decisions/holder.md"], &["ACME-DR-0012 #"]),
        ("0013-claimed.md", "# T\n".into(), &["id: ACME-DR-0013 is already used, by a claim file"], &["ACME-DR-0013 #"]),
        ("0014-former.md", "# T\n".into(), &["id: ACME-DR-0014 is already used, by docs/decisions/holder.md"], &["ACME-DR-0014 #"]),
        ("12345-wide.md", "# T\n".into(), &["id: the number 12345 does not fit"], &["id: ACME"]),
        ("2024-03-04-dated.md", "# T\n".into(), &["id: the file name does not open with one number"], &["id: ACME"]),
        // The title.
        ("0020-t.md", "## Status\n\nAccepted\n".into(), &["status: current #"], &["title:"]),
        ("0021-t.md", "```\n# Fenced\n```\n\n# 21. Say \"a\\b\" #1: yes\n".into(), &[r#"title: "Say \"a\\b\" #1: yes" #"#], &["Fenced"]),
        ("0022-t.md", "# A \u{1b}[31mred title\n\nStatus: Accepted\n".into(), &["status: current #"], &["title:", "\u{1b}"]),
        // The state.
        ("0030-s.md", page("Rejected", "2024-01-02"), &["status: the status names no one state that the kind permits: `Rejected`", "status_since: no state is proposed"], &["status: current"]),
        ("0031-s.md", page("Accepted, superseded by 0010", "2024-01-02"), &["status: the status names no one state", "the status line names a replacement"], &["# proposed, from the status"]),
        ("0032-s.md", page("Accepted\n\nSuperceded by 0010", "2024-01-02"), &["status: the text near the status names another state or a replacement: `Superceded by 0010`"], &["# proposed, from the status"]),
        ("0033-s.md", page("Superseded by [T](0010-a.md)", "2024-01-02"), &["status: superseded #", "status_since: the record ended", "the status line names a replacement"], &["2024-01-02"]),
        ("0034-s.md", page("Not accepted", "2024-01-02"), &["status: the status names no one state"], &["status: current"]),
        ("0035-s.md", page("Partly superseded", "2024-01-02"), &["status: the status names no one state"], &["status: superseded"]),
        ("0036-s.md", page("- 2024: Proposed\n- Accepted", "2024-01-02"), &["status: the status names no one state"], &["# proposed, from the status"]),
        ("0037-s.md", page("Proposed\n\nAccepted", "2024-01-02"), &["status: the text near the status names another state or a replacement: `Accepted`"], &["# proposed, from the status"]),
        ("0038-s.md", "# T\n\nStatus: Proposed\n\n## Status\n\nAccepted\n".into(), &["status: the status names no one state"], &["# proposed, from the status"]),
        ("0039-s.md", "# T\n\n```\nStatus: Accepted\n```\n\n> Status: Accepted\n\n<!-- Status: Accepted -->\n".into(), &["status: the file has no status line"], &["status: current"]),
        ("0040-s.md", "# T\n\n## Notes\n\nStatus: Accepted\n".into(), &["status: the file has no status line"], &["status: current"]),
        ("0041-s.md", "# T\n\n## Status: DRAFT\n".into(), &["status: draft #", "status_since: the file has no `Date:` line"], &[]),
        ("0042-s.md", page("Accepted\n\nProposed by the platform team.", "2024-01-02"), &["status: the text near the status names another state or a replacement: `Proposed by the platform team.`"], &[]),
        ("0043-s.md", page("Accepted. The team proposed it first.", "2024-01-02"), &["status: the status names no one state"], &[]),
        ("0044-s.md", page("Accepted\n\nThe team proposed it first.", "2024-01-02"), &["status: the text near the status names another state or a replacement: `The team proposed it first.`"], &["# proposed, from the status"]),
        ("0045-s.md", page("discharged", "2024-01-02"), &["status: the status names no one state"], &["status: discharged"]),
        ("0046-s.md", page("accepted-with-changes", "2024-01-02"), &["status: current #"], &[]),
        ("0047-s.md", "# T\n\n## Status:\n\nAccepted\n".into(), &["status: current #"], &[]),
        ("0048-s.md", "# T\n\n**Status:** *Accepted*\n".into(), &["status: current #"], &[]),
        ("0049-s.md", page("Proposed\n\n2020-03-01: Accepted", "2024-01-02"), &["status: the text near the status names another state or a replacement: `2020-03-01: Accepted`"], &["# proposed, from the status"]),
        ("0050-s.md", page("Proposed\n\nUpdate: Accepted by the board.", "2024-01-02"), &["status: the text near the status names another state or a replacement: `Update: Accepted by the board.`"], &["# proposed, from the status"]),
        ("0051-s.md", page("- [ ] Proposed\n- [x] Accepted", "2024-01-02"), &["status: the text near the status names another state or a replacement: `[x] Accepted`"], &["# proposed, from the status"]),
        ("0052-s.md", page("* Proposed: 2020-01-01\n* Then on 2020-02-02 it was accepted", "2024-01-02"), &["status: the text near the status names another state or a replacement: `Then on 2020-02-02 it was accepted`"], &["# proposed, from the status"]),
        ("0053-s.md", page("Proposed.\n\n**Decision:** accepted on 2021-04-04.", "2024-01-02"), &["status: the text near the status names another state or a replacement: `Decision: accepted on 2021-04-04.`"], &["# proposed, from the status"]),
        ("0054-s.md", page("~~Accepted~~", "2024-01-02"), &["status: a part of the status is struck through: `Accepted"], &["# proposed, from the status"]),
        ("0055-s.md", page("Accepted\n\n~~by the board~~", "2024-01-02"), &["status: a part of the text near the status is struck through: `by the board`"], &["# proposed, from the status"]),
        ("0056-s.md", page("Accepted\n\nThe board accepted it in March.", "2024-01-02"), &["status: current #"], &[]),
        ("0057-s.md", "# T\n\n## Status: ~~Accepted~~\n".into(), &["status: a part of the status is struck through: `Accepted"], &["# proposed, from the status"]),
        ("0058-s.md", page("~~**Accepted**~~", "~~2024-01-02~~"), &["status: a part of the status is struck through: `Accepted"], &["status_since: 2024"]),
        ("0059-s.md", page("Accepted ~ 2 years ago", "2024-01-02"), &["status: current #"], &[]),
        ("0060-s.md", page("Accepted ~~*in* March~~", "2024-01-02"), &["status: a part of the status is struck through: `Accepted"], &["# proposed, from the status"]),
        ("0061-s.md", "# T\n\n~~Deciders: a\nStatus: Accepted\nDate: 2024-01-02~~\n".into(), &["status: a part of the status is struck through: `Accepted`", "status_since: the file has no `Date:` line"], &["status: current"]),
        ("0062-s.md", "# T\n\n~~Deciders: *a*~~\nStatus: Accepted\n".into(), &["status: a part of the text near the status is struck through: `Deciders: a`"], &["# proposed, from the status"]),
        ("0063-s.md", page("Proposed\n\n| When | What |\n|---|---|\n| 2020-03-01 | Accepted |", "2024-01-02"), &["status: the text near the status names another state or a replacement: `Accepted`"], &["# proposed, from the status"]),
        ("0064-s.md", page("Proposed\n\n### Update\n\nAccepted on 2020-03-01.", "2024-01-02"), &["status: the text near the status names another state or a replacement: `Accepted on 2020-03-01.`"], &["# proposed, from the status"]),
        ("0065-s.md", page("Proposed\n\n### Accepted 2020-03-01\n\nBy the board.", "2024-01-02"), &["status: the text near the status names another state or a replacement: `Accepted 2020-03-01`"], &["# proposed, from the status"]),
        ("0066-s.md", page("Proposed\n\n> Accepted by the board.", "2024-01-02"), &["status: the text near the status names another state or a replacement: `Accepted by the board.`"], &["# proposed, from the status"]),
        ("0067-s.md", page("> Proposed\n\nAccepted", "2024-01-02"), &["status: the text near the status names another state or a replacement: `Proposed`"], &["# proposed, from the status"]),
        ("0068-s.md", page("Proposed\n\nDate: 2020-03-01, accepted", "2024-01-02"), &["status: the text near the status names another state or a replacement: `Date: 2020-03-01, accepted`"], &["# proposed, from the status"]),
        ("0069-s.md", page("Proposed\n\n```\nAccepted\n```", "2024-01-02"), &["status: the text near the status names another state or a replacement: `Accepted`"], &["# proposed, from the status"]),
        ("0070-s.md", page("Proposed\n\n<details>\nAccepted in 2020\n</details>", "2024-01-02"), &["status: the text near the status names another state or a replacement: `Accepted in 2020`"], &["# proposed, from the status"]),
        ("0071-s.md", page("Proposed\n\nUnder review.\n\nAccepted 2020", "2024-01-02"), &["status: the text near the status names another state or a replacement: `Accepted 2020`"], &["# proposed, from the status"]),
        ("0072-s.md", page("Accepted\n\n## Context\n\nIt was proposed in 2019.", "2024-01-02"), &["status: current #"], &[]),
        ("0073-s.md", page("Accepted\n\n<!-- Proposed\nor rejected --> <!-- superseded -->\n\nIn <!-- draft --> March.\n\n# More\n\nRejected", "2024-01-02"), &["status: current #"], &[]),
        ("0074-s.md", "# T\n\nStatus: Proposed, then\naccepted in 2020.\n".into(), &["status: the text near the status names another state or a replacement: `accepted in 2020.`"], &["# proposed, from the status"]),
        ("0075-s.md", "# T\n\nStatus: Proposed\nUpdate: accepted in 2020\n".into(), &["status: the text near the status names another state or a replacement: `Update: accepted in 2020`"], &["# proposed, from the status"]),
        ("0076-s.md", "# T\n\n* Status: Proposed\n* Accepted: 2020-03-01\n".into(), &["status: the text near the status names another state or a replacement: `Accepted: 2020-03-01`"], &["# proposed, from the status"]),
        ("0077-s.md", "# T\n\n1. Status: Proposed\n\n2. Accepted in 2020\n".into(), &["status: the text near the status names another state or a replacement: `Accepted in 2020`"], &["# proposed, from the status"]),
        ("0078-s.md", "# T\n\n* Status: Accepted\n\nThe proposed design is small.\n".into(), &["status: the text near the status names another state or a replacement: `The proposed design is small.`"], &["# proposed, from the status"]),
        ("0079-s.md", "# T\n\nStatus: Accepted\n\nThe proposed design is small.\n\n* It was proposed in 2019.\n".into(), &["status: the text near the status names another state or a replacement: `The proposed design is small.`, `It was proposed in 2019.`"], &["# proposed, from the status"]),
        ("0080-s.md", page("<del>Accepted</del>", "2024-01-02"), &["status: a part of the status is struck through: `Accepted`"], &["# proposed, from the status"]),
        ("0081-s.md", page("<S class=\"x\">Accepted</S> in March", "2024-01-02"), &["status: a part of the status is struck through: `Accepted in March`"], &["# proposed, from the status"]),
        ("0082-s.md", page("<del>\n\nAccepted\n\n</del>", "2024-01-02"), &["status: a part of the status is struck through: `Accepted`"], &["# proposed, from the status"]),
        ("0083-s.md", page("~Accepted~", "2024-01-02"), &["status: a part of the status is struck through: `Accepted`"], &["# proposed, from the status"]),
        ("0084-s.md", page("~~[Accepted](x.md)~~", "2024-01-02"), &["status: a part of the status is struck through: `Accepted`"], &["# proposed, from the status"]),
        ("0085-s.md", page("~~`Accepted`~~", "2024-01-02"), &["status: a part of the status is struck through: `Accepted`"], &["# proposed, from the status"]),
        ("0086-s.md", page("Accepted\n\nAbout ~5 services move, and <span>~6</span> stay.", "2024-01-02"), &["status: current #"], &[]),
        ("0087-s.md", page("Accepted\n\n<!-- <del> --> It holds.", "2024-01-02"), &["status: current #"], &[]),
        ("0088-s.md", "# T\n\n<del>Old.</del>\n\nStatus: Accepted\n".into(), &["status: a part of the text near the status is struck through: `Old.`"], &["# proposed, from the status"]),
        ("0089-s.md", "# T\n\nStatus: Accepted\nDate: ~~2024-01-02~~\n".into(), &["status: a part of the text near the status is struck through: `Date: 2024-01-02`", "status_since: the file has no `Date:` line"], &[]),
        ("0090-s.md", "# T\n\nStatus: Accepted\n\n* It was proposed in 2019.\n".into(), &["status: the text near the status names another state or a replacement: `It was proposed in 2019.`"], &["# proposed, from the status"]),
        ("0091-s.md", page("Accepted\n\n<!-- a --> Rejected in 2020", "2024-01-02"), &["status: the text near the status names another state or a replacement: `--> Rejected in 2020`"], &["# proposed, from the status"]),
        ("0092-s.md", page("Accepted\n\n<div>In <del>March</del></div>", "2024-01-02"), &["status: a part of the text near the status is struck through: `<div>In <del>March</del></div>`"], &["# proposed, from the status"]),
        ("0093-s.md", "# T\n\nStatus: Accepted\n\nIt holds <del>two</del> ideas.\n".into(), &["status: a part of the text near the status is struck through: `It holds two ideas.`"], &["# proposed, from the status"]),
        ("0094-s.md", page("Accepted<del></del>", "2024-01-02"), &["status: current #"], &[]),
        ("0095-s.md", page("Accepted. It drops `<del>` and \\<s> tags.", "2024-01-02"), &["status: current #"], &[]),
        ("0096-s.md", "# T\r\n\r\n## Status\r\n\r\nAccepted\r\n\r\n<!-- Proposed\r\n<del> -->\r\n\r\nIt holds.\r\n".into(), &["status: current #"], &[]),
        ("0097-s.md", page("Accepted in 2020<br>Rejected in 2021", "2024-01-02"), &["status: the status names no one state that the kind permits: `Accepted in 2020 Rejected in 2021`"], &["# proposed, from the status"]),
        ("0098-s.md", page("<del>Accepted", "2024-01-02"), &["status: a part of the status is struck through: `Accepted`"], &["# proposed, from the status"]),
        ("0099-s.md", "# T\n\n## Status\n\nAccepted <del>\n\n</del>\nIt holds.\n".into(), &["status: current #"], &[]),
        ("0100-s.md", "# T\n\nSuperseded by: ADR 7\nStatus: Accepted\n".into(), &["status: the text near the status names another state or a replacement: `Superseded by: ADR 7`"], &["# proposed, from the status"]),
        ("0101-s.md", "# T\n\nStatus: Accepted\nSuperseded by: ADR 7\n".into(), &["status: the text near the status names another state or a replacement: `Superseded by: ADR 7`"], &["# proposed, from the status"]),
        ("0102-s.md", "# T\n\n- Accepted: 2020-03-01\n- Status: Proposed\n".into(), &["status: the text near the status names another state or a replacement: `Accepted: 2020-03-01`"], &["# proposed, from the status"]),
        ("0103-s.md", "# T\n\n- Status: Proposed\n- Accepted: 2020-03-01\n".into(), &["status: the text near the status names another state or a replacement: `Accepted: 2020-03-01`"], &["# proposed, from the status"]),
        ("0104-s.md", "# T\n\nAccepted: 2020-03-01\nStatus: Proposed\n".into(), &["status: the text near the status names another state or a replacement: `Accepted: 2020-03-01`"], &["# proposed, from the status"]),
        ("0105-s.md", "# T\n\nStatus: Proposed\nAccepted: 2020-03-01\n".into(), &["status: the text near the status names another state or a replacement: `Accepted: 2020-03-01`"], &["# proposed, from the status"]),
        ("0106-s.md", "# T\n\n~~old note~~\nStatus: Accepted\n".into(), &["status: a part of the text near the status is struck through: `old note`"], &["# proposed, from the status"]),
        ("0107-s.md", "# T\n\nStatus: Accepted\n~~old note~~\n".into(), &["status: a part of the text near the status is struck through: `old note`"], &["# proposed, from the status"]),
        ("0108-s.md", "# T\n\n- Status: Accepted\n\nThe board met.\n\n- Rejected: option B\n\n## Context\n".into(), &["status: the text near the status names another state or a replacement: `Rejected: option B`"], &["# proposed, from the status"]),
        ("0109-s.md", "# T\n\n| When | What |\n|---|---|\n| 2020 | Rejected |\n\nStatus: Accepted\n".into(), &["status: the text near the status names another state or a replacement: `Rejected`"], &["# proposed, from the status"]),
        ("0110-s.md", "# T\n\n> ## Rejected\n\nStatus: Accepted\n".into(), &["status: the text near the status names another state or a replacement: `Rejected`"], &["# proposed, from the status"]),
        ("0111-s.md", "# T\n\nStatus: Accepted\n\n```\nrejected\n```\n".into(), &["status: the text near the status names another state or a replacement: `rejected`"], &["# proposed, from the status"]),
        ("0112-s.md", "# T\n\n<div>\nRejected\n</div>\n\nStatus: Accepted\n".into(), &["status: the text near the status names another state or a replacement: `Rejected`"], &["# proposed, from the status"]),
        ("0113-s.md", "# T\n\nDate: 2024-01-02, rejected\n\nStatus: Accepted\n".into(), &["status: the text near the status names another state or a replacement: `Date: 2024-01-02, rejected`"], &["# proposed, from the status"]),
        ("0114-s.md", "# T\n\nStatus: Accepted\n\n## Context\n\nThe ~~first~~ idea was rejected.\n".into(), &["status: current #"], &[]),
        ("0115-s.md", "# T\n\nStatus: Accepted\n\n# Rejected ideas\n\nNone.\n".into(), &["status: current #"], &[]),
        ("0116-s.md", "# T\n\nSuperseded by: ADR 7\n\n## Status\n\nAccepted\n".into(), &["status: the text near the status names another state or a replacement: `Superseded by: ADR 7`"], &["# proposed, from the status", "the status names no one state", "the status line names a replacement"]),
        ("0117-s.md", "# T\n\nStatus: Proposed\n\nAccepted-2020-03-01\n".into(), &["status: the text near the status names another state or a replacement: `Accepted-2020-03-01`"], &["# proposed, from the status"]),
        ("0118-s.md", "# T\n\nStatus: Proposed\n\n2020--accepted\n".into(), &["status: the text near the status names another state or a replacement: `2020--accepted`"], &["# proposed, from the status"]),
        ("0119-s.md", "# T\n\nStatus: Proposed\n\nIt_was_accepted2020\n".into(), &["status: the text near the status names another state or a replacement: `It_was_accepted2020`"], &["# proposed, from the status"]),
        ("0120-s.md", "# T\n\nStatus: Accepted-2020-03-01\n".into(), &["status: current #"], &[]),
        ("0121-s.md", "# Rejected ideas and ~~old~~ drafts\n\nStatus: Accepted\n".into(), &["status: current #"], &[]),
        ("0122-s.md", "Rejected in 2020.\n\n# T\n\nStatus: Accepted\n".into(), &["status: the text near the status names another state or a replacement: `Rejected in 2020.`"], &["# proposed, from the status"]),
        ("0123-s.md", "# T\n\n## Status\n\nProposed\n\n> ## Note\n\nAccepted\n".into(), &["status: the text near the status names another state or a replacement: `Accepted`"], &["# proposed, from the status"]),
        ("0124-s.md", "# T\n\n## Status\n\nDate: 2020-03-01\n\nAccepted\n".into(), &["status: current #", "status_since: 2020-03-01 #"], &[]),
        ("0125-s.md", "# T\n\nStatus: Accepted\nDeciders: a\nConsulted: b\nInformed: c\n\nIt was rejected later.\n".into(), &["status: the text near the status names another state or a replacement: `It was rejected later.`"], &["Deciders"]),
        ("0126-s.md", "# T\n\nStatus: Accepted\n\nOne idea.\n\nIt was ~~small~~ large.\n".into(), &["status: a part of the text near the status is struck through: `It was small large.`"], &["One idea"]),
        ("0127-s.md", "# T\n\n## Status\n\nAccepted\n\n## Context\n\nIt holds.\n\n## Status\n\nRejected\n".into(), &["status: the status names no one state"], &["# proposed, from the status"]),
        ("0128-s.md", "# T\n\nStatus: Accepted\n\n## Context\n\nIt holds.\n\n## Status\n\nThe board met.\n".into(), &["status: the status names no one state"], &["# proposed, from the status"]),
        ("0129-s.md", "# T\n\n~~Old.~~\n\nDate: 2024-01-02\n\n## Status\n\nAccepted\n".into(), &["status: a part of the text near the status is struck through: `Old.`", "status_since: no state"], &["# proposed, from the status"]),
        ("0130-s.md", "# T\n\nDate: 2024-01-02\n\n## ~~Status~~\n\nAccepted\n".into(), &["status: a part of the text near the status is struck through: `Status`", "status_since: no state"], &["# proposed, from the status"]),
        ("0131-s.md", "# T\n\n## <del>Status</del>\n\nAccepted\n".into(), &["status: a part of the text near the status is struck through: `Status`"], &["# proposed, from the status"]),
        ("0132-s.md", "# T\n\nStatus: Accepted\n\nThis replaced the old queue.\n".into(), &["status: the text near the status names another state or a replacement: `This replaced the old queue.`"], &["# proposed, from the status", "the status names no one state", "the status line names a replacement"]),
        ("0133-s.md", "# T\n\nStatus: Accepted. It replaced the old queue.\n".into(), &["status: the status names no one state that the kind permits: `Accepted. It replaced the old queue.`"], &["# proposed, from the status"]),
        ("0134-s.md", "# T\n\nStatus: Accepted\n\n- ADR\n  ```\n  x\n  ```\n  rejected\n".into(), &["status: the text near the status names another state or a replacement: `ADR rejected`"], &["# proposed, from the status", "the status names no one state", "the status line names a replacement"]),
        ("0135-s.md", "# T\n\n## Status\n\nAccepted\n\n- ADR\n  ***\n  rejected\n".into(), &["status: the text near the status names another state or a replacement: `ADR rejected`"], &["# proposed, from the status", "the status names no one state", "the status line names a replacement"]),
        ("0136-s.md", "# T\n\n## Status\n\nAcc**ept**ed <!-- a\nb -->in *March*2020\n".into(), &["status: current #"], &[]),
        ("0137-s.md", "# T\n\nStatus: Accepted\n\n~~Old.~~\n\nIt was proposed in May.\n".into(), &["status: a part of the text near the status is struck through: `Old.`"], &["# proposed, from the status", "in May"]),
        ("0138-s.md", "# T\n\nDate: 2020-01-02\n\n## Status: Accepted\n\nThe team agreed.\n".into(), &["status: current #", "status_since: 2020-01-02 #"], &[]),
        ("0139-s.md", page("Accepted\n\nObsoleted by [2. New](0002-new.md)", "2024-01-02"), &["status: the text near the status names another state or a replacement: `Obsoleted by 2. New`"], &["# proposed, from the status"]),
        ("0140-s.md", page("Accepted, obsoleted by ADR 2", "2024-01-02"), &["status: the status names no one state that the kind permits: `Accepted, obsoleted by ADR 2`"], &["# proposed, from the status"]),
        ("0141-s.md", page("Accepted\n\nSucceeded by [2. New](0002-new.md)", "2024-01-02"), &["status: the text near the status names another state or a replacement: `Succeeded by 2. New`"], &["# proposed, from the status"]),
        ("0142-s.md", page("Accepted\n\nReplacement: [2. New](0002-new.md)", "2024-01-02"), &["status: the text near the status names another state or a replacement: `Replacement: 2. New`"], &["# proposed, from the status"]),
        ("0143-s.md", page("Accepted\n\nSupersedes [1. Old](0001-old.md)", "2024-01-02"), &["status: current #"], &[]),
        ("0144-s.md", page("Superseded by [2. New](0002-new.md)\n\nObsoleted by ADR 3, the replacement", "2024-01-02"), &["status: superseded #"], &[]),
        ("0145-s.md", page("Superseded by ADR 5\n\nIt is deprecated.", "2024-01-02"), &["status: the text near the status names another state or a replacement: `It is deprecated.`"], &["# proposed, from the status"]),
        ("0146-s.md", page("Accepted\n\nReplacements: ADR 9 and ADR 10", "2024-01-02"), &["status: the text near the status names another state or a replacement: `Replacements: ADR 9 and ADR 10`"], &["# proposed, from the status"]),
        ("0147-s.md", page("Deprecated", "2024-01-02"), &["status: deprecated #"], &[]),
        ("0148-s.md", page("Proposed\n\nObsoleted by ADR 3", "2024-01-02"), &["status: the text near the status names another state or a replacement: `Obsoleted by ADR 3`"], &["# proposed, from the status"]),
        // A footnote is text near the status, and it states nothing itself (#2817).
        ("0149-s.md", "# T\n\nStatus: Accepted[^1]\n\n[^1]: Rejected.\n".into(), &["status: the text near the status names another state or a replacement: `Rejected.`"], &["# proposed, from the status"]),
        ("0150-s.md", "# T\n\n## Status\n\n[^1]: Accepted\n\nIt was agreed.\n".into(), &["status: the status names no one state that the kind permits: `It was agreed.`"], &["# proposed, from the status"]),
        ("0151-s.md", "# T\n\n## Status\n\n[^1]: Agreed.\n\nAccepted[^1]\n".into(), &["status: current #"], &[]),
        ("0152-s.md", "# T\n\nStatus: Accepted[^1]\n\n[^1]: Agreed.\n".into(), &["status: current #"], &[]),
        // A heading in a footnote opens no section and ends none (#2892), and a
        // footnote below a later section is not in the status region.
        ("0154-s.md", "# T\n\n## Status\n\nAccepted[^1]\n\n[^1]: ## Aside\n\nIt was rejected first.\n".into(), &["status: the text near the status names another state or a replacement: `It was rejected first.`"], &["# proposed, from the status"]),
        ("0155-s.md", "# T\n\n[^1]: ## Aside\n\nStatus: Accepted\n".into(), &["status: current #"], &[]),
        ("0156-s.md", "# T\n\nText[^1].\n\n[^1]: ## Status\n\n    Accepted\n".into(), &["status: the file has no status line"], &["# proposed, from the status"]),
        ("0157-s.md", "# T\n\nStatus: Accepted[^1]\n\n## Context\n\n[^1]: Rejected.\n".into(), &["status: current #"], &[]),
        ("0158-d.md", "# T\n\nStatus: Accepted[^1]\n\n[^1]: Date: 2020-01-02\n".into(), &["status_since: the file has no `Date:` line"], &["# proposed, from the date"]),
        ("0159-t.md", "Text[^1].\n\n[^1]: # Note title\n\n# Real title\n\nStatus: Accepted\n".into(), &["title: \"Real title\"", "status: current #"], &["Note title"]),
        ("0160-m.md", "# T\n\nText[^1].\n\n[^1]: ## Summary\n\n    One choice.\n".into(), &["summary: no `Summary` or `Abstract` heading"], &["One choice"]),
        // The date.
        ("0050-d.md", page("Accepted", "2 January 2024"), &["status_since: the `Date:` line is not one `YYYY-MM-DD` date"], &["# proposed, from the date"]),
        ("0051-d.md", page("Accepted", "2024-02-31"), &["status_since: the `Date:` line is not one"], &["# proposed, from the date"]),
        ("0052-d.md", page("Accepted\n\nDate: 2024-05-06", "2024-01-02"), &["status_since: the file has two `Date:` lines that disagree"], &["# proposed, from the date"]),
        ("0053-d.md", "# T\n\nStatus: Accepted\n\n## Log\n\nDate: 2024-01-02\n".into(), &["status_since: the file has no `Date:` line"], &["# proposed, from the date"]),
        // The summary.
        ("0060-m.md", "# T\n\n## Summary\n\nOne choice, e.g. this. A second\nsentence.\n".into(), &["summary: \"One choice, e.g. this.\" # proposed, from the Summary section"], &["second"]),
        ("0061-m.md", "# T\n\n## Abstract\n\n<!-- one line -->\n\nWrapped\nhere.\n".into(), &["summary: \"Wrapped here.\" # proposed, from the Abstract section"], &["one line"]),
        ("0062-m.md", "# T\n\nThe first sentence.\n\n## Summary\n\n- a list\n\nThen prose.\n".into(), &["summary: no `Summary` or `Abstract` heading"], &["first sentence", "Then prose"]),
        ("0063-m.md", "# T\n\n## Summary\n\n```\ncode\n```\n\nThen prose.\n".into(), &["summary: no `Summary` or `Abstract` heading"], &["Then prose"]),
        ("0153-m.md", "# T\n\n## Summary\n\n[^1]: A note.\n\nOne choice[^1].\n".into(), &["summary: \"One choice[^1].\" # proposed, from the Summary section"], &["A note"]),
    ];
    const HOLDER: &str = "---\nid: ACME-DR-0012\nformer_ids: [ACME-DR-0014]\n---\n\n# Holder\n";
    let paths: Vec<String> = rows
        .iter()
        .map(|(name, ..)| format!("docs/decisions/{name}"))
        .collect();
    let mut files: Vec<(&str, &str)> = paths
        .iter()
        .zip(&rows)
        .map(|(path, (_, text, ..))| (path.as_str(), text.as_str()))
        .collect();
    files.push(("docs/decisions/holder.md", HOLDER));
    files.push((
        ".headwater/ids/decision_id/ACME-DR-0013",
        "docs/decisions/gone.md\n",
    ));
    let root = shelved("headers-left-out", &files);
    let report = root.headers(&[]);
    let mut wrong = String::new();
    for (path, (_, _, holds, lacks)) in paths.iter().zip(&rows) {
        let part = about(&report, path);
        for held in holds.iter().filter(|held| !part.contains(**held)) {
            wrong.push_str(&format!("{path} holds {held}:\n{part}\n"));
        }
        for lacked in lacks.iter().filter(|lacked| part.contains(**lacked)) {
            wrong.push_str(&format!("{path} lacks {lacked}:\n{part}\n"));
        }
        assert!(
            part.contains("last_verified: no line of a file states it"),
            "{part}"
        );
    }
    assert!(wrong.is_empty(), "{wrong}");
    assert!(
        report.contains(&format!(
            "{} pages under docs/decisions\n  {} with a proposed header\n  1 with front matter already, not changed\n",
            rows.len() + 1,
            rows.len()
        )),
        "{report}"
    );
    assert!(
        report.contains(&format!("  last_verified 0 of {}\n", rows.len())),
        "{report}"
    );
}

/// The contract states a closed list of words that say a record ended. Each
/// one near an accepted status leaves the status out, and a part of one or
/// the wording of the record that took over does not.
#[test]
fn infer_headers_reads_each_word_that_the_contract_lists_as_an_end() {
    let contract = include_str!("../../../../docs/interfaces/headwater-infer.md");
    let list = contract
        .split_once("say that a record ended: ")
        .and_then(|(_, rest)| rest.split_once(". "))
        .expect("the contract lists the words")
        .0;
    let ended: Vec<&str> = list.split('`').skip(1).step_by(2).collect();
    assert_eq!(ended.len(), 16, "{list}");
    let lives = ["replace", "succeeds", "supersedes", "obsolescence"];
    let page = |word: &str| format!("# T\n\nStatus: Accepted\n\nIt has {word} here.\n");
    let words: Vec<&str> = ended.iter().chain(&lives).copied().collect();
    let files: Vec<(String, String)> = words
        .iter()
        .map(|word| (format!("docs/decisions/{word}.md"), page(word)))
        .collect();
    let named: Vec<(&str, &str)> = files.iter().map(|(p, t)| (&**p, &**t)).collect();
    let report = shelved("headers-ended", &named).headers(&[]);
    for (word, (path, _)) in words.iter().zip(&files) {
        let part = about(&report, path);
        let live = part.contains("status: current # proposed, from the status line");
        assert_eq!(live, lives.contains(word), "{word}\n{part}");
    }
}

/// What a write leaves alone: each byte below the header, the line ends and
/// the byte-order mark, and every file that is not a plain page of a shelf.
#[test]
fn infer_headers_writes_only_the_header_and_only_on_plain_pages() {
    const TYPED: &str = "---\nid: ACME-DR-0009\n---\n\n# Typed\n";
    const CRLF: &str = "# One\r\n\r\nStatus: Accepted\r\nDate: 2024-01-02\r\n\r\nA.\n";
    // YAML refuses U+FFFE, so the block with this title does not load.
    const ODD: &str = "# A \u{fffe} b\n";
    const MARKED: &str = "\u{feff}# Two\n\nStatus: Accepted\n";
    let root = Root::over(
        "headers-write",
        &[
            ("docs/decisions/0001-crlf.md", CRLF),
            ("docs/decisions/0002-bom.md", MARKED),
            ("docs/decisions/0003-end.md", "# Three"),
            ("docs/decisions/0006-odd.md", ODD),
            (
                "docs/decisions/0004-late.md",
                "\n---\ntitle: Late\n---\n\n# Late\n",
            ),
            (
                "docs/decisions/0005-toml.md",
                "+++\ntitle = \"T\"\n+++\n\n# Toml\n",
            ),
            ("docs/decisions/bare.md", "Nothing here is a value.\n"),
            ("docs/decisions/0009-typed.md", TYPED),
            (
                "docs/decisions/0010-broken.md",
                "---\nid: [\n---\n\n# Broken\n",
            ),
            (
                "docs/decisions/README.md",
                "<!-- headwater:generated shelf_index. Edit the corpus. -->\n\n# Index\n",
            ),
            (
                "docs/decisions/template.md",
                "# Template\n\nStatus: Accepted\n",
            ),
            ("docs/decisions/shape.svg", "<svg/>\n"),
            ("docs/loose/0001-x.md", "# Loose\n"),
        ],
    );
    root.overlay("");
    let config = root.read(".headwater/taxonomy.yml");
    let excluded = config.replacen(
        "  root: docs\n",
        "  root: docs\n  exclude:\n    - path: docs/decisions/template.md\n      reason: a template\n    - path: docs/decisions/shape.svg\n      reason: a picture\n",
        1,
    );
    assert_ne!(config, excluded, "{config}");
    std::fs::write(root.at.join(".headwater/taxonomy.yml"), excluded).expect("it writes");
    root.resolve();
    let untouched = [
        "0004-late.md",
        "0005-toml.md",
        "0006-odd.md",
        "bare.md",
        "0009-typed.md",
        "0010-broken.md",
        "README.md",
        "template.md",
    ];
    let before: Vec<String> = untouched
        .iter()
        .map(|name| root.read(&format!("docs/decisions/{name}")))
        .collect();

    let report = root.headers(&["--write"]);
    for line in [
        "  docs/decisions/0004-late.md: it opens with a `---` line",
        "  docs/decisions/0005-toml.md: it opens with a `+++` line",
        "  docs/decisions/bare.md: ",
        "  docs/decisions/0006-odd.md: the header composed for it did not read back as written",
        "11 pages under docs/decisions\n  3 with a proposed header\n  1 with front matter already, not changed\n  4 left, named above with the reason\n  1 generated, not changed\n  1 excluded, not changed\n  1 that this engine cannot read, not changed\n",
        "wrote 3 headers.",
        // `title` is proposed and is not required of a decision, so no row counts it.
        "\nrequired values, proposed of owed\n  id 3 of 3\n  status 2 of 3\n  status_since 1 of 3\n  summary 0 of 3\n  last_verified 0 of 3\n\n",
    ] {
        assert!(report.contains(line), "{line}:\n{report}");
    }
    for (name, text) in untouched.iter().zip(before) {
        assert_eq!(root.read(&format!("docs/decisions/{name}")), text, "{name}");
    }
    assert_eq!(root.read("docs/loose/0001-x.md"), "# Loose\n");

    let crlf = root.read("docs/decisions/0001-crlf.md");
    let block = crlf.strip_suffix(CRLF).expect("the page is unchanged");
    assert!(block.starts_with("---\r\nid: ACME-DR-0001 #"), "{block:?}");
    assert_eq!(block.matches('\n').count(), block.matches("\r\n").count());
    let marked = root.read("docs/decisions/0002-bom.md");
    assert!(
        marked.starts_with("\u{feff}---\nid: ACME-DR-0002 #"),
        "{marked:?}"
    );
    assert!(
        marked.ends_with("---\n\n# Two\n\nStatus: Accepted\n"),
        "{marked:?}"
    );
    assert!(root
        .read("docs/decisions/0003-end.md")
        .ends_with("---\n\n# Three"));

    // Every page the run wrote is a typed decision to the next command.
    let explained = root.run(&["explain", "ACME-DR-0002"]);
    assert_eq!(
        explained.status.code(),
        Some(0),
        "{}",
        text(&explained.stderr)
    );

    let now = [&crlf, &marked].map(String::clone);
    let again = root.headers(&["--write"]);
    assert!(again.contains("Nothing to write"), "{again}");
    assert_eq!(root.read("docs/decisions/0001-crlf.md"), now[0]);
    assert_eq!(root.read("docs/decisions/0002-bom.md"), now[1]);
}

/// A folder the verb cannot answer for is refused with exit 1 and no write,
/// and a flag of another mode of `infer` is refused by the grammar.
#[test]
fn infer_headers_refuses_a_folder_it_cannot_answer_for() {
    let root = shelved(
        "headers-refused",
        &[
            ("docs/decisions/0001-a.md", "# A\n"),
            ("docs/loose/0001-x.md", "# Loose\n"),
            ("docs/decisions-old/0002-b.md", "# B\n"),
        ],
    );
    let absolute = root.at.join("docs/decisions");
    let absolute = absolute.to_str().expect("the path is text");
    for (folder, why) in [
        ("docs/none", "is not a folder"),
        ("docs/decisions/0001-a.md", "is not a folder"),
        ("../x", "climbs above the repository root"),
        (absolute, "relative to the root"),
        (
            "docs/loose",
            "no declared shelf claims a file under `docs/loose`",
        ),
    ] {
        let run = root.run(&["infer", "--headers", folder, "--write"]);
        assert_eq!(run.status.code(), Some(1), "{folder}");
        assert_eq!(text(&run.stdout), "", "{folder}");
        assert!(
            text(&run.stderr).contains(why),
            "{folder}: {}",
            text(&run.stderr)
        );
    }
    for more in [
        &["--owner", "t"][..],
        &["--until", "2030-01-01"],
        &["--now", "2030-01-01"],
        &["--move", "a", "b"],
    ] {
        let mut args = vec!["infer", "--headers", "docs/decisions"];
        args.extend(more);
        assert_ne!(root.run(&args).status.code(), Some(0), "{more:?}");
    }
    assert_eq!(root.read("docs/decisions/0001-a.md"), "# A\n");

    // One folder, however the caller spells it.
    for folder in [
        "docs/decisions/",
        "./docs/decisions",
        "docs/loose/../decisions",
        "docs",
    ] {
        let run = root.run(&["infer", "--headers", folder]);
        let out = text(&run.stdout);
        assert!(
            out.contains("1 header proposed, and nothing was written"),
            "{folder}: {out}"
        );
        // A folder whose name only starts the same is no part of it.
        assert_eq!(
            folder == "docs",
            out.contains("docs/decisions-old"),
            "{folder}: {out}"
        );
    }
}

/// One file that does not open stops the run before any file changes.
#[cfg(unix)]
#[test]
fn infer_headers_writes_every_file_or_none() {
    use std::os::unix::fs::PermissionsExt;
    let paths = [
        "docs/decisions/0001-a.md",
        "docs/decisions/0002-b.md",
        "docs/decisions/0003-c.md",
    ];
    let root = shelved("headers-all-or-none", &paths.map(|path| (path, "# A\n")));
    let locked = root.at.join(paths[1]);
    let mode = |mode| std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(mode));
    mode(0o444).expect("the mode changes");
    let run = root.run(&["infer", "--headers", "docs/decisions", "--write"]);
    assert_eq!(run.status.code(), Some(1));
    assert!(
        text(&run.stderr).contains("docs/decisions/0002-b.md did not open for writing"),
        "{}",
        text(&run.stderr)
    );
    for path in paths {
        assert_eq!(root.read(path), "# A\n", "{path}");
    }
}

/// A heading or a status line of the page reaches the printed header, and a
/// right-to-left override in one is shown as visible text (#2442). The file
/// that `--write` writes still holds the character of the page.
#[test]
fn infer_headers_shows_an_override_and_writes_the_exact_title() {
    let root = shelved(
        "headers-override",
        &[(
            "docs/decisions/0001-a.md",
            "# Head \u{202e}gnp\u{200f} line\n\nStatus: no \u{2066}x\n",
        )],
    );
    let raw = ['\u{200f}', '\u{202e}', '\u{2066}'];
    for more in [&[][..], &["--write"]] {
        let report = root.headers(more);
        assert!(!report.contains(raw), "{report:?}");
        assert!(
            report.contains("    title: \"Head \\u{202e}gnp\\u{200f} line\" #"),
            "{report}"
        );
    }
    let written = root.read("docs/decisions/0001-a.md");
    assert!(
        written.contains("\ntitle: \"Head \u{202e}gnp\u{200f} line\" #"),
        "{written:?}"
    );
}

/// A file name reaches the report through the escape every path takes.
#[cfg(unix)]
#[test]
fn infer_headers_prints_no_control_character_of_a_file_name() {
    let root = shelved(
        "headers-hostile",
        &[(
            "docs/decisions/0001-a\u{1b}[31m\n::error ::x.md",
            "# A\n\nStatus: \u{1b}[31mno\n",
        )],
    );
    let report = root.headers(&["--write"]);
    assert!(
        !report.contains('\u{1b}') && !report.contains("\n::"),
        "{report:?}"
    );
    assert!(report.contains("wrote 1 header."), "{report}");
}

/// Roles and kinds come from the taxonomy: a state facet under another name
/// with other states, a kind with no scheme, a shelf that admits two kinds,
/// and one with a default kind.
#[test]
fn infer_headers_reads_the_taxonomy_and_no_name_of_its_own() {
    let page = "# A page\n\nStatus: Accepted\nDate: 2024-01-02\n";
    let root = Root::over(
        "headers-taxonomy",
        &[
            ("docs/guides/0001-a.md", page),
            ("docs/guides/0002-b.md", "# B\n\nStatus: Proposed\n"),
            ("docs/mixed/0001-a.md", page),
            ("docs/mixed/0002-b.md", "---\ntier: nope\n---\n\n# B\n"),
            ("docs/mixed/0003-c.md", "---\n---\n\n# C\n"),
            ("docs/loose/0001-a.md", page),
            ("docs/titled/host/a.md", page),
            (
                "docs/bare/a.md",
                "# A\n\nStatus: Accepted\n\n## Summary\n\nOne.\n",
            ),
            ("docs/defaulted/0001-a.md", page),
            ("docs/scripts/run.sh", "#!/bin/sh\n# Run it.\n"),
        ],
    );
    let shelf = |name: &str, more: &str| {
        format!(
            "  shelves.{name}:\n    title: \"{name}\"\n    path: \"docs/{name}/*.md\"\n    homogeneous: false\n    discriminator: tier\n    kinds: [guides, decision]\n{more}"
        )
    };
    root.overlay(&format!(
        "  facets.tier: {{type: string, required: false, volatility: stable, values: [guides, decision], guidance: {{guides: a task page, decision: a choice that was made}}}}\n  purposes.guides:\n    intent: \"tell a reader how to do one task\"\n    answers: [\"guides\"]\n  kinds.guides:\n    is_a: governed_document\n    purpose: guides\n    facets: {{forbid: [team]}}\n  shelves.guides:\n    title: \"Guides\"\n    path: \"docs/guides/*.md\"\n    homogeneous: true\n    kind: guides\n  shelves.scripts:\n    title: \"Scripts\"\n    path: \"docs/scripts/*.sh\"\n    homogeneous: true\n    kind: guides\n    comment: hash\n  shelves.titled:\n    title: \"Titled\"\n    path: \"docs/titled/{{title}}/*.md\"\n    homogeneous: true\n    kind: guides\n  kinds.bare:\n    purpose: guides\n    provenance: {{require: [evidence_basis]}}\n    facets:\n      require: [summary]\n      forbid: [title, status, status_since]\n      require_when:\n        team: {{status: current}}\n  facets.team:\n    type: string\n    required: false\n    volatility: stable\n  shelves.bare:\n    title: \"Bare\"\n    path: \"docs/bare/*.md\"\n    homogeneous: true\n    kind: bare\n{}{}",
        shelf("mixed", ""),
        shelf("defaulted", "    default_kind: guides\n"),
    ));
    root.resolve();
    let run = root.run(&["infer", "--headers", "docs"]);
    let report = text(&run.stdout);
    for path in ["docs/guides/0001-a.md", "docs/defaulted/0001-a.md"] {
        let part = about(&report, path);
        assert!(
            part.contains("kind guides\n    ---\n    title: \"A page\" #"),
            "{part}"
        );
        assert!(part.contains("status: current #"), "{part}");
        assert!(
            !part.contains("id:"),
            "a kind with no scheme owes no id: {part}"
        );
    }
    // The folder supplies `title` on one shelf. The kind of the other forbids it
    // and the status, so the page's own status line stays a line.
    let bound = about(&report, "docs/titled/host/a.md");
    assert!(
        bound.contains("kind guides\n    ---\n    status: current #"),
        "{bound}"
    );
    assert!(!bound.contains("title:"), "{bound}");
    let bare = about(&report, "docs/bare/a.md");
    assert!(
        bare.contains("kind bare\n    ---\n    summary: \"One.\" # proposed, from the Summary section\n    provenance:"),
        "{bare}"
    );
    // A condition that does not hold owes nothing, and a member of the block does.
    assert!(
        bare.ends_with("  for a person\n    provenance.evidence_basis: only a person can state it"),
        "{bare}"
    );
    let regimeless = about(&report, "docs/guides/0002-b.md");
    assert!(
        regimeless.contains("status: the status names no one state"),
        "{regimeless}"
    );
    assert!(
        report.contains("docs/mixed/0001-a.md: its shelf admits `guides`, `decision`"),
        "{report}"
    );
    assert!(!report.contains("\n  id "), "no id is counted: {report}");
    assert!(
        report.contains("docs/scripts/run.sh: it is not Markdown"),
        "{report}"
    );
    assert!(report.contains("  docs/loose/0001-a.md: "), "{report}");
    // An empty block states nothing, and a header needs the kind.
    assert!(report.contains("  docs/mixed/0003-c.md: "), "{report}");
    // `tier: nope` names no kind, and the page has front matter all the same.
    assert!(
        report.contains("10 pages under docs\n  5 with a proposed header\n  1 with front matter already, not changed\n  4 left, named above with the reason\n\n"),
        "{report}"
    );
}

/// Plain `infer` names the option where a shelf claims a page with no front
/// matter, and nowhere else.
#[test]
fn infer_names_the_headers_option_where_a_shelf_claims_a_plain_page() {
    const LINE: &str = "`headwater infer --headers <folder>` proposes a header from what each one shows, and names each one it leaves";
    let root = shelved(
        "headers-named",
        &[
            ("docs/decisions/0001-a.md", "# A\n"),
            ("docs/loose/x.md", "# X\n"),
        ],
    );
    let report = root.infer();
    assert!(
        report.contains(&format!(
            "a declared shelf claims 1 file with no front matter. {LINE}"
        )),
        "{report}"
    );
    let loose = shelved("headers-not-named", &[("docs/loose/x.md", "# X\n")]);
    assert!(!loose.infer().contains("--headers"));
}

/// The state, its value and the title are found by role, so a taxonomy that
/// names none of them as `headwater/standard` does gets its own names. Two
/// live states make `Accepted` ambiguous, and a permitted word still reads.
#[test]
fn infer_headers_finds_each_facet_by_its_role() {
    use crate::common::hooked::{headwater, succeeded, PACKAGE, TAXONOMY};
    let taxonomy = TAXONOMY
        .replace(
            "    - {value: current, role: live}\n",
            "    - {value: agreed, role: live}\n",
        )
        .replace("current", "agreed")
        .replace("  status:\n", "  phase:\n")
        .replace("  title:\n", "  label:\n")
        .replace("  summary:\n", "  gist:\n")
        .replace("[status, summary, title]", "[phase, gist, label]");
    let two = taxonomy
        .replace(
            "    - {value: agreed, role: live}\n",
            "    - {value: agreed, role: live}\n    - {value: enacted, role: live}\n",
        )
        .replace(
            "      agreed: it states what holds now\n",
            "      agreed: it states what holds now\n      enacted: it is built\n",
        )
        .replace(
            "agreed: [superseded]",
            "agreed: [enacted], enacted: [superseded]",
        );
    let page = "# 1. One\n\nStatus: Accepted\n\n## Summary\n\nA sentence.\n";
    let enacted = "# Two\n\nStatus: ENACTED\n";
    for (label, taxonomy, held) in [
        (
            "one",
            &taxonomy,
            "phase: agreed # proposed, from the status line",
        ),
        (
            "two",
            &two,
            "phase: the status names no one state that the kind permits: `Accepted`",
        ),
    ] {
        let scratch = crate::common::hooked::Scratch::new(&format!("headers-roles-{label}"));
        let root = &scratch.0;
        let package = root.join(".headwater/packages/acme-hooked");
        std::fs::create_dir_all(&package).expect("made");
        std::fs::create_dir_all(root.join("docs/answers")).expect("made");
        for (path, text) in [
            (package.join("package.yml"), PACKAGE),
            (package.join("taxonomy.yml"), taxonomy.as_str()),
            (root.join("docs/answers/0001-one.md"), page),
            (root.join("docs/answers/0002-two.md"), enacted),
        ] {
            std::fs::write(path, text).expect("writes");
        }
        succeeded(
            &headwater(root, &["init", "--package", "acme/hooked"]),
            "init",
        );
        succeeded(&headwater(root, &["taxonomy", "resolve"]), "resolve");
        let run = headwater(root, &["infer", "--headers", "docs/answers"]);
        succeeded(&run, "infer --headers");
        let report = text(&run.stdout);
        let part = about(&report, "docs/answers/0001-one.md");
        for line in [
            "id: AC-A-0001 #",
            "label: \"One\" # proposed, from the first heading",
            "gist: \"A sentence.\" # proposed, from the Summary section",
            held,
        ] {
            assert!(part.contains(line), "{label} {line}:\n{part}");
        }
        let literal = about(&report, "docs/answers/0002-two.md");
        assert_eq!(
            literal.contains("phase: enacted #"),
            label == "two",
            "{literal}"
        );
    }
}

/// A claim that only another branch carries is a used identifier, and a tree
/// with no repository says that it read no branch.
#[test]
fn infer_headers_reads_the_claims_of_the_other_branches() {
    use crate::common::hooked::git;
    let files = [
        ("docs/decisions/0007-a.md", "# A\n"),
        ("docs/decisions/0008-b.md", "# B\n"),
        ("docs/decisions/0002-two.md", "# Two\n"),
        ("docs/notes/n.md", "---\nid: ACME-DR-0002\n---\n\n# N\n"),
    ];
    let root = shelved("headers-branch", &files);
    let unread = "the branches of the repository were not read";
    assert!(root.headers(&[]).contains(unread));
    let claim = root.at.join(".headwater/ids/decision_id/ACME-DR-0007");
    git(&root.at, &["init", "--quiet"]);
    git(&root.at, &["checkout", "--quiet", "-b", "other"]);
    std::fs::create_dir_all(claim.parent().expect("a parent")).expect("made");
    std::fs::write(&claim, "docs/decisions/0007-b.md\n").expect("writes");
    git(&root.at, &["add", ".headwater/ids"]);
    let commit = [
        "-c",
        "user.name=t",
        "-c",
        "user.email=t@example.com",
        "commit",
        "--quiet",
        "-m",
        "x",
    ];
    git(&root.at, &commit);
    std::fs::remove_file(&claim).expect("the claim goes");
    let report = root.headers(&[]);
    assert!(!report.contains(unread), "{report}");
    let part = about(&report, files[0].0);
    assert!(
        part.contains("id: ACME-DR-0007 is already used, by a claim on `")
            && part.contains("other"),
        "{part}"
    );
    // A claim holds its own identifier and no other of the scheme.
    assert!(about(&report, files[1].0).contains("id: ACME-DR-0008 #"));
    // A document that no shelf claims holds its identifier all the same.
    let two = about(&report, files[2].0);
    assert!(
        two.contains("id: ACME-DR-0002 is already used, by docs/notes/n.md"),
        "{two}"
    );
}

/// The whole report, for a page that shows all that its kind owes and for a
/// page that leaves one value.
#[test]
fn infer_headers_prints_this_report_word_for_word() {
    use crate::common::hooked::{headwater, succeeded, Scratch, PACKAGE, TAXONOMY};
    let page = "# One\n\nStatus: Current\n\n## Summary\n\nA sentence.\n";
    let report = |file: &str, more: &[&str]| {
        let scratch = Scratch::new(&format!("headers-words-{file}-{}", more.len()));
        let root = &scratch.0;
        let package = root.join(".headwater/packages/acme-hooked");
        std::fs::create_dir_all(&package).expect("made");
        std::fs::create_dir_all(root.join("docs/answers")).expect("made");
        std::fs::write(package.join("package.yml"), PACKAGE).expect("writes");
        std::fs::write(package.join("taxonomy.yml"), TAXONOMY).expect("writes");
        std::fs::write(root.join("docs/answers").join(file), page).expect("writes");
        succeeded(
            &headwater(root, &["init", "--package", "acme/hooked"]),
            "init",
        );
        succeeded(&headwater(root, &["taxonomy", "resolve"]), "resolve");
        let mut args = vec!["infer", "--headers", "docs/answers"];
        args.extend(more);
        let run = headwater(root, &args);
        succeeded(&run, "infer --headers");
        assert_eq!(text(&run.stderr), "");
        text(&run.stdout)
    };
    let values = "title: \"One\" # proposed, from the first heading\n    status: current # proposed, from the status line\n    summary: \"A sentence.\" # proposed, from the Summary section\n    provenance:\n      warrant: asserted\n    ---\n";
    let steps = "A file with no header does not fail it. To finish:\n  1. Review the diff.\n  2. Run `headwater check --fix`, which writes the claim files.\n  3. For each document, read the values, remove each `# proposed` comment, add what is missing, and write `warrant: accepted` and `accepted_by`.\n  4. Or run `headwater infer --write --owner <name>`, which records the missing values as adoption debt.\n";

    let whole = report("0001-one.md", &[]);
    let unread = "\nEach `id` was compared with this tree alone, because the branches of the repository were not read: ";
    let (before, after) = whole.split_once(unread).expect("no repository, no refs");
    assert_eq!(
        before,
        format!("docs/answers/0001-one.md  kind answer\n    ---\n    id: AC-A-0001 # proposed, from the file name\n    {values}\n1 page under docs/answers\n  1 with a proposed header\n\nrequired values, proposed of owed\n  id 1 of 1\n  title 1 of 1\n  status 1 of 1\n  summary 1 of 1\n")
    );
    assert_eq!(
        after.split_once('\n').expect("one line").1,
        format!("\nWith `--write`, `headwater check --strict` can fail. {steps}\n1 header proposed, and nothing was written. Run it again with `--write`.\n")
    );

    // No `id` is proposed, so no line says what one was compared with.
    assert_eq!(
        report("one.md", &["--write"]),
        format!("docs/answers/one.md  kind answer\n    ---\n    {values}  for a person\n    id: the file name does not open with one number\n\n1 page under docs/answers\n  1 with a proposed header\n\nrequired values, proposed of owed\n  title 1 of 1\n  status 1 of 1\n  summary 1 of 1\n  id 0 of 1\n\nwrote 1 header.\n\nNow, `headwater check --strict` fails, because 1 required value is missing. {steps}")
    );
}
