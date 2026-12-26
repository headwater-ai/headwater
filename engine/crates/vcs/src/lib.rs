// SPDX-License-Identifier: Apache-2.0
//! The one crate of this workspace that runs a version control command.
//!
//! [The check layer](../../../../docs/spec/check-layer.md#temporal-inputs-the-clock-and-the-prior-version)
//! and `headwater_check::change` both state the boundary this crate sits
//! outside of: the check-evaluation path "runs no version control command, and
//! opens no file that the [manifest] does not name". A change manifest still
//! has to come from somewhere, and until this crate existed the only producer
//! was `.githooks/change-manifest`, a shell script that belonged to this
//! repository alone. [HW-DR-0072](../../../../docs/decisions/0072-the-binary-is-the-only-interface-an-adopter-must-run-and-every-integration-point-outside-it-is-declared.md)
//! rules that an adopter reaches the whole governed loop through the binary,
//! and names the missing producer as the one place that promise failed.
//!
//! [`produce`] is the whole of what moves. It is the git plumbing the shell
//! script ran, carried into a library so `headwater change` can be the verb
//! that runs it, and the git commands it shells out to are the ones the hook
//! already ran, `rev-parse`, `diff --name-status`, `show` and `ls-files`, and
//! `merge-base`, which refuses a base that is ahead of the tree. Nothing here reads a corpus, resolves a taxonomy, or parses a
//! document; that reading happens once the manifest this crate writes reaches
//! `headwater_check::change::Unbound::at`.
//!
//! [manifest]: https://github.com/headwater-ai/headwater/blob/main/docs/spec/check-layer.md#temporal-inputs-the-clock-and-the-prior-version

pub mod attributes;
pub mod tracked;

use std::ffi::{OsStr, OsString};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

/// The manifest header this crate writes, and the one [`headwater_check::change::FORMAT`]
/// reads back. Held here too, rather than as a dependency on that crate, so
/// this crate stays what its module comment claims: the git plumbing, and
/// nothing that reads a corpus.
const FORMAT: &str = "headwater change 1";

/// Write a change manifest for `base..working tree`, anchored at `root`, into
/// `out`.
///
/// `out/manifest` is the file `headwater check --change` reads, and
/// `out/prior/<n>` holds the bytes of the `n`th prior version the manifest
/// names. The caller owns `out` and removes it; this function only ever
/// creates inside it. The path of the manifest is the return value, which is
/// what a caller prints — `.githooks/change-manifest` used to print it on
/// standard output, and `headwater change` does the same.
///
/// `root` is resolved to its git top-level first, the way the shell script
/// resolved it from its own working directory, so a `--root` that names a
/// subdirectory of a larger repository still anchors every path this function
/// writes at the repository root rather than at the subdirectory.
///
/// `base` must be an ancestor of `HEAD`, or `HEAD` itself. Any other revision
/// is refused before anything is written, and the message names the merge base
/// where git finds one in a history that is not shallow (#2614).
///
/// `verified` names each document the author states they re-read in this
/// change, and each one is written as a `verified\t<path>` line, as given. A
/// path need not be in the diff, because an author can re-read a document and
/// change nothing in it. `headwater check` reads the line as a stated
/// re-verification, which is the one route for a second change on the day a
/// document's `last_verified` already reads (#1376).
///
/// `edges` names each `(document, target)` edge the author states they
/// re-read, and each one is written as a `verified\t<document>\t<target>`
/// line. `headwater check` stamps a re-verified document's suspect edge only
/// where the change names its target or such a line names the edge, because
/// each edge carries its own `verified_revision` (#1520). Neither path need be
/// in the diff.
pub fn produce(
    root: &Path,
    base: &str,
    out: &Path,
    verified: &[String],
    edges: &[(String, String)],
) -> Result<PathBuf, String> {
    produce_with(root, base, out, verified, edges, Untracked::Named)
}

/// Whether a file the working tree holds and the index does not is named.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Untracked {
    /// Named as `added`, because `git diff` never reports one. This is what a
    /// manifest of the working tree holds.
    Named,
    /// Left out, because the commit the caller is about to write does not
    /// carry it. A commit gate passes this (#1573): an untracked scratch file
    /// is no addition of the commit, and a rule that reads additions must not
    /// refuse the commit for it. A staged new file is in the index, so
    /// `git diff` still names it.
    Left,
}

/// [`produce_with`], over the arguments as `headwater change` parses them.
///
/// The parser takes two values per `--verified-edge`, so `verified_edge` is
/// pairs, flat, in the order given. `tracked_only` is `--tracked-only`. This
/// lives here and not in the binary, because `main.rs` holds a line-count
/// ratchet (`crates/cli/tests/verbs.rs`).
pub fn produce_flat(
    root: &Path,
    base: &str,
    out: &Path,
    verified: &[String],
    verified_edge: &[String],
    tracked_only: bool,
) -> Result<PathBuf, String> {
    let (pairs, _) = verified_edge.as_chunks::<2>();
    let edges: Vec<(String, String)> = pairs
        .iter()
        .map(|[document, target]| (document.clone(), target.clone()))
        .collect();
    let untracked = match tracked_only {
        true => Untracked::Left,
        false => Untracked::Named,
    };
    produce_with(root, base, out, verified, &edges, untracked)
}

/// [`produce`], with the choice of whether an untracked file is named.
pub fn produce_with(
    root: &Path,
    base: &str,
    out: &Path,
    verified: &[String],
    edges: &[(String, String)],
    untracked_files: Untracked,
) -> Result<PathBuf, String> {
    let toplevel = show_toplevel(root)?;

    for (index, path) in verified.iter().enumerate() {
        field(path)?;
        if verified[..index].contains(path) {
            return Err(format!(
                "`{path}` is named verified twice, and a manifest states it once."
            ));
        }
    }
    for (index, (document, target)) in edges.iter().enumerate() {
        field(document)?;
        field(target)?;
        if edges[..index].contains(&(document.clone(), target.clone())) {
            return Err(format!(
                "the edge from `{document}` to `{target}` is named verified twice, and a \
                 manifest states it once."
            ));
        }
    }

    if !commit_exists(&toplevel, base) {
        return Err(format!(
            "this repository does not hold `{base}`, so there is no prior version to name. A \
             shallow clone is the usual cause."
        ));
    }
    require_ancestor(&toplevel, base)?;

    let prior_dir = out.join("prior");
    fs::create_dir_all(&prior_dir).map_err(|error| format!("{}: {error}", prior_dir.display()))?;
    let manifest_path = out.join("manifest");
    let mut manifest = format!("{FORMAT}\n");
    let mut priors = 0usize;

    let mut emit = |status: Status, old: &str, new: &str| -> Result<(), String> {
        if new.contains('\t') {
            return Err(format!(
                "`{new}` holds a tab and a manifest line is tab separated, so this change cannot \
                 be described without corrupting it."
            ));
        }
        if status == Status::Added {
            manifest.push_str(&format!("added\t{new}\n"));
            return Ok(());
        }
        let source_path = if old.is_empty() { new } else { old };
        priors += 1;
        let file = prior_dir.join(priors.to_string());
        let bytes = show(&toplevel, base, source_path).ok_or_else(|| {
            format!(
                "`{base}:{source_path}` did not read, and the engine is told which files moved \
                 rather than what they became. Nothing is written."
            )
        })?;
        fs::write(&file, bytes).map_err(|error| format!("{}: {error}", file.display()))?;
        manifest.push_str(&format!("prior\t{new}\t{}\n", file.display()));
        Ok(())
    };

    for change in diff_name_status(&toplevel, base)? {
        match change {
            Changed::Renamed { old, new } => emit(Status::Modified, &old, &new)?,
            Changed::Added { path } => emit(Status::Added, "", &path)?,
            Changed::Other { path } => emit(Status::Modified, "", &path)?,
        }
    }
    if untracked_files == Untracked::Named {
        for path in untracked(&toplevel) {
            emit(Status::Added, "", &path)?;
        }
    }
    for path in verified {
        manifest.push_str(&format!("verified\t{path}\n"));
    }
    for (document, target) in edges {
        manifest.push_str(&format!("verified\t{document}\t{target}\n"));
    }

    fs::write(&manifest_path, manifest)
        .map_err(|error| format!("{}: {error}", manifest_path.display()))?;
    Ok(manifest_path)
}

/// One field of a `verified` line, refused where it would not stay one field.
fn field(path: &str) -> Result<(), String> {
    if path.contains('\t') || path.contains('\n') || path.is_empty() {
        return Err(format!(
            "`{path}` is empty or holds a tab or a newline, and a manifest line is one line of \
             tab-separated fields, so it cannot be stated as verified."
        ));
    }
    Ok(())
}

#[derive(PartialEq, Eq)]
enum Status {
    Added,
    Modified,
}

/// One entry of `git diff --name-status`, read into the three shapes the
/// producer treats differently. A rename or a copy carries the path the prior
/// version stood at; every other status is read at one path, the way the
/// shell script's state machine folds `M`, `D`, `T` and everything else it
/// does not special-case into one arm.
enum Changed {
    Renamed { old: String, new: String },
    Added { path: String },
    Other { path: String },
}

/// The top level of the git work tree that holds `root`, as git prints it, or
/// why there is none: git did not run, or `root` is in no work tree.
///
/// A live `harvests` entry names a sibling corpus by its path from here
/// ([HW-DR-0127](../../../../docs/decisions/0127-a-harvests-entry-reads-a-corpus-in-the-same-repository-live-and-every-corpus-in-a-repository-is-checked-for-an-identifier-clash.md)),
/// so the reader of one asks this once per load.
pub fn toplevel(root: &Path) -> Result<PathBuf, String> {
    show_toplevel(root)
}

/// The commit the corpus under `root` is at, or the sentence that says why
/// no commit is the state of that corpus (#2221).
///
/// `headwater export` states the answer in the export, so it is a commit only
/// where the export is of that commit: `root` is in a git work tree, git does
/// not ignore `root`, and nothing under `root` differs from `HEAD`, an
/// untracked file included. An ignored root is a tree git does not hold,
/// such as a scratch copy under a build directory, and it never states the
/// commit of the repository around it.
///
/// The two cases share one sentence, [`UNHELD`]. A scratch copy of a corpus
/// sits under a build directory, which is inside this repository and ignored
/// on one machine and outside every repository on another, and an export of
/// it is recorded by byte.
pub fn head(root: &Path) -> Result<String, String> {
    let git = |args: &[&str]| {
        Command::new("git")
            .arg("-C")
            .arg(root)
            .args(args)
            .output()
            .map_err(|error| format!("git did not run: {error}"))
    };
    let head = git(&["rev-parse", "--verify", "--quiet", "HEAD^{commit}"])?;
    if !head.status.success() {
        return Err(match show_toplevel(root) {
            Ok(_) => "the repository of the corpus root has no commit".to_string(),
            Err(_) => UNHELD.to_string(),
        });
    }
    if git(&["check-ignore", "--quiet", "."])?.status.success() {
        return Err(UNHELD.to_string());
    }
    let status = git(&[
        "status",
        "--porcelain",
        "--untracked-files=normal",
        "--",
        ".",
    ])?;
    if !status.status.success() || !status.stdout.is_empty() {
        return Err(
            "the work tree has a change under the corpus root that no commit holds".to_string(),
        );
    }
    Ok(String::from_utf8_lossy(&head.stdout).trim().to_string())
}

