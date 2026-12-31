// SPDX-License-Identifier: Apache-2.0
//! What `headwater init --harness` does with the six hook scripts that a
//! release from 0.7.0 to 0.16.1 wrote (#1648).
//!
//! `docs/interfaces/headwater-init.md` is the contract, under "The hook scripts
//! of an earlier release": one case here for each row of its table, one for
//! each kind of file that can still use a script, and one for the order of the
//! writes. `fixtures/hooks-0.16.1/` is the install that each case starts from.

use std::collections::BTreeMap;
use std::path::Path;
use std::process::Output;

use crate::common::hooked;
use hooked::*;

const SETTINGS: &str = ".claude/settings.json";

/// Each file of the harness directories, by its path, with its bytes.
fn snapshot(root: &Path) -> BTreeMap<String, Vec<u8>> {
    let mut found = BTreeMap::new();
    let mut waiting = vec![
        root.join(".claude"),
        root.join(".codex"),
        root.join(".github"),
        root.join(".agents"),
    ];
    while let Some(directory) = waiting.pop() {
        let Ok(entries) = std::fs::read_dir(&directory) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                waiting.push(path);
            } else {
                let name = shell(path.strip_prefix(root).expect("under the root"));
                found.insert(name, std::fs::read(&path).expect("reads"));
            }
        }
    }
    found
}

fn step(root: &Path) -> Output {
    headwater(root, &["init", "--harness"])
}

fn check(root: &Path) -> Output {
    headwater(root, &["init", "--harness", "--check"])
}

fn script(name: &str) -> String {
    format!(".claude/hooks/{name}.sh")
}

fn put(root: &Path, path: &str, bytes: impl AsRef<[u8]>) {
    let at = root.join(path);
    std::fs::create_dir_all(at.parent().expect("a directory")).expect("made");
    std::fs::write(at, bytes).expect("writes");
}

/// The step and the check both name each of `says`, exit 1, and write and
/// remove nothing.
fn refuses(root: &Path, says: &[&str], what: &str) {
    let before = snapshot(root);
    for output in [step(root), check(root)] {
        let error = text(&output.stderr);
        assert_eq!(output.status.code(), Some(1), "{what}: {error}");
        for part in says {
            assert!(error.contains(part), "{what} names {part}: {error}");
        }
    }
    assert_eq!(snapshot(root), before, "{what} writes and removes nothing");
}

/// Row 2, and the settings file: the six scripts go, the entries take the form
/// of this release, and the result is the bytes of a fresh install.
#[test]
fn an_upgrade_from_0_16_1_gives_the_bytes_of_a_fresh_install_and_a_second_run_writes_nothing() {
    let fresh = an_adopter("retired-fresh");
    let old = an_old_adopter("retired-upgrade");
    let root = &old.0;

    let named = check(root);
    assert_eq!(named.status.code(), Some(1));
    for name in SCRIPTS {
        assert!(
            text(&named.stderr).contains(&script(name)),
            "--check names {name}: {}",
            text(&named.stderr)
        );
    }

    let output = step(root);
    succeeded(&output, "the upgrade");
    let out = text(&output.stdout);
    for name in SCRIPTS {
        assert!(!root.join(script(name)).exists(), "{name}.sh is gone");
        assert!(out.contains(&format!("removed {}", script(name))), "{out}");
    }
    assert!(
        !root.join(".claude/hooks").exists(),
        "the empty directory goes"
    );
    assert!(out.contains("replaced 6 entries"), "{out}");
    assert_eq!(snapshot(root), snapshot(&fresh.0));

    succeeded(&check(root), "the check after the upgrade");
    let after = snapshot(root);
    let again = step(root);
    succeeded(&again, "the second run");
    assert!(
        !text(&again.stdout).contains("removed"),
        "{}",
        text(&again.stdout)
    );
    assert_eq!(snapshot(root), after);
}

