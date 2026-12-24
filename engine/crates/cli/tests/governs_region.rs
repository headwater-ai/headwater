// SPDX-License-Identifier: Apache-2.0
//! A `governs` edge can end at a region of a file that the engine's own
//! `headwater:region` and `headwater:endregion` markers bound, and its digest
//! covers that region and nothing else (#2102, HW-DR-0126).
//!
//! Every case starts from one tree: the stub root, one governed file
//! `tools/f.sh` with the regions `a` and `b` and lines outside both, and three
//! decisions. A governs `tools/f.sh#a`, B governs `tools/f.sh#b`, and C
//! governs the whole file. `check --fix --baseline` stamps all three.
//!
//! The decisive pair is an edit inside `a`, which makes A and C suspect and
//! leaves B clean, and an edit outside both regions, which makes C alone
//! suspect. The contract case computes A's stamp by hand from the manifest
//! form `docs/interfaces/headwater-check.md` states, and holds `--fix` to it.

use crate::common;
use common::Root;

/// The decisions, in the order A, B, C.
const A: &str = "docs/decisions/0002-the-decision-that-governs-region-a.md";
const B: &str = "docs/decisions/0003-the-decision-that-governs-region-b.md";
const C: &str = "docs/decisions/0004-the-decision-that-governs-the-whole-file.md";

/// The governed file. Region `a` is the one line `echo in a`, and region `b`
/// is the one line `echo in b`.
const FILE: &str = "#!/bin/sh\necho top\n# headwater:region a\necho in a\n# headwater:endregion a\necho middle\n# headwater:region b\necho in b\n# headwater:endregion b\necho bottom\n";

/// The override that promotes CT-REL-6, as an adopter writes it.
const PROMOTE: &str = "  controls.CT-REL-6.posture: blocking\n";

/// The `add` that makes CT-REL-6 spare a white-space-only change.
const SPARE: &str = "  controls.CT-REL-6.spares: [white_space]\n";

/// One decision that governs `target`.
fn decision(id: &str, title: &str, target: &str) -> String {
    format!(
        "---\nid: {id}\ntitle: {title}\nstatus: current\nstatus_since: 2026-08-01\n\
         last_verified: 2026-08-01\nsummary: One decision that governs part of a tool.\n\
         provenance:\n  warrant: asserted\n  agency: human\n  evidence_basis: unevidenced\n\
         relations:\n  governs:\n    - to: {target}\n---\n\n# {title}\n\n## Context\n\nA \
         fixture.\n\n## Decision\n\nIt governs a tool.\n\n## Consequences\n\nThe check reads \
         it.\n"
    )
}

