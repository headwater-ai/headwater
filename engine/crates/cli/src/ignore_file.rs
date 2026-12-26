// SPDX-License-Identifier: Apache-2.0
//! The lines `headwater init` writes in `.headwater/.gitignore`, for the files
//! that the engine writes and a repository does not commit (#2733).
//!
//! The capture-cost log takes a line in every repository. The corpus
//! descriptor takes one only where the declaration states
//! `descriptor: {committed: false}` (HW-DR-0186).
//!
//! **A line that would hide a committed file is never written.** git's index
//! answers for a file the repository commits today. A pattern of a `.gitignore`
//! answers for one it means to commit: `!/capture-cost.jsonl` is that statement.
//! So the step writes a line only where neither one speaks of the path.
//!
//! **It appends and never rewrites**, as the sibling step on `.gitattributes`
//! does ([`headwater_vcs::attributes::append_eol_line`]). Every line of the file
//! is kept byte for byte, and a second run writes nothing.
//!
//! `.headwater/cache/.gitignore` is another file with another writer.
//! `headwater check` writes it in a tree where `init` never ran, so it stays.

use headwater_vcs::tracked::{standing, Standing, Unlisted};
use std::path::Path;
use std::process::ExitCode;

/// The file the step writes. Its patterns are relative to `.headwater/`, so a
/// corpus root in a folder of the repository needs no other line.
const IGNORE: &str = ".headwater/.gitignore";

const LOG_COMMENT: &str = "\
# Written by `headwater init`. The log of how much `headwater new` filled in for
# you. To commit it, write `!/capture-cost.jsonl` in place of the line below.
";

const DESCRIPTOR_COMMENT: &str = "\
# Written by `headwater init --git`, because taxonomy.yml states `descriptor:`
# with `committed: false`. Delete the line below if you delete that statement.
";

/// Write the lines `root` is owed, print what the step did, and give the exit
/// status: 1 where it could not tell which lines are owed or could not write
/// them, with the reason on standard error.
pub fn step(root: &Path) -> ExitCode {
    match append(root) {
        Ok(said) => {
            said.iter().for_each(|line| println!("{line}"));
            ExitCode::SUCCESS
        }
        Err(why) => {
            use crate::paint::{paint, stderr_color, Role};
            let why = format!("wrote no line in {IGNORE}, because {why}");
            eprintln!("headwater: {}", paint(Role::Error, &why, stderr_color()));
            ExitCode::from(1)
        }
    }
}

/// Append each line that is owed. `Ok` carries what to print.
fn append(root: &Path) -> Result<Vec<String>, String> {
    let mut stores = vec![(headwater_scaffold::reading::STORE, LOG_COMMENT)];
    if !descriptor_committed(root)? {
        stores.push((headwater_generate::descriptor::PATH, DESCRIPTOR_COMMENT));
    }
    let paths: Vec<&str> = stores.iter().map(|(path, _)| *path).collect();
    let mut text = own_text(root)?;
    // A reading by hand expands no pattern, so it never claims that one matched.
    let mut decides = "already decides";
    let standings: Vec<Standing> = match standing(root, &paths) {
        Ok(standings) => standings,
        // No repository tracks nothing, and `git init` often comes later. The
        // two files a person would write a line in are read by hand.
        Err(Unlisted::NotARepository) => {
            decides = "can already decide";
            let top = std::fs::read_to_string(root.join(".gitignore")).unwrap_or_default();
            let by_hand = |path: &str| -> Option<String> {
                let read = [(".gitignore", &top, path), (IGNORE, &text, below(path))];
                read.iter()
                    .find(|(_, text, path)| names(text, path) || a_negated_glob(text, path))
                    .map(|(file, ..)| (*file).to_string())
            };
            let hand = |path: &&str| Standing {
                tracked: false,
                decided_by: by_hand(path),
            };
            paths.iter().map(hand).collect()
        }
        Err(Unlisted::NoGit(why) | Unlisted::Refused(why)) => {
            return Err(format!(
                "git did not say whether the repository commits those files: {why}"
            ));
        }
    };

    let mut said = Vec::new();
    let mut wrote = Vec::new();
    for ((path, comment), standing) in stores.iter().zip(standings) {
        if standing.tracked {
            said.push(format!(
                "git tracks {path}, so {IGNORE} gets no line for it"
            ));
        } else if let Some(file) = standing.decided_by {
            said.push(format!(
                "{file} {decides} {path}, so the step wrote no line"
            ));
        // git reads no file in a folder that one clone excludes, so a line that
        // is there already is looked for by hand too.
        } else if names(&text, below(path)) {
            said.push(format!(
                "{IGNORE} already decides {path}, so the step wrote no line"
            ));
        } else {
            if !text.is_empty() {
                text.push_str(if text.ends_with('\n') { "\n" } else { "\n\n" });
            }
            text.push_str(&format!("{comment}/{}\n", below(path)));
            wrote.push(format!("  /{}", below(path)));
        }
    }
    if !wrote.is_empty() {
        std::fs::write(root.join(IGNORE), text).map_err(|error| error.to_string())?;
        said.push(format!("wrote {IGNORE}"));
        said.append(&mut wrote);
    }
    Ok(said)
}

