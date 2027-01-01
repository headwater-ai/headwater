// SPDX-License-Identifier: Apache-2.0
//! A white-space-only change to a governed file does not fail a blocking gate
//! where the control spares `white_space`, and a change of content still does
//! (#2100). The touched files and their count against the matched set are in
//! the report (#2028).
//!
//! Every arm starts from one tree: the stub root, CT-REL-6 promoted to
//! `blocking` by an overlay `override`, and one decision whose `governs` edge
//! is stamped with a real digest by `check --fix --baseline`. Each arm then
//! edits the governed file and hands `check --strict --change` a manifest
//! written by hand, whose `prior` line names a file of the bytes before the
//! edit.
//!
//! Arm 3 is the decisive one. A content edit lands first and is never
//! re-stamped, and then a white-space edit lands whose prior bytes are the
//! bytes after the content edit. The change alone is white space, and the
//! edge drifted unread before it, so the gate must still close: the prior
//! digest rebuilt from the manifest does not equal the stamp.

use crate::common;
use common::Root;

/// The decision every arm stamps, and the path a finding stands at.
const DOCUMENT: &str = "docs/decisions/0002-the-decision-that-governs-a-tool.md";

/// The override that promotes CT-REL-6, as an adopter writes it.
const PROMOTE: &str = "  controls.CT-REL-6.posture: blocking\n";

/// The `add` that makes CT-REL-6 spare a white-space-only change.
const SPARE: &str = "  controls.CT-REL-6.spares: [white_space]\n";

/// The stub root with one decision that governs `target`, the files `tools`
/// under `tools/`, CT-REL-6 promoted, and `spare` added to the overlay's
/// `add` block. The edge is stamped before the root is handed back.
fn root(
    label: &str,
    target: &str,
    tools: &[(&'static str, &'static str)],
    spare: &'static str,
) -> Root {
    let tools = tools.to_vec();
    let target = target.to_string();
    let root = Root::shaped(label, move |at| {
        std::fs::write(
            at.join(DOCUMENT),
            format!(
                "---\nid: HW-DR-0002\ntitle: The decision that governs a tool\nstatus: \
                 current\nstatus_since: 2026-08-01\nlast_verified: 2026-08-01\nsummary: One \
                 decision that governs a tool.\nprovenance:\n  warrant: asserted\n  agency: \
                 human\n  evidence_basis: unevidenced\nrelations:\n  governs:\n    - to: \
                 {target}\n---\n\n# The decision that governs a tool\n\n## Context\n\nA \
                 fixture.\n\n## Decision\n\nIt governs a tool.\n\n## Consequences\n\nThe \
                 check reads it.\n"
            ),
        )
        .expect("the decision writes");
        // The claim file, so that `identifier.claim.missing`, an error, does
        // not stand in for the gate this file reads.
        let claims = at.join(".headwater/ids/decision_id");
        std::fs::create_dir_all(&claims).expect("the claim directory is made");
        std::fs::write(claims.join("HW-DR-0002"), format!("{DOCUMENT}\n"))
            .expect("the claim writes");
        std::fs::create_dir_all(at.join("tools")).expect("the tools directory is made");
        for (name, bytes) in tools {
            std::fs::write(at.join("tools").join(name), bytes).expect("the tool writes");
        }
        let file = at.join(".headwater/overlay.yml");
        let source = std::fs::read_to_string(&file).expect("the overlay reads");
        let source = source.replacen("\nadd:\n", &format!("\nadd:\n{spare}"), 1);
        std::fs::write(&file, with_override(&source, PROMOTE)).expect("the overlay writes");
    });
    let stamped = root.run(&["check", "--fix", "--baseline"]);
    assert_eq!(stamped.code, Some(0), "{stamped:?}");
    let decision = std::fs::read_to_string(root.at.join(DOCUMENT)).expect("the decision reads");
    assert!(
        decision.contains("verified_revision: sha256:"),
        "{decision}"
    );
    root
}