/// Release 0.17.0 wrote six entries that call the verb, and three of them hold
/// the line for no engine with the public address alone (#2613). The step
/// knows each one as its own: it replaces the six, adds the entry on
/// `SessionStart`, and leaves one entry for each hook. A step that took them
/// for entries of the adopter would add a second entry beside each, and each
/// hook would run twice.
#[test]
fn an_upgrade_from_0_17_0_leaves_one_entry_for_each_hook_and_a_second_run_writes_nothing() {
    let fresh = an_adopter("retired-0-17-fresh");
    let old = an_adopter("retired-0-17");
    let root = &old.0;
    let frozen = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/hooks-0.17.0/settings.json"),
    )
    .expect("the settings of 0.17.0 read");
    assert_eq!(frozen.matches("\"command\": ").count(), 6);
    assert_eq!(
        frozen
            .matches("github.com/headwater-ai/headwater#readme")
            .count(),
        3
    );
    assert!(!frozen.contains("SessionStart") && !frozen.contains("engine_source"));
    put(root, SETTINGS, &frozen);

    let named = check(root);
    assert_eq!(named.status.code(), Some(1));
    assert!(
        text(&named.stderr).contains("holds a hook entry of an earlier release"),
        "{}",
        text(&named.stderr)
    );
    let output = step(root);
    succeeded(&output, "the upgrade");
    let out = text(&output.stdout);
    assert!(out.contains("replaced 6 entries"), "{out}");
    assert!(out.contains("added 1 entry"), "{out}");
    let now = std::fs::read_to_string(root.join(SETTINGS)).expect("reads");
    assert_eq!(now.matches("\"command\": ").count(), 7, "{now}");
    for moment in ["intent", "read", "touch", "review"] {
        assert_eq!(
            now.matches(&format!(" hook {moment} 2>&1")).count(),
            1,
            "{moment}"
        );
    }
    assert_eq!(
        now.matches(" hook write 2>&1").count(),
        2,
        "before and after an edit"
    );
    assert_eq!(snapshot(root), snapshot(&fresh.0));
    succeeded(&check(root), "the check after the upgrade");
    let again = step(root);
    succeeded(&again, "the second run");
    assert_eq!(snapshot(root), snapshot(&fresh.0));

    // A repository that set a timeout keeps it, and the entry keeps its place.
    let custom = frozen.replacen("\"timeout\": 120", "\"timeout\": 600", 1);
    put(root, SETTINGS, &custom);
    succeeded(&step(root), "the step");
    let now = std::fs::read_to_string(root.join(SETTINGS)).expect("reads");
    assert_eq!(now.matches("\"timeout\": 600").count(), 1, "{now}");
    assert_eq!(now.matches("\"command\": ").count(), 7, "{now}");

    // A selection that does not read the settings file removes all six.
    put(root, SETTINGS, &frozen);
    succeeded(
        &headwater(root, &["init", "--harness", "--for", "codex"]),
        "the selection",
    );
    assert!(!root.join(SETTINGS).exists(), "nothing is left of the file");
}

/// Release 0.18.0 wrote all 7 entries, and each one passed on the status of a
/// `lib.local.sh` that did not load (#2605). The step replaces each of the 7
/// in its place, the one on `SessionStart` too, and adds none.
#[test]
fn an_upgrade_from_0_18_0_replaces_each_of_the_seven_entries_and_adds_none() {
    let fresh = an_adopter("retired-0-18-fresh");
    let old = an_adopter("retired-0-18");
    let root = &old.0;
    let frozen = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/hooks-0.18.0/settings.json"),
    )
    .expect("the settings of 0.18.0 read");
    assert_eq!(frozen.matches("\"command\": ").count(), 7);
    put(root, SETTINGS, &frozen);
    assert_eq!(check(root).status.code(), Some(1));
    let output = step(root);
    succeeded(&output, "the upgrade");
    let out = text(&output.stdout);
    assert!(out.contains("replaced 7 entries"), "{out}");
    assert!(!out.contains("added"), "{out}");
    let now = std::fs::read_to_string(root.join(SETTINGS)).expect("reads");
    assert_eq!(now.matches("\"command\": ").count(), 7, "{now}");
    assert_eq!(snapshot(root), snapshot(&fresh.0));
    succeeded(&check(root), "the check after the upgrade");

    put(root, SETTINGS, &frozen);
    succeeded(
        &headwater(root, &["init", "--harness", "--for", "codex"]),
        "the selection",
    );
    assert!(!root.join(SETTINGS).exists(), "nothing is left of the file");
}

