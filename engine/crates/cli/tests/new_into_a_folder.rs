// SPDX-License-Identifier: Apache-2.0
//! What `headwater new` does on a shelf that leaves a folder or a file name
//! open.
//!
//! # The defect this target exists for
//!
//! An adopter keeps three layouts that the taxonomy can declare and that no
//! route of this verb could write (#2457):
//!
//! - a pair of files per specification, `docs/specifications/<name>/technical.md`
//!   and `functional.md`, on the shelf `docs/specifications/*/*.md`;
//! - one folder per domain under `docs/standards/**`;
//! - one folder per proposal, with a `README.md` in it, under
//!   `docs/proposals/**`.
//!
//! The verb refused `--directory` on a shelf whose last segment is a glob, and
//! refused outright a shelf with a glob before its last segment. The write hook
//! refuses a raw write of a new document and names `headwater new`, so an agent
//! had no route to the path at all. Each case here runs `new` once for one
//! layout and asserts the file is at exactly the path the caller named.
//!
//! # Why these cases drive the binary
//!
//! The claim is that the file lands, that a strict run accepts it, and that a
//! second run to the same path writes nothing. A case that called the
//! scaffolder would prove the placement and not the census, the claim store
//! or the put, so each case assembles a scratch repository from this
//! repository's taxonomy, adds the three shelves to the overlay, and runs the
//! built binary over the result.

use std::path::{Path, PathBuf};
use std::process::Command;

fn repository() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../..")
        .canonicalize()
        .expect("the repository root resolves")
}

