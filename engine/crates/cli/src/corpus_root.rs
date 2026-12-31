// SPDX-License-Identifier: Apache-2.0
//! The corpus root `headwater init` proposes from a tree (#2392).
//!
//! The rule is the one [`headwater init`](../../../../docs/interfaces/headwater-init.md#description)
//! states, in three parts:
//!
//! 1. **A directory named for documentation wins.** A top-level directory whose
//!    name, read without ASCII case, is one of [`NAMED`] and that holds Markdown.
//!    Where more than one does, the most Markdown wins, then the earlier entry
//!    of [`NAMED`], then the lower name in byte order.
//! 2. **Otherwise the most Markdown wins.**
//! 3. **A tie goes to the lower name in byte order**, so no answer depends on
//!    the order `read_dir` gives.
//!
//! The rule was the second part alone until #2392, and `count > most` kept the
//! first of a tie in `read_dir` order. On log4brains at `17e32021` it proposed
//! `packages` (48 Markdown files) over `docs` (14), where the ADRs are.
//!
//! [`choose`] is the rule as a pure function, so a test can give it the same
//! counts in both orders. [`counts`] reads the tree, and [`propose`] is the two.
//!
//! [`exclusions`] is what `init` declares beside the root it wrote (#2619).

use std::path::Path;

/// The names a directory is taken to be documentation by, compared without
/// ASCII case, in the order a tie between two of them is broken.
pub const NAMED: [&str; 3] = ["docs", "doc", "documentation"];

/// Directories that are never a corpus root and never counted, at any depth.
///
/// Each holds Markdown a tool put there rather than the repository's own:
/// `npm install` fills `node_modules` with READMEs, and a vendored dependency
/// tree does the same. A directory whose name starts with `.` is skipped as
/// well, which takes `.git` and `.headwater`. The skip holds below the top
/// level too, because a JavaScript monorepo has a `node_modules` under each
/// package, and its READMEs would make `packages` win.
pub const SKIPPED: [&str; 2] = ["node_modules", "vendor"];

/// Whether a file named `name` is a Markdown file that the census reads.
///
/// This is the census's own test, `entry.path.ends_with(".md")` in
/// `outcome_of` in `engine/crates/census/src/census.rs`: exact, in lower case,
/// and nothing else. A `.mdx`, `.markdown` or `.MD` file is not a document
/// there unless a shelf declares a comment form for it, so counting one here
/// could propose a root that `check` reads as empty. Change the two together.
/// `tests/init.rs::only_a_lower_case_md_file_counts_as_markdown` holds this
/// side.
#[must_use]
pub fn is_markdown(name: &str) -> bool {
    name.ends_with(".md")
}

/// Whether a directory named `name` is skipped: one of [`SKIPPED`], or a name
/// that starts with `.`.
#[must_use]
pub fn skipped(name: &str) -> bool {
    name.starts_with('.') || SKIPPED.contains(&name)
}

/// Why a directory was proposed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reason {
    /// Its name is one of [`NAMED`].
    Named,
    /// No directory is named for documentation, and it holds the most Markdown.
    Most,
}

impl Reason {
    /// The phrase `init` prints after the proposed root.
    #[must_use]
    pub fn phrase(self) -> &'static str {
        match self {
            Reason::Named => "the directory named for documentation",
            Reason::Most => "the directory holding the most Markdown",
        }
    }
}

/// The proposal, with the directories that lost to it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Choice {
    /// The proposed corpus root, one level under the repository.
    pub root: String,
    /// The Markdown files under it.
    pub count: usize,
    /// Which part of the rule chose it.
    pub reason: Reason,
    /// Every other directory that holds Markdown, by count and then by name.
    pub others: Vec<(String, usize)>,
}

/// The refusal of `init` when no directory may be proposed.
///
/// It names what [`counts`] skips, because a tree whose only Markdown is under
/// `node_modules` would otherwise read a sentence that is false of it.
pub const NOTHING: &str = "no directory under this repository holds a Markdown file, apart from \
     `node_modules`, `vendor` and a directory whose name starts with `.`, so nothing here \
     proposes a corpus root. Pass --corpus <dir> to name one";

