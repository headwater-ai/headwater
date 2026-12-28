// SPDX-License-Identifier: Apache-2.0
//! [#2834](https://github.com/headwater-ai/headwater/issues/2834): a relation
//! target of `""`, or of spaces alone, names no document, also where one
//! document writes `id: ""`.
//!
//! The index holds a blank `id` as it holds any other text, so a blank target
//! bound to the one document that has it. `check` then reported no unresolved
//! target, `check --fix` wrote `supersedes` into that document, and `explain`
//! named it as the replacement. The binary is the subject, because those are
//! three verbs over one binding. Each case runs over a kind with an identifier
//! scheme and over a kind with none, whose blank `id` no pattern refuses.
//!
//! [#2849](https://github.com/headwater-ai/headwater/issues/2849): no advice
//! and no patch carries the blank value either. `check --fix` stopped on a
//! claim file with no name, or on a back-link with no target, and the other
//! corrections of the run were lost with it.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const NOW: &str = "2026-12-27";

/// A kind with no identifier scheme, on a shelf of its own.
const PAGES: &str = "
  kinds.page:
    is_a: governed_document
    purpose: rationale
    voice: declarative
    lifecycle: standard
    language: ste_house

  shelves.pages:
    title: The pages
    path: docs/pages/**
    homogeneous: true
    kind: page
";

/// The shelf of each arm: `decision` declares a scheme, and `page` none.
const SHELVES: [&str; 2] = ["docs/decisions", "docs/pages"];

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

fn one_line(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes)
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// A scratch corpus over this repository's taxonomy, with two documents on
/// one shelf.
struct Root {
    at: PathBuf,
    shelf: &'static str,
}

impl Root {
    /// `first` and `second` are the front-matter lines of `0001-a.md` and
    /// `0002-b.md` that a case is about.
    fn new(label: &str, shelf: &'static str, first: &str, second: &str) -> Root {
        Root::with_body(label, shelf, first, second, "A fixture.")
    }

    /// [`Root::new`], with the body of `0002-b.md`.
    fn with_body(label: &str, shelf: &'static str, first: &str, second: &str, body: &str) -> Root {
        let at = std::env::temp_dir().join(format!(
            "headwater-cli-blank-target-{}-{label}-{}",
            std::process::id(),
            shelf.replace('/', "-")
        ));
        let _ = std::fs::remove_dir_all(&at);
        std::fs::create_dir_all(at.join(shelf)).expect("the shelf is made");
        let repository = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../..")
            .canonicalize()
            .expect("the repository root resolves");
        for tree in [headwater_resolve::package::PACKAGES, "docs/taxonomies"] {
            copy(&repository.join(tree), &at.join(tree));
        }
        std::fs::copy(
            repository.join(".headwater/taxonomy.yml"),
            at.join(".headwater/taxonomy.yml"),
        )
        .expect("the declaration copies");
        let overlay = std::fs::read_to_string(repository.join(".headwater/overlay.yml"))
            .expect("the overlay reads");
        assert!(overlay.contains("\nadd:\n"), "the overlay has `add:`");
        std::fs::write(
            at.join(".headwater/overlay.yml"),
            overlay.replacen("\nadd:\n", &format!("\nadd:\n{PAGES}\n"), 1),
        )
        .expect("the overlay writes");
        for (name, title, extra, body) in [
            ("0001-a.md", "A", first, "A fixture."),
            ("0002-b.md", "B", second, body),
        ] {
            std::fs::write(
                at.join(shelf).join(name),
                format!("---\ntitle: {title}\nstatus_since: 2026-12-01\nlast_verified: 2026-12-01\nsummary: A fixture document.\n{extra}---\n\n# {title}\n\n{body}\n"),
            )
            .expect("the document writes");
        }
        let root = Root { at, shelf };
        root.run(&["taxonomy", "resolve"]);
        assert!(
            root.at.join(".headwater/taxonomy.lock").is_file(),
            "the fixture resolves"
        );
        root
    }

    /// The case of the issue: A is replaced by `target`, and B writes `id`.
    fn replaced(label: &str, shelf: &'static str, target: &str, id: &str) -> Root {
        Root::new(
            label,
            shelf,
            &format!("id: HW-DR-0001\nstatus: superseded\nrelations:\n  superseded_by: {target}\n"),
            &format!("id: {id}\nstatus: current\n"),
        )
    }

    fn output(&self, arguments: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_headwater"))
            .args(arguments)
            .arg("--root")
            .arg(&self.at)
            .output()
            .expect("the binary runs")
    }

    /// Standard output, on one line, so that no wrap splits a message.
    fn run(&self, arguments: &[&str]) -> String {
        one_line(&self.output(arguments).stdout)
    }

    /// `check --fix`, which succeeds and stops on no patch, and which writes
    /// the contraction of `0002-b.md`. Returns that document.
    fn fix_writes_the_contraction(&self, label: &str) -> String {
        let output = self.output(&["check", "--fix", "--now", NOW]);
        let stderr = one_line(&output.stderr);
        assert!(
            output.status.success(),
            "{} {label}: `check --fix` succeeds\n{stderr}",
            self.shelf
        );
        for refusal in ["Is a directory", "does not read back", "parse error"] {
            assert!(
                !stderr.contains(refusal),
                "{} {label}: no patch is refused\n{stderr}",
                self.shelf
            );
        }
        let second = self.read("0002-b.md");
        assert!(
            second.contains("We do not."),
            "{} {label}: the contraction is written\n{second}\n{stderr}",
            self.shelf
        );
        second
    }

    /// Each entry of the claim store below a scheme, as `scheme/name`.
    fn claims(&self) -> Vec<String> {
        let mut out = Vec::new();
        let store = self.at.join(".headwater/ids");
        let Ok(schemes) = std::fs::read_dir(store) else {
            return out;
        };
        for scheme in schemes {
            let scheme = scheme.expect("the scheme reads");
            for claim in std::fs::read_dir(scheme.path()).expect("the scheme is a directory") {
                out.push(format!(
                    "{}/{}",
                    scheme.file_name().to_string_lossy(),
                    claim
                        .expect("the claim reads")
                        .file_name()
                        .to_string_lossy()
                ));
            }
        }
        out.sort();
        out
    }

    fn check(&self) -> String {
        self.run(&["check", "--now", NOW])
    }

    fn explain_first(&self) -> String {
        self.run(&["explain", &format!("{}/0001-a.md", self.shelf)])
    }

    fn read(&self, name: &str) -> String {
        std::fs::read_to_string(self.at.join(self.shelf).join(name)).expect("the document reads")
    }

    /// `check --fix`, which leaves both documents as they were.
    fn fix_writes_no_relation(&self) {
        let before = (self.read("0001-a.md"), self.read("0002-b.md"));
        self.run(&["check", "--fix", "--now", NOW]);
        assert_eq!(
            (self.read("0001-a.md"), self.read("0002-b.md")),
            before,
            "{}: `check --fix` writes nothing",
            self.shelf
        );
    }
}

impl Drop for Root {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.at);
    }
}

/// The finding, as it opens for the relation of these cases.
const UNRESOLVED: &str =
    "relation.target.unresolved (OB-REL-4): `HW-DR-0001` declares `superseded_by:";

#[test]
fn a_blank_target_binds_to_no_document_of_a_kind_with_a_scheme() {
    a_blank_target_binds_to_nothing(&SHELVES[..1]);
}

#[test]
fn a_blank_target_binds_to_no_document_of_a_kind_with_no_scheme() {
    a_blank_target_binds_to_nothing(&SHELVES[1..]);
}

fn a_blank_target_binds_to_nothing(shelves: &[&'static str]) {
    for &shelf in shelves {
        for (label, target, id) in [
            ("empty", "\"\"", "\"\""),
            ("spaces", "\"  \"", "\"  \""),
            ("tab", "\"\\t\"", "\"\\t\""),
            ("item", "[\"\"]", "\"\""),
            ("blank-former", "\"\"", "HW-DR-0002\nformer_ids: [\"\"]"),
            ("mapping", "[{to: \"\"}]", "\"\""),
        ] {
            let root = Root::replaced(label, shelf, target, id);
            let check = root.check();
            assert!(
                check.contains(UNRESOLVED),
                "{shelf} {label}: the blank target is reported\n{check}"
            );
            let explain = root.explain_first();
            assert!(
                explain.contains("superseded_by") && !explain.contains("0002-b.md"),
                "{shelf} {label}: `explain` names no replacement\n{explain}"
            );
            let blank = root.run(&["explain", ""]);
            assert!(
                !blank.contains("0002-b.md"),
                "{shelf} {label}: a blank name finds no document\n{blank}"
            );
            root.fix_writes_no_relation();
        }
    }
}

/// The three neighbors that stay as they were: a real identifier, a former
/// one, and a null target, which declares no edge.
#[test]
fn a_real_a_former_and_a_null_target_read_as_before() {
    for shelf in SHELVES {
        for (label, target, id) in [
            ("real", "HW-DR-0002", "HW-DR-0002"),
            (
                "former",
                "HW-DR-0009",
                "HW-DR-0002\nformer_ids: [HW-DR-0009]",
            ),
        ] {
            let root = Root::replaced(label, shelf, target, id);
            let check = root.check();
            assert!(!check.contains(UNRESOLVED), "{shelf} {label}\n{check}");
            let explain = root.explain_first();
            assert!(explain.contains("0002-b.md"), "{shelf} {label}\n{explain}");
            root.run(&["check", "--fix", "--now", NOW]);
            let second = root.read("0002-b.md");
            assert!(
                second.contains("supersedes") && second.contains("HW-DR-0001"),
                "{shelf} {label}: the other half is written\n{second}"
            );
        }
        let root = Root::replaced("null", shelf, "", "\"\"");
        let check = root.check();
        assert!(!check.contains(UNRESOLVED), "{shelf} null\n{check}");
        root.fix_writes_no_relation();
    }
}

/// A blank target has no identifier to mint and no text to correct. The
/// author writes one or deletes the entry (#2849).
#[test]
fn a_blank_target_is_never_offered_as_an_identifier() {
    const DECISIONS: &str = SHELVES[0];
    const SECOND: &str = "id: HW-DR-0002\nstatus: current\n";
    let governs = |target: &str| {
        format!("id: HW-DR-0001\nstatus: current\nrelations:\n  governs: {target}\n")
    };
    let replaced = |target: &str| {
        format!("id: HW-DR-0001\nstatus: superseded\nrelations:\n  superseded_by: {target}\n")
    };
    for (label, name, first) in [
        ("empty", "superseded_by", replaced("\"\"")),
        ("spaces", "superseded_by", replaced("\"  \"")),
        ("item", "superseded_by", replaced("[\"\"]")),
        ("mapping", "superseded_by", replaced("[{to: \"\"}]")),
        ("anchor", "governs", governs("[\"\"]")),
        ("anchor-list", "governs", governs("[{to: [\"\", \" \"]}]")),
    ] {
        let check = Root::new(&format!("advice-{label}"), DECISIONS, &first, SECOND).check();
        assert!(
            check.contains(&format!(
                "the entry under `{name}` is blank, so write the identifier or the path that it means, or delete the entry"
            )),
            "{label}: the advice says what to do\n{check}"
        );
        for offer in ["or mint `", "correct `"] {
            assert!(!check.contains(offer), "{label}: `{offer}`\n{check}");
        }
    }
    let check = Root::new("advice-real", DECISIONS, &replaced("HW-DR-0099"), SECOND).check();
    assert!(
        check.contains("write the identifier of a document that exists under `superseded_by`, or mint `HW-DR-0099` on the document this entry means"),
        "a target that is not blank keeps its text\n{check}"
    );
}

/// A blank `id` spends nothing, so no claim is owed for it, and the claim and
/// the correction of the document beside it are written (#2849).
#[test]
fn a_blank_id_owes_no_claim_and_stops_no_other_correction() {
    for (label, id) in [
        ("claim-empty", "\"\""),
        ("claim-spaces", "\"  \""),
        ("claim-tab", "\"\\t\""),
    ] {
        let root = Root::with_body(
            label,
            SHELVES[0],
            &format!("id: {id}\nstatus: current\n"),
            "id: HW-DR-0002\nstatus: current\n",
            "We don't.",
        );
        let check = root.check();
        assert!(
            check.contains("write the identifier of docs/decisions/0001-a.md in the form"),
            "{label}: the blank `id` is still an error with a remedy\n{check}"
        );
        assert!(
            !check.contains("is spent by docs/decisions/0001-a.md"),
            "{label}: the blank `id` is not spent\n{check}"
        );
        root.fix_writes_the_contraction(label);
        assert_eq!(root.claims(), ["decision_id/HW-DR-0002"], "{label}");
    }
    let root = Root::with_body(
        "claim-real",
        SHELVES[0],
        "id: HW-DR-0001\nstatus: current\n",
        "id: HW-DR-0002\nstatus: current\n",
        "We don't.",
    );
    root.fix_writes_the_contraction("claim-real");
    assert_eq!(
        root.claims(),
        ["decision_id/HW-DR-0001", "decision_id/HW-DR-0002"],
        "an `id` that is not blank still gets its claim"
    );
}

/// A half cannot name a document whose `id` is blank, so none is offered, and
/// the author gives the document its `id` first (#2849).
#[test]
fn a_blank_id_is_written_into_no_other_half() {
    for shelf in SHELVES {
        for (label, id, name, owed, second_status) in [
            ("half", "\"\"", "supersedes", "superseded_by", "superseded"),
            (
                "half-spaces",
                "\"  \"",
                "supersedes",
                "superseded_by",
                "superseded",
            ),
            (
                "half-tab",
                "\"\\t\"",
                "supersedes",
                "superseded_by",
                "superseded",
            ),
            (
                "half-inverse",
                "\"\"",
                "superseded_by",
                "supersedes",
                "current",
            ),
        ] {
            let first_status = if second_status == "current" {
                "superseded"
            } else {
                "current"
            };
            let root = Root::with_body(
                label,
                shelf,
                &format!("id: {id}\nstatus: {first_status}\nrelations:\n  {name}: [HW-DR-0002]\n"),
                &format!("id: HW-DR-0002\nstatus: {second_status}\n"),
                "We don't.",
            );
            let check = root.check();
            assert!(
                check.contains(&format!(
                    "give {shelf}/0001-a.md its `id` first, because `{owed}` in {shelf}/0002-b.md has to name it"
                )),
                "{shelf} {label}: the advice names the blank document\n{check}"
            );
            let second = root.fix_writes_the_contraction(label);
            assert!(
                !second.contains("relations:") && !second.contains(owed),
                "{shelf} {label}: no half is written\n{second}"
            );
        }
        let root = Root::with_body(
            "half-real",
            shelf,
            "id: HW-DR-0001\nstatus: current\nrelations:\n  supersedes: [HW-DR-0002]\n",
            "id: HW-DR-0002\nstatus: superseded\n",
            "We don't.",
        );
        let second = root.fix_writes_the_contraction("half-real");
        assert!(
            second.contains("superseded_by") && second.contains("HW-DR-0001"),
            "{shelf}: an `id` that is not blank still gets its half\n{second}"
        );
    }
}

/// A half that names its own document keeps its own remedy, because an `id`
/// does not repair it (#2849).
#[test]
fn a_blank_id_that_names_its_own_document_keeps_that_remedy() {
    let root = Root::new(
        "own",
        SHELVES[0],
        "id: \"\"\nformer_ids: [HW-DR-0009]\nstatus: current\nrelations:\n  supersedes: [HW-DR-0009]\n",
        "id: HW-DR-0002\nstatus: current\n",
    );
    let check = root.check();
    assert!(
        check.contains("the entry `supersedes: HW-DR-0009` names its own document, so retarget it"),
        "{check}"
    );
    assert!(!check.contains("its `id` first"), "{check}");
}

/// A back-link can reach a document with a blank `id` by a former one. The
/// entry is not rewritten to the blank value (#2849).
#[test]
fn a_blank_id_replaces_no_back_link_with_another_scope() {
    let corpus = |label: &str, id: &str, back: &str| {
        Root::with_body(
            label,
            SHELVES[0],
            &format!("id: {id}\nstatus: current\nrelations:\n  overrides:\n    - to: HW-DR-0002\n      scope: retries\n"),
            &format!("id: HW-DR-0002\nstatus: current\nrelations:\n  overridden_by:\n    - to: {back}\n      scope: timeouts\n"),
            "We don't.",
        )
    };
    for (label, id) in [("scope-empty", "\"\""), ("scope-spaces", "\"  \"")] {
        let root = corpus(
            label,
            &format!("{id}\nformer_ids: [HW-DR-0009]"),
            "HW-DR-0009",
        );
        let check = root.check();
        assert!(
            check.contains("give docs/decisions/0001-a.md its `id` first, because `overridden_by` in docs/decisions/0002-b.md has to name it, and then write `scope: \"retries\"` on that entry"),
            "{label}: the advice names the blank document\n{check}"
        );
        let second = root.fix_writes_the_contraction(label);
        assert!(
            second.contains("- to: HW-DR-0009\n      scope: timeouts\n"),
            "{label}: the back-link stays as it was\n{second}"
        );
    }
    let second =
        corpus("scope-real", "HW-DR-0001", "HW-DR-0001").fix_writes_the_contraction("scope-real");
    assert!(
        second.contains("retries") && !second.contains("timeouts"),
        "an `id` that is not blank still gets the scope of its source\n{second}"
    );
}
