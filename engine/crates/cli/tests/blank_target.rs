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
//!
//! [#2862](https://github.com/headwater-ai/headwater/issues/2862): `id:` with
//! no value, `id: ~` and `id: null` are blank too, two blank values are no
//! clash, and a target that is the path of a document is never offered as an
//! identifier to mint.
//!
//! [#2910](https://github.com/headwater-ai/headwater/issues/2910): a finding
//! names a document with a blank `id` by its path, and the graph keys an edge
//! on that name, so two such documents are never one.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const NOW: &str = "2026-12-27";

/// A kind with no identifier scheme, on a shelf of its own. No relation admits
/// `loose`, which has no scheme either.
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

  kinds.loose:
    purpose: rationale

  shelves.loose:
    title: The loose notes
    path: docs/loose/**
    homogeneous: true
    kind: loose
";

/// The shelf of each arm: `decision` declares a scheme, and `page` none.
const SHELVES: [&str; 2] = ["docs/decisions", "docs/pages"];

/// Each blank `id`, as the author writes it after `id:`: the null spellings of
/// the core schema first, and then the quoted text.
const NULLS: [(&str, &str); 5] = [
    ("no-value", ""),
    ("tilde", " ~"),
    ("null", " null"),
    ("null-title", " Null"),
    ("null-upper", " NULL"),
];
const QUOTED: [(&str, &str); 2] = [("empty", " \"\""), ("spaces", " \"  \"")];

fn blanks() -> impl Iterator<Item = (&'static str, &'static str)> {
    NULLS.into_iter().chain(QUOTED)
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
        assert!(
            check.contains("and its source `docs/decisions/0001-a.md` writes `scope: \"retries\"`"),
            "{label}: the message names it too (#2910)\n{check}"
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

/// The decisive case of #2862: a null `id` spends no identifier and goes into
/// no other half, as a quoted blank one does.
#[test]
fn a_null_id_is_a_blank_id() {
    for shelf in SHELVES {
        for (label, id) in NULLS {
            let label = &format!("null-{label}");
            let root = Root::with_body(
                label,
                shelf,
                &format!("id:{id}\nstatus: current\nrelations:\n  supersedes: [HW-DR-0002]\n"),
                "id: HW-DR-0002\nstatus: superseded\n",
                "We don't.",
            );
            let check = root.check();
            assert!(
                check.contains(&format!(
                    "give {shelf}/0001-a.md its `id` first, because `superseded_by` in {shelf}/0002-b.md has to name it"
                )),
                "{shelf} {label}: the advice names the blank document\n{check}"
            );
            let second = root.fix_writes_the_contraction(label);
            assert!(
                !second.contains("relations:"),
                "{shelf} {label}: no half is written\n{second}"
            );
            let claims: &[&str] = match shelf {
                "docs/decisions" => &["decision_id/HW-DR-0002"],
                _ => &[],
            };
            assert_eq!(root.claims(), claims, "{shelf} {label}");
        }
    }
}

/// A back-link that holds another scope is not rewritten to a null `id`.
#[test]
fn a_null_id_replaces_no_back_link_with_another_scope() {
    let root = Root::with_body(
        "null-scope",
        SHELVES[0],
        "id: ~\nformer_ids: [HW-DR-0009]\nstatus: current\nrelations:\n  overrides:\n    - to: HW-DR-0002\n      scope: retries\n",
        "id: HW-DR-0002\nstatus: current\nrelations:\n  overridden_by:\n    - to: HW-DR-0009\n      scope: timeouts\n",
        "We don't.",
    );
    let second = root.fix_writes_the_contraction("null-scope");
    assert!(
        second.contains("- to: HW-DR-0009\n      scope: timeouts\n") && !second.contains("retries"),
        "the back-link stays, and no entry is added beside it\n{second}"
    );
}

/// Two documents with a blank `id` claim nothing twice. Each one is told that
/// it has no identifier: at its own path where its kind has a scheme, and in
/// the count on the lock where it has none.
#[test]
fn two_blank_ids_are_no_clash_and_each_document_has_no_identifier() {
    for (label, id) in blanks() {
        let front = format!("id:{id}\nstatus: current\n");
        for shelf in SHELVES {
            let check = Root::new(&format!("two-{label}"), shelf, &front, &front).check();
            assert!(
                !check.contains("identifier.claimed_twice ("),
                "{shelf} {label}\n{check}"
            );
            let (pattern, unusable) = match shelf {
                "docs/decisions" => (2, 0),
                _ => (0, 1),
            };
            assert_eq!(
                check
                    .matches("the `id` is blank, so this document has no identifier, and scheme `decision_id` declares the form `HW-DR-")
                    .count(),
                pattern,
                "{shelf} {label}\n{check}"
            );
            assert_eq!(
                check.matches("identifier.unusable (").count(),
                unusable,
                "{shelf} {label}\n{check}"
            );
            for name in ["0001-a.md", "0002-b.md"] {
                assert_eq!(
                    check.contains(&format!(
                        "write the identifier of {shelf}/{name} in the form"
                    )),
                    pattern == 2,
                    "{shelf} {label} {name}\n{check}"
                );
            }
            if unusable == 1 {
                assert!(
                    check.contains("the kind `page` declares no identifier scheme, and 2 of the 2 documents of the kind write no `id` or a blank one, so no edge can name them"),
                    "{shelf} {label}\n{check}"
                );
            }
            for shown in ["`` does not match", "`~`", "`null`"] {
                assert!(!check.contains(shown), "{shelf} {label}: {shown}\n{check}");
            }
        }
        // No relation admits `loose`, so nothing can name a document of it.
        let check = Root::new(&format!("two-{label}"), "docs/loose", &front, &front).check();
        assert!(
            !check.contains("identifier.unusable (")
                && !check.contains("identifier.claimed_twice ("),
            "loose {label}\n{check}"
        );
    }
}

/// The count on the lock is over the documents with no usable `id` alone, and
/// its sentence names a blank one only where there is one.
#[test]
fn the_count_of_a_kind_with_no_scheme_holds_a_blank_and_an_absent_id() {
    let current = "status: current\n";
    for (label, first, second, says) in [
        ("count-one", "id: ~\n", "id: named\n", "1 of the 2 documents of the kind writes no `id` or a blank one, so no edge can name it"),
        ("count-both", "id: ~\n", "", "2 of the 2 documents of the kind write no `id` or a blank one, so no edge can name them"),
        ("count-absent", "id: named\n", "", "1 of the 2 documents of the kind writes no `id`, so no edge can name it"),
    ] {
        let check = Root::new(
            label,
            SHELVES[1],
            &format!("{first}{current}"),
            &format!("{second}{current}"),
        )
        .check();
        assert!(check.contains(says), "{label}\n{check}");
        assert_eq!(
            check.contains("and `identifier.pattern.not_met` names each one whose `id` is blank"),
            label != "count-absent",
            "{label}\n{check}"
        );
    }
}

/// The neighbors that stay a clash or stay text: one real `id` twice, and a
/// quoted `"~"`, which an author wrote as a word.
#[test]
fn a_real_id_twice_is_a_clash_and_a_quoted_tilde_is_text() {
    let real = "id: HW-DR-0002\nstatus: current\n";
    let check = Root::new("twice-real", SHELVES[0], real, real).check();
    assert!(check.contains("identifier.claimed_twice ("), "{check}");
    let tilde = "id: \"~\"\nstatus: current\n";
    let check = Root::new("twice-tilde", SHELVES[0], tilde, tilde).check();
    assert!(check.contains("identifier.claimed_twice ("), "{check}");
    assert!(check.contains("`~` does not match `HW-DR-"), "{check}");
}

/// A blank former identifier is compared with nothing, live or former.
#[test]
fn a_blank_former_id_is_no_clash() {
    for (label, former) in [
        ("former-empty", "[\"\"]"),
        ("former-word", "\"\""),
        ("former-null", "~"),
        ("former-null-item", "[~]"),
        ("former-no-value", ""),
    ] {
        let front = |id: &str| format!("id: {id}\nformer_ids: {former}\nstatus: current\n");
        let check = Root::new(
            label,
            SHELVES[0],
            &front("HW-DR-0001"),
            &front("HW-DR-0002"),
        )
        .check();
        assert!(
            !check.contains("identifier.claimed_twice ("),
            "{label}\n{check}"
        );
    }
    let front = |id: &str| format!("id: {id}\nformer_ids: [HW-DR-0009]\nstatus: current\n");
    let check = Root::new(
        "former-real",
        SHELVES[0],
        &front("HW-DR-0001"),
        &front("HW-DR-0002"),
    )
    .check();
    assert!(check.contains("identifier.claimed_twice ("), "{check}");
}

/// A target that is the path of a document gets that document's `id`, or the
/// advice to give it one. The path is never an identifier to mint.
#[test]
fn a_path_target_is_never_offered_as_an_identifier_to_mint() {
    for shelf in SHELVES {
        let absent = ("absent", None);
        let real = ("real", Some(" HW-DR-0002"));
        for (label, id) in blanks()
            .map(|(label, id)| (label, Some(id)))
            .chain([absent, real])
        {
            for (spelling, dot, region) in [
                ("plain", "", ""),
                ("dot", "./", ""),
                ("region", "", "#part"),
                ("backslash", "", ""),
            ] {
                let target = format!("{dot}{shelf}/0002-b.md{region}");
                let target = match spelling {
                    "backslash" => target.replace('/', "\\"),
                    _ => target,
                };
                let id = id.map(|id| format!("id:{id}\n")).unwrap_or_default();
                let root = Root::new(
                    &format!("path-{label}-{spelling}"),
                    shelf,
                    &format!("id: HW-DR-0001\nstatus: superseded\nrelations:\n  superseded_by: {target}\n"),
                    &format!("{id}status: current\n"),
                );
                let check = root.check();
                assert!(!check.contains("or mint `"), "{shelf} {label}\n{check}");
                let (says, advice) = match label {
                    "real" => (
                        format!("that target is the path of `HW-DR-0002` ({shelf}/0002-b.md), and a relation names a document by its identifier"),
                        format!("write `HW-DR-0002` in place of `{target}` under `superseded_by`"),
                    ),
                    _ => (
                        format!("that target is the path of {shelf}/0002-b.md, which has no identifier, and a relation names a document by its identifier"),
                        format!("give {shelf}/0002-b.md its `id`, and then write that in place of `{target}` under `superseded_by`"),
                    ),
                };
                assert!(check.contains(&says), "{shelf} {label} {spelling}\n{check}");
                assert!(
                    check.contains(&advice),
                    "{shelf} {label} {spelling}\n{check}"
                );
            }
        }
    }
}

/// A symlink onto the document is a second path to it (#1417).
#[cfg(unix)]
#[test]
fn a_symlink_onto_a_document_with_a_blank_id_is_its_path() {
    let root = Root::replaced("symlink", SHELVES[0], "docs/link.md", "\"\"");
    std::os::unix::fs::symlink("decisions/0002-b.md", root.at.join("docs/link.md"))
        .expect("the link is made");
    let check = root.check();
    assert!(
        check.contains("give docs/decisions/0002-b.md its `id`, and then write that in place of `docs/link.md` under `superseded_by`"),
        "{check}"
    );
}

/// The path of a document that no shelf claims. It needs a kind, and its `id`
/// too where that is blank.
#[test]
fn a_path_target_with_no_kind_is_given_a_kind() {
    for (label, id, then) in [
        (
            "stray-blank",
            " \"\"",
            "Give it its `id` too, because that is blank. Then write that `id`",
        ),
        (
            "stray-null",
            "",
            "Give it its `id` too, because that is blank. Then write that `id`",
        ),
        ("stray-real", " HW-DR-0009", "Then write `HW-DR-0009`"),
    ] {
        let root = Root::replaced(label, SHELVES[0], "docs/stray/x.md", "HW-DR-0002");
        std::fs::create_dir_all(root.at.join("docs/stray")).expect("the folder is made");
        std::fs::write(
            root.at.join("docs/stray/x.md"),
            format!("---\nid:{id}\ntitle: X\n---\n\n# X\n\nA fixture.\n"),
        )
        .expect("the document writes");
        let check = root.check();
        assert!(!check.contains("or mint `"), "{label}\n{check}");
        assert!(
            check.contains(&format!("give docs/stray/x.md a kind, because both ends of a declared relation are kinds and only a typed document is a node. {then} in place of `docs/stray/x.md` under `superseded_by`")),
            "{label}\n{check}"
        );
    }
}

/// The word `null` in prose, or as the text of a link, names no document
/// where one writes `id: null`.
#[test]
fn a_null_id_is_no_name_that_prose_or_a_link_can_write() {
    const BODY: &str = "The value is null, and [null](0002-b.md) is a link.";
    let corpus = |label: &str, id: &str, body: &str| {
        Root::with_body(
            label,
            SHELVES[0],
            &format!("id: {id}\nstatus: current\n"),
            "id: HW-DR-0002\nstatus: current\n",
            body,
        )
        .check()
    };
    let rules = [
        "relation.mention.undeclared (",
        "link.identifier.mismatch (",
    ];
    let check = corpus("prose-null", "null", BODY);
    for rule in rules {
        assert!(!check.contains(rule), "{rule}\n{check}");
    }
    let check = corpus(
        "prose-real",
        "HW-DR-0001",
        &BODY.replace("null", "HW-DR-0001"),
    );
    for rule in rules {
        assert!(
            check.contains(rule),
            "a real `id` is a name: {rule}\n{check}"
        );
    }
}

/// A claim file that an earlier `check --fix` made for a null `id` is
/// reported, because no document carries that value.
#[test]
fn a_claim_file_named_for_a_null_id_is_reported() {
    for (label, id) in [("claim-tilde", "~"), ("claim-blank", "\"  \"")] {
        let root = Root::new(
            label,
            SHELVES[0],
            &format!("id: {id}\nstatus: current\n"),
            "id: HW-DR-0002\nstatus: current\n",
        );
        let store = root.at.join(".headwater/ids/decision_id");
        std::fs::create_dir_all(&store).expect("the store is made");
        std::fs::write(store.join("~"), "docs/decisions/0001-a.md\n").expect("the claim writes");
        let check = root.check();
        assert!(
            check.contains("`.headwater/ids/decision_id/~` is no claim, because no document can have a null or a blank as its identifier"),
            "{label}\n{check}"
        );
    }
}

/// The three forms that the decisive cases of #2910 hold.
const FORMS: [(&str, &str); 3] = [("empty", " \"\""), ("no-value", ""), ("tilde", " ~")];

const UNRECIPROCATED: &str = "relation.reciprocity.missing (";

impl Root {
    /// One more document on the shelf, with the front matter of
    /// [`Root::with_body`].
    fn document(&self, name: &str, extra: &str) {
        std::fs::write(
            self.at.join(self.shelf).join(name),
            format!("---\ntitle: C\nstatus_since: 2026-12-01\nlast_verified: 2026-12-01\nsummary: A fixture document.\n{extra}---\n\n# C\n\nA fixture.\n"),
        )
        .expect("the document writes");
    }

    /// A and B, each with the blank `id` and the lines after it, and a third
    /// document that `third` describes after its `id`.
    fn twins(label: &str, id: &str, first: &str, second: &str, third: &str) -> Root {
        let root = Root::new(
            label,
            SHELVES[0],
            &format!("id:{id}\n{first}"),
            &format!("id:{id}\n{second}"),
        );
        root.document("0003-c.md", &format!("id: HW-DR-0003\n{third}"));
        root
    }

    /// The report of a change that moved each named document from the version
    /// `prior` holds.
    fn check_change(&self, prior: &[(&str, &str)]) -> String {
        let mut manifest = String::from("headwater change 1\n");
        for (at, (path, text)) in prior.iter().enumerate() {
            let file = self.at.join(format!("prior-{at}.md"));
            std::fs::write(&file, text).expect("the prior version writes");
            manifest.push_str(&format!("prior\t{path}\t{}\n", file.display()));
        }
        let change = self.at.join("change.txt");
        std::fs::write(&change, manifest).expect("the manifest writes");
        self.run(&[
            "check",
            "--now",
            NOW,
            "--change",
            change.to_str().expect("the path is UTF-8"),
        ])
    }
}

/// No message holds a name that is not there.
fn names_no_blank(label: &str, check: &str) {
    for blank in ["``", "`  `", "`~`", " ~ "] {
        assert!(!check.contains(blank), "{label}: {blank}\n{check}");
    }
}

/// The decisive case of #2910. Two documents with a blank `id` that write one
/// relation to one target are two edges, so each one gets its finding, and
/// the finding names the document by its path.
#[test]
fn two_blank_ids_with_one_target_get_a_finding_each() {
    const SUPERSEDES: &str = "status: current\nrelations:\n  supersedes: [HW-DR-0003]\n";
    for (label, id) in FORMS {
        let root = Root::twins(
            &format!("twins-{label}"),
            id,
            SUPERSEDES,
            SUPERSEDES,
            "status: superseded\n",
        );
        let before = [
            root.read("0001-a.md"),
            root.read("0002-b.md"),
            root.read("0003-c.md"),
        ];
        let check = root.check();
        assert_eq!(check.matches(UNRECIPROCATED).count(), 2, "{label}\n{check}");
        for name in ["0001-a.md", "0002-b.md"] {
            assert!(
                check.contains(&format!(
                    "`docs/decisions/{name}` declares `supersedes: HW-DR-0003`, and `supersedes` requires both ends"
                )),
                "{label} {name}\n{check}"
            );
        }
        names_no_blank(label, &check);
        // The name is to print. No patch writes it as an identifier.
        root.run(&["check", "--fix", "--now", NOW]);
        assert_eq!(
            [
                root.read("0001-a.md"),
                root.read("0002-b.md"),
                root.read("0003-c.md"),
            ],
            before,
            "{label}: `check --fix` writes nothing"
        );
        assert_eq!(root.claims(), ["decision_id/HW-DR-0003"], "{label}");
    }
}

/// The target end can be blank too: the back-link that C writes to A by a
/// former identifier settles A and not B, and one to each settles both.
#[test]
fn a_back_link_to_one_blank_id_settles_that_document_alone() {
    let lines = |former: &str| {
        format!("former_ids: [{former}]\nstatus: current\nrelations:\n  supersedes: [HW-DR-0003]\n")
    };
    for (label, id) in FORMS {
        let corpus = |label: &str, back: &str| {
            Root::twins(
                label,
                id,
                &lines("HW-DR-0009"),
                &lines("HW-DR-0008"),
                &format!("status: superseded\nrelations:\n  superseded_by: [{back}]\n"),
            )
            .check()
        };
        let check = corpus(&format!("former-one-{label}"), "HW-DR-0009");
        assert_eq!(check.matches(UNRECIPROCATED).count(), 1, "{label}\n{check}");
        assert!(
            check.contains("`docs/decisions/0002-b.md` declares `supersedes: HW-DR-0003`, and"),
            "{label}\n{check}"
        );
        let check = corpus(&format!("former-both-{label}"), "HW-DR-0009, HW-DR-0008");
        for rule in [UNRECIPROCATED, "relation.declaration.unusable ("] {
            assert!(!check.contains(rule), "{label} {rule}\n{check}");
        }
    }
}

/// An entry that binds to nothing is keyed on the same name.
#[test]
fn two_blank_ids_with_one_missing_target_get_a_finding_each() {
    const MISSING: &str = "status: current\nrelations:\n  supersedes: [HW-DR-0099]\n";
    for (label, id) in FORMS {
        let check = Root::twins(
            &format!("missing-{label}"),
            id,
            MISSING,
            MISSING,
            "status: current\n",
        )
        .check();
        assert_eq!(
            check.matches("relation.target.unresolved (").count(),
            2,
            "{label}\n{check}"
        );
        for name in ["0001-a.md", "0002-b.md"] {
            assert!(
                check.contains(&format!(
                    "`docs/decisions/{name}` declares `supersedes: HW-DR-0099`, and that target"
                )),
                "{label} {name}\n{check}"
            );
        }
        names_no_blank(label, &check);
    }
}

/// `lifecycle.transition.not_permitted` and `lifecycle.deletion.not_permitted`
/// read the `id` from the front matter of the document or of its prior
/// version. A quoted `"~"` is text, so it is a name.
#[test]
fn a_refused_movement_or_deletion_names_the_path_of_a_blank_id() {
    let prior = |id: &str| {
        format!("---\nid:{id}\ntitle: A\nstatus: superseded\nstatus_since: 2026-12-01\n---\n\n# A\n\nA fixture.\n")
    };
    for (label, id) in blanks().chain([("quoted-tilde", " \"~\""), ("real", " HW-DR-0001")]) {
        let root = Root::new(
            &format!("moved-{label}"),
            SHELVES[0],
            &format!("id:{id}\nstatus: current\n"),
            "id: HW-DR-0002\nstatus: current\n",
        );
        let (moved, gone) = match label {
            "quoted-tilde" => ("~", "~"),
            "real" => ("HW-DR-0001", "HW-DR-0001"),
            _ => ("docs/decisions/0001-a.md", "docs/decisions/0009-gone.md"),
        };
        let prior = prior(id);
        let check = root.check_change(&[
            ("docs/decisions/0001-a.md", &prior),
            ("docs/decisions/0009-gone.md", &prior),
        ]);
        for opens in [
            format!("lifecycle.transition.not_permitted (OB-LIFE-1): {moved} moved from `superseded` to `current`"),
            format!("lifecycle.deletion.not_permitted (OB-LIFE-4): {gone} stood at `superseded`"),
        ] {
            assert!(check.contains(&opens), "{label}: {opens}\n{check}");
        }
    }
}

/// A rule that prints an end of the pair, and one that prints the source of an
/// entry.
#[test]
fn the_other_edge_rules_name_the_path_of_a_blank_id() {
    for (label, id) in FORMS {
        let root = Root::new(
            &format!("ends-{label}"),
            SHELVES[0],
            &format!("id:{id}\nformer_ids: [HW-DR-0009]\nstatus: current\nrelations:\n  supersedes: [HW-DR-0009]\n  conflicts_with: [HW-DR-0002]\n"),
            "id: HW-DR-0002\nstatus: current\n",
        );
        let check = root.check();
        for says in [
            "`docs/decisions/0001-a.md` declares `supersedes: HW-DR-0009`, and that names the document that declares it",
            "name the document that `docs/decisions/0001-a.md` actually means under `supersedes`",
            "`docs/decisions/0001-a.md` declares `conflicts_with` to `HW-DR-0002`",
        ] {
            assert!(check.contains(says), "{label}: {says}\n{check}");
        }
        names_no_blank(label, &check);
    }
}

/// The resolver of a citation prints the document that asserts the edge. That
/// is its path where the `id` is blank, and its `id` where it has one.
#[test]
fn a_citation_names_the_path_of_a_blank_id() {
    for (label, id, name) in [
        ("empty", " \"\"", "docs/verifications/0001-v.md"),
        ("no-value", "", "docs/verifications/0001-v.md"),
        ("tilde", " ~", "docs/verifications/0001-v.md"),
        ("identifier", " HW-DR-0009", "HW-DR-0009"),
    ] {
        let root = Root::new(
            &format!("cited-{label}"),
            SHELVES[0],
            "id: HW-DR-0001\nstatus: current\n",
            "id: HW-DR-0002\nstatus: current\n",
        );
        for folder in ["docs/verifications", "tests"] {
            std::fs::create_dir_all(root.at.join(folder)).expect("the folder is made");
        }
        std::fs::write(root.at.join("tests/x.rs"), "fn t() {}\n").expect("the source writes");
        std::fs::write(
            root.at.join("docs/verifications/0001-v.md"),
            format!("---\nid:{id}\ntitle: V\nstatus: current\nstatus_since: 2026-12-01\nlast_verified: 2026-12-01\nsummary: A fixture document.\nrelations:\n  cited_in: [tests/x.rs]\n---\n\n# V\n\nA fixture.\n"),
        )
        .expect("the verification writes");
        let check = root.check();
        assert!(
            check.contains(&format!(
                "`{name}`, the document that asserts this edge, does not start `HW-VER-`"
            )),
            "{label}\n{check}"
        );
        names_no_blank(label, &check);
    }
}

/// A claim file with the name of a null, or of spaces, can be the claim of no
/// document, whatever it names, so the one remedy is to delete it.
#[test]
fn a_claim_file_with_a_blank_name_is_deleted() {
    for (label, name) in [
        ("tilde", "~"),
        ("null", "null"),
        ("null-title", "Null"),
        ("null-upper", "NULL"),
        // Windows drops the spaces that end a name, so no file there has it.
        #[cfg(not(windows))]
        ("spaces", "  "),
    ] {
        for (form, claimant) in [
            ("live", "docs/decisions/0001-a.md\n"),
            ("gone", "docs/decisions/0009-gone.md\n"),
            ("empty", ""),
        ] {
            let root = Root::new(
                &format!("claim-{label}-{form}"),
                SHELVES[0],
                "id: HW-DR-0001\nstatus: current\n",
                "id: HW-DR-0002\nstatus: current\n",
            );
            let store = root.at.join(".headwater/ids/decision_id");
            std::fs::create_dir_all(&store).expect("the store is made");
            std::fs::write(store.join(name), claimant)
                .unwrap_or_else(|why| panic!("{label} {form}: the claim writes: {why}"));
            // Not on one line, because that would drop the spaces of a name.
            let output = root.output(&["check", "--now", NOW, "--format", "json"]);
            let check = String::from_utf8_lossy(&output.stdout).into_owned();
            let path = format!(".headwater/ids/decision_id/{name}");
            for says in [
                format!("`{path}` is no claim, because no document can have a null or a blank as its identifier"),
                format!("delete `{path}`\""),
            ] {
                assert!(check.contains(&says), "{label} {form}: {says}\n{check}");
            }
            for never in ["Repoint", "write the path"] {
                assert!(!check.contains(never), "{label} {form}: {never}\n{check}");
            }
        }
    }
}

/// A quoted `"~"` is text, so its claim file is a claim.
#[test]
fn a_claim_file_of_a_quoted_tilde_is_a_claim() {
    let root = Root::new(
        "claim-quoted",
        SHELVES[0],
        "id: \"~\"\nstatus: current\n",
        "id: HW-DR-0002\nstatus: current\n",
    );
    let store = root.at.join(".headwater/ids/decision_id");
    std::fs::create_dir_all(&store).expect("the store is made");
    std::fs::write(store.join("~"), "docs/decisions/0001-a.md\n").expect("the claim writes");
    let check = root.check();
    assert!(!check.contains("identifier.claim.stale ("), "{check}");
}

/// A path is no identifier, so no advice offers to mint one. The words stay
/// for a target that can be an identifier.
#[test]
fn a_path_that_names_no_document_is_not_offered_to_mint() {
    let real = |root: &Root| root.at.join("docs/decisions/0002-b.md");
    for (label, target) in [
        ("absolute", "/abs/x.md"),
        ("absolute-real", "REAL"),
        ("drive", "C:\\docs\\x.md"),
        ("drive-slash", "c:/docs/x.md"),
        ("backslash", "\\\\host\\x.md"),
        ("climbs", "../x.md"),
        ("plain", "docs/decisions/../loose/plain.md"),
        ("outside-the-corpus", "README.md"),
        ("linked", "docs/linked.md"),
        ("region", "README.md#part"),
        ("identifier", "HW-DR-0099"),
    ] {
        let root = Root::new(
            &format!("path-{label}"),
            SHELVES[0],
            "id: HW-DR-0001\nstatus: superseded\n",
            "id: HW-DR-0002\nstatus: current\n",
        );
        let target = target.replace("REAL", &real(&root).display().to_string());
        std::fs::create_dir_all(root.at.join("docs/loose")).expect("the folder is made");
        for plain in ["docs/loose/plain.md", "README.md"] {
            std::fs::write(root.at.join(plain), "# Plain\n\nNo front matter.\n")
                .expect("the file writes");
        }
        #[cfg(unix)]
        std::os::unix::fs::symlink("loose/plain.md", root.at.join("docs/linked.md"))
            .expect("the link is made");
        #[cfg(not(unix))]
        std::fs::write(root.at.join("docs/linked.md"), "# Plain\n").expect("the file writes");
        root.document(
            "0001-a.md",
            &format!(
                "id: HW-DR-0001\nstatus: superseded\nrelations:\n  superseded_by: '{target}'\n"
            ),
        );
        let check = root.check();
        assert!(check.contains(UNRESOLVED), "{label}\n{check}");
        assert_eq!(
            check.contains(&format!("or mint `{target}`")),
            label == "identifier",
            "{label}\n{check}"
        );
        // A path with a drive letter reaches the document on Windows, and the
        // remedy is then its identifier.
        let reaches = cfg!(windows) && label == "absolute-real";
        assert_eq!(
            check.contains(&format!(
                "write `HW-DR-0002` in place of `{target}` under `superseded_by`"
            )),
            reaches,
            "{label}\n{check}"
        );
        assert_eq!(
            check.contains("write the identifier of a document that exists under `superseded_by`, because a relation names a document by its identifier and not by a path"),
            label != "identifier" && !reaches,
            "{label}\n{check}"
        );
    }
}

/// A named pipe keeps its own message. Its remedy asks for no regular file in
/// its place where no document can have the name.
#[cfg(unix)]
#[test]
fn a_named_pipe_with_the_name_of_a_null_is_deleted_and_not_replaced() {
    let root = Root::new(
        "claim-pipe",
        SHELVES[0],
        "id: HW-DR-0001\nstatus: current\n",
        "id: HW-DR-0002\nstatus: current\n",
    );
    let store = root.at.join(".headwater/ids/decision_id");
    std::fs::create_dir_all(&store).expect("the store is made");
    for (name, replaced) in [("null", false), ("HW-DR-0009", true)] {
        let made = Command::new("mkfifo")
            .arg(store.join(name))
            .status()
            .expect("mkfifo runs");
        assert!(made.success(), "the named pipe is made");
        let check = root.check();
        assert!(
            check.contains(&format!(
                "`.headwater/ids/decision_id/{name}` is a named pipe"
            )),
            "{name}\n{check}"
        );
        assert_eq!(
            check.contains(&format!("delete `.headwater/ids/decision_id/{name}`. If the identifier was spent, put a regular file")),
            replaced,
            "{name}\n{check}"
        );
    }
}

/// The target end of a pair, which binds by a former identifier.
#[test]
fn an_edge_rule_names_the_path_of_a_target_with_a_blank_id() {
    for (label, id) in FORMS {
        let check = Root::new(
            &format!("target-end-{label}"),
            SHELVES[0],
            "id: HW-DR-0001\nstatus: current\nrelations:\n  conflicts_with: [HW-DR-0009]\n",
            &format!("id:{id}\nformer_ids: [HW-DR-0009]\nstatus: current\n"),
        )
        .check();
        let says = "`HW-DR-0001` declares `conflicts_with` to `docs/decisions/0002-b.md`";
        assert!(check.contains(says), "{label}\n{check}");
    }
}
