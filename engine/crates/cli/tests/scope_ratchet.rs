// SPDX-License-Identifier: Apache-2.0
//! `headwater check --strict --change` fails on a file the change adds inside
//! the governed scope that no governance edge reaches, where the control of
//! `relation.scope.ungoverned` is at `posture: blocking` (#1573).
//!
//! The stub root copies this repository's overlay, which declares
//! `tools/**` in `anchors.code_path.scope` and promotes CT-REL-12 to
//! `blocking`. One decision governs `tools/governed.sh`. Each arm writes one
//! manifest, so the three directions of the gate differ in one line: an
//! ungoverned add fails, a governed add passes, and the same ungoverned add
//! passes once the overlay leaves the control at the package's advisory
//! posture.

use crate::common;
use common::Root;

/// The override line this repository's overlay carries.
const PROMOTED: &str = "  controls.CT-REL-12.posture: blocking\n";

/// One decision that governs `tools/governed.sh`, and its claim file, so that
/// no error of another rule stands in for the gate this file reads.
fn govern(at: &std::path::Path) {
    let id = "HW-DR-0002";
    let file = "0002-the-decision-that-governs-one-tool.md";
    let text = format!(
        "---\nid: {id}\ntitle: The decision that governs one tool\nstatus: \
         current\nstatus_since: 2026-08-01\nlast_verified: 2026-08-01\nsummary: One \
         decision that governs one tool.\nprovenance:\n  warrant: asserted\n  agency: \
         human\n  evidence_basis: unevidenced\nrelations:\n  governs:\n    - to: \
         tools/governed.sh\n---\n\n# The decision that governs one tool\n\n## Context\n\nA \
         fixture.\n\n## Decision\n\nIt governs one file.\n\n## Consequences\n\nThe check \
         reads it.\n"
    );
    std::fs::write(at.join("docs/decisions").join(file), text).expect("the decision writes");
    // A claim for every decision of the stub, its own included.
    let claims = at.join(".headwater/ids/decision_id");
    std::fs::create_dir_all(&claims).expect("the claim directory is made");
    for entry in std::fs::read_dir(at.join("docs/decisions")).expect("the shelf reads") {
        let path = entry.expect("the entry reads").path();
        let text = std::fs::read_to_string(&path).expect("the decision reads");
        let Some(id) = text.lines().find_map(|line| line.strip_prefix("id: ")) else {
            continue;
        };
        let name = path.file_name().expect("a file name").to_string_lossy();
        std::fs::write(claims.join(id), format!("docs/decisions/{name}\n"))
            .expect("the claim writes");
    }
}

/// The stub root with both tools on disk and the decision that governs one.
/// `advisory` sets CT-REL-12 back to the package's posture.
fn root(label: &str, advisory: bool) -> Root {
    Root::shaped(label, move |at| {
        std::fs::write(at.join("tools/governed.sh"), "echo governed\n").expect("a tool writes");
        std::fs::write(at.join("tools/ungoverned.sh"), "echo ungoverned\n").expect("a tool writes");
        govern(at);
        let file = at.join(".headwater/overlay.yml");
        let source = std::fs::read_to_string(&file).expect("the overlay reads");
        assert!(
            source.contains(PROMOTED),
            "this repository's overlay promotes CT-REL-12, and this case copies it"
        );
        if advisory {
            // The package's posture, stated: an empty `override` block is a
            // scalar the resolver refuses.
            let advised = source.replacen(PROMOTED, "  controls.CT-REL-12.posture: advisory\n", 1);
            std::fs::write(&file, advised).expect("the overlay writes");
        }
    })
}

/// A strict run over a change that adds the one path.
fn strict_over(root: &Root, added: &str) -> common::Ran {
    let manifest = root.at.join("change.manifest");
    std::fs::write(&manifest, format!("headwater change 1\nadded\t{added}\n"))
        .expect("the manifest writes");
    root.run(&[
        "check",
        "--strict",
        "--change",
        manifest.to_str().expect("a UTF-8 path"),
    ])
}

fn findings(out: &str) -> usize {
    out.matches("relation.scope.ungoverned (").count()
}

#[test]
fn a_strict_run_fails_on_an_ungoverned_add_when_the_control_blocks() {
    let root = root("scope-ratchet-blocking", false);
    let ran = strict_over(&root, "tools/ungoverned.sh");
    assert_eq!(ran.code, Some(1), "{}{}", ran.out, ran.err);
    assert_eq!(findings(&ran.out), 1, "{}", ran.out);
    assert!(ran.out.contains("blocked by CT-REL-12"), "{}", ran.out);
    assert!(
        ran.out.contains("`tools/**`"),
        "the pattern is named: {}",
        ran.out
    );
}

