// SPDX-License-Identifier: Apache-2.0
//! A `governs` pattern can open with `{consumer}/`, and it is then a pattern
//! of the repositories that take this corpus (#2988).
//!
//! # The defect this file exists for
//!
//! A hub publishes its rule files to other repositories, and holds no code of
//! its own. A decision for Java tests governs `**/src/test/**`, which matches
//! nothing in the hub. So a strict run of the hub failed, and `generate` left
//! the pattern out of the rule file with no message. The hub held sample files
//! so that each pattern matched one.
//!
//! # How each case is built
//!
//! Each case starts from the stub root, one decision whose `governs` block is
//! the case's own, a tracked `tools/run.py`, and a second `agent_rules`
//! projection for GitHub Copilot, so that both forms are read.

use crate::common;
use common::{fence, Ran, Root};
use std::path::Path;
use std::process::Command;

const STEM: &str = "0002-the-decision-for-the-consumers";
const DECISION: &str = "docs/decisions/0002-the-decision-for-the-consumers.md";
const ID: &str = "HW-DR-0002";
const COPILOT: &str = ".github/instructions/{name}.instructions.md";
const CODEX: &str = "{dir}/AGENTS.md";

/// The decision, with `relations` as the lines below `relations:`.
fn decision(relations: &str) -> String {
    format!(
        "---\nid: {ID}\ntitle: The decision for the consumers\nstatus: current\n\
         status_since: 2026-08-01\nlast_verified: 2026-08-01\nsummary: One decision that \
         governs the code of each consumer.\nprovenance:\n  warrant: asserted\n  \
         agency: human\n  evidence_basis: unevidenced\nrelations:\n{relations}---\n\n# The \
         decision for the consumers\n\n## Context\n\nA fixture.\n\n## Decision\n\nIt governs \
         the code.\n\n## Consequences\n\nThe check reads it.\n"
    )
}

/// One `governs` edge for each of `targets`.
fn governs(targets: &[&str]) -> String {
    let edges: String = targets
        .iter()
        .map(|target| format!("    - \"{target}\"\n"))
        .collect();
    format!("  governs:\n{edges}")
}

fn write(at: &Path, path: &str, text: &str) {
    let to = at.join(path);
    std::fs::create_dir_all(to.parent().expect("it has a parent")).expect("the directory is made");
    std::fs::write(to, text).expect("the file writes");
}

fn read(root: &Root, path: &str) -> String {
    std::fs::read_to_string(root.at.join(path)).unwrap_or_else(|why| panic!("{path}: {why}"))
}

/// The stub root with the decision, `tools/run.py`, and one more
/// `agent_rules` projection at `output`. A work tree where `git` is set.
fn root_with(label: &str, relations: &str, output: &str, git: bool) -> Root {
    let text = decision(relations);
    let projection = format!(
        "\n  projections:\n    - kind: agent_rules\n      output: \"{output}\"\n      budget: \
         {{per_file: 4096, aggregate: 163840}}\n"
    );
    let root = Root::shaped(label, move |at| {
        let overlay = at.join(".headwater/overlay.yml");
        let was = std::fs::read_to_string(&overlay).expect("the overlay reads");
        assert!(was.contains("\n  projections:\n"), "{was}");
        std::fs::write(&overlay, was.replacen("\n  projections:\n", &projection, 1))
            .expect("the overlay writes");
        write(at, DECISION, &text);
        // The stub's own decision, which a strict run reads too.
        let stub = "docs/decisions/0001-the-warrant-a-person-set.md";
        write(
            at,
            ".headwater/ids/decision_id/HW-DR-0001",
            &format!("{stub}\n"),
        );
        // The claim file, so that `identifier.claim.missing`, an error, does
        // not stand in for the finding a case reads.
        write(
            at,
            &format!(".headwater/ids/decision_id/{ID}"),
            &format!("{DECISION}\n"),
        );
        write(at, "tools/run.py", "print()\n");
    });
    if git {
        run_git(&root, &["init", "-q"]);
        run_git(&root, &["add", "-A"]);
    }
    root
}

