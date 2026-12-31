// SPDX-License-Identifier: Apache-2.0
//! A projection that names the agent tools it is for, and the selection of the
//! repository that takes it (#2791, HW-DR-0202).
//!
//! # The defect this file exists for
//!
//! A package that wants to write agent rule files by default has one list of
//! projections for every adopter. Each tool reads its rules from another
//! folder, so an entry for one tool put files into a repository that uses
//! another one, and those files were for nobody.
//!
//! # Why these cases drive the binary
//!
//! Each claim is about a sequence of commands: which files `generate` writes
//! after a resolve, what `check --strict` makes of a selection that moved with
//! no resolve, and what `taxonomy diff` counts. The scratch package is the
//! vendored `headwater/standard` with its own `agent_rules` entries replaced by
//! the ones of the case. `default_agent_rules.rs` holds the entries that ship.

use crate::declared_namespace::{Corpus, DECLARATION, LOCK, OVERLAY, STANDARD};

const CLAUDE: &str = "{kind: agent_rules, for: [decisions], output: \".claude/rules/{id}.md\", budget: {per_file: 2048, aggregate: 196608}, harness: [claude-code, unselected]}";
const COPILOT: &str = "{kind: agent_rules, for: [decisions], output: \".github/instructions/{id}.instructions.md\", budget: {per_file: 2048, aggregate: 196608}, harness: [copilot-cli]}";
const CODEX: &str = "{kind: agent_rules, for: [decisions], output: \"{dir}/AGENTS.md\", budget: {per_file: 8192, aggregate: 196608}, harness: [codex]}";

const CLAUDE_FILE: &str = ".claude/rules/ACME-DR-0001.md";
const COPILOT_FILE: &str = ".github/instructions/ACME-DR-0001.instructions.md";
const CODEX_FILE: &str = "src/api/AGENTS.md";
const FILES: [&str; 3] = [CLAUDE_FILE, COPILOT_FILE, CODEX_FILE];

const DOCUMENT: &str = "---\nid: ACME-DR-0001\nstatus: draft\nstatus_since: 2026-12-01\nsummary: Every handler under the API folder answers in JSON.\nlast_verified: 2026-12-01\nprovenance:\n  warrant: asserted\n  drafted_by: a-test\nrelations:\n  governs:\n    - src/api/**\n---\n\n# The API answers in JSON\n\n## Context\n\nTwo clients read the API.\n\n## Decision\n\nEach handler answers in JSON.\n\n## Consequences\n\nA client needs one parser.\n";

/// A corpus whose package declares `entries` after its own projection, and
/// whose one document governs `src/api/**`. It is not resolved yet.
fn governed(label: &str, entries: &[&str], overlay: Option<&str>) -> Corpus {
    let corpus = Corpus::new(&format!("harness-{label}"), Some("ACME"), overlay);
    std::fs::remove_file(corpus.0.join("docs/a.md")).expect("the page of the pattern goes");
    corpus.write("docs/decisions/0001-the-api-answers-in-json.md", DOCUMENT);
    corpus.write(
        ".headwater/ids/decision_id/ACME-DR-0001",
        "docs/decisions/0001-the-api-answers-in-json.md\n",
    );
    corpus.write("src/api/x.rs", "fn main() {}\n");
    package(&corpus, entries);
    corpus
}

/// Put `entries` in place of the `agent_rules` of the vendored package, after
/// its other projections.
fn package(corpus: &Corpus, entries: &[&str]) {
    let path = format!("{STANDARD}/taxonomy.yml");
    let text = corpus.read(&path);
    let (before, after) = text
        .split_once("\nprojections:\n")
        .expect("the package declares projections");
    let (block, rest) = after.split_once("\n\n").expect("the block ends");
    let shipped = |line: &&str| line.contains("kind: agent_rules");
    assert_eq!(
        block.lines().filter(shipped).count(),
        3,
        "the package ships one entry for each tool"
    );
    let own: Vec<&str> = block.lines().filter(|line| !shipped(line)).collect();
    let own = own.join("\n");
    let more: String = entries
        .iter()
        .map(|entry| format!("\n  - {entry}"))
        .collect();
    corpus.write(
        &path,
        &format!("{before}\nprojections:\n{own}{more}\n\n{rest}"),
    );
}

