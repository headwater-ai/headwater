// SPDX-License-Identifier: Apache-2.0
//! What `check --strict` makes of a file whose name is not the name its
//! shelf's layout writes, with and without a control that names
//! `shelf.layout.not_met` (#2372, the adopter's R12).
//!
//! # The defect this target exists for
//!
//! A shelf `layout` named a file at birth, and no rule read it afterwards. A
//! hand-made `acme-12-short.md`, an `acme-0093_Under_Score.md` and an
//! `acme-0098-x.md` that holds `ACME-DR-0097` all passed a strict run, and a
//! later `headwater new` then wrote a second file that carries `0098`. The rule
//! is off by default and runs only where a control of the lock names it
//! (HW-DR-0148). It holds every part of the name but the slug, which it holds
//! to the shape `headwater new` writes and never to the title.
//!
//! # Why these cases drive the binary
//!
//! On `document_untyped.rs`'s terms: only a run of the binary proves that an
//! overlay control turns the rule on, and that a file `headwater new` wrote
//! passes the rule that reads the same layout.

use crate::common;

use std::path::PathBuf;

const RULE: &str = "shelf.layout.not_met";

/// The shelf of the adopter's report: a literal prefix in the path and the
/// same prefix in the layout.
const ADOPTER: &str =
    "  shelves.decisions.path: \"docs/planner/design/billing/{namespace_lower}-*.md\"\n  \
     shelves.decisions.layout: \"{namespace_lower}-{seq:04d}-{slug}.md\"\n";

const BILLING: &str = "docs/planner/design/billing";

/// The control an adopter adds to turn the rule on. `OB-PLACE-1` is the
/// obligation of the standard package that a name and an identifier that
/// disagree break: a document does not restate what its placement states.
fn control(posture: &str, spares: &str) -> String {
    format!(
        "  controls.CT-PLACE-LAYOUT:\n    mechanism: check:{RULE}\n    discharges: [OB-PLACE-1]\n    \
         trigger: pull_request\n    posture: {posture}\n    acts: detective\n{spares}"
    )
}

/// The version of headwater/standard this repository vendors.
fn vendored_version() -> String {
    let text = std::fs::read_to_string(common::repository().join(".headwater/taxonomy.yml"))
        .expect("the consumer declaration reads");
    text.lines()
        .map(str::trim)
        .find_map(|line| line.strip_prefix("version: "))
        .expect("the declaration pins a version")
        .to_string()
}

/// A typed record of `kind` under `id`, with `extra` front-matter lines.
fn record(id: &str, title: &str, extra: &str) -> String {
    format!(
        "---\nid: {id}\ntitle: {title}\n{extra}status: current\nstatus_since: 2026-08-01\n\
         last_verified: 2026-08-01\nsummary: One record on a numbered shelf.\nprovenance:\n  \
         warrant: asserted\n  agency: human\n  evidence_basis: unevidenced\n---\n\n# {title}\n\n\
         ## Context\n\nA fixture.\n\n## Decision\n\nIt is named.\n\n## Consequences\n\nThe check \
         reads the name.\n"
    )
}

struct Root {
    at: PathBuf,
}