/// Write `before` as the prior version of `tools/<name>` and `after` as the
/// current one, and return the manifest that names the change.
fn change(root: &Root, name: &str, before: &str, after: &str) -> String {
    let prior = root.at.join("prior");
    std::fs::create_dir_all(&prior).expect("the prior directory is made");
    let source = prior.join(name);
    std::fs::write(&source, before).expect("the prior version writes");
    std::fs::write(root.at.join("tools").join(name), after).expect("the tool writes");
    let manifest = root.at.join("manifest");
    std::fs::write(
        &manifest,
        format!(
            "headwater change 1\nprior\ttools/{name}\t{}\n",
            source.to_string_lossy()
        ),
    )
    .expect("the manifest writes");
    manifest.to_string_lossy().into_owned()
}

/// The `touched by the change` block of a text report, and empty where the
/// report has none.
fn touched(out: &str) -> String {
    out.split("\ntouched by the change\n")
        .nth(1)
        .and_then(|rest| rest.split("\n\n").next())
        .unwrap_or_default()
        .to_string()
}

/// The `touched` object of the first finding of a JSON report, as the
/// `json field` verb reads each member.
fn json_touched(root: &Root, manifest: &str, path: &[&str]) -> String {
    let report = root.run(&["check", "--change", manifest, "--format", "json"]);
    let suspect = (0..)
        .map(|index| index.to_string())
        .take_while(|index| {
            root.run_with(&["json", "field", "findings", index, "rule"], &report.out)
                .code
                == Some(0)
        })
        .find(|index| {
            root.run_with(&["json", "field", "findings", index, "rule"], &report.out)
                .out
                .trim()
                == "relation.target.suspect"
        })
        .unwrap_or_else(|| panic!("no suspect finding in\n{}", report.out));
    let mut args = vec!["json", "field", "findings", suspect.as_str()];
    args.extend_from_slice(path);
    let read = root.run_with(&args, &report.out);
    assert_eq!(read.code, Some(0), "{read:?}\n{}", report.out);
    read.out.trim().to_string()
}

/// The live `relation.target.suspect` records of a text report.
fn suspect_count(out: &str) -> usize {
    out.matches("warn\n    relation.target.suspect (").count()
}

/// Arm 1: trailing spaces and CRLF and nothing else, with the control
/// sparing `white_space`. The run passes, the finding is still reported, and
/// both formats classify the file `white_space` and name the control.
#[test]
fn a_white_space_change_passes_a_blocking_control_that_spares_it() {
    let root = root(
        "ws-spared",
        "tools/a.sh",
        &[("a.sh", "echo a\nexit 0\n")],
        SPARE,
    );
    let manifest = change(
        &root,
        "a.sh",
        "echo a\nexit 0\n",
        "echo a  \r\n\r\nexit 0\t\r\n",
    );
    let checked = root.run(&["check", "--strict", "--change", &manifest]);
    assert_eq!(checked.code, Some(0), "{}{}", checked.out, checked.err);
    assert_eq!(suspect_count(&checked.out), 1, "{}", checked.out);
    assert!(
        !checked.out.contains("blocked by CT-REL-6"),
        "{}",
        checked.out
    );
    let block = touched(&checked.out);
    assert!(
        block.contains(DOCUMENT)
            && block.contains("relation.target.suspect touched 1 of 1 matched")
            && block.contains("tools/a.sh white_space")
            && block.contains("spared by CT-REL-6"),
        "{}",
        checked.out
    );
    assert_eq!(
        json_touched(&root, &manifest, &["touched", "files", "0", "class"]),
        "white_space"
    );
    assert_eq!(
        json_touched(&root, &manifest, &["touched", "white_space"]),
        "true"
    );
    assert_eq!(json_touched(&root, &manifest, &["spared_by"]), "CT-REL-6");
}

