// SPDX-License-Identifier: Apache-2.0
//! What `check --strict` makes of a document whose folder and front matter
//! state two different values for one facet.
//!
//! # The defect this target exists for
//!
//! An adopter keeps one folder per bounded context and declared the shelf
//! `docs/contexts/{context}/contracts/**` (#2101). Before the binding existed,
//! `{context}` was a literal segment, so no document was on that shelf, and a
//! contract under `billing/` that declared `context: shipping` passed a strict
//! run. The rule `shelf.bound_facet.disagrees` makes the disagreement a
//! finding.
//!
//! # The folder supplies the value (HW-DR-0139, #2302)
//!
//! The owner's ruling on #2101 also asked every document to state the value.
//! #2302 reverses that half: the folder supplies the value, every reader reads
//! it, and a document that states none gets no finding. A stated value that
//! equals the folder is a restatement, which `shelf.placement_is_primary`
//! reports at `warn`, so a strict run stays green on the upgrade. A shelf that
//! names a facet `overridable` takes a stated value that differs.
//!
//! # Why these cases drive the binary
//!
//! The claim is about an exit status and a report, on the terms
//! `discriminator_unresolved.rs` states. Each case assembles a scratch
//! repository from this repository's taxonomy, adds a facet and two bound
//! shelves to the overlay, writes documents onto a shelf, and runs the built
//! binary over the result.

use std::path::{Path, PathBuf};
use std::process::Command;

const RULE: &str = "shelf.bound_facet.disagrees";

fn repository() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../..")
        .canonicalize()
        .expect("the repository root resolves")
}