impl Root {
    /// The corpus under `docs/planner`, with `add` appended to the overlay's
    /// `add` block and `over` to its `override` block.
    fn new(label: &str, add: &str, over: &str) -> Root {
        let at = common::scratch_base().join(format!(
            "headwater-cli-layout-held-{}-{label}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&at);
        std::fs::create_dir_all(&at).expect("the root is made");
        copy(
            &common::repository().join(".headwater/packages/headwater-standard"),
            &at.join(".headwater/packages/headwater-standard"),
        );
        let root = Root { at };
        root.write(
            ".headwater/taxonomy.yml",
            &format!(
                "taxonomy:\n  package: headwater/standard\n  version: {}\n  bundles: []\n  \
                 overlay: .headwater/overlay.yml\ncorpus:\n  root: docs/planner\n",
                vendored_version()
            ),
        );
        root.write(
            ".headwater/overlay.yml",
            &format!(
                "namespace: ACME\n{}{}",
                match add {
                    "" => String::new(),
                    add => format!("add:\n{add}"),
                },
                match over {
                    "" => String::new(),
                    over => format!("override:\n{over}"),
                }
            ),
        );
        let resolved = root.run(&["taxonomy", "resolve"]);
        assert_eq!(
            resolved.code,
            Some(0),
            "the scratch corpus resolves\n{resolved:?}"
        );
        root
    }

    fn write(&self, path: &str, text: &str) {
        let to = self.at.join(path);
        std::fs::create_dir_all(to.parent().expect("it has a parent"))
            .expect("the directory is there");
        std::fs::write(to, text).expect("the file writes");
    }

    /// A record at `path` and the claim that names it, so that no claim rule
    /// raises anything.
    fn put(&self, path: &str, scheme: &str, id: &str, title: &str, extra: &str) {
        self.write(path, &record(id, title, extra));
        self.write(
            &format!(".headwater/ids/{scheme}/{id}"),
            &format!("{path}\n"),
        );
    }

    fn decision(&self, path: &str, id: &str) {
        self.put(path, "decision_id", id, "A decision named by hand", "");
    }

    fn run(&self, arguments: &[&str]) -> Ran {
        let mut command = std::process::Command::new(env!("CARGO_BIN_EXE_headwater"));
        common::fence(&mut command, &self.at);
        let output = command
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

#[derive(Debug)]
struct Ran {
    code: Option<i32>,
    out: String,
    err: String,
}

impl Ran {
    /// The path of each finding of `rule` in a text report, which
    /// `Finding::render` writes one line above the rule.
    fn of(&self, rule: &str) -> Vec<String> {
        let lines: Vec<&str> = self.out.lines().collect();
        lines
            .windows(2)
            .filter(|pair| {
                let line = pair[1].trim_start();
                line.starts_with(&format!("{rule} (")) || line.starts_with(&format!("{rule}: "))
            })
            .map(|pair| {
                let head = pair[0].split_whitespace().next().unwrap_or("");
                head.split(':').next().unwrap_or(head).to_string()
            })
            .collect()
    }

    fn words(&self) -> String {
        self.out.split_whitespace().collect::<Vec<_>>().join(" ")
    }

    fn instantiates(&self, rule: &str) -> bool {
        self.out
            .lines()
            .any(|line| line.trim_start().ends_with(&format!("instances of {rule}")))
    }
}

fn copy(from: &std::path::Path, to: &std::path::Path) {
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

fn sorted(mut paths: Vec<String>) -> Vec<String> {
    paths.sort();
    paths
}

/// The three hand-made files of the adopter's report.
fn adopter_files(root: &Root) -> Vec<String> {
    let files = [
        (format!("{BILLING}/acme-12-short.md"), "ACME-DR-0012"),
        (
            format!("{BILLING}/acme-0093_Under_Score.md"),
            "ACME-DR-0093",
        ),
        (format!("{BILLING}/acme-0098-x.md"), "ACME-DR-0097"),
    ];
    for (path, id) in &files {
        root.decision(path, id);
    }
    sorted(files.into_iter().map(|(path, _)| path).collect())
}

/// The decisive case. With a blocking control, the three hand-made files give
/// one finding each and fail a strict run. A file `headwater new` wrote in the
/// same corpus gives none, and it still gives none after its title and its
/// heading change: the slug is free after birth, so a rule that rendered the
/// slug from the title would pass the first half and fail the second.
#[test]
fn three_hand_made_names_fail_strict_and_a_file_new_wrote_does_not() {
    let root = Root::new("decisive", &control("blocking", ""), ADOPTER);
    let wrong = adopter_files(&root);
    let made = root.run(&[
        "new",
        "decision",
        "--title",
        "A file that new wrote",
        "--summary",
        "A decision that new names.",
        "--now",
        "2026-12-19",
    ]);
    assert_eq!(made.code, Some(0), "`new decision` writes a file\n{made:?}");
    let written = format!("{BILLING}/acme-0098-a-file-that-new-wrote.md");
    assert!(root.at.join(&written).is_file(), "{made:?}");
    // The package names the title by the heading alone. A `title` facet
    // beside it gives a rule that compares the slug with the title something
    // to read, so the edit below is one that such a rule would see.
    let born = std::fs::read_to_string(root.at.join(&written)).expect("the file reads");
    let born = born.replacen("\nstatus:", "\ntitle: A file that new wrote\nstatus:", 1);
    assert!(born.contains("title: A file that new wrote"), "{born}");
    root.write(&written, &born);

    let checked = root.run(&["check", "--strict"]);
    assert_eq!(
        sorted(checked.of(RULE)),
        wrong,
        "{}{}",
        checked.out,
        checked.err
    );
    assert_eq!(checked.code, Some(1), "{checked:?}");
    assert!(
        checked
            .out
            .contains(&format!("{RULE} blocked by CT-PLACE-LAYOUT")),
        "{}",
        checked.out
    );
    let words = checked.words();
    for expected in [
        "`acme-0098-x.md` carries `0098` for `{seq:04d}`, and the identifier `ACME-DR-0097` gives `0097`",
        "`acme-12-short.md` carries `12` for `{seq:04d}`, and the identifier `ACME-DR-0012` gives `0012`",
        "The layout `acme-{seq:04d}-{slug}.md` of the shelf `decisions` writes `acme-0097-<slug>.md`",
        "rename the file to that form and point its links at the new name, or correct the identifier",
    ] {
        assert!(words.contains(expected), "missing: {expected}\n{}", checked.out);
    }
    assert!(
        words.contains("`acme-0093_Under_Score.md`") && words.contains("`{slug}`"),
        "the shape finding names the slug part\n{}",
        checked.out
    );

    let text = std::fs::read_to_string(root.at.join(&written)).expect("the file reads");
    // `new` may quote the title, so the line is replaced whole.
    let retitled: String = text
        .lines()
        .map(|line| match line {
            _ if line.starts_with("title:") => "title: Another title entirely".to_string(),
            _ if line.starts_with("# ") => "# Another title entirely".to_string(),
            _ => line.to_string(),
        })
        .map(|line| format!("{line}\n"))
        .collect();
    assert!(
        retitled.contains("title: Another title entirely\n")
            && retitled.contains("# Another title entirely\n")
            && !retitled.contains("A file that new wrote"),
        "the case edits the title and the heading\n{retitled}"
    );
    root.write(&written, &retitled);
    let again = root.run(&["check", "--strict"]);
    assert_eq!(
        sorted(again.of(RULE)),
        wrong,
        "a title that no longer matches the slug is not a finding\n{}",
        again.out
    );
}

/// No control names the rule: no instance, no finding, no line that says the
/// rule reaches no obligation, and the strict run passes over the same three
/// files.
#[test]
fn with_no_control_the_rule_makes_no_instance() {
    let root = Root::new("off", "", ADOPTER);
    adopter_files(&root);
    let checked = root.run(&["check", "--strict"]);
    assert!(checked.of(RULE).is_empty(), "{}", checked.out);
    assert!(!checked.instantiates(RULE), "{}", checked.out);
    assert!(
        checked
            .out
            .contains("every rule this engine carries reaches one obligation"),
        "{}",
        checked.out
    );
    assert_eq!(checked.code, Some(0), "{checked:?}");
}

/// A shelf with no layout, a `{slug}.md` layout, and a fixed-name shelf: none
/// of the three states a name the rule can hold a file to.
#[test]
fn a_shelf_with_nothing_to_hold_gives_no_finding() {
    let shelves = "  shelves.loose:\n    title: Loose\n    path: docs/planner/loose/**\n    \
                   homogeneous: true\n    kind: decision\n  shelves.slugged:\n    title: \
                   Slugged\n    path: docs/planner/slugged/**\n    homogeneous: true\n    kind: \
                   decision\n    layout: \"{slug}.md\"\n  shelves.fixed:\n    title: Fixed\n    \
                   path: docs/planner/fixed/*/README.md\n    homogeneous: true\n    kind: \
                   decision\n    layout: \"{seq:04d}-{slug}.md\"\n";
    let root = Root::new(
        "nothing",
        &format!("{}{shelves}", control("blocking", "")),
        "",
    );
    root.decision("docs/planner/loose/Under_Score.md", "ACME-DR-0001");
    root.decision("docs/planner/slugged/Under_Score.md", "ACME-DR-0002");
    root.decision("docs/planner/fixed/one/README.md", "ACME-DR-0003");
    root.decision("docs/planner/decisions/0004-a-name.md", "ACME-DR-0004");
    let checked = root.run(&["check", "--strict"]);
    assert!(
        checked.of(RULE).is_empty(),
        "{}{}",
        checked.out,
        checked.err
    );
    assert_eq!(checked.code, Some(0), "{checked:?}");
}

/// A warm run follows a rename: the path is in the key, so a file renamed to
/// another number is a finding on the next run, and the warm report equals
/// the cold one.
#[test]
fn a_rename_on_a_warm_run_is_a_finding() {
    let root = Root::new("warm", &control("blocking", ""), ADOPTER);
    let right = format!("{BILLING}/acme-0007-a-name.md");
    let moved = format!("{BILLING}/acme-0008-a-name.md");
    root.decision(&right, "ACME-DR-0007");
    let first = root.run(&["check", "--strict"]);
    assert!(first.of(RULE).is_empty(), "{}", first.out);
    assert_eq!(first.code, Some(0), "{first:?}");
    std::fs::rename(root.at.join(&right), root.at.join(&moved)).expect("the file moves");
    root.write(
        ".headwater/ids/decision_id/ACME-DR-0007",
        &format!("{moved}\n"),
    );
    let second = root.run(&["check", "--strict"]);
    assert_eq!(second.of(RULE), vec![moved], "{}", second.out);
    let cold = root.run(&["check", "--strict", "--no-cache"]);
    assert_eq!(second.out, cold.out, "a warm run and a cold one agree");
}

/// Each width of a padded number is held: five digits where the layout pads
/// to four is a finding, and so is a slug with an underscore or a capital.
#[test]
fn the_width_and_the_slug_shape_are_held() {
    let root = Root::new("width", &control("blocking", ""), ADOPTER);
    root.decision(&format!("{BILLING}/acme-00012-x.md"), "ACME-DR-0012");
    root.decision(
        &format!("{BILLING}/acme-0093-Under_Score.md"),
        "ACME-DR-0093",
    );
    let checked = root.run(&["check", "--strict"]);
    assert_eq!(
        sorted(checked.of(RULE)),
        vec![
            format!("{BILLING}/acme-00012-x.md"),
            format!("{BILLING}/acme-0093-Under_Score.md"),
        ],
        "{}",
        checked.out
    );
}

/// A layout that names a facet the shelf path binds takes the value from the
/// folder, where the front matter states none.
#[test]
fn a_bound_facet_takes_its_value_from_the_folder() {
    let zone = "  facets.zone:\n    type: string\n    required: false\n    volatility: stable\n    \
                values: [north, south]\n    guidance:\n      north: the northern zone\n      south: the southern zone\n";
    let root = Root::new(
        "bound",
        &format!("{}{zone}", control("blocking", "")),
        "  shelves.decisions.path: \"docs/planner/design/{zone}/acme-*.md\"\n  \
         shelves.decisions.layout: \"acme-{zone}-{seq:04d}-{slug}.md\"\n",
    );
    root.decision(
        "docs/planner/design/north/acme-north-0001-a.md",
        "ACME-DR-0001",
    );
    root.decision(
        "docs/planner/design/north/acme-south-0002-b.md",
        "ACME-DR-0002",
    );
    let checked = root.run(&["check", "--strict"]);
    assert_eq!(
        checked.of(RULE),
        vec!["docs/planner/design/north/acme-south-0002-b.md".to_string()],
        "{}{}",
        checked.out,
        checked.err
    );
    assert!(
        checked
            .words()
            .contains("carries `south` for `{zone}`, and the folder gives `north`"),
        "{}",
        checked.out
    );
}

/// A shelf that carries two kinds on two schemes reads the sequence of each
/// file through the scheme of its own kind.
#[test]
fn each_kind_reads_its_own_scheme() {
    let declared = "  facets.doc_type:\n    type: string\n    required: false\n    volatility: \
                    stable\n  identifier_schemes.memo_id:\n    pattern: \"{namespace}-MEMO-{seq:03d}\"\n    \
                    allocation: reconcile-first\n  kinds.memo:\n    is_a: governed_document\n    \
                    purpose: rationale\n    voice: declarative\n    lifecycle: standard\n    \
                    identifier: {scheme: memo_id}\n  shelves.mixed:\n    title: Mixed\n    path: \
                    docs/planner/mixed/**\n    homogeneous: false\n    discriminator: doc_type\n    \
                    kinds: [decision, memo]\n    layout: \"{seq:04d}-{slug}.md\"\n";
    let root = Root::new(
        "mixed",
        &format!("{}{declared}", control("blocking", "")),
        "",
    );
    root.put(
        "docs/planner/mixed/0005-a-decision.md",
        "decision_id",
        "ACME-DR-0005",
        "A decision",
        "doc_type: decision\n",
    );
    root.put(
        "docs/planner/mixed/0007-a-memo.md",
        "memo_id",
        "ACME-MEMO-007",
        "A memo",
        "doc_type: memo\n",
    );
    root.put(
        "docs/planner/mixed/0005-another-memo.md",
        "memo_id",
        "ACME-MEMO-006",
        "Another memo",
        "doc_type: memo\n",
    );
    let checked = root.run(&["check", "--strict"]);
    assert_eq!(
        checked.of(RULE),
        vec!["docs/planner/mixed/0005-another-memo.md".to_string()],
        "{}{}",
        checked.out,
        checked.err
    );
}

/// A control that spares `existing`: a wrong name that stood before the
/// change does not block, and a wrong name the change added does.
#[test]
fn a_spared_control_blocks_only_what_the_change_added() {
    let root = Root::new(
        "spared",
        &control("blocking", "    spares: [existing]\n"),
        ADOPTER,
    );
    let old = format!("{BILLING}/acme-0098-x.md");
    let added = format!("{BILLING}/acme-0050-y.md");
    root.decision(&old, "ACME-DR-0097");
    root.decision(&added, "ACME-DR-0051");
    let prior = root.at.join("prior.md");
    std::fs::write(
        &prior,
        record("ACME-DR-0097", "A decision named by hand", ""),
    )
    .expect("the prior version writes");
    let edited = record("ACME-DR-0097", "A decision named by hand", "")
        .replace("A fixture.", "An edited fixture.");
    root.write(&old, &edited);
    let manifest = root.at.join("manifest");
    std::fs::write(
        &manifest,
        format!(
            "headwater change 1\nprior\t{old}\t{}\nadded\t{added}\n",
            prior.to_string_lossy()
        ),
    )
    .expect("the manifest writes");
    let manifest = manifest.to_string_lossy().into_owned();
    let ran = root.run(&[
        "check",
        "--strict",
        "--format",
        "json",
        "--no-cache",
        "--change",
        &manifest,
    ]);
    let compact: String = ran.out.chars().filter(|c| !c.is_whitespace()).collect();
    assert_eq!(
        compact
            .matches(&format!("\"rule\":\"{RULE}\",\"severity\""))
            .count(),
        2,
        "{}{}",
        ran.out,
        ran.err
    );
    assert_eq!(
        compact.matches("\"spared_by\":\"CT-PLACE-LAYOUT\"").count(),
        1,
        "{}",
        ran.out
    );
    assert_eq!(
        compact
            .matches("\"blocked_by\":\"CT-PLACE-LAYOUT\"")
            .count(),
        1,
        "{}",
        ran.out
    );
    assert_eq!(ran.code, Some(1), "{ran:?}");
}

/// A layout that holds `/` is held against the same number of trailing path
/// segments: the folder is part of the name the layout writes.
#[test]
fn a_layout_with_a_folder_holds_the_folder() {
    let zone = "  facets.zone:\n    type: string\n    required: false\n    volatility: stable\n    \
                values: [north, south]\n    guidance:\n      north: the northern zone\n      south: the southern zone\n";
    let shelf = "  shelves.zoned:\n    title: Zoned\n    path: docs/planner/zoned/**\n    \
                 homogeneous: true\n    kind: decision\n    layout: \"{zone}/{seq:04d}-{slug}.md\"\n";
    let root = Root::new(
        "folder",
        &format!("{}{zone}{shelf}", control("blocking", "")),
        "",
    );
    root.put(
        "docs/planner/zoned/north/0011-a.md",
        "decision_id",
        "ACME-DR-0011",
        "A",
        "zone: north\n",
    );
    root.put(
        "docs/planner/zoned/south/0012-b.md",
        "decision_id",
        "ACME-DR-0012",
        "B",
        "zone: north\n",
    );
    let checked = root.run(&["check", "--strict"]);
    assert_eq!(
        checked.of(RULE),
        vec!["docs/planner/zoned/south/0012-b.md".to_string()],
        "{}{}",
        checked.out,
        checked.err
    );
    assert!(
        checked
            .words()
            .contains("`south/0012-b.md` carries `south` for `{zone}`"),
        "{}",
        checked.out
    );
}

/// A generated file on a numbered shelf is the emitter's, and its name is
/// not held.
#[test]
fn a_generated_file_is_not_held() {
    let root = Root::new("generated", &control("blocking", ""), ADOPTER);
    root.decision(&format!("{BILLING}/acme-0001-a.md"), "ACME-DR-0001");
    root.write(
        &format!("{BILLING}/acme-index.md"),
        "<!-- headwater:generated relation_view. `headwater generate` writes this file. -->\n\n# Index\n",
    );
    let checked = root.run(&["check", "--strict"]);
    assert!(
        checked.out.contains("1 generated"),
        "the census reads the file as generated\n{}",
        checked.out
    );
    assert!(
        checked.of(RULE).is_empty(),
        "{}{}",
        checked.out,
        checked.err
    );
}

/// The finding is a warning, so an advisory control reports the same three
/// files and the strict run passes. An error would fail it whatever the
/// posture.
#[test]
fn an_advisory_control_reports_without_failing_strict() {
    let root = Root::new("advisory", &control("advisory", ""), ADOPTER);
    let wrong = adopter_files(&root);
    let checked = root.run(&["check", "--strict"]);
    assert_eq!(sorted(checked.of(RULE)), wrong, "{}", checked.out);
    assert_eq!(checked.code, Some(0), "{checked:?}");
}
