// SPDX-License-Identifier: Apache-2.0
//! The marked files in the directories an agent harness loads rules from.
//!
//! [HW-DR-0115](../../../../docs/decisions/0115-an-agent-rules-file-is-a-budgeted-pointer-at-the-copilot-instructions-path.md)
//! fixes the output of an `agent_rules` projection at
//! `.github/instructions/{name}.instructions.md`, and
//! [HW-DR-0124](../../../../docs/decisions/0124-a-claude-code-rule-file-is-the-agent-rules-pointer-under-claude-rules-with-a-translated-paths-list.md)
//! adds `.claude/rules/{name}.md`. Both are outside the corpus root. When the
//! declaration that wrote such a file is removed, nothing on disk
//! names the directory any more, and the harness keeps loading the leftover. So
//! the census reads the marked files of each directory in [`RULE_DIRECTORIES`]
//! as well, and the orphan rule of the generator reads this list beside the rows
//! (#2091).
//!
//! These files are **not census rows**, for the reason [`crate::outside`]
//! gives: a row is a member of the denominator every coverage guarantee is
//! computed over. An unmarked file is authored, and it is not kept. A symlink is
//! not followed, in either direction, as [`crate::outside`] refuses one.
//!
//! # A file in each directory
//!
//! [HW-DR-0140](../../../../docs/decisions/0140-a-codex-agents-md-is-the-agent-rules-pointer-in-each-governed-directory-and-yields-to-a-hand-written-one.md)
//! adds a third form: one [`DIRECTORY_FILE`] in each directory that a source
//! governs, which Codex reads by the working directory of a session. Such a
//! file can be in any directory of the work tree, so [`directory_files`] walks
//! the whole tree from the base, outside the corpus roots, and keeps each
//! marked regular file with that name. The walk skips `.git`, every
//! subdirectory that holds a consumer declaration of its own, and every path
//! its caller names. A marked file with any other name elsewhere outside the
//! root is not read, because no harness loads it.
//!
//! That walk costs one listing for each directory of the tree, and only the
//! orphan rule reads its answer. So [`take`], which every census runs, does
//! not run it. A verb that reports orphans asks for it, and `headwater check`
//! does not (#2524).
//!
//! # Roots in subfolders
//!
//! A corpus root below the top level of its work tree writes its rule files at
//! that top level, under `<rule dir>/<prefix>` (HW-DR-0128). [`nested`] reads
//! the marked files there for such a root, and [`take`] still reads the root's
//! own rule directories, so a file an earlier engine wrote under the root is an
//! orphan rather than a leftover. A scan skips a subdirectory `<rule dir>/<p>`
//! wherever `<p>` holds a consumer declaration of its own, because those files
//! are another root's, and that root reports them.

use crate::walk::Corpus;
use std::path::Path;

/// The directories an agent harness loads glob-scoped rule files from,
/// relative to the repository root: GitHub Copilot's and Claude Code's.
pub const RULE_DIRECTORIES: &[&str] = &[".github/instructions", ".claude/rules"];

/// The file name Codex reads in each directory from the project root down to
/// the working directory of a session, which an `agent_rules` output of
/// `{dir}/AGENTS.md` writes (HW-DR-0140).
pub const DIRECTORY_FILE: &str = "AGENTS.md";

/// The consumer declaration, relative to a root, whose presence makes a
/// directory a root of its own. The resolver names the same path, and a test
/// of this module holds the two equal, because this crate does not depend on
/// the resolver.
const CONSUMER: &str = ".headwater/taxonomy.yml";

/// One marked file in a rule directory, outside the corpus root.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MarkedOutside {
    /// Relative to the repository root, with `/` separators.
    pub path: String,
    /// The kind the marker names, when it names one.
    pub projection: Option<String>,
}