/// The releases from 0.19.0 to 0.21.1 wrote all 7 entries, and the `write`
/// after an edit named the event before it (#2890). Only that entry moved, so
/// the step replaces 1 in its place and adds none. A step that took it for an
/// entry of the adopter would add a second one, and the hook would run twice.
/// The hook file of the Copilot CLI is the same case, in its own form.
#[test]
fn an_upgrade_from_0_21_1_replaces_the_write_after_an_edit_alone_and_adds_none() {
    let settings = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/hooks-0.21.1/settings.json"),
    )
    .expect("the settings of 0.21.1 read");
    // What 0.21.1 wrote for the Copilot CLI alone: one member before `hooks`,
    // the folder of the hook file, and that folder named on each call.
    let hooks = settings
        .replacen("{\n", "{\n  \"version\": 1,\n", 1)
        .replace(
            "{CLAUDE_PROJECT_DIR:-.}/.claude/hooks",
            "{CLAUDE_PROJECT_DIR:-.}/.github/hooks",
        )
        .replace(
            "hw_m=$(\\\"$hw_e",
            "hw_m=$(HEADWATER_HOOK_FOR=copilot-cli \\\"$hw_e",
        );
    assert_eq!(hooks.matches("HEADWATER_HOOK_FOR").count(), 6);
    for (tool, at, frozen) in [
        ("claude-code", SETTINGS, &settings),
        ("copilot-cli", ".github/hooks/headwater.json", &hooks),
    ] {
        let run = |root: &Path| headwater(root, &["init", "--harness", "--for", tool]);
        let fresh = an_adopter(&format!("retired-0-21-fresh-{tool}"));
        succeeded(&run(&fresh.0), "the fresh install");
        let old = an_adopter(&format!("retired-0-21-{tool}"));
        let root = &old.0;
        succeeded(&run(root), "the rest of the install");
        let now = std::fs::read_to_string(root.join(at)).expect("reads");
        let moved: Vec<_> = commands_of(&now)
            .into_iter()
            .zip(commands_of(frozen))
            .filter(|(now, was)| now != was)
            .map(|(now, _)| now.0)
            .collect();
        assert_eq!(moved, [AFTER], "one entry moved");

        put(root, at, frozen);
        let named = check(root);
        assert_eq!(named.status.code(), Some(1), "{tool}");
        let error = text(&named.stderr);
        assert!(
            error.contains("holds a hook entry of an earlier release"),
            "{error}"
        );
        let output = run(root);
        succeeded(&output, "the upgrade");
        let out = text(&output.stdout);
        assert!(out.contains("replaced 1 entry"), "{out}");
        assert!(!out.contains("added"), "{out}");
        assert_eq!(snapshot(root), snapshot(&fresh.0));
        succeeded(&check(root), "the check after the upgrade");
        succeeded(&run(root), "the second run");
        assert_eq!(snapshot(root), snapshot(&fresh.0));

        // The same command with one word of the adopter in it is theirs.
        let theirs = frozen.replace("this edit was not checked", "this edit was not read");
        assert_eq!(theirs.matches("was not read").count(), 2);
        put(root, at, &theirs);
        let output = run(root);
        succeeded(&output, "the step over edited entries");
        let out = text(&output.stdout);
        assert!(!out.contains("replaced"), "{out}");
        assert!(out.contains("added 2 entries"), "{out}");
        let kept = std::fs::read_to_string(root.join(at)).expect("reads");
        assert_eq!(kept.matches("was not read").count(), 2, "{kept}");

        put(root, at, frozen);
        let declaration = root.join(".headwater/taxonomy.yml");
        let declared = std::fs::read_to_string(&declaration).expect("reads");
        assert_eq!(declared.matches(tool).count(), 1, "{declared}");
        std::fs::write(&declaration, declared.replace(tool, "codex")).expect("writes");
        succeeded(&step(root), "the selection");
        assert!(!root.join(at).exists(), "nothing is left of the file");
    }
}

