// SPDX-License-Identifier: Apache-2.0
//! What `headwater init --harness` writes into a repository that is not this
//! one, and what it refuses.
//!
//! # The defect this file exists for
//!
//! [#1578]. The skills and the maintainer agent that Headwater offers an agent
//! lived only in the checkout of the repository that maintains the engine,
//! and they cited its decisions, its paths and its kinds. An adopter could
//! install none of it, and a copy would have sent the adopter's agent after
//! files the adopter does not have.
//!
//! # What it holds
//!
//! The paths the step writes are the paths the contract's table names, read
//! out of `docs/interfaces/headwater-init.md` rather than typed here. No
//! written byte names an identifier, a path or a kind of this corpus that the
//! adopter's lock does not also declare. No written path is an internal file
//! of this repository. A second run writes nothing, an edited copy is refused
//! and kept, and a copy an earlier release wrote is replaced. No written text
//! calls a British spelling an error without the tag that makes it one (#3010).
//!
//! The second half runs `--check` over this repository, which installs the set
//! the way an adopter does.
//!
//! [#1578]: https://github.com/headwater-ai/headwater/issues/1578

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

/// The repository this test tree sits in.
fn repository() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../..")
        .canonicalize()
        .expect("the repository root resolves")
}

/// A scratch directory, removed when dropped. `label` names the case, because
/// cargo runs the cases of one target as threads of one process.
struct Scratch(PathBuf);

