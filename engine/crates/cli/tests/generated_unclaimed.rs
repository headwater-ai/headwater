// SPDX-License-Identifier: Apache-2.0
//! What `check --strict` makes of a marked file that no projection declaration
//! can write.
//!
//! # The defect this file exists for
//!
//! HW-OBL-0038: the census classifies a file as generated from its marker
//! alone, and every rule leaves a generated file to `headwater generate
//! --check`. A corpus whose gate runs `headwater check` alone never runs that
//! comparison, so one marker line on an authored document took it out of
//! every check and a strict run exited 0. The rule `generated.marker.unclaimed`
//! is the finding, for each marked file at a path that no declaration of the
//! taxonomy can write.
//!
//! # Why these cases drive the binary
//!
//! The check crate cannot read the projection declarations, because the
//! generate crate depends on it. The CLI derives the set and injects it into
//! the run, on the terms `stray_generated.rs` gives for the orphan set. A test
//! inside the check crate proves the rule reads the set. Only a run of the
//! binary proves the set reaches the rule. Each case assembles a scratch
//! repository from this repository's taxonomy, with a stub at every path the
//! overlay governs so that a strict run over it passes, and runs the built
//! binary over the result.
//!
//! # What is not here
//!
//! A `projections` block that the generate crate refuses never reaches a
//! check run through the binary: `taxonomy resolve` refuses to write such a
//! lock, and `check` refuses a lock edited by hand on its digest. `taxonomy
//! diff` reaches one through an artifact an older engine published, and the
//! answer there, an empty set and so a passing instance, is held by
//! `a_projection_declaration_the_generator_refuses_does_not_measure_projection`
//! in `diff.rs`. A
//! `graph_export` declared `committed: false`, with a local copy at its path,
//! is a case in `export.rs`, because that fixture declares one.

use std::path::{Path, PathBuf};
use std::process::Command;

const RULE: &str = "generated.marker.unclaimed";

/// The obligation that `CT-COV-5` of `headwater/standard` 5.2.0 binds the
/// rule to. A finding names it beside the rule.
const OBLIGATION: &str = "OB-COV-2";

fn repository() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../..")
        .canonicalize()
        .expect("the repository root resolves")
}

/// A scratch repository holding this repository's taxonomy, a stub at every
/// path the overlay governs, and one decision.
struct Root {
    at: PathBuf,
    decision: String,
}

impl Root {
    fn new(label: &str) -> Root {
        Root::with_overlay(label, |overlay| overlay)
    }

