// SPDX-License-Identifier: Apache-2.0
//! A decision at `superseded` that no document replaces by a link (#2404).
//!
//! The check crate holds the rule against a fixture tree, one document for
//! each case. This file holds it over this repository's own taxonomy, together
//! with every surface that an agent reads: the finding is a warning that
//! passes `--strict`, `--fix` writes nothing for it, and `explain`, `route`
//! and the generated rule file say that no replacement in force is named.
//! The engine knows only that no link says so, and not that no document
//! replaced this one.

use std::path::{Path, PathBuf};
use std::process::Command;

const RULE: &str = "lifecycle.successor.absent";

/// The pinned date every run here takes, so the fix cannot read a clock.
const NOW: &str = "2026-12-27";

/// What every surface says of the orphan, and what none of them says.
const SAID: &str = "no replacement in force is named";
const UNSAID: &str = "othing replaced it";

/// The output with each run of whitespace folded to one space, so a finding
/// reads as one sentence wherever the report wrapped it.
fn flat(out: &str) -> String {
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn repository() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../..")
        .canonicalize()
        .expect("the repository root resolves")
}

struct Root {
    at: PathBuf,
}

#[derive(Debug)]
struct Ran {
    code: Option<i32>,
    out: String,
    err: String,
}

impl Root {
    /// The label keeps two cases apart: cargo runs them as threads of one
    /// process, so the pid alone names one directory for both.
    fn new(label: &str) -> Root {
        let at = std::env::temp_dir().join(format!(
            "headwater-cli-superseded-names-none-{}-{label}",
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
        for file in [".headwater/taxonomy.yml", ".headwater/overlay.yml"] {
            std::fs::copy(repository.join(file), at.join(file)).expect("the declaration copies");
        }
        let root = Root { at };
        let resolved = root.run(&["taxonomy", "resolve"]);
        assert_eq!(resolved.code, Some(0), "the fixture resolves\n{resolved:?}");
        root
    }

    /// Scaffold one decision and return its path and its identifier.
    fn decision(&self, title: &str) -> (PathBuf, String) {
        let before = self.decisions();
        let made = self.run(&["new", "decision", "--title", title]);
        assert_eq!(made.code, Some(0), "the decision scaffolds\n{made:?}");
        let path = self
            .decisions()
            .into_iter()
            .find(|path| !before.contains(path))
            .expect("the scaffolder wrote a document");
        let text = std::fs::read_to_string(&path).expect("the document reads");
        let id = text
            .lines()
            .find_map(|line| line.strip_prefix("id: "))
            .expect("the scaffolder wrote an identifier")
            .trim()
            .to_string();
        (path, id)
    }

    fn decisions(&self) -> Vec<PathBuf> {
        match std::fs::read_dir(self.at.join("docs/decisions")) {
            Ok(entries) => entries
                .map(|entry| entry.expect("the entry reads").path())
                .filter(|path| path.extension().is_some_and(|kind| kind == "md"))
                .collect(),
            Err(_) => Vec::new(),
        }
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
}

impl Drop for Root {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.at);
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

/// Write `key: value` into the front matter of `path`, replacing the line
/// that opens with `key:` or adding one before the block closes.
fn set_facet(path: &Path, key: &str, value: &str) {
    let text = std::fs::read_to_string(path).expect("the document reads");
    let body = text
        .strip_prefix("---\n")
        .expect("the document opens a block");
    let (block, rest) = body.split_once("\n---\n").expect("the block closes");
    let prefix = format!("{key}:");
    let mut lines: Vec<String> = block.lines().map(str::to_string).collect();
    match lines.iter().position(|line| line.starts_with(&prefix)) {
        Some(at) => lines[at] = format!("{key}: {value}"),
        None => lines.push(format!("{key}: {value}")),
    }
    std::fs::write(path, format!("---\n{}\n---\n{rest}", lines.join("\n")))
        .expect("the document writes");
}

/// Put `lines` into the front matter of `path`, before the block closes.
fn into_front_matter(path: &Path, lines: &str) {
    let text = std::fs::read_to_string(path).expect("the document reads");
    let body = text
        .strip_prefix("---\n")
        .expect("the document opens a block");
    let (block, rest) = body.split_once("\n---\n").expect("the block closes");
    std::fs::write(path, format!("---\n{block}\n{lines}---\n{rest}")).expect("the document writes");
}

/// The rule file that `headwater generate` writes for `document`.
fn rule_file(root: &Root, document: &Path) -> String {
    let generated = root.run(&["generate"]);
    assert_eq!(generated.code, Some(0), "generate runs\n{generated:?}");
    let name = document.file_name().expect("a document has a name");
    std::fs::read_to_string(root.at.join(".claude/rules").join(name)).expect("the rule file reads")
}

#[test]
fn a_superseded_decision_with_no_link_is_one_warning_and_no_surface_says_nothing_replaced_it() {
    let root = Root::new("orphan");
    // The files that the overlay's language regime lists outside the corpus
    // root, so that nothing else decides the exit status.
    for file in [
        "README.md",
        ".github/CONTRIBUTING.md",
        ".github/SECURITY.md",
        ".github/ISSUE_TEMPLATE/issue.md",
    ] {
        let to = root.at.join(file);
        std::fs::create_dir_all(to.parent().expect("a parent")).expect("the directory is made");
        std::fs::copy(repository().join(file), &to).expect("the outside-root file copies");
    }
    // One entry for each scope pattern of the overlay, which
    // `relation.scope.unmatched` reads against the tree.
    for file in [
        ".claude/agents/one.md",
        ".claude/hooks/one.sh",
        ".claude/skills/one.md",
        ".githooks/one.sh",
        "engine/crates/one/src/lib.rs",
        "engine/crates/cli/harness/one.sh",
        "site/one.txt",
        "tools/one.sh",
    ] {
        let to = root.at.join(file);
        std::fs::create_dir_all(to.parent().expect("a parent")).expect("the directory is made");
        std::fs::write(&to, "").expect("the entry writes");
    }
    std::fs::create_dir_all(root.at.join("src")).expect("the directory is made");
    std::fs::write(root.at.join("src/store.rs"), "fn main() {}\n").expect("the source writes");
    let (orphan, id) = root.decision("Every record is stored in one file");
    set_facet(&orphan, "status", "superseded");
    set_facet(&orphan, "status_since", "2026-07-01");
    into_front_matter(&orphan, "relations:\n  governs:\n    - src/store.rs\n");
    let before = std::fs::read_to_string(&orphan).expect("the decision reads");
    let line = 1 + before
        .lines()
        .position(|line| line.starts_with("status: "))
        .expect("the state key");

    let checked = root.run(&["check", "--strict", "--no-cache", "--now", NOW]);
    assert_eq!(
        checked.out.matches(&format!("{RULE}: ")).count(),
        1,
        "one finding\n{}{}",
        checked.out,
        checked.err
    );
    // The report prints forward slashes on every host.
    let relative = orphan
        .strip_prefix(&root.at)
        .expect("under the root")
        .display()
        .to_string()
        .replace('\\', "/");
    let told = flat(&checked.out);
    assert!(
        told.contains(&format!(
            "{relative}:{line}:1 \u{25b2} warn {RULE}: `{id}` stands at `superseded`, the state \
             that `supersedes` sets on the document it replaces, and no document is named as its \
             replacement"
        )),
        "a warning at the state key\n{}",
        checked.out
    );
    assert!(
        told.contains("Where the state `superseded` is not committed yet, `deprecated` can stand in its place"),
        "{}",
        checked.out
    );
    assert_eq!(
        checked.code,
        Some(0),
        "a warning that no control names passes a strict run\n{}{}",
        checked.out,
        checked.err
    );

    root.run(&["check", "--fix", "--no-cache", "--now", NOW]);
    assert_eq!(
        std::fs::read_to_string(&orphan).expect("the decision reads"),
        before,
        "`--fix` writes nothing"
    );

    let explained = root.run(&["explain", &id]);
    let routed = root.run(&["route", "change src/store.rs"]);
    for (surface, text) in [
        ("explain", flat(&explained.out)),
        ("route", flat(&routed.out)),
        ("the rule file", rule_file(&root, &orphan)),
    ] {
        assert!(text.contains(SAID), "{surface}\n{text}");
        assert!(!text.contains(UNSAID), "{surface}\n{text}");
    }

    // The successor alone writes the link. The finding goes, and the agent
    // text names the successor.
    let (successor, _) = root.decision("Every record is stored in one table");
    set_facet(&successor, "status", "current");
    set_facet(&successor, "status_since", "2026-07-01");
    into_front_matter(
        &successor,
        &format!("relations:\n  supersedes:\n    - {id}\n"),
    );
    let named = format!(
        "docs/decisions/{}",
        successor.file_name().expect("a name").to_string_lossy()
    );
    let checked = root.run(&["check", "--no-cache", "--now", NOW]);
    assert!(
        !checked.out.contains(&format!("{RULE}: ")),
        "the successor's half is enough\n{}",
        checked.out
    );
    let explained = root.run(&["explain", &id]);
    let routed = root.run(&["route", "change src/store.rs"]);
    for (surface, text) in [
        ("explain", flat(&explained.out)),
        ("route", flat(&routed.out)),
        ("the rule file", rule_file(&root, &orphan)),
    ] {
        assert!(text.contains(&named), "{surface}\n{text}");
        assert!(!text.contains(SAID), "{surface}\n{text}");
    }
}

/// The directive the remedy prints is one the engine reads: a decision whose
/// state is committed records in its body that no document replaced it, and
/// the finding is suppressed although it stands on a front-matter line.
#[test]
fn the_directive_that_the_remedy_names_suppresses_the_finding() {
    let root = Root::new("directive");
    let (orphan, _) = root.decision("A ruling that was withdrawn and not replaced");
    set_facet(&orphan, "status", "superseded");
    set_facet(&orphan, "status_since", "2026-07-01");
    let reported = |root: &Root| {
        // The report lists a suppressed finding under a heading of its own.
        let ran = root.run(&["check", "--no-cache", "--now", NOW]);
        let live = ran.out.split("\nnot reported\n").next().expect("a part");
        flat(live).contains("no document is named as its replacement")
    };
    assert!(reported(&root), "the finding stands before the directive");
    let mut text = std::fs::read_to_string(&orphan).expect("the decision reads");
    text.push_str(&format!(
        "\n<!-- headwater allow={RULE} scope=file until=2027-12-31 reason=accepted_deviation note=the ruling was withdrawn -->\n"
    ));
    std::fs::write(&orphan, text).expect("the decision writes");
    assert!(!reported(&root), "the directive suppresses it");
}