/// `path` as a pattern in [`IGNORE`] names it, with no anchor.
fn below(path: &str) -> &str {
    path.strip_prefix(".headwater/").unwrap_or(path)
}

/// Whether the declaration leaves the descriptor committed.
///
/// It reads that one block. `headwater_resolve::package::consumer` also refuses
/// a wrong shape under every other key, and a setting that has nothing to do
/// with this step must not stop it.
fn descriptor_committed(root: &Path) -> Result<bool, String> {
    use headwater_resolve::package::CONSUMER;
    let loaded = headwater_resolve::source::load(&root.join(CONSUMER)).map_err(|errors| {
        let why: Vec<String> = errors.iter().map(ToString::to_string).collect();
        format!("{CONSUMER} does not load: {}", why.join("; "))
    })?;
    let declaration = loaded
        .value
        .as_map()
        .ok_or_else(|| format!("{CONSUMER} is not a mapping"))?;
    headwater_resolve::descriptor::committed(declaration)
        .map_err(|why| format!("{CONSUMER} is refused: {why}"))
}

/// The text of [`IGNORE`], empty where it is not there. git follows no link at
/// that path, so a line written through one would do nothing.
fn own_text(root: &Path) -> Result<String, String> {
    let path = root.join(IGNORE);
    if path.is_symlink() {
        return Err("it is a symbolic link, and git does not follow one there".to_string());
    }
    match std::fs::read_to_string(&path) {
        Ok(text) => Ok(text),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(String::new()),
        Err(error) => Err(format!("it does not read: {error}")),
    }
}

/// The lines of `text` as git reads them: git skips one byte-order mark at the
/// start of an ignore file. The bytes that the step writes back keep it.
fn patterns(text: &str) -> std::str::Lines<'_> {
    text.strip_prefix('\u{feff}').unwrap_or(text).lines()
}

/// Whether a line of `text` is `path` itself or its file name, ignored or
/// negated. This reader expands no pattern.
fn names(text: &str, path: &str) -> bool {
    let name = path.rsplit('/').next().unwrap_or(path);
    patterns(text).any(|line| {
        let pattern = line.strip_prefix('!').unwrap_or(line).trim_end();
        pattern == name || pattern.strip_prefix('/').unwrap_or(pattern) == path
    })
}

/// Whether a line of `text` negates a pattern this reader cannot expand and
/// cannot rule out for `path`. Such a line can state that the repository
/// commits the path, so it is not overridden. The text before the first glob
/// character is literal, so a pattern that starts as neither the path nor its
/// file name does is ruled out.
fn a_negated_glob(text: &str, path: &str) -> bool {
    let name = path.rsplit('/').next().unwrap_or(path);
    patterns(text).any(|line| {
        let Some(pattern) = line.strip_prefix('!') else {
            return false;
        };
        let pattern = pattern.strip_prefix('/').unwrap_or(pattern);
        pattern
            .find(['*', '?', '[', '\\'])
            .map(|at| &pattern[..at])
            .is_some_and(|start| path.starts_with(start) || name.starts_with(start))
    })
}