/// Arm 2: one token replaced. The run fails, the class is `content`, and the
/// finding is blocked by CT-REL-6.
#[test]
fn a_content_change_still_fails_a_blocking_control_that_spares_white_space() {
    let root = root("ws-content", "tools/a.sh", &[("a.sh", "echo a\n")], SPARE);
    let manifest = change(&root, "a.sh", "echo a\n", "echo b\n");
    let checked = root.run(&["check", "--strict", "--change", &manifest]);
    assert_eq!(checked.code, Some(1), "{}{}", checked.out, checked.err);
    assert!(
        checked.out.contains("blocked by CT-REL-6"),
        "{}",
        checked.out
    );
    let block = touched(&checked.out);
    assert!(
        block.contains("tools/a.sh content") && !block.contains("spared by"),
        "{}",
        checked.out
    );
    assert_eq!(
        json_touched(&root, &manifest, &["touched", "files", "0", "class"]),
        "content"
    );
    assert_eq!(json_touched(&root, &manifest, &["blocked_by"]), "CT-REL-6");
}

/// Arm 3, the decisive arm: a content edit lands unread, and then a
/// white-space edit whose prior bytes are the edited ones. The class is
/// `white_space`, and the run still fails, because the prior digest the
/// manifest rebuilds is not the stamp.
#[test]
fn a_white_space_change_after_an_unread_content_change_still_fails() {
    let root = root("ws-drift", "tools/a.sh", &[("a.sh", "echo a\n")], SPARE);
    // The earlier change, which nobody re-read and nothing re-stamped.
    std::fs::write(root.at.join("tools/a.sh"), "echo b\n").expect("the tool writes");
    let manifest = change(&root, "a.sh", "echo b\n", "echo b  \r\n");
    let checked = root.run(&["check", "--strict", "--change", &manifest]);
    assert_eq!(
        checked.code,
        Some(1),
        "an edge that drifted before this change still blocks\n{}{}",
        checked.out,
        checked.err
    );
    assert!(
        checked.out.contains("blocked by CT-REL-6"),
        "{}",
        checked.out
    );
    let block = touched(&checked.out);
    assert!(
        block.contains("tools/a.sh white_space") && !block.contains("spared by"),
        "{}",
        checked.out
    );
    assert_eq!(
        json_touched(&root, &manifest, &["touched", "white_space"]),
        "false"
    );
}

/// Arm 4: arm 1 with no `spares` declared. The default is unchanged, so the
/// white-space change fails the blocking gate.
#[test]
fn a_white_space_change_fails_a_blocking_control_that_spares_nothing() {
    let root = root("ws-default", "tools/a.sh", &[("a.sh", "echo a\n")], "");
    let manifest = change(&root, "a.sh", "echo a\n", "echo a  \r\n");
    let checked = root.run(&["check", "--strict", "--change", &manifest]);
    assert_eq!(checked.code, Some(1), "{}{}", checked.out, checked.err);
    assert!(
        checked.out.contains("blocked by CT-REL-6"),
        "{}",
        checked.out
    );
    assert!(
        touched(&checked.out).contains("tools/a.sh white_space"),
        "{}",
        checked.out
    );
}

/// Arm 5: a glob edge over two files, one touched white-space-only. The run
/// passes, and the report states 1 touched file of 2 matched (#2028).
#[test]
fn a_glob_edge_reports_its_touched_files_against_the_matched_set() {
    let root = root(
        "ws-glob",
        "tools/*.sh",
        &[("a.sh", "echo a\n"), ("b.sh", "echo b\n")],
        SPARE,
    );
    let manifest = change(&root, "a.sh", "echo a\n", "echo a \n");
    // A file the edge does not reach, changed in content in the same change,
    // is not one of its touched files and does not close its gate.
    std::fs::write(root.at.join("tools/c.txt"), "two\n").expect("the file writes");
    let other = root.at.join("prior/c.txt");
    std::fs::write(&other, "one\n").expect("the prior version writes");
    let text = std::fs::read_to_string(&manifest).expect("the manifest reads");
    std::fs::write(
        &manifest,
        format!("{text}prior\ttools/c.txt\t{}\n", other.to_string_lossy()),
    )
    .expect("the manifest writes");
    let checked = root.run(&["check", "--strict", "--change", &manifest]);
    assert_eq!(checked.code, Some(0), "{}{}", checked.out, checked.err);
    let block = touched(&checked.out);
    assert!(
        !block.contains("tools/c.txt")
            && block.contains("relation.target.suspect touched 1 of 2 matched")
            && block.contains("tools/a.sh white_space")
            && !block.contains("tools/b.sh")
            && block.contains("spared by CT-REL-6"),
        "{}",
        checked.out
    );
    assert_eq!(json_touched(&root, &manifest, &["touched", "matched"]), "2");
    assert_eq!(
        json_touched(&root, &manifest, &["touched", "files", "0", "path"]),
        "tools/a.sh"
    );
}