/// The stub root with the three decisions over `targets` (A, B, C in order),
/// `file` at `tools/f.sh`, and, where `promote` is set, CT-REL-6 promoted with
/// `spare` added to the overlay. Nothing is stamped.
fn unstamped(
    label: &str,
    targets: [&'static str; 3],
    file: &'static str,
    promote: bool,
    spare: &'static str,
) -> Root {
    Root::shaped(label, move |at| {
        let claims = at.join(".headwater/ids/decision_id");
        std::fs::create_dir_all(&claims).expect("the claim directory is made");
        let titles = [
            "The decision that governs region a",
            "The decision that governs region b",
            "The decision that governs the whole file",
        ];
        for (index, path) in [A, B, C].into_iter().enumerate() {
            let id = format!("HW-DR-000{}", index + 2);
            std::fs::write(at.join(path), decision(&id, titles[index], targets[index]))
                .expect("the decision writes");
            // The claim file, so that `identifier.claim.missing`, an error,
            // does not stand in for the finding a case reads.
            std::fs::write(claims.join(&id), format!("{path}\n")).expect("the claim writes");
        }
        std::fs::create_dir_all(at.join("tools")).expect("the tools directory is made");
        std::fs::write(at.join("tools/f.sh"), file).expect("the tool writes");
        if promote {
            let overlay = at.join(".headwater/overlay.yml");
            let source = std::fs::read_to_string(&overlay).expect("the overlay reads");
            let source = source.replacen("\nadd:\n", &format!("\nadd:\n{spare}"), 1);
            std::fs::write(&overlay, with_override(&source, PROMOTE)).expect("the overlay writes");
        }
    })
}

/// [`unstamped`] with the standard targets and file, stamped by
/// `check --fix --baseline`.
fn root(label: &str, promote: bool, spare: &'static str) -> Root {
    let root = unstamped(
        label,
        ["tools/f.sh#a", "tools/f.sh#b", "tools/f.sh"],
        FILE,
        promote,
        spare,
    );
    let stamped = root.run(&["check", "--fix", "--baseline"]);
    assert_eq!(stamped.code, Some(0), "{}{}", stamped.out, stamped.err);
    for path in [A, B, C] {
        assert!(
            stamp(&root, path).is_some(),
            "{path} has no stamp\n{}",
            stamped.out
        );
    }
    root
}

/// The `verified_revision` the decision at `path` records.
fn stamp(root: &Root, path: &str) -> Option<String> {
    let text = std::fs::read_to_string(root.at.join(path)).expect("the decision reads");
    text.lines()
        .find_map(|line| line.trim().strip_prefix("verified_revision: "))
        .map(str::to_string)
}

/// The finding records of a text report, each joined onto one line with its
/// wrapping taken out, so that a phrase the report wrapped still matches.
fn findings(out: &str) -> Vec<String> {
    let mut blocks: Vec<String> = Vec::new();
    for line in out.lines() {
        let opens = line.starts_with("  ")
            && !line[2..].starts_with(' ')
            && (line.ends_with(" error") || line.ends_with(" warn") || line.ends_with(" info"));
        if opens {
            blocks.push(line.trim().to_string());
        } else if line.starts_with("    ") {
            if let Some(block) = blocks.last_mut() {
                block.push(' ');
                block.push_str(line.trim());
            }
        }
    }
    blocks
}

/// The finding record of `rule` on the document at `path`, if there is one.
fn finding(out: &str, rule: &str, path: &str) -> Option<String> {
    findings(out)
        .into_iter()
        .find(|block| block.starts_with(path) && block.contains(rule))
}

/// Which of A, B and C the text report names a `relation.target.suspect`
/// finding on, as the letters.
fn suspects(out: &str) -> String {
    let mut found = String::new();
    for (letter, path) in [("A", A), ("B", B), ("C", C)] {
        if finding(out, "relation.target.suspect", path).is_some() {
            found.push_str(letter);
        }
    }
    found
}

/// The lines of the report section that opens with the line `heading`, up
/// to the next blank line.
fn section<'a>(out: &'a str, heading: &str) -> Vec<&'a str> {
    out.lines()
        .skip_while(|line| *line != heading)
        .skip(1)
        .take_while(|line| !line.is_empty())
        .collect()
}

/// Which of A, B and C the `blocks a strict run` section names, as letters.
fn blocked(out: &str) -> String {
    let lines = section(out, "blocks a strict run");
    let mut found = String::new();
    for (letter, path) in [("A", A), ("B", B), ("C", C)] {
        if lines.iter().any(|line| line.trim_start().starts_with(path)) {
            found.push_str(letter);
        }
    }
    found
}

/// The lines of the `touched by the change` section that stand under the
/// finding on the document at `path`, joined.
fn touched(out: &str, path: &str) -> String {
    let lines = section(out, "touched by the change");
    lines
        .iter()
        .skip_while(|line| !line.trim_start().starts_with(path))
        .skip(1)
        .take_while(|line| !line.trim_start().starts_with("docs/"))
        .map(|line| line.trim())
        .collect::<Vec<&str>>()
        .join(" ")
}

/// The overlay with `entries`, each a line indented two spaces, in its
/// `override` block, as `white_space_suspect.rs` appends them.
fn with_override(overlay: &str, entries: &str) -> String {
    match overlay.lines().position(|line| line == "override:") {
        Some(_) => format!("{}\n{entries}", overlay.trim_end()),
        None => format!("{overlay}\noverride:\n{entries}"),
    }
}

/// Write `before` as the prior version of `tools/f.sh` and `after` as the
/// current one, and return the manifest that names the change.
fn change(root: &Root, before: &str, after: &str) -> String {
    let prior = root.at.join("prior");
    std::fs::create_dir_all(&prior).expect("the prior directory is made");
    let source = prior.join("f.sh");
    std::fs::write(&source, before).expect("the prior version writes");
    std::fs::write(root.at.join("tools/f.sh"), after).expect("the tool writes");
    let manifest = root.at.join("manifest");
    std::fs::write(
        &manifest,
        format!(
            "headwater change 1\nprior\ttools/f.sh\t{}\n",
            source.to_string_lossy()
        ),
    )
    .expect("the manifest writes");
    manifest.to_string_lossy().into_owned()
}

