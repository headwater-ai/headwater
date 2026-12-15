// SPDX-License-Identifier: Apache-2.0
//! What the engine does with a facet in the role `carried`, a facet that only
//! a person reads.
//!
//! # The defect this target exists for
//!
//! An adopter's decision records hold the options, the recommendation and the
//! reviewer, and a person reads each one (#2108). The relevance canon refused
//! a facet that nothing reads, and the one way past it was to list the facet
//! under `facets.optional` on a kind, which states nothing the engine acts
//! on. The role `carried` is the declaration for that facet: the engine types
//! the value and exports it, and no rule reads it.
//!
//! # Why these cases drive the binary
//!
//! The claim is about what `taxonomy resolve`, `check --strict` and `export`
//! each do, on the terms `discriminator_unresolved.rs` states. Each case
//! assembles a scratch repository from this repository's taxonomy, adds three
//! carried facets and a shelf to the overlay, and runs the built binary over
//! the result. No kind names any of the three facets.

use std::path::{Path, PathBuf};
use std::process::Command;

fn repository() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../..")
        .canonicalize()
        .expect("the repository root resolves")
}

/// The declarations each case adds to this repository's overlay. `options`
/// declares no `type`, because a list under `type: string` is
/// `facet.value.blank`, and the meta-schema has no list type. `ROLE` stands
/// where each facet's role goes, so that one case can take the role away.
const OVERLAY: &str = "
  facets.reviewer:
    type: string
    required: false
    volatility: stable
    ROLE
  facets.reviewed_on:
    type: date
    required: false
    volatility: stable
    ROLE
  facets.options:
    required: false
    volatility: stable
    ROLE
  shelves.carried:
    path: docs/carried/**
    homogeneous: false
    discriminator: doc_type
    kinds: [review_record]
";

const CARRIED: &str = "role: carried";

/// A scratch repository holding this repository's taxonomy, with the
/// declarations above added, and nothing else.
struct Root {
    at: PathBuf,
}

impl Root {
    /// The scratch, with `role` in place of each facet's role line and
    /// `overrides` at the head of the overlay's `override` block. Nothing is
    /// resolved yet.
    fn unresolved(label: &str, role: &str, overrides: &str) -> Root {
        let at = std::env::temp_dir().join(format!(
            "headwater-cli-carried-facet-{}-{label}",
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
        let added = OVERLAY.replace("    ROLE\n", &format!("    {role}\n"));
        let added = added.replace("\n    \n", "\n");
        std::fs::write(
            declarations.join("overlay.yml"),
            overlay
                .replacen("\nadd:\n", &format!("\nadd:\n{added}"), 1)
                .replacen("\noverride:\n", &format!("\noverride:\n{overrides}"), 1),
        )
        .expect("the overlay writes");
        // The stubs `bound_facet.rs` writes, for the reason it gives: one
        // entry under each governed scope this repository declares, so that
        // a strict run over a clean corpus exits 0.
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
        Root { at }
    }

    /// The scratch with the three facets carried, resolved.
    fn new(label: &str) -> Root {
        let root = Root::unresolved(label, CARRIED, "");
        let resolved = root.run(&["taxonomy", "resolve"]);
        assert_eq!(
            resolved.code,
            Some(0),
            "three carried facets that nothing reads resolve\n{}{}",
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

const RECORD: &str = "docs/carried/a.md";

/// A complete review record that carries the three facets, with the date
/// given for `reviewed_on`.
fn record(reviewed_on: &str) -> String {
    format!(
        "---\ndoc_type: review_record\nid: HW-REV-carried\ntitle: A carried record\nsummary: One record whose reviewer, review date and options only a person reads.\nstatus: draft\nstatus_since: 2026-11-26\nlast_verified: 2026-11-26\nreviewer: A. Person\nreviewed_on: {reviewed_on}\noptions:\n  - keep the folder\n  - move the folder\n---\n\n# A carried record\n\nThis is a record.\n"
    )
}

/// The value one document carries for one facet in a JSON export.
fn exported_facet(export: &str, path: &str, facet: &str) -> Option<headwater_yaml::Value> {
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
        .cloned()
}

fn member<'a>(value: &'a headwater_yaml::Value, key: &str) -> Option<&'a headwater_yaml::Value> {
    value
        .as_map()
        .and_then(|map| map.get(key))
        .map(|spanned| &spanned.value)
}

fn scalar(value: Option<&headwater_yaml::Value>) -> Option<String> {
    value
        .and_then(headwater_yaml::Value::as_scalar)
        .map(|scalar| scalar.text.clone())
}

/// The decisive case. Three carried facets that no kind names resolve, a
/// record that carries them passes a strict run, and the JSON export carries
/// each value: the two scalars as written, and `options` as a list.
#[test]
fn a_carried_facet_resolves_passes_and_is_exported() {
    let root = Root::new("exported");
    root.write(RECORD, &record("2026-02-28"));
    let ran = root.strict();
    assert_eq!(
        ran.code,
        Some(0),
        "a strict run passes\n{}{}",
        ran.out,
        ran.err
    );

    let exported = root.run(&["export", "--format", "json"]);
    assert_eq!(exported.code, Some(0), "{exported:?}");
    assert_eq!(
        scalar(exported_facet(&exported.out, RECORD, "reviewer").as_ref()).as_deref(),
        Some("A. Person"),
        "the export carries `reviewer`\n{}",
        exported.out
    );
    assert_eq!(
        scalar(exported_facet(&exported.out, RECORD, "reviewed_on").as_ref()).as_deref(),
        Some("2026-02-28"),
        "the export carries `reviewed_on`\n{}",
        exported.out
    );
    let options: Vec<String> = exported_facet(&exported.out, RECORD, "options")
        .as_ref()
        .and_then(headwater_yaml::Value::as_seq)
        .unwrap_or_else(|| panic!("the export carries `options` as a list\n{}", exported.out))
        .iter()
        .filter_map(|one| scalar(Some(&one.value)))
        .collect();
    assert_eq!(options, ["keep the folder", "move the folder"]);
}

/// Typed: a carried facet is still read against its own declaration, so a
/// date that is not a date fails a strict run at that facet.
#[test]
fn a_carried_value_that_is_not_of_its_type_fails_a_strict_run() {
    let root = Root::new("typed");
    root.write(RECORD, &record("2026-02-30"));
    let ran = root.strict();
    assert_ne!(ran.code, Some(0), "a strict run fails\n{}", ran.out);
    assert!(
        ran.out.lines().any(
            |line| line.trim_start().starts_with("facet.value.not_of_type")
                && line.contains("reviewed_on")
        ),
        "`facet.value.not_of_type` names `reviewed_on`\n{}",
        ran.out
    );
}

/// The counter-case: the same three facets with no role are refused as
/// unread, with the text of the relevance refusal unchanged.
#[test]
fn the_same_facets_without_the_role_are_refused_as_unread() {
    let root = Root::unresolved("unread", "", "");
    let resolved = root.run(&["taxonomy", "resolve"]);
    assert_ne!(resolved.code, Some(0), "{resolved:?}");
    let both = format!("{}{}", resolved.out, resolved.err);
    for facet in ["reviewer", "reviewed_on", "options"] {
        assert!(
            both.contains(&format!(
                "`facets.{facet}`: facet canons: relevance: nothing reads it"
            )),
            "`{facet}` is refused as unread\n{both}"
        );
    }
}

/// A carried facet that a kind requires is refused at the read, with the
/// remedy, because the role says no rule reads it.
#[test]
fn a_carried_facet_that_a_kind_requires_is_refused() {
    let root = Root::unresolved(
        "required",
        CARRIED,
        "  kinds.review_record.facets.require: [reviewer]\n",
    );
    let resolved = root.run(&["taxonomy", "resolve"]);
    assert_ne!(resolved.code, Some(0), "{resolved:?}");
    let both = format!("{}{}", resolved.out, resolved.err);
    assert!(
        both.contains("facet canons: carried: reads `reviewer`")
            && both.contains("Remove `facets.reviewer.role`, or remove the read"),
        "the read of a carried facet is refused\n{both}"
    );
}
