// SPDX-License-Identifier: Apache-2.0
//! A repository that states that `.headwater/corpus.json` is not committed
//! ([#2578](https://github.com/headwater-ai/headwater/issues/2578)).
//!
//! The statement is `descriptor: {committed: false}` in the consumer
//! declaration. Each case runs the built binary over a scratch copy of the
//! `answered-export` fixture, and states beside each result what the same
//! tree gives without the statement, because the default must not move.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT: AtomicU64 = AtomicU64::new(0);

const DESCRIPTOR: &str = ".headwater/corpus.json";
const DECLARATION: &str = ".headwater/taxonomy.yml";
const STATEMENT: &str = "\ndescriptor:\n  committed: false\n";

/// A directory that is removed when this value is dropped.
struct Scratch(PathBuf);

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

impl std::ops::Deref for Scratch {
    type Target = Path;
    fn deref(&self) -> &Path {
        &self.0
    }
}

fn scratch() -> Scratch {
    let suffix = NEXT.fetch_add(1, Ordering::Relaxed);
    let path = std::env::temp_dir().join(format!(
        "headwater-cli-descriptor-committed-{}-{suffix}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&path);
    std::fs::create_dir_all(&path).expect("the scratch directory is made");
    Scratch(path)
}

fn copy_tree(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).expect("the directory is made");
    for entry in std::fs::read_dir(from).expect("the directory reads") {
        let entry = entry.expect("the entry reads");
        let target = to.join(entry.file_name());
        match entry.path().is_dir() {
            true => copy_tree(&entry.path(), &target),
            false => {
                std::fs::copy(entry.path(), &target).expect("the file copies");
            }
        }
    }
}

/// The exit status and both streams of one verb over `root`.
fn run(root: &Path, args: &[&str]) -> (Option<i32>, String) {
    let output = Command::new(env!("CARGO_BIN_EXE_headwater"))
        .args(args)
        .arg("--root")
        .arg(root)
        .output()
        .expect("the binary runs");
    (
        output.status.code(),
        format!(
            "{}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        ),
    )
}

/// Run a verb and hold its exit status, and give what it said.
fn exits(root: &Path, args: &[&str], code: i32) -> String {
    let (found, said) = run(root, args);
    assert_eq!(found, Some(code), "`{}` said:\n{said}", args.join(" "));
    said
}

fn git(at: &Path, arguments: &[&str]) {
    let output = Command::new("git")
        .args(["-c", "user.name=t", "-c", "user.email=t@example.invalid"])
        .args(["-c", "core.autocrlf=false"])
        .args(arguments)
        .current_dir(at)
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .output()
        .expect("git runs");
    assert!(
        output.status.success(),
        "git {}: {}",
        arguments.join(" "),
        String::from_utf8_lossy(&output.stderr)
    );
}

fn read(root: &Path, at: &str) -> String {
    std::fs::read_to_string(root.join(at)).unwrap_or_else(|error| panic!("{at}: {error}"))
}

fn put(root: &Path, at: &str, text: &str) {
    std::fs::write(root.join(at), text).unwrap_or_else(|error| panic!("{at}: {error}"));
}

/// Replace `from`, which must be there, in one file.
fn edit(root: &Path, at: &str, from: &str, to: &str) {
    let text = read(root, at);
    assert!(text.contains(from), "{at} does not hold {from:?}:\n{text}");
    put(root, at, &text.replace(from, to));
}

/// The fixture with a resolved lock and `block` at the end of its
/// declaration. Nothing is generated yet.
fn resolved(block: &str) -> Scratch {
    let root = scratch();
    copy_tree(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/answered-export"),
        &root,
    );
    std::fs::rename(root.join("packages"), root.join(".headwater/packages"))
        .expect("the package moves");
    exits(&root, &["taxonomy", "resolve"], 0);
    let declared = read(&root, DECLARATION);
    put(&root, DECLARATION, &format!("{declared}{block}"));
    root
}

/// [`resolved`], with every projection generated.
fn generated(block: &str) -> Scratch {
    let root = resolved(block);
    exits(&root, &["generate"], 0);
    root
}

/// Rewrite the emitter set that the descriptor in the tree records, as a copy
/// that another engine wrote has it, and answer the number written. It is one past what this engine
/// wrote, and never a literal: a literal 2 became this engine's own number at
/// the raise of #2551, and the rewrite then changed nothing.
fn foreign_emitter_set(root: &Path) -> u32 {
    let text = read(root, DESCRIPTOR);
    let line = text
        .lines()
        .find(|line| line.contains("\"emitter_set\""))
        .expect("the descriptor records an emitter set")
        .to_string();
    let own: u32 = line
        .trim()
        .trim_start_matches("\"emitter_set\":")
        .trim()
        .trim_end_matches(',')
        .parse()
        .unwrap_or_else(|error| panic!("the emitter set is a number in `{line}`: {error}"));
    let foreign = format!("  \"emitter_set\": {},", own + 1);
    assert_ne!(line, foreign, "the rewrite changes the line");
    put(root, DESCRIPTOR, &text.replace(&line, &foreign));
    own + 1
}

/// The decisive case: the tree a clone gives, and not one a test emptied.
#[test]
fn a_clone_that_states_the_descriptor_is_not_committed_passes_generate_check_without_it() {
    let origin = generated(STATEMENT);
    put(&origin, ".gitignore", ".headwater/corpus.json\n");
    git(&origin, &["init", "-q"]);
    git(&origin, &["add", "-A"]);
    git(&origin, &["commit", "-q", "-m", "adopt"]);

    let holder = scratch();
    let from = origin.to_string_lossy().to_string();
    git(&holder, &["clone", "-q", &from, "one"]);
    git(&holder, &["clone", "-q", &from, "two"]);

    let clone = holder.join("one");
    assert!(!clone.join(DESCRIPTOR).exists(), "the clone holds the file");
    let said = exits(&clone, &["generate", "--check"], 0);
    assert!(
        said.contains("not committed") && said.contains("`headwater generate` writes it"),
        "the run does not say why the absent file is no failure:\n{said}"
    );
    assert!(!clone.join(DESCRIPTOR).exists(), "`--check` wrote the file");

    // The statement reaches one file. Another projection that is stale fails.
    let export = read(&clone, "exports/filtered.json");
    put(&clone, "exports/filtered.json", &format!("{export}\n"));
    let said = exits(&clone, &["generate", "--check"], 1);
    assert!(
        said.contains("exports/filtered.json") && said.contains("committed, and it is not what"),
        "the stale export is not named:\n{said}"
    );

    // So does another projection that is absent.
    std::fs::remove_file(clone.join("exports/filtered.json")).expect("the export goes");
    let said = exits(&clone, &["generate", "--check"], 1);
    assert!(
        said.contains("exports/filtered.json\n    not committed, and this run would write it"),
        "the absent export is not named:\n{said}"
    );

    // Without the statement, the same clone fails, as it always did.
    let clone = holder.join("two");
    edit(&clone, DECLARATION, STATEMENT, "");
    let said = exits(&clone, &["generate", "--check"], 1);
    assert!(
        said.contains(&format!(
            "{DESCRIPTOR}\n    not committed, and this run would write it"
        )),
        "the absent descriptor is not named:\n{said}"
    );
}

/// The statement changes what `--check` holds and nothing that `generate`
/// writes, and it does not move the lock. `committed: true` is the default.
#[test]
fn generate_writes_the_same_descriptor_with_and_without_the_statement() {
    let default = generated("");
    let stated = generated(STATEMENT);
    let explicit = generated("\ndescriptor:\n  committed: true\n");
    let bytes = read(&default, DESCRIPTOR);
    assert_eq!(read(&stated, DESCRIPTOR), bytes);
    assert_eq!(read(&explicit, DESCRIPTOR), bytes);

    // A second run writes over a copy that is not current.
    foreign_emitter_set(&stated);
    exits(&stated, &["generate"], 0);
    assert_eq!(read(&stated, DESCRIPTOR), bytes);

    let lock = ".headwater/taxonomy.lock";
    exits(&stated, &["taxonomy", "resolve"], 0);
    exits(&stated, &["taxonomy", "resolve", "--check"], 0);
    assert_eq!(read(&stated, lock), read(&default, lock));

    std::fs::remove_file(explicit.join(DESCRIPTOR)).expect("the file goes");
    exits(&explicit, &["generate", "--check"], 1);
}

/// One row for each state the file can be in, with the exit status and a
/// phrase of the line under both declarations.
#[test]
fn generate_check_holds_each_state_of_the_descriptor() {
    type State = (
        &'static str,
        fn(&Path),
        (i32, &'static str),
        (i32, &'static str),
    );
    let states: [State; 6] = [
        (
            "absent",
            |root| std::fs::remove_file(root.join(DESCRIPTOR)).expect("the file goes"),
            (0, "`headwater generate` writes it"),
            (1, "not committed, and this run would write it"),
        ),
        ("current", |_| {}, (0, "unchanged"), (0, "unchanged")),
        (
            "not current",
            |root| edit(root, DESCRIPTOR, "\"corpora\"", "\"corpora_before\""),
            (0, "`headwater generate` writes it again"),
            (1, "committed, and it is not what"),
        ),
        (
            "authored",
            |root| put(root, DESCRIPTOR, "{\"mine\": true}\n"),
            (1, "it carries no generated-file marker"),
            (1, "it carries no generated-file marker"),
        ),
        (
            "authored, and not UTF-8",
            |root| std::fs::write(root.join(DESCRIPTOR), b"authored \xff\n").expect("it writes"),
            (1, "this engine cannot read"),
            (1, "not committed, and this run would write it"),
        ),
        (
            "a directory",
            |root| {
                std::fs::remove_file(root.join(DESCRIPTOR)).expect("the file goes");
                std::fs::create_dir(root.join(DESCRIPTOR)).expect("the directory is made");
            },
            (1, "this engine cannot read"),
            (1, "not committed, and this run would write it"),
        ),
    ];
    for (name, make, stated, default) in states {
        for (block, (code, line)) in [(STATEMENT, stated), ("", default)] {
            let root = generated(block);
            make(&root);
            let (found, said) = run(&root, &["generate", "--check"]);
            assert_eq!(found, Some(code), "{name}, under {block:?}:\n{said}");
            if name != "absent" {
                assert!(!said.contains("not in this tree"), "{name}:\n{said}");
            }
            let under = said
                .split_once(DESCRIPTOR)
                .and_then(|(_, rest)| rest.lines().nth(1))
                .unwrap_or_default();
            assert!(
                under.contains(line),
                "{name}, under {block:?}, says {under:?}:\n{said}"
            );
        }
    }
}

/// The emitter set in an ignored file says nothing about which engine wrote
/// the committed projections, so neither gate compares it, and each says so.
#[test]
fn neither_gate_compares_the_emitter_set_of_a_descriptor_that_is_not_committed() {
    const SAID: &str = "emitter set: not compared";
    for verb in ["generate", "export"] {
        let stated = generated(STATEMENT);
        foreign_emitter_set(&stated);
        let said = exits(&stated, &[verb, "--check"], 0);
        assert!(said.contains(SAID), "{verb} is silent:\n{said}");
        assert!(!said.contains("producer identity"), "{verb}:\n{said}");
        std::fs::remove_file(stated.join(DESCRIPTOR)).expect("the file goes");
        let said = exits(&stated, &[verb, "--check"], 0);
        assert!(said.contains(SAID), "{verb} is silent:\n{said}");

        // A stale export still fails, and the remedy is the ordinary one.
        let export = read(&stated, "exports/filtered.json");
        put(&stated, "exports/filtered.json", &format!("{export}\n"));
        let said = exits(&stated, &[verb, "--check"], 1);
        assert!(said.contains("exports/filtered.json"), "{verb}:\n{said}");

        let default = generated("");
        let said = exits(&default, &[verb, "--check"], 0);
        assert!(!said.contains(SAID), "{verb} compares by default:\n{said}");
        let foreign = foreign_emitter_set(&default);
        let said = exits(&default, &[verb, "--check"], 1);
        assert!(
            said.contains(&format!("records emitter set {foreign}")),
            "{verb}:\n{said}"
        );
    }

    // A run that writes compares nothing, so it has nothing to say.
    let stated = generated(STATEMENT);
    for verb in ["generate", "export"] {
        let said = exits(&stated, &[verb], 0);
        assert!(!said.contains(SAID), "{verb} writes and says:\n{said}");
    }
}

/// `conformance` asks the same comparison, so a clone meets the rule there too.
#[test]
fn conformance_reads_projections_as_current_without_the_descriptor() {
    const GAP: &str = "not what this corpus and this lock produce: .headwater/corpus.json";
    for (block, gap) in [(STATEMENT, false), ("", true)] {
        let root = generated(block);
        // The fixture package names no rule, so it takes the set of another
        // fixture, which reads `projections.current`.
        let package = ".headwater/packages/acme-answered-export";
        std::fs::copy(
            Path::new(env!("CARGO_MANIFEST_DIR")).join(
                "fixtures/printed/trees/base/.headwater/packages/acme-printed/conformance.yml",
            ),
            root.join(package).join("conformance.yml"),
        )
        .expect("the rule set copies");
        edit(
            &root,
            &format!("{package}/package.yml"),
            "  taxonomy: taxonomy.yml\n",
            "  taxonomy: taxonomy.yml\n  conformance: conformance.yml\n",
        );
        exits(&root, &["taxonomy", "resolve"], 0);
        exits(&root, &["generate"], 0);
        std::fs::remove_file(root.join(DESCRIPTOR)).expect("the file goes");
        let (_, said) = run(&root, &["conformance"]);
        assert!(
            said.contains("projections.current"),
            "the rule did not run:\n{said}"
        );
        // The report wraps a gap over several lines.
        let one_line = said.split_whitespace().collect::<Vec<_>>().join(" ");
        assert_eq!(one_line.contains(GAP), gap, "under {block:?}:\n{said}");
    }
}

/// A site that serves the repository needs a copy, and `--into` writes each
/// projection that the tree does not commit (HW-DR-0154).
#[test]
fn export_into_writes_the_descriptor_only_where_it_is_not_committed() {
    for (block, written) in [(STATEMENT, true), ("", false)] {
        let root = generated(block);
        let bytes = read(&root, DESCRIPTOR);
        std::fs::remove_file(root.join(DESCRIPTOR)).expect("the file goes");
        let into = root.join("site-src");
        exits(&root, &["export", "--into", &into.to_string_lossy()], 0);
        assert_eq!(into.join(DESCRIPTOR).exists(), written, "under {block:?}");
        if written {
            assert_eq!(read(&into, DESCRIPTOR), bytes);
        }
        assert!(!root.join(DESCRIPTOR).exists(), "the tree holds the file");
    }
}

/// One descriptor names every corpus root, so one statement covers them.
#[test]
fn the_statement_covers_a_repository_of_two_corpus_roots() {
    let root = resolved(STATEMENT);
    std::fs::create_dir_all(root.join("notes")).expect("the second root is made");
    edit(
        &root,
        DECLARATION,
        "  root: docs\n",
        "  roots: [docs, notes]\n",
    );
    exits(&root, &["generate"], 0);
    std::fs::remove_file(root.join(DESCRIPTOR)).expect("the file goes");
    exits(&root, &["generate", "--check"], 0);
    exits(&root, &["export", "--check"], 0);
}

/// A misspelled statement that read as no statement would leave the reader to
/// find out in CI, so each one is refused and the message names the key.
#[test]
fn a_descriptor_block_this_engine_cannot_read_is_refused_and_named() {
    for (block, named) in [
        ("descriptor: false", "`descriptor`"),
        ("descriptor:", "`descriptor`"),
        ("descriptor: [committed]", "`descriptor`"),
        ("descriptor: {}", "`descriptor`"),
        ("descriptor: {commited: false}", "`descriptor.commited`"),
        (
            "descriptor: {committed: false, path: x.json}",
            "`descriptor.path`",
        ),
        ("descriptor: {committed: no}", "`descriptor.committed`"),
        ("descriptor: {committed: False}", "`descriptor.committed`"),
        (
            "descriptor: {committed: \"false\"}",
            "`descriptor.committed`",
        ),
        ("descriptor: {committed: }", "`descriptor.committed`"),
        ("descriptor: {committed: [false]}", "`descriptor.committed`"),
    ] {
        let root = resolved(&format!("\n{block}\n"));
        for verb in ["check", "generate"] {
            let said = exits(&root, &[verb], 1);
            assert!(
                said.contains(DECLARATION) && said.contains(named),
                "`{verb}` over `{block}` does not name {named}:\n{said}"
            );
        }
        assert!(!root.join(DESCRIPTOR).exists(), "`{block}` was generated");
    }
}