/// The contract case. The stamp on the region edge is the digest of a
/// one-line manifest: the path, `#`, the region name, a NUL, the digest of the
/// region bytes and a newline. Computed here from that text, by hand, and
/// held against what `--fix --baseline` wrote. The whole-file edge keeps the
/// manifest it always had.
#[test]
fn a_region_stamp_is_the_digest_of_a_one_line_manifest_over_the_region() {
    let root = root("region-stamp", false, "");
    let region = headwater_hash::digest(b"echo in a\n");
    let manifest = format!("tools/f.sh#a\0{region}\n");
    assert_eq!(
        stamp(&root, A).as_deref(),
        Some(headwater_hash::digest(manifest.as_bytes()).as_str())
    );
    let whole = format!("tools/f.sh\0{}\n", headwater_hash::digest(FILE.as_bytes()));
    assert_eq!(
        stamp(&root, C).as_deref(),
        Some(headwater_hash::digest(whole.as_bytes()).as_str())
    );
    // Two regions of one file are two nodes with two stamps.
    assert_ne!(stamp(&root, A), stamp(&root, B));
}

/// The decisive pair. An edit inside `a` makes A and C suspect and leaves B
/// clean. An edit outside both regions makes C alone suspect.
#[test]
fn an_edit_reaches_the_region_it_lands_in_and_the_whole_file_alone() {
    let root = root("region-inside", false, "");
    std::fs::write(
        root.at.join("tools/f.sh"),
        FILE.replace("echo in a\n", "echo changed in a\n"),
    )
    .expect("the tool writes");
    let checked = root.run(&["check"]);
    assert_eq!(suspects(&checked.out), "AC", "{}", checked.out);

    let root = root_outside();
    let checked = root.run(&["check"]);
    assert_eq!(suspects(&checked.out), "C", "{}", checked.out);
}

/// A stamped root whose governed file then took an edit outside both regions,
/// and one to a marker line's comment syntax, which moves no region.
fn root_outside() -> Root {
    let root = root("region-outside", false, "");
    std::fs::write(
        root.at.join("tools/f.sh"),
        FILE.replace("echo middle\n", "echo changed in the middle\n")
            .replace("# headwater:region a\n", "## headwater:region a  \n"),
    )
    .expect("the tool writes");
    root
}

/// Each defect of a region target is `relation.target.unresolved`, an error,
/// and its message names the region.
#[test]
fn a_region_that_is_not_there_or_not_well_formed_is_unresolved() {
    let cases: [(&str, &'static str, &'static str, &str); 6] = [
        ("region-nope", "tools/f.sh#nope", FILE, "no region `nope`"),
        (
            "region-unclosed",
            "tools/f.sh#a",
            "# headwater:region a\necho a\n",
            "region `a` of `tools/f.sh` opens and never closes",
        ),
        (
            "region-twice",
            "tools/f.sh#a",
            "# headwater:region a\n# headwater:region a\necho a\n# headwater:endregion a\n",
            "region `a` of `tools/f.sh` opens twice",
        ),
        (
            "region-early",
            "tools/f.sh#a",
            "# headwater:endregion a\necho a\n# headwater:region a\n",
            "region `a` of `tools/f.sh` closes before it opens",
        ),
        (
            "region-glob",
            "tools/*.sh#a",
            FILE,
            "a region goes on a literal path",
        ),
        (
            "region-dir",
            "tools#a",
            FILE,
            "`tools` is not a regular file",
        ),
    ];
    for (label, target, file, message) in cases {
        let root = unstamped(label, [target, "tools/f.sh", "tools/f.sh"], file, false, "");
        let checked = root.run(&["check", "--strict"]);
        assert_eq!(
            checked.code,
            Some(1),
            "{label}\n{}{}",
            checked.out,
            checked.err
        );
        let block = finding(&checked.out, "relation.target.unresolved", A)
            .unwrap_or_else(|| panic!("{label}: no unresolved finding on A\n{}", checked.out));
        assert!(block.contains("error"), "{label}\n{block}");
        assert!(
            block.contains(message),
            "{label}: wants `{message}`\n{block}"
        );
    }
}

