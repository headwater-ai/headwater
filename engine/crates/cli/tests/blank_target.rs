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
            check.contains("`.headwater/ids/decision_id/~` names docs/decisions/0001-a.md and that document declares no identifier"),
            "{label}\n{check}"
        );
    }
}