/// The digest identifies a script, so a copy of another release goes too, and
/// a checkout with `\r\n` line ends does not hide one. A half-removed set, as
/// an interrupted run leaves it, is finished.
#[test]
fn a_script_of_any_release_goes_and_its_line_ends_do_not_hide_it() {
    let old = an_old_adopter("retired-digest");
    let root = &old.0;
    let other = "#!/bin/sh\n# another release\nexit 0\n";
    put(
        root,
        &script("read"),
        format!(
            "{other}# installed by headwater init --harness, digest sha256:{}\n",
            headwater_hash::hex(other.as_bytes())
        ),
    );
    put(root, &script("lib"), frozen("lib.sh").replace('\n', "\r\n"));
    std::fs::remove_file(root.join(script("touch"))).expect("removes");
    let output = step(root);
    succeeded(&output, "the step");
    assert!(
        !root.join(".claude/hooks").exists(),
        "{}",
        text(&output.stdout)
    );
    assert!(
        !text(&output.stdout).contains("touch.sh"),
        "an absent script is not named"
    );
}

/// Row 3: an edited copy stops the whole step, and the message names the file
/// that takes the change.
#[test]
fn an_edited_script_stops_the_step_before_it_writes_or_removes() {
    let edited = |name: &str| {
        frozen(&format!("{name}.sh")).replacen("#!/bin/sh\n", "#!/bin/sh\n# ours\n", 1)
    };
    let without_the_record = |name: &str| {
        let whole = edited(name);
        let at = whole.trim_end().rfind('\n').expect("two lines") + 1;
        whole[..at].to_string()
    };
    for (label, name, bytes) in [
        ("digest", "write", edited("write")),
        ("no-record", "review", without_the_record("review")),
        ("no-record-lib", "lib", without_the_record("lib")),
    ] {
        let old = an_old_adopter(&format!("retired-edited-{label}"));
        put(&old.0, &script(name), bytes);
        refuses(&old.0, &[&script(name), "lib.local.sh"], label);
        // The remedy the message gives.
        std::fs::remove_file(old.0.join(script(name))).expect("removes");
        succeeded(&step(&old.0), "the step after the remedy");
    }
    // A copy that records its install and was edited is ours to report, even
    // where no entry calls it. Only a file with no record is the repository's.
    let fresh = an_adopter("retired-edited-uncalled");
    put(&fresh.0, &script("write"), edited("write"));
    refuses(&fresh.0, &[&script("write"), "lib.local.sh"], "uncalled");
}

/// Row 4, and `lib.local.sh`: a file that no release wrote stays, byte for
/// byte, and the check passes over it.
#[test]
fn a_script_of_the_repository_stays_and_so_does_its_own_layer() {
    let fresh = an_adopter("retired-ours");
    let root = &fresh.0;
    let ours = "#!/bin/sh\necho ours\n";
    let layer = "hw_local_review() { . \"$hw_hooks/lib.sh\"; }\n";
    put(root, &script("read"), ours);
    put(root, ".claude/hooks/lib.local.sh", layer);
    succeeded(&check(root), "the check");
    let output = step(root);
    succeeded(&output, "the step");
    assert!(
        text(&output.stdout).contains(&format!("kept {}", script("read"))),
        "{}",
        text(&output.stdout)
    );
    assert!(!text(&output.stdout).contains("lib.local.sh"));

    let old = an_old_adopter("retired-layer");
    put(&old.0, ".claude/hooks/lib.local.sh", layer);
    succeeded(&step(&old.0), "the upgrade");
    let left: Vec<String> = snapshot(&old.0)
        .into_keys()
        .filter(|path| path.starts_with(".claude/hooks/"))
        .collect();
    assert_eq!(left, [".claude/hooks/lib.local.sh"]);
    for root in [root, &old.0] {
        assert_eq!(
            std::fs::read_to_string(root.join(".claude/hooks/lib.local.sh")).expect("reads"),
            layer
        );
    }
    assert_eq!(
        std::fs::read_to_string(root.join(script("read"))).expect("reads"),
        ours
    );
}