/// Why [`head`] states no commit for a root that no repository holds.
pub const UNHELD: &str = "the corpus root is in no git work tree, or git ignores it";

fn show_toplevel(root: &Path) -> Result<PathBuf, String> {
    let output = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(["rev-parse", "--show-toplevel"])
        .output()
        .map_err(|error| format!("git did not run: {error}"))?;
    if !output.status.success() {
        return Err("not inside a git repository.".to_string());
    }
    let text = String::from_utf8_lossy(&output.stdout);
    Ok(PathBuf::from(text.trim()))
}

/// The path of `root` below the top level of its git work tree, with a
/// trailing `/`, which is what `git rev-parse --show-prefix` prints.
///
/// It is empty when `root` is the top level, and `None` when `root` is in no
/// work tree or git does not run. [`produce`] writes every path from the top
/// level, so `headwater check --change` strips this prefix to read a manifest
/// from the corpus root (#2098).
pub fn show_prefix(root: &Path) -> Option<String> {
    let output = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(["rev-parse", "--show-prefix"])
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    Some(
        String::from_utf8_lossy(&output.stdout)
            .trim_end_matches('\n')
            .to_string(),
    )
}

/// The claim files that the local branches and the remote-tracking refs of a
/// repository carry under one store path, and how many refs were read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RefStores {
    /// The count of refs under `refs/heads` and `refs/remotes`, each of which
    /// was read, whether or not it carries a store.
    pub refs: usize,
    /// Each `(scheme, identifier, ref)` once, with the first ref in ref-name
    /// order that carries it.
    pub claims: Vec<(String, String, String)>,
}

/// Every claim file under `store` on every ref in `refs/heads` and
/// `refs/remotes` of the repository `root` is in, with no network (#2433).
///
/// `store` is a path from the corpus root, such as `.headwater/ids`; a corpus
/// root in a subfolder of its repository reads it below its own prefix. A
/// claim file is `<store>/<scheme>/<identifier>`, the shape
/// `headwater_check::claim::Claims::at` reads on the tree.
///
/// It runs local plumbing only: `for-each-ref`, one `cat-file --batch-check`
/// for the store tree of every ref, and one `ls-tree` for each distinct tree.
/// Every command runs with `GIT_NO_LAZY_FETCH=1`, so a partial clone reports
/// a tree it does not hold as missing rather than fetching it, and the read
/// stays inside the no-network boundary of HW-REQ-0001 by construction. A ref
/// whose commit carries no store is read and holds nothing. The bound is as
/// fresh as the last `git fetch`, and a claim another worktree has not
/// committed is on no ref.
///
/// It is `Err` with the reason when `root` is in no git work tree, when git
/// does not run, and when any of the commands fails.
pub fn claims_on_refs(root: &Path, store: &str) -> Result<RefStores, String> {
    let Some(prefix) = show_prefix(root) else {
        return Err("this is no git work tree".to_string());
    };
    let unreadable = |what: &str| format!("git could not read {what}");
    let plumbing = |args: &[&str]| {
        let mut command = Command::new("git");
        command
            .arg("-C")
            .arg(root)
            .args(args)
            .env("GIT_NO_LAZY_FETCH", "1");
        command
    };
    let listed = plumbing(&[
        "for-each-ref",
        "--format=%(objectname) %(refname)",
        "refs/heads",
        "refs/remotes",
    ])
    .output()
    .map_err(|_| unreadable("the refs"))?;
    if !listed.status.success() {
        return Err(unreadable("the refs"));
    }
    let refs: Vec<(String, String)> = String::from_utf8_lossy(&listed.stdout)
        .lines()
        .filter_map(|line| line.split_once(' '))
        .map(|(oid, name)| (oid.to_string(), name.to_string()))
        .collect();
    if refs.is_empty() {
        return Ok(RefStores {
            refs: 0,
            claims: Vec::new(),
        });
    }

    // One batch for the store tree of every ref. A ref whose commit has no
    // store answers `missing`, and is read and holds nothing.
    let path = format!("{prefix}{}", store.trim_end_matches('/'));
    let asked: String = refs
        .iter()
        .map(|(oid, _)| format!("{oid}:{path}\n"))
        .collect();
    let mut batch = plumbing(&["cat-file", "--batch-check=%(objectname) %(objecttype)"]);
    let mut child = batch
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::null())
        .spawn()
        .map_err(|_| unreadable("the claim stores"))?;
    let mut stdin = child
        .stdin
        .take()
        .ok_or_else(|| unreadable("the claim stores"))?;
    // The writer runs beside the reader, so a pipe that fills cannot stop
    // either side.
    let writer = std::thread::spawn(move || {
        use std::io::Write;
        stdin.write_all(asked.as_bytes())
    });
    let answered = child
        .wait_with_output()
        .map_err(|_| unreadable("the claim stores"))?;
    let written = writer.join().map_err(|_| unreadable("the claim stores"))?;
    if written.is_err() || !answered.status.success() {
        return Err(unreadable("the claim stores"));
    }
    let answers: Vec<String> = String::from_utf8_lossy(&answered.stdout)
        .lines()
        .map(str::to_string)
        .collect();
    if answers.len() != refs.len() {
        return Err(unreadable("the claim stores"));
    }

    // The trees in the order of their first ref, each listed once.
    let mut trees: Vec<(String, &str)> = Vec::new();
    for ((_, name), answer) in refs.iter().zip(&answers) {
        let mut words = answer.split(' ');
        if let (Some(tree), Some("tree")) = (words.next(), words.next()) {
            if !trees.iter().any(|(seen, _)| seen == tree) {
                trees.push((tree.to_string(), name));
            }
        }
    }
    let mut claims: Vec<(String, String, String)> = Vec::new();
    for (tree, name) in trees {
        // `--full-tree`, because from a subfolder `ls-tree` lists only the
        // entries below that subfolder of the tree it is given.
        let output = plumbing(&["ls-tree", "--full-tree", "-r", "-z", "--name-only", &tree])
            .output()
            .map_err(|_| unreadable("a claim store"))?;
        if !output.status.success() {
            return Err(unreadable("a claim store"));
        }
        for entry in split_nul(&output.stdout) {
            let Some((scheme, id)) = entry.split_once('/') else {
                continue;
            };
            if id.contains('/') {
                continue;
            }
            claims.push((scheme.to_string(), id.to_string(), name.to_string()));
        }
    }
    // The first ref in ref-name order wins for a claim more than one carries.
    claims.sort_by(|a, b| (&a.0, &a.1, &a.2).cmp(&(&b.0, &b.1, &b.2)));
    claims.dedup_by(|later, earlier| later.0 == earlier.0 && later.1 == earlier.1);
    Ok(RefStores {
        refs: refs.len(),
        claims,
    })
}

/// The `user.name` that git reports for the work tree at `root`, trimmed.
///
/// It is `None` when `root` is in no work tree, when no name is set, when the
/// name is empty, and when git does not run. The work-tree test comes first,
/// because outside a repository `git config user.name` still reads the
/// global configuration, and `headwater new` records nobody there (#2153).
pub fn user_name(root: &Path) -> Option<String> {
    show_prefix(root)?;
    let output = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(["config", "--get", "user.name"])
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let name = String::from_utf8_lossy(&output.stdout).trim().to_string();
    (!name.is_empty()).then_some(name)
}

fn commit_exists(root: &Path, base: &str) -> bool {
    Command::new("git")
        .arg("-C")
        .arg(root)
        .args([
            "rev-parse",
            "--verify",
            "--quiet",
            &format!("{base}^{{commit}}"),
        ])
        .output()
        .map(|output| output.status.success())
        .unwrap_or(false)
}

/// Refuse a `base` that git does not show to be an ancestor of `HEAD`, or
/// `HEAD` itself (#2614).
///
/// `git diff <base>` against a revision that holds commits the tree does not
/// have shows those commits in reverse, so a document that only the base
/// deleted would read as one the tree adds. The refusal names the merge base
/// rather than measuring from it, because the manifest records no base and a
/// caller may run commands of its own against the revision it passed.
///
/// A shallow clone can hold a true ancestor and not its link to `HEAD`. `git
/// merge-base` then finds nothing, or an older common commit from which a
/// manifest would name the base's own changes. So in a shallow clone the
/// refusal says neither that the base is no ancestor nor which commit to
/// pass. An exit other than 0 or 1 is no answer, and it is refused in git's
/// own words.
fn require_ancestor(root: &Path, base: &str) -> Result<(), String> {
    let commit = format!("{base}^{{commit}}");
    let merge_base = |arguments: &[&str]| {
        let output = Command::new("git")
            .arg("-C")
            .arg(root)
            .arg("merge-base")
            .args(arguments)
            .args([commit.as_str(), "HEAD"])
            .output()
            .map_err(|error| format!("git did not run: {error}"))?;
        match output.status.code() {
            Some(0) => Ok(Some(
                String::from_utf8_lossy(&output.stdout).trim().to_string(),
            )),
            Some(1) => Ok(None),
            _ => Err(format!(
                "git could not compare `{base}` with `HEAD`: {}",
                String::from_utf8_lossy(&output.stderr).trim()
            )),
        }
    };

    if merge_base(&["--is-ancestor"])?.is_some() {
        return Ok(());
    }
    if is_shallow(root) {
        return Err(format!(
            "this clone is shallow, so git cannot show whether `{base}` is an ancestor of `HEAD`, \
             or find their merge base. Fetch the full history, for example with `git fetch \
             --unshallow`, and run this again."
        ));
    }
    Err(match merge_base(&[])? {
        Some(shared) => format!(
            "`{base}` is not an ancestor of `HEAD`, so a manifest measured from it would name the \
             base's own changes as changes of the working tree. Pass the merge base instead: \
             {shared}"
        ),
        None => format!(
            "git found no merge base of `{base}` and `HEAD`. This is not a shallow clone, so the \
             two histories share no commit, and no base measures one against the other."
        ),
    })
}

/// Whether the history this clone holds is cut off. Anything but a plain
/// `false` counts as shallow, because a git that does not know the question
/// echoes it back, and a merge base is named only where git can be trusted to
/// have found the true one.
fn is_shallow(root: &Path) -> bool {
    Command::new("git")
        .arg("-C")
        .arg(root)
        .args(["rev-parse", "--is-shallow-repository"])
        .output()
        .map(|output| String::from_utf8_lossy(&output.stdout).trim() != "false")
        .unwrap_or(true)
}

fn show(root: &Path, base: &str, path: &str) -> Option<Vec<u8>> {
    let output = Command::new("git")
        .arg("-C")
        .arg(root)
        .arg("show")
        .arg(format!("{base}:{path}"))
        .output()
        .ok()?;
    output.status.success().then_some(output.stdout)
}

