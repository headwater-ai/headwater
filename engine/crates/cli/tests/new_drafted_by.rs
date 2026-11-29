// SPDX-License-Identifier: Apache-2.0
//! `headwater new` records who drafted the document (#2153, HW-OBL-0274).
//!
//! The verb writes `drafted_by` under `provenance` from `--drafted-by` when
//! the caller passes it, and otherwise from `git config user.name` when the
//! root is inside a git work tree. Outside a work tree, or with no name set,
//! it writes nothing and still succeeds.
//!
//! Every git call here runs with the caller's own configuration shut out: a
//! `HOME` and a global config file that the case controls, no system config,
//! and no `GIT_DIR` or `GIT_WORK_TREE` inherited from a hook that started
//! cargo. Without that, the identity of the person who runs the suite would
//! answer for the temporary repository.

use std::path::{Path, PathBuf};
use std::process::Command;

fn repository() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../..")
        .canonicalize()
        .expect("the repository root resolves")
}

struct Root {
    at: PathBuf,
    home: PathBuf,
}

#[derive(Debug)]
struct Ran {
    code: Option<i32>,
    out: String,
    err: String,
}

/// How the case sets up git around the root.
enum Git<'a> {
    /// No repository at the root. The global config still names a person,
    /// which is what a probe without a work-tree test would read.
    None,
    /// `git init` at the root, with `user.name` set in the repository when
    /// one is given.
    Init(Option<&'a str>),
}

impl Root {
    /// The label keeps two cases apart: cargo runs them as threads of one
    /// process, so the pid alone names one directory for both.
    fn new(label: &str, git: Git<'_>) -> Root {
        let base = std::env::temp_dir().join(format!(
            "headwater-cli-new-drafted-by-{}-{label}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&base);
        let at = base.join("root");
        let home = base.join("home");
        std::fs::create_dir_all(&at).expect("the root is made");
        std::fs::create_dir_all(&home).expect("the home is made");
        std::fs::write(
            home.join("gitconfig"),
            "[user]\n\tname = Global Person\n\temail = global@example.org\n",
        )
        .expect("the global config is written");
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
        let root = Root { at, home };
        if let Git::Init(name) = git {
            root.git(&["init", "--quiet"]);
            // The global config names a person; a repository with no name of
            // its own must not inherit it, so it is pointed at an empty file.
            if name.is_none() {
                std::fs::write(root.home.join("gitconfig"), "").expect("the config is emptied");
            }
            if let Some(name) = name {
                root.git(&["config", "user.name", name]);
            }
        }
        let resolved = root.run(&["taxonomy", "resolve"]);
        assert_eq!(resolved.code, Some(0), "the fixture resolves\n{resolved:?}");
        root
    }

    fn isolate(&self, command: &mut Command) {
        command
            .env("HOME", &self.home)
            .env("XDG_CONFIG_HOME", &self.home)
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_CONFIG_GLOBAL", self.home.join("gitconfig"))
            .env_remove("GIT_DIR")
            .env_remove("GIT_WORK_TREE")
            .env(
                "GIT_CEILING_DIRECTORIES",
                self.at.parent().expect("a parent"),
            );
    }

    fn git(&self, arguments: &[&str]) {
        let mut command = Command::new("git");
        command.arg("-C").arg(&self.at).args(arguments);
        self.isolate(&mut command);
        let status = command.status().expect("git runs");
        assert!(status.success(), "git {arguments:?} succeeds");
    }

    fn run(&self, arguments: &[&str]) -> Ran {
        let mut command = Command::new(env!("CARGO_BIN_EXE_headwater"));
        command.args(arguments).arg("--root").arg(&self.at);
        self.isolate(&mut command);
        let output = command.output().expect("the binary runs");
        Ran {
            code: output.status.code(),
            out: String::from_utf8_lossy(&output.stdout).into_owned(),
            err: String::from_utf8_lossy(&output.stderr).into_owned(),
        }
    }

    /// The MCP server under `--write`, fed `input` on standard input.
    fn serve(&self, input: &str) -> Ran {
        use std::io::Write;
        let mut command = Command::new(env!("CARGO_BIN_EXE_headwater"));
        command
            .args(["mcp", "--write", "--now", "2026-11-29", "--root"])
            .arg(&self.at)
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped());
        self.isolate(&mut command);
        let mut child = command.spawn().expect("the server runs");
        child
            .stdin
            .take()
            .expect("the standard input is piped")
            .write_all(input.as_bytes())
            .expect("the input writes");
        let output = child.wait_with_output().expect("the server finishes");
        Ran {
            code: output.status.code(),
            out: String::from_utf8_lossy(&output.stdout).into_owned(),
            err: String::from_utf8_lossy(&output.stderr).into_owned(),
        }
    }

    /// Every document under `docs/` other than the taxonomy bundles.
    fn documents(&self) -> Vec<PathBuf> {
        let mut found = Vec::new();
        walk(&self.at.join("docs"), &mut found);
        found
            .into_iter()
            .filter(|path| !path.starts_with(self.at.join("docs/taxonomies")))
            .collect()
    }

    /// The one document the case scaffolded, read whole.
    fn only_document(&self) -> String {
        let documents = self.documents();
        assert_eq!(documents.len(), 1, "one document is written: {documents:?}");
        std::fs::read_to_string(&documents[0]).expect("the document reads")
    }
}

impl Drop for Root {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(self.at.parent().expect("a parent"));
    }
}