/// Write `harness: <value>` as the one selection line, or take the line out.
fn select(corpus: &Corpus, value: Option<&str>) {
    let text: String = corpus
        .read(DECLARATION)
        .lines()
        .filter(|line| !line.starts_with("harness:"))
        .map(|line| format!("{line}\n"))
        .collect();
    let line = value.map_or(String::new(), |value| format!("harness: {value}\n"));
    corpus.write(DECLARATION, &format!("{text}{line}"));
}

/// The rule files on disk, in the order of [`FILES`].
fn on_disk(corpus: &Corpus) -> Vec<&'static str> {
    FILES
        .into_iter()
        .filter(|path| corpus.0.join(path).exists())
        .collect()
}

/// **The decisive case.** The files follow the selection, and a selection that
/// moved with no resolve is a stale lock and not a silent one.
#[test]
fn a_projection_writes_for_the_selected_tool_alone_and_a_moved_selection_is_a_stale_lock() {
    let corpus = governed("decisive", &[CLAUDE, COPILOT, CODEX], None);
    select(&corpus, Some("copilot-cli"));
    corpus.passes(&["taxonomy", "resolve"]);
    corpus.passes(&["generate"]);
    assert_eq!(on_disk(&corpus), [COPILOT_FILE]);
    assert!(!corpus.0.join(".claude").exists());
    corpus.passes(&["check", "--strict"]);
    corpus.passes(&["generate", "--check"]);

    select(&corpus, Some("claude-code"));
    let stale = corpus.run(&["check", "--strict"]);
    let text = stale.flat();
    assert_eq!(stale.code, Some(1), "{text}");
    for needle in [
        "taxonomy.lock.stale",
        "it selects the agent tool `claude-code`",
        "the lock was resolved for `copilot-cli`",
    ] {
        assert!(text.contains(needle), "`{needle}` in: {text}");
    }
    assert_eq!(
        corpus.run(&["taxonomy", "resolve", "--check"]).code,
        Some(1)
    );

    corpus.passes(&["taxonomy", "resolve"]);
    let leftover = corpus.run(&["generate"]);
    assert_eq!(leftover.code, Some(1), "{}", leftover.flat());
    assert!(
        leftover.flat().contains(COPILOT_FILE),
        "the file of the earlier tool is named: {}",
        leftover.flat()
    );
    assert!(!corpus.0.join(CLAUDE_FILE).exists(), "it writes nothing");
    std::fs::remove_file(corpus.0.join(COPILOT_FILE)).expect("a person deletes it");
    corpus.passes(&["generate"]);
    assert_eq!(on_disk(&corpus), [CLAUDE_FILE]);
    corpus.passes(&["check", "--strict"]);
}

/// Each selection keeps its own entry, and a declaration with no line keeps
/// the entry that names `unselected`. The lock records which of them applied,
/// and a line that was added or removed makes it stale.
#[test]
fn each_selection_keeps_its_own_entry_and_no_line_keeps_the_unselected_one() {
    let corpus = governed("each", &[CLAUDE, COPILOT, CODEX], None);
    for (line, recorded, file) in [
        (None, "unselected", CLAUDE_FILE),
        (Some("codex"), "codex", CODEX_FILE),
        (Some("copilot-cli"), "copilot-cli", COPILOT_FILE),
        (None, "unselected", CLAUDE_FILE),
        (Some("claude-code"), "claude-code", CLAUDE_FILE),
    ] {
        select(&corpus, line);
        if corpus.0.join(LOCK).exists() {
            let text = corpus.run(&["check", "--strict"]).flat();
            assert!(text.contains("taxonomy.lock.stale"), "{line:?}: {text}");
        }
        corpus.passes(&["taxonomy", "resolve"]);
        assert!(
            corpus
                .read(LOCK)
                .contains(&format!("\nharness: \"{recorded}\"\n")),
            "{line:?}: {}",
            corpus.read(LOCK)
        );
        for path in on_disk(&corpus) {
            if path != file {
                let leftover = corpus.run(&["generate"]);
                assert_eq!(leftover.code, Some(1), "{line:?}: {}", leftover.flat());
                assert!(leftover.flat().contains(path), "{line:?}: {path}");
            }
            std::fs::remove_file(corpus.0.join(path)).expect("the earlier file goes");
        }
        corpus.passes(&["generate"]);
        assert_eq!(on_disk(&corpus), [file], "{line:?}");
        corpus.passes(&["check", "--strict"]);
    }
}