/// A list target refuses a region member, because one digest over a list is
/// a whole-file manifest and would drop the region with no message.
#[test]
fn a_region_inside_a_list_target_is_refused() {
    let root = Root::shaped("region-list", |at| {
        std::fs::write(
            at.join(A),
            decision(
                "HW-DR-0002",
                "The decision that governs region a",
                "\n        - tools/f.sh#a\n        - tools/g.sh",
            ),
        )
        .expect("the decision writes");
        let claims = at.join(".headwater/ids/decision_id");
        std::fs::create_dir_all(&claims).expect("the claim directory is made");
        std::fs::write(claims.join("HW-DR-0002"), format!("{A}\n")).expect("the claim writes");
        std::fs::create_dir_all(at.join("tools")).expect("the tools directory is made");
        std::fs::write(at.join("tools/f.sh"), FILE).expect("the tool writes");
        std::fs::write(at.join("tools/g.sh"), "echo g\n").expect("the tool writes");
    });
    let checked = root.run(&["check", "--strict"]);
    assert_eq!(checked.code, Some(1), "{}{}", checked.out, checked.err);
    let block = finding(&checked.out, "relation.target.unresolved", A)
        .unwrap_or_else(|| panic!("no unresolved finding on A\n{}", checked.out));
    assert!(
        block.contains("a region goes on a target of one path, not on a list"),
        "{block}"
    );
}

/// A query about the path reaches every edge onto the file, a region edge
/// included: `route` and `explain` name A, B and C for `tools/f.sh`.
#[test]
fn a_path_query_reaches_each_region_edge_on_the_file() {
    let root = root("region-route", false, "");
    let routed = root.run(&["route", "--budget", "10", "change", "tools/f.sh"]);
    assert_eq!(routed.code, Some(0), "{}{}", routed.out, routed.err);
    for path in [A, B, C] {
        assert!(routed.out.contains(path), "{path} missing\n{}", routed.out);
    }
    // The write-time hook asks `explain` about the path, and reads the
    // governing documents from its standard error.
    let explained = root.run(&["explain", "tools/f.sh"]);
    assert_eq!(
        explained.code,
        Some(0),
        "{}{}",
        explained.out,
        explained.err
    );
    let account = format!("{}{}", explained.out, explained.err);
    for path in [A, B, C] {
        assert!(account.contains(path), "{path} missing\n{account}");
    }
}

/// With CT-REL-6 blocking and sparing `white_space`, a trailing-space edit
/// inside `a` is spared for A, and the run passes.
#[test]
fn a_white_space_edit_inside_a_region_is_spared() {
    let root = root("region-ws-spared", true, SPARE);
    let after = FILE.replace("echo in a\n", "echo in a  \r\n");
    let manifest = change(&root, FILE, &after);
    let checked = root.run(&["check", "--strict", "--change", &manifest]);
    assert_eq!(checked.code, Some(0), "{}{}", checked.out, checked.err);
    assert_eq!(blocked(&checked.out), "", "{}", checked.out);
    assert_eq!(suspects(&checked.out), "AC", "{}", checked.out);
    let spared = touched(&checked.out, A);
    assert!(
        spared.contains("tools/f.sh white_space") && spared.contains("spared by CT-REL-6"),
        "{}",
        checked.out
    );
}

/// The edit that tells a region apart from its file: white space inside `a`
/// and a change of content outside both regions, in one change. The file is
/// `content` for C, which blocks, and `white_space` for A, which is spared,
/// because A is classified over its region alone.
#[test]
fn a_region_is_classified_over_its_region_and_not_over_its_file() {
    let root = root("region-ws-mixed", true, SPARE);
    let after = FILE
        .replace("echo in a\n", "echo in a  \r\n")
        .replace("echo middle\n", "echo changed in the middle\n");
    let manifest = change(&root, FILE, &after);
    let checked = root.run(&["check", "--strict", "--change", &manifest]);
    assert_eq!(checked.code, Some(1), "{}{}", checked.out, checked.err);
    assert_eq!(suspects(&checked.out), "AC", "{}", checked.out);
    assert_eq!(blocked(&checked.out), "C", "{}", checked.out);
    assert!(
        touched(&checked.out, A).contains("tools/f.sh white_space"),
        "{}",
        checked.out
    );
    assert!(
        touched(&checked.out, C).contains("tools/f.sh content"),
        "{}",
        checked.out
    );
}