fn root(label: &str, targets: &[&str]) -> Root {
    root_with(label, &governs(targets), COPILOT, true)
}

/// Run git at the root, fenced at its parent, and require it to succeed.
fn run_git(root: &Root, arguments: &[&str]) {
    let mut command = Command::new("git");
    command.arg("-C").arg(&root.at).args(arguments);
    fence(&mut command, &root.at);
    let output = command.output().expect("git runs");
    assert!(
        output.status.success(),
        "git {arguments:?}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

fn ok(ran: Ran) -> Ran {
    assert_eq!(ran.code, Some(0), "{}{}", ran.out, ran.err);
    ran
}

/// `text` with each run of white space as one space, because a report wraps.
fn flat(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The `applyTo` line of the Copilot rule, and the `paths` of the Claude rule.
fn forms(root: &Root) -> (String, Vec<String>) {
    let copilot = read(root, &COPILOT.replace("{name}", STEM));
    let claude = read(root, &format!(".claude/rules/{STEM}.md"));
    (
        copilot
            .lines()
            .find(|line| line.starts_with("applyTo:"))
            .unwrap_or_else(|| panic!("{copilot}"))
            .to_string(),
        claude
            .lines()
            .filter_map(|line| line.strip_prefix("  - "))
            .map(str::to_string)
            .collect(),
    )
}

/// The decisive case. No Java file is in the hub. A strict run passes, and
/// both forms hold both patterns, without the mark.
#[test]
fn a_page_whose_patterns_all_match_nothing_here_ships_every_pattern() {
    let root = root(
        "consumer-all",
        &["{consumer}/**/src/test/**", "{consumer}/**/*Test.java"],
    );
    ok(root.run(&["check", "--strict", "--no-cache"]));
    ok(root.run(&["generate"]));
    assert_eq!(
        forms(&root),
        (
            "applyTo: \"**/src/test/**,**/*Test.java\"".to_string(),
            vec![
                "'**/src/test/**'".to_string(),
                "'**/*Test.java'".to_string()
            ]
        )
    );
}

/// The findings of `rule`, each as its message, from `check --format json`.
fn found(root: &Root, rule: &str) -> Vec<String> {
    let ran = root.run(&["check", "--format", "json"]);
    assert!(matches!(ran.code, Some(0 | 1)), "{ran:?}");
    let report = headwater_yaml::load(&ran.out)
        .unwrap_or_else(|errors| panic!("one JSON document: {errors:?}\n{ran:?}"))
        .value;
    let text = |map: &headwater_yaml::Mapping, key: &str| {
        let value = &map.get(key).expect("the member").value;
        headwater_yaml::core_schema::as_str(value.as_scalar().expect("a scalar")).to_string()
    };
    report
        .as_map()
        .and_then(|map| map.get("findings"))
        .and_then(|findings| findings.value.as_seq())
        .expect("a list of findings")
        .iter()
        .filter_map(|finding| finding.value.as_map())
        .filter(|finding| text(finding, "rule") == rule)
        .map(|finding| {
            format!(
                "{}: {}",
                text(finding, "severity"),
                text(finding, "message")
            )
        })
        .collect()
}

fn unresolved(root: &Root) -> Vec<String> {
    found(root, "relation.target.unresolved")
}

const NOTHING_HERE: &str = "is for the consumers of this corpus, and it matches nothing here";

/// A page with both kinds of pattern keeps the declared order in both forms.
/// The text report names the pattern that matched nothing, and not the one
/// that matched.
#[test]
fn a_mixed_page_keeps_its_order_and_check_names_what_matched_nothing() {
    let root = root(
        "consumer-mixed",
        &[
            "{consumer}/**/src/test/**",
            "**/*.py",
            "{consumer}/tools/*.py",
            "{consumer}/build.gradle",
        ],
    );
    let checked = ok(root.run(&["check", "--strict", "--no-cache"]));
    let said = flat(&checked.out);
    assert!(
        said.contains(&format!("`**/src/test/**` {NOTHING_HERE}")),
        "{said}"
    );
    assert!(
        said.contains(&format!("`build.gradle` {NOTHING_HERE}")),
        "{said}"
    );
    assert_eq!(said.matches(NOTHING_HERE).count(), 2, "{said}");
    let generated = ok(root.run(&["generate"]));
    assert!(
        !generated.out.contains("does not state it"),
        "{}",
        generated.out
    );
    assert_eq!(
        forms(&root),
        (
            "applyTo: \"**/src/test/**,**/*.py,tools/*.py,build.gradle\"".to_string(),
            [
                "'**/src/test/**'",
                "'**/*.py'",
                "'tools/*.py'",
                "'/build.gradle'"
            ]
            .map(str::to_string)
            .to_vec()
        )
    );
    // Where it matches, it governs the file as any pattern does.
    let routed = ok(root.run(&["route", "edit", "tools/run.py"]));
    assert!(routed.out.contains(DECISION), "{}", routed.out);
}

/// Each row is one refused target, its relation, and the words that say why.
/// An unmarked pattern that matches nothing is the first of them.
#[test]
fn every_other_fault_is_still_an_error() {
    let rows = [
        ("**/src/test/**", "no file git tracks matches"),
        ("{consumer}", "holds no pattern"),
        ("{consumer}/", "holds no pattern"),
        ("{consumer}/.", "normalizes to nothing"),
        ("src/{consumer}/a.rs", "not the whole first segment"),
        ("{consumer}s/a.rs", "not the whole first segment"),
        ("{consumer}/{consumer}/a.rs", "not the whole first segment"),
        ("{root}/{consumer}/a.rs", "not the whole first segment"),
        ("{consumer}//etc/a.rs", "is absolute"),
        ("{consumer}/../a.rs", "climbs above"),
        ("{consumer}/**", "opens with a wildcard"),
        ("{consumer}/*", "opens with a wildcard"),
        ("{consumer}/*/a.rs", "opens with a wildcard"),
        ("{consumer}/{root}/a.rs", "not the root of a consumer"),
        ("{consumer}/{root:a}/a.rs", "not the root of a consumer"),
        ("{consumer}/a.rs#name", "names a region"),
    ];
    let targets: Vec<&str> = rows.iter().map(|(target, _)| *target).collect();
    let relations = format!(
        "{}    - [\"**/*.nomatch\", \"{{consumer}}/**/*.java\"]\n  traces_to:\n    - \
         \"{{consumer}}/**/*Test.java\"\n",
        governs(&targets)
    );
    let root = root_with("consumer-refused", &relations, COPILOT, true);
    let lines = unresolved(&root);
    for (target, why) in rows {
        let declared = format!("declares `governs: {target}`");
        let line = lines
            .iter()
            .find(|line| line.contains(&declared))
            .unwrap_or_else(|| panic!("{target}: {lines:#?}"));
        assert!(line.starts_with("error: "), "{line}");
        assert!(line.contains(why), "{target}: {line}");
    }
    let list = lines
        .iter()
        .find(|line| line.contains("declares `governs: **/*.nomatch, "))
        .unwrap_or_else(|| panic!("{lines:#?}"));
    assert!(list.contains("no file git tracks matches"), "{list}");
    let evidence = lines
        .iter()
        .find(|line| line.contains("declares `traces_to: "))
        .unwrap_or_else(|| panic!("{lines:#?}"));
    assert!(evidence.contains("`governance` family"), "{evidence}");
    assert_eq!(lines.len(), rows.len() + 2, "{lines:#?}");
}

/// Outside a git work tree a marked `**/` pattern has zero matches, and an
/// unmarked one is still an error.
#[test]
fn outside_git_a_marked_pattern_matches_nothing_and_is_no_error() {
    let relations = governs(&["{consumer}/**/*.java", "**/*.py"]);
    let root = root_with("consumer-no-git", &relations, COPILOT, false);
    let lines = unresolved(&root);
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert!(lines[0].contains("governs: **/*.py"), "{lines:?}");
}

fn suspects(root: &Root) -> Vec<String> {
    found(root, "relation.target.suspect")
}

/// `check --fix --change` over a manifest that re-verifies the decision, and
/// that names `target` as read again.
fn fix_under(root: &Root, target: &str) {
    let manifest = root.at.join("manifest");
    std::fs::write(
        &manifest,
        format!("headwater change 1\nverified\t{DECISION}\nverified\t{DECISION}\t{target}\n"),
    )
    .expect("the manifest writes");
    let manifest = manifest.to_string_lossy().into_owned();
    ok(root.run(&["check", "--fix", "--change", &manifest]));
}

/// An edge that reaches nothing takes no stamp and no finding, alone and in a
/// list. Once a file matches, the baseline stamps it. Once the file is gone,
/// there is again no finding.
#[test]
fn an_edge_that_reaches_nothing_takes_no_stamp_and_no_finding() {
    let relations = format!(
        "{}    - [\"{{consumer}}/**/*.kt\", \"{{consumer}}/**/*.kts\"]\n",
        governs(&["{consumer}/**/*Test.java"])
    );
    let root = root_with("consumer-stamp", &relations, COPILOT, true);
    let before = read(&root, DECISION);
    ok(root.run(&["check", "--fix", "--baseline"]));
    fix_under(&root, "**/*Test.java");
    assert_eq!(read(&root, DECISION), before);
    assert_eq!(suspects(&root), Vec::<String>::new());

    write(&root.at, "src/test/ATest.java", "class ATest {}\n");
    run_git(&root, &["add", "src"]);
    ok(root.run(&["check", "--fix", "--baseline"]));
    let text = read(&root, DECISION);
    assert_eq!(text.matches("verified_as: baseline").count(), 1, "{text}");
    assert!(
        text.contains("to: \"{consumer}/**/*Test.java\""),
        "the mark stays: {text}"
    );
    assert_eq!(suspects(&root), Vec::<String>::new());

    std::fs::remove_file(root.at.join("src/test/ATest.java")).expect("the file goes");
    assert_eq!(suspects(&root), Vec::<String>::new());
    assert_eq!(unresolved(&root), Vec::<String>::new());
}

/// A marked pattern that matches its own page alone takes no stamp, and the
/// unmarked pattern beside it does, and goes suspect when a file is added.
#[test]
fn a_marked_pattern_over_its_own_page_alone_takes_no_stamp() {
    let root = root(
        "consumer-own-page",
        &[
            "{consumer}/docs/decisions/*-consumers.md",
            "docs/decisions/0002-*.md",
        ],
    );
    ok(root.run(&["check", "--fix", "--baseline"]));
    let text = read(&root, DECISION);
    assert_eq!(text.matches("verified_as: baseline").count(), 1, "{text}");
    assert!(
        text.contains("- \"{consumer}/docs/decisions/*-consumers.md\"\n"),
        "the marked edge is as written: {text}"
    );
    // One added file, which both patterns match.
    let beside = "docs/decisions/0002-more-for-the-consumers.md";
    write(&root.at, beside, "A page.\n");
    let lines = suspects(&root);
    assert!(
        lines
            .iter()
            .any(|line| line.contains("docs/decisions/0002-*.md")),
        "{lines:#?}"
    );
}

/// `generate` names each target that the rule files leave out, each member of
/// a list included, and `--check` says the same. Neither exit status moves.
#[test]
fn generate_names_each_target_that_a_rule_file_leaves_out() {
    let relations = format!(
        "{}    - [\"**/*.gone\", \"tools/run.py\"]\n",
        governs(&["**/*.py", "**/src/main/**"])
    );
    let root = root_with("consumer-left-out", &relations, COPILOT, true);
    let copilot = COPILOT.replace("{name}", STEM);
    let claude = format!(".claude/rules/{STEM}.md");
    let wrote = ok(root.run(&["generate"]));
    let held = ok(root.run(&["generate", "--check"]));
    for said in [flat(&wrote.out), flat(&held.out)] {
        for target in ["**/src/main/**", "**/*.gone", "tools/run.py"] {
            for file in [&copilot, &claude] {
                let how = match target {
                    "**/src/main/**" => ", which binds nothing here",
                    _ => " in a list that binds nothing here",
                };
                let line =
                    format!("governs `{target}`{how}, so `{file}` does not state it. HW-DR-0210");
                assert_eq!(said.matches(&line).count(), 1, "{line}\n{said}");
            }
        }
        assert!(!said.contains("no file is written for it"), "{said}");
    }
    assert_eq!(forms(&root).0, "applyTo: \"**/*.py\"");
}

/// A member of a list that binds nothing can be a target of its own too, and
/// then the rule file states it, so no line says that the file does not.
/// Each form of the output reads the same rule.
#[test]
fn generate_names_no_target_that_the_rule_file_states() {
    let relations = format!(
        "{}    - [\"tools/./run.py\", \"nope.py\"]\n    - [\"{{consumer}}/**/*.go\", \"typo/**\"]\n",
        governs(&[
            "tools/run.py",
            "{consumer}/tools/run.py",
            "{consumer}/**/*.go",
            "{consumer}/**",
        ])
    );
    let lines = |said: &str| -> Vec<String> {
        said.split("this source governs `")
            .skip(1)
            .map(|line| line.split('`').next().unwrap_or_default().to_string())
            .collect()
    };
    let root = root_with("consumer-stated-too", &relations, COPILOT, true);
    let said = flat(&ok(root.run(&["generate"])).out);
    assert_eq!(
        forms(&root),
        (
            "applyTo: \"tools/run.py,**/*.go\"".to_string(),
            vec!["'tools/run.py'".to_string(), "'**/*.go'".to_string()]
        )
    );
    let left = ["{consumer}/**", "nope.py", "typo/**"];
    assert_eq!(lines(&said), [left, left].concat(), "{said}");
    // The one target that has the mark and binds nothing is not told to add it.
    assert!(
        said.contains("says why it binds nothing. Correct the target agent_rules "),
        "{said}"
    );

    // No entry of a directory file states a pattern for the consumers that
    // matches nothing here, so each statement of that pattern is named.
    let root = root_with("consumer-stated-directory", &relations, CODEX, true);
    let said = flat(&ok(root.run(&["generate"])).out);
    assert!(read(&root, "tools/AGENTS.md").contains("`tools/run.py`"));
    let directory: Vec<String> = lines(&said)
        .into_iter()
        .filter(|target| target.contains("run.py"))
        .collect();
    assert!(directory.is_empty(), "{said}");
    assert!(
        said.contains("governs `nope.py` in a list that binds nothing here, so `AGENTS.md`"),
        "{said}"
    );
    assert!(
        said.contains(
            "governs `{consumer}/**/*.go` in a list that binds nothing here, so `AGENTS.md` does \
             not state it"
        ),
        "{said}"
    );
}

/// A page that gets no file is named too.
#[test]
fn generate_names_a_page_that_gets_no_file() {
    let root = root("consumer-no-file", &["**/src/main/**"]);
    let wrote = ok(root.run(&["generate"]));
    let said = flat(&wrote.out);
    let line = format!(
        "governs `**/src/main/**`, which binds nothing here, so `.claude/rules/{STEM}.md` does \
         not state it, and no target of this source binds, so no file is written for it."
    );
    assert!(said.contains(&line), "{said}");
    assert!(!root.at.join(format!(".claude/rules/{STEM}.md")).exists());
}

/// A marked `AGENTS.md` of an earlier run goes when its pattern no longer
/// matches, and it is not an orphan that stops the run.
#[test]
fn a_directory_file_goes_when_its_marked_pattern_stops_matching() {
    let root = root_with(
        "consumer-directory",
        &governs(&["{consumer}/svc/api/**", "tools/*.py"]),
        CODEX,
        true,
    );
    let file = "svc/api/AGENTS.md";
    ok(root.run(&["generate"]));
    assert!(!root.at.join("svc").exists(), "no directory for no code");

    write(&root.at, "svc/api/a.java", "class A {}\n");
    ok(root.run(&["generate"]));
    assert!(read(&root, file).contains("`svc/api/**`"));
    ok(root.run(&["generate", "--check"]));

    std::fs::remove_file(root.at.join("svc/api/a.java")).expect("the file goes");
    // The generated file is under its own pattern, and it does not keep itself.
    let stale = root.run(&["generate", "--check"]);
    assert_eq!(stale.code, Some(1), "{stale:?}");
    let removed = ok(root.run(&["generate"]));
    assert!(!root.at.join(file).exists(), "{}", removed.out);
    assert!(
        flat(&removed.out).contains(
            "governs `svc/api/**` for the consumers of this corpus, and no other file here \
             matches it, so `svc/api/AGENTS.md` does not state it. HW-DR-0210"
        ),
        "{}",
        removed.out
    );
    ok(root.run(&["generate", "--check"]));
}

/// A warm cache follows the mark in both directions, and it gives what a cold
/// run gives.
#[test]
fn a_warm_cache_follows_the_mark() {
    let root = root("consumer-warm", &["**/*Test.java"]);
    let marked = read(&root, DECISION).replace("\"**/", "\"{consumer}/**/");
    let plain = read(&root, DECISION);
    for (text, expected) in [(&plain, 1), (&marked, 0), (&plain, 1), (&marked, 0)] {
        write(&root.at, DECISION, text);
        assert_eq!(unresolved(&root).len(), expected);
        let warm = root.run(&["check"]);
        let cold = root.run(&["check", "--no-cache"]);
        assert_eq!(warm.code, cold.code);
        assert_eq!(warm.out, cold.out);
    }
}

/// `headwater new` takes a marked target, and the file it writes reads back.
/// `explain` says whose the pattern is and that it reaches nothing.
#[test]
fn new_and_explain_accept_a_pattern_for_the_consumers() {
    let root = root("consumer-new", &["tools/*.py"]);
    let made = ok(root.run(&[
        "new",
        "decision",
        "--title",
        "A rule for Java tests",
        "--relates",
        "governs={consumer}/**/*Test.java",
    ]));
    assert!(
        flat(&made.out).contains(&format!(
            "it reaches 0 entries it {}",
            NOTHING_HERE.trim_start_matches("it ")
        )),
        "{}",
        made.out
    );
    let path = made
        .out
        .lines()
        .find_map(|line| line.strip_prefix("wrote "))
        .expect("the file is named")
        .to_string();
    let text = read(&root, &path);
    assert!(text.contains("\"{consumer}/**/*Test.java\""), "{text}");
    assert_eq!(unresolved(&root), Vec::<String>::new());
    let explained = ok(root.run(&["explain", &path]));
    assert!(
        flat(&explained.out).contains("(for the consumers of this corpus, reaches 0 entries)"),
        "{}",
        explained.out
    );
    let other = ok(root.run(&["explain", ID]));
    assert!(other.out.contains("(reaches 1 entry)"), "{}", other.out);
}

/// `explain` marks each member of a list that is for the consumers.
#[test]
fn explain_marks_each_member_of_a_list() {
    let relations = "  governs:\n    - [\"{consumer}/**/*.java\", \"tools/*.py\"]\n";
    let root = root_with("consumer-list", relations, COPILOT, true);
    assert_eq!(unresolved(&root), Vec::<String>::new());
    let explained = ok(root.run(&["explain", ID]));
    assert!(
        flat(&explained.out).contains(
            "(reaches 1 entries — **/*.java for the consumers of this corpus: 0, tools/*.py: 1)"
        ),
        "{}",
        explained.out
    );
}

/// One pattern that a list holds with the mark and without it is in a rule file
/// once, because both spellings are one pattern at the top level.
#[test]
fn a_pattern_written_with_the_mark_and_without_it_is_stated_once() {
    let relations = "  governs:\n    - [\"{consumer}/tools/*.py\", \"tools/*.py\"]\n";
    for (output, file) in [
        (COPILOT, COPILOT.replace("{name}", STEM)),
        (CODEX, "tools/AGENTS.md".to_string()),
    ] {
        let root = root_with("consumer-twice", relations, output, true);
        ok(root.run(&["generate"]));
        let text = read(&root, &file);
        assert_eq!(text.matches("tools/*.py").count(), 1, "{text}");
    }
}