/// An entry with no member writes its files under every selection, beside the
/// entry of the selected tool.
#[test]
fn an_entry_that_names_no_tool_is_kept_under_every_selection() {
    let always = COPILOT.replace(", harness: [copilot-cli]", "");
    assert_ne!(always, COPILOT);
    let corpus = governed("always", &[CODEX, &always], None);
    for line in [None, Some("claude-code"), Some("copilot-cli")] {
        select(&corpus, line);
        corpus.passes(&["taxonomy", "resolve"]);
        corpus.passes(&["generate"]);
        assert_eq!(on_disk(&corpus), [COPILOT_FILE], "{line:?}");
    }
    select(&corpus, Some("codex"));
    corpus.passes(&["taxonomy", "resolve"]);
    corpus.passes(&["generate"]);
    assert_eq!(on_disk(&corpus), [COPILOT_FILE, CODEX_FILE]);
}

/// Where no projection names a tool, the selection decides nothing: the lock
/// has one text under every selection and holds no record, and a value that
/// names no tool still resolves and passes, as it did before.
#[test]
fn a_taxonomy_that_names_no_tool_has_one_lock_whatever_the_line_says() {
    let corpus = governed("bytes", &[], None);
    corpus.passes(&["taxonomy", "resolve"]);
    let plain = corpus.read(LOCK);
    assert!(!plain.contains("harness"), "{plain}");
    corpus.passes(&["generate"]);
    for line in ["claude-code", "copilot-cli", "codex", "cursor", "[codex]"] {
        select(&corpus, Some(line));
        corpus.passes(&["check", "--strict"]);
        corpus.passes(&["taxonomy", "resolve"]);
        assert_eq!(corpus.read(LOCK), plain, "{line}");
    }
}

/// A value that names no tool is refused where a projection depends on it, at
/// a resolve and at a check of the lock that an earlier value made.
#[test]
fn a_line_that_names_no_tool_is_refused_where_a_projection_names_one() {
    let corpus = governed("unreadable", &[CLAUDE, COPILOT], None);
    corpus.passes(&["taxonomy", "resolve"]);
    corpus.passes(&["generate"]);
    let before = corpus.read(LOCK);
    for (line, found) in [
        ("cursor", "holds `cursor`"),
        ("unselected", "holds `unselected`"),
        ("[codex]", "holds a sequence"),
    ] {
        select(&corpus, Some(line));
        let refused = corpus.run(&["taxonomy", "resolve"]);
        let text = refused.flat();
        assert_eq!(refused.code, Some(1), "{line}: {text}");
        for needle in [
            DECLARATION,
            found,
            "one of `claude-code`, `copilot-cli`, `codex`",
        ] {
            assert!(text.contains(needle), "{line}: `{needle}` in: {text}");
        }
        assert_eq!(corpus.read(LOCK), before, "{line}: the lock stays");
        for verb in [
            &["taxonomy", "resolve", "--check"][..],
            &["taxonomy", "validate"],
        ] {
            let ran = corpus.run(verb);
            assert_eq!(ran.code, Some(1), "{line} {verb:?}");
            assert!(
                ran.flat().contains(found),
                "{line} {verb:?}: {}",
                ran.flat()
            );
        }
        let stale = corpus.run(&["check", "--strict"]);
        let text = stale.flat();
        assert_eq!(stale.code, Some(1), "{line}: {text}");
        assert!(
            text.contains("taxonomy.lock.stale") && text.contains(found),
            "{line}: {text}"
        );
    }
}

/// `remove_from` finds an entry for a tool that is not selected, so one
/// overlay turns a default off for every selection.
#[test]
fn an_overlay_removes_an_entry_for_a_tool_that_is_not_selected() {
    let overlay = format!("remove_from:\n  projections:\n    - {CLAUDE}\n");
    let corpus = governed("remove", &[CLAUDE, COPILOT], Some(&overlay));
    for (line, files) in [
        (Some("copilot-cli"), vec![COPILOT_FILE]),
        (Some("codex"), vec![]),
        (None, vec![]),
    ] {
        select(&corpus, line);
        corpus.passes(&["taxonomy", "resolve"]);
        for path in on_disk(&corpus) {
            std::fs::remove_file(corpus.0.join(path)).expect("the earlier file goes");
        }
        corpus.passes(&["generate"]);
        assert_eq!(on_disk(&corpus), files, "{line:?}");
    }
}