/// An entry of an earlier release is replaced where it is. Its timeout, its
/// neighbors and each other member of the file stay.
#[test]
fn an_old_entry_is_replaced_in_its_place_and_keeps_what_the_repository_set() {
    let old = an_old_adopter("retired-entries");
    let root = &old.0;
    let custom = frozen("settings.json")
        .replacen("\"timeout\": 120", "\"timeout\": 600", 1)
        .replacen(
            "\"Stop\": [\n      {\n        \"hooks\": [\n",
            "\"Stop\": [\n      {\n        \"hooks\": [\n          {\n            \"type\": \"command\",\n            \"command\": \"echo ours\"\n          },\n",
            1,
        )
        .replacen("{\n", "{\n  \"model\": \"opus\",\n", 1);
    assert!(
        custom.contains("echo ours") && custom.contains("600"),
        "{custom}"
    );
    put(root, SETTINGS, &custom);
    succeeded(&step(root), "the step");

    let now = std::fs::read_to_string(root.join(SETTINGS)).expect("reads");
    // The entry on `SessionStart` is new, and it goes after each event that
    // the file held.
    let (kept, added) = now
        .split_once(",\n    \"SessionStart\": [")
        .expect("the new event is the last one");
    assert_eq!(added.matches("\"command\": ").count(), 1, "{added}");
    let kept = format!("{kept}\n  }}\n}}\n");
    let (lines, were): (Vec<&str>, Vec<&str>) = (kept.lines().collect(), custom.lines().collect());
    assert_eq!(lines.len(), were.len(), "{now}");
    let moved = lines
        .iter()
        .zip(&were)
        .filter(|(line, was)| line != was)
        .inspect(|(line, was)| {
            assert!(
                was.contains(".claude/hooks/") && line.contains(" hook "),
                "{was}\n{line}"
            );
        })
        .count();
    assert_eq!(moved, 6, "the six commands and no other line");
    succeeded(&check(root), "the check");
}

/// Two copies of one old entry become one new entry, or the hook would run
/// twice.
#[test]
fn two_copies_of_an_old_entry_become_one() {
    let old = an_old_adopter("retired-twice");
    let root = &old.0;
    let whole = frozen("settings.json");
    let at = whole.find("\"Stop\": [\n").expect("the event") + "\"Stop\": [\n".len();
    let group = &whole[at..at + whole[at..].find("\n      }").expect("its end") + 8];
    let twice = format!("{}{group},\n{}", &whole[..at], &whole[at..]);
    assert_eq!(
        twice.matches("hooks/review.sh").count(),
        2 * whole.matches("hooks/review.sh").count()
    );
    put(root, SETTINGS, twice);
    succeeded(&step(root), "the step");
    let now = std::fs::read_to_string(root.join(SETTINGS)).expect("reads");
    assert_eq!(now.matches(" hook review 2>&1").count(), 1, "{now}");
    succeeded(&check(root), "the check");
}

/// Each kind of file that still uses a script stops the step: `sh` exits 2 on
/// a script that is gone, and a harness reads 2 as a block.
#[test]
fn a_script_that_another_hook_still_uses_stops_the_step() {
    let entry = |command: &str| {
        format!("{{\"hooks\":{{\"Stop\":[{{\"hooks\":[{{\"type\":\"command\",\"command\":\"{command}\"}}]}}]}}}}\n")
    };
    let review = "sh .claude/hooks/review.sh --slow";
    let bash = format!("{{\"version\":1,\"hooks\":{{\"agentStop\":[{{\"type\":\"command\",\"bash\":\"{review}\"}}]}}}}\n");
    let with_ours = frozen("settings.json").replacen(
        "\"Stop\": [\n",
        &format!("\"Stop\": [\n      {{\"hooks\": [{{\"type\": \"command\", \"command\": \"{review}\"}}]}},\n"),
        1,
    );
    assert!(with_ours.contains("--slow"));
    let in_parts = with_ours.replace(review, "cd .claude/hooks && sh review.sh --slow");
    let windows = entry(".claude\\\\hooks\\\\review.sh");
    for (label, file, bytes, uses) in [
        ("settings", SETTINGS, with_ours, "review"),
        (
            "local",
            ".claude/settings.local.json",
            entry(review),
            "review",
        ),
        ("windows", ".claude/settings.local.json", windows, "review"),
        ("parts", SETTINGS, in_parts, "review"),
        ("codex", ".codex/hooks.json", entry(review), "review"),
        ("copilot", ".github/hooks/ours.json", bash, "review"),
        (
            "script",
            ".claude/hooks/ours.sh",
            "#!/bin/sh\n. \"$(dirname \"$0\")/lib.sh\"\n".to_string(),
            "lib",
        ),
    ] {
        let old = an_old_adopter(&format!("retired-uses-{label}"));
        put(&old.0, file, bytes);
        refuses(&old.0, &[file, &script(uses)], label);
        assert!(
            SCRIPTS.iter().all(|name| old.0.join(script(name)).exists()),
            "{label}: no script goes"
        );
    }
}

