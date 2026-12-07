// SPDX-License-Identifier: Apache-2.0
//! A heterogeneous shelf that declares `default_kind` (#2104).
//!
//! # The defect this target exists for
//!
//! [#2104](https://github.com/headwater-ai/headwater/issues/2104) found that a
//! shelf of one main kind could not hold one index page with a different
//! section contract, except by stating the discriminator on every page of the
//! main kind. The owner ruled that a document declares its own kind. A
//! heterogeneous shelf already lets it, so the gap was a default: the kind a
//! document takes when it states no discriminator.
//!
//! # The fixture pair
//!
//! The scratch shelf `notes` admits `note`, which requires a `Context`
//! section, and `notes_index`, which requires none, and its default kind is
//! `note`. The index page states its kind and lacks `Context`, and it must
//! pass with no finding. The plain page states no kind and lacks `Context`,
//! and it must fail on the missing section. The first half fails if an
//! exception page cannot leave the main kind's contract, and the second half
//! fails if the default lets a main-kind page leave it.
//!
//! # Why these cases drive the binary
//!
//! The claim an adopter depends on is what `check --strict` reports for each
//! file, so each case runs the built binary over a scratch repository, as
//! `fixed_name_shelf.rs` does.

use std::path::{Path, PathBuf};
use std::process::Command;

fn repository() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../..")
        .canonicalize()
        .expect("the repository root resolves")
}

/// The member line the shelf carries, which a control case removes or changes.
const DEFAULT: &str = "    default_kind: note\n";