fn walk(directory: &Path, found: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(directory) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        match path.is_dir() {
            true => walk(&path, found),
            false => found.push(path),
        }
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

/// The decisive case: an agent that runs in a person's checkout and passes
/// its own identifier is recorded as the agent, not as the person.
#[test]
fn the_override_is_written_in_place_of_the_git_identity() {
    let root = Root::new("override", Git::Init(Some("A Person")));
    let made = root.run(&[
        "new",
        "decision",
        "--title",
        "Pick a name",
        "--drafted-by",
        "claude-opus-5-5",
    ]);
    assert_eq!(made.code, Some(0), "{made:?}");
    let document = root.only_document();
    assert!(
        document.contains("provenance:\n  warrant: asserted\n  drafted_by: claude-opus-5-5\n"),
        "the override is the recorded identity\n{document}"
    );
    assert!(
        !document.contains("A Person"),
        "the git identity is not written\n{document}"
    );
    assert!(
        made.out.contains("drafted_by — --drafted-by"),
        "the report names the origin\n{made:?}"
    );
}

#[test]
fn the_git_identity_is_written_when_no_override_is_given() {
    let root = Root::new("git", Git::Init(Some("A Person")));
    let made = root.run(&["new", "decision", "--title", "Pick a name"]);
    assert_eq!(made.code, Some(0), "{made:?}");
    let document = root.only_document();
    assert!(
        document.contains("provenance:\n  warrant: asserted\n  drafted_by: A Person\n"),
        "the git identity is recorded\n{document}"
    );
    assert!(
        made.out.contains("drafted_by — git config user.name"),
        "the report names the origin\n{made:?}"
    );
}

/// A name that YAML would read as something else is quoted, through the one
/// scalar writer the scaffolder already uses.
#[test]
fn a_name_yaml_would_misread_is_quoted() {
    let root = Root::new("quoted", Git::Init(Some("A Person")));
    let made = root.run(&[
        "new",
        "decision",
        "--title",
        "Pick a name",
        "--drafted-by",
        "@agent: one",
    ]);
    assert_eq!(made.code, Some(0), "{made:?}");
    let document = root.only_document();
    assert!(
        document.contains("  drafted_by: \"@agent: one\"\n"),
        "the value is quoted\n{document}"
    );
    // The finding blocks of the check report each open with the path of the
    // document at two spaces; no block on this document names a provenance
    // rule.
    let checked = root.run(&["check"]);
    let mut on_this = false;
    let mut header = false;
    for line in checked.out.lines() {
        if line.starts_with("  docs/") {
            on_this = line.contains("pick-a-name.md:");
            header |= on_this;
        } else if on_this && line.contains("provenance.") {
            panic!("the quoted value is a valid provenance member\n{line}\n{checked:?}");
        }
    }
    assert!(header, "the report reaches the document\n{checked:?}");
}

/// Outside a repository the global config still names a person, and the
/// verb must not read it.
#[test]
fn outside_a_repository_nothing_is_written_and_the_verb_succeeds() {
    let root = Root::new("outside", Git::None);
    let made = root.run(&["new", "decision", "--title", "Pick a name"]);
    assert_eq!(made.code, Some(0), "{made:?}");
    let document = root.only_document();
    assert!(
        document.contains("provenance:\n  warrant: asserted\n"),
        "{document}"
    );
    assert!(
        !document.contains("drafted_by"),
        "no identity is written outside a work tree\n{document}"
    );
    assert!(!made.out.contains("drafted_by"), "{made:?}");
}

#[test]
fn a_repository_with_no_name_writes_nothing_and_the_verb_succeeds() {
    let root = Root::new("no-name", Git::Init(None));
    let made = root.run(&["new", "decision", "--title", "Pick a name"]);
    assert_eq!(made.code, Some(0), "{made:?}");
    let document = root.only_document();
    assert!(
        !document.contains("drafted_by"),
        "no identity is written when git has none\n{document}"
    );
}

/// `user.name` set to blanks is no name, and writes no empty member.
#[test]
fn a_blank_git_name_writes_nothing() {
    let root = Root::new("blank-name", Git::Init(Some("  ")));
    let made = root.run(&["new", "decision", "--title", "Pick a name"]);
    assert_eq!(made.code, Some(0), "{made:?}");
    let document = root.only_document();
    assert!(
        !document.contains("drafted_by"),
        "a blank name is not written\n{document}"
    );
}

/// A git name with a control character in it would break the block, and the
/// caller did not type it here, so the verb writes nothing rather than
/// refusing a run the caller never asked to name anybody in.
#[test]
fn a_git_name_with_a_control_character_writes_nothing() {
    let root = Root::new("control-name", Git::Init(Some("A\tPerson")));
    let made = root.run(&["new", "decision", "--title", "Pick a name"]);
    assert_eq!(made.code, Some(0), "{made:?}");
    let document = root.only_document();
    assert!(
        !document.contains("drafted_by"),
        "a name with a control character is not written\n{document}"
    );
}

#[test]
fn an_empty_or_multiline_override_is_refused_and_the_tree_is_unchanged() {
    let root = Root::new("refused", Git::Init(Some("A Person")));
    for value in ["", "   ", "a\nb", "a\tb"] {
        let made = root.run(&[
            "new",
            "decision",
            "--title",
            "Pick a name",
            "--drafted-by",
            value,
        ]);
        assert_ne!(made.code, Some(0), "{value:?} is refused\n{made:?}");
        assert!(
            made.err.contains("--drafted-by"),
            "the refusal names the option\n{made:?}"
        );
        assert!(
            root.documents().is_empty(),
            "{value:?} writes nothing\n{:?}",
            root.documents()
        );
    }
}

/// The protocol caller is always a client agent, so the `new` tool records
/// no person from the root's git identity (HW-DR-0118).
#[test]
fn the_mcp_new_tool_writes_no_drafted_by_in_a_named_repository() {
    let root = Root::new("mcp", Git::Init(Some("A Person")));
    let served = root.serve(concat!(
        "{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"initialize\",\"params\":{}}\n",
        "{\"jsonrpc\":\"2.0\",\"id\":2,\"method\":\"tools/call\",\"params\":",
        "{\"name\":\"new\",\"arguments\":{\"kind\":\"decision\",\"title\":\"Pick a name\"}}}\n",
    ));
    let document = root.only_document();
    assert!(
        document.contains("provenance:\n  warrant: asserted\n"),
        "the tool wrote the document\n{document}\n{served:?}"
    );
    assert!(
        !document.contains("drafted_by"),
        "the protocol surface names nobody\n{document}"
    );
}

#[test]
fn help_names_the_option_and_the_git_default() {
    let root = Root::new("help", Git::None);
    let help = root.run(&["new", "--help"]);
    assert_eq!(help.code, Some(0), "{help:?}");
    assert!(help.out.contains("--drafted-by"), "{}", help.out);
    assert!(help.out.contains("user.name"), "{}", help.out);
}