/// Whether the file at `path` has no read permission after this call. A
/// process that reads the file anyway, as root does, answers false.
#[cfg(unix)]
fn made_unreadable(root: &Path, path: &str) -> bool {
    use std::os::unix::fs::PermissionsExt;
    let at = root.join(path);
    std::fs::set_permissions(&at, std::fs::Permissions::from_mode(0o000)).expect("the mode is set");
    std::fs::read(&at).is_err()
}

/// A settings file that cannot be read can call a script, so it stops the step
/// before a script goes (#2604). The selection of Codex leaves the file out, so
/// nothing else in the step needs its bytes.
#[cfg(unix)]
#[test]
fn a_settings_file_that_cannot_be_read_stops_the_step_before_a_script_goes() {
    use std::os::unix::fs::PermissionsExt;
    let old = an_old_adopter("retired-unreadable");
    let root = &old.0;
    succeeded(
        &headwater(root, &["init", "--harness", "--for", "codex"]),
        "the selection",
    );
    put(root, &script("review"), frozen("review.sh"));
    put(
        root,
        SETTINGS,
        "{\"hooks\":{\"Stop\":[{\"hooks\":[{\"type\":\"command\",\"command\":\"cd .claude/hooks && sh review.sh\"}]}]}}\n",
    );
    let before = snapshot(root);
    if !made_unreadable(root, SETTINGS) {
        return;
    }
    for (what, output) in [("the step", step(root)), ("the check", check(root))] {
        let error = text(&output.stderr);
        assert_eq!(
            output.status.code(),
            Some(1),
            "{what}: {}{error}",
            text(&output.stdout)
        );
        assert!(
            error.contains(&format!("cannot read {SETTINGS}: ")),
            "{what}: {error}"
        );
    }
    std::fs::set_permissions(root.join(SETTINGS), std::fs::Permissions::from_mode(0o644))
        .expect("the mode is set");
    assert_eq!(snapshot(root), before, "nothing is written or removed");

    // With no settings file, nothing calls the script, and it goes.
    std::fs::remove_file(root.join(SETTINGS)).expect("the settings file goes");
    succeeded(&step(root), "the step with no settings file");
    assert!(!root.join(script("review")).exists());
}

/// A directory at the path of the settings file is not an absent file, and it
/// stops the step in the same way (#2604).
#[test]
fn a_directory_at_the_settings_file_stops_the_step_before_a_script_goes() {
    let old = an_old_adopter("retired-directory");
    let root = &old.0;
    succeeded(
        &headwater(root, &["init", "--harness", "--for", "codex"]),
        "the selection",
    );
    put(root, &script("review"), frozen("review.sh"));
    std::fs::create_dir_all(root.join(SETTINGS)).expect("made");
    refuses(root, &[&format!("cannot read {SETTINGS}: ")], "a directory");
    assert!(root.join(script("review")).exists(), "the script stays");
}

