// SPDX-License-Identifier: Apache-2.0
//! `taxonomy validate` and `taxonomy resolve`, over the record of what an
//! overlay makes.
//!
//! # The defect this file exists for
//!
//! The record is a statement and never a refusal, and the difference between
//! the two is one exit status. A wiring that printed the block and also failed
//! the verb would read as correct in every log and would gate a repository on
//! its overlay order, which is the thing
//! [`headwater_resolve::Founding`] must never do — `founded.rs` carries why, as
//! a case. So every case here asserts the status code as well as the text, and
//! the zero case asserts that the block prints at all: a block that vanished
//! when it emptied would leave a reader unable to tell a quiet corpus from a
//! reading nobody ran.
//!
//! The second defect is the stream. `taxonomy resolve --check` prints one line
//! of standard output on success, and a differential over that line is how a
//! consumer reads the verb. The record therefore goes to standard error, and
//! the third case is the byte comparison that holds it there.
//!
//! # The root each case runs over
//!
//! This repository's own package, overlay and consumer declaration, copied into
//! a temporary root that removes itself. Copied rather than committed a second
//! time, for the reason `diff.rs` and `wiring.rs` both give: a taxonomy under
//! `fixtures/` is a schema that no gate holds current, and it would go stale in
//! silence.

use crate::common;
use std::path::{Path, PathBuf};
use std::process::Command;

fn repository() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../..")
        .canonicalize()
        .expect("the repository root resolves")
}

/// A repository root that removes itself.
///
/// `label` names the case and not the target. Cargo runs the cases of one
/// target as threads of one process, so a directory keyed on the process
/// identifier alone is a directory one case removes while another is reading
/// it.
struct Root {
    at: PathBuf,
}

impl Root {
    /// The copy with one entry under each scope pattern, which is what every
    /// case that is not about the scope wants: a tree the scope matches.
    fn new(label: &str) -> Root {
        Root::copy_only(label).with_scope_tree()
    }

