// SPDX-License-Identifier: Apache-2.0
//! What `check --fix` writes after a folder move of claimed documents (#2383).
//!
//! # The defect this target exists for
//!
//! An adopter moved a folder of decision records one level down. Every claim
//! of the identifier store still named the old path, and every relative link
//! to a moved record, and every relative link out of one, was dead. `check
//! --fix` wrote none of it: `identifier.claim.stale` and
//! `link.path.unresolved` carried no patch, so the adopter repaired hundreds of
//! links by hand with `sed`.
//!
//! The claim store is the evidence. A claim for identifier N names the old
//! path P, nothing stands at P, and the one document that holds N stands at Q
//! with the same file name in another directory. Then the document moved from
//! P to Q, and two things follow with no judgment in them: the claim names Q,
//! and a link that named P names Q.
//!
//! # Why these cases drive the binary
//!
//! The claim is about the bytes of files after one run of the verb, on the
//! terms `bound_facet.rs` states. Each case assembles a scratch repository from
//! this repository's taxonomy, writes process decisions onto
//! `docs/process/decisions/**`, whose scheme reconciles first and so takes a
//! claim, and runs the built binary over the result.

use std::path::{Path, PathBuf};
use std::process::Command;

fn repository() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../..")
        .canonicalize()
        .expect("the repository root resolves")
}

/// A scratch repository holding this repository's taxonomy, and nothing else.
struct Root {
    at: PathBuf,
}