/// A one-word edit inside `a` blocks.
#[test]
fn a_content_edit_inside_a_region_blocks() {
    let root = root("region-ws-content", true, SPARE);
    let after = FILE.replace("echo in a\n", "echo out a\n");
    let manifest = change(&root, FILE, &after);
    let checked = root.run(&["check", "--strict", "--change", &manifest]);
    assert_eq!(checked.code, Some(1), "{}{}", checked.out, checked.err);
    assert_eq!(blocked(&checked.out), "AC", "{}", checked.out);
}

/// The region form of arm 3: a content edit inside `a` lands unread, and
/// then a white-space edit whose prior bytes are the edited ones. The prior
/// region digest is not the stamp, so A still blocks.
#[test]
fn a_white_space_edit_after_an_unread_content_edit_inside_a_region_blocks() {
    let root = root("region-ws-drift", true, SPARE);
    let drifted = FILE.replace("echo in a\n", "echo out a\n");
    std::fs::write(root.at.join("tools/f.sh"), &drifted).expect("the tool writes");
    let after = drifted.replace("echo out a\n", "echo out a  \r\n");
    let manifest = change(&root, &drifted, &after);
    let checked = root.run(&["check", "--strict", "--change", &manifest]);
    assert_eq!(checked.code, Some(1), "{}{}", checked.out, checked.err);
    assert_eq!(blocked(&checked.out), "AC", "{}", checked.out);
    let drifted = touched(&checked.out, A);
    assert!(
        drifted.contains("tools/f.sh white_space") && !drifted.contains("spared by"),
        "{}",
        checked.out
    );
}

/// A prior version that holds no region `a` classifies the file `content`
/// for A, so the gate stays closed even though the current bytes differ from
/// the prior ones in white space alone outside the region.
#[test]
fn a_prior_version_without_the_region_is_content() {
    let root = root("region-ws-noprior", true, SPARE);
    let before = FILE
        .replace("# headwater:region a\n", "")
        .replace("# headwater:endregion a\n", "");
    let after = FILE.replace("echo in a\n", "echo in a  \n");
    let manifest = change(&root, &before, &after);
    let checked = root.run(&["check", "--strict", "--change", &manifest]);
    assert_eq!(checked.code, Some(1), "{}{}", checked.out, checked.err);
    assert!(blocked(&checked.out).contains('A'), "{}", checked.out);
    assert!(
        touched(&checked.out, A).contains("tools/f.sh content"),
        "{}",
        checked.out
    );
}

/// `explain` names the region in the target it prints, so a reader can tell
/// the edge onto region `a` from the edge onto the whole file.
#[test]
fn explain_prints_the_region_of_a_region_target() {
    let root = root("region-explain", false, "");
    let explained = root.run(&["explain", A]);
    assert_eq!(
        explained.code,
        Some(0),
        "{}{}",
        explained.out,
        explained.err
    );
    assert!(explained.out.contains("tools/f.sh#a"), "{}", explained.out);
}

/// A region of a document's own file is still that document's path, so a
/// relation that admits a document names it by its identifier: the finding
/// compares the path part, not `<path>#<name>`.
#[test]
fn a_region_of_a_typed_document_is_the_document_by_path() {
    let target: &'static str = "docs/decisions/0003-the-decision-that-governs-region-b.md#x";
    let root = unstamped(
        "region-document",
        [target, "tools/f.sh", "tools/f.sh"],
        FILE,
        false,
        "",
    );
    let source = std::fs::read_to_string(root.at.join(A)).expect("the decision reads");
    std::fs::write(
        root.at.join(A),
        source.replace("  governs:\n", "  traces_to:\n"),
    )
    .expect("the decision writes");
    let other = std::fs::read_to_string(root.at.join(B)).expect("the decision reads");
    std::fs::write(
        root.at.join(B),
        format!("{other}\n<!-- headwater:region x -->\nA part.\n<!-- headwater:endregion x -->\n"),
    )
    .expect("the decision writes");
    let checked = root.run(&["check"]);
    let block = finding(&checked.out, "relation.target", A)
        .unwrap_or_else(|| panic!("no relation finding on A\n{}", checked.out));
    assert!(
        block.contains("is the path of `HW-DR-0003`"),
        "{block}\n{}",
        checked.out
    );
}
