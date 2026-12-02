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
//! not followed, in either direction, as [`crate::outside`] refuses one. A
//! marked file elsewhere outside the root is not read, because no harness loads
//! it.

use crate::walk::Corpus;
use std::path::Path;

/// The directories an agent harness loads glob-scoped rule files from,
/// relative to the repository root: GitHub Copilot's and Claude Code's.
pub const RULE_DIRECTORIES: &[&str] = &[".github/instructions", ".claude/rules"];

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
        visit(&corpus.base, directory, &corpus.roots, &mut found);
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

fn visit(base: &Path, relative: &str, root: &[String], found: &mut Vec<MarkedOutside>) {
    let Ok(entries) = std::fs::read_dir(base.join(relative)) else {
        return;
    };
    for entry in entries.flatten() {
        let Some(name) = entry.file_name().to_str().map(str::to_string) else {
            continue;
        };
        let path = format!("{relative}/{name}");
        if within_root(root, &path) {
            continue;
        }
        // Neither call follows a symlink, so a link is neither a directory nor
        // a regular file here and is skipped.
        let Ok(metadata) = entry.metadata() else {
            continue;
        };
        if metadata.is_dir() {
            visit(base, &path, root, found);
            continue;
        }
        if !metadata.is_file() || !headwater_mark::marks_format(&path) {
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
        assert!(take(&Corpus::new(&scratch.0, "docs")).is_empty());
    }
}