/// A settings file behind a symbolic link can call a script too, so a target
/// that cannot be read stops the step in the same way (#2604).
#[cfg(unix)]
#[test]
fn a_link_to_a_settings_file_that_cannot_be_read_stops_the_step_before_a_script_goes() {
    const TARGET: &str = "shared-settings.json";
    let old = an_old_adopter("retired-unreadable-link");
    let root = &old.0;
    succeeded(
        &headwater(root, &["init", "--harness", "--for", "codex"]),
        "the selection",
    );
    put(root, &script("review"), frozen("review.sh"));
    put(
        root,
        TARGET,
        "{\"hooks\":{\"Stop\":[{\"hooks\":[{\"type\":\"command\",\"command\":\"sh .claude/hooks/review.sh\"}]}]}}\n",
    );
    std::os::unix::fs::symlink(format!("../{TARGET}"), root.join(SETTINGS)).expect("linked");
    if !made_unreadable(root, TARGET) {
        return;
    }
    for (what, output) in [("the step", step(root)), ("the check", check(root))] {
        let error = text(&output.stderr);
        assert_eq!(output.status.code(), Some(1), "{what}: {error}");
        assert!(
            error.contains(&format!("cannot read {SETTINGS}: ")),
            "{what}: {error}"
        );
        assert!(
            root.join(script("review")).exists(),
            "{what} leaves the script"
        );
    }
}

/// Without a script to remove, a left-out settings file that cannot be read
/// stops nothing.
#[cfg(unix)]
#[test]
fn a_settings_file_that_cannot_be_read_stops_nothing_where_no_script_would_go() {
    let old = an_adopter("retired-unreadable-none");
    let root = &old.0;
    if !made_unreadable(root, SETTINGS) {
        return;
    }
    succeeded(
        &headwater(root, &["init", "--harness", "--for", "codex"]),
        "the selection",
    );
    succeeded(&check(root), "the check");
    assert!(root.join(SETTINGS).exists(), "the settings file stays");
}

/// The selection of Codex leaves `.claude/settings.json` out, so the entries go
/// from it, and the scripts go with them.
#[test]
fn a_selection_that_leaves_the_settings_out_removes_the_scripts_with_the_entries() {
    let old = an_old_adopter("retired-codex");
    let root = &old.0;
    succeeded(
        &headwater(root, &["init", "--harness", "--for", "codex"]),
        "the selection",
    );
    assert!(
        !root.join(SETTINGS).exists(),
        "the settings held nothing else"
    );
    assert!(!root.join(".claude/hooks").exists());
    succeeded(&check(root), "the check");
}

/// Nothing is removed through a symbolic link, because the target can be
/// another repository's.
#[cfg(unix)]
#[test]
fn a_script_behind_a_symbolic_link_stays_and_is_named() {
    let old = an_old_adopter("retired-link");
    let root = &old.0;
    std::fs::rename(root.join(".claude/hooks"), root.join("shared")).expect("moves");
    std::os::unix::fs::symlink("../shared", root.join(".claude/hooks")).expect("links");
    let output = step(root);
    succeeded(&output, "the step");
    for name in SCRIPTS {
        assert!(root.join("shared").join(format!("{name}.sh")).exists());
        assert!(
            text(&output.stdout).contains(&format!("kept {}", script(name))),
            "{}",
            text(&output.stdout)
        );
    }
}

/// The settings file is written before a script goes. A directory that no file
/// can leave stops the removal, and then no entry calls a script any more.
#[cfg(unix)]
#[test]
fn a_run_that_stops_at_the_removal_leaves_no_entry_that_calls_a_script() {
    use std::os::unix::fs::PermissionsExt;
    let old = an_old_adopter("retired-order");
    let root = &old.0;
    let hooks = root.join(".claude/hooks");
    let mode = |bits| std::fs::set_permissions(&hooks, std::fs::Permissions::from_mode(bits));
    mode(0o555).expect("closes");
    if std::fs::write(hooks.join("probe"), "").is_ok() {
        // Root writes through the mode, so it cannot stop the step this way.
        mode(0o755).expect("opens");
        return;
    }
    let output = step(root);
    mode(0o755).expect("opens");
    assert_eq!(output.status.code(), Some(1), "{}", text(&output.stdout));
    let settings = std::fs::read_to_string(root.join(SETTINGS)).expect("reads");
    assert!(!settings.contains(".sh\\\"; if"), "{settings}");
    for name in SCRIPTS {
        assert!(
            !settings.contains(&format!("{name}.sh")),
            "{name}: {settings}"
        );
    }
    succeeded(&step(root), "the next run finishes");
    assert!(!hooks.exists());
}