/// The adopter's three shelves, each with a kind of its own, because without
/// `--shelf` the verb refuses a kind that sits on two shelves before it reads a
/// placement. Then one kind on two shelves, for the cases of `--shelf` (#2349).
const DECLARED: &str = "
  identifier_schemes.spec_doc_id: {pattern: \"{namespace}-SPC-{seq:04d}\", namespace: HW, allocation: reconcile-first}
  identifier_schemes.standard_doc_id: {pattern: \"{namespace}-STD-{seq:04d}\", namespace: HW, allocation: reconcile-first}
  identifier_schemes.proposal_doc_id: {pattern: \"{namespace}-PRP-{seq:04d}\", namespace: HW, allocation: reconcile-first}

  kinds.spec_doc:
    is_a: governed_document
    purpose: rationale
    voice: declarative
    lifecycle: standard
    language: ste_house
    identifier: {scheme: spec_doc_id}

  kinds.standard_doc:
    is_a: governed_document
    purpose: rationale
    voice: declarative
    lifecycle: standard
    language: ste_house
    identifier: {scheme: standard_doc_id}

  kinds.proposal_doc:
    is_a: governed_document
    purpose: rationale
    voice: declarative
    lifecycle: standard
    language: ste_house
    identifier: {scheme: proposal_doc_id}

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

  identifier_schemes.note_doc_id: {pattern: \"{namespace}-NTE-{slug}\", namespace: HW, allocation: minted-once}

  kinds.note_doc:
    is_a: governed_document
    purpose: rationale
    voice: declarative
    lifecycle: standard
    language: ste_house
    identifier: {scheme: note_doc_id}

  shelves.named_notes:
    title: The notes with a layout
    path: docs/named-notes/**
    homogeneous: true
    kind: note_doc
    layout: \"note-{slug}.md\"

  shelves.plain_notes:
    title: The notes with no layout
    path: docs/plain-notes/**
    homogeneous: true
    kind: note_doc

  shelves.spec_docs:
    title: The specifications
    path: docs/specifications/*/*.md
    homogeneous: true
    kind: spec_doc

  shelves.standard_docs:
    title: The standards
    path: docs/standards/**
    homogeneous: true
    kind: standard_doc

  shelves.proposal_docs:
    title: The proposals
    path: docs/proposals/**
    homogeneous: true
    kind: proposal_doc
";

/// A scratch repository with this repository's taxonomy and the three shelves.
struct Root {
    at: PathBuf,
}

impl Root {
    fn new(label: &str) -> Root {
        let at = std::env::temp_dir().join(format!(
            "headwater-cli-new-into-a-folder-{}-{label}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&at);
        std::fs::create_dir_all(&at).expect("the root is made");

        let repository = repository();
        copy(
            &repository.join(headwater_resolve::package::PACKAGES),
            &at.join(headwater_resolve::package::PACKAGES),
        );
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
            "the overlay opens its additions with `add:`, where the scratch kinds go"
        );
        std::fs::write(
            at.join(".headwater/overlay.yml"),
            overlay.replacen("\nadd:\n", &format!("\nadd:\n{DECLARED}\n"), 1),
        )
        .expect("the overlay writes");
        // One entry under each governed scope this repository declares, for
        // the reason `bound_facet.rs` gives, so a strict run over complete
        // documents exits 0.
        for entry in [
            "README.md",
            ".github/CONTRIBUTING.md",
            ".github/SECURITY.md",
            ".github/ISSUE_TEMPLATE/issue.md",
            ".claude/agents/stub.md",
            ".claude/hooks/stub.md",
            ".claude/skills/stub.md",
            ".githooks/stub.md",
            "engine/crates/stub/src/lib.rs",
            "engine/crates/cli/harness/stub.md",
            "site/stub.md",
            "tools/stub.md",
        ] {
            let to = at.join(entry);
            std::fs::create_dir_all(to.parent().expect("it has a parent"))
                .expect("the directory is there");
            std::fs::write(to, "# A stub\n\nThis file stands in for the real one.\n")
                .expect("the stub writes");
        }

        let root = Root { at };
        let resolved = root.run(&["taxonomy", "resolve"]);
        assert_eq!(
            resolved.code,
            Some(0),
            "the fixture resolves\n{}{}",
            resolved.out,
            resolved.err
        );
        root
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

    /// `new <kind> --title <title>` with a summary and a pinned date, then
    /// `extra`.
    fn new_document(&self, kind: &str, title: &str, extra: &[&str]) -> Ran {
        let mut arguments = vec![
            "new",
            kind,
            "--title",
            title,
            "--summary",
            "One document in a folder the caller names.",
            "--now",
            "2026-12-16",
        ];
        arguments.extend_from_slice(extra);
        self.run(&arguments)
    }

    /// Every file under `dir`, relative to the root, with its bytes, sorted.
    fn tree(&self, dir: &str) -> Vec<(String, Vec<u8>)> {
        fn walk(at: &Path, base: &Path, out: &mut Vec<(String, Vec<u8>)>) {
            let Ok(entries) = std::fs::read_dir(at) else {
                return;
            };
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_dir() {
                    walk(&path, base, out);
                } else {
                    out.push((
                        path.strip_prefix(base)
                            .expect("under the base")
                            .to_string_lossy()
                            .replace('\\', "/"),
                        std::fs::read(&path).expect("the file reads"),
                    ));
                }
            }
        }
        let mut out = Vec::new();
        walk(&self.at.join(dir), &self.at, &mut out);
        out.sort();
        out
    }

    fn paths(&self, dir: &str) -> Vec<String> {
        self.tree(dir).into_iter().map(|(path, _)| path).collect()
    }
}

impl Drop for Root {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.at);
    }
}

/// The two streams held apart.
#[derive(Debug)]
struct Ran {
    code: Option<i32>,
    out: String,
    err: String,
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

/// The three layouts, written by `new` at exactly the path the caller names,
/// and accepted by a strict run. Then a second `new` to a path that is taken
/// exits 1, and the documents and the claim store keep their bytes.
#[test]
fn new_writes_each_of_the_three_layouts_and_never_overwrites() {
    let root = Root::new("layouts");
    let written = [
        (
            "spec_doc",
            "The technical half",
            "docs/specifications/gamma",
            Some("technical.md"),
            "docs/specifications/gamma/technical.md",
        ),
        (
            "spec_doc",
            "The functional half",
            "docs/specifications/gamma",
            Some("functional.md"),
            "docs/specifications/gamma/functional.md",
        ),
        (
            "standard_doc",
            "A billing standard",
            "docs/standards/billing",
            None,
            "docs/standards/billing/a-billing-standard.md",
        ),
        (
            "proposal_doc",
            "A proposal",
            "docs/proposals/0007-a-proposal",
            Some("README.md"),
            "docs/proposals/0007-a-proposal/README.md",
        ),
    ];
    for (kind, title, directory, file_name, path) in written {
        let mut extra = vec!["--directory", directory];
        if let Some(name) = file_name {
            extra.extend(["--file-name", name]);
        }
        let ran = root.new_document(kind, title, &extra);
        assert_eq!(ran.code, Some(0), "{path}: {ran:?}");
        assert!(
            root.at.join(path).is_file(),
            "{path} was not written: {ran:?}"
        );
    }
    let mut expected: Vec<String> = written.iter().map(|w| w.4.to_string()).collect();
    expected.sort();
    assert_eq!(root.paths("docs/specifications").len(), 2);
    let mut landed = root.paths("docs/specifications");
    landed.extend(root.paths("docs/standards"));
    landed.extend(root.paths("docs/proposals"));
    landed.sort();
    assert_eq!(
        landed, expected,
        "each file is at the path named, and no other"
    );

    let strict = root.run(&["check", "--strict", "--no-cache"]);
    assert_eq!(strict.code, Some(0), "{}{}", strict.out, strict.err);

    let docs = root.tree("docs");
    let claims = root.tree(".headwater/ids");
    assert!(!claims.is_empty(), "the runs claimed their identifiers");
    let again = root.new_document(
        "spec_doc",
        "Another technical half",
        &[
            "--directory",
            "docs/specifications/gamma",
            "--file-name",
            "technical.md",
        ],
    );
    assert_eq!(again.code, Some(1), "{again:?}");
    assert!(
        again.err.contains("docs/specifications/gamma/technical.md"),
        "the refusal names the path: {again:?}"
    );
    assert_eq!(root.tree("docs"), docs, "the second run changed the tree");
    assert_eq!(
        root.tree(".headwater/ids"),
        claims,
        "the second run changed the claim store"
    );
}

/// A directory outside the shelf's folder is refused, names the shelf's
/// pattern, and writes nothing, and so is a shelf with a glob before its last
/// segment given no directory.
#[test]
fn a_folder_off_the_shelf_or_missing_is_refused_and_nothing_is_written() {
    let root = Root::new("refused");
    let claims = root.tree(".headwater/ids");
    let off = root.new_document(
        "standard_doc",
        "An off standard",
        &["--directory", "docs/standardsx/billing"],
    );
    assert_eq!(off.code, Some(1), "{off:?}");
    assert!(off.err.contains("docs/standards/**"), "{off:?}");
    let missing = root.new_document("spec_doc", "No folder", &["--file-name", "technical.md"]);
    assert_eq!(missing.code, Some(1), "{missing:?}");
    assert!(missing.err.contains("--directory"), "{missing:?}");
    assert!(root.tree("docs/standardsx").is_empty(), "{off:?}");
    assert!(root.tree("docs/specifications").is_empty(), "{missing:?}");
    assert_eq!(root.tree(".headwater/ids"), claims);
}

/// A kind on two shelves is written on the one `--shelf` names, and on no
/// other (#2349). The case names the second shelf, because a verb that took
/// the first match would pass on the first.
#[test]
fn a_kind_on_two_shelves_lands_on_the_shelf_the_flag_names() {
    let root = Root::new("shelf-named");
    let ran = root.new_document("component_doc", "A valve note", &["--shelf", "component_b"]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    assert_eq!(
        root.paths("docs/component-b"),
        ["docs/component-b/a-valve-note.md"],
        "{ran:?}"
    );
    assert!(root.paths("docs/component-a").is_empty(), "{ran:?}");

    // The other placement flags are read against the shelf named.
    let under = root.new_document(
        "component_doc",
        "A pump note",
        &[
            "--shelf",
            "component_b",
            "--directory",
            "docs/component-b/pumps",
            "--file-name",
            "README.md",
        ],
    );
    assert_eq!(under.code, Some(0), "{under:?}");
    assert!(
        root.at.join("docs/component-b/pumps/README.md").is_file(),
        "{under:?}"
    );

    let strict = root.run(&["check", "--strict", "--no-cache"]);
    assert_eq!(strict.code, Some(0), "{}{}", strict.out, strict.err);
}

/// The shelf is refused where the caller did not name one of several, and
/// where the name is not a shelf of the kind: a shelf of another kind, no
/// shelf at all, and the wrong shelf of a kind that sits on one. Each refusal
/// names the shelves that would do, and writes neither a document nor a claim.
#[test]
fn a_shelf_left_open_or_not_of_the_kind_is_refused_and_nothing_is_written() {
    let root = Root::new("shelf-refused");
    let docs = root.tree("docs");
    let claims = root.tree(".headwater/ids");
    let both: &[&str] = &["`component_a`", "`component_b`"];
    let cases: [(&str, &[&str], &[&str]); 5] = [
        ("component_doc", &[], both),
        ("component_doc", &["--directory", "docs/component-b"], both),
        ("component_doc", &["--shelf", "standard_docs"], both),
        ("component_doc", &["--shelf", "no_such_shelf"], both),
        (
            "standard_doc",
            &["--shelf", "component_b"],
            &["`standard_docs`"],
        ),
    ];
    for (kind, extra, shelves) in cases {
        let ran = root.new_document(kind, "A refused note", extra);
        assert_eq!(ran.code, Some(1), "{extra:?}: {ran:?}");
        assert!(ran.err.contains("--shelf"), "{extra:?}: {ran:?}");
        for shelf in shelves {
            assert!(ran.err.contains(shelf), "{extra:?} {shelf}: {ran:?}");
        }
        if let ["--shelf", given] = extra {
            assert!(
                ran.err.contains(&format!("`--shelf {given}`")),
                "the refusal names the value given: {ran:?}"
            );
        }
        assert_eq!(root.tree("docs"), docs, "{extra:?} changed the tree");
        assert_eq!(
            root.tree(".headwater/ids"),
            claims,
            "{extra:?} changed the claim store"
        );
    }

    // The one shelf of a kind that sits on one is accepted, and changes nothing.
    let only = root.new_document(
        "standard_doc",
        "A named standard",
        &["--shelf", "standard_docs"],
    );
    assert_eq!(only.code, Some(0), "{only:?}");
    assert_eq!(
        root.paths("docs/standards"),
        ["docs/standards/a-named-standard.md"]
    );
}

/// The store covers every document of a kind once one shelf of the kind
/// declares a layout, so a `minted-once` document on the other shelf takes a
/// claim too, and `identifier.claim.missing` has nothing to report.
#[test]
fn a_document_takes_a_claim_where_only_another_shelf_of_its_kind_has_a_layout() {
    let root = Root::new("shelf-claim");
    let ran = root.new_document("note_doc", "A plain note", &["--shelf", "plain_notes"]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    assert!(
        root.at.join("docs/plain-notes/a-plain-note.md").is_file(),
        "{ran:?}"
    );
    assert_eq!(
        root.paths(".headwater/ids/note_doc_id"),
        [".headwater/ids/note_doc_id/HW-NTE-a-plain-note"],
        "{ran:?}"
    );
    let strict = root.run(&["check", "--strict", "--no-cache"]);
    assert_eq!(strict.code, Some(0), "{}{}", strict.out, strict.err);
}