/// Every marked file under [`RULE_DIRECTORIES`] that is outside the corpus
/// root, in path order. A directory that does not exist gives nothing.
pub fn take(corpus: &Corpus) -> Vec<MarkedOutside> {
    let mut found = Vec::new();
    for directory in RULE_DIRECTORIES {
        if within_root(&corpus.roots, directory) {
            continue;
        }
        let scan = Scan {
            top: &corpus.base,
            directory,
            roots: &corpus.roots,
        };
        scan.visit(directory, &mut found);
    }
    found.sort_by(|a, b| a.path.cmp(&b.path));
    found.dedup_by(|a, b| a.path == b.path);
    found
}

/// Every marked regular [`DIRECTORY_FILE`] in the work tree at the base of
/// `corpus`, outside the corpus roots, in path order (HW-DR-0140). `.git` is
/// skipped, and so is a subdirectory that holds a consumer declaration,
/// because its files are another root's. A symlink is neither followed nor
/// kept.
///
/// `skipped` answers for a path relative to the base, a directory or a file.
/// The walk does not list a directory that it skips, so a large tree that git
/// ignores costs one question and no read.
pub fn directory_files(corpus: &Corpus, skipped: &dyn Fn(&str) -> bool) -> Vec<MarkedOutside> {
    let mut found = Vec::new();
    descend(&corpus.base, "", &corpus.roots, skipped, &mut found);
    found.sort_by(|a, b| a.path.cmp(&b.path));
    found
}

/// The files of [`directory_files`] at or below `relative`.
fn descend(
    top: &Path,
    relative: &str,
    roots: &[String],
    skipped: &dyn Fn(&str) -> bool,
    found: &mut Vec<MarkedOutside>,
) {
    let Ok(entries) = std::fs::read_dir(top.join(relative)) else {
        return;
    };
    for entry in entries.flatten() {
        let Some(name) = entry.file_name().to_str().map(str::to_string) else {
            continue;
        };
        let path = match relative.is_empty() {
            true => name.clone(),
            false => format!("{relative}/{name}"),
        };
        if name == ".git" || within_root(roots, &path) {
            continue;
        }
        // `DirEntry::metadata` does not follow a symlink, so a link is neither
        // a directory nor a regular file here.
        let Ok(metadata) = entry.metadata() else {
            continue;
        };
        if metadata.is_dir() {
            if !skipped(&path) && !top.join(&path).join(CONSUMER).is_file() {
                descend(top, &path, roots, skipped, found);
            }
            continue;
        }
        if !metadata.is_file() || name != DIRECTORY_FILE || skipped(&path) {
            continue;
        }
        let Ok(text) = std::fs::read_to_string(entry.path()) else {
            continue;
        };
        if headwater_mark::carries_marker(&path, &text) {
            found.push(MarkedOutside {
                projection: headwater_mark::kind_named(&path, &text),
                path,
            });
        }
    }
}

/// Every marked file under `<rule dir>/<prefix>` at the top level of the work
/// tree, for a root at `base` whose `git rev-parse --show-prefix` is
/// `prefix`, in path order (HW-DR-0128). Each path is relative to `base`, so
/// it opens with one `../` for each directory of the prefix, which is the path
/// the generator's plan gives the same file. Empty for an empty prefix,
/// because [`take`] already reads the rule directories of a root at the top
/// level.
pub fn nested(base: &Path, prefix: &str) -> Vec<MarkedOutside> {
    let depth = prefix.split('/').filter(|part| !part.is_empty()).count();
    if depth == 0 {
        return Vec::new();
    }
    let above = "../".repeat(depth);
    let top = base.join(&above);
    let own = prefix.trim_end_matches('/');
    let mut found = Vec::new();
    for directory in RULE_DIRECTORIES {
        let scan = Scan {
            top: &top,
            directory,
            roots: &[],
        };
        scan.visit(&format!("{directory}/{own}"), &mut found);
    }
    for marked in &mut found {
        marked.path = format!("{above}{}", marked.path);
    }
    found.sort_by(|a, b| a.path.cmp(&b.path));
    found.dedup_by(|a, b| a.path == b.path);
    found
}