/// The declarations each case adds to this repository's overlay: a `stable`
/// facet `context` that no kind requires, a shelf that binds it, and a shelf
/// that binds `title`, which the kind `review_record` requires, and a more
/// specific shelf under the bound one that binds nothing. A second facet
/// `team` and a shelf that binds it and `title` together hold the case where
/// one document breaks two bindings in two ways. Every shelf
/// are heterogeneous, because `review_record` requires `doc_type` and a
/// homogeneous shelf refuses it as a restatement; a heterogeneous shelf is
/// also the one where no shelf is "the" shelf of a kind.
const OVERLAY: &str = "
  facets.context:
    type: string
    required: false
    volatility: stable
  shelves.contracts:
    path: docs/contexts/{context}/contracts/**
    homogeneous: false
    discriminator: doc_type
    kinds: [review_record]
  shelves.special:
    path: docs/contexts/billing/contracts/special/**
    homogeneous: false
    discriminator: doc_type
    kinds: [review_record]
  shelves.titled:
    path: docs/titled/{title}/**
    homogeneous: false
    discriminator: doc_type
    kinds: [review_record]
  facets.team:
    type: string
    required: false
    volatility: stable
  shelves.two:
    path: docs/two/{team}/{title}/**
    homogeneous: false
    discriminator: doc_type
    kinds: [review_record]
  shelves.open:
    path: docs/open/{context}/**
    homogeneous: false
    discriminator: doc_type
    kinds: [review_record]
    overridable: [context]
  facets.zone:
    type: string
    required: false
    volatility: stable
    values: [north, south]
    guidance:
      north: a document about the northern zone
      south: a document about the southern zone
  shelves.zoned:
    path: docs/zoned/{zone}/**
    homogeneous: false
    discriminator: doc_type
    kinds: [review_record]
  shelves.hashed:
    path: docs/hashed/{context}/**
    homogeneous: false
    discriminator: doc_type
    kinds: [review_record]
    comment: hash
";

/// A scratch repository holding this repository's taxonomy, with the three
/// shelves added, and nothing else.
struct Root {
    at: PathBuf,
}

impl Root {
    fn new(label: &str) -> Root {
        Root::overriding(label, "")
    }

    /// The same scratch, with `overrides` spliced at the head of the overlay's
    /// `override` block, each line indented as a member of it.
    fn overriding(label: &str, overrides: &str) -> Root {
        Root::headed(label, "", overrides)
    }

    /// The same scratch, with `head` written above the overlay's first line,
    /// where a corpus states its top-level keys such as `namespace`.
    fn headed(label: &str, head: &str, overrides: &str) -> Root {
        let at = std::env::temp_dir().join(format!(
            "headwater-cli-bound-facet-{}-{label}",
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
        let declarations = at.join(".headwater");
        std::fs::create_dir_all(&declarations).expect("the declaration directory is there");
        std::fs::copy(
            repository.join(".headwater/taxonomy.yml"),
            declarations.join("taxonomy.yml"),
        )
        .expect("the declaration copies");
        let overlay = std::fs::read_to_string(repository.join(".headwater/overlay.yml"))
            .expect("the overlay reads");
        assert!(
            overlay.contains("\nadd:\n"),
            "the overlay has an `add` block"
        );
        assert!(
            overlay.contains("\noverride:\n"),
            "the overlay has an `override` block"
        );
        std::fs::write(
            declarations.join("overlay.yml"),
            head.to_string()
                + &overlay
                    .replacen("\nadd:\n", &format!("\nadd:\n{OVERLAY}"), 1)
                    .replacen("\noverride:\n", &format!("\noverride:\n{overrides}"), 1),
        )
        .expect("the overlay writes");
        // The stubs `discriminator_unresolved.rs` writes, for the reason it
        // gives: the overlay names these paths outside the corpus root. The
        // rest stand in for one entry under each governed scope this
        // repository declares, so that `relation.scope.unmatched` is quiet and
        // a strict run over agreeing documents exits 0.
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

    fn write(&self, path: &str, text: &str) {
        let to = self.at.join(path);
        std::fs::create_dir_all(to.parent().expect("it has a parent"))
            .expect("the shelf directory is there");
        std::fs::write(to, text).expect("the document writes");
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

    fn strict(&self) -> Ran {
        self.run(&["check", "--strict", "--no-cache"])
    }
}

impl Drop for Root {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.at);
    }
}

/// The two streams held apart, on `discriminator_unresolved.rs`'s terms.
#[derive(Debug)]
struct Ran {
    code: Option<i32>,
    out: String,
    err: String,
}

impl Ran {
    /// Every finding of one rule, as the text report prints it: the location
    /// line, then the rule, the message and the fix joined by one space.
    fn of(&self, rule: &str) -> Vec<String> {
        let lines: Vec<&str> = self.out.lines().map(str::trim).collect();
        // `<rule>: ` where no obligation is named, `<rule> (<obligation>): `
        // where one is.
        let opens = [format!("{rule}: "), format!("{rule} (")];
        (1..lines.len())
            .filter(|at| opens.iter().any(|open| lines[*at].starts_with(open)))
            .map(|at| {
                let body: Vec<&str> = lines[at..]
                    .iter()
                    .copied()
                    .take_while(|line| !line.is_empty())
                    .collect();
                format!("{}\n{}", lines[at - 1], body.join(" "))
            })
            .collect()
    }

    fn of_rule(&self) -> Vec<String> {
        self.of(RULE)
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

const A: &str = "docs/contexts/billing/contracts/a.md";
const B: &str = "docs/contexts/billing/contracts/b.md";
const C: &str = "docs/contexts/billing/contracts/c.md";
const TITLED: &str = "docs/titled/probe/a.md";

/// A complete review record whose front matter opens with the lines given,
/// so the first of them is on line 2. `slug` makes its identifier unique.
fn record(slug: &str, lines: &str) -> String {
    format!(
        "---\n{lines}doc_type: review_record\nid: HW-REV-{slug}\ntitle: A contract {slug}\nsummary: One contract of the billing context.\nstatus: draft\nstatus_since: 2026-11-26\nlast_verified: 2026-11-26\n---\n\n# A contract\n\nThis is a contract.\n"
    )
}

/// The decisive case: one document agrees with its folder and one does not.
/// The disagreeing one is an error at its facet's line, naming both values,
/// and the agreeing one raises nothing.
#[test]
fn a_value_that_disagrees_with_its_folder_fails_a_strict_run() {
    let root = Root::new("disagrees");
    root.write(A, &record("a", ""));
    root.write(B, &record("b", "context: shipping\n"));
    let ran = root.strict();
    assert_eq!(
        ran.code,
        Some(1),
        "a strict run passed a document its folder contradicts\n{}{}",
        ran.out,
        ran.err
    );
    let found = ran.of_rule();
    assert_eq!(found.len(), 1, "one finding of {RULE}\n{}", ran.out);
    assert!(
        found[0].starts_with(&format!("{B}:2:")),
        "the finding anchors at the facet's line of b.md\n{}",
        ran.out
    );
    let head = found[0].lines().next().expect("the finding has a location");
    assert!(head.ends_with("error"), "the finding is an error\n{head}");
    for named in ["`billing`", "`shipping`", "`context`", "`contracts`"] {
        assert!(found[0].contains(named), "it names {named}\n{}", found[0]);
    }
    assert!(
        !ran.out.contains(&format!("{A}:")),
        "nothing is reported on a.md\n{}",
        ran.out
    );
}

const PLACEMENT: &str = "shelf.placement_is_primary";

/// The decisive case of #2302: two documents state no bound value, one of a
/// facet the kind requires (`title` on `titled`) and one of a facet it does
/// not (`context` on `contracts`). A strict run passes with no finding about
/// either, and the JSON export, which reads the census through the query
/// crate, carries the folder's value for each. `explain` prints the step
/// that supplied it.
///
/// Before #2302 the first assertion fails, because the required rule and the
/// absent arm of `shelf.bound_facet.disagrees` both fire. A build that taught
/// only `check` to read the folder still fails, at the export.
#[test]
fn an_absent_value_is_read_from_the_folder_by_check_and_by_the_export() {
    let root = Root::new("folder-supplies");
    root.write(
        TITLED,
        &record("t", "").replace("title: A contract t\n", ""),
    );
    root.write(C, &record("c", ""));
    let ran = root.strict();
    for rule in [RULE, "facet.required.missing", PLACEMENT] {
        let about: Vec<String> = ran
            .of(rule)
            .into_iter()
            .filter(|found| found.starts_with(TITLED) || found.starts_with(C))
            .collect();
        assert!(
            about.is_empty(),
            "{rule} reported an omitted bound value\n{}",
            ran.out
        );
    }
    assert_eq!(ran.code, Some(0), "{}{}", ran.out, ran.err);

    let exported = root.run(&["export", "--format", "json"]);
    assert_eq!(exported.code, Some(0), "{exported:?}");
    assert_eq!(
        exported_facet(&exported.out, TITLED, "title").as_deref(),
        Some("probe"),
        "the export carries the folder's `title`\n{}",
        exported.out
    );
    assert_eq!(
        exported_facet(&exported.out, C, "context").as_deref(),
        Some("billing"),
        "the export carries the folder's `context`\n{}",
        exported.out
    );

    let explained = root.run(&["explain", C]);
    assert_eq!(explained.code, Some(0), "{explained:?}");
    assert!(
        explained
            .out
            .contains("`contracts` binds `context` to the folder `billing`"),
        "explain prints the step that supplied the value\n{}",
        explained.out
    );
}

/// The value one document carries for one facet in a JSON export.
fn exported_facet(export: &str, path: &str, facet: &str) -> Option<String> {
    let parsed = headwater_yaml::load(export).expect("the export parses");
    member(member(&parsed.value, "graph")?, "documents")?
        .as_seq()?
        .iter()
        .find(|one| {
            member(&one.value, "path")
                .and_then(headwater_yaml::Value::as_scalar)
                .map(|s| s.text.as_str())
                == Some(path)
        })
        .and_then(|one| member(&one.value, "facets"))
        .and_then(|facets| member(facets, facet))
        .and_then(headwater_yaml::Value::as_scalar)
        .map(|scalar| scalar.text.clone())
}

/// A restated value that equals the folder is `shelf.placement_is_primary`
/// at `warn`, at the restated key, with the remedy that removes it. It is
/// advice: the owner ruled on 2026-12-07 that a strict run stays green on the
/// upgrade, so `--strict` exits 0. This rule reports nothing about it.
#[test]
fn a_value_that_agrees_with_its_folder_is_advice_to_remove_it() {
    let root = Root::new("agrees");
    root.write(A, &record("a", "context: billing\n"));
    let ran = root.strict();
    assert!(ran.of_rule().is_empty(), "{}", ran.out);
    let found = ran.of(PLACEMENT);
    assert_eq!(found.len(), 1, "one finding of {PLACEMENT}\n{}", ran.out);
    assert!(found[0].starts_with(&format!("{A}:2:")), "{}", ran.out);
    let head = found[0].lines().next().expect("the finding has a location");
    assert!(head.ends_with("warn"), "the restatement is advice\n{head}");
    for named in ["`contracts`", "`context`", "`billing`", "remove `context`"] {
        assert!(found[0].contains(named), "it names {named}\n{}", found[0]);
    }
    assert_eq!(
        ran.code,
        Some(0),
        "advice fails no strict run\n{}{}",
        ran.out,
        ran.err
    );
}

/// Clause 2 of #2302: a document that omits the bound value gets no finding,
/// and the strict run passes.
#[test]
fn an_absent_value_is_no_finding() {
    let root = Root::new("absent");
    root.write(C, &record("c", ""));
    let ran = root.strict();
    assert!(ran.of_rule().is_empty(), "{}", ran.out);
    assert!(ran.of(PLACEMENT).is_empty(), "{}", ran.out);
    assert_eq!(ran.code, Some(0), "{}{}", ran.out, ran.err);
}

/// A facet the kind requires is supplied by the folder, so
/// `facet.required.missing` does not fire on a document that omits it.
#[test]
fn an_absent_required_value_is_supplied_by_the_folder() {
    let root = Root::new("required");
    root.write(
        TITLED,
        &record("t", "").replace("title: A contract t\n", ""),
    );
    let ran = root.strict();
    assert!(ran.of_rule().is_empty(), "{}", ran.out);
    let required: Vec<String> = ran
        .of("facet.required.missing")
        .into_iter()
        .filter(|found| found.starts_with(TITLED))
        .collect();
    assert!(required.is_empty(), "{}", ran.out);
    assert_eq!(ran.code, Some(0), "{}{}", ran.out, ran.err);
}

/// Clause 3 of #2302: a shelf that names `context` overridable takes a
/// stated value that differs from the folder, and every reader reads the
/// stated one. The same document on the strict `contracts` shelf is refused.
#[test]
fn an_overridable_binding_takes_the_stated_value_and_a_strict_one_refuses_it() {
    const OPEN: &str = "docs/open/billing/o.md";
    let root = Root::new("overridable");
    root.write(OPEN, &record("o", "context: shipping\n"));
    let ran = root.strict();
    assert!(ran.of_rule().is_empty(), "{}", ran.out);
    assert_eq!(ran.code, Some(0), "{}{}", ran.out, ran.err);
    let exported = root.run(&["export", "--format", "json"]);
    assert_eq!(
        exported_facet(&exported.out, OPEN, "context").as_deref(),
        Some("shipping"),
        "{}",
        exported.out
    );
    let explained = root.run(&["explain", OPEN]);
    assert!(
        explained.out.contains("overrides it"),
        "explain says the stated value overrides the folder\n{}",
        explained.out
    );

    root.write(B, &record("b", "context: shipping\n"));
    let refused = root.strict();
    assert_eq!(refused.code, Some(1), "{}{}", refused.out, refused.err);
    let found = refused.of_rule();
    assert_eq!(found.len(), 1, "{}", refused.out);
    assert!(found[0].starts_with(&format!("{B}:2:")), "{}", refused.out);
}

/// A restatement on an overridable shelf is still a restatement: the stated
/// value equals the folder, so it says nothing the folder does not.
#[test]
fn a_restated_value_on_an_overridable_shelf_is_advice_too() {
    let root = Root::new("overridable-restated");
    root.write("docs/open/billing/o.md", &record("o", "context: billing\n"));
    let ran = root.strict();
    let found = ran.of(PLACEMENT);
    assert_eq!(found.len(), 1, "{}", ran.out);
    assert!(
        found[0]
            .lines()
            .next()
            .is_some_and(|head| head.ends_with("warn")),
        "{}",
        found[0]
    );
    assert_eq!(ran.code, Some(0), "{}{}", ran.out, ran.err);
}

/// The text of `path` in the scratch root, byte for byte.
fn bytes(root: &Root, path: &str) -> String {
    std::fs::read_to_string(root.at.join(path)).expect("the file reads")
}

/// The decisive case of #2383's first half: one run of `--fix` over a value
/// that agrees with its folder, a value that disagrees, and an agreeing value
/// in a CRLF file. Only the two agreeing lines go, each file is then the text
/// it would be with no such line, byte for byte and with every CRLF kept, and
/// the disagreeing file does not move. A strict run after it reports no
/// restatement, and a second `--fix` writes nothing.
///
/// Before the patch the first assertion fails: the finding carries no patch,
/// so `--fix` leaves both lines where they were.
#[test]
fn fix_removes_a_restated_bound_value_and_only_that() {
    let root = Root::new("fix-restated");
    root.write(A, &record("a", "context: billing\n"));
    root.write(B, &record("b", "context: shipping\n"));
    root.write(C, &record("c", "context: billing\n").replace('\n', "\r\n"));
    let fixed = root.run(&["check", "--fix", "--no-cache"]);
    assert_eq!(
        bytes(&root, A),
        record("a", ""),
        "the agreeing line goes and nothing else moves\n{}",
        fixed.err
    );
    assert_eq!(
        bytes(&root, C),
        record("c", "").replace('\n', "\r\n"),
        "the CRLF file loses the line and keeps every CRLF\n{}",
        fixed.err
    );
    assert_eq!(
        bytes(&root, B),
        record("b", "context: shipping\n"),
        "a value that disagrees has two remedies and no patch\n{}",
        fixed.err
    );
    assert_eq!(fixed.code, Some(0), "{}{}", fixed.out, fixed.err);

    let after = root.strict();
    assert!(after.of(PLACEMENT).is_empty(), "{}", after.out);
    assert_eq!(after.of_rule().len(), 1, "{}", after.out);

    let again = root.run(&["check", "--fix", "--no-cache"]);
    assert!(
        !again.err.contains("headwater: fixed"),
        "a second run writes nothing\n{}",
        again.err
    );
    assert_eq!(bytes(&root, A), record("a", ""));
    assert_eq!(bytes(&root, C), record("c", "").replace('\n', "\r\n"));
}

/// A quoted value reads as the folder's value, so it goes too. A comment after
/// the value is the author's, and it stays as a comment on a line of its own.
#[test]
fn fix_keeps_a_comment_after_a_restated_value_and_removes_a_quoted_one() {
    let root = Root::new("fix-restated-forms");
    root.write(A, &record("a", "context: \"billing\"\n"));
    root.write(C, &record("c", "context: billing  # pinned by the owner\n"));
    let fixed = root.run(&["check", "--fix", "--no-cache"]);
    assert_eq!(fixed.code, Some(0), "{}{}", fixed.out, fixed.err);
    assert_eq!(bytes(&root, A), record("a", ""), "{}", fixed.err);
    assert_eq!(
        bytes(&root, C),
        record("c", "# pinned by the owner\n"),
        "{}",
        fixed.err
    );
    let after = root.strict();
    assert!(after.of(PLACEMENT).is_empty(), "{}", after.out);
}

/// The same check through the cache: a first run fills it and a second run
/// with the cache serves the finding with its patch, so `--fix` from a warm
/// cache still removes the line.
#[test]
fn fix_from_a_warm_cache_removes_a_restated_value() {
    let root = Root::new("fix-restated-cached");
    root.write(A, &record("a", "context: billing\n"));
    let warm = root.run(&["check"]);
    assert_eq!(warm.code, Some(0), "{}{}", warm.out, warm.err);
    let fixed = root.run(&["check", "--fix"]);
    assert_eq!(fixed.code, Some(0), "{}{}", fixed.out, fixed.err);
    assert_eq!(bytes(&root, A), record("a", ""), "{}", fixed.err);
}

/// A document whose front matter is a comment header (#2334) gets the
/// finding and no patch: the writer refuses a file with no `---` block, and a
/// refusal would make `--fix` exit 1 on every run.
#[test]
fn a_restated_value_in_a_comment_header_has_no_patch() {
    const HASHED: &str = "docs/hashed/billing/a.feature";
    let root = Root::new("fix-restated-hashed");
    let header: String = record("h", "context: billing\n")
        .split("\n---\n\n")
        .next()
        .expect("the record has front matter")
        .trim_start_matches("---\n")
        .lines()
        .map(|line| format!("# {line}\n"))
        .collect();
    let text = format!("# ---\n{header}# ---\nFeature: a scenario\n");
    root.write(HASHED, &text);
    let ran = root.run(&["check", "--no-cache"]);
    let found: Vec<String> = ran
        .of(PLACEMENT)
        .into_iter()
        .filter(|found| found.starts_with(HASHED))
        .collect();
    assert_eq!(found.len(), 1, "the restatement is found\n{}", ran.out);
    let fixed = root.run(&["check", "--fix", "--no-cache"]);
    assert_eq!(fixed.code, Some(0), "{}{}", fixed.out, fixed.err);
    assert_eq!(bytes(&root, HASHED), text, "{}", fixed.err);
}

/// A folder whose name the facet's value set does not admit is
/// `facet.value.not_permitted`, at line 1, because the value is the folder's
/// and the front matter holds no line for it. Without this a misspelled folder
/// would write an inadmissible value into every export with no finding.
#[test]
fn a_folder_the_value_set_does_not_admit_is_not_permitted() {
    const Z: &str = "docs/zoned/nroth/z.md";
    let root = Root::new("zoned");
    root.write("docs/zoned/north/y.md", &record("y", ""));
    root.write(Z, &record("z", ""));
    let ran = root.strict();
    assert_eq!(ran.code, Some(1), "{}{}", ran.out, ran.err);
    let found = ran.of("facet.value.not_permitted");
    assert_eq!(found.len(), 1, "{}", ran.out);
    assert!(found[0].starts_with(&format!("{Z}:1:")), "{}", ran.out);
    assert!(found[0].contains("nroth"), "{}", found[0]);
}

/// Clause 1 of #2302, the `generate` reader: an export profile whose filter
/// excludes `context: billing` withholds a document that states no `context`
/// and sits under `billing/`, because the filter reads the folder's value.
/// The control is the document under `shipping/`, which the profile carries.
#[test]
fn generate_filters_on_the_folder_value() {
    const SHIPPED: &str = "docs/contexts/shipping/contracts/s.md";
    let root = Root::new("generate");
    let overlay =
        std::fs::read_to_string(root.at.join(".headwater/overlay.yml")).expect("the overlay reads");
    let anchor = "\nadd_to:\n\n  projections:\n";
    assert_eq!(
        overlay.matches(anchor).count(),
        1,
        "the overlay appends to its projections"
    );
    root.write(
        ".headwater/overlay.yml",
        &overlay.replacen(
            anchor,
            &format!(
                "{anchor}    - kind: graph_export\n      profile: partner\n      format: json\n      output: exports/partner.json\n      filter: {{exclude: {{context: [billing]}}}}\n      tombstone: counted\n\n"
            ),
            1,
        ),
    );
    let resolved = root.run(&["taxonomy", "resolve"]);
    assert_eq!(resolved.code, Some(0), "{resolved:?}");
    root.write(C, &record("c", ""));
    root.write(SHIPPED, &record("s", ""));
    let generated = root.run(&["generate"]);
    assert_eq!(generated.code, Some(0), "{generated:?}");
    let written = std::fs::read_to_string(root.at.join("exports/partner.json"))
        .expect("generate wrote the export");
    assert!(
        !written.contains(C),
        "the billing contract was carried\n{written}"
    );
    assert_eq!(
        exported_facet(&written, SHIPPED, "context").as_deref(),
        Some("shipping"),
        "{written}"
    );
}

/// A review record of the `designs` shelf below, with the front matter lines
/// given and no bound value stated, so the folder alone binds `context` and
/// `team`.
fn design(slug: &str, lines: &str) -> String {
    format!(
        "---\ndoc_type: review_record\nid: HW-REV-{slug}\n{lines}summary: One design.\nstatus_since: 2026-11-26\nlast_verified: 2026-11-26\n---\n\n# A design\n\nThis is a design.\n"
    )
}

/// The decisive case of #2378 (HW-DR-0180): a shelf index that states
/// `show: [bound_facets, identifier, state]` heads each value of the two
/// facets the shelf path binds, nested in pattern order, labels a row
/// `ID — name`, marks a draft, keeps the reading order inside a group, and
/// escapes a `]` in a title, through the binary. `generate --check` holds it,
/// and fails once a document moves to the other folder.
#[test]
fn a_bound_shelf_s_index_serves_as_the_register() {
    let root = Root::new("register");
    let overlay =
        std::fs::read_to_string(root.at.join(".headwater/overlay.yml")).expect("the overlay reads");
    let shelf = "\n  shelves.designs:\n    path: docs/design/{context}/{team}/**\n    homogeneous: false\n    discriminator: doc_type\n    kinds: [review_record]\n";
    let anchor = "\nadd_to:\n\n  projections:\n";
    assert_eq!(
        overlay.matches(anchor).count(),
        1,
        "the overlay appends to its projections"
    );
    let overlay = overlay.replacen("\nadd:\n", &format!("\nadd:{shelf}"), 1);
    root.write(
        ".headwater/overlay.yml",
        &overlay.replacen(
            anchor,
            &format!(
                "{anchor}    - kind: shelf_index\n      for: [designs]\n      output: \"{{shelf}}/README.md\"\n      show: [bound_facets, identifier, state]\n\n"
            ),
            1,
        ),
    );
    let resolved = root.run(&["taxonomy", "resolve"]);
    assert_eq!(resolved.code, Some(0), "{resolved:?}");

    root.write(
        "docs/design/shipping/ops/a-route.md",
        &design("ship", "title: Route planning\nstatus: draft\n"),
    );
    // In one group, the record that supersedes another is read first,
    // although its file name sorts after it.
    root.write(
        "docs/design/billing/core/a-old.md",
        &design("old", "title: Invoices, first cut\nstatus: superseded\n"),
    );
    root.write(
        "docs/design/billing/core/b-new.md",
        &design(
            "new",
            "title: Invoices\nstatus: current\nrelations:\n  supersedes: [HW-REV-old]\n",
        ),
    );
    root.write(
        "docs/design/billing/core/c-bare.md",
        &design("bare", "status: draft\n"),
    );
    root.write(
        "docs/design/billing/edge/a-edge.md",
        &design("edge", "title: Retries ] and backoff\nstatus: current\n"),
    );

    let generated = root.run(&["generate"]);
    assert_eq!(generated.code, Some(0), "{generated:?}");
    let written = std::fs::read_to_string(root.at.join("docs/design/README.md"))
        .expect("generate wrote the index");
    let body = written
        .split_once("\n\n")
        .map(|(_, body)| body)
        .expect("the index opens with its marker line");
    assert_eq!(
        body,
        "# designs\n\
         \n\
         The documents on this shelf, under a heading for each value of `context` and `team`, \
         nested in that order, in the reading order this corpus derives within each heading.\n\
         \n\
         ## billing\n\
         \n\
         ### core\n\
         \n\
         - [HW-REV-new — Invoices](billing/core/b-new.md) — One design.\n\
         - [HW-REV-old — Invoices, first cut](billing/core/a-old.md) (superseded) — One design.\n\
         - [HW-REV-bare](billing/core/c-bare.md) (draft) — One design.\n\
         \n\
         ### edge\n\
         \n\
         - [HW-REV-edge — Retries \\] and backoff](billing/edge/a-edge.md) — One design.\n\
         \n\
         ## shipping\n\
         \n\
         ### ops\n\
         \n\
         - [HW-REV-ship — Route planning](shipping/ops/a-route.md) (draft) — One design.\n",
        "{written}"
    );

    let held = root.run(&["generate", "--check"]);
    assert_eq!(
        held.code,
        Some(0),
        "generate --check holds the index: {held:?}"
    );

    // A document that moves to the other folder moves its row to the other
    // heading, and the stored index no longer holds.
    let moved = std::fs::read_to_string(root.at.join("docs/design/billing/edge/a-edge.md"))
        .expect("the record reads");
    std::fs::remove_file(root.at.join("docs/design/billing/edge/a-edge.md"))
        .expect("the record is removed");
    root.write("docs/design/shipping/edge/a-edge.md", &moved);
    let stale = root.run(&["generate", "--check"]);
    assert_eq!(
        stale.code,
        Some(1),
        "generate --check reads the move: {stale:?}"
    );
}

/// The index that one `shelf_index` entry writes over the documents given,
/// for the case table below. `entry` is the lines of the entry after `kind`,
/// each indented six spaces, and `extra` adds shelves to the overlay. Returns
/// the body after the marker line, and the root, for a case that reads more.
fn shown(label: &str, entry: &str, extra: &str, documents: &[(&str, String)]) -> (String, Root) {
    let root = Root::new(label);
    let overlay =
        std::fs::read_to_string(root.at.join(".headwater/overlay.yml")).expect("the overlay reads");
    let shelf = format!(
        "\n  shelves.designs:\n    path: docs/design/{{context}}/{{team}}/**\n    homogeneous: false\n    discriminator: doc_type\n    kinds: [review_record]\n{extra}"
    );
    let anchor = "\nadd_to:\n\n  projections:\n";
    let overlay = overlay.replacen("\nadd:\n", &format!("\nadd:{shelf}"), 1);
    root.write(
        ".headwater/overlay.yml",
        &overlay.replacen(
            anchor,
            &format!("{anchor}    - kind: shelf_index\n{entry}\n"),
            1,
        ),
    );
    let resolved = root.run(&["taxonomy", "resolve"]);
    assert_eq!(resolved.code, Some(0), "{label}: {resolved:?}");
    for (path, text) in documents {
        root.write(path, text);
    }
    let generated = root.run(&["generate"]);
    assert_eq!(generated.code, Some(0), "{label}: {generated:?}");
    let output = entry
        .lines()
        .find_map(|line| line.trim().strip_prefix("output: "))
        .expect("the entry names its output")
        .trim_matches('"')
        .replace("{shelf}", "");
    let at = entry
        .lines()
        .find_map(|line| line.trim().strip_prefix("for: ["))
        .map(|shelf| shelf.trim_end_matches(']'))
        .expect("the entry names one shelf");
    let directory = match at {
        "designs" => "docs/design",
        "open" => "docs/open",
        "special" => "docs/contexts/billing/contracts/special",
        other => panic!("{label}: no directory for the shelf {other}"),
    };
    let written = std::fs::read_to_string(root.at.join(format!("{directory}{output}")))
        .unwrap_or_else(|e| panic!("{label}: generate wrote no index: {e}"));
    let body = written
        .split_once("\n\n")
        .map(|(_, body)| body.to_string())
        .expect("the index opens with its marker line");
    (body, root)
}

/// The documents of the decisive case, reused by the case table.
fn register() -> Vec<(&'static str, String)> {
    vec![
        (
            "docs/design/shipping/ops/a-route.md",
            design("ship", "title: Route planning\nstatus: draft\n"),
        ),
        (
            "docs/design/billing/core/a-old.md",
            design("old", "title: Invoices, first cut\nstatus: superseded\n"),
        ),
        (
            "docs/design/billing/edge/a-edge.md",
            design("edge", "title: Retries ] and backoff\nstatus: current\n"),
        ),
    ]
}

const DESIGNS: &str = "      for: [designs]\n      output: \"{shelf}/README.md\"";
const FLAT: &str = "The documents on this shelf, in the reading order this corpus derives.\n\n";
const GROUPED: &str = "The documents on this shelf, under a heading for each value of `context` and `team`, nested in that order, in the reading order this corpus derives within each heading.\n";

/// The case table of #2378 (HW-DR-0180): each value of `show` alone, an entry
/// with none, a filter that empties a group, an overridable shelf, a shelf
/// whose path binds nothing, a document with no identifier, the order across
/// groups, and a `committed: false` entry.
#[test]
fn a_shelf_index_shows_what_its_show_member_names() {
    let head = "# designs\n\n";

    // No `show`: the flat list of names, the draft unmarked, and the link
    // text escaped as in every other form (#2551), so a title that holds a
    // lone `]` or a lone `[` stays one link.
    let mut unbalanced = register();
    unbalanced.push((
        "docs/design/billing/edge/b-open.md",
        design("open", "title: Queue [ depth\nstatus: current\n"),
    ));
    // A bracket inside a closed code span ends no link text, so the span is
    // copied, and a backslash before a bracket takes its own backslash.
    unbalanced.push((
        "docs/design/billing/edge/c-span.md",
        design("span", "title: Use `a]b` here\nstatus: current\n"),
    ));
    unbalanced.push((
        "docs/design/billing/edge/d-slash.md",
        design("slash", "title: Path \\[x\nstatus: current\n"),
    ));
    let (body, _) = shown("none", DESIGNS, "", &unbalanced);
    assert_eq!(
        body,
        format!(
            "{head}{FLAT}- [Invoices, first cut](billing/core/a-old.md) (superseded) — One design.\n- [Retries \\] and backoff](billing/edge/a-edge.md) — One design.\n- [Queue \\[ depth](billing/edge/b-open.md) — One design.\n- [Use `a]b` here](billing/edge/c-span.md) — One design.\n- [Path \\\\\\[x](billing/edge/d-slash.md) — One design.\n- [Route planning](shipping/ops/a-route.md) — One design.\n"
        ),
        "none"
    );

    // `bound_facets` alone: headings, names, the terminal mark alone, and the
    // link text escaped.
    let (body, _) = shown(
        "bound-facets",
        &format!("{DESIGNS}\n      show: [bound_facets]"),
        "",
        &register(),
    );
    assert_eq!(
        body,
        format!(
            "{head}{GROUPED}\n## billing\n\n### core\n\n- [Invoices, first cut](billing/core/a-old.md) (superseded) — One design.\n\n### edge\n\n- [Retries \\] and backoff](billing/edge/a-edge.md) — One design.\n\n## shipping\n\n### ops\n\n- [Route planning](shipping/ops/a-route.md) — One design.\n"
        ),
        "bound-facets"
    );

    // `identifier` alone: the flat list, `ID — name`, no draft mark.
    let (body, _) = shown(
        "identifier",
        &format!("{DESIGNS}\n      show: [identifier]"),
        "",
        &register(),
    );
    assert_eq!(
        body,
        format!(
            "{head}{FLAT}- [HW-REV-old — Invoices, first cut](billing/core/a-old.md) (superseded) — One design.\n- [HW-REV-edge — Retries \\] and backoff](billing/edge/a-edge.md) — One design.\n- [HW-REV-ship — Route planning](shipping/ops/a-route.md) — One design.\n"
        ),
        "identifier"
    );

    // `state` alone: the flat list of names, and the draft marked.
    let (body, _) = shown(
        "state",
        &format!("{DESIGNS}\n      show: [state]"),
        "",
        &register(),
    );
    assert_eq!(
        body,
        format!(
            "{head}{FLAT}- [Invoices, first cut](billing/core/a-old.md) (superseded) — One design.\n- [Retries \\] and backoff](billing/edge/a-edge.md) — One design.\n- [Route planning](shipping/ops/a-route.md) (draft) — One design.\n"
        ),
        "state"
    );

    // A filter runs before the grouping, so a value whose documents it
    // withholds gets no heading.
    let (body, _) = shown(
        "filtered",
        &format!(
            "{DESIGNS}\n      filter: {{exclude: {{status: [draft]}}}}\n      show: [bound_facets]"
        ),
        "",
        &register(),
    );
    assert!(!body.contains("shipping"), "filtered: {body}");
    assert!(
        body.contains("## billing\n\n### core\n"),
        "filtered: {body}"
    );

    // One team under two contexts: the group after `billing/edge` is
    // `shipping/edge`, which shares `edge` but not the context, so both
    // headings open again. A heading level opens where the path of values
    // first differs, never where a later value happens to match.
    let mut documents = register();
    documents.push((
        "docs/design/shipping/edge/a-gate.md",
        design("gate", "title: Gates\nstatus: current\n"),
    ));
    let (body, _) = shown(
        "shared-team",
        &format!("{DESIGNS}\n      show: [bound_facets]"),
        "",
        &documents,
    );
    assert_eq!(
        body,
        format!(
            "{head}{GROUPED}\n## billing\n\n### core\n\n- [Invoices, first cut](billing/core/a-old.md) (superseded) — One design.\n\n### edge\n\n- [Retries \\] and backoff](billing/edge/a-edge.md) — One design.\n\n## shipping\n\n### edge\n\n- [Gates](shipping/edge/a-gate.md) — One design.\n\n### ops\n\n- [Route planning](shipping/ops/a-route.md) — One design.\n"
        ),
        "shared-team"
    );

    // A heading value is a folder name, so `_` there is text. A `*` is held
    // by the unit test of `heading_text`, because Windows refuses it in a
    // folder name.
    let mut documents = register();
    documents.push((
        "docs/design/cross_cut/a_b/a-x.md",
        design("x", "title: Cross\nstatus: current\n"),
    ));
    let (body, _) = shown(
        "heading-escaped",
        &format!("{DESIGNS}\n      show: [bound_facets]"),
        "",
        &documents,
    );
    assert!(
        body.contains("\n## cross\\_cut\n\n### a\\_b\n\n- [Cross](cross_cut/a_b/a-x.md)"),
        "heading-escaped: {body}"
    );

    // A document with no identifier is labeled by its name alone.
    let mut documents = register();
    documents.push((
        "docs/design/shipping/ops/b-anon.md",
        "---\ndoc_type: review_record\ntitle: Anonymous\nsummary: One design.\nstatus: current\nstatus_since: 2026-11-26\nlast_verified: 2026-11-26\n---\n\n# A design\n\nThis is a design.\n".to_string(),
    ));
    let (body, _) = shown(
        "no-identifier",
        &format!("{DESIGNS}\n      show: [identifier]"),
        "",
        &documents,
    );
    assert!(
        body.contains("- [Anonymous](shipping/ops/b-anon.md) — One design.\n"),
        "no-identifier: {body}"
    );

    // Across groups the order is by value, whatever the reading order says:
    // a shipping record that supersedes a billing one is read first on a
    // flat list, and its group still comes second.
    let mut documents = register();
    documents.push((
        "docs/design/shipping/ops/b-next.md",
        design(
            "next",
            "title: Invoices, shipped\nstatus: current\nrelations:\n  supersedes: [HW-REV-old]\n",
        ),
    ));
    let (flat, _) = shown("order-flat", DESIGNS, "", &documents);
    assert!(
        flat.find("b-next.md").expect("listed") < flat.find("a-old.md").expect("listed"),
        "order-flat: the superseding record is read first on a flat list: {flat}"
    );
    let (body, _) = shown(
        "order-grouped",
        &format!("{DESIGNS}\n      show: [bound_facets]"),
        "",
        &documents,
    );
    assert!(
        body.find("## billing").expect("headed") < body.find("## shipping").expect("headed"),
        "order-grouped: {body}"
    );

    // An overridable shelf: a stated value that differs from the folder
    // decides the heading, and a document that states none takes the folder.
    let open = "      for: [open]\n      output: \"{shelf}/README.md\"\n      show: [bound_facets]";
    let (body, _) = shown(
        "overridable",
        open,
        "",
        &[
            (
                "docs/open/billing/a.md",
                record("oa", "context: shipping\n"),
            ),
            ("docs/open/billing/b.md", record("ob", "")),
        ],
    );
    assert_eq!(
        body,
        "# open\n\nThe documents on this shelf, under a heading for each value of `context`, in the reading order this corpus derives within each heading.\n\n## billing\n\n- [A contract ob](billing/b.md) — One contract of the billing context.\n\n## shipping\n\n- [A contract oa](billing/a.md) — One contract of the billing context.\n",
        "overridable"
    );

    // A shelf whose path binds nothing writes its flat list, with no error.
    let special =
        "      for: [special]\n      output: \"{shelf}/README.md\"\n      show: [bound_facets]";
    let (body, _) = shown(
        "unbound",
        special,
        "",
        &[(
            "docs/contexts/billing/contracts/special/s.md",
            record("s", ""),
        )],
    );
    assert_eq!(
        body,
        format!(
            "# special\n\n{FLAT}- [A contract s](s.md) — One contract of the billing context.\n"
        ),
        "unbound"
    );

    // `committed: false`: the pointer page in the tree ignores `show`, and
    // the full list that `export --into` writes honors it.
    let pointer = |label: &str, show: &str| {
        let (body, root) = shown(
            label,
            &format!("{DESIGNS}\n      committed: false{show}"),
            "",
            &register(),
        );
        (body, root)
    };
    let (plain, _) = pointer("pointer-plain", "");
    let (asked, root) = pointer(
        "pointer-show",
        "\n      show: [bound_facets, identifier, state]",
    );
    assert_eq!(asked, plain, "the pointer page ignores `show`");
    assert!(
        !asked.contains("billing"),
        "a pointer page names no document: {asked}"
    );
    let into = root.at.join("exported");
    let exported = root.run(&["export", "--into", into.to_str().expect("a UTF-8 path")]);
    assert_eq!(exported.code, Some(0), "{exported:?}");
    let full = std::fs::read_to_string(into.join("docs/design/README.md"))
        .expect("export wrote the full list");
    assert!(
        full.contains("## billing\n\n### core\n\n- [HW-REV-old — Invoices, first cut]")
            && full.contains("(shipping/ops/a-route.md) (draft)"),
        "the full list honors `show`: {full}"
    );
}

/// The kind instantiates on every shelf, and a shelf that binds nothing asks
/// for no value: the same record with no `context` on `reviews` raises
/// nothing from this rule.
#[test]
fn a_record_on_a_shelf_that_binds_nothing_raises_nothing() {
    let root = Root::new("unbound");
    root.write("docs/reviews/r.md", &record("r", ""));
    let ran = root.strict();
    assert!(ran.of_rule().is_empty(), "{}", ran.out);
    assert_eq!(ran.code, Some(0), "{}{}", ran.out, ran.err);
}

/// A more specific shelf that binds nothing wins a path under a bound one, so
/// the folder of that document states no value and the rule asks for none.
#[test]
fn a_more_specific_shelf_that_binds_nothing_wins_and_raises_nothing() {
    let root = Root::new("specific");
    root.write(
        "docs/contexts/billing/contracts/special/s.md",
        &record("s", ""),
    );
    let ran = root.strict();
    assert!(ran.of_rule().is_empty(), "{}", ran.out);
    assert_eq!(ran.code, Some(0), "{}{}", ran.out, ran.err);
}

/// The same required facet with a value that disagrees is this rule's.
#[test]
fn a_required_value_that_disagrees_is_this_rule() {
    let root = Root::new("required-disagrees");
    root.write(
        TITLED,
        &record("t", "title: other\n").replace("title: A contract t\n", ""),
    );
    let ran = root.strict();
    assert_eq!(ran.code, Some(1), "{}{}", ran.out, ran.err);
    let found = ran.of_rule();
    assert_eq!(found.len(), 1, "{}", ran.out);
    assert!(found[0].starts_with(&format!("{TITLED}:2:")), "{}", ran.out);
}

/// One document on a shelf that binds two facets: `team` disagrees with its
/// folder and `title`, which the kind requires, is absent. The folder `x`
/// supplies the absent `title` (HW-DR-0139), so no rule reports it, and the
/// disagreement of `team` is still this rule's.
#[test]
fn a_disagreement_beside_an_absent_required_value_is_still_this_rule() {
    const D: &str = "docs/two/core/x/d.md";
    let root = Root::new("two");
    root.write(
        D,
        &record("d", "team: ops\n").replace("title: A contract d\n", ""),
    );
    let ran = root.strict();
    assert_eq!(ran.code, Some(1), "{}{}", ran.out, ran.err);
    let found = ran.of_rule();
    assert_eq!(found.len(), 1, "one finding of {RULE}\n{}", ran.out);
    assert!(found[0].starts_with(&format!("{D}:2:")), "{}", ran.out);
    for named in ["`team`", "`core`", "`ops`"] {
        assert!(found[0].contains(named), "it names {named}\n{}", found[0]);
    }
    let required: Vec<String> = ran
        .of("facet.required.missing")
        .into_iter()
        .filter(|found| found.starts_with(D))
        .collect();
    assert!(required.is_empty(), "{}", ran.out);
}

/// A value that is no folder name, a null or a sequence, is the same finding,
/// and its remedy is the value the folder gives: there is no folder for a
/// null or a list to move the document under.
#[test]
fn a_value_that_names_no_folder_has_one_remedy() {
    let root = Root::new("no-folder");
    root.write(A, &record("a", "context: ~\n"));
    root.write(B, &record("b", "context: [billing, shipping]\n"));
    let ran = root.strict();
    assert_eq!(ran.code, Some(1), "{}{}", ran.out, ran.err);
    let found = ran.of_rule();
    assert_eq!(found.len(), 2, "{}", ran.out);
    for one in &found {
        assert!(
            one.contains("remove `context`") && one.contains("supplies `billing`"),
            "{one}"
        );
        assert!(!one.contains("move the document"), "{one}");
        assert!(!one.contains("`~`"), "{one}");
        assert!(!one.contains("`a sequence`"), "{one}");
    }
    let null = found
        .iter()
        .find(|one| one.starts_with(A))
        .expect("a.md has a finding");
    assert!(null.contains("a null `context`"), "{null}");
    let list = found
        .iter()
        .find(|one| one.starts_with(B))
        .expect("b.md has a finding");
    assert!(list.contains("`context` as a sequence"), "{list}");
}

const D: &str = "docs/contexts/shipping/contracts/d.md";

/// Two contexts, each with one document that its folder contradicts: one
/// `shelf.bound_facet.disagrees` error under `billing/` and one under
/// `shipping/`, before a case changes either.
fn two_contexts(label: &str) -> Root {
    let root = Root::new(label);
    root.write(B, &record("b", "context: shipping\n"));
    root.write(D, &record("d", "context: billing\n"));
    root
}

/// The decisive case of clause 4 of #2101: `check --path` reports one context
/// alone. The finding under `billing/` is printed and fails the run, the one
/// under `shipping/` is held back, and the report names the pattern and the
/// count it held back.
#[test]
fn a_path_filter_reports_one_context_alone() {
    let root = two_contexts("path-one");
    let ran = root.run(&[
        "check",
        "--strict",
        "--no-cache",
        "--path",
        "docs/contexts/billing/**",
    ]);
    assert_eq!(ran.code, Some(1), "{}{}", ran.out, ran.err);
    let found = ran.of_rule();
    assert_eq!(found.len(), 1, "one finding of {RULE}\n{}", ran.out);
    assert!(found[0].starts_with(&format!("{B}:")), "{}", ran.out);
    assert!(
        !ran.out.contains(&format!("{D}:")),
        "nothing is reported on d.md\n{}",
        ran.out
    );
    assert!(
        ran.out.contains("filter: --path docs/contexts/billing/**"),
        "the report names the pattern\n{}",
        ran.out
    );
    // The count held back is every finding of the unfiltered run that the
    // report leaves out: the error on d.md and the advisory findings this
    // repository's own doctrine pages carry.
    let whole = root.run(&["check", "--no-cache"]);
    assert!(
        whole.out.contains(&format!("{D}:")),
        "d.md has a finding to hold back\n{}",
        whole.out
    );
    assert_eq!(
        held_back(&ran),
        total(&whole) - total(&ran),
        "the report says what it held back\n{}",
        ran.out
    );
}

/// The count on the `held back:` line of a filtered text report.
fn held_back(ran: &Ran) -> usize {
    ran.out
        .lines()
        .find_map(|line| line.trim().strip_prefix("held back: "))
        .and_then(|rest| rest.split(' ').next())
        .and_then(|count| count.parse().ok())
        .unwrap_or_else(|| panic!("no held-back line\n{}", ran.out))
}

/// The run's total, the first line of the shape `<n> findings`.
fn total(ran: &Ran) -> usize {
    ran.out
        .lines()
        .find_map(|line| {
            let line = line.trim();
            line.strip_suffix(" findings")
                .or_else(|| line.strip_suffix(" finding"))
                .and_then(|count| count.parse().ok())
        })
        .unwrap_or_else(|| panic!("no total\n{}", ran.out))
}

/// The half that proves the strict exit is narrowed and not only the print:
/// the one error left is outside the filter, so the strict run passes, and
/// the report counts it among what it held back. The control is the same
/// corpus with no filter, which fails.
#[test]
fn a_path_filter_narrows_the_strict_exit() {
    let root = two_contexts("path-exit");
    root.write(D, &record("d", "context: shipping\n"));
    let whole = root.strict();
    assert_eq!(whole.code, Some(1), "{}{}", whole.out, whole.err);
    let ran = root.run(&[
        "check",
        "--strict",
        "--no-cache",
        "--path",
        "docs/contexts/shipping/**",
    ]);
    assert_eq!(ran.code, Some(0), "{}{}", ran.out, ran.err);
    assert!(ran.of_rule().is_empty(), "{}", ran.out);
    assert_eq!(whole.of_rule().len(), 1, "{}", whole.out);
    assert_eq!(held_back(&ran), total(&whole) - total(&ran), "{}", ran.out);
    assert!(held_back(&ran) >= 1, "{}", ran.out);
}

/// The JSON report carries the filter, and its `findings` holds only what the
/// filter admits. A run with no `--path` writes no `filter` member.
#[test]
fn a_path_filter_is_in_the_json_report() {
    let root = two_contexts("path-json");
    let ran = root.run(&[
        "check",
        "--no-cache",
        "--format",
        "json",
        "--path",
        "docs/contexts/billing/**",
    ]);
    assert_eq!(ran.code, Some(0), "{}{}", ran.out, ran.err);
    let parsed = headwater_yaml::load(&ran.out).expect("the report parses");
    let filter = member(&parsed.value, "filter").expect("the report has a filter");
    assert_eq!(
        texts(member(filter, "patterns")),
        ["docs/contexts/billing/**"],
        "{}",
        ran.out
    );
    assert!(texts(member(filter, "unmatched")).is_empty(), "{}", ran.out);
    let paths: Vec<String> = member(&parsed.value, "findings")
        .and_then(headwater_yaml::Value::as_seq)
        .expect("findings is a list")
        .iter()
        .map(|finding| text(member(&finding.value, "path")))
        .collect();
    assert!(paths.iter().any(|path| path == B), "{}", ran.out);
    assert!(
        paths
            .iter()
            .all(|path| path.starts_with("docs/contexts/billing/")),
        "{paths:?}"
    );
    let whole = root.run(&["check", "--no-cache", "--format", "json"]);
    let whole = headwater_yaml::load(&whole.out).expect("the report parses");
    assert!(
        member(&whole.value, "filter").is_none(),
        "no filter member without --path"
    );
    let every = member(&whole.value, "findings")
        .and_then(headwater_yaml::Value::as_seq)
        .expect("findings is a list")
        .len();
    assert_eq!(
        text(member(filter, "held_back")),
        (every - paths.len()).to_string(),
        "{}",
        ran.out
    );
}

fn member<'a>(value: &'a headwater_yaml::Value, key: &str) -> Option<&'a headwater_yaml::Value> {
    value
        .as_map()
        .and_then(|map| map.get(key))
        .map(|spanned| &spanned.value)
}

fn text(value: Option<&headwater_yaml::Value>) -> String {
    value
        .and_then(headwater_yaml::Value::as_scalar)
        .map(headwater_yaml::core_schema::as_str)
        .expect("a scalar")
        .to_string()
}

fn texts(value: Option<&headwater_yaml::Value>) -> Vec<String> {
    value
        .and_then(headwater_yaml::Value::as_seq)
        .expect("a list")
        .iter()
        .map(|one| text(Some(&one.value)))
        .collect()
}

/// A pattern that matches no file and no finding fails a strict run and is
/// named, so a mistyped `--path` in a CI step cannot hold back every finding
/// and pass. The control is a filter that matches, over the same clean
/// corpus, which passes.
#[test]
fn a_path_filter_that_matches_nothing_fails_a_strict_run() {
    let root = Root::new("path-unmatched");
    root.write(A, &record("a", "context: billing\n"));
    let matched = root.run(&[
        "check",
        "--strict",
        "--no-cache",
        "--path",
        "docs/contexts/billing/**",
    ]);
    assert_eq!(matched.code, Some(0), "{}{}", matched.out, matched.err);
    let ran = root.run(&[
        "check",
        "--strict",
        "--no-cache",
        "--path",
        "docs/contexts/billing/**",
        "--path",
        "docs/contexts/nowhere/**",
    ]);
    assert_eq!(ran.code, Some(1), "{}{}", ran.out, ran.err);
    assert!(
        ran.out
            .contains("unmatched: docs/contexts/nowhere/** matches no file and no finding"),
        "{}",
        ran.out
    );
    assert!(
        !ran.out.contains("unmatched: docs/contexts/billing/**"),
        "a pattern that matches is not named unmatched\n{}",
        ran.out
    );
    let loose = root.run(&["check", "--no-cache", "--path", "docs/contexts/nowhere/**"]);
    assert_eq!(
        loose.code,
        Some(0),
        "an advisory run does not fail\n{}",
        loose.err
    );
}

/// `--fix --path` writes the patch of a finding the filter admits and leaves
/// the patch of a finding it holds back unwritten. The patch is the house
/// regime's spelling fix, in two doctrine pages the scratch repository copies:
/// the regime reaches a review record on no shelf here, and it reaches these.
#[test]
fn a_path_filter_narrows_what_fix_writes() {
    const INSIDE: &str = "docs/taxonomies/diataxis/doctrine.md";
    const OUTSIDE: &str = "docs/taxonomies/design-spec/doctrine.md";
    const BRITISH: &str = "The organisation is the reader.";
    const AMERICAN: &str = "The organization is the reader.";
    let root = Root::new("path-fix");
    let read = |path: &str| std::fs::read_to_string(root.at.join(path)).expect("it reads");
    for path in [INSIDE, OUTSIDE] {
        let text = read(path);
        assert!(!text.contains(BRITISH) && !text.contains(AMERICAN));
        root.write(path, &format!("{}\n\n{BRITISH}\n", text.trim_end()));
    }
    let fixed = root.run(&[
        "check",
        "--fix",
        "--no-cache",
        "--path",
        "docs/taxonomies/diataxis/**",
    ]);
    assert_eq!(fixed.code, Some(0), "{}{}", fixed.out, fixed.err);
    assert!(
        read(INSIDE).contains(AMERICAN),
        "the admitted finding's patch was not written\n{}",
        fixed.err
    );
    assert!(
        read(OUTSIDE).contains(BRITISH),
        "the held-back finding's patch was written\n{}",
        fixed.err
    );
    // The control: with no filter the same run writes the other, so the page
    // outside the filter had a patch to hold back.
    let all = root.run(&["check", "--fix", "--no-cache"]);
    assert_eq!(all.code, Some(0), "{}{}", all.out, all.err);
    assert!(read(OUTSIDE).contains(AMERICAN), "{}", all.err);
}

/// A control that spares `existing` runs each rule over the prior version of
/// a changed document (#2103). The prior version sits in the same folder, so
/// the folder supplies its value there too, and a finding that rests on that
/// value stood before the change. Here the folder `nroth` is outside the
/// value set of `zone` in both versions, and the change edits only the body,
/// so CT-FACET-2 spares the finding rather than blocks it.
#[test]
fn a_folder_value_that_stood_before_the_change_is_spared() {
    const Z: &str = "docs/zoned/nroth/z.md";
    let root = Root::new("zoned-spared");
    let file = root.at.join(".headwater/overlay.yml");
    let source = std::fs::read_to_string(&file).expect("the overlay reads");
    let source = source.replacen(
        "\nadd:\n",
        "\nadd:\n  controls.CT-FACET-2.spares: [existing]\n",
        1,
    );
    let source = format!(
        "{}\n  controls.CT-FACET-2.posture: blocking\n",
        source.trim_end()
    );
    std::fs::write(&file, source).expect("the overlay writes");
    let resolved = root.run(&["taxonomy", "resolve"]);
    assert_eq!(resolved.code, Some(0), "{}{}", resolved.out, resolved.err);

    let before = record("z", "");
    let prior = root.at.join("prior.md");
    std::fs::write(&prior, &before).expect("the prior version writes");
    root.write(
        Z,
        &before.replace("This is a contract.", "This is an edited contract."),
    );
    let manifest = root.at.join("manifest");
    std::fs::write(
        &manifest,
        format!(
            "headwater change 1\nprior\t{Z}\t{}\n",
            prior.to_string_lossy()
        ),
    )
    .expect("the manifest writes");
    let manifest = manifest.to_string_lossy().into_owned();

    let ran = root.run(&[
        "check",
        "--format",
        "json",
        "--no-cache",
        "--path",
        Z,
        "--change",
        &manifest,
    ]);
    let compact: String = ran.out.chars().filter(|c| !c.is_whitespace()).collect();
    assert_eq!(
        compact
            .matches("\"rule\":\"facet.value.not_permitted\",\"severity\"")
            .count(),
        1,
        "{}{}",
        ran.out,
        ran.err
    );
    assert_eq!(
        compact.matches("\"spared_by\":\"CT-FACET-2\"").count(),
        1,
        "{}",
        ran.out
    );
    assert_eq!(
        compact.matches("\"blocked_by\":\"CT-FACET-2\"").count(),
        0,
        "{}",
        ran.out
    );
}

/// The audit counts a value the folder supplies as a value the document
/// carries, so a bound facet that no document states still reads as a facet
/// that separates its documents.
#[test]
fn the_audit_counts_the_folder_value() {
    let root = Root::new("audit");
    root.write("docs/zoned/north/y.md", &record("y", ""));
    root.write("docs/zoned/south/x.md", &record("x", ""));
    let ran = root.run(&["taxonomy", "audit"]);
    assert_eq!(ran.code, Some(0), "{}{}", ran.out, ran.err);
    let lines: Vec<&str> = ran.out.lines().collect();
    let at = lines
        .iter()
        .position(|line| line.trim_start().starts_with("zone "))
        .unwrap_or_else(|| panic!("the audit lists `zone`\n{}", ran.out));
    assert!(
        lines[at].contains("2 of "),
        "{}\n{}",
        lines[at],
        lines[at + 1]
    );
    assert!(
        lines[at + 1].contains("2 distinct values in use"),
        "{}\n{}",
        lines[at],
        lines[at + 1]
    );
}

/// The decision shelf of the scratch, moved under a folder per `zone` with
/// the literal prefix an organization's shared taxonomy writes (#2358). `zone`
/// is the closed facet [`OVERLAY`] declares, and no kind requires it.
const ZONED_DECISIONS: &str = "  shelves.decisions.path: \"docs/design/{zone}/acme-*.md\"
  shelves.decisions.layout: \"acme-{seq:04d}-{slug}.md\"
";

/// `new` on a shelf whose path binds a facet to a folder, as `root` states
/// it, with `extra` after the title and the summary.
fn new_decision(root: &Root, extra: &[&str]) -> Ran {
    new_decision_titled(root, "A first one", extra)
}

/// [`new_decision`], under a title the case chooses.
fn new_decision_titled(root: &Root, title: &str, extra: &[&str]) -> Ran {
    let mut arguments = vec![
        "new",
        "decision",
        "--title",
        title,
        "--summary",
        "A decision the zone folder places.",
        "--now",
        "2026-12-08",
    ];
    arguments.extend_from_slice(extra);
    root.run(&arguments)
}

/// Every file under `dir` of the scratch, relative to it, sorted.
fn files_under(root: &Root, dir: &str) -> Vec<String> {
    fn walk(at: &Path, base: &Path, out: &mut Vec<String>) {
        let Ok(entries) = std::fs::read_dir(at) else {
            return;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                walk(&path, base, out);
            } else {
                out.push(
                    path.strip_prefix(base)
                        .expect("under the base")
                        .to_string_lossy()
                        .replace('\\', "/"),
                );
            }
        }
    }
    let mut out = Vec::new();
    walk(&root.at.join(dir), &root.at, &mut out);
    out.sort();
    out
}

/// What `new` writes into the folder `--facet zone=north` names, and what a
/// strict run makes of it.
fn writes_into_the_named_folder(root: &Root) {
    const WRITTEN: &str = "docs/design/north/acme-0001-a-first-one.md";
    let ran = new_decision(root, &["--facet", "zone=north"]);
    assert_eq!(ran.code, Some(0), "{}{}", ran.out, ran.err);
    assert_eq!(files_under(root, "docs/design"), vec![WRITTEN.to_string()]);
    let text = std::fs::read_to_string(root.at.join(WRITTEN)).expect("the document reads");
    // The folder supplies the value (HW-DR-0139), so the document does not
    // restate it: neither the value nor a prompt for it.
    assert!(
        !text
            .lines()
            .any(|line| line.trim_start().starts_with("zone:")),
        "the document restates the bound facet:\n{text}"
    );

    let strict = root.strict();
    assert_eq!(strict.code, Some(0), "{}{}", strict.out, strict.err);
    for rule in ["shelf.placement_is_primary", RULE] {
        let on_it: Vec<String> = strict
            .of(rule)
            .into_iter()
            .filter(|finding| finding.contains(WRITTEN))
            .collect();
        assert!(on_it.is_empty(), "{rule} on the new document: {on_it:?}");
    }
}

/// `new` writes into the folder that `--facet` names on a shelf whose path
/// binds a facet that no kind requires, and the document does not state the
/// facet (#2358). Before the change the verb refused every such shelf with
/// `ShelfPathNotLiteral`, so an organization's shelf under a folder per
/// domain could be written by hand only.
#[test]
fn new_writes_into_the_folder_a_bound_facet_names_and_does_not_restate_it() {
    let root = Root::overriding("new-zoned", ZONED_DECISIONS);
    writes_into_the_named_folder(&root);
}

/// The same write where the shelf names its file prefix by the corpus
/// namespace (#2339), which is the shape one shared overlay gives every
/// repository that adopts it: `{namespace_lower}` under `namespace: ACME` is
/// `acme`, so the file lands at the same path as the literal case.
#[test]
fn new_writes_into_a_bound_folder_on_a_shelf_named_by_the_corpus_namespace() {
    let root = Root::headed(
        "new-zoned-namespace",
        "namespace: ACME\n",
        "  shelves.decisions.path: \"docs/design/{zone}/{namespace_lower}-*.md\"
  shelves.decisions.layout: \"{namespace_lower}-{seq:04d}-{slug}.md\"
",
    );
    writes_into_the_named_folder(&root);
}

/// The same write where the kind requires the bound facet, which is the
/// shape of a hub that requires `domain` of every decision. A required facet
/// is still not written into the front matter when the folder supplies it.
#[test]
fn new_writes_a_required_bound_facet_into_its_folder_and_not_into_front_matter() {
    let root = Root::overriding(
        "new-zoned-required",
        &format!("{ZONED_DECISIONS}  kinds.decision.facets: {{require: [zone]}}\n"),
    );
    writes_into_the_named_folder(&root);
}

/// A layout that names the bound facet reads the folder value, because the
/// front matter no longer carries the facet for it to read.
#[test]
fn a_layout_that_names_a_bound_facet_reads_the_folder_value() {
    let root = Root::overriding(
        "new-zoned-layout",
        "  shelves.decisions.path: \"docs/design/{zone}/acme-*.md\"
  shelves.decisions.layout: \"acme-{zone}-{seq:04d}-{slug}.md\"
",
    );
    let ran = new_decision(&root, &["--facet", "zone=south"]);
    assert_eq!(ran.code, Some(0), "{}{}", ran.out, ran.err);
    assert_eq!(
        files_under(&root, "docs/design"),
        vec!["docs/design/south/acme-south-0001-a-first-one.md".to_string()]
    );
}

/// With no value for the bound facet, `new` writes nothing, claims no
/// identifier, and names the flag that would place it. A value outside the
/// facet's closed set is refused before anything is written too.
#[test]
fn new_refuses_a_bound_folder_it_has_no_value_for_and_writes_nothing() {
    let root = Root::overriding("new-zoned-refused", ZONED_DECISIONS);
    let claims_before = files_under(&root, ".headwater/ids");

    let ran = new_decision(&root, &[]);
    assert_ne!(ran.code, Some(0), "{}{}", ran.out, ran.err);
    assert!(
        ran.err.contains("--facet zone=<value>"),
        "the refusal names the flag: {}",
        ran.err
    );
    assert!(!root.at.join("docs/design").exists(), "{}", ran.err);
    assert_eq!(files_under(&root, ".headwater/ids"), claims_before);

    let west = new_decision(&root, &["--facet", "zone=west"]);
    assert_ne!(west.code, Some(0), "{}{}", west.out, west.err);
    assert!(west.err.contains("west"), "{}", west.err);
    assert!(!root.at.join("docs/design").exists(), "{}", west.err);
    assert_eq!(files_under(&root, ".headwater/ids"), claims_before);
}

/// Every file of the scratch that a run of `new` could add to or extend, with
/// its length: the documents, the identifier claims and the capture cost.
fn written_state(root: &Root) -> Vec<(String, u64)> {
    let mut files = files_under(root, "docs");
    files.extend(files_under(root, ".headwater/ids"));
    let ledger = ".headwater/capture-cost.jsonl";
    if root.at.join(ledger).exists() {
        files.push(ledger.to_string());
    }
    files
        .into_iter()
        .map(|path| {
            let length = std::fs::metadata(root.at.join(&path))
                .expect("the file reads")
                .len();
            (path, length)
        })
        .collect()
}

/// `new` exits 1, its message holds each of `named`, and it wrote no document,
/// no claim and no capture-cost line.
fn refuses_and_writes_nothing(root: &Root, title: &str, extra: &[&str], named: &[&str]) {
    let before = written_state(root);
    let ran = new_decision_titled(root, title, extra);
    assert_eq!(ran.code, Some(1), "{extra:?}: {}{}", ran.out, ran.err);
    for text in named {
        assert!(
            ran.err.contains(text),
            "{extra:?}: the refusal does not name `{text}`: {}",
            ran.err
        );
    }
    assert_eq!(written_state(root), before, "{extra:?}: {}", ran.err);
}

/// The decision shelf of the scratch under a folder per title. `title` is the
/// facet in the `name` role, which `--title` fills, so the folder and the
/// heading name one thing (#2385).
const TITLED_DECISIONS: &str = "  shelves.decisions.path: \"docs/design/{title}/acme-*.md\"
  shelves.decisions.layout: \"acme-{seq:04d}-{slug}.md\"
";

/// On a shelf whose path binds `{title}`, a folder that disagrees with
/// `--title` is refused, and the refusal names both values and a folder the
/// verb accepts. Before #2385 the document landed in `docs/design/other/`
/// under the heading `A first one`, and a strict run passed.
///
/// `slugify` drops every letter outside ASCII, so the last pair has one slug
/// and two names: a comparison of slugs alone accepts it.
#[test]
fn new_refuses_a_title_its_bound_folder_disagrees_with() {
    let root = Root::overriding("new-titled-refused", TITLED_DECISIONS);
    for (title, folder, accepted) in [
        ("A first one", "other", "a-first-one"),
        ("A first one", "a-first", "a-first-one"),
        ("A first one", "one-first-a", "a-first-one"),
        ("A first one", "a-firstone", "a-first-one"),
        ("日本 guide", "中国 guide", "guide"),
    ] {
        refuses_and_writes_nothing(
            &root,
            title,
            &["--facet", &format!("title={folder}")],
            &[
                &format!("`{title}`"),
                &format!("--facet title={folder}"),
                &format!("`--facet title={accepted}`"),
            ],
        );
    }
    assert!(!root.at.join("docs/design").exists());
}

/// The pairs that agree are written: the same words whatever their case and
/// separators, in any script, and the slug of the title, which is a folder
/// name for a title that holds a `/`.
#[test]
fn new_writes_where_the_bound_folder_and_the_title_agree() {
    for (at, (title, folder, file)) in [
        ("A first one", "a-first-one", "a-first-one"),
        ("A first one", "A first one", "a-first-one"),
        ("A first one", "A_First_One", "a-first-one"),
        ("日本 guide", "日本-Guide", "guide"),
        ("Café menu", "caf-menu", "caf-menu"),
        ("Input/output", "input-output", "input-output"),
        ("C++ guide", "C guide", "c-guide"),
    ]
    .into_iter()
    .enumerate()
    {
        let root = Root::overriding(&format!("new-titled-{at}"), TITLED_DECISIONS);
        let ran = new_decision_titled(&root, title, &["--facet", &format!("title={folder}")]);
        assert_eq!(ran.code, Some(0), "{folder}: {}{}", ran.out, ran.err);
        assert_eq!(
            files_under(&root, "docs/design"),
            vec![format!("docs/design/{folder}/acme-0001-{file}.md")]
        );
    }
}

/// A bound folder that is not the title's keeps no tie to `--title`: the zone
/// is a place, and any title goes in it.
#[test]
fn a_bound_facet_outside_the_name_role_is_not_compared_with_the_title() {
    let root = Root::overriding("new-zoned-any-title", ZONED_DECISIONS);
    let ran = new_decision_titled(&root, "Elsewhere", &["--facet", "zone=north"]);
    assert_eq!(ran.code, Some(0), "{}{}", ran.out, ran.err);
}

/// One facet given twice is refused, whether or not the values are equal, and
/// whether a folder holds the facet or the front matter does (#2385). Before
/// the change the first value won and the run said nothing of the second.
#[test]
fn new_refuses_a_facet_given_twice_and_writes_nothing() {
    let bound = Root::overriding("new-repeat-bound", ZONED_DECISIONS);
    let unbound = Root::overriding(
        "new-repeat-unbound",
        "  kinds.decision.facets: {require: [zone]}\n",
    );
    for root in [&bound, &unbound] {
        for (first, second) in [("north", "south"), ("north", "north")] {
            refuses_and_writes_nothing(
                root,
                "A first one",
                &[
                    "--facet",
                    &format!("zone={first}"),
                    "--facet",
                    &format!("zone={second}"),
                ],
                &[
                    "`zone`",
                    &format!("--facet zone={first}"),
                    &format!("then `--facet zone={second}`"),
                ],
            );
        }
        // The control: one value is written on both shelves, so the refusals
        // above are the repeat's and not the declaration's.
        let ran = new_decision(root, &["--facet", "zone=north"]);
        assert_eq!(ran.code, Some(0), "{}{}", ran.out, ran.err);
    }
}
