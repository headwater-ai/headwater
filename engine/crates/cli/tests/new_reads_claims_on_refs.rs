// SPDX-License-Identifier: Apache-2.0
//! What `headwater new` reads to bound a `reconcile-first` allocator in a git
//! repository: the tree, its claim store, and the claim stores of every local
//! branch and every remote-tracking ref, with no network.
//!
//! [#2433](https://github.com/headwater-ai/headwater/issues/2433) measured
//! three renames in one run: a branch committed the claim on a value, and a
//! sibling branch cut from the same `main` minted the same value, because its
//! tree did not carry the claim. The earlier claim was a commit on a ref of
//! the same repository each time. The cases drive the built binary over a
//! scratch repository with git isolated from the host, as `new_drafted_by.rs`
//! does.

use std::path::{Path, PathBuf};
use std::process::Command;

fn repository() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../..")
        .canonicalize()
        .expect("the repository root resolves")
}

const CLAIM: &str = ".headwater/ids/decision_id/HW-DR-0001";

#[derive(Debug)]
struct Ran {
    code: Option<i32>,
    out: String,
    /// Read only through `Debug`, in the message of a failed assertion.
    #[allow(dead_code, reason = "read through Debug in assertion messages")]
    err: String,
}

/// A scratch repository at `top`, whose corpus root is `at`: the same
/// directory, or a subfolder of it.
struct Root {
    top: PathBuf,
    at: PathBuf,
    home: PathBuf,
}