#[test]
fn a_strict_run_passes_a_governed_add() {
    let root = root("scope-ratchet-governed", false);
    let ran = strict_over(&root, "tools/governed.sh");
    assert_eq!(ran.code, Some(0), "{}{}", ran.out, ran.err);
    assert_eq!(findings(&ran.out), 0, "{}", ran.out);
}

#[test]
fn an_advisory_control_reports_the_add_and_passes_the_strict_gate() {
    let root = root("scope-ratchet-advisory", true);
    let ran = strict_over(&root, "tools/ungoverned.sh");
    assert_eq!(ran.code, Some(0), "{}{}", ran.out, ran.err);
    assert_eq!(
        findings(&ran.out),
        1,
        "the finding stands, at a warning: {}",
        ran.out
    );
}

/// The stub moved into `sub/` of a git repository whose top level is the
/// scratch root, with every file committed but `sub/tools/ungoverned.sh`, so
/// that `headwater change` names it `added` from the git top level (#2098).
/// The second value is a directory beside the repository for the manifest,
/// which `headwater change` refuses inside the tree it compares.
fn subfolder(label: &str) -> (Root, Scratch) {
    let root = root(label, false);
    let sub = root.at.join("sub");
    std::fs::create_dir(&sub).expect("the subfolder is made");
    for entry in std::fs::read_dir(&root.at).expect("the root reads") {
        let from = entry.expect("the entry reads").path();
        if from != sub {
            let to = sub.join(from.file_name().expect("a name"));
            std::fs::rename(&from, to).expect("the entry moves");
        }
    }
    let tool = sub.join("tools/ungoverned.sh");
    std::fs::remove_file(&tool).expect("the tool is set aside");
    // The skip list is read at the git top level and nowhere else, so it moves
    // up beside the new top, with each entry under `sub/` (HW-DR-0127).
    let moved = sub.join(".headwater/corpora.yml");
    let listed = std::fs::read_to_string(&moved).expect("the skip list reads");
    std::fs::remove_file(&moved).expect("the skip list is set aside");
    let prefixed = listed.replace("\n  - ", "\n  - sub/");
    assert_ne!(prefixed, listed, "the skip list names an entry");
    std::fs::create_dir_all(root.at.join(".headwater")).expect("the top directory is made");
    std::fs::write(root.at.join(".headwater/corpora.yml"), prefixed)
        .expect("the skip list writes at the top");
    git(&root, &["init", "-q"]);
    git(&root, &["add", "-A"]);
    git(
        &root,
        &[
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@t",
            "commit",
            "-qm",
            "base",
        ],
    );
    std::fs::write(&tool, "echo ungoverned\n").expect("the tool writes");
    let name = root.at.file_name().expect("a name").to_string_lossy();
    let out = Scratch(root.at.with_file_name(format!("{name}-out")));
    let _ = std::fs::remove_dir_all(&out.0);
    std::fs::create_dir_all(&out.0).expect("the out directory is made");
    (root, out)
}

/// A directory that removes itself, for the manifest `headwater change` writes.
struct Scratch(std::path::PathBuf);

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn git(root: &Root, arguments: &[&str]) {
    let mut command = std::process::Command::new("git");
    common::fence(&mut command, &root.at);
    let status = command
        .arg("-C")
        .arg(&root.at)
        .args(arguments)
        .status()
        .expect("git runs");
    assert!(status.success(), "git {arguments:?}");
}

/// The binary with `--root <outer>/sub`, fenced at the outer repository's
/// parent so that git finds the outer repository and nothing above it.
fn in_sub(root: &Root, arguments: &[&str]) -> common::Ran {
    let output = root
        .command()
        .args(arguments)
        .arg("--root")
        .arg(root.at.join("sub"))
        .output()
        .expect("the binary runs");
    common::Ran {
        code: output.status.code(),
        out: String::from_utf8_lossy(&output.stdout).into_owned(),
        err: String::from_utf8_lossy(&output.stderr).into_owned(),
    }
}

/// A strict run from the subfolder over the manifest at `manifest`.
fn strict_in_sub(root: &Root, manifest: &std::path::Path) -> common::Ran {
    let manifest = manifest.to_str().expect("a UTF-8 path");
    in_sub(root, &["check", "--strict", "--change", manifest])
}