/// The digest leaves out the document that declares the edge, and so does the
/// classification (#2982). A content edit to that document beside a
/// white-space edit to a governed file is not a touched file, is not in the
/// matched count, and does not keep the prior bytes from rebuilding the stamp.
#[test]
fn an_edit_to_the_declaring_document_is_not_a_touched_file_of_its_own_edge() {
    let root = root(
        "ws-own",
        "[docs/decisions/0002-*.md, tools/a.sh]",
        &[("a.sh", "echo a\n")],
        SPARE,
    );
    let manifest = change(&root, "a.sh", "echo a\n", "echo a \n");
    let decision = std::fs::read_to_string(root.at.join(DOCUMENT)).expect("the decision reads");
    let before = root.at.join("prior/decision.md");
    std::fs::write(&before, &decision).expect("the prior version writes");
    std::fs::write(
        root.at.join(DOCUMENT),
        decision.replace("It governs a tool.", "It governs one tool."),
    )
    .expect("the decision writes");
    let text = std::fs::read_to_string(&manifest).expect("the manifest reads");
    std::fs::write(
        &manifest,
        format!("{text}prior\t{DOCUMENT}\t{}\n", before.to_string_lossy()),
    )
    .expect("the manifest writes");
    let checked = root.run(&["check", "--strict", "--change", &manifest]);
    assert_eq!(checked.code, Some(0), "{}{}", checked.out, checked.err);
    let block = touched(&checked.out);
    assert!(
        block.contains("relation.target.suspect touched 1 of 1 matched")
            && block.contains("tools/a.sh white_space")
            && !block.contains(&format!("{DOCUMENT} content"))
            && block.contains("spared by CT-REL-6"),
        "{}",
        checked.out
    );
}

/// A class outside the closed set is refused at resolve, with the control,
/// the value and the admitted class named, so a misspelled exemption cannot
/// leave the gate as it was in silence.
#[test]
fn a_class_outside_the_set_is_refused_at_resolve() {
    let root = root("ws-refused", "tools/a.sh", &[("a.sh", "echo a\n")], "");
    let file = root.at.join(".headwater/overlay.yml");
    let source = std::fs::read_to_string(&file).expect("the overlay reads");
    let source = source.replacen(
        "\nadd:\n",
        "\nadd:\n  controls.CT-REL-6.spares: [whitespace]\n",
        1,
    );
    std::fs::write(&file, source).expect("the overlay writes");
    let resolved = root.run(&["taxonomy", "resolve"]);
    assert_ne!(resolved.code, Some(0), "{resolved:?}");
    let said = format!("{}{}", resolved.out, resolved.err);
    assert!(
        said.contains("whitespace") && said.contains("white_space"),
        "the refusal names the value and the admitted class:\n{said}"
    );
}