impl Scratch {
    fn new(label: &str) -> Scratch {
        let at = std::env::temp_dir().join(format!(
            "headwater-cli-init-harness-{}-{label}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&at);
        std::fs::create_dir_all(&at).expect("the scratch directory is made");
        Scratch(at)
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn headwater(root: &Path, arguments: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_headwater"))
        .args(arguments)
        .arg("--root")
        .arg(root)
        .output()
        .expect("the binary runs")
}

fn succeeded(output: &Output, what: &str) {
    assert_eq!(
        output.status.code(),
        Some(0),
        "{what} exits 0:\n{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

/// The paths the contract's table under "The harness step" names for a
/// repository that selects no tool: the last code span of each body row.
///
/// A row that `copilot-cli` alone holds is a path of that selection, and this
/// file runs the step with no selection, so the row is not read here.
/// `init_harness_for.rs` holds those two rows (#2692).
fn the_paths_the_contract_names() -> BTreeSet<String> {
    let contract = std::fs::read_to_string(repository().join("docs/interfaces/headwater-init.md"))
        .expect("the contract reads");
    let section = contract
        .split("### The harness step")
        .nth(1)
        .expect("the contract has a section for the harness step");
    let section = section.split("\n#").next().unwrap_or(section);
    let paths: BTreeSet<String> = section
        .lines()
        .filter(|line| line.starts_with('|') && !line.starts_with("|---") && line.contains('`'))
        .filter(|line| !line.starts_with("| File "))
        .filter_map(|line| {
            let cells: Vec<&str> = line.trim_matches('|').split('|').collect();
            if spans(cells.get(1)?) == ["copilot-cli"] {
                return None;
            }
            // The first code span of the last cell. A cell may close with a
            // directive comment, which is not part of the path.
            spans(cells.last()?).first().map(|path| (*path).to_string())
        })
        .collect();
    assert!(
        !paths.is_empty(),
        "the contract's harness table names no path"
    );
    paths
}

/// Every regular file under a directory, relative to `base`.
fn files_under(base: &Path, directory: &Path, into: &mut BTreeSet<String>) {
    let Ok(entries) = std::fs::read_dir(directory) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            files_under(base, &path, into);
        } else {
            into.insert(
                path.strip_prefix(base)
                    .expect("under the base")
                    .to_string_lossy()
                    .replace('\\', "/"),
            );
        }
    }
}

/// The files a harness reads under a root: everything under `.claude/` and
/// `.agents/`, and `.mcp.json`.
fn harness_files(root: &Path) -> BTreeSet<String> {
    let mut found = BTreeSet::new();
    files_under(root, &root.join(".claude"), &mut found);
    files_under(root, &root.join(".agents"), &mut found);
    if root.join(".mcp.json").is_file() {
        found.insert(".mcp.json".to_string());
    }
    found
}

/// Every concrete kind a resolved lock declares, read line by line: a kind is
/// a key at four spaces under `  kinds:`, and abstract when `abstract: true`
/// sits at six spaces under it.
fn concrete_kinds(lock: &str) -> BTreeSet<String> {
    let mut kinds: Vec<(String, bool)> = Vec::new();
    let mut inside = false;
    for line in lock.lines() {
        if line == "  kinds:" {
            inside = true;
            continue;
        }
        if !inside {
            continue;
        }
        let indent = line.len() - line.trim_start().len();
        if !line.trim().is_empty() && indent <= 2 {
            break;
        }
        if indent == 4 {
            if let Some(name) = line.trim().strip_suffix(':') {
                kinds.push((name.to_string(), false));
            }
        } else if indent == 6 && line.trim() == "abstract: true" {
            if let Some(last) = kinds.last_mut() {
                last.1 = true;
            }
        }
    }
    kinds
        .into_iter()
        .filter(|(_, is_abstract)| !is_abstract)
        .map(|(name, _)| name)
        .collect()
}

/// Every code span of a text, without its backticks.
fn spans(text: &str) -> Vec<&str> {
    text.split('`').skip(1).step_by(2).collect()
}

/// The names of every file under this repository's `.claude/agents`,
/// `.claude/skills` and `.claude/commands` that the contract does not ship:
/// the internal files.
fn internal_names() -> BTreeSet<String> {
    let shipped: BTreeSet<String> = the_paths_the_contract_names()
        .iter()
        .filter_map(|path| shipped_name(path))
        .collect();
    let mut names = BTreeSet::new();
    for directory in [".claude/agents", ".claude/skills", ".claude/commands"] {
        let Ok(entries) = std::fs::read_dir(repository().join(directory)) else {
            continue;
        };
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            let name = name.strip_suffix(".md").unwrap_or(&name).to_string();
            if name != "fixtures.sh" && !shipped.contains(&name) {
                names.insert(name);
            }
        }
    }
    assert!(
        names.contains("hw-build"),
        "the internal names include the build stage"
    );
    names
}

/// The name of the skill or the agent a harness path addresses. A JSON
/// file is named by its file name, extension and all, so that no name of an
/// internal command or agent can be one of them.
fn shipped_name(path: &str) -> Option<String> {
    let segments: Vec<&str> = path.split('/').collect();
    match segments.as_slice() {
        [_, "skills", name, "SKILL.md"] => Some((*name).to_string()),
        [".claude", "agents", file] => file.strip_suffix(".md").map(str::to_string),
        [".claude", "settings.json"] => Some("settings.json".to_string()),
        [".mcp.json"] => Some(".mcp.json".to_string()),
        _ => None,
    }
}

/// A repository bound to `acme/answered-export`, which declares none of the
/// kinds of this corpus, and resolved.
fn a_repository_bound_to_another_taxonomy(label: &str) -> Scratch {
    let scratch = Scratch::new(label);
    let root = &scratch.0;
    std::fs::create_dir_all(root.join("docs")).expect("the corpus directory is made");
    std::fs::write(root.join("docs/one.md"), "# a document\n").expect("the document writes");
    let package = root.join(".headwater/packages/acme-answered-export");
    std::fs::create_dir_all(&package).expect("the package directory is made");
    let source = repository()
        .join("engine/crates/cli/fixtures/answered-export/packages/acme-answered-export");
    for file in ["package.yml", "taxonomy.yml"] {
        std::fs::copy(source.join(file), package.join(file)).expect("the package copies");
    }
    succeeded(
        &headwater(root, &["init", "--package", "acme/answered-export"]),
        "`headwater init` over the acme package",
    );
    succeeded(
        &headwater(root, &["taxonomy", "resolve"]),
        "`headwater taxonomy resolve` over the acme package",
    );
    scratch
}

#[test]
fn the_harness_step_writes_the_shipped_set_into_a_repository_bound_to_another_taxonomy_and_no_file_names_this_corpus(
) {
    let scratch = a_repository_bound_to_another_taxonomy("bound");
    let root = &scratch.0;
    let output = headwater(root, &["init", "--harness"]);
    succeeded(&output, "`headwater init --harness` on a bound repository");

    // (a) The paths written are the paths the contract names.
    let written = harness_files(root);
    assert_eq!(written, the_paths_the_contract_names());

    // The step ran alone: the declaration is the one `init` wrote before.
    assert!(root.join(".headwater/taxonomy.lock").is_file());

    // (b) No byte names an identifier or a path of this corpus, or a kind that
    // only this corpus's lock declares.
    let ours = concrete_kinds(
        &std::fs::read_to_string(repository().join(".headwater/taxonomy.lock"))
            .expect("this repository's lock reads"),
    );
    let theirs = concrete_kinds(
        &std::fs::read_to_string(root.join(".headwater/taxonomy.lock"))
            .expect("the adopter's lock reads"),
    );
    assert!(!theirs.is_empty() && !ours.is_empty());
    let only_ours: BTreeSet<&String> = ours.difference(&theirs).collect();
    let mut named = Vec::new();
    for path in &written {
        let text = std::fs::read_to_string(root.join(path)).expect("a written file reads");
        for needle in ["HW-", "docs/decisions/", "docs/spec/", "docs/"] {
            if text.contains(needle) {
                named.push(format!("{path} holds `{needle}`"));
            }
        }
        for span in spans(&text) {
            for kind in kinds_in_span(span) {
                if only_ours.contains(&kind.to_string()) {
                    named.push(format!("{path} names the kind `{kind}` in `{span}`"));
                }
            }
        }
    }
    assert!(named.is_empty(), "{}", named.join("\n"));

    // (c) No written path is an internal file of this repository, and no
    // written text names one. The names are read from this repository's
    // `.claude`, so the boundary is the tree and not a list in the engine.
    let internal = internal_names();
    let mut leaked = Vec::new();
    for path in &written {
        let name = shipped_name(path)
            .expect("every written path addresses a skill, an agent, a hook or a JSON file");
        assert!(!internal.contains(&name), "{path} is an internal file");
        assert!(!name.starts_with("hw-"), "{path} is named as internal");
        let text = std::fs::read_to_string(root.join(path)).expect("a written file reads");
        for other in &internal {
            if names(&text, other) {
                leaked.push(format!("{path} names the internal file `{other}`"));
            }
        }
    }
    assert!(leaked.is_empty(), "{}", leaked.join("\n"));
}

/// The words of a code span that could be a kind name. The verb of a
/// `headwater <verb>` command is a verb and not a kind, so `headwater probe
/// stale` names no kind while `headwater new obligation_record` names one.
fn kinds_in_span(span: &str) -> Vec<&str> {
    let words: Vec<&str> = span
        .split(|c: char| !(c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_'))
        .filter(|word| !word.is_empty())
        .collect();
    let verb = usize::from(words.first() == Some(&"headwater"));
    words
        .iter()
        .enumerate()
        .filter(|(at, _)| verb == 0 || *at != 1)
        .map(|(_, word)| *word)
        .collect()
}

/// Whether a text names an internal file. A name with a hyphen is matched
/// anywhere, because no English word holds one. A bare word, such as the
/// `next` command, is matched only as a whole code span, with or without the
/// leading `/` a harness types before a command, because the word is
/// also English.
fn names(text: &str, name: &str) -> bool {
    if name.contains('-') {
        text.contains(name)
    } else {
        spans(text)
            .iter()
            .any(|span| span.trim_start_matches('/') == name)
    }
}

#[test]
fn a_kind_inside_a_command_span_counts_and_the_verb_of_a_command_does_not() {
    assert_eq!(
        kinds_in_span("headwater new obligation_record --title x"),
        vec!["headwater", "obligation_record", "title", "x"]
    );
    assert!(!kinds_in_span("headwater probe stale").contains(&"probe"));
    assert!(kinds_in_span("probe").contains(&"probe"));
    assert!(names("dispatch `hw-build` now", "hw-build"));
    assert!(!names("the next run", "next"));
    assert!(names("run `next`", "next"));
    assert!(names("type `/next`", "next"));
}

#[test]
fn a_second_run_writes_nothing_and_an_edited_copy_is_refused_and_kept() {
    let scratch = a_repository_bound_to_another_taxonomy("rerun");
    let root = &scratch.0;
    succeeded(&headwater(root, &["init", "--harness"]), "the first run");
    let before: Vec<(String, Vec<u8>, std::time::SystemTime)> = harness_files(root)
        .into_iter()
        .map(|path| {
            let at = root.join(&path);
            let bytes = std::fs::read(&at).expect("reads");
            let modified = std::fs::metadata(&at)
                .and_then(|meta| meta.modified())
                .expect("a modified time");
            (path, bytes, modified)
        })
        .collect();

    std::thread::sleep(std::time::Duration::from_millis(20));
    let second = headwater(root, &["init", "--harness"]);
    succeeded(&second, "the second run");
    assert!(
        !String::from_utf8_lossy(&second.stdout).contains("wrote "),
        "the second run wrote a file:\n{}",
        String::from_utf8_lossy(&second.stdout)
    );
    for (path, bytes, modified) in &before {
        let at = root.join(path);
        assert_eq!(&std::fs::read(&at).expect("reads"), bytes, "{path} moved");
        assert_eq!(
            &std::fs::metadata(&at)
                .and_then(|meta| meta.modified())
                .expect("a modified time"),
            modified,
            "{path} was written again"
        );
    }

    // An edited copy is refused, kept byte for byte, and no other file of the
    // set is written in the same run.
    let edited = ".claude/skills/headwater-orient/SKILL.md";
    let mut text = std::fs::read_to_string(root.join(edited)).expect("reads");
    text = text.replacen("# ", "# An adopter's own heading, ", 1);
    std::fs::write(root.join(edited), &text).expect("the edit writes");
    let removed = ".agents/skills/headwater-sweep/SKILL.md";
    std::fs::remove_file(root.join(removed)).expect("the file is removed");

    let refused = headwater(root, &["init", "--harness"]);
    assert_eq!(refused.status.code(), Some(1), "an edited copy is refused");
    assert!(
        String::from_utf8_lossy(&refused.stderr).contains(edited),
        "the refusal names the path:\n{}",
        String::from_utf8_lossy(&refused.stderr)
    );
    assert_eq!(
        std::fs::read_to_string(root.join(edited)).expect("reads"),
        text,
        "the edited copy was overwritten"
    );
    assert!(
        !root.join(removed).exists(),
        "a refused run wrote another file of the set"
    );
}

/// A path the step cannot read for a reason other than its absence is
/// refused, and never read as absent. `.agents` as a regular file makes every
/// read under it fail as not a directory, and the step writes no file.
#[test]
fn a_path_that_cannot_be_read_is_refused_and_not_read_as_absent() {
    let scratch = a_repository_bound_to_another_taxonomy("unreadable");
    let root = &scratch.0;
    std::fs::write(root.join(".agents"), "a file where a directory goes\n").expect("writes");
    let refused = headwater(root, &["init", "--harness"]);
    assert_eq!(
        refused.status.code(),
        Some(1),
        "an unreadable path is refused:\n{}",
        String::from_utf8_lossy(&refused.stdout)
    );
    assert!(
        String::from_utf8_lossy(&refused.stderr).contains(".agents/skills/"),
        "the refusal names the path:\n{}",
        String::from_utf8_lossy(&refused.stderr)
    );
    assert!(
        !root.join(".claude").exists(),
        "a refused run wrote a file of the set"
    );
}

/// `--for` says that it wrote the line, on the run that writes it and on no
/// later one (#2604).
#[test]
fn the_flag_prints_the_line_that_it_writes_and_prints_it_one_time() {
    const SAYS: &str = "wrote the line `harness: codex` into .headwater/taxonomy.yml";
    let scratch = a_repository_bound_to_another_taxonomy("for-line");
    let root = &scratch.0;
    let declared = || {
        std::fs::read_to_string(root.join(".headwater/taxonomy.yml"))
            .expect("reads")
            .lines()
            .filter(|line| *line == "harness: codex")
            .count()
    };
    assert_eq!(declared(), 0, "the declaration has no key before the run");
    for (run, times) in [("the first run", 1), ("the second run", 0)] {
        let output = headwater(root, &["init", "--harness", "--for", "codex"]);
        succeeded(&output, run);
        let said = String::from_utf8_lossy(&output.stdout);
        assert_eq!(said.matches(SAYS).count(), times, "{run}:\n{said}");
        assert_eq!(declared(), 1, "{run} leaves one line");
    }
}

/// A left-out skill or agent that cannot be read stays, and the step and the
/// check each name it with the reason and exit 0 (#2604). The other left-out
/// skills go.
#[cfg(unix)]
#[test]
fn a_left_out_copy_that_cannot_be_read_stays_and_is_named_with_the_reason() {
    use std::os::unix::fs::PermissionsExt;
    let skill = |name: &str| format!(".claude/skills/{name}/SKILL.md");
    let agent = ".claude/agents/headwater-maintainer.md".to_string();
    for (label, path, goes) in [
        ("skill", skill("headwater-sweep"), agent.clone()),
        ("agent", agent, skill("headwater-sweep")),
    ] {
        let scratch = a_repository_bound_to_another_taxonomy(&format!("left-out-{label}"));
        let root = &scratch.0;
        succeeded(&headwater(root, &["init", "--harness"]), "the full install");
        let at = root.join(&path);
        std::fs::set_permissions(&at, std::fs::Permissions::from_mode(0o000))
            .expect("the mode is set");
        // A process that reads the file anyway, as root does, skips the case.
        if std::fs::read(&at).is_ok() {
            return;
        }
        for arguments in [
            &["init", "--harness", "--for", "codex"][..],
            &["init", "--harness", "--check"],
        ] {
            let output = headwater(root, arguments);
            succeeded(&output, &format!("{arguments:?}"));
            let said = String::from_utf8_lossy(&output.stdout);
            let named: Vec<&str> = said.lines().filter(|line| line.contains(&path)).collect();
            assert_eq!(named.len(), 1, "{arguments:?} names {path} once:\n{said}");
            assert!(
                named[0].contains(&format!("kept {path}"))
                    && named[0].contains(&format!("cannot read {path}: ")),
                "{arguments:?}: {}",
                named[0]
            );
            assert!(at.exists(), "{arguments:?} keeps {path}");
            for gone in [
                goes.clone(),
                skill("headwater-orient"),
                skill("headwater-authoring"),
                skill("headwater-taxonomy"),
            ] {
                assert!(!root.join(&gone).exists(), "{arguments:?} removes {gone}");
            }
        }
    }
}

#[test]
fn a_copy_an_earlier_release_wrote_is_replaced_and_a_copy_with_no_record_is_refused() {
    let scratch = a_repository_bound_to_another_taxonomy("upgrade");
    let root = &scratch.0;
    succeeded(&headwater(root, &["init", "--harness"]), "the first run");
    let path = ".claude/agents/headwater-maintainer.md";
    let current = std::fs::read_to_string(root.join(path)).expect("reads");

    // An earlier release: other text, with a record that agrees with it.
    let earlier_text = "---\nname: headwater-maintainer\n---\n\nAn earlier text.\n";
    let earlier = format!(
        "{earlier_text}<!-- installed by headwater init --harness, digest sha256:{} -->\n",
        headwater_hash::hex(earlier_text.as_bytes())
    );
    std::fs::write(root.join(path), &earlier).expect("writes");
    succeeded(&headwater(root, &["init", "--harness"]), "the upgrade run");
    assert_eq!(
        std::fs::read_to_string(root.join(path)).expect("reads"),
        current,
        "the earlier copy is replaced by this release"
    );

    // The same text with no record is somebody else's file.
    std::fs::write(root.join(path), earlier_text).expect("writes");
    let refused = headwater(root, &["init", "--harness"]);
    assert_eq!(refused.status.code(), Some(1));
    assert_eq!(
        std::fs::read_to_string(root.join(path)).expect("reads"),
        earlier_text
    );
}

/// Each sentence of a text. A paragraph of a shipped text is one line, so a
/// read by line would let a tag in one sentence excuse another sentence.
fn sentences(text: &str) -> Vec<&str> {
    text.lines()
        .flat_map(|line| line.split(". "))
        .filter(|sentence| !sentence.trim().is_empty())
        .collect()
}

/// The language that a corpus declares decides which spelling `headwater
/// check` refuses, so a shipped text that calls a British spelling an error is
/// false under `en-AU` (#3010, HW-DR-0206).
#[test]
fn no_shipped_text_calls_a_british_spelling_an_error_without_the_tag_that_makes_it_one() {
    // What each of the two skills says instead. Without this half, a text that
    // drops the rule passes.
    let rules = [
        (
            "headwater-authoring/SKILL.md",
            "a spelling that the declared language of the corpus refuses \
             (under the tag `en-US`, a British one such as `behaviour`)",
        ),
        (
            "headwater-taxonomy/SKILL.md",
            "A contraction, a spelling that the declared language refuses and a \
             hard-wrapped block are errors on the first ground. The `tag` and the \
             `spellings` of the language regime decide which spelling that is: \
             under `en-US`, a British one such as `behaviour` is refused.",
        ),
    ];

    let install = a_repository_bound_to_another_taxonomy("spelling-install");
    succeeded(
        &headwater(&install.0, &["init", "--harness"]),
        "the install",
    );
    // `--plugin` refuses `--root`, so the helper above cannot call it.
    let plugin = Scratch::new("spelling-plugin");
    let folder = plugin.0.join("plugin");
    succeeded(
        &Command::new(env!("CARGO_BIN_EXE_headwater"))
            .args(["init", "--harness", "--plugin"])
            .arg(&folder)
            .current_dir(&plugin.0)
            .output()
            .expect("the binary runs"),
        "the plugin",
    );
    let mut of_the_plugin = BTreeSet::new();
    files_under(&folder, &folder, &mut of_the_plugin);

    // The install holds each of the four skills twice and the agent once.
    let forms = [
        ("install", &install.0, harness_files(&install.0), 9, 2),
        ("plugin", &folder, of_the_plugin, 5, 1),
    ];
    let mut wrong = Vec::new();
    for (form, root, files, texts, copies) in forms {
        let markdown = files.iter().filter(|path| path.ends_with(".md")).count();
        assert_eq!(
            markdown, texts,
            "the {form} has each skill and the agent: {files:?}"
        );
        for path in &files {
            let text = std::fs::read_to_string(root.join(path)).expect("a shipped file reads");
            for sentence in sentences(&text) {
                let lower = sentence.to_lowercase();
                if (lower.contains("british") || lower.contains("australian"))
                    && !sentence.contains("`en-US`")
                {
                    wrong.push(format!("{form} {path}: {sentence}"));
                }
            }
        }
        for (skill, rule) in rules {
            let holding = files
                .iter()
                .filter(|path| path.ends_with(skill))
                .filter(|path| {
                    std::fs::read_to_string(root.join(path))
                        .expect("a shipped file reads")
                        .contains(rule)
                })
                .count();
            if holding != copies {
                wrong.push(format!(
                    "{form} {skill}: {holding} of {copies} copies say: {rule}"
                ));
            }
        }
    }
    assert!(
        wrong.is_empty(),
        "{} faults:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
}

#[test]
fn the_harness_check_passes_on_this_repository_and_fails_on_one_changed_byte() {
    let output = headwater(&repository(), &["init", "--harness", "--check"]);
    succeeded(
        &output,
        "`headwater init --harness --check` over this repository",
    );

    // A scratch copy of the installed set, with one byte of one file changed.
    let scratch = Scratch::new("check");
    let root = &scratch.0;
    for path in the_paths_the_contract_names() {
        let to = root.join(&path);
        std::fs::create_dir_all(to.parent().expect("a parent")).expect("made");
        std::fs::copy(repository().join(&path), &to).expect("the installed copy copies");
    }
    succeeded(
        &headwater(root, &["init", "--harness", "--check"]),
        "`--check` over an exact copy",
    );
    let changed = ".claude/skills/headwater-orient/SKILL.md";
    let mut bytes = std::fs::read(root.join(changed)).expect("reads");
    let last = bytes.len() - 2;
    bytes[last] = if bytes[last] == b'x' { b'y' } else { b'x' };
    std::fs::write(root.join(changed), &bytes).expect("writes");
    let before = std::fs::read(root.join(changed)).expect("reads");

    let refused = headwater(root, &["init", "--harness", "--check"]);
    assert_eq!(
        refused.status.code(),
        Some(1),
        "one changed byte fails `--check`"
    );
    assert!(
        String::from_utf8_lossy(&refused.stderr).contains(changed),
        "the failure names the path:\n{}",
        String::from_utf8_lossy(&refused.stderr)
    );
    assert_eq!(
        std::fs::read(root.join(changed)).expect("reads"),
        before,
        "`--check` wrote a file"
    );
    assert!(
        !root.join(".headwater").exists(),
        "`--check` bound the repository"
    );
}

/// Run git in `at` with no configuration of the host's that could move a byte.
fn git(at: &Path, arguments: &[&str]) {
    let output = Command::new("git")
        .args([
            "-c",
            "core.autocrlf=false",
            "-c",
            "core.hooksPath=/dev/null",
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@example.invalid",
        ])
        .args(arguments)
        .current_dir(at)
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .output()
        .expect("git runs");
    succeeded(&output, &format!("git {}", arguments.join(" ")));
}

/// An adopter on Windows clones with `core.autocrlf=true`, and git writes each
/// `\n` of the set as `\r\n`. The copy is still the step's own: `--check`
/// passes on it, and a plain run writes nothing and refuses nothing. The
/// line endings come from a real clone, so the case holds what git does and
/// not what this test assumes it does.
#[test]
fn a_set_git_checked_out_with_crlf_line_endings_passes_the_check_and_a_rerun_writes_nothing() {
    let scratch = a_repository_bound_to_another_taxonomy("crlf");
    let root = &scratch.0;
    succeeded(&headwater(root, &["init", "--harness"]), "the first run");
    let paths = harness_files(root);
    assert_eq!(paths.len(), 11, "the step wrote the set");

    // Commit the set as the step wrote it, and clone it with autocrlf.
    let origin = Scratch::new("crlf-origin");
    for path in &paths {
        let to = origin.0.join(path);
        std::fs::create_dir_all(to.parent().expect("a parent")).expect("made");
        std::fs::copy(root.join(path), &to).expect("the written copy copies");
    }
    git(&origin.0, &["init", "--quiet"]);
    git(&origin.0, &["add", "--all"]);
    git(&origin.0, &["commit", "--quiet", "--message", "the set"]);
    let clone = Scratch::new("crlf-clone");
    let checkout = clone.0.join("checkout");
    git(
        &clone.0,
        &[
            "-c",
            "core.autocrlf=true",
            "clone",
            "--quiet",
            "--config",
            "core.autocrlf=true",
            origin.0.to_str().expect("a UTF-8 path"),
            "checkout",
        ],
    );
    for path in &paths {
        let bytes = std::fs::read(checkout.join(path)).expect("the clone holds the path");
        let text = String::from_utf8(bytes.clone()).expect("UTF-8");
        assert!(
            text.contains("\r\n") && !text.replace("\r\n", "").contains('\n'),
            "git wrote {path} with CRLF line endings throughout"
        );
        std::fs::write(root.join(path), &bytes).expect("the checked-out copy writes");
    }
    let before: Vec<(String, Vec<u8>)> = paths
        .iter()
        .map(|path| (path.clone(), std::fs::read(root.join(path)).expect("reads")))
        .collect();

    succeeded(
        &headwater(root, &["init", "--harness", "--check"]),
        "`--check` over a CRLF checkout",
    );
    let rerun = headwater(root, &["init", "--harness"]);
    succeeded(&rerun, "a run over a CRLF checkout");
    assert!(
        !String::from_utf8_lossy(&rerun.stdout).contains("wrote "),
        "the run over a CRLF checkout wrote a file:\n{}",
        String::from_utf8_lossy(&rerun.stdout)
    );
    for (path, bytes) in &before {
        assert_eq!(
            &std::fs::read(root.join(path)).expect("reads"),
            bytes,
            "{path} moved"
        );
    }

    // One changed byte above the record of a CRLF copy still fails the check.
    let changed = ".claude/skills/headwater-orient/SKILL.md";
    let text = std::fs::read_to_string(root.join(changed)).expect("reads");
    std::fs::write(root.join(changed), text.replacen("# ", "#  ", 1)).expect("writes");
    let refused = headwater(root, &["init", "--harness", "--check"]);
    assert_eq!(
        refused.status.code(),
        Some(1),
        "an edited CRLF copy fails `--check`"
    );
    assert!(
        String::from_utf8_lossy(&refused.stderr).contains(changed),
        "the failure names the path:\n{}",
        String::from_utf8_lossy(&refused.stderr)
    );
}

/// The gate's other two directions: an absent path fails it, and so does a
/// copy an earlier release wrote, which the step itself would replace. So
/// `--check` passes only on this release, and not on every file the step
/// would accept.
#[test]
fn the_harness_check_fails_on_an_absent_path_and_on_a_copy_an_earlier_release_wrote() {
    let scratch = Scratch::new("check-directions");
    let root = &scratch.0;
    for path in the_paths_the_contract_names() {
        let to = root.join(&path);
        std::fs::create_dir_all(to.parent().expect("a parent")).expect("made");
        std::fs::copy(repository().join(&path), &to).expect("the installed copy copies");
    }
    let absent = ".agents/skills/headwater-taxonomy/SKILL.md";
    std::fs::remove_file(root.join(absent)).expect("removed");
    let refused = headwater(root, &["init", "--harness", "--check"]);
    assert_eq!(
        refused.status.code(),
        Some(1),
        "an absent path fails `--check`"
    );
    assert!(String::from_utf8_lossy(&refused.stderr).contains(absent));
    assert!(
        !root.join(absent).exists(),
        "`--check` wrote the absent file"
    );

    std::fs::copy(repository().join(absent), root.join(absent)).expect("the gap is filled");
    let earlier_text = "---\nname: headwater-sweep\n---\n\nAn earlier text.\n";
    let earlier = format!(
        "{earlier_text}<!-- installed by headwater init --harness, digest sha256:{} -->\n",
        headwater_hash::hex(earlier_text.as_bytes())
    );
    let path = ".claude/skills/headwater-sweep/SKILL.md";
    std::fs::write(root.join(path), &earlier).expect("writes");
    let refused = headwater(root, &["init", "--harness", "--check"]);
    assert_eq!(
        refused.status.code(),
        Some(1),
        "a copy an earlier release wrote fails `--check`"
    );
    assert!(String::from_utf8_lossy(&refused.stderr).contains(path));
    assert_eq!(
        std::fs::read_to_string(root.join(path)).expect("reads"),
        earlier
    );
}

/// Every rule of the engine whose identifier opens `warrant.` or
/// `provenance.` is named, as a code span, in the paragraph of the shipped
/// authoring skill that opens `**The provenance block.**` (#1852). That
/// paragraph once said two checks read the block when five did, because
/// nothing tied the list to the engine.
///
/// The two prefixes are the contract: every rule that reads the provenance
/// block today carries one of them, and `provenance.shape.invalid` is the
/// one under the second (HW-OBL-0030). A future rule that reads the block
/// under a third prefix is one this case cannot see.
#[test]
fn every_warrant_rule_the_engine_carries_is_named_in_the_provenance_paragraph_of_the_authoring_skill(
) {
    let path = "engine/crates/cli/harness/skills/headwater-authoring/SKILL.md";
    let text = std::fs::read_to_string(repository().join(path)).expect("the skill reads");
    let start = text
        .find("**The provenance block.**")
        .expect("the skill has a provenance-block paragraph");
    let paragraph = text[start..].split("\n\n").next().expect("one paragraph");
    let named: BTreeSet<&str> = spans(paragraph).into_iter().collect();
    let warrant_rules: Vec<&str> = headwater_check::RULES
        .iter()
        .copied()
        .filter(|rule| rule.starts_with("warrant.") || rule.starts_with("provenance."))
        .collect();
    assert!(
        warrant_rules.len() >= 5,
        "the engine carries at least the five warrant rules of #1852, and found {warrant_rules:?}"
    );
    let missing: Vec<&str> = warrant_rules
        .into_iter()
        .filter(|rule| !named.contains(rule))
        .collect();
    assert!(
        missing.is_empty(),
        "the provenance-block paragraph of {path} does not name {missing:?}"
    );
}

/// The shipped authoring skill tells an agent that a rewrite of the body of
/// an accepted document drops the acceptance, and that a dated note appended
/// below the accepted text keeps it (#2272). HW-OBL-0030 and HW-OBL-0080
/// kept `accepted_by` after an agent rewrote them, because the skill said
/// only that an agent never moves a warrant to `accepted`. The owner ruled on
/// 2026-12-05 (on #1492) that the rewrite drops the acceptance, and on
/// 2026-12-06 (on #2272) that a dated note below the text keeps it.
///
/// This is a pin on the text of the provenance section, from
/// `**The provenance block.**` to the paragraph that opens
/// ``**The `status` line``. It does not read the corpus state of either
/// record, because the owner's re-acceptance would turn such a case red.
#[test]
fn the_authoring_skill_says_an_agent_rewrite_of_an_accepted_body_sets_asserted_and_drops_accepted_by(
) {
    let path = "engine/crates/cli/harness/skills/headwater-authoring/SKILL.md";
    let text = std::fs::read_to_string(repository().join(path)).expect("the skill reads");
    let start = text
        .find("**The provenance block.**")
        .unwrap_or_else(|| panic!("{path} has a `**The provenance block.**` paragraph"));
    let end = text[start..]
        .find("**The `status` line")
        .map(|at| start + at)
        .unwrap_or_else(|| panic!("{path} has a paragraph that opens ``**The `status` line``"));
    let section = &text[start..end];
    let negated = |sentence: &str| sentence.contains(" not ") || sentence.contains("never");
    let rule = section.split("\n\n").find(|paragraph| {
        // One sentence names the rewrite and both of its verbs, each next to
        // the code span it acts on, and no negation in it turns the rule round.
        let drops = paragraph.split(". ").any(|sentence| {
            sentence.contains("rewrite")
                && sentence.contains("sets `warrant: asserted`")
                && sentence.contains("removes `accepted_by`")
                && !negated(sentence)
        });
        // The sentence that names the dated note states that it keeps the
        // acceptance, under the same refusal of a negation.
        let keeps = paragraph.split(". ").any(|sentence| {
            sentence.contains("dated note")
                && sentence.contains("changes none")
                && sentence.contains("keeps the acceptance")
                && !negated(sentence)
        });
        drops && keeps
    });
    assert!(
        rule.is_some(),
        "no paragraph of the provenance section of {path} says that an agent rewrite of an accepted body sets `warrant: asserted` and removes `accepted_by`, and that a dated note below the accepted text keeps the acceptance"
    );
}

/// Item `n` under `## The stop rules` of `path`, up to its newline. It
/// panics when the heading or the item is missing, so that a moved heading
/// fails the case rather than passing it with nothing to read.
fn stop_rule(path: &str, n: usize) -> String {
    let text = std::fs::read_to_string(repository().join(path)).expect("the file reads");
    let start = text
        .find("\n## The stop rules\n")
        .unwrap_or_else(|| panic!("{path} has a `## The stop rules` section"));
    let section = &text[start + 1..];
    let end = section[1..]
        .find("\n## ")
        .map_or(section.len(), |at| at + 1);
    section[..end]
        .lines()
        .find(|line| line.starts_with(&format!("{n}. ")))
        .unwrap_or_else(|| panic!("the stop rules of {path} have an item that opens `{n}. `"))
        .to_owned()
}

/// The first item under `## The stop rules` of `path`.
fn first_stop_rule(path: &str) -> String {
    stop_rule(path, 1)
}

/// Stop rule 1 of the shipped authoring skill, and of [AI integration](../../../../docs/spec/ai-integration.md) which it restates,
/// counts a ruling that the person states in the conversation as evidence for
/// a decision record (#1974). The rule once said "if no work item, commit,
/// discussion or measurement supports it, halt and ask", and in phase B of
/// #1881, 8 of 28 failed supersessions halted for an outside link after the
/// person had just ruled. The owner ruled on 2026-11-22 that the ruling is the
/// evidence and that the record names who ruled and when.
///
/// This is a pin on the text. The replay that would show an agent now records
/// the ruling and goes on was not run: the owner ruled no paid rerun (#1882).
#[test]
fn the_first_stop_rule_of_the_authoring_skill_counts_a_ruling_stated_in_the_conversation_as_evidence(
) {
    for path in [
        "engine/crates/cli/harness/skills/headwater-authoring/SKILL.md",
        "docs/spec/ai-integration.md",
    ] {
        let item = first_stop_rule(path).to_lowercase();
        for phrase in [
            // Through the full stop, so that a condition appended to the
            // sentence fails the case rather than narrowing the rule unseen.
            "ruling that the person states in the conversation is evidence for the record.",
            "who ruled and when",
            // The session goes on after a stated ruling. Without this pin, a
            // rule that records the ruling and then stops passes the case.
            "and continue",
            "only when neither the conversation nor",
            "halt",
            // The fallback when nothing supports the decision.
            "confirms that none exists, record the document as",
            "unevidenced",
            "fabricated",
        ] {
            assert!(
                item.contains(phrase),
                "stop rule 1 of {path} does not say {phrase:?}: {item}"
            );
        }
    }
    // A text pin of phrases passes a contrary sentence added beside them, such
    // as "It counts only after the person signs it in a work item." So each
    // item is pinned whole as well. Change this table with the rule.
    for (path, ruled) in [
        (
            "engine/crates/cli/harness/skills/headwater-authoring/SKILL.md",
            "1. **No decision record with no evidence.** A ruling that the person states in the conversation is evidence for the record. Record who ruled and when, in the provenance or the rationale as the kind's facets and sections allow, and continue. Halt and ask only when neither the conversation nor a work item, commit, discussion or measurement supports the decision. Where the human confirms that none exists, record the document as unevidenced. A fabricated rationale is worse than an admitted absence, because somebody will cite it.",
        ),
        (
            "docs/spec/ai-integration.md",
            "1. **No decision record without evidence.** A ruling that the person states in the conversation is evidence for the record. The assistant records who ruled and when, in the provenance or the rationale as the kind's facets and sections allow, and continues. It halts and asks only when neither the conversation nor any work item, commit, discussion, or measurement supports the decision. If the human confirms that none exists, record the document as `unevidenced` ([authoring and lifecycle](authoring-and-lifecycle.md#evidence-has-three-honest-states-not-two)). Never invent rationale — a fabricated *why* is worse than an admitted absence, because someone will cite it.",
        ),
    ] {
        assert_eq!(
            first_stop_rule(path),
            ruled,
            "stop rule 1 of {path} is not the text the owner ruled on 2026-11-22"
        );
    }
}

/// The status paragraph of the shipped authoring skill carries the owner's
/// ruling on #1973: a settled document is proposed at its kind's first settled
/// state, unless the repository states its own rule. It once ended "Where the
/// repository states no rule, ask", and in phase B of #1881, 16 of 28 failed
/// supersessions left the successor at `draft`. The paragraph is pinned whole,
/// so a sentence added beside it, or the old "ask" put back, fails the case.
/// The relations paragraph names the warning that reports a pending
/// supersession. Change this table with the rule.
#[test]
fn the_authoring_skill_proposes_a_settled_document_at_its_first_settled_state() {
    let path = "engine/crates/cli/harness/skills/headwater-authoring/SKILL.md";
    let text = std::fs::read_to_string(repository().join(path)).expect("the file reads");
    let status = text
        .lines()
        .find(|line| line.starts_with("**The `status` line"))
        .unwrap_or_else(|| panic!("{path} has a status paragraph"));
    assert_eq!(
        status,
        "**The `status` line opens at the initial state of the kind's regime, and a settled document leaves it before you propose it.** `headwater new` writes the initial state, because a regime opens there. When the conversation has settled the decision, propose the document at the kind's first settled state, for example `current`, and not at `draft`. Keep the initial state only where you ask a reader to comment and not to rely on the document. Follow this rule unless the repository states its own rule, for example in its overlay."
    );
    assert!(
        text.contains(
            "Until then, `lifecycle.state.set_after_initial` warns against the new document, and that warning tells you that the supersession is still pending."
        ),
        "{path} does not name the warning of a pending supersession"
    );
}

/// Stop rule 5 of the shipped authoring skill, and of [AI integration](../../../../docs/spec/ai-integration.md),
/// lets an agent write `accepted_by`, and move the warrant to `accepted`, on a
/// document it drafts, where a named human reviews the pull request before the
/// merge. Where no person reads the document before the merge, the agent keeps
/// `warrant: asserted` and writes no `accepted_by` (#2317). The skill once said
/// "Never move a `warrant` to `accepted` yourself, on any document, at any
/// time", which forbade what the rule in force permits. The owner ruled on
/// 2026-12-08 (on #2317) that the rule in force wins.
///
/// The shipped skill states the condition in its own words and says "the
/// default branch", because an adopter's default branch can have another name.
/// This is a pin on the text. Change this table with the rule.
#[test]
fn the_authoring_skill_lets_an_agent_stamp_a_document_it_drafts_where_a_named_human_reviews_the_pull_request(
) {
    let skill = "engine/crates/cli/harness/skills/headwater-authoring/SKILL.md";
    for path in [skill, "docs/spec/ai-integration.md"] {
        let item = stop_rule(path, 5).to_lowercase();
        for phrase in [
            "no self-acceptance",
            "accepted_by",
            "named human",
            "before the merge",
            // The fallback when no person reads the document before the merge.
            "asserted",
        ] {
            assert!(
                item.contains(phrase),
                "stop rule 5 of {path} does not say {phrase:?}: {item}"
            );
        }
    }
    // A phrase check passes a contrary sentence added beside the phrases, so
    // the skill's item is pinned whole as well.
    assert_eq!(
        stop_rule(skill, 5),
        "5. **No self-acceptance.** Self-acceptance is a document that reaches the default branch with no human review between the draft and the merge. You may write `accepted_by` on a document you draft, and set its warrant to `accepted`, where the document goes into a pull request that a named human reviews before the merge. Where no human will read the document before the merge, mark it `asserted` and write no `accepted_by`.",
        "stop rule 5 of {skill} is not the text the owner ruled on 2026-12-08"
    );
    // The provenance section states the same permission and fallback, and no
    // sentence of it forbids the stamp on every document.
    let text = std::fs::read_to_string(repository().join(skill)).expect("the skill reads");
    let start = text
        .find("**The provenance block.**")
        .unwrap_or_else(|| panic!("{skill} has a `**The provenance block.**` paragraph"));
    let end = text[start..]
        .find("**The `status` line")
        .map(|at| start + at)
        .unwrap_or_else(|| panic!("{skill} has a paragraph that opens ``**The `status` line``"));
    let section = &text[start..end];
    assert!(
        !section.contains("Never move a `warrant` to `accepted`"),
        "the provenance section of {skill} still forbids the move to `accepted`"
    );
    let ruled = "**Write `accepted_by` and `warrant: accepted` on a document you draft only where a named human reviews the pull request before the merge.** The merge is the acceptance, so a stamp on a branch is a proposal that the reviewer accepts with the rest of the change. Where no person will read the document before it merges, for example in a run that merges its own pull request, keep `warrant: asserted` and write no `accepted_by`. ";
    assert!(
        section.contains(ruled),
        "the provenance section of {skill} does not state the ruled permission and its fallback: {ruled:?}"
    );
    let forbids = section
        .split(". ")
        .find(|sentence| sentence.contains("`accepted`") && sentence.contains("on any document"));
    assert!(
        forbids.is_none(),
        "a sentence of the provenance section of {skill} forbids the move to `accepted` on every document: {forbids:?}"
    );
}

/// Every skill, agent and command of this repository that opens front matter
/// has front matter a strict YAML reader loads as a mapping. The Copilot CLI
/// parses front matter as YAML and drops a file it cannot parse, and this
/// repository's own runs may meet it (#2455).
#[test]
fn every_front_matter_of_this_repository_loads_under_a_strict_yaml_reader() {
    let mut files = Vec::new();
    for directory in [".claude/agents", ".claude/commands"] {
        for entry in std::fs::read_dir(repository().join(directory))
            .expect("the directory reads")
            .flatten()
        {
            files.push(entry.path());
        }
    }
    for entry in std::fs::read_dir(repository().join(".claude/skills"))
        .expect("the skills read")
        .flatten()
    {
        files.push(entry.path().join("SKILL.md"));
    }
    let mut read = 0;
    let mut refused = Vec::new();
    for file in files {
        if file.extension().and_then(|extension| extension.to_str()) != Some("md") {
            continue;
        }
        let Ok(source) = std::fs::read_to_string(&file) else {
            continue;
        };
        let mut lines = source.lines();
        if lines.next() != Some("---") {
            continue;
        }
        read += 1;
        let front: Vec<&str> = lines.take_while(|line| *line != "---").collect();
        let loads = headwater_yaml::load(&(front.join("\n") + "\n"))
            .is_ok_and(|loaded| loaded.value.as_map().is_some());
        if !loads {
            refused.push(file.display().to_string());
        }
    }
    assert!(read > 10, "the walk read {read} files with front matter");
    assert!(
        refused.is_empty(),
        "a strict YAML reader refuses {refused:?}"
    );
}