/// Whether `path`, relative to the repository root, is under a corpus root.
fn within_root(roots: &[String], path: &str) -> bool {
    roots.iter().any(|root| {
        root.is_empty() || root == "." || path == root || path.starts_with(&format!("{root}/"))
    })
}

/// One walk of one rule directory, from the directory `top` that it and every
/// path it reports are relative to.
struct Scan<'a> {
    top: &'a Path,
    /// The rule directory, such as `.github/instructions`.
    directory: &'a str,
    /// The corpus roots relative to `top`, whose files are census rows.
    roots: &'a [String],
}

impl Scan<'_> {
    /// Whether `path`, a subdirectory of the rule directory, is another
    /// root's: `<rule dir>/<p>` where `<p>` holds a consumer declaration.
    fn another_root(&self, path: &str) -> bool {
        path.strip_prefix(self.directory)
            .and_then(|rest| rest.strip_prefix('/'))
            .is_some_and(|sub| self.top.join(sub).join(CONSUMER).is_file())
    }

    fn visit(&self, relative: &str, found: &mut Vec<MarkedOutside>) {
        let Ok(entries) = std::fs::read_dir(self.top.join(relative)) else {
            return;
        };
        for entry in entries.flatten() {
            let Some(name) = entry.file_name().to_str().map(str::to_string) else {
                continue;
            };
            let path = format!("{relative}/{name}");
            if within_root(self.roots, &path) {
                continue;
            }
            // Neither call follows a symlink, so a link is neither a directory
            // nor a regular file here and is skipped.
            let Ok(metadata) = entry.metadata() else {
                continue;
            };
            if metadata.is_dir() {
                if !self.another_root(&path) {
                    self.visit(&path, found);
                }
                continue;
            }
            self.keep(&entry, path, &metadata, found);
        }
    }

    fn keep(
        &self,
        entry: &std::fs::DirEntry,
        path: String,
        metadata: &std::fs::Metadata,
        found: &mut Vec<MarkedOutside>,
    ) {
        if !metadata.is_file() || !headwater_mark::marks_format(&path) {
            return;
        }
        let Ok(text) = std::fs::read_to_string(entry.path()) else {
            return;
        };
        if headwater_mark::carries_marker(&path, &text) {
            found.push(MarkedOutside {
                projection: headwater_mark::kind_named(&path, &text),
                path,
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Scratch(std::path::PathBuf);

    impl Scratch {
        fn new(label: &str) -> Self {
            let path = std::env::temp_dir().join(format!(
                "hw-harness-{label}-{}-{:?}",
                std::process::id(),
                std::thread::current().id()
            ));
            let _ = std::fs::remove_dir_all(&path);
            std::fs::create_dir_all(&path).expect("the scratch directory is made");
            Self(path)
        }

        fn write(&self, relative: &str, text: &str) {
            let path = self.0.join(relative);
            std::fs::create_dir_all(path.parent().expect("a parent")).expect("the parent is made");
            std::fs::write(path, text).expect("the file is written");
        }
    }

    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn marked() -> String {
        format!(
            "---\napplyTo: \"src/**\"\n{}\n---\nbody\n",
            headwater_mark::marker_member("agent_rules")
        )
    }

    #[test]
    fn a_marked_rule_file_is_kept_and_an_unmarked_one_is_not() {
        let scratch = Scratch::new("kept");
        scratch.write(".github/instructions/a.instructions.md", &marked());
        scratch.write(".github/instructions/deep/b.instructions.md", &marked());
        scratch.write(
            ".github/instructions/hand.instructions.md",
            "---\napplyTo: \"x\"\n---\nbody\n",
        );
        scratch.write(".github/elsewhere.md", &marked());
        let found = take(&Corpus::new(&scratch.0, "docs"));
        assert_eq!(
            found,
            vec![
                MarkedOutside {
                    path: ".github/instructions/a.instructions.md".to_string(),
                    projection: Some("agent_rules".to_string()),
                },
                MarkedOutside {
                    path: ".github/instructions/deep/b.instructions.md".to_string(),
                    projection: Some("agent_rules".to_string()),
                },
            ]
        );
    }

    /// Claude Code reads `.claude/rules/` (HW-DR-0124), so a marked file
    /// there is kept and an unmarked one is not, as under
    /// `.github/instructions/`.
    #[test]
    fn a_marked_claude_rule_is_kept_and_an_unmarked_one_is_not() {
        let scratch = Scratch::new("claude");
        let marked = format!(
            "---\npaths:\n  - 'src/**'\n{}\n---\nbody\n",
            headwater_mark::marker_member("agent_rules")
        );
        scratch.write(".claude/rules/a.md", &marked);
        scratch.write(".claude/rules/hand.md", "---\npaths:\n  - 'x'\n---\nbody\n");
        scratch.write(".claude/elsewhere.md", &marked);
        let found = take(&Corpus::new(&scratch.0, "docs"));
        assert_eq!(
            found,
            vec![MarkedOutside {
                path: ".claude/rules/a.md".to_string(),
                projection: Some("agent_rules".to_string()),
            }]
        );
    }

    #[test]
    fn no_rule_directory_gives_nothing_and_a_root_that_holds_it_gives_nothing() {
        let scratch = Scratch::new("none");
        assert!(take(&Corpus::new(&scratch.0, "docs")).is_empty());
        scratch.write(".github/instructions/a.instructions.md", &marked());
        assert!(take(&Corpus::new(&scratch.0, ".")).is_empty());
        assert!(take(&Corpus::new(&scratch.0, ".github")).is_empty());
        // A rule directory under the second of two roots is inside the corpus
        // as well (#2105).
        assert!(take(&Corpus::rooted(&scratch.0, &["docs", ".github"])).is_empty());
        assert_eq!(take(&Corpus::rooted(&scratch.0, &["docs", "svc"])).len(), 1);
    }

    /// A top-level root skips the subdirectory of a rule directory that a
    /// root in a subfolder writes, and that root reads it with [`nested`], by
    /// the path its plan gives it. A subdirectory with no consumer
    /// declaration beside it is still the top root's (HW-DR-0128).
    #[test]
    fn a_top_root_skips_a_nested_roots_rules_and_the_nested_root_reads_them_from_the_top() {
        let scratch = Scratch::new("nested");
        scratch.write(".headwater/taxonomy.yml", "taxonomy: {}\n");
        scratch.write("ctx/.headwater/taxonomy.yml", "taxonomy: {}\n");
        scratch.write(".github/instructions/top.instructions.md", &marked());
        scratch.write(".github/instructions/ctx/a.instructions.md", &marked());
        scratch.write(".claude/rules/ctx/a.md", &marked());
        scratch.write(".github/instructions/plain/b.instructions.md", &marked());
        let top: Vec<String> = take(&Corpus::new(&scratch.0, "docs"))
            .into_iter()
            .map(|marked| marked.path)
            .collect();
        assert_eq!(
            top,
            vec![
                ".github/instructions/plain/b.instructions.md".to_string(),
                ".github/instructions/top.instructions.md".to_string(),
            ]
        );
        let below: Vec<String> = nested(&scratch.0.join("ctx"), "ctx/")
            .into_iter()
            .map(|marked| marked.path)
            .collect();
        assert_eq!(
            below,
            vec![
                "../.claude/rules/ctx/a.md".to_string(),
                "../.github/instructions/ctx/a.instructions.md".to_string(),
            ]
        );
        assert!(nested(&scratch.0, "").is_empty());
        assert_eq!(CONSUMER, headwater_resolve::package::CONSUMER);
    }

    /// A marked `AGENTS.md` anywhere outside the root is kept, at any depth
    /// and at the top level (HW-DR-0140). An unmarked one, one under `.git`,
    /// one inside the root, one under another root, and a marked file with
    /// another name are not.
    #[test]
    fn a_marked_agents_file_anywhere_outside_the_root_is_kept() {
        let scratch = Scratch::new("directory");
        let marked = format!(
            "---\n{}\n---\n\nbody\n",
            headwater_mark::marker_member("agent_rules")
        );
        scratch.write("src/api/AGENTS.md", &marked);
        scratch.write("AGENTS.md", &marked);
        scratch.write("lib/AGENTS.md", "Written by a person.\n");
        scratch.write("lib/OTHER.md", &marked);
        scratch.write(".git/x/AGENTS.md", &marked);
        scratch.write("docs/AGENTS.md", &marked);
        scratch.write("ctx/.headwater/taxonomy.yml", "taxonomy: {}\n");
        scratch.write("ctx/AGENTS.md", &marked);
        let corpus = Corpus::new(&scratch.0, "docs");
        let found = |skipped: &dyn Fn(&str) -> bool| -> Vec<String> {
            directory_files(&corpus, skipped)
                .into_iter()
                .map(|marked| marked.path)
                .collect()
        };
        assert_eq!(found(&|_| false), ["AGENTS.md", "src/api/AGENTS.md"]);
        // A skipped file is not kept, and its folder is still walked.
        assert_eq!(found(&|path| path == "AGENTS.md"), ["src/api/AGENTS.md"]);
        // The census takes the rule directories alone (#2524).
        assert!(take(&corpus).is_empty());
    }

    /// The walk asks about each directory before it lists it, and asks nothing
    /// about what a skipped directory holds, because it never lists one
    /// (#2524).
    #[test]
    fn a_skipped_directory_is_not_listed() {
        let scratch = Scratch::new("skipped");
        scratch.write("out/deep/AGENTS.md", &marked());
        scratch.write("src/deep/AGENTS.md", &marked());
        let asked = std::cell::RefCell::new(Vec::new());
        let found = directory_files(&Corpus::new(&scratch.0, "docs"), &|path| {
            asked.borrow_mut().push(path.to_string());
            path == "out"
        });
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].path, "src/deep/AGENTS.md");
        let mut asked = asked.into_inner();
        asked.sort();
        assert_eq!(asked, ["out", "src", "src/deep", "src/deep/AGENTS.md"]);
    }

    #[cfg(unix)]
    #[test]
    fn a_symlink_is_not_followed() {
        let scratch = Scratch::new("link");
        scratch.write("elsewhere/a.instructions.md", &marked());
        scratch.write("elsewhere/dir/b.instructions.md", &marked());
        std::fs::create_dir_all(scratch.0.join(".github/instructions")).expect("made");
        std::os::unix::fs::symlink(
            scratch.0.join("elsewhere/a.instructions.md"),
            scratch.0.join(".github/instructions/a.instructions.md"),
        )
        .expect("linked");
        std::os::unix::fs::symlink(
            scratch.0.join("elsewhere/dir"),
            scratch.0.join(".github/instructions/dir"),
        )
        .expect("linked");
        scratch.write("elsewhere/AGENTS.md", &marked());
        std::fs::create_dir_all(scratch.0.join("src")).expect("made");
        std::os::unix::fs::symlink(
            scratch.0.join("elsewhere/AGENTS.md"),
            scratch.0.join("src/AGENTS.md"),
        )
        .expect("linked");
        std::os::unix::fs::symlink(scratch.0.join("elsewhere"), scratch.0.join("linked"))
            .expect("linked");
        let corpus = Corpus::new(&scratch.0, "docs");
        assert!(take(&corpus).is_empty());
        let found: Vec<String> = directory_files(&corpus, &|_| false)
            .into_iter()
            .map(|marked| marked.path)
            .collect();
        assert_eq!(found, vec!["elsewhere/AGENTS.md".to_string()]);
    }
}