/// The declarations the scratch overlay adds: one facet, two kinds, one shelf.
fn declared(default: &str) -> String {
    format!(
        "
  facets.note_type:
    values: [note, notes_index]
    required: false
    volatility: stable
    guidance:
      note: a page that records one note and the context that led to it
      notes_index: the one page that lists the notes on the shelf

  identifier_schemes.note_id:
    pattern: \"{{namespace}}-NOTE-{{slug}}\"
    namespace: HW
    allocation: minted-once

  kinds.note:
    is_a: governed_document
    identifier: {{scheme: note_id}}
    purpose: rationale
    voice: declarative
    lifecycle: standard
    language: ste_house
    sections: {{require: [Context]}}

  kinds.notes_index:
    is_a: governed_document
    identifier: {{scheme: note_id}}
    purpose: rationale
    voice: declarative
    lifecycle: standard
    language: ste_house

  shelves.notes:
    title: The notes
    path: docs/notes/**
    homogeneous: false
    discriminator: note_type
    kinds: [note, notes_index]
{default}"
    )
}

/// The front matter every governed document owes in this taxonomy, and a
/// paragraph, around a stated discriminator or none.
fn page(note_type: Option<&str>, id: &str, heading: Option<&str>) -> String {
    let title = format!("The note {id}");
    let stated = match note_type {
        Some(value) => format!("note_type: {value}\n"),
        None => String::new(),
    };
    let section = match heading {
        Some(heading) => format!("## {heading}\n\nThe notes record the context.\n\n"),
        None => String::new(),
    };
    format!(
        "---\nid: HW-NOTE-{id}\n{stated}title: {title}\nstatus: current\nstatus_since: 2026-12-07\n\
         last_verified: 2026-12-07\nsummary: The page lists the notes.\n---\n\n\
         # {title}\n\n{section}The page lists the notes.\n"
    )
}

/// A scratch repository with this repository's taxonomy and the scratch shelf.
struct Root {
    at: PathBuf,
}

impl Root {
    fn new(label: &str, default: &str) -> Root {
        let at = std::env::temp_dir().join(format!(
            "headwater-cli-default-kind-{}-{label}",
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
            overlay.replacen("\nadd:\n", &format!("\nadd:\n{}\n", declared(default)), 1),
        )
        .expect("the overlay writes");
        Root { at }
    }

    /// A root whose taxonomy resolves, which every case but the refusals needs.
    fn resolved(label: &str, default: &str) -> Root {
        let root = Root::new(label, default);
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

    fn write(&self, path: &str, text: &str) {
        let path = self.at.join(path);
        std::fs::create_dir_all(path.parent().expect("a parent")).expect("the directory");
        std::fs::write(path, text).expect("the page writes");
    }

    /// The pair: an index page that states its kind and a plain page that
    /// states none, neither with a `Context` section.
    fn pair(&self) {
        self.write(
            "docs/notes/README.md",
            &page(Some("notes_index"), "index", None),
        );
        self.write("docs/notes/plain.md", &page(None, "plain", None));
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

impl Ran {
    /// The findings on standard output that name one file, each as its whole
    /// block: the location line and the indented lines under it.
    fn about(&self, path: &str) -> Vec<String> {
        // A finding with a line reads `<path>:<line>:<column>`, and one about
        // the whole file reads `<path> `.
        let headers = [format!("{path}:"), format!("{path} ")];
        let mut blocks: Vec<String> = Vec::new();
        let mut open = false;
        for line in self.out.lines() {
            let trimmed = line.trim_start();
            let indent = line.len() - trimmed.len();
            if indent <= 2 && !trimmed.is_empty() {
                open = headers.iter().any(|header| trimmed.starts_with(header));
                if open {
                    blocks.push(trimmed.to_string());
                }
            } else if open {
                let block = blocks.last_mut().expect("a block is open");
                block.push(' ');
                block.push_str(trimmed);
            }
        }
        blocks
    }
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

/// The decisive pair. The index page passes with no finding and no debt, and
/// the plain page fails on the section its default kind requires.
#[test]
fn an_index_page_passes_and_a_plain_page_takes_the_default_kind_and_its_contract() {
    let root = Root::resolved("pair", DEFAULT);
    root.pair();
    let ran = root.run(&["check", "--strict"]);
    assert_eq!(
        ran.about("docs/notes/README.md"),
        Vec::<String>::new(),
        "the index page states its kind, so the main kind's contract does not bind it\n{ran:?}"
    );
    let plain = ran.about("docs/notes/plain.md");
    assert_eq!(plain.len(), 1, "{ran:?}");
    assert!(
        plain[0].contains("section.required.missing") && plain[0].contains("Context"),
        "the default typed the plain page `note`, so it owes `Context`\n{ran:?}"
    );
    assert_eq!(
        ran.code,
        Some(1),
        "a strict run fails on the missing section"
    );
    let lock =
        std::fs::read_to_string(root.at.join(".headwater/taxonomy.lock")).expect("the lock reads");
    assert!(
        !lock.contains("docs/notes/README.md"),
        "the index page carries no adoption entry"
    );
}

/// The same page with its section passes, so the one finding above is the
/// section and not the default.
#[test]
fn a_plain_page_with_its_section_passes() {
    let root = Root::resolved("whole", DEFAULT);
    root.write("docs/notes/plain.md", &page(None, "plain", Some("Context")));
    let ran = root.run(&["check", "--strict"]);
    assert_eq!(
        ran.about("docs/notes/plain.md"),
        Vec::<String>::new(),
        "{ran:?}"
    );
}

/// A stated value the shelf does not admit is still refused at its line, so the
/// default never stands in for a wrong kind.
#[test]
fn a_discriminator_the_shelf_does_not_admit_is_still_unresolved() {
    let root = Root::resolved("nonsense", DEFAULT);
    root.write("docs/notes/odd.md", &page(Some("nonsense"), "odd", None));
    let ran = root.run(&["check", "--strict"]);
    let odd = ran.about("docs/notes/odd.md");
    assert!(
        odd.iter().any(|line| line.contains("docs/notes/odd.md:3:")
            && line.contains("shelf.discriminator.unresolved")),
        "{ran:?}"
    );
}

/// `explain` prints the step that applied the default.
#[test]
fn explain_prints_the_defaulted_step() {
    let root = Root::resolved("explain", DEFAULT);
    root.pair();
    let ran = root.run(&["explain", "docs/notes/plain.md"]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    // The renderer wraps a long line, so the words are compared and not the
    // line breaks.
    let words = ran.out.split_whitespace().collect::<Vec<_>>().join(" ");
    assert!(words.contains("kind note"), "{ran:?}");
    assert!(
        words.contains(
            "`notes` is heterogeneous and the document states no `note_type`, \
             so the shelf's default kind `note` applies"
        ),
        "{ran:?}"
    );
}

/// The shelf with no default still stops at the missing discriminator, which
/// is the behavior before #2104.
#[test]
fn without_a_default_a_missing_discriminator_is_still_unresolved() {
    let root = Root::resolved("no-default", "");
    root.pair();
    let ran = root.run(&["check", "--strict"]);
    assert!(
        ran.about("docs/notes/plain.md")
            .iter()
            .any(|line| line.contains("shelf.discriminator.unresolved")),
        "{ran:?}"
    );
    assert!(
        !ran.about("docs/notes/plain.md")
            .iter()
            .any(|line| line.contains("section.required.missing")),
        "an untyped page owes no section\n{ran:?}"
    );
}

/// The three declarations a default refuses. A default outside the shelf's
/// `kinds`, abstract or not, is refused where the shelves are read, which is
/// every verb that reads a document, as a shelf with no `kinds` is. A default
/// that names no declared kind is refused by the resolver, with the address
/// of the member that reads it.
#[test]
fn a_default_the_shelf_cannot_hold_is_refused() {
    for (label, default, expected) in [
        (
            "unlisted",
            "    default_kind: probe\n",
            "not one of its `kinds`",
        ),
        (
            "abstract",
            "    default_kind: governed_document\n",
            "not one of its `kinds`",
        ),
    ] {
        let root = Root::new(label, default);
        let resolved = root.run(&["taxonomy", "resolve"]);
        let ran = match resolved.code {
            Some(0) => root.run(&["check", "--strict"]),
            _ => resolved,
        };
        assert_eq!(ran.code, Some(1), "{label}: {ran:?}");
        assert!(
            ran.err.contains(expected),
            "{label}: expected `{expected}`\n{ran:?}"
        );
    }

    let root = Root::new("undeclared", "    default_kind: ghost_kind\n");
    let ran = root.run(&["taxonomy", "resolve"]);
    assert_eq!(ran.code, Some(1), "{ran:?}");
    assert!(
        ran.err.contains("shelves.notes.default_kind"),
        "the resolver names the member that reads the missing kind\n{ran:?}"
    );
}