/// Edits chosen to sit on each side of the line: blank lines and a final
/// newline only are white space and pass, an indentation change is
/// `leading_white_space` and fails a control that spares `white_space` alone
/// (#2278), and a space inside a line is content and fails.
#[test]
fn each_edit_is_classified_on_its_own_side_of_the_line() {
    for (label, before, after, class, code) in [
        ("blank", "a\nb\n", "a\n\n\n\nb\n", "white_space", 0),
        ("newline", "echo a", "echo a\n", "white_space", 0),
        ("tab", "echo a\n", "echo a\t\t\n", "white_space", 0),
        (
            "indent",
            "if x\n  y\n",
            "if x\n    y\n",
            "leading_white_space",
            1,
        ),
        ("inner", "echo a\n", "echo  a\n", "content", 1),
    ] {
        let root = root(
            &format!("ws-edit-{label}"),
            "tools/a.sh",
            &[("a.sh", before)],
            SPARE,
        );
        let manifest = change(&root, "a.sh", before, after);
        let checked = root.run(&["check", "--strict", "--change", &manifest]);
        assert_eq!(
            checked.code,
            Some(code),
            "{label}\n{}{}",
            checked.out,
            checked.err
        );
        assert!(
            touched(&checked.out).contains(&format!("tools/a.sh {class}")),
            "{label}\n{}",
            checked.out
        );
    }
}

/// The `add` that makes CT-REL-6 spare a re-indent of a Java file under
/// `tools/`, and nothing else (#2278, option a).
const SPARE_JAVA: &str =
    "  controls.CT-REL-6.spares: [{leading_white_space: [\"tools/**/*.java\"]}]\n";

/// The decisive table of #2278: a re-indent is spared only where one of the
/// control's `leading_white_space` patterns names the file. The same edit to
/// a Python file, where indentation is syntax, still fails, and a re-indent
/// that also adds a statement is `content` and fails. The CRLF row holds
/// that stripping the leading white space of a line leaves its `\r` to the
/// white-space step, which removes it as it does today.
#[test]
fn a_re_indent_is_spared_only_where_a_pattern_names_the_file() {
    let java = "class A {\n    void b();\n}\n";
    for (label, name, before, after, class, code) in [
        (
            "java-indent",
            "A.java",
            java,
            "class A {\n  void b();\n}\n",
            "leading_white_space",
            0,
        ),
        (
            "java-indent-crlf",
            "A.java",
            java,
            "class A {\r\n\tvoid b();\r\n}\r\n",
            "leading_white_space",
            0,
        ),
        (
            "py-indent",
            "a.py",
            "if x:\n    y()\n",
            "if x:\n  y()\n",
            "leading_white_space",
            1,
        ),
        (
            "java-indent-and-statement",
            "A.java",
            java,
            "class A {\n  void b();\n  void c();\n}\n",
            "content",
            1,
        ),
    ] {
        let root = root(
            &format!("ws-lead-{label}"),
            &format!("tools/{name}"),
            &[(name, before)],
            SPARE_JAVA,
        );
        let manifest = change(&root, name, before, after);
        let checked = root.run(&["check", "--strict", "--change", &manifest]);
        assert_eq!(
            checked.code,
            Some(code),
            "{label}\n{}{}",
            checked.out,
            checked.err
        );
        let block = touched(&checked.out);
        assert!(
            block.contains(&format!("tools/{name} {class}")),
            "{label}\n{}",
            checked.out
        );
        assert_eq!(
            block.contains("spared by CT-REL-6"),
            code == 0,
            "{label}\n{}",
            checked.out
        );
        assert_eq!(
            json_touched(&root, &manifest, &["touched", "files", "0", "class"]),
            class,
            "{label}"
        );
    }
}

