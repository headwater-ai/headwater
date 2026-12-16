// SPDX-License-Identifier: Apache-2.0
//! `headwater infer --move <from> <to>`: carry the pairs of adoption debt that
//! name a moved document to the path it moved to (#2458).
//!
//! A pair is matched on its rule and its path ([`headwater_check::adoption`]),
//! so after a `git mv` the pair at the old path meets no finding and closes,
//! and the finding at the new path is held by nothing. A second
//! `infer --write` would mint a new task with this run's owner and end date,
//! which is a silent extension of the debt. This verb changes the `path` of
//! each pair and nothing else: the task, its `id`, `statement`, `owner` and
//! `until`, and the order of the pairs stay as they were.
//!
//! The evidence for a move is the person who runs the verb. Nothing here
//! guesses one from git's rename detection, which is a similarity score, or
//! from an identifier, which not every kind carries. The decision record
//! HW-DR-0172 says why the other mechanisms were refused.
//!
//! The block is edited as it was written, as `infer --write` merges, so a pair
//! in a task that [`headwater_check::adoption::read`] refuses still moves. It is
//! written through [`headwater_lock::rewrite_adoption`], which keeps the
//! resolution and its digest byte for byte: the digest does not cover the
//! adoption block, and a move does not change the taxonomy (HW-OBL-0082).

use headwater_yaml::{Entry, Mapping, Scalar, Spanned, Style, Value};
use std::path::Path;

/// One pair this run moves, with what the line it prints names.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Moved {
    pub task: String,
    pub owner: String,
    pub until: String,
    pub rule: String,
    pub from: String,
    pub to: String,
}

impl Moved {
    /// The line printed for this pair.
    pub fn line(&self) -> String {
        use headwater_check::paint::visible;
        format!(
            "  moved {} to {}, rule {}, task {}, owner {}, until {}",
            visible(&self.from),
            visible(&self.to),
            visible(&self.rule),
            visible(&self.task),
            visible(&self.owner),
            visible(&self.until)
        )
    }
}

/// The lines of the ledger that name a pair which looks moved, printed by
/// `headwater infer` before its proposal. A new task minted over a moved pair
/// would extend the debt in silence, and this line makes it visible (#2458).
pub fn hints(ledger: &headwater_check::adoption::Ledger) {
    for moved in &ledger.moved {
        println!("{}", moved.line());
    }
}

/// The verb as `main` dispatches it: one line for each pair moved and exit 0,
/// or the refusal on standard error and exit 1, with nothing written.
pub fn verb(root: &Path, paths: &[String]) -> std::process::ExitCode {
    let [from, to] = paths else {
        unreachable!("the grammar takes `--move` with exactly two values");
    };
    match run(root, from, to) {
        Ok(moved) => {
            moved.iter().for_each(|pair| println!("{}", pair.line()));
            std::process::ExitCode::SUCCESS
        }
        Err(why) => {
            let role = crate::paint::Role::Error;
            let why = crate::paint::paint(role, &why, crate::paint::stderr_color());
            eprintln!("headwater: {why}");
            std::process::ExitCode::FAILURE
        }
    }
}

/// Run the verb: read the lock under `root`, move the pairs, write the lock.
///
/// The error is the whole refusal, and nothing is written when there is one.
pub fn run(root: &Path, from: &str, to: &str) -> Result<Vec<Moved>, String> {
    let lock = headwater_lock::at(root).map_err(|error| error.to_string())?;
    let Some(block) = lock.adoption.as_ref() else {
        return Err(format!(
            "the lock declares no adoption block, so no pair names {from}"
        ));
    };
    let (next, moved) = plan(root, block, from, to)?;
    let text = headwater_lock::rewrite_adoption(&lock, Some(&next));
    let path = root.join(headwater_lock::LOCK);
    std::fs::write(&path, text)
        .map_err(|error| format!("cannot write {}: {error}", path.display()))?;
    Ok(moved)
}