/// How many runners-up `init` names before it says "and N more".
pub const SHOWN: usize = 5;

/// Applies the rule to `(directory, Markdown count)` pairs.
///
/// A pair with a count of 0 is not a candidate. The answer is the same for
/// every order of the input.
#[must_use]
pub fn choose(counts: Vec<(String, usize)>) -> Option<Choice> {
    let mut candidates: Vec<(String, usize)> =
        counts.into_iter().filter(|(_, count)| *count > 0).collect();
    // By count, most first, and then by name in byte order. This is the order
    // of the second and third parts of the rule, and the order the runners-up
    // are printed in.
    candidates.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    let named = candidates
        .iter()
        .enumerate()
        .filter_map(|(at, (name, count))| {
            named_rank(name).map(|rank| (std::cmp::Reverse(*count), rank, name.clone(), at))
        })
        .min()
        .map(|(_, _, _, at)| at);
    let (at, reason) = match named {
        Some(at) => (at, Reason::Named),
        None if candidates.is_empty() => return None,
        None => (0, Reason::Most),
    };
    let (root, count) = candidates.remove(at);
    Some(Choice {
        root,
        count,
        reason,
        others: candidates,
    })
}

/// The place of `name` in [`NAMED`], read without ASCII case.
fn named_rank(name: &str) -> Option<usize> {
    NAMED
        .iter()
        .position(|named| name.eq_ignore_ascii_case(named))
}

/// The Markdown count of each top-level directory of `root`.
///
/// One level down, and never `root` itself. A repository whose Markdown is at
/// the top is a repository whose corpus root is the whole of it, and proposing
/// that would put the census over `target/` and `node_modules/`.
///
/// A directory whose name starts with `.`, or is one of [`SKIPPED`], is left
/// out, and so is a symbolic link.
#[must_use]
pub fn counts(root: &Path) -> Vec<(String, usize)> {
    let Ok(entries) = std::fs::read_dir(root) else {
        return Vec::new();
    };
    let mut counts = Vec::new();
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        if skipped(&name) {
            continue;
        }
        if !entry.file_type().is_ok_and(|kind| kind.is_dir()) {
            continue;
        }
        counts.push((name, markdown_under(&entry.path())));
    }
    counts
}

/// The proposal for the tree at `root`.
#[must_use]
pub fn propose(root: &Path) -> Option<Choice> {
    choose(counts(root))
}

/// The Markdown files under `directory`, at any depth: each file that
/// [`is_markdown`] names.
///
/// It follows no symbolic link and has no depth cap, because the walk of the
/// census does neither and `init` prints this number. It descends into no
/// directory that [`skipped`] names.
#[must_use]
pub fn markdown_under(directory: &Path) -> usize {
    let Ok(entries) = std::fs::read_dir(directory) else {
        return 0;
    };
    let mut count = 0;
    for entry in entries.flatten() {
        let Ok(kind) = entry.file_type() else {
            continue;
        };
        if kind.is_dir() {
            if !skipped(&entry.file_name().to_string_lossy()) {
                count += markdown_under(&entry.path());
            }
        } else if !kind.is_symlink() && is_markdown(&entry.file_name().to_string_lossy()) {
            count += 1;
        }
    }
    count
}

/// The lines `init` prints under "what this read off the tree" for a proposed
/// root, each with its indent and without its newline.
///
/// A tree with one directory of Markdown prints the root alone, as before
/// #2392. A tree with more names the count, the reason, the runners-up and
/// the key that moves the root.
#[must_use]
pub fn report(choice: &Choice) -> Vec<String> {
    if choice.others.is_empty() {
        return vec![format!("  corpus root {}", choice.root)];
    }
    let files = if choice.count == 1 { "file" } else { "files" };
    let mut also: Vec<String> = choice
        .others
        .iter()
        .take(SHOWN)
        .map(|(name, count)| format!("{name} ({count})"))
        .collect();
    if choice.others.len() > SHOWN {
        also.push(format!("and {} more", choice.others.len() - SHOWN));
    }
    vec![
        format!(
            "  corpus root {} ({} Markdown {files}), {}",
            choice.root,
            choice.count,
            choice.reason.phrase()
        ),
        format!("    also found: {}", also.join(", ")),
        "    to change it, edit `corpus.root` in `.headwater/taxonomy.yml`".to_string(),
    ]
}