impl Root {
    fn new(label: &str) -> Root {
        let at = std::env::temp_dir().join(format!(
            "headwater-cli-fix-moved-{}-{label}",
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
        for file in ["taxonomy.yml", "overlay.yml"] {
            std::fs::copy(
                repository.join(".headwater").join(file),
                declarations.join(file),
            )
            .expect("the declaration copies");
        }
        // The stubs `bound_facet.rs` writes, for the reason it gives.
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
            .expect("the directory is there");
        std::fs::write(to, text).expect("the file writes");
    }

    fn read(&self, path: &str) -> String {
        std::fs::read_to_string(self.at.join(path)).expect("the file reads")
    }

    fn claim(&self, id: &str, claimant: &str) {
        self.write(
            &format!(".headwater/ids/process_decision_id/{id}"),
            &format!("{claimant}\n"),
        );
    }

    fn claimant(&self, id: &str) -> String {
        self.read(&format!(".headwater/ids/process_decision_id/{id}"))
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

    fn fix(&self, more: &[&str]) -> Ran {
        let mut arguments = vec!["check", "--fix", "--no-cache"];
        arguments.extend_from_slice(more);
        self.run(&arguments)
    }
}

impl Drop for Root {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.at);
    }
}

/// The two streams held apart, on `bound_facet.rs`'s terms.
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

const STALE: &str = "identifier.claim.stale";
const UNRESOLVED: &str = "link.path.unresolved";

const SHELF: &str = "docs/process/decisions";

/// A complete process decision with the identifier `HW-PD-<seq>` and `body`
/// under its `Context` heading.
fn record(seq: &str, body: &str) -> String {
    format!(
        "---\nid: HW-PD-{seq}\nstatus: current\nstatus_since: 2026-12-01\nsummary: \"Decision {seq} of the fixture.\"\nlast_verified: 2026-12-01\ntitle: \"Decision {seq}\"\nprovenance:\n  warrant: asserted\n  agency: agent\n  drafted_by: claude-opus-5-5\n  activity: draft\n  evidence_basis: evidenced\n---\n\n# Decision {seq}\n\n## Context\n\n{body}\n\n## Decision\n\nThe fixture decides this.\n\n## Consequences\n\nNothing follows from it.\n"
    )
}

/// The citing record before the move: every form a link to `0001-one.md`
/// takes, a link in a code span and in a block quote, and a link to the record
/// the case reuses.
const CITING: &str = "Inline [HW-PD-0001](0001-one.md), dotted [one](./0001-one.md), with a fragment [one](0001-one.md#context), with a title [one](0001-one.md \"the first\"), by reference [one][first], as an image ![one][first], rooted [one](/docs/process/decisions/0001-one.md), and angled [two](<0002-two.md>).\n\nIn code `[one](0001-one.md)` the path is not a link.\n\n> A quote of [one](0001-one.md) belongs to another author.\n\n[first]: 0001-one.md";

/// The same record after the fix, written out rather than derived, so that a
/// writer that changed a byte it should not have is caught by the comparison.
/// The quoted link and the code span stand as they were.
const CITING_FIXED: &str = "Inline [HW-PD-0001](old/0001-one.md), dotted [one](./old/0001-one.md), with a fragment [one](old/0001-one.md#context), with a title [one](old/0001-one.md \"the first\"), by reference [one][first], as an image ![one][first], rooted [one](/docs/process/decisions/old/0001-one.md), and angled [two](<old/0002-two.md>).\n\nIn code `[one](0001-one.md)` the path is not a link.\n\n> A quote of [one](0001-one.md) belongs to another author.\n\n[first]: old/0001-one.md";

/// The first moved record: a link to the other moved record, which still
/// resolves after the move, a link out to the citing record and a link out of
/// the corpus root, both dead after the move.
const ONE: &str =
    "It cites [two](0002-two.md), [three](0003-three.md) and [the readme](../../../README.md).";
const ONE_FIXED: &str = "It cites [two](0002-two.md), [three](../0003-three.md) and [the readme](../../../../README.md).";

/// The second moved record: a link back to the first.
const TWO: &str = "It cites [one](0001-one.md).";

/// A citing record with CRLF line ends.
const FOUR: &str = "It cites [two](0002-two.md) and [one](0001-one.md).";
const FOUR_FIXED: &str = "It cites [two](old/0002-two.md) and [one](old/0001-one.md).";

fn crlf(text: &str) -> String {
    text.replace('\n', "\r\n")
}

/// The decisive case. Two claimed records moved one level down with their file
/// names kept, so the claim store proves each move. One run of `--fix`
/// re-points both claims and rewrites every link the move killed, in the
/// form its author wrote it, and leaves only the reuse case: a record deleted
/// and its number written by hand onto another file name, which no claim
/// proves moved.
#[test]
fn a_folder_move_is_fixed_in_one_run_and_a_reuse_is_left() {
    let root = Root::new("decisive");
    let old = |name: &str| format!("{SHELF}/{name}");
    let new = |name: &str| format!("{SHELF}/old/{name}");
    // The moved records stand at their new paths, and their claims still name
    // the old ones.
    root.write(&new("0001-one.md"), &record("0001", ONE));
    root.claim("HW-PD-0001", &old("0001-one.md"));
    root.write(&new("0002-two.md"), &record("0002", TWO));
    root.claim("HW-PD-0002", &old("0002-two.md"));
    // The citing record and its CRLF sibling did not move.
    root.write(
        &old("0003-three.md"),
        &record(
            "0003",
            &format!("{CITING}\n\nThe reused record was [five](0005-five.md)."),
        ),
    );
    root.claim("HW-PD-0003", &old("0003-three.md"));
    root.write(&old("0004-four.md"), &crlf(&record("0004", FOUR)));
    root.claim("HW-PD-0004", &old("0004-four.md"));
    // The reuse case: `0005-five.md` was deleted, and its number was written by
    // hand onto another file in the same folder.
    root.write(&old("0005-other.md"), &record("0005", "A record by hand."));
    root.claim("HW-PD-0005", &old("0005-five.md"));
    // A moved record that never had a claim. It takes one at its new path from
    // `identifier.claim.missing`, and no claim moves for it.
    root.write(
        &new("0006-six.md"),
        &record("0006", "Nothing cites this one."),
    );

    let before = root.strict();
    assert_eq!(
        before.of(STALE).len(),
        3,
        "three claims name a path where nothing stands\n{}",
        before.out
    );

    let fixed = root.fix(&[]);
    assert_eq!(
        root.claimant("HW-PD-0001"),
        format!("{}\n", new("0001-one.md")),
        "the claim of a moved record names its new path\n{}",
        fixed.err
    );
    assert_eq!(
        root.claimant("HW-PD-0002"),
        format!("{}\n", new("0002-two.md"))
    );
    assert_eq!(
        root.claimant("HW-PD-0005"),
        format!("{}\n", old("0005-five.md")),
        "a claim no move proves stays as it was"
    );
    assert_eq!(
        root.claimant("HW-PD-0006"),
        format!("{}\n", new("0006-six.md")),
        "a moved record with no claim takes one at the path it stands at"
    );
    assert_eq!(
        root.read(&old("0003-three.md")),
        record(
            "0003",
            &format!("{CITING_FIXED}\n\nThe reused record was [five](0005-five.md)."),
        ),
        "every link to a moved record names its new path, in its own form"
    );
    assert_eq!(
        root.read(&new("0001-one.md")),
        record("0001", ONE_FIXED),
        "every link out of a moved record names the file it named before the move"
    );
    assert_eq!(
        root.read(&new("0002-two.md")),
        record("0002", TWO),
        "a link between two records that moved together still resolves, and is not touched"
    );
    assert_eq!(
        root.read(&old("0004-four.md")),
        crlf(&record("0004", FOUR_FIXED)),
        "a CRLF citing file keeps every CRLF"
    );

    let after = root.strict();
    let stale = after.of(STALE);
    let unresolved = after.of(UNRESOLVED);
    assert_eq!(
        (stale.len(), unresolved.len()),
        (1, 1),
        "only the reuse case is left\n{}",
        after.out
    );
    assert!(stale[0].contains("0005-five.md"), "{stale:?}");
    // And nothing else: the one error left is the reuse case's dead link.
    assert!(
        after.out.contains("1 ✗ error"),
        "the reuse case's link is the only error\n{}",
        after.out
    );
    assert!(unresolved[0].contains("0005-five.md"), "{unresolved:?}");

    // A second run writes nothing.
    let snapshot = |root: &Root| {
        [
            old("0003-three.md"),
            old("0004-four.md"),
            new("0001-one.md"),
            new("0002-two.md"),
        ]
        .map(|path| root.read(&path))
    };
    let first = snapshot(&root);
    let again = root.fix(&[]);
    assert_eq!(
        snapshot(&root),
        first,
        "a second fix writes nothing\n{}",
        again.err
    );
    assert!(
        !again.err.contains("headwater: fixed"),
        "a second fix reports no file fixed\n{}",
        again.err
    );
}

/// A claim waits for its links. A `--path` filter that admits the moved
/// record and not the record that links to it holds the link back, so the
/// claim does not move, and standard error says why. A run with no filter
/// then re-points the claim and rewrites the link together.
#[test]
fn a_claim_waits_for_a_link_that_a_path_filter_held_back() {
    let root = Root::new("waits");
    let old = format!("{SHELF}/0001-one.md");
    let new = format!("{SHELF}/old/0001-one.md");
    root.write(&new, &record("0001", "Nothing here links."));
    root.claim("HW-PD-0001", &old);
    let citing = format!("{SHELF}/0003-three.md");
    root.write(&citing, &record("0003", "It cites [one](0001-one.md)."));
    root.claim("HW-PD-0003", &citing);

    let filtered = root.fix(&["--path", &new]);
    assert_eq!(
        root.claimant("HW-PD-0001"),
        format!("{old}\n"),
        "the claim does not move while its link is held back\n{}",
        filtered.err
    );
    assert!(
        filtered
            .err
            .contains(".headwater/ids/process_decision_id/HW-PD-0001 still names")
            && filtered.err.contains("held back by `--path`"),
        "standard error says why the claim waits\n{}",
        filtered.err
    );
    assert_eq!(
        root.read(&citing),
        record("0003", "It cites [one](0001-one.md)."),
        "the held link is not written"
    );

    let whole = root.fix(&[]);
    assert_eq!(
        root.claimant("HW-PD-0001"),
        format!("{new}\n"),
        "{}",
        whole.err
    );
    assert_eq!(
        root.read(&citing),
        record("0003", "It cites [one](old/0001-one.md)."),
        "{}",
        whole.err
    );
    let after = root.strict();
    assert_eq!(after.code, Some(0), "a strict run is green\n{}", after.out);
}

/// A claim waits for a link that got no patch (#2526). The query makes the
/// rewrite a judgment, so `link.path.unresolved` offers nothing, and the claim
/// is the one record of where the link should go. The claim stays, one line
/// names the link, and the claim moves once a person has repaired the link.
#[test]
fn a_claim_waits_for_a_link_that_got_no_patch() {
    let root = Root::new("no-patch");
    let old = format!("{SHELF}/0001-one.md");
    let new = format!("{SHELF}/old/0001-one.md");
    root.write(&new, &record("0001", "Nothing here links."));
    root.claim("HW-PD-0001", &old);
    let citing = format!("{SHELF}/0003-three.md");
    let queried = record("0003", "It cites [one](0001-one.md?plain=1).");
    root.write(&citing, &queried);
    root.claim("HW-PD-0003", &citing);

    // Twice, because the evidence has to outlive the first run. The filter of
    // the third run leaves the link outside it, and the claim still waits.
    for more in [&[][..], &[], &["--path", new.as_str()]] {
        let fixed = root.fix(more);
        assert_eq!(
            root.claimant("HW-PD-0001"),
            format!("{old}\n"),
            "the claim does not move while its link is dead\n{}",
            fixed.err
        );
        let lines: Vec<&str> = fixed
            .err
            .lines()
            .filter(|line| line.contains("0001-one.md?plain=1"))
            .collect();
        let [line] = lines[..] else {
            panic!("one line names the link\n{}", fixed.err);
        };
        assert!(
            line.contains(&format!("{citing}:20"))
                && line.contains(".headwater/ids/process_decision_id/HW-PD-0001")
                && line.contains("by hand")
                && !line.contains("--path"),
            "{line}"
        );
        assert_eq!(root.read(&citing), queried, "the link is not written");
    }

    root.write(
        &citing,
        &record("0003", "It cites [one](old/0001-one.md?plain=1)."),
    );
    let repaired = root.fix(&[]);
    assert_eq!(
        root.claimant("HW-PD-0001"),
        format!("{new}\n"),
        "{}",
        repaired.err
    );
    let after = root.strict();
    assert_eq!(after.code, Some(0), "a strict run is green\n{}", after.out);
}

/// The generated index of a shelf, as the census reads one.
const INDEX: &str = "<!-- headwater:generated shelf_index. Do not edit. -->\n\n# Decisions\n";

/// The process decisions after the shelf moved to `docs/process/adr/**`: two
/// claimed records and the generated index at the new root, and both claims at
/// the old one.
fn moved_shelf(label: &str) -> Root {
    let root = Root::new(label);
    let overlay = root.read(".headwater/overlay.yml");
    let edited = overlay.replace(
        "    path: docs/process/decisions/**\n",
        "    path: docs/process/adr/**\n",
    );
    assert_ne!(overlay, edited, "the shelf declares its path");
    root.write(".headwater/overlay.yml", &edited);
    let resolved = root.run(&["taxonomy", "resolve"]);
    assert_eq!(resolved.code, Some(0), "{}{}", resolved.out, resolved.err);
    root.write("docs/process/adr/README.md", INDEX);
    for (seq, name) in [("0001", "0001-one.md"), ("0002", "0002-two.md")] {
        root.write(
            &format!("docs/process/adr/{name}"),
            &record(seq, "Nothing here links."),
        );
        root.claim(&format!("HW-PD-{seq}"), &format!("{SHELF}/{name}"));
    }
    root
}

/// A document on another shelf, one level beside the moved one.
const GUIDE: &str = "docs/process/how-to/a-guide.md";

fn guide(body: &str) -> String {
    format!(
        "---\nid: HW-PHOW-a-guide\nstatus: current\nstatus_since: 2026-12-01\nsummary: \"A guide of the fixture.\"\nlast_verified: 2026-12-01\ntitle: \"A guide\"\n---\n\n# A guide\n\n{body}\n"
    )
}

/// A shelf move takes the links to its generated index (#2526). The index has
/// no claim, and every claimed record of the shelf went from one root to the
/// shelf's root, so the index went with them.
#[test]
fn a_shelf_move_rewrites_a_link_to_the_generated_index() {
    let root = moved_shelf("index");
    root.write(
        GUIDE,
        &guide("See [all](../decisions/README.md#decisions) and [one](../decisions/0001-one.md)."),
    );
    let before = root.strict();
    assert_eq!(before.of(UNRESOLVED).len(), 2, "{}", before.out);

    let fixed = root.fix(&[]);
    assert_eq!(
        root.read(GUIDE),
        guide("See [all](../adr/README.md#decisions) and [one](../adr/0001-one.md)."),
        "{}",
        fixed.err
    );
    assert_eq!(
        root.claimant("HW-PD-0001"),
        "docs/process/adr/0001-one.md\n"
    );
    assert_eq!(
        root.claimant("HW-PD-0002"),
        "docs/process/adr/0002-two.md\n"
    );
    assert_eq!(root.read("docs/process/adr/README.md"), INDEX);
    let after = root.strict();
    assert_eq!(after.of(UNRESOLVED).len(), 0, "{}", after.out);
    let again = root.fix(&[]);
    assert!(!again.err.contains("headwater: fixed"), "{}", again.err);
}

/// A split into a folder that no shelf holds (#2526). The archived record is
/// no typed document there, so only its claim says that it left the old root.
/// The link to the index stays as its author wrote it, and so does that claim.
/// The records that went to the shelf each prove their own move, so their
/// claims and the links to them follow.
#[test]
fn a_split_into_a_folder_on_no_shelf_leaves_the_link_to_the_index() {
    let root = moved_shelf("index-split");
    root.write(
        "docs/process/old-decisions/0003-three.md",
        &record("0003", "This one was archived."),
    );
    root.claim("HW-PD-0003", &format!("{SHELF}/0003-three.md"));
    root.write(
        GUIDE,
        &guide("See [all](../decisions/README.md) and [one](../decisions/0001-one.md)."),
    );

    // Twice, because the first run moves the claims that it can prove.
    for _ in 0..2 {
        let fixed = root.fix(&[]);
        assert_eq!(
            root.read(GUIDE),
            guide("See [all](../decisions/README.md) and [one](../adr/0001-one.md)."),
            "{}",
            fixed.err
        );
        assert_eq!(
            root.claimant("HW-PD-0003"),
            format!("{SHELF}/0003-three.md\n")
        );
        assert_eq!(
            root.claimant("HW-PD-0001"),
            "docs/process/adr/0001-one.md\n"
        );
    }
    let after = root.strict();
    assert_eq!(after.of(UNRESOLVED).len(), 1, "{}", after.out);
}

/// The proof of an index move is all the claims of the shelf, so a link to the
/// index that did not land holds every one of them, and it holds the claim of
/// a record that has none yet: a claim made at the new path reads as a record
/// that did not move. One line says so, and not one line for each claim.
#[test]
fn a_link_to_the_index_that_did_not_land_holds_every_claim_of_the_shelf() {
    let root = moved_shelf("index-waits");
    root.write(
        "docs/process/adr/0003-three.md",
        &record("0003", "This one never had a claim."),
    );
    let held = |fixed: &Ran, named: &str| {
        for (seq, name) in [("0001", "0001-one.md"), ("0002", "0002-two.md")] {
            assert_eq!(
                root.claimant(&format!("HW-PD-{seq}")),
                format!("{SHELF}/{name}\n"),
                "{}",
                fixed.err
            );
        }
        assert!(
            !root
                .at
                .join(".headwater/ids/process_decision_id/HW-PD-0003")
                .exists(),
            "{}",
            fixed.err
        );
        let waiting: Vec<&str> = fixed
            .err
            .lines()
            .filter(|line| line.contains("3 claims"))
            .collect();
        assert_eq!(waiting.len(), 1, "one line for the link\n{}", fixed.err);
        assert!(waiting[0].contains(named), "{}", waiting[0]);
        assert!(waiting[0].contains(GUIDE), "{}", waiting[0]);
    };

    // The link gets no patch.
    root.write(GUIDE, &guide("See [all](../decisions/README.md?plain=1)."));
    held(&root.fix(&[]), "../decisions/README.md?plain=1");
    // The link has a patch, and the filter holds it back.
    root.write(GUIDE, &guide("See [all](../decisions/README.md)."));
    held(
        &root.fix(&["--path", "docs/process/adr/**"]),
        "held back by `--path`",
    );

    let whole = root.fix(&[]);
    assert_eq!(
        root.read(GUIDE),
        guide("See [all](../adr/README.md)."),
        "{}",
        whole.err
    );
    for (seq, name) in [
        ("0001", "0001-one.md"),
        ("0002", "0002-two.md"),
        ("0003", "0003-three.md"),
    ] {
        assert_eq!(
            root.claimant(&format!("HW-PD-{seq}")),
            format!("docs/process/adr/{name}\n"),
            "{}",
            whole.err
        );
    }
}

/// A suppressed link holds no claim. Its author asked for the text to stand,
/// so a claim that waited for it would wait for ever.
#[test]
fn a_suppressed_link_holds_no_claim() {
    let root = Root::new("suppressed");
    let new = format!("{SHELF}/old/0001-one.md");
    root.write(&new, &record("0001", "Nothing here links."));
    root.claim("HW-PD-0001", &format!("{SHELF}/0001-one.md"));
    let citing = format!("{SHELF}/0003-three.md");
    root.write(
        &citing,
        &record(
            "0003",
            "It cites [one](0001-one.md?plain=1). <!-- headwater allow=link.path.unresolved scope=block until=2030-12-31 reason=accepted_deviation note=a fixture -->",
        ),
    );
    root.claim("HW-PD-0003", &citing);

    let fixed = root.fix(&[]);
    assert_eq!(
        root.claimant("HW-PD-0001"),
        format!("{new}\n"),
        "{}",
        fixed.err
    );
    assert!(!fixed.err.contains("by hand"), "{}", fixed.err);
}
