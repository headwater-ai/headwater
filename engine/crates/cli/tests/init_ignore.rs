// SPDX-License-Identifier: Apache-2.0
//! The lines `headwater init` writes in `.headwater/.gitignore` (#2733).
//!
//! # What this file holds
//!
//! The engine writes files that a repository does not commit: the capture-cost
//! log, and the corpus descriptor where the declaration states
//! `descriptor: {committed: false}`. The decisive case runs the verbs an
//! adopter runs in a new repository and holds the whole answer of `git status`,
//! so a file that the engine starts to write there fails it too. The other
//! cases hold when a line is not owed: git tracks the path, or a `.gitignore`
//! of the repository already decides it.
//!
//! Every git call is isolated from the configuration of the machine, because a
//! global excludes file would hide the difference that these cases measure.

use crate::common::{fence, outside_base, repository, scratch_base};
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const IGNORE: &str = ".headwater/.gitignore";
const LOG: &str = ".headwater/capture-cost.jsonl";
const DESCRIPTOR: &str = ".headwater/corpus.json";
const LOG_LINE: &str = "/capture-cost.jsonl";
const DESCRIPTOR_LINE: &str = "/corpus.json";
const NOT_COMMITTED: &str = "\ndescriptor:\n  committed: false\n";

/// A scratch directory that holds one git repository, or none, and one corpus
/// root in it. It is removed when it is dropped.
struct Tree {
    /// What the drop removes, which is the top of the repository.
    top: PathBuf,
    /// The root the verbs take.
    root: PathBuf,
}