impl Root {
    /// The label keeps two cases apart: cargo runs them as threads of one
    /// process, so the pid alone names one directory for both. `folder` puts
    /// the corpus root below the top of the repository. With `git` false,
    /// no repository is made.
    fn new(label: &str, folder: Option<&str>, git: bool) -> Root {
        let base = std::env::temp_dir().join(format!(
            "headwater-cli-new-reads-claims-on-refs-{}-{label}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&base);
        let top = base.join("repo");
        let at = match folder {
            Some(folder) => top.join(folder),
            None => top.clone(),
        };
        let home = base.join("home");
        std::fs::create_dir_all(&at).expect("the root is made");
        std::fs::create_dir_all(&home).expect("the home is made");
        std::fs::write(home.join("gitconfig"), "").expect("the global config is written");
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
        let root = Root { top, at, home };
        if git {
            root.git(&["init", "--quiet", "--initial-branch=main"]);
            root.git(&["config", "user.name", "A Person"]);
            root.git(&["config", "user.email", "person@example.org"]);
        }
        let resolved = root.run(&["taxonomy", "resolve"]);
        assert_eq!(resolved.code, Some(0), "the fixture resolves\n{resolved:?}");
        if git {
            root.commit("the fixture");
        }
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
                self.top.parent().expect("a parent"),
            );
    }

    fn git(&self, arguments: &[&str]) {
        let mut command = Command::new("git");
        command.arg("-C").arg(&self.top).args(arguments);
        self.isolate(&mut command);
        let output = command.output().expect("git runs");
        assert!(
            output.status.success(),
            "git {arguments:?} succeeds\n{}",
            String::from_utf8_lossy(&output.stderr)
        );
    }

    fn commit(&self, message: &str) {
        self.git(&["add", "-A"]);
        self.git(&["commit", "--quiet", "--no-verify", "-m", message]);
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

    /// A decision scaffolded on a branch `peer` and committed there, and the
    /// tree back on `main`, which does not carry its claim.
    fn claim_on_peer(&self) {
        self.git(&["switch", "--quiet", "-c", "peer"]);
        let made = self.run(&["new", "decision", "--title", "First"]);
        assert_eq!(made.code, Some(0), "the first decision scaffolds\n{made:?}");
        assert!(
            self.at.join(CLAIM).is_file(),
            "the first claim is on `peer`\n{made:?}"
        );
        self.commit("the first decision");
        self.git(&["switch", "--quiet", "main"]);
        assert!(
            !self.at.join(CLAIM).exists(),
            "the claim is not on the tree of `main`"
        );
    }

    /// The second mint, and the identifier its report names.
    fn mint_second(&self) -> Ran {
        let made = self.run(&["new", "decision", "--title", "Second"]);
        assert_eq!(
            made.code,
            Some(0),
            "the second decision scaffolds\n{made:?}"
        );
        made
    }
}

impl Drop for Root {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(self.top.parent().expect("a parent"));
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

/// The decisive case: a second mint on `main`, after the branch `peer`
/// committed `HW-DR-0001`, takes `HW-DR-0002`, and the report names the ref.
#[test]
fn a_claim_another_local_branch_committed_is_skipped() {
    let root = Root::new("local", None, true);
    root.claim_on_peer();
    let made = root.mint_second();
    assert!(
        made.out.contains("identifier HW-DR-0002 "),
        "the mint skips the value `peer` claimed\n{made:?}"
    );
    assert!(
        made.out.contains("local and remote-tracking refs")
            && made
                .out
                .contains("`refs/heads/peer` carried the highest claim"),
        "the report names the refs scan and the ref that raised the bound\n{made:?}"
    );
    assert!(
        root.at
            .join(".headwater/ids/decision_id/HW-DR-0002")
            .is_file(),
        "the second claim is on the tree\n{made:?}"
    );
}

/// The `refs/remotes` half, with no network and no second clone: the claim is
/// on a remote-tracking ref alone.
#[test]
fn a_claim_on_a_remote_tracking_ref_alone_is_skipped() {
    let root = Root::new("remote", None, true);
    root.claim_on_peer();
    root.git(&["update-ref", "refs/remotes/origin/peer", "refs/heads/peer"]);
    root.git(&["branch", "--quiet", "-D", "peer"]);
    let made = root.mint_second();
    assert!(
        made.out.contains("identifier HW-DR-0002 "),
        "the mint skips the value the remote-tracking ref claims\n{made:?}"
    );
    assert!(
        made.out
            .contains("`refs/remotes/origin/peer` carried the highest claim"),
        "the report names the remote-tracking ref\n{made:?}"
    );
}

/// Outside a git work tree the bound is today's, and the report says that it
/// covered this tree only.
#[test]
fn outside_a_work_tree_the_bound_covers_the_tree_only_and_says_so() {
    let root = Root::new("outside", None, false);
    let made = root.run(&["new", "decision", "--title", "First"]);
    assert_eq!(made.code, Some(0), "the decision scaffolds\n{made:?}");
    assert!(
        made.out.contains("identifier HW-DR-0001 "),
        "the mint is today's\n{made:?}"
    );
    assert!(
        made.out
            .contains("The bound covered this tree only, because this is no git work tree"),
        "the report says the scan did not run, and why\n{made:?}"
    );
}

/// A corpus root in a subfolder of its repository reads the store below its
/// own prefix on each ref, not a bare `.headwater/ids` at the top.
#[test]
fn a_corpus_root_in_a_subfolder_reads_the_store_below_its_prefix() {
    let root = Root::new("subfolder", Some("corpus"), true);
    root.claim_on_peer();
    let made = root.mint_second();
    assert!(
        made.out.contains("identifier HW-DR-0002 "),
        "the mint skips the value `peer` claimed below `corpus/`\n{made:?}"
    );
}

/// The read fetches nothing. In a partial clone that holds the commit of a
/// remote-tracking ref and not its tree, the store on that ref is missing:
/// the mint does not see its claim, and the tree is still absent after the
/// run. A read that let git fetch the tree from its promisor remote would
/// mint `HW-DR-0002` and leave the tree on disk, which is the network read
/// that HW-REQ-0001 rules out, here over a `file://` remote.
#[test]
fn a_tree_a_partial_clone_does_not_hold_is_not_fetched() {
    let source = Root::new("partial", None, true);
    source.claim_on_peer();
    source.git(&["config", "uploadpack.allowFilter", "true"]);
    let clone = source.top.parent().expect("a parent").join("clone");
    let url = format!("file://{}", source.top.display());
    source.git(&[
        "clone",
        "--quiet",
        "--no-local",
        "--filter=tree:0",
        &url,
        &clone.display().to_string(),
    ]);
    let root = Root {
        top: clone.clone(),
        at: clone,
        home: source.home.clone(),
    };
    root.git(&["config", "user.name", "A Person"]);
    root.git(&["config", "user.email", "person@example.org"]);
    let tree = "refs/remotes/origin/peer^{tree}";
    let held = |root: &Root| {
        let mut command = Command::new("git");
        command
            .arg("-C")
            .arg(&root.top)
            .args(["cat-file", "-e", tree])
            .env("GIT_NO_LAZY_FETCH", "1");
        root.isolate(&mut command);
        command.status().expect("git runs").success()
    };
    assert!(
        !held(&root),
        "the partial clone does not hold the tree of `origin/peer` before the run"
    );
    let made = root.mint_second();
    assert!(
        made.out.contains("identifier HW-DR-0001 "),
        "the store on a ref whose tree is not held is missing, and nothing is fetched\n{made:?}"
    );
    assert!(
        !held(&root),
        "the run fetched the tree of `origin/peer`\n{made:?}"
    );
}