#[test]
fn a_subfolder_root_raises_the_ungoverned_add_from_the_manifest_headwater_change_wrote() {
    let (root, out) = subfolder("scope-ratchet-subfolder");
    let dir = out.0.join("change");
    let made = in_sub(
        &root,
        &["change", "HEAD", dir.to_str().expect("a UTF-8 path")],
    );
    assert_eq!(made.code, Some(0), "{}{}", made.out, made.err);
    let manifest = dir.join("manifest");
    let text = std::fs::read_to_string(&manifest).expect("the manifest reads");
    assert!(
        text.lines()
            .any(|line| line == "added\tsub/tools/ungoverned.sh"),
        "headwater change writes from the git top level: {text}"
    );
    let ran = strict_in_sub(&root, &manifest);
    assert_eq!(ran.code, Some(1), "{}{}", ran.out, ran.err);
    assert_eq!(findings(&ran.out), 1, "{}", ran.out);
    assert!(ran.out.contains("tools/ungoverned.sh"), "{}", ran.out);
    assert!(ran.out.contains("`tools/**`"), "{}", ran.out);
}

/// A path outside the root is named as the manifest wrote it and reaches no
/// rule, even where it would match a scope pattern read from the root:
/// `tools/outside.sh` at the git top level is not `tools/**` of the corpus.
#[test]
fn a_path_outside_the_subfolder_root_is_named_and_reaches_no_rule() {
    let (root, out) = subfolder("scope-ratchet-outside");
    let manifest = out.0.join("manifest");
    std::fs::write(
        &manifest,
        "headwater change 1\nadded\tother/x.sh\nadded\ttools/outside.sh\n\
         added\tsub/tools/ungoverned.sh\n",
    )
    .expect("the manifest writes");
    // The corpus holds an ungoverned `tools/outside.sh` of its own, which the
    // manifest's top-level `tools/outside.sh` is not.
    std::fs::write(root.at.join("sub/tools/outside.sh"), "echo inside\n").expect("a tool writes");
    let ran = strict_in_sub(&root, &manifest);
    // One finding, for `sub/tools/ungoverned.sh`: a second would be
    // `tools/outside.sh` read as the corpus's own `tools/outside.sh`.
    assert_eq!(ran.code, Some(1), "{}{}", ran.out, ran.err);
    assert_eq!(findings(&ran.out), 1, "{}", ran.out);
    assert!(ran.out.contains("other/x.sh"), "{}", ran.out);
    assert!(ran.out.contains("tools/outside.sh"), "{}", ran.out);
}

/// A path outside the root and a corpus path that no row holds can spell the
/// same once the root prefix is stripped: `sub/docs/ghost.md` is the corpus's
/// `docs/ghost.md`, and the manifest's top-level `docs/ghost.md` is not. Each
/// format reports the outside path under its own heading or member, so a
/// reader can tell the two apart (#2112).
#[test]
fn a_path_outside_the_subfolder_root_that_spells_like_a_corpus_path_is_reported_apart() {
    let (root, out) = subfolder("scope-ratchet-outside-apart");
    let manifest = out.0.join("manifest");
    std::fs::write(
        &manifest,
        "headwater change 1\nverified\tsub/docs/ghost.md\nadded\tdocs/ghost.md\n",
    )
    .expect("the manifest writes");
    let path = manifest.to_str().expect("a UTF-8 path");
    let ran = in_sub(&root, &["check", "--format", "json", "--change", path]);
    assert_ne!(ran.code, Some(2), "{}{}", ran.out, ran.err);
    let steps =
        |names: &[&str]| -> Vec<String> { names.iter().map(|n| (*n).to_string()).collect() };
    let field = |names: &[&str]| headwater_yaml::json::field(&ran.out, &steps(names));
    let count = |names: &[&str]| headwater_yaml::json::count(&ran.out, &steps(names));
    assert_eq!(count(&["change", "unmatched"]), Some(1), "{}", ran.out);
    assert_eq!(
        field(&["change", "unmatched", "0"]).as_deref(),
        Some("docs/ghost.md")
    );
    assert_eq!(count(&["change", "outside"]), Some(1), "{}", ran.out);
    assert_eq!(
        field(&["change", "outside", "0"]).as_deref(),
        Some("docs/ghost.md")
    );
    let number = |name: &str| -> usize {
        field(&["change", name])
            .unwrap_or_else(|| panic!("change.{name} is present: {}", ran.out))
            .parse()
            .expect("a count")
    };
    assert_eq!(number("documents"), 2, "{}", ran.out);
    let sum = number("added")
        + number("carried")
        + number("unreadable")
        + number("verified_alone")
        + count(&["change", "unmatched"]).unwrap_or(0)
        + count(&["change", "outside"]).unwrap_or(0);
    assert_eq!(sum, number("documents"), "{}", ran.out);
    // The text form names the outside path under its own heading, below the
    // unmatched block, and each block names `docs/ghost.md` once.
    let text = in_sub(&root, &["check", "--change", path]);
    assert_ne!(text.code, Some(2), "{}{}", text.out, text.err);
    let unmatched = text
        .out
        .find("named no row")
        .unwrap_or_else(|| panic!("the unmatched block prints: {}", text.out));
    // The census block also says "outside the corpus root", so the heading
    // is the comma form, searched for below the unmatched block.
    let outside = text.out[unmatched..]
        .find("outside the corpus root, as the manifest wrote them")
        .map(|at| unmatched + at)
        .unwrap_or_else(|| panic!("the outside heading prints: {}", text.out));
    assert_eq!(
        text.out[unmatched..outside]
            .matches("docs/ghost.md")
            .count(),
        1,
        "{}",
        text.out
    );
    assert_eq!(
        text.out[outside..].matches("docs/ghost.md").count(),
        1,
        "{}",
        text.out
    );
}