/// `git diff --name-status --find-renames -z <base> --`, parsed the way the
/// shell script's `emit` state machine parsed it: `-z` so a path holding a
/// special character reaches this function unquoted, and NUL as the one
/// separator left, on the terms the script's own comment states.
fn diff_name_status(root: &Path, base: &str) -> Result<Vec<Changed>, String> {
    let output = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(["diff", "--name-status", "--find-renames", "-z", base, "--"])
        .output()
        .map_err(|error| format!("git did not run: {error}"))?;
    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).into_owned());
    }
    let fields: Vec<String> = split_nul(&output.stdout);
    let mut changes = Vec::new();
    let mut index = 0;
    while index < fields.len() {
        let status = fields[index].clone();
        index += 1;
        let renamed = status.starts_with('R') || status.starts_with('C');
        if renamed {
            let old = fields
                .get(index)
                .cloned()
                .ok_or_else(|| "a rename entry named no prior path".to_string())?;
            index += 1;
            let new = fields
                .get(index)
                .cloned()
                .ok_or_else(|| "a rename entry named no new path".to_string())?;
            index += 1;
            changes.push(Changed::Renamed { old, new });
        } else {
            let path = fields
                .get(index)
                .cloned()
                .ok_or_else(|| "a diff entry named no path".to_string())?;
            index += 1;
            if status == "A" {
                changes.push(Changed::Added { path });
            } else {
                changes.push(Changed::Other { path });
            }
        }
    }
    Ok(changes)
}

/// `git ls-files --others --exclude-standard -z`: the files the working tree
/// holds that the index does not, which `git diff` never reports because it
/// reads what the index tracks. Disjoint from the set above by construction.
fn untracked(root: &Path) -> Vec<String> {
    let output = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(["ls-files", "--others", "--exclude-standard", "-z"])
        .output();
    match output {
        Ok(output) if output.status.success() => split_nul(&output.stdout),
        _ => Vec::new(),
    }
}

/// Every file under `top` that git lists and whose path ends in one of
/// `names`, as paths from `top`: a file the index tracks, or one that is
/// untracked and not ignored. `None` where git does not run or `top` is in
/// no work tree.
///
/// One run of `git ls-files --cached --others --exclude-standard -z` with a
/// `:(glob)**/<name>` pathspec for each name. The search for the corpora of a
/// repository asks this for the lock and the declaration
/// ([HW-DR-0127](../../../../docs/decisions/0127-a-harvests-entry-reads-a-corpus-in-the-same-repository-live-and-every-corpus-in-a-repository-is-checked-for-an-identifier-clash.md)).
/// Untracked files count because a corpus is compared on the day it is
/// created, which is before `git add`. Ignored files do not, because an
/// ignored directory can hold a whole copy of the repository. git does not
/// descend into a nested repository or a submodule, and each of those is
/// another repository. The index lists a file that the work tree has
/// deleted, so the caller tests each path on disk.
pub fn listed(top: &Path, names: &[&str]) -> Option<Vec<String>> {
    let output = Command::new("git")
        .arg("-C")
        .arg(top)
        .args([
            "ls-files",
            "--cached",
            "--others",
            "--exclude-standard",
            "-z",
            "--",
        ])
        .args(names.iter().map(|name| format!(":(glob)**/{name}")))
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let mut paths = split_nul(&output.stdout);
    paths.sort();
    paths.dedup();
    Some(paths)
}

/// Every file under `root` that the index tracks, as paths from `root`,
/// sorted. `None` where git does not run or `root` is in no work tree.
///
/// One run of `git -C <root> ls-files --cached -z`. A staged file is in the
/// index, so it counts. An untracked file does not, and neither does an
/// ignored one unless somebody force-added it. The resolver of a `code_path`
/// pattern that opens with `**/` reads this list in place of a walk of the
/// whole tree
/// ([HW-DR-0074](../../../../docs/decisions/0074-a-code-path-anchor-is-a-pattern-over-the-tree-and-it-binds-when-the-pattern-matches-at-least-one-entry.md)).
/// The index lists a file that the work tree has deleted, and a submodule as
/// one gitlink entry, so the caller tests each path on disk.
pub fn tracked(root: &Path) -> Option<Vec<String>> {
    let output = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(["ls-files", "--cached", "-z"])
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let mut paths = split_nul(&output.stdout);
    paths.sort();
    paths.dedup();
    Some(paths)
}

/// Every path under `root` that git's ignore rules exclude, read with
/// `git ls-files --others --ignored --exclude-standard --directory -z`: a
/// whole directory collapses to one entry ending in `/` where everything
/// under it is ignored, and an individual file is listed on its own where
/// only it is. Paths come back relative to `root`, the same posture
/// [`untracked`] takes and for the same reason: `-C root` makes `root` the
/// working directory the command's own path output is relative to.
///
/// Empty where `root` is not inside a git repository — no ignore rule binds a
/// tree git does not see — on the same "nothing to report" posture
/// [`untracked`] takes rather than an error, so a caller with no repository at
/// all reads that as nothing ignored instead of failing.
pub fn ignored(root: &Path) -> Vec<String> {
    let output = Command::new("git")
        .arg("-C")
        .arg(root)
        .args([
            "ls-files",
            "--others",
            "--ignored",
            "--exclude-standard",
            "--directory",
            "-z",
        ])
        .output();
    match output {
        Ok(output) if output.status.success() => split_nul(&output.stdout),
        _ => Vec::new(),
    }
}

/// The `merge` attribute git gives each of `paths`, asked of git itself.
///
/// One run of `git check-attr -z --stdin merge`, with every path on standard
/// input, NUL-separated and relative to `root`. Git applies its own
/// precedence: every `.gitattributes` of the tree, the deeper file first,
/// then `$GIT_DIR/info/attributes`, and `core.attributesFile` from the
/// configuration of the clone. It expands its own patterns and macros, so a
/// caller reads the answer and never a pattern.
///
/// Each value is the one git prints: `unspecified`, `unset`, `set`, or the
/// name of a driver. The order of the result is the order of `paths`.
///
/// `None` where `root` is not inside a git work tree, the same posture
/// [`ignored`] takes: no attribute file binds a tree that git does not see,
/// and the caller then reads the declarations some other way.
///
/// `Some(Err(..))` where `root` is inside a work tree and git refused the
/// question, with what git printed. Git refuses the whole run for one path it
/// rejects, such as a path outside the work tree, so a caller that has to
/// ask about a path it did not find on disk filters such a path out first.
/// The refusal is kept apart from `None`, because a caller that read it as
/// "no repository" would fall back in silence inside one.
///
/// `Some(Err(..))` also where git cannot answer and `finds_a_repository`
/// finds one where git's own search would: git that does not run at all, git
/// that distrusts the owner of the repository ("dubious ownership"), and a
/// linked worktree whose git directory was pruned. The error carries what git
/// printed or why it did not run. Where git's search would find nothing, the
/// tree is one git does not see, and the answer is `None`: a `.git` file that
/// is not a gitfile, an empty `.git` directory, a repository beyond
/// `GIT_CEILING_DIRECTORIES` or beyond a filesystem boundary (#809).
pub fn merge_attributes(
    root: &Path,
    paths: &[String],
) -> Option<Result<Vec<(String, String)>, String>> {
    let inside = match Command::new("git")
        .arg("-C")
        .arg(root)
        .args(["rev-parse", "--is-inside-work-tree"])
        .output()
    {
        Ok(inside) => inside,
        Err(error) => {
            return finds_a_repository(root).then(|| Err(format!("git did not run: {error}")));
        }
    };
    if !inside.status.success() {
        return finds_a_repository(root).then(|| {
            Err(format!(
                "git did not answer whether this is a work tree: {}",
                String::from_utf8_lossy(&inside.stderr).trim()
            ))
        });
    }
    if String::from_utf8_lossy(&inside.stdout).trim() != "true" {
        return None;
    }
    let mut input = Vec::new();
    for path in paths {
        input.extend_from_slice(path.as_bytes());
        input.push(0);
    }
    Some(check_attr(root, input, None))
}

/// The value [`names_merge`] gives each path in the attributes file it hands
/// git, which no line of a repository is expected to carry.
const PROBE: &str = "headwater-probe";

/// The attribute [`names_merge`] sets beside the probe value, which no line of
/// a repository names, so that its answer shows whether the probe line matched.
const PROBE_MATCHED: &str = "headwater-probe-matched";

/// One line of an attributes file whose pattern matches `path` and nothing
/// else, with `attributes` after it.
///
/// The pattern is C-quoted, which git accepts in an attributes file, so a
/// space, a `#`, a quote or a newline in a directory name stays part of the
/// pattern. Each glob character and each backslash is escaped with a backslash
/// first, so that git matches it as itself. The leading `/` anchors the
/// pattern, so `!` never starts it.
fn literal_attributes_line(path: &str, attributes: &str) -> String {
    let mut pattern = String::from("/");
    for c in path.chars() {
        if matches!(c, '*' | '?' | '[' | ']' | '\\') {
            pattern.push('\\');
        }
        pattern.push(c);
    }
    let mut quoted = String::from("\"");
    for c in pattern.chars() {
        match c {
            '"' => quoted.push_str("\\\""),
            '\\' => quoted.push_str("\\\\"),
            '\n' => quoted.push_str("\\n"),
            '\t' => quoted.push_str("\\t"),
            c if (c as u32) < 0x20 || c as u32 == 0x7f => {
                quoted.push_str(&format!("\\{:03o}", c as u32));
            }
            c => quoted.push(c),
        }
    }
    quoted.push('"');
    format!("{quoted} {attributes}\n")
}

/// Whether any attributes file of the repository names the merge attribute of
/// each of `paths`, in any form. Each path is relative to `root`.
///
/// `true` where a line of any `.gitattributes`, or of the clone's own
/// `info/attributes`, sets, unsets, gives a value to or resets (`!merge`) the
/// attribute for the path, by a literal path or by a pattern, and whether the
/// path exists or not. It is the question a step that appends a line must ask
/// before it appends one: git obeys the later of two lines for a path, so a
/// line written after an adopter's would override it.
///
/// Git's own answer cannot tell `!merge` from no line, since both read
/// `unspecified`. So git is asked with one more attributes file, named by
/// `core.attributesFile`, that gives each path `merge=headwater-probe` and sets
/// `headwater-probe-matched`. Git reads that file below every `.gitattributes`
/// and `info/attributes`, so the probe value comes back only where no line of
/// the repository names the merge attribute. A line in that file is read from
/// the top of the work tree, so each path is spelled from there, with the
/// prefix of `root` below the top. The option also replaces a user's own
/// `core.attributesFile`, which no other clone reads.
///
/// **It fails closed.** Where `headwater-probe-matched` does not come back set
/// for a path, the probe line did not match it, and git's answer says nothing
/// about the lines of the repository. That is an error and never a `true`, so
/// a caller does not read "the probe did not answer" as "a line names it".
///
/// Each probe line is C-quoted with its glob characters escaped
/// ([`literal_attributes_line`]), so a directory name with a space, a `#`, a
/// `!`, a glob character, a quote, a backslash or a newline is probed as it
/// is spelled.
///
/// `None` and `Some(Err(..))` as [`merge_attributes`] gives them.
pub fn names_merge(root: &Path, paths: &[String]) -> Option<Result<Vec<(String, bool)>, String>> {
    names_attribute(root, paths, "merge")
}