impl Drop for Tree {
    fn drop(&mut self) {
        for _ in 0..50 {
            let _ = std::fs::remove_dir_all(&self.top);
            if !self.top.exists() {
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
    }
}

impl Tree {
    fn at(base: &Path, label: &str, below: &str) -> Tree {
        let top = base.join(format!(
            "headwater-cli-init-ignore-{}-{label}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&top);
        let tree = Tree {
            root: top.join(below),
            top,
        };
        std::fs::create_dir_all(tree.root.join("docs")).expect("the corpus directory is made");
        tree.write("docs/one.md", "# a document\n");
        copy_dir(
            &repository().join(".headwater/packages/headwater-standard"),
            &tree.root.join(".headwater/packages/headwater-standard"),
        );
        tree
    }

    /// A new git repository with nothing committed, and the package copied in.
    fn repository(label: &str) -> Tree {
        Tree::repository_below(label, "")
    }

    /// The same, with the corpus root in the folder `below` of the repository.
    fn repository_below(label: &str, below: &str) -> Tree {
        let tree = Tree::at(&scratch_base(), label, below);
        let top = tree.top.to_string_lossy().into_owned();
        tree.git(&["init", "-q", "-b", "main", &top]);
        for (key, value) in [
            ("user.email", "adopter@example.com"),
            ("user.name", "An adopter"),
            ("maintenance.auto", "false"),
            ("gc.auto", "0"),
        ] {
            tree.git(&["config", key, value]);
        }
        tree
    }

    fn read(&self, relative: &str) -> String {
        std::fs::read_to_string(self.root.join(relative))
            .unwrap_or_else(|error| panic!("{relative} reads: {error}"))
    }

    fn write(&self, relative: &str, body: &str) {
        std::fs::write(self.root.join(relative), body).expect("the file writes");
    }

    fn append(&self, relative: &str, body: &str) {
        let text = self.read(relative);
        self.write(relative, &format!("{text}{body}"));
    }

    fn isolated(&self, program: &Path, args: &[&str]) -> Output {
        let mut command = Command::new(program);
        command
            .args(args)
            .current_dir(&self.root)
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env_remove("GIT_DIR")
            .env_remove("GIT_INDEX_FILE")
            .env_remove("GIT_WORK_TREE");
        fence(&mut command, &self.top);
        command.output().expect("the program runs")
    }

    fn git(&self, args: &[&str]) -> String {
        let output = self.isolated(Path::new("git"), args);
        assert!(
            output.status.success(),
            "`git {}` succeeds:\n{}",
            args.join(" "),
            String::from_utf8_lossy(&output.stderr)
        );
        String::from_utf8_lossy(&output.stdout).into_owned()
    }

    /// Run the binary and give its exit status, standard output and standard
    /// error.
    fn run(&self, args: &[&str]) -> (Option<i32>, String, String) {
        let root = self.root.to_string_lossy().into_owned();
        let args: Vec<&str> = args.iter().copied().chain(["--root", &root]).collect();
        let output = self.isolated(Path::new(env!("CARGO_BIN_EXE_headwater")), &args);
        (
            output.status.code(),
            String::from_utf8_lossy(&output.stdout).into_owned(),
            String::from_utf8_lossy(&output.stderr).into_owned(),
        )
    }

    fn ok(&self, args: &[&str]) -> String {
        let (code, stdout, stderr) = self.run(args);
        assert_eq!(
            code,
            Some(0),
            "`headwater {}` exits 0:\n{stdout}{stderr}",
            args.join(" ")
        );
        stdout
    }

    /// `init`, the one answer that `resolve` refuses without, and `resolve`.
    fn adopt(&self) {
        self.ok(&["init"]);
        let overlay = self.read(".headwater/overlay.yml");
        assert!(overlay.ends_with("add: {}\n"), "{overlay}");
        self.write(
            ".headwater/overlay.yml",
            &overlay.replace(
                "add: {}\n",
                "add:\n  identifier_schemes.decision_id.namespace: ACME\n",
            ),
        );
        self.ok(&["taxonomy", "resolve"]);
    }

    /// The verbs that a day of authoring runs.
    fn author(&self) {
        self.ok(&["new", "decision", "--title", "One"]);
        self.ok(&["generate"]);
        self.ok(&["check"]);
    }

    /// Every path `git status` lists, without the vendored package.
    fn status(&self) -> Vec<String> {
        self.git(&["status", "--short", "-uall", "."])
            .lines()
            .filter(|line| !line.contains(".headwater/packages/"))
            .map(str::to_string)
            .collect()
    }

    /// The lines of the ignore file that are not a comment and not blank.
    fn lines(&self) -> Vec<String> {
        self.read(IGNORE)
            .lines()
            .filter(|line| !line.is_empty() && !line.starts_with('#'))
            .map(str::to_string)
            .collect()
    }

    fn has_ignore_file(&self) -> bool {
        self.root.join(IGNORE).symlink_metadata().is_ok()
    }

    fn commit_all(&self) {
        self.git(&["add", "-A"]);
        self.git(&["commit", "-q", "-m", "a commit"]);
    }
}

fn copy_dir(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).expect("the directory is made");
    for entry in std::fs::read_dir(from).expect("the directory reads") {
        let entry = entry.expect("the entry reads");
        let target = to.join(entry.file_name());
        if entry.path().is_dir() {
            copy_dir(&entry.path(), &target);
        } else {
            std::fs::copy(entry.path(), target).expect("the file copies");
        }
    }
}

/// What a new repository commits after `init`, `resolve`, `new`, `generate`
/// and `check`. A path the engine starts to write is a row here or a line of
/// the ignore file, and somebody chooses which.
const COMMITTED: [&str; 10] = [
    "?? .headwater/.gitignore",
    "?? .headwater/cache/.gitignore",
    "?? .headwater/corpus.json",
    "?? .headwater/ids/decision_id/ACME-DR-0001",
    "?? .headwater/overlay.yml",
    "?? .headwater/taxonomy.lock",
    "?? .headwater/taxonomy.yml",
    "?? docs/decisions/0001-one.md",
    "?? docs/decisions/README.md",
    "?? docs/one.md",
];

/// The decisive case, first arm.
#[test]
fn git_status_in_a_new_repository_lists_only_what_the_repository_commits() {
    let tree = Tree::repository("new");
    tree.adopt();
    tree.author();
    assert!(tree.root.join(LOG).exists(), "`new` wrote the log");
    assert_eq!(tree.status(), COMMITTED);
}

/// The decisive case, second arm: the declaration states that the descriptor
/// is not committed, after `init`, and `init --git` is run for it.
#[test]
fn git_status_does_not_list_a_descriptor_that_is_stated_not_committed() {
    let tree = Tree::repository("not-committed");
    tree.adopt();
    tree.append(".headwater/taxonomy.yml", NOT_COMMITTED);
    let said = tree.ok(&["init", "--git"]);
    assert!(
        said.contains(&format!("wrote {IGNORE}\n  {DESCRIPTOR_LINE}\n")),
        "the step prints the line it wrote and no other:\n{said}"
    );
    tree.author();
    assert!(
        tree.root.join(DESCRIPTOR).exists(),
        "`generate` wrote the descriptor"
    );
    let mut expected: Vec<&str> = COMMITTED
        .into_iter()
        .filter(|line| !line.ends_with("corpus.json"))
        .collect();
    expected.insert(0, "?? .gitattributes");
    assert_eq!(tree.status(), expected);
}

/// The patterns are relative to `.headwater/`, so a corpus root in a folder of
/// the repository gives the same answer. A folder named with a glob character
/// is the hard form of it.
#[test]
fn a_corpus_root_below_the_top_of_the_repository_gives_the_same_lists() {
    let tree = Tree::repository_below("below", "apps/a [b]");
    tree.adopt();
    tree.author();
    let listed: Vec<String> = tree
        .status()
        .iter()
        .map(|line| line.replace('"', "").replace("apps/a [b]/", ""))
        .collect();
    assert_eq!(listed, COMMITTED);

    // And git's answer about a tracked path is about the same root.
    tree.git(&["add", "-A", "-f", "."]);
    tree.git(&["commit", "-q", "-m", "all of it"]);
    tree.git(&["rm", "-q", "--cached", IGNORE]);
    std::fs::remove_file(tree.root.join(IGNORE)).expect("the ignore file goes");
    tree.append(".headwater/taxonomy.yml", NOT_COMMITTED);
    tree.ok(&["init", "--git"]);
    assert!(!tree.has_ignore_file(), "both paths are tracked");
}

/// The `.gitignore` of a folder between the top of the repository and the
/// corpus root is the repository's own, so its pattern stops the line.
#[test]
fn a_gitignore_between_the_top_and_the_corpus_root_decides() {
    let tree = Tree::repository_below("between", "apps/a");
    std::fs::write(tree.top.join("apps/.gitignore"), "*.jsonl\n").expect("it writes");
    let said = tree.ok(&["init"]);
    assert!(
        said.contains(&format!("apps/.gitignore already decides {LOG}")),
        "the step names the file that decides:\n{said}"
    );
    assert!(!tree.has_ignore_file(), "no line is owed:\n{said}");
}

/// A repository that commits both files today sees no change, whichever of
/// the two the declaration speaks of.
#[test]
fn a_path_that_git_tracks_gets_no_line() {
    let tree = Tree::repository("tracked");
    tree.adopt();
    std::fs::remove_file(tree.root.join(IGNORE)).expect("the ignore file goes");
    tree.author();
    tree.append(".headwater/taxonomy.yml", NOT_COMMITTED);
    tree.commit_all();
    assert!(tree.git(&["ls-files"]).contains(LOG), "the log is tracked");

    let said = tree.ok(&["init", "--git"]);
    assert!(!tree.has_ignore_file(), "no line is owed");
    for path in [LOG, DESCRIPTOR] {
        assert!(
            said.contains(&format!("git tracks {path}")),
            "the step names the path it left alone:\n{said}"
        );
    }
    assert_eq!(tree.status(), ["?? .gitattributes"]);
    // The next reading is still a change that git reports.
    tree.ok(&["new", "decision", "--title", "Two"]);
    assert!(
        tree.status().contains(&format!(" M {LOG}")),
        "{:?}",
        tree.status()
    );

    // One of the two leaves the index, and it alone gets a line.
    tree.git(&["rm", "-q", "--cached", DESCRIPTOR]);
    tree.ok(&["init", "--git"]);
    assert_eq!(tree.lines(), [DESCRIPTOR_LINE]);
}

/// A repository states that it commits the log before the first `new`, by a
/// negated line. The step then adds nothing and `git add` takes the log.
#[test]
fn a_negated_line_states_that_the_repository_commits_the_log() {
    // The root file, written before `init`, by path and by pattern.
    for (label, line) in [
        ("negated-path", "!.headwater/capture-cost.jsonl\n"),
        ("negated-glob", "!*.jsonl\n"),
    ] {
        let tree = Tree::repository(label);
        tree.write(".gitignore", line);
        let said = tree.ok(&["init"]);
        assert!(!tree.has_ignore_file(), "{line}: {said}");
        assert!(!said.contains(IGNORE), "nothing was written:\n{said}");
    }

    // The file of the step, edited in place as its comment says.
    let tree = Tree::repository("negated");
    tree.adopt();
    let written = tree.read(IGNORE);
    let stated = written.replace(&format!("\n{LOG_LINE}\n"), &format!("\n!{LOG_LINE}\n"));
    assert_ne!(written, stated);
    tree.write(IGNORE, &stated);
    let said = tree.ok(&["init", "--git"]);
    assert!(
        said.contains(&format!("{IGNORE} already decides {LOG}")),
        "the step names the file that decides:\n{said}"
    );
    assert_eq!(tree.read(IGNORE), stated, "not one byte moved");
    tree.author();
    tree.git(&["add", "-A"]);
    assert!(tree.git(&["ls-files"]).contains(LOG), "`git add` takes it");
}

/// A person's lines survive byte for byte, with and without a final newline,
/// and a second run opens nothing for writing.
#[test]
fn the_step_appends_and_a_second_run_changes_no_byte() {
    for (label, mine) in [
        ("no-newline", "# mine\r\n/scratch  \n*.tmp"),
        ("newline", "/scratch\n"),
        ("empty", ""),
    ] {
        let tree = Tree::repository(label);
        tree.write(IGNORE, mine);
        tree.ok(&["init"]);
        let first = tree.read(IGNORE);
        assert!(first.starts_with(mine), "every byte is kept:\n{first}");
        // The last line stays a line, and one blank line follows it.
        let between = match mine {
            "" => "# Written",
            text if text.ends_with('\n') => "\n# Written",
            _ => "\n\n# Written",
        };
        assert!(first[mine.len()..].starts_with(between), "{first}");
        assert_eq!(tree.lines().last().map(String::as_str), Some(LOG_LINE));

        // A file that cannot be opened for writing holds the second run to
        // reading it.
        let path = tree.root.join(IGNORE);
        let mut mode = std::fs::metadata(&path).expect("it is there").permissions();
        mode.set_readonly(true);
        std::fs::set_permissions(&path, mode).expect("the mode sets");
        tree.ok(&["init", "--git"]);
        assert_eq!(tree.read(IGNORE), first);
    }
}

/// `init --git` that also binds runs the step one time.
#[test]
fn a_run_that_binds_and_takes_the_git_step_writes_one_line_one_time() {
    let tree = Tree::repository("once");
    let said = tree.ok(&["init", "--git"]);
    assert_eq!(tree.lines(), [LOG_LINE]);
    assert_eq!(said.matches(IGNORE).count(), 1, "{said}");
}

/// A pattern in one clone's `info/exclude` is not the repository's statement,
/// so the line is still owed. The second run then finds the line by hand where
/// that pattern hides the whole folder, which is where git stops reading.
#[test]
fn a_pattern_of_one_clone_does_not_stop_the_line() {
    for (label, pattern) in [
        ("clone-glob", "*.jsonl\n"),
        ("clone-folder", ".headwater/\n"),
    ] {
        let tree = Tree::repository(label);
        std::fs::create_dir_all(tree.top.join(".git/info")).expect("the directory is made");
        std::fs::write(tree.top.join(".git/info/exclude"), pattern).expect("it writes");
        tree.ok(&["init"]);
        assert_eq!(tree.lines(), [LOG_LINE], "under `{pattern}`");
        let first = tree.read(IGNORE);
        tree.ok(&["init", "--git"]);
        assert_eq!(tree.read(IGNORE), first, "under `{pattern}`");
    }

    // The excludes file that git's configuration names, with the name that a
    // repository's own file has.
    let tree = Tree::repository("clone-excludes");
    let elsewhere = tree.top.join(".git/.gitignore");
    std::fs::write(&elsewhere, "*.jsonl\n").expect("it writes");
    // Git for Windows refuses the `\\?\` form that `canonicalize` gives.
    let elsewhere = headwater_census::walk::canonical(&elsewhere).expect("it resolves");
    tree.git(&["config", "core.excludesFile", &elsewhere.to_string_lossy()]);
    tree.ok(&["init"]);
    assert_eq!(tree.lines(), [LOG_LINE]);
}

/// Outside every repository the file is written, because `git init` often
/// comes later, and the two files are read by hand.
#[test]
fn outside_a_repository_the_file_is_written_and_read_by_hand() {
    let Some(base) = outside_base() else {
        return;
    };
    let tree = Tree::at(&base, "outside", "");
    tree.ok(&["init"]);
    assert_eq!(tree.lines(), [LOG_LINE]);
    let first = tree.read(IGNORE);
    tree.ok(&["init", "--git"]);
    assert_eq!(tree.read(IGNORE), first);

    for (label, at, line, owed) in [
        ("hand-own", IGNORE, "!/capture-cost.jsonl\n", false),
        ("hand-name", ".gitignore", "capture-cost.jsonl\n", false),
        (
            "hand-path",
            ".gitignore",
            "!/.headwater/capture-cost.jsonl\n",
            false,
        ),
        ("hand-glob", ".gitignore", "!*.jsonl\n", false),
        (
            "hand-path-glob",
            ".gitignore",
            "!/.headwater/*.jsonl\n",
            false,
        ),
        ("hand-name-glob", ".gitignore", "!capture-*\n", false),
        ("hand-one", IGNORE, "!/capture-cos?.jsonl\n", false),
        ("hand-class", IGNORE, "!/capture-[c]ost.jsonl\n", false),
        ("hand-escape", IGNORE, "!/capture\\-cost.jsonl\n", false),
        // A negated glob that starts as another name does cannot be the log.
        ("hand-env", ".gitignore", ".env*\n!.env.*.example\n", true),
        ("hand-spaces", IGNORE, "/capture-cost.jsonl  \n", false),
        ("hand-comment", IGNORE, "#/capture-cost.jsonl\n", true),
        ("hand-other", ".gitignore", "/capture-cost.jsonl\n", true),
        ("hand-positive-glob", ".gitignore", "*.log\n", true),
        // git skips one byte-order mark at the start of the file.
        (
            "hand-mark-path",
            ".gitignore",
            "\u{feff}!.headwater/capture-cost.jsonl\n",
            false,
        ),
        ("hand-mark-glob", ".gitignore", "\u{feff}!*.jsonl\n", false),
        (
            "hand-mark-own",
            IGNORE,
            "\u{feff}!/capture-cost.jsonl\n",
            false,
        ),
        ("hand-mark-kept", IGNORE, "\u{feff}/other\n", true),
        (
            "hand-mark-twice",
            IGNORE,
            "\u{feff}\u{feff}!/capture-cost.jsonl\n",
            true,
        ),
    ] {
        let tree = Tree::at(&base, label, "");
        tree.write(at, line);
        let said = tree.ok(&["init"]);
        // The reader expands no pattern, so it does not say that one matched.
        let named = format!("{at} can already decide {LOG}");
        assert_eq!(said.contains(&named), !owed, "{said}");
        // The comment tells a line of the step from the person's own.
        let written = tree.has_ignore_file() && tree.read(IGNORE).contains("# Written by");
        assert_eq!(written, owed, "{label}: `{}` in {at}", line.trim_end());
        assert!(
            tree.read(at).starts_with(line),
            "{label}: the line is kept byte for byte"
        );
    }
}

/// A machine with no git: `init` binds outside every repository as before and
/// writes the line, and inside one it says that git did not answer.
#[test]
fn a_machine_with_no_git_gets_the_line_outside_a_repository_alone() {
    let Some(base) = outside_base() else {
        return;
    };
    let init = |tree: &Tree| {
        let mut command = Command::new(env!("CARGO_BIN_EXE_headwater"));
        command.args(["init", "--root"]).arg(&tree.root);
        command.env("PATH", tree.root.join("docs"));
        fence(&mut command, &tree.top);
        let output = command.output().expect("the program runs");
        let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
        (output.status.code(), stderr)
    };
    let tree = Tree::at(&base, "no-git", "");
    let (code, stderr) = init(&tree);
    assert_eq!(code, Some(0), "{stderr}");
    assert_eq!(tree.lines(), [LOG_LINE]);

    let tree = Tree::repository("no-git-inside");
    let (code, stderr) = init(&tree);
    assert_eq!(code, Some(1), "{stderr}");
    assert!(stderr.contains("git did not say"), "{stderr}");
    assert!(!tree.has_ignore_file());
}

/// Where a repository is there and git refuses to read it, no line is written,
/// the reason is on standard error and the exit is 1. The binding still lands,
/// and so does the rest of the git step.
#[test]
fn a_git_that_refuses_writes_no_line_and_exits_1() {
    let tree = Tree::repository("refused");
    std::fs::write(tree.top.join(".git/config"), "[core\n").expect("it writes");
    let (code, _, stderr) = tree.run(&["init"]);
    assert_eq!(code, Some(1), "{stderr}");
    assert!(
        stderr.contains(&format!("wrote no line in {IGNORE}")) && stderr.contains("config"),
        "the reason is git's:\n{stderr}"
    );
    assert!(!tree.has_ignore_file());
    assert!(tree.root.join(".headwater/overlay.yml").exists());
}

/// A file the step cannot read as text is refused with its bytes untouched,
/// the rest of `init --git` still runs, and the exit is 1.
#[test]
fn an_ignore_file_that_does_not_read_is_refused_and_the_git_step_still_runs() {
    let holds = |label: &str, make: &dyn Fn(&Path)| {
        let tree = Tree::repository(label);
        tree.adopt();
        let path = tree.root.join(IGNORE);
        std::fs::remove_file(&path).expect("the ignore file goes");
        make(&path);
        let (code, _, stderr) = tree.run(&["init", "--git"]);
        assert_eq!(code, Some(1), "{label}: {stderr}");
        assert!(stderr.contains(IGNORE), "{label}: {stderr}");
        assert!(
            tree.read(".gitattributes").contains("taxonomy.lock -merge"),
            "{label}: the git step ran"
        );
        tree
    };
    let tree = holds("directory", &|path| {
        std::fs::create_dir(path).expect("it is made");
    });
    assert!(tree.root.join(IGNORE).is_dir());
    let tree = holds("not-utf8", &|path| {
        std::fs::write(path, b"\xff\xfe").expect("it writes");
    });
    assert_eq!(
        std::fs::read(tree.root.join(IGNORE)).expect("it reads"),
        b"\xff\xfe"
    );
    // git does not follow a link at this path, so a line behind one does
    // nothing, and a write through a dangling one makes a file elsewhere.
    #[cfg(unix)]
    {
        let tree = holds("link", &|path| {
            std::os::unix::fs::symlink("elsewhere", path).expect("the link is made");
        });
        assert!(!tree.root.join(".headwater/elsewhere").exists());
    }
}

/// A run that binds and takes the git step carries the refusal of the ignore
/// step to its exit status, after both of the others did their work.
#[test]
fn a_refusal_while_the_run_binds_is_the_exit_status_of_the_git_step_too() {
    let tree = Tree::repository("bind-refused");
    std::fs::create_dir(tree.root.join(IGNORE)).expect("the directory is made");
    let (code, _, stderr) = tree.run(&["init", "--git"]);
    assert_eq!(code, Some(1), "{stderr}");
    assert!(stderr.contains(IGNORE), "{stderr}");
    assert!(tree.root.join(".headwater/taxonomy.yml").exists());
    assert!(tree.read(".gitattributes").contains("taxonomy.lock -merge"));
}

/// A `descriptor` block that is refused writes nothing, because the step
/// cannot say which lines are owed. A wrong shape elsewhere in the declaration
/// is no business of this step.
#[test]
fn the_step_reads_the_descriptor_block_and_nothing_else_of_the_declaration() {
    let tree = Tree::repository("bad-descriptor");
    tree.adopt();
    std::fs::remove_file(tree.root.join(IGNORE)).expect("the ignore file goes");
    let declaration = tree.read(".headwater/taxonomy.yml");
    tree.append(
        ".headwater/taxonomy.yml",
        "\ndescriptor:\n  comitted: false\n",
    );
    let (code, _, stderr) = tree.run(&["init", "--git"]);
    assert_eq!(code, Some(1), "{stderr}");
    assert!(stderr.contains("descriptor.comitted"), "{stderr}");
    assert!(!tree.has_ignore_file());

    let wrong = declaration.replacen("\ncorpus:\n", "\ncorpus:\n  exclude: {a: b}\n", 1);
    assert_ne!(wrong, declaration);
    tree.write(".headwater/taxonomy.yml", &wrong);
    tree.ok(&["init", "--git"]);
    assert_eq!(tree.lines(), [LOG_LINE]);
}

/// On a bound repository `--harness` alone does not run the step, and a
/// refused selection leaves the tree as it was.
#[test]
fn the_harness_step_does_not_write_the_ignore_file() {
    let tree = Tree::repository("harness");
    tree.adopt();
    std::fs::remove_file(tree.root.join(IGNORE)).expect("the ignore file goes");
    tree.ok(&["init", "--harness", "--for", "codex"]);
    assert!(!tree.has_ignore_file(), "`--harness` alone");
    let (code, _, stderr) = tree.run(&["init", "--git", "--harness", "--for", "claude-code"]);
    assert_eq!(code, Some(1), "{stderr}");
    assert!(!tree.has_ignore_file(), "a refused selection");
    assert!(!tree.root.join(".gitattributes").exists());
    tree.ok(&["init", "--git", "--harness"]);
    assert_eq!(tree.lines(), [LOG_LINE], "with the git step");
}