/// Each format writes the paths outside the root in path order, whatever
/// order the manifest wrote them in, and once each (#2112). The manifest names
/// four outside paths out of order, one of them twice, and one on a `verified`
/// line alone that sorts before every `added` path. The engine reads the
/// entries before the `verified` lines, so a report that wrote the paths as
/// read, reversed, unsorted or with the repeat would differ here.
#[test]
fn the_paths_outside_the_subfolder_root_are_written_in_path_order_in_every_format() {
    let (root, out) = subfolder("scope-ratchet-outside-order");
    let manifest = out.0.join("manifest");
    std::fs::write(
        &manifest,
        "headwater change 1\nadded\tzeta/z.md\nadded\talpha/a.md\nverified\tzeta/z.md\n\
         added\tmid/m.md\nverified\taaa/v.md\n",
    )
    .expect("the manifest writes");
    let path = manifest.to_str().expect("a UTF-8 path");
    let ordered = ["aaa/v.md", "alpha/a.md", "mid/m.md", "zeta/z.md"];
    // JSON: the member holds the four paths in path order.
    let ran = in_sub(&root, &["check", "--format", "json", "--change", path]);
    assert_ne!(ran.code, Some(2), "{}{}", ran.out, ran.err);
    let steps =
        |names: &[&str]| -> Vec<String> { names.iter().map(|n| (*n).to_string()).collect() };
    let outside: Vec<String> = (0..ordered.len())
        .map(|at| {
            let index = at.to_string();
            headwater_yaml::json::field(&ran.out, &steps(&["change", "outside", &index]))
                .unwrap_or_else(|| panic!("change.outside[{at}] is present: {}", ran.out))
        })
        .collect();
    assert_eq!(outside, ordered, "{}", ran.out);
    assert_eq!(
        headwater_yaml::json::count(&ran.out, &steps(&["change", "outside"])),
        Some(ordered.len()),
        "{}",
        ran.out
    );
    // Text and Markdown: below the heading of the outside block, each path
    // appears once, in path order.
    for (format, heading) in [
        (
            "text",
            "outside the corpus root, as the manifest wrote them",
        ),
        (
            "markdown",
            "outside the corpus root, as the manifest wrote them",
        ),
    ] {
        let ran = in_sub(&root, &["check", "--format", format, "--change", path]);
        assert_ne!(ran.code, Some(2), "{}{}", ran.out, ran.err);
        let block = ran
            .out
            .find(heading)
            .map(|at| &ran.out[at..])
            .unwrap_or_else(|| panic!("the {format} report has an outside block: {}", ran.out));
        let at: Vec<usize> = ordered
            .iter()
            .map(|one| {
                assert_eq!(block.matches(one).count(), 1, "{format}: {block}");
                block.find(one).expect("counted above")
            })
            .collect();
        assert!(
            at.windows(2).all(|pair| pair[0] < pair[1]),
            "{format}: {block}"
        );
    }
}

/// The passing direction of the gate under a subfolder root: the governed
/// tool, named from the git top level, raises nothing.
#[test]
fn a_subfolder_root_passes_a_governed_add() {
    let (root, out) = subfolder("scope-ratchet-subfolder-governed");
    let manifest = out.0.join("manifest");
    std::fs::write(
        &manifest,
        "headwater change 1\nadded\tsub/tools/governed.sh\n",
    )
    .expect("the manifest writes");
    let ran = strict_in_sub(&root, &manifest);
    assert_eq!(ran.code, Some(0), "{}{}", ran.out, ran.err);
    assert_eq!(findings(&ran.out), 0, "{}", ran.out);
    assert!(!ran.out.contains("sub/tools/governed.sh"), "{}", ran.out);
}