/// The `exclude` part of the declaration that `init` writes for `corpus_root`,
/// the last lines of the `corpus:` block, with the final newline.
///
/// A corpus root is commonly a directory of documents, and then the part is an
/// example in comments. A corpus root that is the repository root also holds
/// what git, `headwater taxonomy vendor` and `headwater init --harness` write,
/// and none of that is a document of the corpus. The list is live there
/// (#2619). It is a declaration and no rule of the walk, because an exclusion
/// that nobody declared is a silent one.
///
/// The list names no more than the folders that hold such files. A pattern
/// `.claude/**` would also cover `.claude/rules/`, where a generated file that
/// no declaration claims is an error of `headwater check`.
#[must_use]
pub fn exclusions(corpus_root: &str) -> String {
    let normal = headwater_resolve::roots::normal(corpus_root);
    if !normal.is_empty() {
        return format!("  # exclude:\n{}", example(&format!("{normal}/")));
    }
    let mut out = String::from(
        "  # The corpus root is the repository root, so the corpus also holds files that
  # tools write. Edit this list as your repository needs.
  exclude:\n",
    );
    let mut entry = |folder: &str, reason: &str| {
        out.push_str(&format!(
            "    - path: {folder}/**\n      reason: {reason}\n"
        ));
    };
    entry(".git", "git writes this folder");
    entry(
        headwater_resolve::package::PACKAGES,
        "installed taxonomy packages, which their publishers maintain",
    );
    for folder in harness_folders() {
        entry(
            &folder,
            "skills or agents for an AI tool, where `headwater init --harness` writes its own",
        );
    }
    out.push_str("  # One more entry, as an example:\n");
    // A census path never opens `./`, so there is no prefix here (#2528).
    out.push_str(&example(""));
    out
}

/// The example entry in comments. `prefix` is the corpus root with its `/`.
fn example(prefix: &str) -> String {
    format!(
        "  #   - path: {prefix}vendor/**
  #     reason: vendored copies of documents another team owns\n"
    )
}