/// The reader refuses two `agent_rules` that name one output. Two entries for
/// two tools never apply together, so an adopter can take such a pair.
#[test]
fn two_entries_with_one_output_for_two_tools_resolve() {
    let selected = CLAUDE.replace("[claude-code, unselected]", "[claude-code]");
    let other = CLAUDE
        .replace("[claude-code, unselected]", "[unselected]")
        .replace("2048", "4096");
    let corpus = governed("one-output", &[&selected, &other], None);
    for line in [None, Some("claude-code")] {
        select(&corpus, line);
        corpus.passes(&["taxonomy", "resolve"]);
        corpus.passes(&["generate"]);
        assert_eq!(on_disk(&corpus), [CLAUDE_FILE], "{line:?}");
    }
}

/// The member is for an `agent_rules`, holds at least one tool, and names each
/// once. Each refusal stands under every selection, so a bad entry never
/// passes because it is for somebody else.
#[test]
fn the_member_is_refused_on_another_kind_and_where_it_names_no_tool_or_one_twice() {
    let index = "{kind: shelf_index, for: [decisions], output: \"docs/index-of-{shelf}.md\", harness: [codex]}";
    let empty = CODEX.replace("[codex]", "[]");
    let twice = CODEX.replace("[codex]", "[codex, codex]");
    let unknown = CODEX.replace("[codex]", "[cursor]");
    for (label, entry, needle) in [
        (
            "kind",
            index,
            "is a `shelf_index` and states `harness`, and only an `agent_rules`",
        ),
        ("empty", &empty, "states an empty `harness`"),
        ("twice", &twice, "names `codex` twice in `harness`"),
        ("unknown", &unknown, "cursor"),
    ] {
        let corpus = governed(&format!("refused-{label}"), &[entry], None);
        for line in [None, Some("codex"), Some("copilot-cli")] {
            select(&corpus, line);
            let ran = corpus.run(&["taxonomy", "resolve"]);
            let text = ran.flat();
            assert_eq!(ran.code, Some(1), "{label} {line:?}: {text}");
            assert!(text.contains(needle), "{label} {line:?}: {text}");
            assert!(!corpus.0.join(LOCK).exists(), "{label} {line:?}");
            let validated = corpus.run(&["taxonomy", "validate"]);
            assert_eq!(validated.code, Some(1), "{label} {line:?}");
            assert!(validated.flat().contains(needle), "{label} {line:?}");
        }
    }
}

/// A refusal of the reader names the source that wrote the entry, and it
/// counts the list of the lock. The entries for other tools are not in that
/// list, so the count has to pass over them.
#[test]
fn a_refused_entry_names_its_author_behind_an_entry_for_another_tool() {
    let overlay = "add_to:\n  projections:\n    - {kind: agent_rules, for: [decisions], output: \"rules/{id}.txt\", budget: {per_file: 2048, aggregate: 8192}}\n";
    let corpus = governed("author", &[COPILOT, CODEX], Some(overlay));
    let ran = corpus.run(&["taxonomy", "resolve"]);
    let text = ran.flat();
    assert_eq!(ran.code, Some(1), "{text}");
    assert!(
        text.contains(&format!("{OVERLAY}: `projections.1")),
        "{text}"
    );
    assert!(
        !text.contains(&format!("{STANDARD}/taxonomy.yml:")),
        "{text}"
    );
}

/// A publisher selects no tool, so the published package holds every entry
/// with its member, and `taxonomy diff` then counts the files of the selected
/// tool alone.
#[test]
fn a_publish_keeps_every_entry_and_a_diff_reports_the_selected_tool_alone() {
    let publisher = governed("publisher", &[CLAUDE, COPILOT, CODEX], None);
    select(&publisher, Some("codex"));
    std::fs::remove_file(publisher.0.join(STANDARD).join("release.yml"))
        .expect("the release record goes");
    let artifact = publisher.0.join("out");
    let from = artifact.to_str().expect("the path is UTF-8");
    publisher.passes(&["taxonomy", "publish", "--out", from]);
    let shipped = publisher.read("out/taxonomy.yml");
    for entry in [CLAUDE, COPILOT, CODEX] {
        assert!(shipped.contains(entry), "{entry}");
    }

    let adopter = governed("differ", &[], None);
    select(&adopter, Some("copilot-cli"));
    adopter.passes(&["taxonomy", "resolve"]);
    adopter.passes(&["generate"]);
    let text = adopter
        .run(&["taxonomy", "diff", from, "--now", "2026-12-23"])
        .flat();
    assert!(text.contains(COPILOT_FILE), "{text}");
    for other in [CLAUDE_FILE, CODEX_FILE] {
        assert!(!text.contains(other), "`{other}` in: {text}");
    }
}