/// The block with every pair under `from` moved to `to`, and the pairs moved.
///
/// Where `to` is a directory, every pair whose path is under `from/` moves to
/// the same place under `to/`, and a pair at `from` moves into `to/` under its
/// own file name. Otherwise every pair whose path is `from` moves
/// to `to`. Each refusal is a state in which the move would be a guess.
pub fn plan(
    root: &Path,
    block: &Mapping,
    from: &str,
    to: &str,
) -> Result<(Mapping, Vec<Moved>), String> {
    let from = relative(from)?;
    let to = relative(to)?;
    let stands = |path: &str| std::fs::symlink_metadata(root.join(path)).is_ok();
    if !stands(&to) {
        return Err(format!(
            "nothing stands at {to}. Move the document first, then the pair follows it"
        ));
    }
    let directory = root.join(&to).is_dir();
    // Into a directory, a pair at `<from>` itself is a file that moved into
    // it, as `git mv a.md dir/` moves it, and keeps its file name.
    let name = from.rsplit('/').next().unwrap_or(&from).to_string();
    let target = |path: &str| -> Option<String> {
        match directory {
            true if path == from => Some(format!("{to}/{name}")),
            true => path
                .strip_prefix(&format!("{from}/"))
                .map(|rest| format!("{to}/{rest}")),
            false => (path == from).then(|| to.clone()),
        }
    };

    let tasks = block
        .get("tasks")
        .and_then(|node| node.value.as_seq())
        .unwrap_or_default();
    let mut moved: Vec<Moved> = Vec::new();
    // Every pair the block declares, as (task, path, rule), for the collision
    // test below.
    let mut cells: Vec<(String, String, String)> = Vec::new();
    for task in tasks.iter().filter_map(|item| item.value.as_map()) {
        let field = |key: &str| text(task, key).unwrap_or_default();
        for pair in pairs(task) {
            let (Some(path), Some(rule)) = (text(pair, "path"), text(pair, "rule")) else {
                continue;
            };
            cells.push((field("id"), path.clone(), rule.clone()));
            if let Some(new) = target(&path) {
                moved.push(Moved {
                    task: field("id"),
                    owner: field("owner"),
                    until: field("until"),
                    rule,
                    from: path,
                    to: new,
                });
            }
        }
    }

    if moved.is_empty() {
        return Err(match directory {
            true => format!("no pair of the adoption block is under {from}/, so nothing moves"),
            false => format!("no pair of the adoption block names {from}, so nothing moves"),
        });
    }
    for pair in &moved {
        // A file at the old path is a document that did not move, or a new
        // document in its place. A pair holds one document, and the new one
        // must not inherit the debt (#2458, Done-when 2).
        if stands(&pair.from) {
            return Err(format!(
                "a file still stands at {}, so the document there did not move, and a pair holds one document",
                pair.from
            ));
        }
        if !stands(&pair.to) {
            return Err(format!(
                "nothing stands at {}, where the pair at {} would move",
                pair.to, pair.from
            ));
        }
        // One cell with two owners is the state a pair exists to prevent.
        if let Some((task, _, _)) = cells
            .iter()
            .find(|(_, path, rule)| *path == pair.to && *rule == pair.rule)
        {
            return Err(format!(
                "a pair of {} in task {task} already names {}, and the pair at {} is in task {}. One cell would have two owners. Remove one of the two pairs first",
                pair.rule, pair.to, pair.from, pair.task
            ));
        }
    }

    let next = rewrite(block, &target);
    Ok((next, moved))
}

/// `path`, when it is a path relative to the root with no glob in it.
fn relative(path: &str) -> Result<String, String> {
    let trimmed = path.trim_end_matches('/');
    let refused = trimmed.is_empty()
        || trimmed.starts_with('/')
        || trimmed.contains('\\')
        || trimmed.contains('*')
        || trimmed
            .split('/')
            .any(|part| part.is_empty() || part == "." || part == "..");
    match refused {
        true => Err(format!(
            "`{path}` is not a path relative to the root, with `/` between its parts and no `*`, `.` or `..`. A pair names one file that way, and the lock refuses a glob in a pair"
        )),
        false => Ok(trimmed.to_string()),
    }
}

fn text(map: &Mapping, key: &str) -> Option<String> {
    map.get(key)
        .and_then(|node| node.value.as_scalar())
        .map(|scalar| scalar.text.clone())
}

fn pairs(task: &Mapping) -> impl Iterator<Item = &Mapping> {
    task.get("pairs")
        .and_then(|node| node.value.as_seq())
        .unwrap_or_default()
        .iter()
        .filter_map(|item| item.value.as_map())
}

/// The block with the `path` of each pair that `target` names changed, and
/// every other entry carried as it was loaded.
fn rewrite(block: &Mapping, target: &dyn Fn(&str) -> Option<String>) -> Mapping {
    edit(block, "tasks", &|tasks| match &tasks.value {
        Value::Seq(items) => Spanned::new(
            Value::Seq(
                items
                    .iter()
                    .map(|task| match &task.value {
                        Value::Map(task_map) => Spanned::new(
                            Value::Map(edit(task_map, "pairs", &|pairs| {
                                moved_pairs(pairs, target)
                            })),
                            task.span,
                        ),
                        _ => task.clone(),
                    })
                    .collect(),
            ),
            tasks.span,
        ),
        _ => tasks.clone(),
    })
}

fn moved_pairs(pairs: &Spanned<Value>, target: &dyn Fn(&str) -> Option<String>) -> Spanned<Value> {
    let Value::Seq(items) = &pairs.value else {
        return pairs.clone();
    };
    let items = items
        .iter()
        .map(|pair| match &pair.value {
            Value::Map(map) => Spanned::new(
                Value::Map(edit(map, "path", &|path| match path
                    .value
                    .as_scalar()
                    .and_then(|s| target(&s.text))
                {
                    Some(new) => Spanned::new(
                        Value::Scalar(Scalar {
                            text: new,
                            style: Style::DoubleQuoted,
                        }),
                        path.span,
                    ),
                    None => path.clone(),
                })),
                pair.span,
            ),
            _ => pair.clone(),
        })
        .collect();
    Spanned::new(Value::Seq(items), pairs.span)
}

/// `map` with the value at `key` replaced by `change` of it.
fn edit(map: &Mapping, key: &str, change: &dyn Fn(&Spanned<Value>) -> Spanned<Value>) -> Mapping {
    Mapping::new(
        map.entries()
            .iter()
            .map(|entry| match entry.key.value == key {
                true => Entry {
                    key: entry.key.clone(),
                    value: change(&entry.value),
                },
                false => entry.clone(),
            })
            .collect(),
    )
}