    /// The same, with the overlay passed through `edit` before it resolves.
    fn with_overlay(label: &str, edit: impl Fn(String) -> String) -> Root {
        let at = std::env::temp_dir().join(format!(
            "headwater-cli-generated-unclaimed-{}-{label}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&at);
        std::fs::create_dir_all(at.join(".headwater")).expect("the root is made");

        let repository = repository();
        copy(
            &repository.join(headwater_resolve::package::PACKAGES),
            &at.join(headwater_resolve::package::PACKAGES),
        );
        copy(
            &repository.join("docs/taxonomies"),
            &at.join("docs/taxonomies"),
        );
        std::fs::copy(
            repository.join(".headwater/taxonomy.yml"),
            at.join(".headwater/taxonomy.yml"),
        )
        .expect("the declaration copies");
        let overlay = std::fs::read_to_string(repository.join(".headwater/overlay.yml"))
            .expect("the overlay reads");
        std::fs::write(at.join(".headwater/overlay.yml"), edit(overlay))
            .expect("the overlay writes");
        // The overlay names these paths outside the corpus root, and a path
        // or a governed pattern that matches no file is an error of a strict
        // run. A stub at each one keeps the strict run of the control at 0.
        for entry in [
            "README.md",
            ".github/CONTRIBUTING.md",
            ".github/SECURITY.md",
            ".github/ISSUE_TEMPLATE/issue.md",
            ".claude/agents/stub.md",
            ".claude/hooks/stub.sh",
            ".claude/skills/stub/SKILL.md",
            ".githooks/stub",
            "engine/crates/cli/harness/stub.txt",
            "engine/crates/stub/src/lib.rs",
            "site/stub.html",
            "tools/stub.sh",
        ] {
            let to = at.join(entry);
            std::fs::create_dir_all(to.parent().expect("it has a parent"))
                .expect("the directory is there");
            std::fs::write(to, "# A stub\n\nThis file stands in for the real one.\n")
                .expect("the stub writes");
        }

        let mut root = Root {
            at,
            decision: String::new(),
        };
        let resolved = root.run(&["taxonomy", "resolve"]);
        assert_eq!(resolved.code, Some(0), "the fixture resolves\n{resolved:?}");
        let made = root.run(&["new", "decision", "--title", "A ruling that stands"]);
        assert_eq!(made.code, Some(0), "the decision scaffolds\n{made:?}");
        root.decision = "docs/decisions/0001-a-ruling-that-stands.md".to_string();
        assert!(
            root.at.join(&root.decision).exists(),
            "the scaffolder wrote {}\n{made:?}",
            root.decision
        );
        root
    }

    fn read(&self, path: &str) -> String {
        std::fs::read_to_string(self.at.join(path)).expect("the file reads")
    }

    fn write(&self, path: &str, text: &str) {
        let to = self.at.join(path);
        std::fs::create_dir_all(to.parent().expect("it has a parent"))
            .expect("the directory is there");
        std::fs::write(to, text).expect("the file writes");
    }

    /// Put a generated-file marker into the front matter of `path`, as the
    /// first member of its block.
    fn mark(&self, path: &str) {
        let text = self.read(path);
        assert!(text.starts_with("---\n"), "{path} opens a block");
        self.write(
            path,
            &text.replacen(
                "---\n",
                "---\n\"headwater:generated\": \"decision_pages. Placed by hand.\"\n",
                1,
            ),
        );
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

    /// The paths `generate --check` lists as marked and written by no
    /// declaration.
    fn orphans(&self) -> Vec<String> {
        let ran = self.run(&["generate", "--check"]);
        ran.out
            .split_once("marked, and written by no declaration\n")
            .map(|(_, section)| section.split("\n\n").next().unwrap_or(""))
            .unwrap_or("")
            .lines()
            .filter(|line| line.starts_with("  ") && !line.starts_with("    "))
            .map(|line| line.trim().to_string())
            .collect()
    }
}

impl Drop for Root {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.at);
    }
}

/// The two streams held apart, on `blank_facet.rs`'s terms.
#[derive(Debug)]
struct Ran {
    code: Option<i32>,
    out: String,
    err: String,
}

impl Ran {
    /// Every finding of this rule, as the text report prints it: the location
    /// line, then the rule, the message and the fix joined by one space.
    fn of_rule(&self) -> Vec<String> {
        let lines: Vec<&str> = self.out.lines().map(str::trim).collect();
        let opens = format!("{RULE} ({OBLIGATION}): ");
        (1..lines.len())
            .filter(|at| lines[*at].starts_with(&opens))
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

    /// Whether the run made the rule's one corpus instance.
    fn instanced(&self) -> bool {
        self.out.contains(&format!("1 instances of {RULE}\n"))
    }

    /// The census summary, with its wrapped lines joined.
    fn census(&self) -> String {
        self.out.split_whitespace().collect::<Vec<_>>().join(" ")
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

/// The reproduction of HW-OBL-0038. A strict run over the scratch passes,
/// and one marker line on its authored decision is then one error of this
/// rule at that path, from `check` alone. `generate --check` names the same
/// path as orphaned, so the two verbs give one answer.
#[test]
fn a_marker_on_an_authored_document_is_an_error_from_check_alone() {
    let root = Root::new("decisive");
    let control = root.strict();
    assert_eq!(
        control.code,
        Some(0),
        "the control passes a strict run\n{}{}",
        control.out,
        control.err
    );
    assert!(control.of_rule().is_empty(), "{}", control.out);
    assert!(
        control.instanced(),
        "the control runs the rule\n{}",
        control.out
    );

    root.mark(&root.decision);
    let ran = root.strict();
    assert_eq!(
        ran.code,
        Some(1),
        "a strict run passed a document that left every check\n{}{}",
        ran.out,
        ran.err
    );
    // The census row reads `generated`, so the document left every other
    // check and the finding is this rule's and no other route's.
    assert!(
        ran.census()
            .contains(&format!("{} generated: `decision_pages`", root.decision)),
        "the census row of the marked decision\n{}",
        ran.out
    );
    let found = ran.of_rule();
    assert_eq!(found.len(), 1, "one finding of {RULE}\n{}", ran.out);
    let head = found[0].lines().next().expect("the finding has a location");
    assert_eq!(head, format!("{}:1:1 ✗ error", root.decision), "{found:?}");
    assert!(found[0].contains("`decision_pages`"), "{found:?}");
    assert!(
        found[0].contains("no projection declaration of this taxonomy can write this path"),
        "{found:?}"
    );
    // The finding is the one error of the run: the control had none.
    assert_eq!(
        ran.out.matches("✗ error").count(),
        2,
        "one error and its summary line\n{}",
        ran.out
    );
    assert_eq!(root.orphans(), vec![root.decision.clone()]);
}

/// A shelf whose index declaration was removed. The marked index of that
/// shelf is reported, and the index of a shelf another declaration with the
/// same `{shelf}` pattern still covers is not. A pattern matched as a
/// wildcard would claim both, and this case would pass for the wrong reason.
#[test]
fn the_index_of_a_shelf_whose_declaration_was_removed_is_an_error() {
    let root = Root::with_overlay("removed", |overlay| {
        let listed = "for: [decisions, obligations, ";
        assert!(overlay.contains(listed), "the overlay moved");
        overlay.replacen(listed, "for: [decisions, ", 1)
    });
    let index = |title: &str| {
        format!(
            "<!-- headwater:generated shelf_index. `headwater generate` writes this file, and \
             `headwater generate --check` holds it. Edit the corpus, not this file. -->\n\n# \
             {title}\n"
        )
    };
    root.write("docs/obligations/README.md", &index("The obligations"));
    root.write("docs/spec/README.md", &index("The specification series"));
    let ran = root.strict();
    let found = ran.of_rule();
    assert_eq!(found.len(), 1, "one finding of {RULE}\n{}", ran.out);
    assert!(
        found[0].starts_with("docs/obligations/README.md:1:1 "),
        "{found:?}"
    );
    assert!(found[0].contains("`shelf_index`"), "{found:?}");
    assert!(root
        .orphans()
        .contains(&"docs/obligations/README.md".to_string()));
}

/// The negative control: every file `generate` writes over the scratch is
/// claimed, so a strict run over the generated tree raises nothing from this
/// rule, and the instance is there, so the silence is a verdict.
#[test]
fn a_generated_tree_raises_nothing() {
    let root = Root::new("clean");
    let generated = root.run(&["generate"]);
    assert_eq!(generated.code, Some(0), "generate runs\n{generated:?}");
    let ran = root.strict();
    assert!(ran.instanced(), "the rule runs\n{}", ran.out);
    assert!(ran.of_rule().is_empty(), "{}", ran.out);
    // The generated files are there and censused as generated, so the
    // control reads claimed paths and not an empty set of marked files. The
    // index of the decisions shelf is the one to read: the scratch holds one
    // decision, and since #2328 no projection writes a document onto the
    // `spec_series` shelf, so that shelf's index is a reason and not a file.
    assert!(
        ran.census()
            .contains("docs/decisions/README.md generated: `shelf_index`"),
        "{}",
        ran.out
    );
    assert!(root.orphans().is_empty(), "generate --check agrees");
}

/// A warm run. The second marked file has no front matter, so it carries no
/// document and its row is in no read set: only the digest of the set in the
/// key moves. A key without it serves the pass from before the file arrived.
#[test]
fn a_warm_run_reports_a_marked_file_added_after_the_cache_was_written() {
    let root = Root::new("warm");
    let first = root.run(&["check", "--strict"]);
    assert_eq!(first.code, Some(0), "the cold run passes\n{first:?}");
    root.write(
        "docs/spec/stray.md",
        "<!-- headwater:generated shelf_index. Placed by hand. -->\n\n# A stray\n",
    );
    let second = root.run(&["check", "--strict"]);
    let found = second.of_rule();
    assert_eq!(found.len(), 1, "one finding of {RULE}\n{}", second.out);
    assert!(found[0].starts_with("docs/spec/stray.md:1:1 "), "{found:?}");
    assert_eq!(second.code, Some(1), "{second:?}");
}

/// A warm run where the one unclaimed file keeps its path and its marker
/// names another kind. The path set is the same, and the finding prints the
/// kind, so the key carries the kind too. A key over the paths alone serves the
/// finding that names the old kind.
#[test]
fn a_warm_run_names_the_kind_a_rewritten_marker_now_names() {
    let root = Root::new("rekind");
    let marker =
        |kind: &str| format!("<!-- headwater:generated {kind}. Placed by hand. -->\n\n# A stray\n");
    root.write("docs/spec/stray.md", &marker("shelf_index"));
    let first = root.run(&["check", "--strict"]);
    let found = first.of_rule();
    assert_eq!(found.len(), 1, "one finding of {RULE}\n{}", first.out);
    assert!(found[0].contains("`shelf_index`"), "{found:?}");
    root.write("docs/spec/stray.md", &marker("relation_view"));
    let second = root.run(&["check", "--strict"]);
    let found = second.of_rule();
    assert_eq!(found.len(), 1, "one finding of {RULE}\n{}", second.out);
    assert!(
        found[0].contains("`relation_view`"),
        "the warm run names the new kind\n{found:?}"
    );
    assert!(!found[0].contains("`shelf_index`"), "{found:?}");
}

/// An `agent_rules` declaration claims one path for each document on its
/// shelves, with `{name}` as the file stem of the document. The rule file of
/// the one decision is claimed, and a marked file whose stem names no document
/// is not. The output is under `docs/`, because the census reads only the
/// corpus root, and a rule file outside it is no row this rule can see.
#[test]
fn an_agent_rules_file_is_claimed_for_each_document_its_shelves_hold() {
    let root = Root::with_overlay("agent-rules", |overlay| {
        let list = "  projections:\n";
        assert!(overlay.contains(list), "the overlay moved");
        overlay.replacen(
            list,
            "  projections:\n    - kind: agent_rules\n      for: [decisions]\n      output: \
             \"docs/instructions/{name}.instructions.md\"\n      budget: {per_file: 600, \
             aggregate: 8192}\n",
            1,
        )
    });
    let rule_file = |stem: &str| format!("docs/instructions/{stem}.instructions.md");
    let marked = "<!-- headwater:generated agent_rules. Placed by hand. -->\n\nA pointer.\n";
    root.write(&rule_file("0001-a-ruling-that-stands"), marked);
    root.write(&rule_file("no-such-decision"), marked);
    let ran = root.strict();
    let found = ran.of_rule();
    assert_eq!(found.len(), 1, "one finding of {RULE}\n{}", ran.out);
    assert!(
        found[0].starts_with(&format!("{}:1:1 ", rule_file("no-such-decision"))),
        "{found:?}"
    );
}

/// `check` does not test whether the tree bears out a `delivered` entry, and
/// `generate` does (#2699). An entry whose path holds no marked file leaves the
/// report of a strict run as it was, and `generate --check` fails and names the
/// path and the package.
#[test]
fn an_entry_with_no_marked_file_is_refused_by_generate_and_not_by_check() {
    const PATH: &str = ".github/instructions/python.instructions.md";
    let root = Root::new("no-marked-file");
    let before = root.strict();
    assert_eq!(before.code, Some(0), "{}{}", before.out, before.err);
    let control = root.run(&["generate", "--check"]);
    assert!(!control.out.contains(PATH), "{}", control.out);

    let declaration = root.read(".headwater/taxonomy.yml");
    root.write(
        ".headwater/taxonomy.yml",
        &format!("{declaration}\ndelivered:\n  - path: {PATH}\n    by: headwater/standard\n"),
    );
    let after = root.strict();
    assert_eq!(after.code, Some(0), "{}{}", after.out, after.err);
    assert_eq!(after.out, before.out);

    let ran = root.run(&["generate", "--check"]);
    assert_eq!(ran.code, Some(1), "{}{}", ran.out, ran.err);
    let said = format!("{}{}", ran.out, ran.err);
    let said = said.split_whitespace().collect::<Vec<_>>().join(" ");
    assert!(
        said.contains(&format!("`path: {PATH}`, `by: headwater/standard`"))
            && said.contains("read no file with a generated-file marker at that path"),
        "{said}"
    );
}

/// A marker can name any text, so the article before the kind in the orphan
/// line follows the first letter and not a list of the kinds (#2699).
#[test]
fn an_orphan_line_has_the_article_of_the_kind_that_the_marker_names() {
    let root = Root::new("article");
    let text = root.read(&root.decision);
    root.write(
        &root.decision,
        &text.replacen(
            "---\n",
            "---\n\"headwater:generated\": \"index. Placed by hand.\"\n",
            1,
        ),
    );
    let ran = root.run(&["generate", "--check"]);
    assert_eq!(ran.code, Some(1), "{}{}", ran.out, ran.err);
    assert_eq!(root.orphans(), std::slice::from_ref(&root.decision));
    let said = ran.out.split_whitespace().collect::<Vec<_>>().join(" ");
    assert!(
        said.contains("carries an `index` generated-file marker"),
        "{said}"
    );
}