/// `taxonomy migrate` resolves its candidate for the repository that runs it.
/// The installed package names no tool, so a selection that is no tool decides
/// nothing there. The new version names some, so the candidate does not resolve,
/// and it does for a selection that is a tool. The plan says that the candidate
/// did not resolve, and standard error says why (#2820).
#[test]
fn a_migrate_resolves_the_new_version_for_the_selection_of_the_repository() {
    let publisher = governed("migrate-to", &[CLAUDE, COPILOT, CODEX], None);
    std::fs::remove_file(publisher.0.join(STANDARD).join("release.yml"))
        .expect("the release record goes");
    let artifact = publisher.0.join("out");
    let to = artifact.to_str().expect("the path is UTF-8");
    publisher.passes(&["taxonomy", "publish", "--out", to]);

    // The shipped payload covers a step from 4 to 6, so the adopter takes the
    // same content at 4.9.9.
    let adopter = governed("migrate-from", &[], None);
    let version = adopter
        .read(&format!("{STANDARD}/package.yml"))
        .lines()
        .find_map(|line| line.strip_prefix("version: ").map(str::to_string))
        .expect("the manifest declares a version");
    for file in ["package.yml", "taxonomy.yml"] {
        let path = format!("{STANDARD}/{file}");
        let text = adopter.read(&path).replacen(
            &format!("\nversion: {version}\n"),
            "\nversion: 4.9.9\n",
            1,
        );
        adopter.write(&path, &text);
    }
    adopter.declare(Some("ACME"), false);
    select(&adopter, Some("cursor"));
    adopter.passes(&["taxonomy", "resolve"]);

    let unresolved = "the candidate did not resolve under this repository's overlays";
    let reasons = [
        "as they stand before this migration",
        "`harness` holds `cursor`",
        "`claude-code`, `copilot-cli`, `codex`",
    ];
    let plan = adopter.run(&["taxonomy", "migrate", to]);
    assert!(plan.out.contains(unresolved), "{}{}", plan.out, plan.err);
    let json = adopter.run(&["taxonomy", "migrate", to, "--json"]);
    let document = headwater_yaml::load(&json.out).expect("one document and nothing else");
    let map = document.value.as_map().expect("the document is a mapping");
    let standing = map.get("standing").and_then(|value| value.as_scalar());
    assert_eq!(
        headwater_yaml::core_schema::as_str(standing.expect("a scalar")),
        "null",
        "{}",
        json.out
    );
    for ran in [&plan, &json] {
        assert_eq!(ran.code, Some(0), "{}{}", ran.out, ran.err);
        for needle in reasons {
            assert!(ran.err.contains(needle), "`{needle}` in: {}", ran.err);
        }
        assert!(!ran.out.contains("cursor"), "{}", ran.out);
    }

    select(&adopter, Some("codex"));
    let agreed = adopter.run(&["taxonomy", "migrate", to]);
    assert!(
        agreed.out.contains("4.9.9") && !agreed.flat().contains(unresolved),
        "{}{}",
        agreed.out,
        agreed.err
    );
    for needle in reasons {
        assert!(!agreed.err.contains(needle), "{}", agreed.err);
    }

    // Each error prints, and not the first alone.
    let declared = adopter.read(DECLARATION);
    adopter.declare(Some("ACME"), true);
    select(&adopter, Some("codex"));
    adopter.write(
        OVERLAY,
        "add:\n  kinds.first: {no_such_one: 1}\n  kinds.second: {no_such_two: 1}\n",
    );
    let both = adopter.run(&["taxonomy", "migrate", to]);
    assert_eq!(both.code, Some(0), "{}{}", both.out, both.err);
    for needle in [reasons[0], "no_such_one", "no_such_two"] {
        assert!(both.err.contains(needle), "`{needle}` in: {}", both.err);
    }
    adopter.write(DECLARATION, &declared);

    // A refusal keeps its own account, after the errors, and writes no document.
    select(&adopter, Some("cursor"));
    let pin = format!(
        "  version: 4.9.9\n  digest: \"sha256:{}\"\n",
        "0".repeat(64)
    );
    let pinned = adopter
        .read(DECLARATION)
        .replacen("  version: 4.9.9\n", &pin, 1);
    adopter.write(DECLARATION, &pinned);
    let lock = adopter.0.join(LOCK);
    let writable = std::fs::metadata(&lock).expect("the lock").permissions();
    let mut shut = writable.clone();
    shut.set_readonly(true);
    std::fs::set_permissions(&lock, shut).expect("the mode is set");
    let stopped = adopter.run(&["taxonomy", "migrate", to, "--apply", "--json"]);
    std::fs::set_permissions(&lock, writable).expect("the mode is set");
    assert_eq!(stopped.code, Some(1), "{}{}", stopped.out, stopped.err);
    assert_eq!(stopped.out, "", "a refusal is never a document");
    let (errors, refusal) = stopped
        .err
        .split_once("a file of this migration cannot be written")
        .expect("the run refuses the write");
    assert!(errors.contains(reasons[1]), "{}", stopped.err);
    assert!(!refusal.contains(reasons[1]), "{}", stopped.err);

    // A run that writes says it too, and it comes last because it moves the lock.
    let applied = adopter.run(&["taxonomy", "migrate", to, "--apply"]);
    assert_eq!(applied.code, Some(0), "{}{}", applied.out, applied.err);
    for needle in reasons {
        assert!(
            applied.err.contains(needle),
            "`{needle}` in: {}",
            applied.err
        );
    }
}