    /// The taxonomy and `docs/taxonomies`, and no entry under any scope
    /// pattern.
    fn copy_only(label: &str) -> Root {
        // Outside every git repository where a directory is, and fenced off
        // from one above it by `run` where none is, so what a repository
        // above the root ignores does not reach a case (#1192).
        let at = common::scratch_base().join(format!(
            "headwater-cli-validate-{}-{label}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&at);
        std::fs::create_dir_all(&at).expect("the root is made");

        let repository = repository();
        copy(
            &repository.join(".headwater/packages/headwater-standard"),
            &at.join(".headwater/packages/headwater-standard"),
        );
        copy(
            &repository.join("docs/taxonomies"),
            &at.join("docs/taxonomies"),
        );
        for name in ["taxonomy.yml", "overlay.yml"] {
            let to = at.join(".headwater").join(name);
            std::fs::create_dir_all(to.parent().expect("it has a parent"))
                .expect("the declaration directory is there");
            std::fs::copy(repository.join(".headwater").join(name), to)
                .expect("the declaration copies");
        }
        // The overlay declares a governed scope, and `docs/` is a tree that
        // none of its patterns matches, so `taxonomy validate` refuses each
        // pattern here (#951). `Root::new` adds the entries.
        Root { at }
    }

    /// One entry under each scope pattern the overlay declares, standing in
    /// for the tree the copy does not carry.
    fn with_scope_tree(self) -> Self {
        for entry in [
            "engine/crates/stub/src/lib.rs",
            "engine/crates/cli/harness/stub",
            ".githooks/stub",
            ".claude/hooks/stub",
            ".claude/agents/stub",
            ".claude/skills/stub",
            "tools/stub",
            "site/stub",
        ] {
            let to = self.at.join(entry);
            std::fs::create_dir_all(to.parent().expect("it has a parent"))
                .expect("the scope directory is there");
            std::fs::write(to, "").expect("the scope entry writes");
        }
        // The four paths `ste_house` lists outside the corpus root
        // (HW-DR-0084). `taxonomy validate` names a pattern that matches no
        // file, so each gets a stub.
        for entry in [
            "README.md",
            ".github/CONTRIBUTING.md",
            ".github/SECURITY.md",
            ".github/ISSUE_TEMPLATE/issue.md",
        ] {
            let to = self.at.join(entry);
            std::fs::create_dir_all(to.parent().expect("it has a parent"))
                .expect("the directory is there");
            std::fs::write(to, "# A stub\n").expect("the stub writes");
        }
        self
    }

    fn run(&self, arguments: &[&str]) -> Ran {
        let mut command = Command::new(env!("CARGO_BIN_EXE_headwater"));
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

    /// Give the overlay one operation that makes the kind it addresses.
    ///
    /// Three lines, in this order. The first reaches into a `kinds.playbook`
    /// that nothing under this overlay declares, so the resolver makes it and
    /// records the operation. The second reaches into what the first made, and
    /// is therefore *not* a second founding, which is the distinction the
    /// record exists to draw. The shelf keeps the coverage rule satisfied, so
    /// the verdict stays valid and the case measures the record rather than an
    /// unrelated refusal.
    ///
    /// The anchor is one line and the operations go *above* it. An anchor
    /// that quoted the whole `shelves.tutorials` declaration is an anchor
    /// that an unrelated change to that declaration breaks, and #538
    /// declaring a display name on every shelf broke exactly that, with a
    /// failure that said nothing about why.
    fn founds_a_kind(&self) {
        let overlay = self.at.join(".headwater/overlay.yml");
        let text = std::fs::read_to_string(&overlay).expect("the overlay reads");
        let anchor = "  shelves.tutorials:\n";
        assert!(
            text.contains(anchor),
            "the overlay still declares a tutorials shelf"
        );
        let added = format!(
            "  kinds.playbook.is_a: governed_document\n  kinds.playbook.purpose: \
             behavior\n  shelves.playbooks: {{path: docs/playbooks/**, homogeneous: true, kind: \
             playbook}}\n\n{anchor}"
        );
        std::fs::write(&overlay, text.replacen(anchor, &added, 1)).expect("the overlay writes");
    }

    /// Take the display name off one shelf, leaving every other one declared.
    ///
    /// A removal from this repository's own overlay rather than a taxonomy
    /// written for the case, so what is measured is the reading of the
    /// declarations that ship.
    fn drops_a_display_name(&self) {
        let overlay = self.at.join(".headwater/overlay.yml");
        let text = std::fs::read_to_string(&overlay).expect("the overlay reads");
        let anchor = "    title: Tutorials\n";
        assert!(
            text.contains(anchor),
            "the overlay still gives the tutorials shelf a display name"
        );
        std::fs::write(&overlay, text.replacen(anchor, "", 1)).expect("the overlay writes");
    }

    /// Narrow the consumer's selection until its closure is incomplete.
    ///
    /// It removes one bundle from whatever `bundles:` names, rather than writing
    /// a selection of its own, so the case follows the declaration this
    /// repository ships instead of a copy of it that nothing holds current. The
    /// assertion is what makes that safe: a shipped selection that stops
    /// carrying `evidence-and-obligation` fails here by name, rather than
    /// quietly measuring a refusal these cases are not about.
    ///
    /// Returns what is left, so a case can say which bundles the advice is
    /// allowed to know about.
    fn drops_the_bundle_the_others_read(&self) -> Vec<String> {
        let path = self.at.join(".headwater/taxonomy.yml");
        let text = std::fs::read_to_string(&path).expect("the consumer declaration reads");
        let line = text
            .lines()
            .find(|line| line.trim_start().starts_with("bundles:"))
            .expect("the consumer declares `bundles:`")
            .to_string();
        let inside = line
            .split_once('[')
            .and_then(|(_, rest)| rest.split_once(']'))
            .map(|(inside, _)| inside)
            .expect("`bundles:` is a flow sequence");
        let held: Vec<String> = inside
            .split(',')
            .map(|name| name.trim().to_string())
            .filter(|name| !name.is_empty())
            .collect();
        assert!(
            held.iter().any(|name| name == DROPPED),
            "the shipped selection carries `{DROPPED}`, and these cases are about removing it: \
             {line}"
        );
        let kept: Vec<String> = held.into_iter().filter(|name| name != DROPPED).collect();
        let indent = &line[..line.len() - line.trim_start().len()];
        let replaced = format!("{indent}bundles: [{}]", kept.join(", "));
        std::fs::write(&path, text.replacen(&line, &replaced, 1))
            .expect("the consumer declaration writes");
        kept
    }
}

impl Root {
    /// Select `[evidence-and-obligation, requirement-verification]` and no
    /// overlay, which leaves no name dangling and `purposes.obligation`
    /// unserved (#2381).
    ///
    /// The overlay goes because it reads kinds of the bundles this drops, and a
    /// dangling name there would be answered first, so the case would measure
    /// the other message.
    fn selects_the_pair_that_leaves_obligation_unserved(&self) {
        let path = self.at.join(".headwater/taxonomy.yml");
        let text = std::fs::read_to_string(&path).expect("the consumer declaration reads");
        let rewritten: Vec<String> = text
            .lines()
            .filter(|line| !line.trim_start().starts_with("overlay:"))
            .map(|line| match line.trim_start().starts_with("bundles:") {
                true => {
                    let indent = &line[..line.len() - line.trim_start().len()];
                    format!("{indent}bundles: [{PAIR}]")
                }
                false => line.to_string(),
            })
            .collect();
        std::fs::write(&path, rewritten.join("\n") + "\n")
            .expect("the consumer declaration writes");
    }
}

/// A selection of `headwater/standard` that leaves `purposes.obligation`
/// unserved and no name dangling.
const PAIR: &str = "evidence-and-obligation, requirement-verification";

/// The bundle the shipped selection carries that the other two read.
const DROPPED: &str = "evidence-and-obligation";

/// The line the advice opens with. One copy, because three cases read it and
/// two of them read it for its absence.
const ADVICE: &str = "this bundle selection is incomplete";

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

/// The index of the one line that starts with `prefix`.
fn line_of(text: &str, prefix: &str) -> usize {
    let found: Vec<usize> = text
        .lines()
        .enumerate()
        .filter(|(_, line)| line.starts_with(prefix))
        .map(|(index, _)| index)
        .collect();
    assert_eq!(found.len(), 1, "one line starts with `{prefix}`:\n{text}");
    found[0]
}

/// The quiet direction, which is the one a block can lose in silence.
#[test]
fn validate_states_that_no_operation_makes_what_it_addresses() {
    let root = Root::new("no-founding");
    let ran = root.run(&["taxonomy", "validate"]);
    assert_eq!(
        ran.code,
        Some(0),
        "the copy of this repository is valid: {ran:?}"
    );
    assert!(
        ran.out
            .contains("operations that make what they address: 0"),
        "the block prints at zero: {ran:?}"
    );

    let sources = line_of(&ran.out, "sources, in application order");
    let block = line_of(&ran.out, "operations that make what they address:");
    let rules = line_of(&ran.out, "rules");
    assert!(
        sources < block && block < rules,
        "the block sits between the sources and the rules: {ran:?}"
    );

    // Nothing was made, so nothing explains why nothing refuses.
    assert!(
        !ran.out.contains("Nothing here refuses a founding"),
        "the note prints only beside a founding: {ran:?}"
    );
}

/// The display-name block, in the direction a block can lose in silence.
///
/// This repository declares a display name on all thirteen of its shelves, so
/// the block prints at zero here. That is the reading a corpus wants and it is
/// also the reading that a block deleted by mistake produces, which is why the
/// count is asserted on the heading rather than inferred from the absence of
/// names under it.
#[test]
fn validate_states_that_every_shelf_carries_a_display_name() {
    let root = Root::new("no-bare-shelf");
    let ran = root.run(&["taxonomy", "validate"]);
    assert_eq!(
        ran.code,
        Some(0),
        "the copy of this repository is valid: {ran:?}"
    );
    assert!(
        ran.out
            .contains("shelves that print their key for want of a display name: 0"),
        "the block prints at zero: {ran:?}"
    );
    assert!(
        !ran.out.contains("Nothing here refuses. `shelves."),
        "the note prints only beside a name: {ran:?}"
    );
}

/// Clause 1 of [#538](https://github.com/headwater-ai/headwater/issues/538) as
/// a status code: a shelf that declares no display name is a decision and not
/// a defect.
///
/// The shelf is named and the verb exits 0. A refusal here would make
/// `shelves.<s>.title` required in everything but the meta-schema, and a
/// corpus whose keys are already the names its readers want would have to
/// restate each of them to pass.
#[test]
fn a_shelf_with_no_display_name_is_named_and_not_refused() {
    let root = Root::new("one-bare-shelf");
    root.drops_a_display_name();
    let ran = root.run(&["taxonomy", "validate"]);

    assert_eq!(
        ran.code,
        Some(0),
        "a shelf with no display name refuses nothing: {ran:?}"
    );
    assert!(
        ran.out
            .contains("shelves that print their key for want of a display name: 1"),
        "the count is on the heading: {ran:?}"
    );
    assert!(
        ran.out.contains("shelves.tutorials"),
        "the shelf is named: {ran:?}"
    );
    assert!(
        ran.out.contains("falls through to the key"),
        "and the reading is stated where the name is: {ran:?}"
    );
}

/// The ruling as a status code.
///
/// The overlay makes a kind that nothing under it declares, which is exactly
/// the state [#193](https://github.com/headwater-ai/headwater/issues/193) asked
/// whether to refuse. It is named, and the verb exits 0.
#[test]
fn an_overlay_that_makes_what_it_addresses_is_named_and_not_refused() {
    let root = Root::new("one-founding");
    root.founds_a_kind();
    let ran = root.run(&["taxonomy", "validate"]);

    assert_eq!(ran.code, Some(0), "a founding refuses nothing: {ran:?}");
    assert!(
        ran.out
            .contains("operations that make what they address: 1"),
        "the count is on the heading: {ran:?}"
    );
    assert!(
        ran.out.contains("add.kinds.playbook.is_a"),
        "the operation is named as an overlay writes it: {ran:?}"
    );
    assert!(
        ran.out.contains("makes `kinds.playbook`"),
        "the shallowest key it makes is named: {ran:?}"
    );
    assert!(
        ran.out.contains(".headwater/overlay.yml"),
        "the source that carries it is named: {ran:?}"
    );
    assert!(
        ran.out.contains("Nothing here refuses a founding"),
        "the reason prints beside the founding: {ran:?}"
    );

    // The second operation reaches into what the first made, so it is not a
    // second founding. A reading that counted it would report the shape of an
    // overlay rather than what the overlay makes.
    assert!(
        !ran.out.contains("add.kinds.playbook.purpose"),
        "only the operation that makes the key is reported: {ran:?}"
    );
}

/// The stream, and the lock.
///
/// `taxonomy resolve --check` prints one line of standard output on success,
/// and a consumer reads that line. So the record goes to standard error, where
/// a byte comparison of the verdict does not reach it, and the lock is written
/// all the same.
#[test]
fn resolve_reports_a_founding_on_standard_error_and_still_writes_the_lock() {
    let root = Root::new("resolve-founding");
    root.founds_a_kind();
    let ran = root.run(&["taxonomy", "resolve"]);

    assert_eq!(ran.code, Some(0), "the lock is written: {ran:?}");
    assert!(
        ran.err
            .contains("operations that make what they address: 1"),
        "the record is on standard error: {ran:?}"
    );
    assert!(
        !ran.out.contains("operations that make what they address"),
        "and not on standard output: {ran:?}"
    );
    assert!(
        root.at.join(".headwater/taxonomy.lock").is_file(),
        "the lock is on disk: {ran:?}"
    );

    // `--check` over the lock that was just written: the same record on
    // standard error, and standard output still exactly one line.
    let checked = root.run(&["taxonomy", "resolve", "--check"]);
    assert_eq!(checked.code, Some(0), "the lock is current: {checked:?}");
    assert!(
        checked
            .err
            .contains("operations that make what they address: 1"),
        "`--check` reports it too: {checked:?}"
    );
    assert_eq!(
        checked.out.lines().count(),
        1,
        "the verdict is still one line: {checked:?}"
    );
}

/// The whole user-visible deliverable of
/// [#579](https://github.com/headwater-ai/headwater/issues/579), at the verb.
///
/// The library holds the derivation and `engine/crates/resolve/tests/selection.rs`
/// is where that is measured. Nothing there reaches the print. Both call sites
/// are one line each in `main.rs`, and deleting either one leaves that suite
/// green and this issue unfixed, so the text, the stream and the status code
/// are asserted here.
#[test]
fn resolve_names_the_bundle_an_incomplete_selection_left_out() {
    let root = Root::new("resolve-incomplete");
    let kept = root.drops_the_bundle_the_others_read();
    let ran = root.run(&["taxonomy", "resolve"]);

    assert_eq!(
        ran.code,
        Some(1),
        "an incomplete selection is refused: {ran:?}"
    );
    assert!(
        ran.err.contains("referential integrity"),
        "the refusal that reports it is the one it always was: {ran:?}"
    );
    assert!(
        ran.err.contains(ADVICE),
        "the advice reaches a reader: {ran:?}"
    );
    assert!(
        ran.err.contains(&format!("`{DROPPED}` declares")),
        "and it names the bundle to add, with what that bundle supplies: {ran:?}"
    );
    assert!(
        ran.err.contains(".headwater/taxonomy.yml"),
        "and the file to edit: {ran:?}"
    );

    // Every bundle the package ships that neither helps nor is selected. Taken
    // from the package rather than listed, so a library that grows a bundle
    // grows this assertion with it.
    for name in shipped_bundles() {
        if name == DROPPED || kept.contains(&name) {
            continue;
        }
        assert!(
            !ran.err.contains(&format!("`{name}`")),
            "the message names no bundle that does not help (`{name}`): {ran:?}"
        );
    }

    assert!(
        !ran.out.contains(ADVICE),
        "the advice is on standard error and never on standard output: {ran:?}"
    );
    assert!(
        !root.at.join(".headwater/taxonomy.lock").is_file(),
        "a refused taxonomy writes no lock: {ran:?}"
    );
}

/// The same advice at the other verb, which is a second call site and not the
/// same code path.
#[test]
fn validate_names_the_bundle_an_incomplete_selection_left_out() {
    let root = Root::new("validate-incomplete");
    root.drops_the_bundle_the_others_read();
    let ran = root.run(&["taxonomy", "validate"]);

    assert_eq!(ran.code, Some(1), "the taxonomy is not valid: {ran:?}");
    assert!(
        ran.out.contains("headwater/standard is not valid"),
        "the verdict is still on standard output: {ran:?}"
    );
    assert!(
        ran.err.contains("referential integrity"),
        "under the refusal that reports it: {ran:?}"
    );
    assert!(
        ran.err.contains(ADVICE) && ran.err.contains(&format!("`{DROPPED}` declares")),
        "the advice names the bundle to add: {ran:?}"
    );
    assert!(
        !ran.out.contains(ADVICE),
        "on standard error and never on standard output: {ran:?}"
    );
}

/// A selection that leaves a purpose unserved is told which bundles serve it,
/// at both verbs (#2381).
///
/// Each verb is a second call site in `main.rs`, so each one is run, and the
/// stream and the status are asserted with the text.
#[test]
fn resolve_and_validate_name_the_bundles_that_serve_an_unserved_purpose() {
    let root = Root::new("unserved-purpose");
    root.selects_the_pair_that_leaves_obligation_unserved();

    for verb in ["resolve", "validate"] {
        let ran = root.run(&["taxonomy", verb]);
        assert_eq!(ran.code, Some(1), "`{verb}` still refuses: {ran:?}");
        assert!(
            ran.err.contains(
                "`purposes.obligation`: purpose completeness: is declared and no concrete kind \
                 serves it, so no document can answer it"
            ),
            "`{verb}` prints the refusal it always printed: {ran:?}"
        );
        assert!(
            ran.err
                .contains("No kind serves one purpose that the findings above name"),
            "`{verb}` prints the advice: {ran:?}"
        );
        for bundle in ["decision-record", "design-spec"] {
            assert!(
                ran.err
                    .contains(&format!("`{bundle}` serves 1 of the 1: `obligation`")),
                "`{verb}` names `{bundle}`: {ran:?}"
            );
        }
        for name in shipped_bundles() {
            if ["decision-record", "design-spec"].contains(&name.as_str())
                || PAIR.contains(name.as_str())
            {
                continue;
            }
            assert!(
                !ran.err.contains(&format!("`{name}` serves")),
                "`{verb}` names no bundle that does not serve it (`{name}`): {ran:?}"
            );
        }
        assert!(
            ran.err.contains(
                &format!(
                    "One of these is enough. Add it to `bundles:` in .headwater/taxonomy.yml, for \
                 example:\n  bundles: [{PAIR}, decision-record]"
                )
                .replace("\n  ", "\n    ")
            ),
            "`{verb}` gives the line to write: {ran:?}"
        );
        assert!(
            !ran.out.contains("No kind serves"),
            "`{verb}` keeps the advice off standard output: {ran:?}"
        );
    }
}

/// The quiet direction, which is the one a message can lose in silence.
///
/// A message that always prints is a message that will eventually name the
/// wrong thing, so the selection this repository actually ships must reach
/// neither stream.
#[test]
fn a_selection_whose_closure_is_complete_is_told_nothing_about_bundles() {
    let root = Root::new("complete-selection");
    let ran = root.run(&["taxonomy", "validate"]);

    assert_eq!(ran.code, Some(0), "the shipped selection is valid: {ran:?}");
    assert!(
        !ran.err.contains(ADVICE) && !ran.out.contains(ADVICE),
        "nothing is advised about a selection that resolves: {ran:?}"
    );

    let resolved = root.run(&["taxonomy", "resolve"]);
    assert_eq!(resolved.code, Some(0), "and it resolves: {resolved:?}");
    assert!(
        !resolved.err.contains(ADVICE) && !resolved.out.contains(ADVICE),
        "at the other verb as well: {resolved:?}"
    );
}

/// A `remove` that orphans a bare name is refused against the `remove`, at the
/// verb (HW-OBL-0032).
///
/// The library suite holds the source, the address and the span of the
/// refusal, and nothing there reaches the print. So the adopter's file, the
/// operation as the overlay writes it, its line, and the shelf that still reads
/// the name are asserted on standard error here.
#[test]
fn validate_names_the_remove_that_orphaned_a_name_a_shelf_reads() {
    let root = Root::new("remove-orphans");
    std::fs::write(
        root.at.join(".headwater/overlay.yml"),
        "remove:\n  - kinds.specification\n",
    )
    .expect("the overlay writes");
    let ran = root.run(&["taxonomy", "validate"]);

    assert_eq!(ran.code, Some(1), "the orphan is refused: {ran:?}");
    let line = ran
        .err
        .lines()
        .find(|line| line.contains("`shelves.specifications.kind`"))
        .unwrap_or_else(|| panic!("the shelf that reads the name is named: {ran:?}"));
    assert!(
        line.contains(".headwater/overlay.yml `remove.kinds.specification` (2:5)"),
        "the refusal stands at the `remove`, in the adopter's file, at its line: {line}"
    );
    assert!(
        line.contains(
            "removing `kinds.specification` leaves `shelves.specifications.kind` reading \
             `specification`"
        ),
        "and names both ends: {line}"
    );
    assert!(
        !line.contains("the resolved taxonomy"),
        "and not the taxonomy the overlay never wrote: {line}"
    );
}

/// Every bundle the copied package ships, read off the package.
fn shipped_bundles() -> Vec<String> {
    let at = repository().join(".headwater/packages/headwater-standard/bundles");
    let mut names: Vec<String> = std::fs::read_dir(&at)
        .expect("the bundle root reads")
        .filter_map(|entry| entry.ok())
        .filter(|entry| at.join(entry.file_name()).join("bundle.yml").is_file())
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    assert!(names.len() > 1, "the package ships bundles: {names:?}");
    names
}

/// A governed scope pattern that matches no entry is refused (#951).
///
/// The stub entries satisfy every pattern the overlay declares, so the one
/// refusal here is the pattern this case adds, and the verb names it.
#[test]
fn validate_refuses_a_governed_scope_pattern_that_matches_no_entry() {
    let root = Root::new("scope-nowhere");
    let overlay = root.at.join(".headwater/overlay.yml");
    let text = std::fs::read_to_string(&overlay).expect("the overlay reads");
    let anchor = "    - site/**\n";
    assert!(text.contains(anchor), "the overlay still declares site/**");
    std::fs::write(
        &overlay,
        text.replacen(anchor, &format!("{anchor}    - nowhere/**\n"), 1),
    )
    .expect("the overlay writes");
    let ran = root.run(&["taxonomy", "validate"]);
    assert_eq!(ran.code, Some(1), "{ran:?}");
    assert!(
        ran.err
            .contains("governed scope pattern `nowhere/**` matches no entry"),
        "{ran:?}"
    );
    assert!(!ran.err.contains("`site/**` matches no entry"), "{ran:?}");
    // A root with no package manifest names none, and says nothing of it (#1123).
    assert!(
        !root.at.join("package.yml").exists(),
        "the root has no manifest"
    );
    assert!(!ran.err.contains("package.yml"), "{ran:?}");
}

/// A scope entry's `reached_by` names declared kinds, and `taxonomy validate`
/// refuses one that names none under referential integrity, at the entry's
/// address (#2459). An abstract kind is a legal name, and an entry that names
/// declared kinds validates.
#[test]
fn validate_refuses_a_scope_entry_that_lists_an_undeclared_kind() {
    for (label, kinds, valid) in [
        ("reached-by-nowhere", "[nonexistent]", false),
        ("reached-by-declared", "[governed_document, decision]", true),
    ] {
        let root = Root::new(label);
        let overlay = root.at.join(".headwater/overlay.yml");
        let text = std::fs::read_to_string(&overlay).expect("the overlay reads");
        let anchor = "    - site/**\n";
        assert!(text.contains(anchor), "the overlay still declares site/**");
        std::fs::write(
            &overlay,
            text.replacen(
                anchor,
                &format!("    - {{pattern: site/**, reached_by: {kinds}}}\n"),
                1,
            ),
        )
        .expect("the overlay writes");
        let ran = root.run(&["taxonomy", "validate"]);
        if valid {
            assert_eq!(ran.code, Some(0), "{label}: {ran:?}");
            continue;
        }
        assert_eq!(ran.code, Some(1), "{label}: {ran:?}");
        assert!(ran.err.contains("referential integrity"), "{ran:?}");
        assert!(
            ran.err.contains("anchors.code_path.scope.7.reached_by")
                && ran
                    .err
                    .contains("reads `nonexistent`, and no kind of that name is declared"),
            "{ran:?}"
        );
    }
}

/// A scope entry's `marker` is one file name, and `taxonomy validate` refuses
/// a path or a pattern under anchor integrity, at the entry's address. A file
/// name validates (#2460).
#[test]
fn validate_refuses_a_scope_marker_that_is_not_one_file_name() {
    for (label, marker, refused) in [
        ("marker-path", "a/pom.xml", Some("which is a path")),
        ("marker-glob", "\"*.xml\"", Some("which is a pattern")),
        ("marker-empty", "\"\"", Some("is empty")),
        ("marker-space", "\" pom.xml\"", Some("white space")),
        ("marker-name", "pom.xml", None),
    ] {
        let root = Root::new(label);
        let overlay = root.at.join(".headwater/overlay.yml");
        let text = std::fs::read_to_string(&overlay).expect("the overlay reads");
        let anchor = "    - site/**\n";
        assert!(text.contains(anchor), "the overlay still declares site/**");
        std::fs::write(
            &overlay,
            text.replacen(
                anchor,
                &format!("    - {{pattern: site/**, marker: {marker}}}\n"),
                1,
            ),
        )
        .expect("the overlay writes");
        let ran = root.run(&["taxonomy", "validate"]);
        let Some(reason) = refused else {
            assert_eq!(ran.code, Some(0), "{label}: {ran:?}");
            continue;
        };
        assert_eq!(ran.code, Some(1), "{label}: {ran:?}");
        assert!(ran.err.contains("anchor integrity"), "{label}: {ran:?}");
        assert!(
            ran.err.contains("anchors.code_path.scope.7.marker") && ran.err.contains(reason),
            "{label}: {ran:?}"
        );
    }
}

/// Add `extra` to the `outside_root` list of `ste_house` in a root's overlay.
fn lists_outside_root(root: &Root, extra: &str) {
    let overlay = root.at.join(".headwater/overlay.yml");
    let text = std::fs::read_to_string(&overlay).expect("the overlay reads");
    let anchor = "      - .github/SECURITY.md\n";
    assert!(
        text.contains(anchor),
        "the overlay lists .github/SECURITY.md"
    );
    std::fs::write(
        &overlay,
        text.replacen(anchor, &format!("{anchor}      - {extra}\n"), 1),
    )
    .expect("the overlay writes");
}

/// A path a language regime lists outside the corpus root that matches no file
/// is named, and the run is not valid (HW-DR-0084 clause 2, #1159).
#[test]
fn validate_names_an_outside_root_pattern_that_matches_nothing() {
    let root = Root::new("outside-root-missing");
    lists_outside_root(&root, "MISSING.md");
    let resolved = root.run(&["taxonomy", "resolve"]);
    assert_eq!(resolved.code, Some(0), "{resolved:?}");
    let ran = root.run(&["taxonomy", "validate"]);
    assert_eq!(ran.code, Some(1), "{ran:?}");
    assert!(
        ran.err.contains(
            "outside-root pattern `MISSING.md` of `regimes.language.ste_house` matches no file"
        ),
        "{ran:?}"
    );
    assert!(!ran.err.contains("`README.md`"), "{ran:?}");
}

/// A pattern that climbs out of the repository and an absolute one need no
/// tree, so `taxonomy resolve` refuses each and writes no lock, and
/// `resolve --check` fails too (HW-DR-0084 clause 2: "refused when the
/// taxonomy resolves").
#[test]
fn resolve_refuses_an_outside_root_pattern_that_leaves_the_repository() {
    for (label, extra) in [
        ("outside-root-climbs", "../elsewhere.md"),
        ("outside-root-absolute", "/etc/motd"),
    ] {
        let root = Root::new(label);
        let first = root.run(&["taxonomy", "resolve"]);
        assert_eq!(first.code, Some(0), "the fixture resolves: {first:?}");
        let lock = root.at.join(".headwater/taxonomy.lock");
        let written = std::fs::read(&lock).expect("the fixture resolved once");
        lists_outside_root(&root, extra);
        let resolved = root.run(&["taxonomy", "resolve"]);
        assert_eq!(resolved.code, Some(1), "{extra}: {resolved:?}");
        assert!(
            resolved.err.contains("projection targets")
                && resolved
                    .err
                    .contains("regimes.language.ste_house.outside_root"),
            "{extra}: {resolved:?}"
        );
        assert_eq!(
            std::fs::read(&lock).expect("the lock is still there"),
            written,
            "{extra}: no lock is written"
        );
        let checked = root.run(&["taxonomy", "resolve", "--check"]);
        assert_eq!(checked.code, Some(1), "{extra}: {checked:?}");
    }
}

/// Replace the one line `from` of a root's file at `relative` with `to`.
fn rewrite_line(root: &Root, relative: &str, from: &str, to: &str) {
    let file = root.at.join(relative);
    let text = std::fs::read_to_string(&file).expect("the file reads");
    assert_eq!(
        text.matches(from).count(),
        1,
        "{relative} holds `{from}` once"
    );
    std::fs::write(&file, text.replacen(from, to, 1)).expect("the file writes");
}

/// A shelf path and a corpus root are declared paths like a projection output,
/// so `taxonomy resolve` refuses one that is absolute or that climbs above the
/// repository root, names the key and the file that declared it, and writes no
/// lock (#1967, HW-DR-0084 clause 2 widened to every declared path). A corpus
/// root is read by `check` from the consumer declaration and not from the lock,
/// so `check --strict` refuses it too, rather than walking the directory.
#[test]
fn resolve_refuses_a_shelf_path_or_corpus_root_that_leaves_the_repository() {
    let shelf = "    path: docs/probes/**\n";
    let corpus = "  root: docs\n";
    for (label, file, from, to, key, also_check) in [
        (
            "shelf-path-climbs",
            ".headwater/overlay.yml",
            shelf,
            "    path: ../sibling/**\n",
            "shelves.probes.path",
            false,
        ),
        (
            "shelf-path-absolute",
            ".headwater/overlay.yml",
            shelf,
            "    path: /abs/**\n",
            "shelves.probes.path",
            false,
        ),
        (
            "corpus-root-climbs",
            ".headwater/taxonomy.yml",
            corpus,
            "  root: ..\n",
            "corpus.root",
            true,
        ),
        (
            "corpus-root-etc",
            ".headwater/taxonomy.yml",
            corpus,
            "  root: /etc\n",
            "corpus.root",
            true,
        ),
        (
            "corpus-root-proc",
            ".headwater/taxonomy.yml",
            corpus,
            "  root: /proc/self\n",
            "corpus.root",
            true,
        ),
    ] {
        let root = Root::new(label);
        let first = root.run(&["taxonomy", "resolve"]);
        assert_eq!(first.code, Some(0), "the fixture resolves: {first:?}");
        let lock = root.at.join(".headwater/taxonomy.lock");
        let written = std::fs::read(&lock).expect("the fixture resolved once");
        rewrite_line(&root, file, from, to);
        let resolved = root.run(&["taxonomy", "resolve"]);
        assert_eq!(resolved.code, Some(1), "{label}: {resolved:?}");
        assert!(
            resolved.err.contains(key) && resolved.err.contains(file),
            "{label}: the refusal names `{key}` and {file}: {resolved:?}"
        );
        assert_eq!(
            std::fs::read(&lock).expect("the lock is still there"),
            written,
            "{label}: no lock is written"
        );
        let checked = root.run(&["taxonomy", "resolve", "--check"]);
        assert_eq!(checked.code, Some(1), "{label}: {checked:?}");
        if also_check {
            let strict = root.run(&["check", "--strict"]);
            assert_eq!(strict.code, Some(1), "{label}: {strict:?}");
            assert!(strict.err.contains(key), "{label}: {strict:?}");
        }
    }
}

/// A declaration may list several corpus roots under `corpus.roots`, and one
/// that the census cannot walk as one corpus is refused by name (#2105). Each
/// row asserts its own sentence, because before `corpus.roots` existed every
/// one of these was refused with the sentence for a missing `corpus.root`, so
/// a row that asserted only the refusal would pass for the wrong reason. An
/// overlap and a duplicate would walk one file twice, which breaks the census
/// rule that every file under a root yields exactly one entry.
#[test]
fn resolve_refuses_a_corpus_roots_list_the_census_cannot_walk_once() {
    let corpus = "  root: docs\n";
    for (label, to, said) in [
        (
            "corpus-roots-overlap",
            "  roots:\n    - docs\n    - docs/a\n",
            "overlap",
        ),
        (
            "corpus-roots-dot",
            "  roots:\n    - .\n    - docs\n",
            "overlap",
        ),
        (
            "corpus-roots-duplicate",
            "  roots:\n    - docs\n    - docs/\n",
            "duplicate",
        ),
        ("corpus-roots-empty", "  roots: []\n", "empty"),
        (
            "corpus-roots-and-root",
            "  root: docs\n  roots:\n    - docs\n",
            "both",
        ),
        (
            "corpus-roots-climbs",
            "  roots:\n    - docs\n    - ../x\n",
            "climbs above the repository root",
        ),
        (
            "corpus-roots-wildcard",
            "  roots:\n    - docs\n    - contexts/*/docs\n",
            "wildcard",
        ),
        (
            "corpus-roots-not-scalar",
            "  roots:\n    - docs\n    - path: svc\n",
            "not one directory path",
        ),
        ("corpus-roots-blank", "  roots: [\"\"]\n", "write `.`"),
        (
            "corpus-roots-blank-named",
            "  roots: {a: \"\"}\n",
            "write `.`",
        ),
        // Read as the repository root, it would be refused as an overlap that
        // quotes nothing.
        (
            "corpus-roots-blank-first",
            "  roots: [\"\", docs]\n",
            "write `.`",
        ),
    ] {
        let root = Root::new(label);
        let first = root.run(&["taxonomy", "resolve"]);
        assert_eq!(first.code, Some(0), "the fixture resolves: {first:?}");
        let lock = root.at.join(".headwater/taxonomy.lock");
        let written = std::fs::read(&lock).expect("the fixture resolved once");
        rewrite_line(&root, ".headwater/taxonomy.yml", corpus, to);
        let resolved = root.run(&["taxonomy", "resolve"]);
        assert_eq!(resolved.code, Some(1), "{label}: {resolved:?}");
        assert!(
            resolved.err.contains("corpus.roots") && resolved.err.contains(said),
            "{label}: the refusal names `corpus.roots` and says `{said}`: {resolved:?}"
        );
        assert_eq!(
            std::fs::read(&lock).expect("the lock is still there"),
            written,
            "{label}: no lock is written"
        );
        let strict = root.run(&["check", "--strict"]);
        assert_eq!(strict.code, Some(1), "{label}: {strict:?}");
        assert!(strict.err.contains(said), "{label}: {strict:?}");
    }
}

/// A declaration with neither key is refused, and the sentence names both
/// keys, so an adopter who reads it learns that a list is a choice (#2105).
#[test]
fn a_declaration_with_no_corpus_root_names_both_keys() {
    let root = Root::new("corpus-roots-neither");
    rewrite_line(&root, ".headwater/taxonomy.yml", "  root: docs\n", "");
    let resolved = root.run(&["taxonomy", "resolve"]);
    assert_eq!(resolved.code, Some(1), "{resolved:?}");
    assert!(
        resolved.err.contains("`corpus.root` or `corpus.roots`"),
        "{resolved:?}"
    );
}

/// The other direction of the same gate: a corpus root that stays inside the
/// repository still resolves and checks, when it walks back with `..` to a
/// place inside the root and when it is a symlink inside the repository to a
/// directory inside it. The link is followed, and it leads inside, so it
/// passes (#1967, HW-DR-0141). Two disjoint roots under `corpus.roots`
/// resolve too (#2105).
#[cfg(unix)]
#[test]
fn a_corpus_root_inside_the_repository_still_resolves() {
    for (label, to) in [
        ("corpus-root-walks-back", "  root: docs/../docs\n"),
        ("corpus-root-linked", "  root: linked\n"),
        (
            "corpus-roots-disjoint",
            "  roots:\n    - docs\n    - other\n",
        ),
    ] {
        let root = Root::new(label);
        std::os::unix::fs::symlink("docs", root.at.join("linked")).expect("the link is made");
        std::fs::create_dir_all(root.at.join("other")).expect("the second root is made");
        rewrite_line(&root, ".headwater/taxonomy.yml", "  root: docs\n", to);
        let resolved = root.run(&["taxonomy", "resolve"]);
        assert_eq!(resolved.code, Some(0), "{label}: {resolved:?}");
        let checked = root.run(&["check"]);
        assert_eq!(checked.code, Some(0), "{label}: {checked:?}");
        assert!(!checked.err.contains("corpus.root"), "{label}: {checked:?}");
    }
}

/// A directory symlink at `at` to `target`, which is spelled with `/` or is
/// an absolute path of this host. Windows makes a directory link, which its
/// runner allows (HW-OBL-0275), so the table below runs there too.
fn link_dir(target: &str, at: &Path) {
    #[cfg(unix)]
    let made = std::os::unix::fs::symlink(target, at);
    #[cfg(windows)]
    let made = std::os::windows::fs::symlink_dir(target.replace('/', "\\"), at);
    made.unwrap_or_else(|error| {
        panic!(
            "the link {} cannot be made: {error}. On Windows a symlink needs an administrator \
             or Developer Mode",
            at.display()
        )
    });
}

/// A configured path that is clean as written and passes through a symbolic
/// link out of the repository is refused, because the readers follow the link
/// (HW-DR-0141, the owner's ruling "Resolve and refuse" on #2037). The rows
/// rewrite no declaration: each one makes one link. A corpus root is refused
/// by `taxonomy resolve` and by `check`, which both read the consumer
/// declaration. A shelf path is refused by `taxonomy resolve` and its
/// `--check`, which write and accept no lock, and by the lock reader, which a
/// link made after the lock was written reaches, so `new` writes nothing
/// outside. A dangling link is judged by its text, and a loop by being one.
/// The directory outside is a sibling of the fixture root, emptied before and
/// after each row.
#[test]
fn a_configured_path_that_leads_out_of_the_repository_through_a_symlink_is_refused() {
    // Every facet `new probe` requires, so that before HW-DR-0141 the verb
    // reached its write and the row saw where the document landed.
    const NEW_PROBE: &[&str] = &[
        "new",
        "probe",
        "--title",
        "Escape",
        "--facet",
        "probe_category=discovery",
        "--facet",
        "expectation=opened",
        "--facet",
        "action=ask_or_locate",
    ];
    #[derive(Clone, Copy, PartialEq)]
    enum Row {
        CorpusRootLinkedOut,
        ShelfLinkedOutAfterResolve,
        ShelfLinkedOut,
        ShelfDanglingOut,
        ShelfLoop,
        ShelfDanglingIn,
    }
    for (label, row) in [
        ("corpus-root-linked-out", Row::CorpusRootLinkedOut),
        (
            "shelf-linked-out-after-resolve",
            Row::ShelfLinkedOutAfterResolve,
        ),
        ("shelf-linked-out", Row::ShelfLinkedOut),
        ("shelf-dangling-out", Row::ShelfDanglingOut),
        ("shelf-loop", Row::ShelfLoop),
        ("shelf-dangling-in", Row::ShelfDanglingIn),
    ] {
        let root = Root::new(label);
        let outside = root
            .at
            .parent()
            .expect("the root has a parent")
            .join(format!(
                "headwater-cli-validate-{}-{label}-outside",
                std::process::id()
            ));
        let _ = std::fs::remove_dir_all(&outside);
        std::fs::create_dir_all(&outside).expect("the outside directory is made");
        std::fs::write(outside.join("stray.md"), "# Outside\n").expect("the stray writes");
        let outside_text = outside.to_string_lossy().into_owned();
        let lock = root.at.join(".headwater/taxonomy.lock");
        let first = root.run(&["taxonomy", "resolve"]);
        assert_eq!(
            first.code,
            Some(0),
            "{label}: the fixture resolves: {first:?}"
        );
        let written = std::fs::read(&lock).expect("the fixture resolved once");
        let shelf = root.at.join("docs/probes");
        let not_yet = outside.join("not-yet");

        match row {
            Row::CorpusRootLinkedOut => {
                link_dir(&outside_text, &root.at.join("linked"));
                rewrite_line(
                    &root,
                    ".headwater/taxonomy.yml",
                    "  root: docs\n",
                    "  root: linked\n",
                );
                let resolved = root.run(&["taxonomy", "resolve"]);
                assert_eq!(resolved.code, Some(1), "{label}: {resolved:?}");
                assert!(
                    resolved.err.contains("corpus.root")
                        && resolved.err.contains("`linked`")
                        && resolved.err.contains("leads outside the repository"),
                    "{label}: the refusal names `corpus.root` and the link: {resolved:?}"
                );
                assert_eq!(std::fs::read(&lock).expect("the lock"), written, "{label}");
                let strict = root.run(&["check", "--strict"]);
                assert_eq!(strict.code, Some(1), "{label}: {strict:?}");
                assert!(strict.err.contains("`linked`"), "{label}: {strict:?}");
                for verb in [
                    NEW_PROBE,
                    &["generate"][..],
                    &["export", "--format", "json"][..],
                ] {
                    let ran = root.run(verb);
                    assert_eq!(ran.code, Some(1), "{label} {verb:?}: {ran:?}");
                    assert!(ran.err.contains("`linked`"), "{label} {verb:?}: {ran:?}");
                }
            }
            Row::ShelfLinkedOutAfterResolve => {
                link_dir(&outside_text, &shelf);
                for verb in [NEW_PROBE, &["generate"][..]] {
                    let ran = root.run(verb);
                    assert_eq!(ran.code, Some(1), "{label} {verb:?}: {ran:?}");
                    assert!(
                        ran.err.contains("leaves the repository")
                            && ran.err.contains("shelves.probes.path")
                            && ran.err.contains("`docs/probes`"),
                        "{label} {verb:?}: the lock reader names the key and the link: {ran:?}"
                    );
                    let landed: Vec<_> = std::fs::read_dir(&outside)
                        .expect("the outside directory reads")
                        .map(|entry| entry.expect("an entry").file_name())
                        .collect();
                    assert_eq!(
                        landed,
                        vec![std::ffi::OsString::from("stray.md")],
                        "{label} {verb:?}: nothing was written outside the repository"
                    );
                }
            }
            Row::ShelfLinkedOut | Row::ShelfDanglingOut | Row::ShelfLoop => {
                let target = match row {
                    Row::ShelfLinkedOut => outside_text.clone(),
                    Row::ShelfDanglingOut => not_yet.to_string_lossy().into_owned(),
                    _ => "probes".to_string(),
                };
                link_dir(&target, &shelf);
                let resolved = root.run(&["taxonomy", "resolve"]);
                assert_eq!(resolved.code, Some(1), "{label}: {resolved:?}");
                assert!(
                    resolved.err.contains("shelves.probes.path")
                        && resolved.err.contains("`docs/probes`"),
                    "{label}: the refusal names the key and the link: {resolved:?}"
                );
                let said = match row {
                    Row::ShelfLoop => "cannot be followed",
                    _ => "leads outside the repository",
                };
                assert!(
                    resolved.err.contains(said),
                    "{label}: says `{said}`: {resolved:?}"
                );
                assert_eq!(std::fs::read(&lock).expect("the lock"), written, "{label}");
                let checked = root.run(&["taxonomy", "resolve", "--check"]);
                assert_eq!(checked.code, Some(1), "{label}: {checked:?}");
                let made = root.run(NEW_PROBE);
                assert_eq!(made.code, Some(1), "{label}: {made:?}");
                assert!(
                    !not_yet.exists(),
                    "{label}: nothing made {}",
                    not_yet.display()
                );
            }
            Row::ShelfDanglingIn => {
                link_dir("../staging", &shelf);
                let resolved = root.run(&["taxonomy", "resolve"]);
                assert_eq!(resolved.code, Some(0), "{label}: {resolved:?}");
                let checked = root.run(&["taxonomy", "resolve", "--check"]);
                assert_eq!(checked.code, Some(0), "{label}: {checked:?}");
            }
        }
        let _ = std::fs::remove_dir_all(&outside);
    }
}

/// Write the digest the `resolved` body of a lock now has, so a hand edit
/// reads as untampered and only a rule over the body can refuse it.
fn redigest(text: &str) -> String {
    let loaded = headwater_yaml::load(text).expect("the lock loads");
    let top = loaded.value.as_map().expect("a mapping");
    let resolved = top
        .get("resolved")
        .and_then(|node| node.value.as_map())
        .expect("`resolved` is a mapping");
    let digest = headwater_lock::digest(&headwater_resolve::render::render(resolved));
    let old = text
        .lines()
        .find(|line| line.starts_with("  digest: sha256:"))
        .expect("the lock header carries a digest");
    text.replacen(old, &format!("  digest: {digest}"), 1)
}

/// A lock edited by hand, with its digest recomputed so the digest check
/// passes, is still refused when a path in it climbs out of the repository:
/// the lock reader runs the containment rule `taxonomy resolve` runs, so
/// neither `generate` nor `new` reaches a write (#1967). A climbing shelf
/// path is run under both verbs, and a climbing output under `generate`. The fixture root is a
/// directory of its own, so a file that escaped would land in its parent or
/// the one above, and the case looks in both.
#[test]
fn a_hand_edited_lock_with_a_climbing_path_is_refused_before_any_write() {
    for (label, from, to, escaped, verbs) in [
        (
            "lock-output-climbs",
            "      output: \"{shelf}/README.md\"\n",
            "      output: \"{shelf}/../../../pwned-rel.md\"\n",
            "pwned-rel.md",
            &[&["generate"][..]][..],
        ),
        (
            "lock-shelf-climbs",
            "      path: \"docs/probes/**\"\n",
            "      path: \"../pwned-new/**\"\n",
            "pwned-new",
            &[
                &["generate"][..],
                &["new", "probe", "--title", "Escape"][..],
            ][..],
        ),
    ] {
        let root = Root::new(label);
        let above = root
            .at
            .parent()
            .expect("the root has a parent")
            .to_path_buf();
        // Each place outside the root that a climb from a shelf lands, which a
        // run before this fix wrote to and so may still hold.
        let landings = [above.join(escaped), above.join("..").join(escaped)];
        for landing in &landings {
            let _ = std::fs::remove_file(landing);
            let _ = std::fs::remove_dir_all(landing);
        }
        let first = root.run(&["taxonomy", "resolve"]);
        assert_eq!(first.code, Some(0), "the fixture resolves: {first:?}");
        let lock = root.at.join(".headwater/taxonomy.lock");
        let text = std::fs::read_to_string(&lock).expect("the lock reads");
        let at = text
            .find(from)
            .unwrap_or_else(|| panic!("the lock holds `{from}`"));
        let edited = format!("{}{to}{}", &text[..at], &text[at + from.len()..]);
        std::fs::write(&lock, redigest(&edited)).expect("the lock writes");

        for verb in verbs {
            let ran = root.run(verb);
            assert_eq!(ran.code, Some(1), "{label} {verb:?}: {ran:?}");
            assert!(
                ran.err.contains("leaves the repository"),
                "{label} {verb:?}: the lock reader names the refusal: {ran:?}"
            );
            for landing in &landings {
                assert!(
                    !landing.exists(),
                    "{label} {verb:?}: nothing was written at {}",
                    landing.display()
                );
            }
        }
        // The remedy the refusal names repairs the lock: `taxonomy resolve`
        // rewrites it from the sources, which never held the climbing path.
        let repaired = root.run(&["taxonomy", "resolve"]);
        assert_eq!(repaired.code, Some(0), "{label}: {repaired:?}");
        assert_eq!(
            std::fs::read_to_string(&lock).expect("the lock reads"),
            text,
            "{label}: the lock is the one the sources resolve to"
        );
    }
}

/// A projection that an overlay adds and the generator refuses stops
/// `taxonomy resolve` before it writes a lock, and the refusal names the
/// overlay, the value and the generator's reason (#1758). The base package
/// declares projections of its own, so a refusal that named the base, or every
/// source, would name a file the author did not edit.
///
/// The second arm holds the gate to the extension and not to the presence of
/// an overlay `projections` block: the one edit between the arms is `.txt` to
/// `.md`.
#[test]
fn resolve_refuses_an_overlay_projection_the_generator_refuses() {
    let anchor = "output: \"{shelf}/README.md\"";
    for (label, output, refused) in [
        ("overlay-projection-refused", "{shelf}/README.txt", true),
        ("overlay-projection-sound", "{shelf}/README.md", false),
    ] {
        let root = Root::new(label);
        let first = root.run(&["taxonomy", "resolve"]);
        assert_eq!(first.code, Some(0), "the fixture resolves: {first:?}");
        let lock = root.at.join(".headwater/taxonomy.lock");
        let written = std::fs::read(&lock).expect("the fixture resolved once");

        let overlay = root.at.join(".headwater/overlay.yml");
        let text = std::fs::read_to_string(&overlay).expect("the overlay reads");
        let first = text
            .find(anchor)
            .expect("the overlay declares a README projection");
        assert!(
            text[..first]
                .trim_end_matches(' ')
                .ends_with("subsystems]\n"),
            "the first README projection of the overlay is the committed index of the \
             shelves that name their files by slug (HW-DR-0154)"
        );
        std::fs::write(
            &overlay,
            text.replacen(anchor, &format!("output: \"{output}\""), 1),
        )
        .expect("the overlay writes");

        let resolved = root.run(&["taxonomy", "resolve"]);
        let checked = root.run(&["taxonomy", "resolve", "--check"]);
        // `taxonomy validate` reads the same sources, so it says not valid
        // where resolve refuses, and never valid over a lock resolve refused.
        let validated = root.run(&["taxonomy", "validate"]);
        let flagged = "a projection `headwater generate` refuses: ";
        if refused {
            assert_eq!(validated.code, Some(1), "{output}: {validated:?}");
            assert!(
                validated
                    .err
                    .contains(&format!("{flagged}.headwater/overlay.yml: `projections.")),
                "validate names the overlay: {validated:?}"
            );
        } else {
            assert_eq!(validated.code, Some(0), "{output}: {validated:?}");
            assert!(!validated.err.contains(flagged), "{output}: {validated:?}");
        }
        if refused {
            assert_eq!(resolved.code, Some(1), "{output}: {resolved:?}");
            assert!(
                resolved.err.contains("headwater generate"),
                "the refusal says which verb would refuse: {resolved:?}"
            );
            assert!(
                resolved.err.contains("overlay.yml: `projections."),
                "the refusal names the overlay against the entry: {resolved:?}"
            );
            assert!(
                !resolved.err.contains("headwater-standard"),
                "the refusal names the overlay and not the base: {resolved:?}"
            );
            assert!(resolved.err.contains("README.txt"), "{resolved:?}");
            assert_eq!(
                std::fs::read(&lock).expect("the lock is still there"),
                written,
                "{output}: no lock is written"
            );
            assert_eq!(checked.code, Some(1), "{output}: {checked:?}");
            assert!(
                checked.err.contains("overlay.yml: `projections."),
                "--check names the overlay too: {checked:?}"
            );
        } else {
            assert_eq!(resolved.code, Some(0), "{output}: {resolved:?}");
            assert_eq!(checked.code, Some(0), "{output}: {checked:?}");
        }
    }
}

/// `budget` is the byte budget of an agent-facing projection, a per-file figure
/// and an aggregate one (HW-DR-0115). The meta-schema admits the member on
/// every projection, because it cannot say "on one kind", so the generator's
/// reader refuses it on every kind but `agent_rules`, and that refusal reaches
/// `taxonomy resolve` through the #1758 gate above (#2087). The other half is
/// the context-safety rule of `taxonomy validate`, which refuses an
/// `agent_rules` that states no `budget`, because nothing would then bound what
/// it writes into an agent's context (#2088).
///
/// The three arms hold both readers in both directions: the first fails on a
/// meta-schema with no `budget` member and on a reader that refuses it
/// everywhere, the second fails on a reader that refuses it nowhere, and the
/// third fails on a context-safety rule that does not require it.
#[test]
fn resolve_requires_a_budget_on_agent_rules_and_refuses_it_on_every_other_kind() {
    let anchor = "      output: \"{shelf}/README.md\"";
    let budget = "budget: {per_file: 600, aggregate: 8192}";
    let agent_rules =
        "\n    - kind: agent_rules\n      output: \".github/instructions/{name}.instructions.md\"";
    // Each refused arm names the substrings its finding carries, the reason first.
    let taken: &[&str] = &[];
    for (label, added, expected) in [
        (
            "agent-rules-budget-taken",
            format!("{agent_rules}\n      {budget}"),
            taken,
        ),
        (
            "agent-rules-budget-refused",
            format!("\n      {budget}"),
            &[
                "only an `agent_rules` takes `budget`",
                ".headwater/overlay.yml: `projections.",
                "is a `shelf_index` and states `budget`",
            ][..],
        ),
        (
            "agent-rules-budget-inverted",
            format!("{agent_rules}\n      budget: {{per_file: 9000, aggregate: 100}}"),
            &[
                "budget.per_file` is 9000, which is more than `aggregate` 100",
                ".headwater/overlay.yml: `projections.",
                "one file cannot hold more than every file together",
            ][..],
        ),
        (
            "agent-rules-two-on-one-output",
            format!(
                "{agent_rules}\n      {budget}{agent_rules}\n      budget: {{per_file: 600, aggregate: 1000}}"
            ),
            &[
                "name the one output `.github/instructions/{name}.instructions.md`",
                ".headwater/overlay.yml: `projections.",
                "two budgets would govern one file",
            ][..],
        ),
        // A `filter` on a kind that never applies one, and a filter clause
        // over an undeclared facet on a shelf projection, reach `resolve` and
        // `validate` through the same gate (#2379, HW-DR-0169).
        (
            "filter-on-site-nav-refused",
            "\n    - kind: site_nav\n      output: nav.yml\n      filter: {include: {status: [current]}}"
                .to_string(),
            &[
                "is a `site_nav` and states `filter`",
                ".headwater/overlay.yml: `projections.",
                "`relation_view`, `agent_rules`, `graph_export` apply a filter",
            ][..],
        ),
        // An `agent_rules` applies one (#2989), and the clause checks of the
        // shelf projections hold on it too.
        (
            "filter-on-agent-rules-taken",
            format!("{agent_rules}\n      {budget}\n      filter: {{include: {{status: [current]}}}}"),
            taken,
        ),
        (
            "filter-undeclared-facet-on-agent-rules-refused",
            format!("{agent_rules}\n      {budget}\n      filter: {{include: {{stauts: [current]}}}}"),
            &[
                "filter.include` names the facet `stauts`, and this taxonomy declares no such facet",
                ".headwater/overlay.yml: `projections.",
                "the `agent_rules` would admit no document",
            ][..],
        ),
        (
            "filter-undeclared-value-on-agent-rules-refused",
            format!("{agent_rules}\n      {budget}\n      filter: {{exclude: {{status: [supersedd]}}}}"),
            &[
                "filter.exclude` names the value `supersedd` of the facet `status`, which \
                 declares only",
                ".headwater/overlay.yml: `projections.",
                "would withhold no document",
            ][..],
        ),
        // The filter of an `agent_rules` is in no profile, so the two keys
        // together are refused, and a `profile` alone is not.
        (
            "filter-with-profile-on-agent-rules-refused",
            format!("{agent_rules}\n      {budget}\n      profile: partner\n      filter: {{include: {{status: [current]}}}}"),
            &[
                "is an `agent_rules` and states `filter` and `profile`",
                ".headwater/overlay.yml: `projections.",
                "Remove `profile`",
            ][..],
        ),
        (
            "profile-on-agent-rules-taken",
            format!("{agent_rules}\n      {budget}\n      profile: partner"),
            taken,
        ),
        (
            "filter-undeclared-facet-refused",
            "\n      filter: {exclude: {stauts: [superseded]}}".to_string(),
            &[
                "filter.exclude` names the facet `stauts`, and this taxonomy declares no such facet",
                ".headwater/overlay.yml: `projections.",
                "would withhold nothing",
            ][..],
        ),
        // A `tombstone` on a kind that writes none, and a filter value the
        // facet does not declare, reach `resolve` and `validate` the same way
        // (#2397).
        (
            "tombstone-on-shelf-index-refused",
            "\n      tombstone: sealed".to_string(),
            &[
                "is a `shelf_index` and states `tombstone`",
                ".headwater/overlay.yml: `projections.",
                "State it on the `graph_export` of the same `profile`",
            ][..],
        ),
        (
            "filter-undeclared-value-refused",
            "\n      filter: {exclude: {status: [supersedd]}}".to_string(),
            &[
                "filter.exclude` names the value `supersedd` of the facet `status`, which \
                 declares only",
                ".headwater/overlay.yml: `projections.",
                "would withhold no document",
            ][..],
        ),
        (
            "filter-undeclared-value-on-graph-export-refused",
            "\n    - kind: graph_export\n      output: exports/x.json\n      filter: {include: {status: [supersedd]}}"
                .to_string(),
            &[
                "filter.include` names the value `supersedd` of the facet `status`, which \
                 declares only",
                ".headwater/overlay.yml: `projections.",
                "would admit no document",
            ][..],
        ),
        // `show` on a shelf index asks for a heading per bound folder, the
        // identifier beside the name, and a mark on every state that is not
        // live (#2378, HW-DR-0180). Only a `shelf_index` takes it, and it
        // takes the three values once each.
        (
            "show-taken",
            "\n      show: [bound_facets, identifier, state]".to_string(),
            taken,
        ),
        (
            "show-on-shelf-sections-refused",
            "\n    - kind: shelf_sections\n      for: [subsystems]\n      output: \"{shelf}/SECTIONS.md\"\n      show: [identifier]"
                .to_string(),
            &[
                "is a `shelf_sections` and states `show`",
                ".headwater/overlay.yml: `projections.",
                "only a `shelf_index` takes `show`",
            ][..],
        ),
        (
            "show-not-a-list-refused",
            "\n      show: identifier".to_string(),
            &[
                "a sequence belongs here, and this is a scalar",
                ".headwater/overlay.yml `add_to.projections.",
                ".show` (",
            ][..],
        ),
        (
            "show-unknown-value-refused",
            "\n      show: [folders]".to_string(),
            &[
                "`folders` is outside the value set; the values are `bound_facets`, \
                 `identifier`, `state`",
                ".headwater/overlay.yml `add_to.projections.",
                ".show.0` (",
            ][..],
        ),
        (
            "show-empty-refused",
            "\n      show: []".to_string(),
            &[
                ".show` is empty",
                ".headwater/overlay.yml: `projections.",
                "drop `show`",
            ][..],
        ),
        (
            "show-twice-refused",
            "\n      show: [state, identifier, state]".to_string(),
            &[
                ".show` names `state` twice",
                ".headwater/overlay.yml: `projections.",
            ][..],
        ),
        // `region` fills one marked region of an authored file from one
        // shelf (#2370, HW-DR-0181). Only a `shelf_sections` over one shelf
        // into one Markdown file takes it, and one region takes one entry.
        (
            "region-taken",
            "\n    - kind: shelf_sections\n      for: [subsystems]\n      output: docs/subsystems/one.md\n      region: requirements".to_string(),
            taken,
        ),
        (
            "region-two-regions-of-one-file-taken",
            format!(
                "{}{}",
                "\n    - kind: shelf_sections\n      for: [subsystems]\n      output: docs/subsystems/one.md\n      region: requirements",
                "\n    - kind: shelf_sections\n      for: [decisions]\n      output: docs/subsystems/one.md\n      region: decisions"
            ),
            taken,
        ),
        (
            "region-on-shelf-index-refused",
            "\n    - kind: shelf_index\n      for: [subsystems]\n      output: docs/subsystems/one.md\n      region: requirements"
                .to_string(),
            &[
                "is a `shelf_index` and states `region`",
                ".headwater/overlay.yml: `projections.",
                "only a `shelf_sections` takes `region`",
            ][..],
        ),
        (
            "region-name-refused",
            "\n    - kind: shelf_sections\n      for: [subsystems]\n      output: docs/subsystems/one.md\n      region: \"-requirements\""
                .to_string(),
            &[
                ".region` is `-requirements`, and a region name opens with a letter or a digit",
                ".headwater/overlay.yml: `projections.",
            ][..],
        ),
        (
            "region-shelf-placeholder-refused",
            "\n    - kind: shelf_sections\n      for: [subsystems]\n      output: \"{shelf}/ONE.md\"\n      region: requirements"
                .to_string(),
            &[
                "states `region`, and its output holds `{shelf}`",
                ".headwater/overlay.yml: `projections.",
            ][..],
        ),
        (
            "region-two-shelves-refused",
            "\n    - kind: shelf_sections\n      for: [subsystems, decisions]\n      output: docs/subsystems/one.md\n      region: requirements"
                .to_string(),
            &[
                "states `region`, and its `for` names 2 shelves",
                ".headwater/overlay.yml: `projections.",
            ][..],
        ),
        (
            "region-no-shelf-refused",
            "\n    - kind: shelf_sections\n      output: docs/subsystems/one.md\n      region: requirements"
                .to_string(),
            &[
                "states `region`, and its `for` names 0 shelves",
                ".headwater/overlay.yml: `projections.",
            ][..],
        ),
        (
            "region-identity-refused",
            "\n    - kind: shelf_sections\n      for: [subsystems]\n      output: docs/subsystems/one.md\n      region: requirements\n      identity:\n        id: \"HW-ONE\"\n        kind: subsystem\n        name: \"One\"".to_string(),
            &[
                "states `region`, and it states `identity`",
                ".headwater/overlay.yml: `projections.",
            ][..],
        ),
        (
            "region-uncommitted-refused",
            "\n    - kind: shelf_sections\n      for: [subsystems]\n      output: docs/subsystems/one.md\n      region: requirements\n      committed: false".to_string(),
            &[
                "is a `shelf_sections` and states `committed: false`",
                ".headwater/overlay.yml: `projections.",
            ][..],
        ),
        (
            "region-not-markdown-refused",
            "\n    - kind: shelf_sections\n      for: [subsystems]\n      output: docs/subsystems/one.yml\n      region: requirements"
                .to_string(),
            &[
                "its output `docs/subsystems/one.yml` is not a Markdown file",
                ".headwater/overlay.yml: `projections.",
            ][..],
        ),
        (
            "region-twice-refused",
            format!("{}{}", "\n    - kind: shelf_sections\n      for: [subsystems]\n      output: docs/subsystems/one.md\n      region: requirements", "\n    - kind: shelf_sections\n      for: [subsystems]\n      output: docs/subsystems/one.md\n      region: requirements"),
            &[
                "both fill the region `requirements` of `docs/subsystems/one.md`",
                ".headwater/overlay.yml: `projections.",
            ][..],
        ),
        (
            "agent-rules-budget-absent",
            agent_rules.to_string(),
            &[
                "is an `agent_rules` and states no `budget`",
                "the resolved taxonomy `projections.",
                "context safety",
            ][..],
        ),
    ] {
        let root = Root::new(label);
        let first = root.run(&["taxonomy", "resolve"]);
        assert_eq!(first.code, Some(0), "the fixture resolves: {first:?}");
        let lock = root.at.join(".headwater/taxonomy.lock");
        let written = std::fs::read(&lock).expect("the fixture resolved once");

        let overlay = root.at.join(".headwater/overlay.yml");
        let text = std::fs::read_to_string(&overlay).expect("the overlay reads");
        let first = text.find(anchor).expect("the overlay declares a README projection");
        assert!(
            text[..first].trim_end_matches(' ').ends_with("subsystems]\n"),
            "the first README projection of the overlay is the committed index of the \
             shelves that name their files by slug (HW-DR-0154)"
        );
        std::fs::write(
            &overlay,
            text.replacen(anchor, &format!("{anchor}{added}"), 1),
        )
        .expect("the overlay writes");

        let resolved = root.run(&["taxonomy", "resolve"]);
        let checked = root.run(&["taxonomy", "resolve", "--check"]);
        let validated = root.run(&["taxonomy", "validate"]);
        if let Some(reason) = expected.first() {
            assert_eq!(resolved.code, Some(1), "{label}: {resolved:?}");
            for part in expected {
                assert!(resolved.err.contains(part), "{label}: {part}: {resolved:?}");
            }
            assert_eq!(
                std::fs::read(&lock).expect("the lock is still there"),
                written,
                "{label}: no lock is written"
            );
            assert_eq!(checked.code, Some(1), "{label}: {checked:?}");
            assert!(checked.err.contains(reason), "{label}: {checked:?}");
            assert_eq!(validated.code, Some(1), "{label}: {validated:?}");
            assert!(validated.err.contains(reason), "{label}: {validated:?}");
            if label == "agent-rules-two-on-one-output" {
                // The refusal names both declarations by index. The indices
                // count the merged list, base package first, so the case reads
                // them off the one line rather than hard-coding them.
                let line = resolved
                    .err
                    .lines()
                    .find(|line| line.contains(reason))
                    .expect("the refusal is one line");
                let indices: Vec<&str> = line
                    .split("`projections.")
                    .skip(1)
                    .filter_map(|rest| rest.split('`').next())
                    .collect();
                assert_eq!(indices.len(), 2, "{label}: two indices: {line}");
                assert_ne!(indices[0], indices[1], "{label}: two declarations: {line}");
            }
        } else {
            assert_eq!(resolved.code, Some(0), "{label}: {resolved:?}");
            assert_eq!(checked.code, Some(0), "{label}: {checked:?}");
            assert_eq!(validated.code, Some(0), "{label}: {validated:?}");
            let locked = std::fs::read_to_string(&lock).expect("the lock reads");
            if label == "show-taken" {
                assert!(
                    locked.contains("bound_facets"),
                    "{label}: the lock carries `show`"
                );
                continue;
            }
            if label.starts_with("region-") {
                assert!(
                    locked.contains("region: requirements"),
                    "{label}: the lock carries `region`"
                );
                continue;
            }
            assert!(!validated.err.contains("budget"), "{label}: {validated:?}");
            assert!(
                locked.contains("agent_rules")
                    && locked.contains("per_file")
                    && locked.contains("8192"),
                "{label}: the lock carries the budget"
            );
        }
    }
}

/// The other direction of the attribution in the case above: a projection the
/// base package declares and the generator refuses is named against the base,
/// and not against the overlay that appends after it (#1758). The base's item
/// is `projections.0`, so a replay that left the base's items out would name
/// the overlay here.
#[test]
fn resolve_names_the_base_for_a_base_projection_the_generator_refuses() {
    let root = Root::new("base-projection-refused");
    let first = root.run(&["taxonomy", "resolve"]);
    assert_eq!(first.code, Some(0), "the fixture resolves: {first:?}");
    let lock = root.at.join(".headwater/taxonomy.lock");
    let written = std::fs::read(&lock).expect("the fixture resolved once");

    let base = root
        .at
        .join(".headwater/packages/headwater-standard/taxonomy.yml");
    let text = std::fs::read_to_string(&base).expect("the base reads");
    let anchor = "for: [decisions, specifications], output: \"{shelf}/README.md\"";
    assert_eq!(
        text.matches(anchor).count(),
        1,
        "the base declares its shelf index once"
    );
    std::fs::write(
        &base,
        text.replacen(
            anchor,
            "for: [decisions, specifications], output: \"{shelf}/INDEX.txt\"",
            1,
        ),
    )
    .expect("the base writes");
    // The overlay takes the base's entry out by its exact form (HW-DR-0154), so
    // a base entry that moved is one the removal no longer holds, and resolve
    // refuses the removal before it reaches the projection. The removal goes.
    let overlay = root.at.join(".headwater/overlay.yml");
    let text = std::fs::read_to_string(&overlay).expect("the overlay reads");
    let removal = format!("    - {{kind: shelf_index, {anchor}}}\n");
    assert!(
        text.contains(&removal),
        "the overlay takes the base's entry out"
    );
    std::fs::write(&overlay, text.replacen(&removal, "", 1)).expect("the overlay writes");

    let resolved = root.run(&["taxonomy", "resolve"]);
    assert_eq!(resolved.code, Some(1), "{resolved:?}");
    assert!(
        resolved
            .err
            .contains("headwater-standard/taxonomy.yml: `projections.0"),
        "the refusal names the base against its own entry: {resolved:?}"
    );
    assert!(resolved.err.contains("INDEX.txt"), "{resolved:?}");
    assert!(
        !resolved.err.contains("overlay.yml"),
        "the refusal names the base and not the overlay: {resolved:?}"
    );
    assert_eq!(
        std::fs::read(&lock).expect("the lock is still there"),
        written,
        "no lock is written"
    );
}

/// One `shelf_index` entry of the overlay's `projections`.
fn index(shelves: &str, output: &str) -> String {
    format!("    - {{kind: shelf_index, for: [{shelves}], output: \"{output}\"}}\n")
}

/// Declare the shelves `designs` and `notes`, whose paths share the literal
/// prefix `docs/design`, and append `entries` to `projections` (#2445).
fn nest_two_shelves(root: &Root, entries: &str) {
    const SHELVES: &str =
        "\n  facets.domain: {type: string, required: false, volatility: stable}\n  \
        shelves.designs:\n    path: docs/design/{domain}/**\n    homogeneous: true\n    \
        kind: decision\n    title: Designs\n  \
        shelves.notes:\n    path: docs/design/{domain}/notes/**\n    homogeneous: true\n    \
        kind: decision\n    title: Notes\n";
    let overlay = root.at.join(".headwater/overlay.yml");
    let text = std::fs::read_to_string(&overlay).expect("the overlay reads");
    let add = text.find("\nadd:\n").expect("the overlay adds") + "\nadd:".len();
    let text = format!("{}{SHELVES}{}", &text[..add], &text[add + 1..]);
    let add_to = text.find("\nadd_to:\n").expect("the overlay appends");
    let projections = add_to
        + text[add_to..]
            .find("\n  projections:\n")
            .expect("the overlay appends projections")
        + "\n  projections:\n".len();
    let text = format!("{}{entries}{}", &text[..projections], &text[projections..]);
    std::fs::write(&overlay, text).expect("the overlay writes");
}

/// Two shelves whose files expand onto one path are refused before a lock is
/// written (#2445). `{shelf}` expands to the literal prefix of a shelf's
/// `path`, and `docs/design/{domain}/**` and `docs/design/{domain}/notes/**`
/// share the prefix `docs/design`. Before, `generate` wrote one shelf's index
/// over the other's and ended on a cycle that named neither shelf. Neither
/// shelf holds a document here, so the refusal does not wait for a document to
/// arrive on the second shelf.
#[test]
fn resolve_refuses_two_shelves_whose_indexes_plan_one_path() {
    // (label, entries, what the refusal names), and an empty last member for
    // the shape that resolves.
    let cases: Vec<(&str, String, Vec<&str>)> = vec![
        (
            "one-entry",
            index("designs, notes", "{shelf}/README.md"),
            vec!["`designs`", "`notes`", "`docs/design/README.md`"],
        ),
        (
            "two-entries",
            index("designs", "{shelf}/README.md") + &index("notes", "{shelf}/README.md"),
            vec!["`designs`", "`notes`", "`docs/design/README.md`", "both write"],
        ),
        (
            "sections",
            "    - {kind: shelf_sections, for: [designs, notes], output: \"{shelf}/SECTIONS.md\"}\n"
                .to_string(),
            vec!["`designs`", "`notes`", "`docs/design/SECTIONS.md`"],
        ),
        (
            "index-meets-sections",
            index("designs", "{shelf}/README.md")
                + "    - {kind: shelf_sections, for: [notes], output: \"{shelf}/README.md\"}\n",
            vec!["`designs`", "`notes`", "`docs/design/README.md`", "both write"],
        ),
        (
            "literal-meets-placeholder",
            index("designs", "{shelf}/README.md") + &index("notes", "docs/design/README.md"),
            vec!["`designs`", "`notes`", "`docs/design/README.md`", "both write"],
        ),
        (
            "every-shelf",
            "    - {kind: shelf_index, output: \"{shelf}/README.md\"}\n".to_string(),
            vec!["`designs`", "`notes`", "`docs/design/README.md`"],
        ),
        (
            "taken",
            index("designs", "{shelf}/README.md")
                + &index("notes", "docs/design/notes/README.md"),
            vec![],
        ),
        // The emitter withholds a literal output over several shelves and
        // names that reason itself, so this refusal does not repeat it.
        (
            "literal-over-two-shelves",
            index("designs, notes", "docs/design/README.md"),
            vec![],
        ),
        // An index that states `committed: false` and an `identity` is
        // withheld whole by its emitter (HW-DR-0154), so it plans no path.
        (
            "withheld-committed-identity",
            index("designs", "{shelf}/README.md")
                + "    - {kind: shelf_index, for: [notes], output: docs/design/README.md, \
                   committed: false, identity: {id: HW-DR-9999, kind: decision}}\n",
            vec![],
        ),
        (
            "one-shelf-in-two-entries",
            index("designs", "{shelf}/README.md") + &index("designs", "{shelf}/README.md"),
            vec![],
        ),
    ];
    for (label, entries, expected) in cases {
        let root = Root::new(&format!("shelf-clash-{label}"));
        let first = root.run(&["taxonomy", "resolve"]);
        assert_eq!(
            first.code,
            Some(0),
            "{label}: the fixture resolves: {first:?}"
        );
        let lock = root.at.join(".headwater/taxonomy.lock");
        let written = std::fs::read(&lock).expect("the fixture resolved once");

        nest_two_shelves(&root, &entries);

        let resolved = root.run(&["taxonomy", "resolve"]);
        let checked = root.run(&["taxonomy", "resolve", "--check"]);
        let validated = root.run(&["taxonomy", "validate"]);
        if expected.is_empty() {
            assert_eq!(resolved.code, Some(0), "{label}: {resolved:?}");
            assert_eq!(validated.code, Some(0), "{label}: {validated:?}");
            assert!(
                !validated.err.contains("write over"),
                "{label}: {validated:?}"
            );
            continue;
        }
        assert_eq!(resolved.code, Some(1), "{label}: {resolved:?}");
        let line = resolved
            .err
            .lines()
            .find(|line| line.contains("write over the first"))
            .unwrap_or_else(|| panic!("{label}: the refusal is one line: {resolved:?}"));
        for part in &expected {
            assert!(line.contains(part), "{label}: {part}: {line}");
        }
        assert!(!line.contains(';'), "{label}: no semicolon: {line}");
        // The prefix is named only where `{shelf}` made the path: a literal
        // output on the later entry made it by hand.
        let prefix = "`{shelf}` is the literal prefix of a shelf's `path`, and for `notes` \
                      that is `docs/design`.";
        assert_eq!(
            line.contains(prefix),
            label != "literal-meets-placeholder",
            "{label}: the prefix sentence: {line}"
        );
        assert_eq!(
            resolved.err.matches("write over the first").count(),
            1,
            "{label}: one clash, reported once: {resolved:?}"
        );
        let indices: Vec<&str> = line
            .split("`projections.")
            .skip(1)
            .filter_map(|rest| rest.split('`').next())
            .collect();
        match expected.contains(&"both write") {
            true => {
                assert_eq!(indices.len(), 2, "{label}: two indices: {line}");
                assert_ne!(indices[0], indices[1], "{label}: two entries: {line}");
            }
            false => assert_eq!(indices.len(), 1, "{label}: one entry: {line}"),
        }
        assert_eq!(
            std::fs::read(&lock).expect("the lock is still there"),
            written,
            "{label}: no lock is written"
        );
        assert_eq!(checked.code, Some(1), "{label}: {checked:?}");
        assert!(
            checked.err.contains("write over the first"),
            "{label}: {checked:?}"
        );
        assert_eq!(validated.code, Some(1), "{label}: {validated:?}");
        assert!(
            validated.err.contains("write over the first"),
            "{label}: {validated:?}"
        );
    }
}

/// A lock with each projection output `was` changed by hand to `output`, and
/// its digest computed again. The sources do not move, so it stands for a lock
/// that an engine before the refusal wrote.
fn older_lock(clean: &str, was: &str, output: &str) -> String {
    let was = format!("output: {was}\n");
    assert!(clean.contains(&was), "the lock holds `{was}`");
    redigest(&clean.replace(&was, &format!("output: \"{output}\"\n")))
}

/// A report without its digest lines. The digest of the lock is the one line
/// of it that a hand edit of the lock moves.
fn without_digest(report: &str) -> Vec<&str> {
    let kept: Vec<&str> = report
        .lines()
        .filter(|line| !line.contains("sha256:"))
        .collect();
    assert!(kept.len() > 20, "a whole report: {report}");
    kept
}

/// `check --strict` fails on a lock whose `projections` `headwater generate`
/// refuses, and prints each refusal line that `generate` prints (#2548).
///
/// `taxonomy resolve` refuses to write such a lock, so an engine from before
/// the refusal wrote it, and `check` said nothing about it. The first output
/// makes two shelves plan one path (#2445). The second holds a `{root}` that
/// no resolve filled (#2842), and the third holds it in more than one entry, so
/// more than one refusal reaches the reader. The fourth is a cause of neither
/// kind, so the verb cannot pick the causes it reports. The report on standard
/// output is whole in every run, because the cause is a fact about the lock and
/// not a finding.
#[test]
fn check_strict_fails_on_a_lock_whose_projections_generate_refuses() {
    const HEADLINE: &str = "`headwater generate` refuses the projections of \
                            `.headwater/taxonomy.lock`";
    let root = Root::new("strict-projections");
    nest_two_shelves(
        &root,
        &(index("designs", "{shelf}/README.md") + &index("notes", "docs/design/notes/README.md")),
    );
    let resolved = root.run(&["taxonomy", "resolve"]);
    assert_eq!(resolved.code, Some(0), "the control resolves: {resolved:?}");
    let control = root.run(&["check", "--strict"]);
    assert_eq!(control.code, Some(0), "the control passes: {control:?}");
    assert!(!control.err.contains(HEADLINE), "{control:?}");
    let report = without_digest(&control.out);

    let lock = root.at.join(".headwater/taxonomy.lock");
    let clean = std::fs::read_to_string(&lock).expect("the lock reads");
    let notes = "docs/design/notes/README.md";
    let unfilled = "nothing filled the corpus root in it, so the lock is from an earlier engine. \
                    Run `headwater taxonomy resolve`";
    let unread = "census reads the generated-file marker";
    // (the output to change, what it becomes, what the refusal says, and
    // whether one entry holds it).
    for (was, output, names, one) in [
        (notes, "{shelf}/README.md", "both write", true),
        (notes, "{root}/INDEX.md", unfilled, true),
        ("\"{shelf}/README.md\"", "{root}/INDEX.md", unfilled, false),
        (notes, "docs/design/notes/README.txt", unread, true),
    ] {
        std::fs::write(&lock, older_lock(&clean, was, output)).expect("the lock writes");
        let generated = root.run(&["generate"]);
        assert_eq!(generated.code, Some(1), "{output}: {generated:?}");
        let refusals: Vec<&str> = generated
            .err
            .lines()
            .filter(|line| line.starts_with("  "))
            .collect();
        assert!(
            refusals.iter().any(|line| line.contains(names)),
            "{output}: `generate` names the cause: {generated:?}"
        );
        assert_eq!(refusals.len() == 1, one, "{output}: {generated:?}");

        // (arguments, exit). The first run reads a cache that another lock
        // wrote and the second reads its own.
        let runs: [(&[&str], i32); 8] = [
            (&["check", "--strict"], 1),
            (&["check", "--strict"], 1),
            (&["check", "--strict", "--no-cache"], 1),
            (&["check", "--strict", "--path", "README.md"], 1),
            (&["check", "--strict", "--fix"], 1),
            (&["check", "--strict", "--format", "sarif"], 1),
            (&["check", "--strict", "--format", "markdown"], 1),
            (&["check"], 0),
        ];
        for (arguments, code) in runs {
            let ran = root.run(arguments);
            assert_eq!(ran.code, Some(code), "{output}: {arguments:?}: {ran:?}");
            let said: Vec<&str> = ran
                .err
                .lines()
                .skip_while(|line| !line.contains(HEADLINE))
                .skip(1)
                .take_while(|line| line.starts_with("  "))
                .collect();
            assert_eq!(said, refusals, "{output}: {arguments:?}: {ran:?}");
            assert_eq!(
                ran.err.matches(HEADLINE).count(),
                1,
                "{output}: {arguments:?}: said once: {ran:?}"
            );
            // SARIF names every rule, and neither form writes the text report.
            if arguments.contains(&"--format") {
                continue;
            }
            assert!(
                !ran.out.contains("taxonomy.lock.stale"),
                "{output}: {arguments:?}: the sources did not move: {ran:?}"
            );
            if !arguments.contains(&"--path") {
                assert_eq!(
                    without_digest(&ran.out),
                    report,
                    "{output}: {arguments:?}: the report is whole and does not move"
                );
            }
        }

        let json = root.run(&["check", "--strict", "--json"]);
        assert_eq!(json.code, Some(1), "{output}: {json:?}");
        headwater_yaml::load(&json.out)
            .unwrap_or_else(|errors| panic!("{output}: the document parses: {errors:?}"));
        assert!(json.err.contains(HEADLINE), "{output}: {json:?}");

        // The refusal is written after the report, so a standard error that
        // cannot be written leaves the report whole.
        #[cfg(target_os = "linux")]
        {
            let full = std::fs::File::options().write(true).open("/dev/full");
            let mut command = Command::new(env!("CARGO_BIN_EXE_headwater"));
            common::fence(&mut command, &root.at);
            let ran = command
                .args(["check", "--root"])
                .arg(&root.at)
                .stderr(full.expect("/dev/full opens"))
                .output()
                .expect("the binary runs");
            assert_eq!(ran.status.code(), Some(1), "{output}: {ran:?}");
            let out = String::from_utf8_lossy(&ran.stdout);
            assert_eq!(without_digest(&out), report, "{output}");
        }

        let repaired = root.run(&["taxonomy", "resolve"]);
        assert_eq!(repaired.code, Some(0), "{output}: {repaired:?}");
        let after = root.run(&["check", "--strict"]);
        assert_eq!(after.code, Some(0), "{output}: {after:?}");
        assert!(!after.err.contains(HEADLINE), "{output}: {after:?}");
    }
}

/// A taxonomy with no tree beside it is valid, and the verb says it did not
/// count the scope (#951, owner ruling 2026-09-25: "a taxonomy published as
/// its own repository has no tree, so `validate` skips the coverage count and
/// prints a one-line notice").
#[test]
fn validate_skips_the_governed_scope_with_a_notice_where_no_tree_is_beside_the_taxonomy() {
    let root = Root::copy_only("scope-no-tree");
    // The copy carries `docs/taxonomies`, and a directory that is not the
    // taxonomy's own is a tree. Without it the root holds the taxonomy alone.
    std::fs::remove_dir_all(root.at.join("docs")).expect("the copied docs go");
    let ran = root.run(&["taxonomy", "validate"]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    let notices: Vec<&str> = ran
        .out
        .lines()
        .filter(|line| line.contains("governed scope"))
        .collect();
    assert_eq!(notices.len(), 1, "{ran:?}");
    assert!(notices[0].contains("no tree"), "{notices:?}");
    assert!(notices[0].contains("skipped"), "{notices:?}");
    assert!(!ran.err.contains("matches no entry"), "{ran:?}");

    // With the tree beside it, no notice.
    let root = Root::new("scope-with-tree");
    let ran = root.run(&["taxonomy", "validate"]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    assert!(!ran.out.contains("governed scope"), "{ran:?}");
}

/// A tree whose every scope pattern is misspelled is still a tree, so each
/// pattern is refused and no notice is printed (#951, verify finding F1). The
/// copy carries `docs/` and not one entry under the eight patterns the overlay names, which
/// is what a consumer who misspelled all eight sees.
#[test]
fn validate_refuses_every_scope_pattern_beside_a_tree_that_none_of_them_matches() {
    let root = Root::copy_only("scope-misspelled");
    assert!(root.at.join("docs").is_dir(), "the copy carries docs/");
    let ran = root.run(&["taxonomy", "validate"]);
    assert_eq!(ran.code, Some(1), "{ran:?}");
    assert!(!ran.out.contains("no tree beside"), "{ran:?}");
    for pattern in ["tools/**", "site/**", ".githooks/**"] {
        assert!(
            ran.err.contains(&format!(
                "governed scope pattern `{pattern}` matches no entry"
            )),
            "{pattern}: {ran:?}"
        );
    }
}

/// The root of an authored package source that sits beside its own vendored
/// copy: every entry of this repository's `taxonomy-source/headwater-standard`,
/// copied to the top of a root that holds the taxonomy and nothing else. Its
/// `assemblies/` and `doctrine/` are what its `package.yml` names under
/// `contents`, so they are the taxonomy's own and not a tree (#1103).
fn authored_source_root(label: &str) -> Root {
    let root = Root::copy_only(label);
    std::fs::remove_dir_all(root.at.join("docs")).expect("the copied docs go");
    copy(
        &repository().join("taxonomy-source/headwater-standard"),
        &root.at,
    );
    for own in ["package.yml", "assemblies", "doctrine"] {
        assert!(root.at.join(own).exists(), "the source ships {own}");
    }
    root
}

/// The one `governed scope` line a run printed, held to be the notice.
fn assert_no_tree_notice(ran: &Ran) {
    let notices: Vec<&str> = ran
        .out
        .lines()
        .filter(|line| line.contains("governed scope"))
        .collect();
    assert_eq!(notices.len(), 1, "{ran:?}");
    assert!(notices[0].contains("no tree"), "{notices:?}");
    assert!(notices[0].contains("skipped"), "{notices:?}");
    assert!(!ran.err.contains("matches no entry"), "{ran:?}");
}

/// A directory the root's package manifest names under `contents` is the
/// taxonomy's own, so an authored package source at the root is a root with no
/// tree beside it (#1103). Before, `assemblies/` and `doctrine/` counted as a
/// tree, and every one of the eight patterns was refused.
#[test]
fn validate_gives_the_no_tree_notice_at_an_authored_package_source_beside_its_vendored_copy() {
    let root = authored_source_root("scope-authored-source");
    let ran = root.run(&["taxonomy", "validate"]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    assert_no_tree_notice(&ran);
}

/// `examples/` is a tree unless the manifest names it under `contents`
/// (#1103, Done-when 2). No list of names decides it, only the manifest.
#[test]
fn validate_counts_an_examples_directory_as_a_tree_unless_the_manifest_names_it() {
    let root = authored_source_root("scope-examples");
    let example = root.at.join("examples/x/a.md");
    std::fs::create_dir_all(example.parent().expect("it has a parent"))
        .expect("the examples directory is there");
    std::fs::write(&example, "").expect("the example writes");

    let ran = root.run(&["taxonomy", "validate"]);
    assert_eq!(ran.code, Some(1), "{ran:?}");
    assert!(!ran.out.contains("no tree beside"), "{ran:?}");
    assert_eq!(ran.err.matches("matches no entry").count(), 8, "{ran:?}");

    let manifest = root.at.join("package.yml");
    let text = std::fs::read_to_string(&manifest).expect("the manifest reads");
    let anchor = "  doctrine: doctrine/\n";
    assert!(text.contains(anchor), "the manifest still ships doctrine/");
    std::fs::write(
        &manifest,
        text.replacen(anchor, &format!("{anchor}  examples: examples/\n"), 1),
    )
    .expect("the manifest writes");
    let ran = root.run(&["taxonomy", "validate"]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    assert_no_tree_notice(&ran);
}

/// The manifest does not hide a real tree. A `tools/` directory the manifest
/// does not name is a tree, so a misspelled pattern beside it is refused.
#[test]
fn validate_refuses_a_misspelled_pattern_beside_a_tree_the_manifest_does_not_name() {
    let root = authored_source_root("scope-authored-tree");
    std::fs::create_dir_all(root.at.join("tools")).expect("the tools directory is there");
    std::fs::write(root.at.join("tools/stub"), "").expect("the tool writes");
    let overlay = root.at.join(".headwater/overlay.yml");
    let text = std::fs::read_to_string(&overlay).expect("the overlay reads");
    let anchor = "    - site/**\n";
    assert!(text.contains(anchor), "the overlay still declares site/**");
    std::fs::write(
        &overlay,
        text.replacen(anchor, &format!("{anchor}    - nowhere/**\n"), 1),
    )
    .expect("the overlay writes");
    let ran = root.run(&["taxonomy", "validate"]);
    assert_eq!(ran.code, Some(1), "{ran:?}");
    assert!(!ran.out.contains("no tree beside"), "{ran:?}");
    assert!(
        ran.err
            .contains("governed scope pattern `nowhere/**` matches no entry"),
        "{ran:?}"
    );
    assert!(!ran.err.contains("`tools/**` matches no entry"), "{ran:?}");
}

/// A root `package.yml` that does not read is named, and it leaves nothing out
/// of the tree count (#1123). Before, it was read as a root with no manifest,
/// and the eight refusals it caused named nothing about it.
fn assert_names_the_unread_manifest(ran: &Ran, reason: &str) {
    assert_eq!(ran.code, Some(1), "{ran:?}");
    let named: Vec<&str> = ran
        .err
        .lines()
        .filter(|line| line.contains("package.yml"))
        .collect();
    assert_eq!(named.len(), 1, "{ran:?}");
    assert!(named[0].contains(reason), "{named:?}");
    assert_eq!(ran.err.matches("matches no entry").count(), 8, "{ran:?}");
}

#[test]
fn validate_names_a_root_package_manifest_whose_yaml_does_not_parse() {
    let root = authored_source_root("scope-manifest-syntax");
    std::fs::write(root.at.join("package.yml"), "package: [unclosed\n")
        .expect("the manifest writes");
    let ran = root.run(&["taxonomy", "validate"]);
    assert_names_the_unread_manifest(&ran, "while parsing a flow sequence");
}

#[test]
fn validate_names_a_root_package_manifest_that_is_not_a_mapping() {
    let root = authored_source_root("scope-manifest-sequence");
    std::fs::write(root.at.join("package.yml"), "- package: acme/x\n")
        .expect("the manifest writes");
    let ran = root.run(&["taxonomy", "validate"]);
    assert_names_the_unread_manifest(&ran, "not a mapping");
}

/// An unread manifest alone makes the run not valid (#1123, verify finding).
/// Beside the stub tree every scope pattern matches, so no refusal is there to
/// carry the exit code, and the manifest line is what does.
#[test]
fn validate_is_not_valid_for_an_unread_manifest_where_every_scope_pattern_matches() {
    let root = Root::new("scope-manifest-alone");
    std::fs::write(root.at.join("package.yml"), "- package: acme/x\n")
        .expect("the manifest writes");
    let ran = root.run(&["taxonomy", "validate"]);
    assert_eq!(ran.code, Some(1), "{ran:?}");
    assert!(ran.out.contains("is not valid"), "{ran:?}");
    assert_eq!(ran.err.matches("matches no entry").count(), 0, "{ran:?}");
    let named: Vec<&str> = ran
        .err
        .lines()
        .filter(|line| line.contains("package.yml"))
        .collect();
    assert_eq!(named.len(), 1, "{ran:?}");
    assert!(named[0].contains("not a mapping"), "{named:?}");
}

/// A `package.yml` that is there and is not a file is named too, and the path
/// the loader puts in its reason is not printed a second time (#1123, verify
/// findings).
#[test]
fn validate_names_a_root_package_manifest_that_is_a_directory() {
    let root = Root::new("scope-manifest-directory");
    std::fs::create_dir(root.at.join("package.yml")).expect("the directory is there");
    let ran = root.run(&["taxonomy", "validate"]);
    assert_eq!(ran.code, Some(1), "{ran:?}");
    assert!(ran.out.contains("is not valid"), "{ran:?}");
    let named: Vec<&str> = ran
        .err
        .lines()
        .filter(|line| line.contains("package.yml"))
        .collect();
    assert_eq!(named.len(), 1, "{ran:?}");
    assert_eq!(named[0].matches("package.yml").count(), 1, "{named:?}");
}