/// [`names_merge`] for any one attribute: whether any attributes file of the
/// repository sets, unsets, gives a value to or resets `attribute` for each of
/// `paths`, by the same probe and with the same answers.
pub fn names_attribute(
    root: &Path,
    paths: &[String],
    attribute: &str,
) -> Option<Result<Vec<(String, bool)>, String>> {
    // The same question first, so that `None` and a refusal read as they do
    // there.
    if let Err(refusal) = merge_attributes(root, &[])? {
        return Some(Err(refusal));
    }
    let prefix = match Command::new("git")
        .arg("-C")
        .arg(root)
        .args(["rev-parse", "--show-prefix"])
        .output()
    {
        // One newline ends the answer. A directory name can end in a newline
        // of its own, so only the last one is taken off.
        Ok(output) if output.status.success() => {
            let answer = String::from_utf8_lossy(&output.stdout).into_owned();
            answer.strip_suffix('\n').unwrap_or(&answer).to_string()
        }
        Ok(output) => {
            return Some(Err(format!(
                "git did not name where the root sits in the work tree: {}",
                String::from_utf8_lossy(&output.stderr).trim()
            )));
        }
        Err(error) => return Some(Err(format!("git did not run: {error}"))),
    };
    let probe = std::env::temp_dir().join(format!(
        "headwater-merge-probe-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |elapsed| elapsed.as_nanos())
    ));
    let text: String = paths
        .iter()
        .map(|path| {
            literal_attributes_line(
                &format!("{prefix}{path}"),
                &format!("{attribute}={PROBE} {PROBE_MATCHED}"),
            )
        })
        .collect();
    if let Err(error) = std::fs::write(&probe, text) {
        return Some(Err(format!("cannot write the probe file: {error}")));
    }
    let mut input = Vec::new();
    for path in paths {
        input.extend_from_slice(path.as_bytes());
        input.push(0);
    }
    let answer = check_attrs(root, input, Some(&probe), &[attribute, PROBE_MATCHED]);
    let _ = std::fs::remove_file(&probe);
    Some(answer.and_then(|answers| probe_verdict(paths, &answers, attribute)))
}

/// What the answers of the probe run of [`names_merge`] say of each path.
///
/// Split out so that the fail-closed branch, which no tree of a test reaches
/// once the probe is spelled right, is still held by a case.
fn probe_verdict(
    paths: &[String],
    answers: &[(String, String, String)],
    attribute: &str,
) -> Result<Vec<(String, bool)>, String> {
    let value = |path: &str, attribute: &str| {
        answers
            .iter()
            .find(|(seen, named, _)| seen == path && named == attribute)
            .map(|(_, _, value)| value.as_str())
    };
    paths
        .iter()
        .map(|path| {
            if value(path, PROBE_MATCHED) != Some("set") {
                return Err(format!(
                    "the probe line did not match `{path}`, so git's answer for it says \
                     nothing about the lines of the repository"
                ));
            }
            Ok((path.clone(), value(path, attribute) != Some(PROBE)))
        })
        .collect()
}

/// Whether git's own search upward from `root` would stop at a repository.
///
/// This is asked only after git failed to answer, so it cannot ask git. It
/// walks up from `root` the way git does and stops where git stops:
///
/// - A `.git` directory that holds `HEAD`, `objects` and `refs` is a
///   repository, even one git then refuses to open.
/// - A `.git` file that opens with `gitdir:` is a linked worktree or a
///   submodule, even where the directory it names was pruned.
/// - A `.git` file that is not a gitfile ends the search with no repository,
///   as git's "invalid gitfile format" does.
/// - A `.git` directory that is not a repository is passed over.
/// - The search does not go up into a directory that `GIT_CEILING_DIRECTORIES`
///   names, or across a filesystem boundary unless
///   `GIT_DISCOVERY_ACROSS_FILESYSTEM` is true or a value git refuses.
///
/// A plain `.git` entry is not enough. Git says there is no repository in
/// each of the last three shapes, and a verb that refused there would refuse
/// a tree that git itself reads as no repository.
fn finds_a_repository(root: &Path) -> bool {
    finds_a_repository_in(root, &|name| std::env::var_os(name), &device_of)
}

/// [`finds_a_repository`] with the environment and the device lookup passed
/// in, so that a test can set a variable without changing the environment
/// of the process, which cargo shares between the cases of one target.
///
/// `var_os` reads one environment variable as the process holds it, bytes
/// that are not UTF-8 included. Both settings are read through it and
/// nothing else, so a test that passes a value here tests the path that
/// ships (#1120).
fn finds_a_repository_in(
    root: &Path,
    var_os: &dyn Fn(&str) -> Option<OsString>,
    device_of: &dyn Fn(&Path) -> Option<u64>,
) -> bool {
    let ceilings: Vec<PathBuf> = var_os("GIT_CEILING_DIRECTORIES")
        .map(|value| {
            std::env::split_paths(&value)
                .filter(|dir| !dir.as_os_str().is_empty())
                .map(|dir| dir.canonicalize().unwrap_or(dir))
                .collect()
        })
        .unwrap_or_default();
    let across = crosses_filesystems_os(var_os("GIT_DISCOVERY_ACROSS_FILESYSTEM").as_deref());
    search_upward(root, &ceilings, across, device_of)
}

/// Whether the search crosses a filesystem boundary, for `value` of
/// `GIT_DISCOVERY_ACROSS_FILESYSTEM`.
///
/// Where git accepts the value, the answer is git's boolean ([`git_bool`]).
/// Where git refuses it as a bad boolean, git does not run, and so it says
/// nothing about a repository. The search then crosses: crossing can only
/// find more, and a repository found is refused. This is the same choice as
/// the refusal of a corrupt `HEAD` (ruled on #1115, 2026-09-25).
fn crosses_filesystems(value: &str) -> bool {
    git_bool(value).unwrap_or(true)
}

/// Whether the search crosses a filesystem boundary, for the raw value of
/// `GIT_DISCOVERY_ACROSS_FILESYSTEM` as the environment holds it.
///
/// - Unset: the search does not cross, which is git's default.
/// - Set to UTF-8: the answer is [`crosses_filesystems`].
/// - Set to bytes that are not UTF-8: the search crosses. Every value git
///   accepts as a boolean is ASCII, so git refuses such a value, and the
///   contract in `docs/interfaces/headwater-derived.md` says the search
///   crosses for a value git refuses (#1120).
fn crosses_filesystems_os(value: Option<&OsStr>) -> bool {
    value.is_some_and(|value| value.to_str().is_none_or(crosses_filesystems))
}

/// A boolean as git reads one (`git_parse_maybe_bool`), or `None` where git
/// refuses the value.
///
/// `true`, `yes` and `on` in any case are true. `false`, `no`, `off` and the
/// empty value are false. Any other value must be an integer that git's
/// `int` holds, and it is true where it is not zero ([`git_int`]).
fn git_bool(value: &str) -> Option<bool> {
    match value.to_ascii_lowercase().as_str() {
        "true" | "yes" | "on" => Some(true),
        "false" | "no" | "off" | "" => Some(false),
        _ => git_int(value).map(|number| number != 0),
    }
}

/// An integer as git reads one (`git_parse_int`), or `None` where git refuses it.
///
/// `strtoimax` in base 0 reads the number: leading white space, one optional
/// sign, then `0x` and hex digits, a `0` and octal digits, or decimal
/// digits. What follows the digits must be empty or one unit, `k`, `m` or
/// `g` in any case, for 1024, 1024² or 1024³. The value times its unit must
/// fit a 32-bit signed `int`. Git refuses anything else, such as `08`, `1 `,
/// `0x`, `+-1` and `2g`.
fn git_int(value: &str) -> Option<i32> {
    let rest = value.trim_start_matches([' ', '\t', '\n', '\u{b}', '\u{c}', '\r']);
    let (negative, rest) = match rest.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, rest.strip_prefix('+').unwrap_or(rest)),
    };
    let hex = rest
        .strip_prefix("0x")
        .or_else(|| rest.strip_prefix("0X"))
        .filter(|digits| digits.starts_with(|c: char| c.is_ascii_hexdigit()));
    let (radix, digits) = match hex {
        Some(digits) => (16, digits),
        None if rest.starts_with('0') => (8, rest),
        None => (10, rest),
    };
    let length = digits
        .find(|c: char| !c.is_digit(radix))
        .unwrap_or(digits.len());
    if length == 0 {
        return None;
    }
    // `strtoimax` refuses a magnitude past `intmax_t`; this refuses one past
    // `i64`, which is the same on every platform git builds for.
    let magnitude = i128::from(u64::from_str_radix(&digits[..length], radix).ok()?);
    if magnitude > i128::from(i64::MAX) + i128::from(negative) {
        return None;
    }
    let unit: i128 = match digits[length..].to_ascii_lowercase().as_str() {
        "" => 1,
        "k" => 1 << 10,
        "m" => 1 << 20,
        "g" => 1 << 30,
        _ => return None,
    };
    let signed = if negative { -magnitude } else { magnitude };
    i32::try_from(signed * unit).ok()
}

/// [`finds_a_repository`] with the two environment settings passed in.
///
/// `device_of` names the filesystem a directory is on. It is passed in so
/// that a test can place a boundary where no test can mount one.
fn search_upward(
    root: &Path,
    ceilings: &[PathBuf],
    across: bool,
    device_of: &dyn Fn(&Path) -> Option<u64>,
) -> bool {
    let root = root.canonicalize().unwrap_or_else(|_| root.to_path_buf());
    let device = device_of(&root);
    for dir in root.ancestors() {
        if dir != root {
            if ceilings.iter().any(|ceiling| ceiling == dir) {
                return false;
            }
            if !across && device.is_some() && device_of(dir) != device {
                return false;
            }
        }
        let entry = dir.join(".git");
        let Ok(meta) = entry.metadata() else {
            continue;
        };
        if meta.is_dir() {
            if entry.join("HEAD").is_file()
                && entry.join("objects").is_dir()
                && entry.join("refs").is_dir()
            {
                return true;
            }
        } else {
            return fs::read_to_string(&entry)
                .is_ok_and(|text| text.trim_start().starts_with("gitdir:"));
        }
    }
    false
}

/// The device a path is on, where the platform says.
#[cfg(unix)]
fn device_of(path: &Path) -> Option<u64> {
    use std::os::unix::fs::MetadataExt;
    fs::metadata(path).ok().map(|meta| meta.dev())
}

/// The device a path is on, where the platform says.
#[cfg(not(unix))]
fn device_of(_path: &Path) -> Option<u64> {
    None
}

/// One run of `git check-attr -z --stdin merge` over `input`, parsed.
fn check_attr(
    root: &Path,
    input: Vec<u8>,
    attributes_file: Option<&Path>,
) -> Result<Vec<(String, String)>, String> {
    Ok(check_attrs(root, input, attributes_file, &["merge"])?
        .into_iter()
        .map(|(path, _, value)| (path, value))
        .collect())
}

/// One run of `git check-attr -z --stdin <attributes>` over `input`, parsed
/// into `(path, attribute, value)`.
fn check_attrs(
    root: &Path,
    input: Vec<u8>,
    attributes_file: Option<&Path>,
    attributes: &[&str],
) -> Result<Vec<(String, String, String)>, String> {
    let mut command = Command::new("git");
    command.arg("-C").arg(root);
    if let Some(file) = attributes_file {
        let mut setting = std::ffi::OsString::from("core.attributesFile=");
        setting.push(file);
        command.arg("-c").arg(setting);
    }
    let mut child = command
        .args(["check-attr", "-z", "--stdin"])
        .args(attributes)
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .map_err(|error| format!("git did not run: {error}"))?;
    // Written from a second thread, so that a large input cannot block on a
    // full output pipe that nothing reads yet. A write that fails because git
    // exited early is not the error to report: git's own message is.
    let mut stdin = child
        .stdin
        .take()
        .ok_or_else(|| "git took no standard input".to_string())?;
    let writer = std::thread::spawn(move || {
        use std::io::Write;
        stdin.write_all(&input)
    });
    let output = child
        .wait_with_output()
        .map_err(|error| format!("git did not finish: {error}"))?;
    let written = writer.join();
    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).trim().to_string());
    }
    match written {
        Ok(Ok(())) => {}
        _ => return Err("the paths did not reach git".to_string()),
    }
    // `-z` prints each answer as three fields: path, attribute, value.
    let fields: Vec<String> = output
        .stdout
        .split(|byte| *byte == 0)
        .map(|field| String::from_utf8_lossy(field).into_owned())
        .collect();
    Ok(fields
        .as_chunks::<3>()
        .0
        .iter()
        .map(|[path, attribute, value]| (path.clone(), attribute.clone(), value.clone()))
        .collect())
}