/// `init --harness` writes the line, and no file that depends on it, so it
/// names the two commands that are owed. It names none where the lock was
/// resolved for that tool, or where no projection names one. `--check` prints
/// the same line where it passes and where it fails, and the line moves no exit
/// status (#2820).
#[test]
fn init_names_the_commands_that_a_new_selection_owes() {
    let owed = "run `headwater taxonomy resolve` and `headwater generate`";
    let corpus = governed("init", &[CLAUDE, COPILOT], None);
    corpus.passes(&["taxonomy", "resolve"]);
    let selects = ["init", "--harness", "--for", "copilot-cli"];
    let first = corpus.passes(&selects).flat();
    assert!(first.contains(owed), "{first}");
    let again = corpus.passes(&["init", "--harness"]).flat();
    assert!(
        again.contains(owed),
        "the lock is still the old one: {again}"
    );

    let check = ["init", "--harness", "--check"];
    let passing = corpus.run(&check);
    assert_eq!(passing.code, Some(0), "{}{}", passing.out, passing.err);
    assert!(passing.out.contains(owed), "{}", passing.out);
    let hooks = ".github/hooks/headwater.json";
    let shipped = corpus.read(hooks);
    corpus.write(hooks, "{}\n");
    let failing = corpus.run(&check);
    assert_eq!(failing.code, Some(1), "{}{}", failing.out, failing.err);
    assert!(failing.out.contains(owed), "{}", failing.out);
    corpus.write(hooks, &shipped);

    // Both paths print the note of a local file first, as the step always has.
    let local = ".claude/hooks/lib.local.sh";
    corpus.write(local, "hw_engine() { echo mine; }\n");
    for arguments in [&check[..2], &check[..]] {
        let out = corpus.passes(arguments).out;
        let (before, after) = out.split_once(owed).expect("the line prints");
        assert!(before.contains(local) && !after.contains(local), "{out}");
    }
    std::fs::remove_file(corpus.0.join(local)).expect("the file goes");

    corpus.passes(&["taxonomy", "resolve"]);
    let settled = corpus.passes(&["init", "--harness"]).flat();
    assert!(!settled.contains(owed), "{settled}");
    let clean = corpus.passes(&check).flat();
    assert!(!clean.contains(owed), "{clean}");
    // The line reads the lock alone, so another command holds the rule files.
    let rules = corpus.run(&["generate", "--check"]);
    assert_eq!(rules.code, Some(1), "{}{}", rules.out, rules.err);
    assert!(rules.flat().contains(COPILOT_FILE), "{}", rules.flat());

    // No line is a selection too, so a line that somebody removed owes both.
    select(&corpus, None);
    let removed = corpus.run(&check);
    assert!(removed.out.contains(owed), "{}{}", removed.out, removed.err);

    let plain = governed("init-plain", &[], None);
    plain.passes(&["taxonomy", "resolve"]);
    let none = plain.passes(&selects).flat();
    assert!(!none.contains(owed), "{none}");
    let none = plain.passes(&check).flat();
    assert!(!none.contains(owed), "{none}");
}