/// A glob edge over a Java file and a second file, both touched. The control
/// spares each file by one of its spares, file by file: a Java re-indent
/// beside a trailing-space edit to a shell script passes under `white_space`
/// and the Java pattern together, and a Java re-indent beside a Python
/// re-indent fails, because no pattern names the Python file (#2278).
#[test]
fn every_touched_file_of_a_glob_edge_must_be_spared() {
    let java = "class A {\n    void b();\n}\n";
    for (label, other, before, after, spare, code) in [
        (
            "with-shell",
            "a.sh",
            "echo a\n",
            "echo a  \n",
            "  controls.CT-REL-6.spares: [white_space, {leading_white_space: [\"tools/**/*.java\"]}]\n",
            0,
        ),
        (
            "with-python",
            "a.py",
            "if x:\n    y()\n",
            "if x:\n  y()\n",
            SPARE_JAVA,
            1,
        ),
    ] {
        let root = root(
            &format!("ws-lead-glob-{label}"),
            "tools/*",
            &[("A.java", java), (other, before)],
            spare,
        );
        let manifest = change(&root, "A.java", java, "class A {\n  void b();\n}\n");
        std::fs::write(root.at.join("tools").join(other), after).expect("the tool writes");
        let prior = root.at.join("prior").join(other);
        std::fs::write(&prior, before).expect("the prior version writes");
        let text = std::fs::read_to_string(&manifest).expect("the manifest reads");
        std::fs::write(
            &manifest,
            format!("{text}prior\ttools/{other}\t{}\n", prior.to_string_lossy()),
        )
        .expect("the manifest writes");
        let checked = root.run(&["check", "--strict", "--change", &manifest]);
        assert_eq!(
            checked.code,
            Some(code),
            "{label}\n{}{}",
            checked.out,
            checked.err
        );
        let block = touched(&checked.out);
        assert!(
            block.contains("relation.target.suspect touched 2 of ")
                && block.contains("tools/A.java leading_white_space"),
            "{label}\n{}",
            checked.out
        );
    }
}

/// A re-indent of a Java file the pattern names, after an earlier content
/// edit that nobody re-read: the change alone is `leading_white_space`, and
/// the run still fails, because the prior bytes do not rebuild the stamp.
#[test]
fn a_re_indent_after_an_unread_content_change_still_fails() {
    let java = "class A {\n    void b();\n}\n";
    let root = root(
        "ws-lead-drift",
        "tools/A.java",
        &[("A.java", java)],
        SPARE_JAVA,
    );
    // The earlier change, which nobody re-read and nothing re-stamped.
    let edited = "class A {\n    void c();\n}\n";
    std::fs::write(root.at.join("tools/A.java"), edited).expect("the tool writes");
    let manifest = change(&root, "A.java", edited, "class A {\n  void c();\n}\n");
    let checked = root.run(&["check", "--strict", "--change", &manifest]);
    assert_eq!(checked.code, Some(1), "{}{}", checked.out, checked.err);
    assert!(
        checked.out.contains("blocked by CT-REL-6"),
        "{}",
        checked.out
    );
    let block = touched(&checked.out);
    assert!(
        block.contains("tools/A.java leading_white_space") && !block.contains("spared by"),
        "{}",
        checked.out
    );
}

/// `leading_white_space` means nothing without the files it covers, so a
/// bare scalar and an empty pattern list are each refused at resolve, with
/// the control and the class named.
#[test]
fn a_leading_white_space_spare_without_patterns_is_refused_at_resolve() {
    for (label, spares) in [
        ("bare", "[leading_white_space]"),
        ("empty", "[{leading_white_space: []}]"),
    ] {
        let root = root(
            &format!("ws-lead-refused-{label}"),
            "tools/a.sh",
            &[("a.sh", "echo a\n")],
            "",
        );
        let file = root.at.join(".headwater/overlay.yml");
        let source = std::fs::read_to_string(&file).expect("the overlay reads");
        let source = source.replacen(
            "\nadd:\n",
            &format!("\nadd:\n  controls.CT-REL-6.spares: {spares}\n"),
            1,
        );
        std::fs::write(&file, source).expect("the overlay writes");
        let resolved = root.run(&["taxonomy", "resolve"]);
        assert_ne!(resolved.code, Some(0), "{label}: {resolved:?}");
        let said = format!("{}{}", resolved.out, resolved.err);
        assert!(
            said.contains("CT-REL-6") && said.contains("leading_white_space"),
            "{label}: the refusal names the control and the class:\n{said}"
        );
    }
}

/// The overlay with `entries`, each a line indented two spaces, in its
/// `override` block, as `blocking_posture.rs` appends them.
fn with_override(overlay: &str, entries: &str) -> String {
    match overlay.lines().position(|line| line == "override:") {
        Some(_) => format!("{}\n{entries}", overlay.trim_end()),
        None => format!("{overlay}\noverride:\n{entries}"),
    }
}