/// Each folder that `headwater init --harness` writes a skill or an agent
/// into, under any `--for`, in byte order. The step can run after `init` and
/// with any tool, so the list does not depend on a selection.
fn harness_folders() -> std::collections::BTreeSet<String> {
    crate::harness::files_of_any(None)
        .iter()
        .map(|file| file.path.split('/').take(2).collect::<Vec<_>>().join("/"))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The patterns, exactly: a wider one would hide a file that a rule reads.
    #[test]
    fn the_live_exclusions_name_the_folders_that_tools_write_and_no_more() {
        let part = exclusions(".");
        let paths: Vec<&str> = part
            .lines()
            .filter_map(|line| line.strip_prefix("    - path: "))
            .collect();
        assert_eq!(
            paths,
            [
                ".git/**",
                ".headwater/packages/**",
                ".agents/skills/**",
                ".claude/agents/**",
                ".claude/skills/**",
                ".github/agents/**",
            ]
        );
    }

    /// The example joins the live list when its `# ` goes, so an adopter who
    /// takes it does not write the key `exclude` two times.
    #[test]
    fn the_example_uncommented_is_one_more_entry_of_the_list() {
        for (root, count, path) in [(".", 7, "vendor/**"), ("docs", 1, "docs/vendor/**")] {
            let text: String = exclusions(root)
                .lines()
                .filter(|line| !line.ends_with("example:"))
                .map(|line| match line.strip_prefix("  # ") {
                    Some(rest) if rest.starts_with([' ', 'e']) => format!("  {rest}\n"),
                    _ => format!("{line}\n"),
                })
                .collect();
            assert_eq!(text.matches("  exclude:\n").count(), 1, "{text}");
            assert_eq!(text.matches("\n    - path: ").count(), count, "{text}");
            assert_eq!(text.matches("\n      reason: ").count(), count, "{text}");
            assert!(text.contains(&format!("\n    - path: {path}\n")), "{text}");
        }
    }

    fn pairs(list: &[(&str, usize)]) -> Vec<(String, usize)> {
        list.iter()
            .map(|(name, count)| ((*name).to_string(), *count))
            .collect()
    }

    /// The rule in both orders of its input, which no test of the binary can
    /// control, because `read_dir` decides the order there.
    fn both_orders(list: &[(&str, usize)]) -> Choice {
        let forward = choose(pairs(list)).expect("a candidate");
        let mut reversed = pairs(list);
        reversed.reverse();
        assert_eq!(
            choose(reversed),
            Some(forward.clone()),
            "the same answer for the reversed input"
        );
        forward
    }

    #[test]
    fn a_tie_goes_to_the_lower_name_whatever_the_input_order() {
        let choice = both_orders(&[("zeta", 4), ("alpha", 4), ("mid", 1)]);
        assert_eq!(choice.root, "alpha");
        assert_eq!(choice.reason, Reason::Most);
        assert_eq!(choice.others, pairs(&[("zeta", 4), ("mid", 1)]));
    }

    #[test]
    fn a_directory_named_for_documentation_beats_more_markdown_elsewhere() {
        let choice = both_orders(&[("packages", 48), ("docs", 14), ("docker", 1)]);
        assert_eq!(choice.root, "docs");
        assert_eq!(choice.count, 14);
        assert_eq!(choice.reason, Reason::Named);
        assert_eq!(choice.others, pairs(&[("packages", 48), ("docker", 1)]));
    }

    #[test]
    fn with_nothing_named_the_most_markdown_wins() {
        let choice = both_orders(&[("oteps", 3), ("specification", 5)]);
        assert_eq!(choice.root, "specification");
        assert_eq!(choice.reason, Reason::Most);
    }

    #[test]
    fn a_named_directory_with_no_markdown_does_not_win() {
        let choice = both_orders(&[("docs", 0), ("packages", 5)]);
        assert_eq!(choice.root, "packages");
        assert!(choice.others.is_empty(), "a count of 0 is no runner-up");
    }

    #[test]
    fn a_name_is_read_without_ascii_case() {
        let choice = both_orders(&[("Docs", 1), ("packages", 5)]);
        assert_eq!(choice.root, "Docs");
        assert_eq!(choice.reason, Reason::Named);
    }

    #[test]
    fn between_two_named_directories_the_count_then_the_list_then_the_name_decides() {
        assert_eq!(both_orders(&[("doc", 3), ("docs", 2)]).root, "doc");
        assert_eq!(both_orders(&[("documentation", 2), ("doc", 2)]).root, "doc");
        assert_eq!(both_orders(&[("docs", 2), ("doc", 2)]).root, "docs");
        assert_eq!(both_orders(&[("docs", 2), ("Docs", 2)]).root, "Docs");
    }

    #[test]
    fn no_candidate_is_no_choice() {
        assert_eq!(choose(pairs(&[("docs", 0)])), None);
        assert_eq!(choose(Vec::new()), None);
    }

    #[test]
    fn the_report_names_five_runners_up_and_counts_the_rest() {
        let choice = both_orders(&[
            ("docs", 1),
            ("a", 9),
            ("b", 8),
            ("c", 7),
            ("d", 6),
            ("e", 5),
            ("f", 4),
            ("g", 3),
        ]);
        assert_eq!(
            report(&choice),
            vec![
                "  corpus root docs (1 Markdown file), the directory named for documentation"
                    .to_string(),
                "    also found: a (9), b (8), c (7), d (6), e (5), and 2 more".to_string(),
                "    to change it, edit `corpus.root` in `.headwater/taxonomy.yml`".to_string(),
            ]
        );
    }

    #[test]
    fn the_report_of_one_directory_is_the_root_alone() {
        let choice = both_orders(&[("docs", 3)]);
        assert_eq!(report(&choice), vec!["  corpus root docs".to_string()]);
    }
}