fn split_nul(bytes: &[u8]) -> Vec<String> {
    bytes
        .split(|byte| *byte == 0)
        .filter(|field| !field.is_empty())
        .map(|field| String::from_utf8_lossy(field).into_owned())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A probe line that matched no path is an error, never a line that names
    /// the path. Read an unmatched probe as "named", and a caller that appends
    /// a line writes nothing in silence; read it as "not named", and a caller
    /// overrides a line it never saw. The last two rows are the two answers a
    /// matched probe gives.
    #[test]
    fn a_probe_that_did_not_match_is_an_error_and_never_an_answer() {
        let paths = vec!["a.jsonl".to_string()];
        let answer = |merge: &str, matched: &str| {
            vec![
                (
                    "a.jsonl".to_string(),
                    "merge".to_string(),
                    merge.to_string(),
                ),
                (
                    "a.jsonl".to_string(),
                    PROBE_MATCHED.to_string(),
                    matched.to_string(),
                ),
            ]
        };
        for merge in ["unspecified", PROBE, "unset"] {
            assert!(
                probe_verdict(&paths, &answer(merge, "unspecified"), "merge").is_err(),
                "merge `{merge}` with an unmatched probe is an error"
            );
        }
        assert!(
            probe_verdict(&paths, &[], "merge").is_err(),
            "no answer for the path is an error"
        );
        assert_eq!(
            probe_verdict(&paths, &answer("unspecified", "set"), "merge"),
            Ok(vec![("a.jsonl".to_string(), true)]),
            "a matched probe that reads `unspecified` is a line that resets the attribute"
        );
        assert_eq!(
            probe_verdict(&paths, &answer(PROBE, "set"), "merge"),
            Ok(vec![("a.jsonl".to_string(), false)]),
            "a matched probe that reads its own value is no line"
        );
    }

    /// A repository this crate's own tests build, rather than one under
    /// `fixtures/`: what is under test is the git plumbing, and a fixture
    /// tree with no `.git` cannot exercise it. `tempfile` is not a dependency
    /// of this crate, so each case makes and tears down its own directory
    /// under `std::env::temp_dir()`, keyed by the test name and the process
    /// id for the reason `engine/crates/cli/tests/wiring.rs` states: cargo
    /// runs the cases of one target as threads of one process. Dropping a
    /// `Repo` removes its directory, so a case that fails an assertion
    /// leaves nothing behind (#1158).
    struct Repo {
        at: PathBuf,
    }

    impl Drop for Repo {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.at);
        }
    }

    impl Repo {
        fn new(label: &str) -> Repo {
            let at = std::env::temp_dir().join(format!(
                "headwater-vcs-tests-{label}-{}",
                std::process::id()
            ));
            let _ = fs::remove_dir_all(&at);
            fs::create_dir_all(&at).expect("the repo directory is there");
            let repo = Repo { at };
            repo.git(&["init", "-q"]);
            repo.git(&["config", "user.name", "fixtures"]);
            repo.git(&["config", "user.email", "fixtures@invalid"]);
            repo
        }

        fn git(&self, args: &[&str]) -> String {
            let output = Command::new("git")
                .arg("-C")
                .arg(&self.at)
                .args(args)
                .output()
                .expect("git runs");
            assert!(
                output.status.success(),
                "git {:?} failed: {}",
                args,
                String::from_utf8_lossy(&output.stderr)
            );
            String::from_utf8_lossy(&output.stdout).trim().to_string()
        }

        fn write(&self, path: &str, text: &str) {
            let full = self.at.join(path);
            if let Some(parent) = full.parent() {
                fs::create_dir_all(parent).expect("the parent directory is there");
            }
            fs::write(full, text).expect("the file writes");
        }

        fn commit(&self, message: &str) -> String {
            self.git(&["add", "-A"]);
            self.git(&["commit", "-q", "-m", message]);
            self.git(&["rev-parse", "HEAD"])
        }

        fn out(&self, label: &str) -> Scratch {
            let out = std::env::temp_dir().join(format!(
                "headwater-vcs-tests-{label}-out-{}",
                std::process::id()
            ));
            let _ = fs::remove_dir_all(&out);
            Scratch(out)
        }
    }

    /// A directory under the temporary directory that is removed when this value
    /// is dropped, so a case that fails an assertion leaves nothing behind (#1158).
    struct Scratch(std::path::PathBuf);

    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    impl std::ops::Deref for Scratch {
        type Target = std::path::Path;
        fn deref(&self) -> &std::path::Path {
            &self.0
        }
    }

    impl AsRef<std::path::Path> for Scratch {
        fn as_ref(&self) -> &std::path::Path {
            &self.0
        }
    }

    impl AsRef<std::ffi::OsStr> for Scratch {
        fn as_ref(&self) -> &std::ffi::OsStr {
            self.0.as_os_str()
        }
    }

    fn read(path: &Path) -> String {
        fs::read_to_string(path).unwrap_or_else(|error| panic!("{}: {error}", path.display()))
    }

    /// A directory for a case that holds a tree outside every git repository,
    /// or `None`, with one line on standard error, when no candidate is one.
    ///
    /// `std::env::temp_dir()` follows `TMPDIR`, and a `TMPDIR` inside a git
    /// work tree puts that work tree above every scratch tree, so git and
    /// [`search_upward`] find it (#1192). A case does not set
    /// `GIT_CEILING_DIRECTORIES` instead, because cargo shares the process
    /// environment between the cases of one target (#1120).
    fn outside_base() -> Option<PathBuf> {
        let mut candidates = vec![std::env::temp_dir()];
        if cfg!(unix) {
            candidates.extend(["/tmp", "/var/tmp", "/dev/shm"].map(PathBuf::from));
        }
        clean_base(&candidates)
            .map_err(|refused| eprintln!("skipped, no scratch base outside git: {refused}"))
            .ok()
    }

    /// The first of `candidates` that is a directory with no `.git` entry in
    /// it or in any directory above it, canonical, or every refusal in one
    /// line.
    fn clean_base(candidates: &[PathBuf]) -> Result<PathBuf, String> {
        let mut refused = Vec::new();
        for candidate in candidates {
            let at = match candidate.canonicalize() {
                Ok(at) if at.is_dir() => at,
                Ok(_) => {
                    refused.push(format!("{} is not a directory", candidate.display()));
                    continue;
                }
                Err(error) => {
                    refused.push(format!("{}: {error}", candidate.display()));
                    continue;
                }
            };
            match at
                .ancestors()
                .map(|dir| dir.join(".git"))
                .find(|git| git.exists())
            {
                Some(git) => refused.push(format!(
                    "{} is below {}",
                    candidate.display(),
                    git.display()
                )),
                None => return Ok(at),
            }
        }
        Err(refused.join("; "))
    }

    /// What [`tracked::standing`] says of a path, from a root in a folder of
    /// the repository: tracked or not, and which `.gitignore` of the work tree
    /// decides it. A negated pattern decides it too, and a pattern of
    /// `info/exclude` does not.
    #[test]
    fn a_path_stands_as_the_index_and_the_gitignore_files_of_the_tree_say() {
        let repo = Repo::new("standing");
        let root = repo.at.join("apps/a [b]");
        repo.write("apps/a [b]/tracked.txt", "one\n");
        repo.write("apps/a [b]/loose.txt", "one\n");
        repo.write("apps/a [b]/both.top", "one\n");
        repo.git(&["add", "apps/a [b]/tracked.txt", "apps/a [b]/both.top"]);
        repo.write("apps/a [b]/sub/.gitignore", "/named.log\n!/kept.log\n");
        repo.write(".gitignore", "*.top\n");
        repo.write(".git/info/exclude", "*.clone\n");
        let paths = [
            "tracked.txt",
            "loose.txt",
            "sub/named.log",
            "sub/kept.log",
            "x.top",
            "both.top",
            "x.clone",
        ];
        let standing = tracked::standing(&root, &paths).expect("git answers");
        let answered: Vec<(bool, Option<&str>)> = standing
            .iter()
            .map(|one| (one.tracked, one.decided_by.as_deref()))
            .collect();
        let sub = Some("apps/a [b]/sub/.gitignore");
        assert_eq!(
            answered,
            [
                (true, None),
                (false, None),
                (false, sub),
                (false, sub),
                (false, Some(".gitignore")),
                (true, Some(".gitignore")),
                (false, None),
            ]
        );
        // No path matches, and git exits 1 on that answer.
        assert_eq!(
            tracked::standing(&root, &["loose.txt"]).map(|all| all.len()),
            Ok(1)
        );
    }

    /// A repository that git refuses to read is a refusal with git's reason,
    /// and a tree outside every repository is not one.
    #[test]
    fn a_git_that_does_not_answer_for_a_path_is_told_from_no_repository() {
        let repo = Repo::new("standing-refused");
        repo.write(".git/config", "[core\n");
        match tracked::standing(&repo.at, &["a"]) {
            Err(tracked::Unlisted::Refused(why)) => assert!(why.contains("config"), "{why}"),
            other => panic!("git refused, and the answer is {other:?}"),
        }
        // `ls-files` answers here and `check-ignore` alone refuses, with why.
        #[cfg(unix)]
        {
            let repo = Repo::new("standing-link");
            repo.write("real/a", "one\n");
            std::os::unix::fs::symlink("real", repo.at.join("link")).expect("the link is made");
            match tracked::standing(&repo.at, &["link/a"]) {
                Err(tracked::Unlisted::Refused(why)) => {
                    assert!(why.contains("symbolic link"), "{why}");
                }
                other => panic!("git refused, and the answer is {other:?}"),
            }
        }
        let Some(base) = outside_base() else {
            return;
        };
        let bare = Scratch(base.join(format!(
            "headwater-vcs-tests-standing-bare-{}",
            std::process::id()
        )));
        fs::create_dir_all(&bare).expect("the directory is there");
        assert_eq!(
            tracked::standing(&bare, &["a"]),
            Err(tracked::Unlisted::NotARepository)
        );
    }

    /// The scratch base is the first candidate with no `.git` entry above it.
    ///
    /// A candidate below a directory that holds `.git` is passed over and
    /// named, and the clean candidate after it is taken. Test only the
    /// candidate itself, or take the first candidate unread, and this case
    /// fails (#1192).
    #[test]
    fn the_scratch_base_passes_over_a_candidate_inside_a_git_work_tree() {
        let Some(clean) = outside_base() else {
            return;
        };
        let outer = Scratch(clean.join(format!(
            "headwater-vcs-tests-base-selection-{}",
            std::process::id()
        )));
        let _ = fs::remove_dir_all(&outer);
        fs::create_dir_all(outer.join(".git")).expect("the directory is there");
        fs::create_dir_all(outer.join("tmp")).expect("the directory is there");
        let inside = outer.join("tmp");

        let refused = clean_base(std::slice::from_ref(&inside))
            .expect_err("a candidate inside a work tree is no base");
        assert!(
            refused.contains(&outer.join(".git").display().to_string()),
            "the refusal names the `.git` entry above the candidate: {refused}"
        );
        assert_eq!(
            clean_base(&[inside, clean.clone()]),
            Ok(clean),
            "the clean candidate after it is taken"
        );

        // A candidate that is a link into a work tree is inside it. Read the
        // ancestors of the link rather than of its target, and this fails.
        #[cfg(unix)]
        {
            let link = Scratch(outer.with_extension("link"));
            let _ = std::fs::remove_file(&link.0);
            std::os::unix::fs::symlink(outer.join("tmp"), &link.0).expect("the link is made");
            assert!(
                clean_base(std::slice::from_ref(&link.0)).is_err(),
                "a link into a work tree is no base"
            );
        }

        // A candidate that holds `.git` itself is the top of a work tree. Read
        // only the directories above a candidate, and this fails.
        assert!(
            clean_base(std::slice::from_ref(&outer.0)).is_err(),
            "a candidate that holds `.git` is no base"
        );

        // A gitfile names a repository as a `.git` directory does, and a
        // worktree of a repository has one. Read only a directory, and this fails.
        std::fs::remove_dir_all(outer.join(".git")).expect("the directory goes");
        std::fs::write(outer.join(".git"), "gitdir: /elsewhere\n").expect("the gitfile writes");
        assert!(
            clean_base(&[outer.join("tmp")]).is_err(),
            "a candidate below a gitfile is no base"
        );
    }

    /// An add and a modify, held against a hand-written manifest.
    ///
    /// This is the case Done-when item 2 of #929 asks for: a known change, and
    /// a wrong `added` line or a dropped `prior` line fails it.
    #[test]
    fn a_known_add_and_modify_produces_the_hand_written_manifest() {
        let repo = Repo::new("add-and-modify");
        repo.write("a.md", "before\n");
        let base = repo.commit("base");
        repo.write("a.md", "after\n");
        repo.write("b.md", "new\n");

        let out = repo.out("add-and-modify");
        let manifest_path = produce(&repo.at, &base, &out, &[], &[]).expect("the manifest writes");
        let manifest = read(&manifest_path);
        let mut lines: Vec<&str> = manifest.lines().collect();
        lines.sort_unstable();
        let mut want = vec![FORMAT, "added\tb.md"];
        // The prior file's own name is an implementation detail (`priors`
        // counts up from 1), so this reads it back rather than hard-coding
        // `prior/1`, and confirms the bytes are the ones that stood at `base`.
        let prior_line = manifest
            .lines()
            .find(|line| line.starts_with("prior\t"))
            .expect("one prior line");
        let mut fields = prior_line.split('\t');
        assert_eq!(fields.next(), Some("prior"));
        assert_eq!(fields.next(), Some("a.md"));
        let prior_file = fields.next().expect("a third field");
        assert_eq!(fields.next(), None);
        assert_eq!(read(Path::new(prior_file)), "before\n");
        want.push(prior_line);
        want.sort_unstable();
        assert_eq!(lines, want, "{manifest}");

        let _ = fs::remove_dir_all(&out);
        let _ = fs::remove_dir_all(&repo.at);
    }

    /// A document stated as verified is one `verified` line, whether or not
    /// the change carries it, and a path a line cannot hold, or one named
    /// twice, is refused before anything is written (#1376).
    #[test]
    fn a_stated_re_verification_is_one_verified_line() {
        let repo = Repo::new("verified");
        repo.write("a.md", "before\n");
        repo.write("c.md", "still\n");
        let base = repo.commit("base");
        repo.write("a.md", "after\n");

        let out = repo.out("verified");
        let stated = ["a.md".to_string(), "c.md".to_string()];
        let manifest_path =
            produce(&repo.at, &base, &out, &stated, &[]).expect("the manifest writes");
        let manifest = read(&manifest_path);
        let verified: Vec<&str> = manifest
            .lines()
            .filter(|line| line.starts_with("verified\t"))
            .collect();
        assert_eq!(
            verified,
            vec!["verified\ta.md", "verified\tc.md"],
            "{manifest}"
        );
        assert!(
            manifest
                .lines()
                .any(|line| line.starts_with("prior\ta.md\t")),
            "{manifest}"
        );
        let _ = fs::remove_dir_all(&out);

        for refused in [
            vec!["a\tb.md".to_string()],
            vec![String::new()],
            vec!["a\nb.md".to_string()],
            vec!["a.md".to_string(), "a.md".to_string()],
        ] {
            let out = repo.out("verified-refused");
            assert!(
                produce(&repo.at, &base, &out, &refused, &[]).is_err(),
                "written: {refused:?}"
            );
            assert!(!out.join("manifest").exists(), "{refused:?}");
            let _ = fs::remove_dir_all(&out);
        }
        let _ = fs::remove_dir_all(&repo.at);
    }

    /// An edge stated as verified is one `verified\t<document>\t<target>`
    /// line, whether or not the change carries either path, and a field a
    /// line cannot hold, or an edge named twice, is refused before anything
    /// is written (#1520).
    #[test]
    fn a_stated_edge_is_one_three_field_verified_line() {
        let repo = Repo::new("verified-edge");
        repo.write("a.md", "before\n");
        let base = repo.commit("base");
        repo.write("a.md", "after\n");
        let edge = |document: &str, target: &str| (document.to_string(), target.to_string());

        let out = repo.out("verified-edge");
        let stated = [edge("a.md", "tools/run.sh"), edge("a.md", "src/**")];
        let manifest_path =
            produce(&repo.at, &base, &out, &[], &stated).expect("the manifest writes");
        let manifest = read(&manifest_path);
        let verified: Vec<&str> = manifest
            .lines()
            .filter(|line| line.starts_with("verified\t"))
            .collect();
        assert_eq!(
            verified,
            vec!["verified\ta.md\ttools/run.sh", "verified\ta.md\tsrc/**"],
            "{manifest}"
        );
        let _ = fs::remove_dir_all(&out);

        for refused in [
            vec![edge("a.md", "a\tb.sh")],
            vec![edge("a\tb.md", "b.sh")],
            vec![edge("a.md", "")],
            vec![edge("", "b.sh")],
            vec![edge("a.md", "a\nb.sh")],
            vec![edge("a.md", "b.sh"), edge("a.md", "b.sh")],
        ] {
            let out = repo.out("verified-edge-refused");
            assert!(
                produce(&repo.at, &base, &out, &[], &refused).is_err(),
                "written: {refused:?}"
            );
            assert!(!out.join("manifest").exists(), "{refused:?}");
            let _ = fs::remove_dir_all(&out);
        }
        let _ = fs::remove_dir_all(&repo.at);
    }

    /// A base revision this clone does not hold is refused, not skipped.
    #[test]
    fn a_base_revision_this_repository_does_not_hold_is_refused() {
        let repo = Repo::new("missing-base");
        repo.write("a.md", "x\n");
        repo.commit("base");
        let out = repo.out("missing-base");
        let error = produce(
            &repo.at,
            "0000000000000000000000000000000000000000",
            &out,
            &[],
            &[],
        )
        .unwrap_err();
        assert!(error.contains("does not hold"), "{error}");
        let _ = fs::remove_dir_all(&out);
        let _ = fs::remove_dir_all(&repo.at);
    }

    /// #2614: a base that holds a commit the tree does not have is refused, and
    /// the message names the merge base. A diff against such a base shows the
    /// base's own changes in reverse. From the merge base, the manifest names
    /// what the tree changed and nothing that only the base changed.
    #[test]
    fn a_base_that_diverged_from_the_tree_is_refused_with_the_merge_base_named() {
        let repo = Repo::new("diverged-base");
        repo.write("a.md", "a\n");
        repo.write("b.md", "b\n");
        let fork = repo.commit("the fork point");
        repo.git(&["checkout", "-q", "-b", "ahead"]);
        fs::remove_file(repo.at.join("a.md")).expect("it is removed");
        repo.write("b.md", "b, on the base\n");
        repo.commit("the base's own change");
        repo.git(&["checkout", "-q", "-b", "tree", &fork]);
        repo.write("c.md", "c\n");
        repo.commit("the tree's own change");

        let refused = repo.out("diverged-base");
        let error = produce(&repo.at, "ahead", &refused, &[], &[]).unwrap_err();
        assert!(
            error.contains("`ahead` is not an ancestor of `HEAD`"),
            "{error}"
        );
        assert!(error.contains(&fork), "{error}");
        assert!(!refused.0.exists(), "a refusal wrote into the directory");

        // A commit gate leaves untracked files out, and the base it passes is
        // held to the same condition.
        let error = produce_flat(&repo.at, "ahead", &refused, &[], &[], true).unwrap_err();
        assert!(error.contains(&fork), "--tracked-only: {error}");
        assert!(!refused.0.exists(), "a refusal wrote into the directory");

        let out = repo.out("diverged-base-merge-base");
        let manifest = produce(&repo.at, &fork, &out, &[], &[]).expect("it writes");
        assert_eq!(
            fs::read_to_string(manifest).expect("it reads"),
            "headwater change 1\nadded\tc.md\n"
        );
    }

    /// Where two whole histories share no commit, the refusal says that git
    /// found no merge base, says that the clone is not the shallow one that
    /// answers the same way, and prints no empty revision.
    #[test]
    fn a_base_with_no_merge_base_is_refused_without_naming_one() {
        let repo = Repo::new("unrelated-base");
        repo.write("a.md", "a\n");
        let base = repo.commit("one history");
        repo.git(&["checkout", "-q", "--orphan", "other"]);
        repo.write("b.md", "b\n");
        repo.commit("a second history");

        let out = repo.out("unrelated-base");
        let error = produce(&repo.at, &base, &out, &[], &[]).unwrap_err();
        assert!(error.contains("no merge base"), "{error}");
        assert!(error.contains("shallow clone"), "{error}");
        assert!(!error.contains("is not an ancestor"), "{error}");
        assert!(!error.contains("``"), "an empty revision: {error}");
        assert!(!out.0.exists(), "a refusal wrote into the directory");
    }

    /// A shallow clone can hold a true ancestor of `HEAD` and an older common
    /// commit, and not the link between the ancestor and `HEAD`. `git
    /// merge-base` then names the older commit, and a manifest measured from
    /// it would name the base's own change. So the refusal names no commit to
    /// pass and does not state that the base is no ancestor. With the whole
    /// history, the same base is accepted.
    #[test]
    fn a_shallow_clone_that_cannot_show_ancestry_names_no_merge_base() {
        let origin = Repo::new("shallow-origin");
        origin.git(&["checkout", "-q", "-b", "trunk"]);
        origin.write("a.md", "a\n");
        let older = origin.commit("the older common commit");
        origin.write("doc.md", "doc\n");
        let base = origin.commit("the base's own change");
        for step in ["one", "two", "three"] {
            origin.write("a.md", step);
            origin.commit(step);
        }
        origin.git(&["checkout", "-q", "-b", "side", &older]);
        origin.write("side.md", "side\n");
        origin.commit("side");
        origin.git(&["checkout", "-q", "trunk"]);
        origin.git(&["merge", "-q", "--no-edit", "side"]);
        origin.git(&["config", "uploadpack.allowAnySHA1InWant", "true"]);

        let clone = Repo::new("shallow-clone");
        let url = format!("file://{}", origin.at.display());
        clone.git(&["fetch", "-q", "--depth", "3", &url, "trunk"]);
        clone.git(&["checkout", "-q", "-b", "trunk", "FETCH_HEAD"]);
        clone.git(&["fetch", "-q", "--depth", "2", &url, &base]);
        // The premise: git answers with the older commit, and not with the base.
        assert_eq!(clone.git(&["merge-base", &base, "HEAD"]), older);

        let refused = clone.out("shallow-clone");
        let error = produce(&clone.at, &base, &refused, &[], &[]).unwrap_err();
        assert!(error.contains("shallow"), "{error}");
        assert!(!error.contains(&older), "it names a false base: {error}");
        assert!(!error.contains("is not an ancestor"), "{error}");
        assert!(!refused.0.exists(), "a refusal wrote into the directory");

        // An ancestor that the shallow clone does show is still a base.
        let shown = clone.out("shallow-clone-head");
        produce(&clone.at, "HEAD", &shown, &[], &[]).expect("HEAD is a base");

        clone.git(&["fetch", "-q", "--unshallow", &url, "trunk"]);
        let out = clone.out("shallow-clone-whole");
        let manifest = produce(&clone.at, &base, &out, &[], &[]).expect("it writes");
        let written = fs::read_to_string(manifest).expect("it reads");
        assert!(written.contains("added\tside.md\n"), "{written}");
        assert!(!written.contains("doc.md"), "{written}");
    }

    /// Where git cannot answer the ancestry question, the refusal carries
    /// git's own words, and it is read neither as an ancestor nor as a base
    /// that diverged. A `HEAD` with no commit is the case git exits 128 on.
    #[test]
    fn an_ancestry_question_git_cannot_answer_is_refused_in_its_words() {
        let repo = Repo::new("unborn-head");
        repo.write("a.md", "a\n");
        let base = repo.commit("base");
        repo.git(&["checkout", "-q", "--orphan", "unborn"]);

        let out = repo.out("unborn-head");
        let error = produce(&repo.at, &base, &out, &[], &[]).unwrap_err();
        assert!(error.contains("fatal:"), "{error}");
        assert!(!error.contains("is not an ancestor"), "{error}");
        assert!(!error.contains("no merge base"), "{error}");
        assert!(!out.0.exists(), "a refusal wrote into the directory");
    }

    /// An ancestor older than `HEAD` is a base, and so is a tag onto one.
    #[test]
    fn an_older_ancestor_and_a_tag_onto_it_are_bases() {
        let repo = Repo::new("older-ancestor");
        repo.write("a.md", "a\n");
        let base = repo.commit("base");
        repo.git(&["tag", "-a", "marked", "-m", "marked"]);
        repo.write("b.md", "b\n");
        repo.commit("second");
        repo.write("c.md", "c\n");
        repo.commit("third");

        for (base, label) in [(base.as_str(), "older-sha"), ("marked", "older-tag")] {
            let out = repo.out(label);
            let manifest = produce(&repo.at, base, &out, &[], &[]).expect("it writes");
            assert_eq!(
                fs::read_to_string(manifest).expect("it reads"),
                "headwater change 1\nadded\tb.md\nadded\tc.md\n",
                "{label}"
            );
        }
    }

    /// A path a manifest line cannot carry is refused before anything is
    /// written, the same way the shell script refused it.
    // Windows refuses a tab in a file name, so the path this case refuses cannot be made.
    #[cfg(unix)]
    #[test]
    fn a_path_holding_a_tab_is_refused() {
        let repo = Repo::new("tab-path");
        repo.write("a.md", "x\n");
        let base = repo.commit("base");
        repo.write("a\tb.md", "y\n");
        let out = repo.out("tab-path");
        let error = produce(&repo.at, &base, &out, &[], &[]).unwrap_err();
        assert!(error.contains("holds a tab"), "{error}");
        let _ = fs::remove_dir_all(&out);
        let _ = fs::remove_dir_all(&repo.at);
    }

    /// A deleted document is named as a `prior` line, on the terms
    /// `headwater_check::change` documents: a departure and a `prior` line for
    /// an edit are one grammar, and content is what tells them apart later.
    #[test]
    fn a_deleted_document_is_named_with_its_prior_version() {
        let repo = Repo::new("deleted");
        repo.write("gone.md", "was here\n");
        let base = repo.commit("base");
        fs::remove_file(repo.at.join("gone.md")).expect("the file removes");
        let out = repo.out("deleted");
        let manifest_path = produce(&repo.at, &base, &out, &[], &[]).expect("the manifest writes");
        let manifest = read(&manifest_path);
        let prior_line = manifest
            .lines()
            .find(|line| line.starts_with("prior\tgone.md\t"))
            .unwrap_or_else(|| panic!("a prior line naming gone.md:\n{manifest}"));
        let file = prior_line.rsplit('\t').next().expect("a file field");
        assert_eq!(read(Path::new(file)), "was here\n");
        let _ = fs::remove_dir_all(&out);
        let _ = fs::remove_dir_all(&repo.at);
    }

    /// A rename is one document at a new path, and its prior version is read
    /// from the old one.
    #[test]
    fn a_rename_is_named_at_its_new_path_with_the_old_path_as_the_prior_source() {
        let repo = Repo::new("renamed");
        repo.write("old.md", "text that survives the move\n");
        let base = repo.commit("base");
        repo.git(&["mv", "old.md", "new.md"]);
        let out = repo.out("renamed");
        let manifest_path = produce(&repo.at, &base, &out, &[], &[]).expect("the manifest writes");
        let manifest = read(&manifest_path);
        let prior_line = manifest
            .lines()
            .find(|line| line.starts_with("prior\tnew.md\t"))
            .unwrap_or_else(|| panic!("a prior line naming new.md:\n{manifest}"));
        assert!(
            !manifest.contains("old.md"),
            "the old path is not itself a named entry:\n{manifest}"
        );
        let file = prior_line.rsplit('\t').next().expect("a file field");
        assert_eq!(read(Path::new(file)), "text that survives the move\n");
        let _ = fs::remove_dir_all(&out);
        let _ = fs::remove_dir_all(&repo.at);
    }

    /// A commit gate leaves an untracked file out, because the commit does
    /// not carry it, and still names a new file that is staged (#1573).
    #[test]
    fn a_gate_that_leaves_untracked_files_out_still_names_a_staged_add() {
        let repo = Repo::new("untracked-left");
        repo.write("a.md", "x\n");
        let base = repo.commit("base");
        repo.write("scratch.sh", "y\n");
        repo.write("staged.sh", "z\n");
        repo.git(&["add", "staged.sh"]);
        let out = repo.out("untracked-left");
        let manifest_path = produce_with(&repo.at, &base, &out, &[], &[], Untracked::Left)
            .expect("the manifest writes");
        let manifest = read(&manifest_path);
        assert!(manifest.contains("added\tstaged.sh\n"), "{manifest}");
        assert!(!manifest.contains("scratch.sh"), "{manifest}");
        let _ = fs::remove_dir_all(&out);
        let _ = fs::remove_dir_all(&repo.at);
    }

    /// An untracked file — one `git diff` never reports — still reaches the
    /// manifest as added.
    #[test]
    fn an_untracked_file_is_named_as_added() {
        let repo = Repo::new("untracked");
        repo.write("a.md", "x\n");
        let base = repo.commit("base");
        repo.write("new-and-untracked.md", "y\n");
        let out = repo.out("untracked");
        let manifest_path = produce(&repo.at, &base, &out, &[], &[]).expect("the manifest writes");
        let manifest = read(&manifest_path);
        assert!(
            manifest.contains("added\tnew-and-untracked.md\n"),
            "{manifest}"
        );
        let _ = fs::remove_dir_all(&out);
        let _ = fs::remove_dir_all(&repo.at);
    }

    /// A tree that moved nothing since `base` is a change that names nothing:
    /// the manifest holds the header alone.
    #[test]
    fn a_tree_that_moved_nothing_names_nothing() {
        let repo = Repo::new("no-change");
        repo.write("a.md", "x\n");
        let base = repo.commit("base");
        let out = repo.out("no-change");
        let manifest_path = produce(&repo.at, &base, &out, &[], &[]).expect("the manifest writes");
        assert_eq!(read(&manifest_path), format!("{FORMAT}\n"));
        let _ = fs::remove_dir_all(&out);
        let _ = fs::remove_dir_all(&repo.at);
    }

    /// A whole ignored directory collapses to one entry ending in `/`, and an
    /// individually ignored file, not itself a whole directory, is named on
    /// its own.
    #[test]
    fn a_whole_ignored_directory_collapses_and_a_single_ignored_file_stands_alone() {
        let repo = Repo::new("ignored");
        repo.write(".gitignore", "build/\nnotes.local.md\n");
        repo.write("a.md", "x\n");
        repo.commit("base");
        repo.write("build/output.txt", "generated\n");
        repo.write("build/nested/deep.txt", "generated too\n");
        repo.write("notes.local.md", "scratch\n");

        let mut found = ignored(&repo.at);
        found.sort();
        assert_eq!(
            found,
            vec!["build/".to_string(), "notes.local.md".to_string()]
        );
        let _ = fs::remove_dir_all(&repo.at);
    }

    /// Git's answer for each path, in the order asked, with a nested file
    /// winning over the root and a driver name passed through as git prints it.
    #[test]
    fn merge_attributes_are_git_answers_in_the_order_asked() {
        let repo = Repo::new("merge-attributes");
        repo.write(
            ".gitattributes",
            "a.md merge=headwater-regenerate\nsub/b.md merge=headwater-regenerate\n",
        );
        repo.write("sub/.gitattributes", "b.md -merge\nc.md merge=ours\n");
        let paths: Vec<String> = ["sub/c.md", "a.md", "sub/b.md", "none.md"]
            .iter()
            .map(|path| path.to_string())
            .collect();
        let answers = merge_attributes(&repo.at, &paths)
            .expect("a repository")
            .expect("git answers");
        assert_eq!(
            answers,
            vec![
                ("sub/c.md".to_string(), "ours".to_string()),
                ("a.md".to_string(), "headwater-regenerate".to_string()),
                ("sub/b.md".to_string(), "unset".to_string()),
                ("none.md".to_string(), "unspecified".to_string()),
            ]
        );
        let _ = fs::remove_dir_all(&repo.at);
    }

    /// Inside a repository, a path git rejects is a refusal that names
    /// itself, and never reads as "no repository".
    #[test]
    fn merge_attributes_names_a_refusal_inside_a_repository() {
        let repo = Repo::new("merge-attributes-refused");
        repo.write(".gitattributes", "a.md merge=union\n");
        let paths = vec!["a.md".to_string(), "../outside.md".to_string()];
        let refusal = merge_attributes(&repo.at, &paths)
            .expect("a repository")
            .expect_err("git refuses a path outside the work tree");
        assert!(refusal.contains("outside"), "{refusal}");
        let _ = fs::remove_dir_all(&repo.at);
    }

    /// A tree git does not see has no git answer, and the caller reads it
    /// some other way.
    #[test]
    fn merge_attributes_outside_a_repository_is_none() {
        let Some(base) = outside_base() else {
            return;
        };
        let at = Scratch(base.join(format!(
            "headwater-vcs-tests-attributes-no-repository-{}",
            std::process::id()
        )));
        let _ = fs::remove_dir_all(&at);
        fs::create_dir_all(&at).expect("the directory is there");
        fs::write(at.join(".gitattributes"), "a.md merge=union\n").expect("the file writes");
        assert_eq!(merge_attributes(&at, &["a.md".to_string()]), None);
        let _ = fs::remove_dir_all(&at);
    }

    /// Where git cannot answer, the search upward stops where git's own does.
    ///
    /// A gitfile and a `.git` directory shaped as a repository are found from
    /// a directory below them. An empty `.git` directory is passed over, a
    /// `.git` file that is not a gitfile ends the search with nothing, and a
    /// ceiling directory is not entered.
    #[test]
    fn the_search_upward_finds_a_repository_where_git_would() {
        let Some(base) = outside_base() else {
            return;
        };
        let at = Scratch(base.join(format!(
            "headwater-vcs-tests-git-entry-{}",
            std::process::id()
        )));
        let _ = fs::remove_dir_all(&at);
        for dir in [
            "worktree/sub",
            "repo/sub",
            "empty/sub",
            "plain/sub",
            "ceiling/sub",
        ] {
            fs::create_dir_all(at.join(dir)).expect("the directories are there");
        }
        let found = |dir: &str| search_upward(&at.join(dir), &[], false, &device_of);

        assert!(!found("worktree/sub"));
        fs::write(at.join("worktree/.git"), "gitdir: /elsewhere\n").expect("the file writes");
        assert!(
            found("worktree/sub"),
            "a gitfile names a repository, even a pruned one"
        );

        for part in ["repo/.git/objects", "repo/.git/refs"] {
            fs::create_dir_all(at.join(part)).expect("the directory is there");
        }
        fs::write(at.join("repo/.git/HEAD"), "ref: refs/heads/main\n").expect("the file writes");
        assert!(
            found("repo/sub"),
            "a `.git` directory shaped as a repository is one"
        );

        fs::create_dir_all(at.join("empty/.git")).expect("the directory is there");
        assert!(
            !found("empty/sub"),
            "an empty `.git` directory is not a repository"
        );

        fs::write(at.join("plain/.git"), "hello\n").expect("the file writes");
        assert!(
            !found("plain/sub"),
            "a `.git` file that is not a gitfile ends the search"
        );

        fs::write(at.join("ceiling/.git"), "gitdir: /elsewhere\n").expect("the file writes");
        let ceiling = at
            .join("ceiling")
            .canonicalize()
            .expect("the directory is there");
        assert!(
            !search_upward(
                &at.join("ceiling/sub"),
                std::slice::from_ref(&ceiling),
                false,
                &device_of
            ),
            "the search does not go up into a ceiling directory"
        );
        assert!(
            search_upward(&ceiling, std::slice::from_ref(&ceiling), false, &device_of),
            "a ceiling directory that is the root itself is still read"
        );
        let _ = fs::remove_dir_all(&at);
    }

    /// A `.git` directory with `objects`, `refs` and a `HEAD` that is not a
    /// reference counts as a repository, on purpose.
    ///
    /// Git reads that directory as no repository. The verb refuses it anyway,
    /// because a corrupt repository that is refused is safer than one that is
    /// read in silence as a tree with no attributes but the root file (ruled
    /// on #1115, 2026-09-25). Test the contents of `HEAD`, and this case fails.
    #[test]
    fn a_repository_shaped_git_directory_with_a_corrupt_head_is_refused_on_purpose() {
        let at = Scratch(std::env::temp_dir().join(format!(
            "headwater-vcs-tests-corrupt-head-{}",
            std::process::id()
        )));
        let _ = fs::remove_dir_all(&at);
        for part in ["sub", ".git/objects", ".git/refs"] {
            fs::create_dir_all(at.join(part)).expect("the directory is there");
        }
        fs::write(at.join(".git/HEAD"), "not a reference\n").expect("the file writes");
        assert!(search_upward(&at.join("sub"), &[], false, &device_of));
        let _ = fs::remove_dir_all(&at);
    }

    /// The search stops at a filesystem boundary, and crosses it only where
    /// `GIT_DISCOVERY_ACROSS_FILESYSTEM` is true.
    ///
    /// No test can mount a filesystem, so the device lookup is a stand-in that
    /// puts `inner` on one device and everything above it on another. Drop the
    /// boundary check, and the first assertion fails.
    #[test]
    fn the_search_upward_stops_at_a_filesystem_boundary() {
        let at = Scratch(std::env::temp_dir().join(format!(
            "headwater-vcs-tests-boundary-{}",
            std::process::id()
        )));
        let _ = fs::remove_dir_all(&at);
        fs::create_dir_all(at.join("inner/sub")).expect("the directories are there");
        fs::write(at.join(".git"), "gitdir: /elsewhere\n").expect("the file writes");
        let inner = at
            .join("inner")
            .canonicalize()
            .expect("the directory is there");
        let device = |dir: &Path| Some(if dir.starts_with(&inner) { 2 } else { 1 });
        assert!(
            !search_upward(&inner.join("sub"), &[], false, &device),
            "the repository above the boundary is not reached"
        );
        assert!(
            search_upward(&inner.join("sub"), &[], true, &device),
            "across the boundary, the repository above it is found"
        );
        let _ = fs::remove_dir_all(&at);
    }

    /// `GIT_DISCOVERY_ACROSS_FILESYSTEM` is read as git reads a boolean.
    ///
    /// Git takes `true`, `yes` and `on` in any case, `false`, `no`, `off` and
    /// the empty value as false, and otherwise an integer, with an optional
    /// `k`, `m` or `g` unit, that is true where it is not zero.
    #[test]
    fn a_boolean_is_read_as_git_reads_one() {
        for value in [
            "1", "2", "-1", "true", "TRUE", "Yes", "on", "0x10", "010", "1k", " 3",
        ] {
            assert!(crosses_filesystems(value), "git reads {value:?} as true");
        }
        for value in ["0", "00", "0x0", "0k", "false", "No", "OFF", ""] {
            assert!(!crosses_filesystems(value), "git reads {value:?} as false");
        }
    }

    /// A value that git refuses as a bad boolean crosses the boundary.
    ///
    /// Git does not run with such a value, so it says nothing about a
    /// repository. The search then crosses, which can only find more, and a
    /// repository found is refused: the same choice as a corrupt `HEAD`
    /// (ruled on #1115, 2026-09-25). The values are malformed or outside the
    /// range of git's 32-bit `int`, after a `k`, `m` or `g` unit.
    #[test]
    fn a_value_git_refuses_crosses_the_boundary() {
        for value in [
            "08",
            "garbage",
            "1 ",
            "+-1",
            "0x",
            "2147483648",
            "2g",
            "-2147483649",
            "9223372036854775807",
            "99999999999999999999999999999999999999999",
        ] {
            assert!(
                crosses_filesystems(value),
                "git refuses {value:?}, and the search crosses"
            );
            assert_eq!(git_bool(value), None, "git refuses {value:?}");
        }
        // The edges of git's `int`, which git accepts.
        for value in ["2147483647", "-2147483648", "1g", "2047m", "0x7fffffff"] {
            assert_eq!(git_bool(value), Some(true), "git accepts {value:?}");
        }
    }

    /// A value that is not UTF-8 crosses the boundary (#1120).
    ///
    /// Every value git accepts as a boolean is ASCII, so git refuses a value
    /// that is not UTF-8, and the search crosses as it does for every other
    /// value git refuses. An unset variable and `0` still do not cross, so
    /// the answer is not "always cross".
    #[cfg(unix)]
    #[test]
    fn a_value_that_is_not_utf8_crosses_the_boundary() {
        use std::os::unix::ffi::OsStrExt;
        for bytes in [&b"\xff"[..], &b"1\xff"[..]] {
            assert!(
                crosses_filesystems_os(Some(OsStr::from_bytes(bytes))),
                "git refuses {bytes:?}, and the search crosses"
            );
        }
        assert!(!crosses_filesystems_os(None), "unset does not cross");
        assert!(
            !crosses_filesystems_os(Some(OsStr::new("0"))),
            "git reads \"0\" as false"
        );
        assert!(
            crosses_filesystems_os(Some(OsStr::new("1"))),
            "git reads \"1\" as true"
        );
    }

    /// The search that ships reads `GIT_DISCOVERY_ACROSS_FILESYSTEM` as the
    /// process holds it, and a value that is not UTF-8 crosses (#1120).
    ///
    /// This drives [`finds_a_repository_in`], the body of the verb's search,
    /// with the environment passed in and a stand-in boundary, as
    /// `the_search_upward_stops_at_a_filesystem_boundary` places one. Read
    /// the variable with `std::env::var`, or drop the value that is not
    /// UTF-8 anywhere on the way to the search, and the first assertion
    /// fails. Unset, the repository above the boundary is not reached.
    #[cfg(unix)]
    #[test]
    fn the_search_crosses_for_a_value_that_is_not_utf8() {
        use std::os::unix::ffi::OsStrExt;
        let at = Scratch(std::env::temp_dir().join(format!(
            "headwater-vcs-tests-boundary-not-utf8-{}",
            std::process::id()
        )));
        let _ = fs::remove_dir_all(&at);
        fs::create_dir_all(at.join("inner/sub")).expect("the directories are there");
        fs::write(at.join(".git"), "gitdir: /elsewhere\n").expect("the file writes");
        let inner = at
            .join("inner")
            .canonicalize()
            .expect("the directory is there");
        let device = |dir: &Path| Some(if dir.starts_with(&inner) { 2 } else { 1 });
        for bytes in [&b"\xff"[..], &b"1\xff"[..]] {
            let env = |name: &str| {
                (name == "GIT_DISCOVERY_ACROSS_FILESYSTEM")
                    .then(|| OsStr::from_bytes(bytes).to_os_string())
            };
            assert!(
                finds_a_repository_in(&inner.join("sub"), &env, &device),
                "git refuses {bytes:?}, and the search crosses to the repository"
            );
        }
        assert!(
            !finds_a_repository_in(&inner.join("sub"), &|_| None, &device),
            "unset, the repository above the boundary is not reached"
        );
        let _ = fs::remove_dir_all(&at);
    }

    /// A tree with no `.git` at all — the shape this crate's own tests build
    /// for every other case above, before `Repo::new` runs `git init` — reads
    /// as nothing ignored rather than failing, the same posture [`untracked`]
    /// takes for the same reason.
    #[test]
    fn a_tree_with_no_git_repository_reports_nothing_ignored() {
        let Some(base) = outside_base() else {
            return;
        };
        let at = Scratch(base.join(format!(
            "headwater-vcs-tests-no-repository-{}",
            std::process::id()
        )));
        let _ = fs::remove_dir_all(&at);
        fs::create_dir_all(&at).expect("the directory is there");
        fs::write(at.join("a.md"), "x\n").expect("the file writes");
        assert_eq!(ignored(&at), Vec::<String>::new());
        let _ = fs::remove_dir_all(&at);
    }
}
