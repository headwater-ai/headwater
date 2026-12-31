// SPDX-License-Identifier: Apache-2.0
//! The agent tool that a repository selects, and the projections that are for
//! another one (#2791, HW-DR-0202).
//!
//! **The selection is one top-level line of the consumer declaration**,
//! `harness: <tool>`, and [`stated`] is the one reader of it. `headwater init
//! --harness` writes the line and holds the files of that tool, and a resolve
//! keeps the `agent_rules` that are for that tool.
//!
//! **An `agent_rules` projection names the tools it is for** with the member
//! `harness: [<tool>...]`. [`keep`] takes the entries for another tool out of a
//! consumer's taxonomy. A publisher selects no tool, so a published taxonomy
//! holds every entry.
//!
//! **A repository with no line has a value of its own**, [`UNSELECTED`], so a
//! package can say what such a repository gets. It is a value of the member
//! and never of the line.

use crate::error::{ResolveError, ResolveErrorKind};
use crate::package::CONSUMER;
use headwater_yaml::core_schema::as_null;
use headwater_yaml::{Entry, Mapping, Spanned, Value};

/// The key of the declaration that holds the selection, and the member of a
/// projection that names the tools it is for.
pub const KEY: &str = "harness";

/// The value of the member that stands for a declaration with no [`KEY`] line.
pub const UNSELECTED: &str = "unselected";

/// The one kind of projection that takes the member: every other kind writes a
/// file for people, or for a consumer that is no agent tool.
pub const KIND: &str = "agent_rules";

/// An agent tool that a repository can select.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tool {
    ClaudeCode,
    CopilotCli,
    Codex,
}

impl Tool {
    /// Every tool, in the order a message lists them.
    pub const ALL: [Tool; 3] = [Tool::ClaudeCode, Tool::CopilotCli, Tool::Codex];

    /// The name that `init --for` takes and the declaration holds.
    pub fn name(self) -> &'static str {
        match self {
            Tool::ClaudeCode => "claude-code",
            Tool::CopilotCli => "copilot-cli",
            Tool::Codex => "codex",
        }
    }

    pub fn named(text: &str) -> Option<Tool> {
        Tool::ALL.into_iter().find(|tool| tool.name() == text)
    }
}

/// What the line of a declaration says: a tool, no line, or a sentence part
/// that says why the value names no tool.
///
/// The refusal is a value, because a line that no projection depends on stops
/// no resolve. `init --harness` and [`keep`] each refuse it where they need it.
pub type Stated = Result<Option<Tool>, String>;

/// Read [`KEY`] in the mapping of a consumer declaration.
pub fn stated(declaration: &Mapping) -> Stated {
    let Some(node) = declaration.get(KEY) else {
        return Ok(None);
    };
    let found = match &node.value {
        Value::Scalar(scalar) => match Tool::named(&scalar.text) {
            Some(tool) => return Ok(Some(tool)),
            // `harness:` with nothing after it loads with the text `~`.
            None if as_null(scalar) || scalar.text.trim().is_empty() => {
                "holds no value".to_string()
            }
            None => format!("holds `{}`", scalar.text),
        },
        other => format!("holds {}", other.kind_name()),
    };
    Err(format!(
        "{found}, and it takes one of {}",
        Tool::ALL
            .map(|tool| format!("`{}`", tool.name()))
            .join(", ")
    ))
}

/// The value of the member that `tool` stands for.
pub fn name_of(tool: Option<Tool>) -> &'static str {
    tool.map_or(UNSELECTED, Tool::name)
}

/// The taxonomy that a repository with this selection takes.
#[derive(Clone, Debug)]
pub struct Kept {
    pub taxonomy: Mapping,
    /// The position in the merged `projections` of each entry taken out, in
    /// ascending order.
    pub left_out: Vec<usize>,
    /// The selection as [`name_of`] writes it, and `None` where no projection
    /// states the member, because the selection then decided nothing.
    pub selection: Option<&'static str>,
}

/// Take out of `taxonomy` each `agent_rules` that names tools and does not
/// name the selected one.
///
/// An entry with no member stays. So does an entry of another kind, one with
/// an empty list and one that states a tool twice, whatever the selection is:
/// `rules::check` refuses each of them, and an entry that was gone would be
/// refused under one selection and pass under another.
///
/// # Errors
///
/// The value of the declaration, where it names no tool and a projection
/// states the member.
pub fn keep(taxonomy: Mapping, stated: &Stated) -> Result<Kept, Vec<ResolveError>> {
    let entries = match taxonomy
        .get("projections")
        .and_then(|node| node.value.as_seq())
    {
        Some(entries) if entries.iter().any(|entry| member(entry).is_some()) => entries,
        _ => {
            return Ok(Kept {
                taxonomy,
                left_out: Vec::new(),
                selection: None,
            })
        }
    };
    let selection = match stated {
        Ok(tool) => name_of(*tool),
        Err(why) => {
            return Err(vec![ResolveError::new(
                ResolveErrorKind::SourceRefused(format!(
                    "`{KEY}` {why}. A projection of this taxonomy names the tools it is for, so \
                     the value decides which files are written. Correct the line, or remove it"
                )),
                CONSUMER,
                KEY,
                headwater_yaml::Span::default(),
            )])
        }
    };
    let left_out: Vec<usize> = entries
        .iter()
        .enumerate()
        .filter(|(_, entry)| for_others(entry, selection))
        .map(|(index, _)| index)
        .collect();
    let kept: Vec<Spanned<Value>> = entries
        .iter()
        .enumerate()
        .filter(|(index, _)| !left_out.contains(index))
        .map(|(_, entry)| entry.clone())
        .collect();
    let taxonomy = Mapping::new(
        taxonomy
            .iter()
            .map(|entry| match entry.key.value.as_str() {
                "projections" => Entry {
                    key: entry.key.clone(),
                    value: Spanned::new(Value::Seq(kept.clone()), entry.value.span),
                },
                _ => entry.clone(),
            })
            .collect(),
    );
    Ok(Kept {
        taxonomy,
        left_out,
        selection: Some(selection),
    })
}

fn member(entry: &Spanned<Value>) -> Option<&Spanned<Value>> {
    entry.value.as_map()?.get(KEY)
}

/// Whether `entry` is well formed and is for tools other than `selection`.
fn for_others(entry: &Spanned<Value>, selection: &str) -> bool {
    let Some(map) = entry.value.as_map() else {
        return false;
    };
    refused(map).is_none() && member(entry).is_some() && !values(map).contains(&selection)
}

/// The values of the member of one projection, and none where it has no list.
fn values(projection: &Mapping) -> Vec<&str> {
    projection
        .get(KEY)
        .and_then(|node| node.value.as_seq())
        .unwrap_or_default()
        .iter()
        .filter_map(|item| item.value.as_scalar())
        .map(|scalar| scalar.text.as_str())
        .collect()
}

/// Why the member of one projection is refused, as the rest of a sentence
/// about it, and `None` where it is well formed or is not there.
///
/// The meta-schema holds each value to the closed set. It cannot say "on one
/// kind", "not empty" or "each once", so this does.
pub fn refused(projection: &Mapping) -> Option<String> {
    projection.get(KEY)?;
    let kind = projection
        .get("kind")
        .and_then(|node| node.value.as_scalar())
        .map(|scalar| scalar.text.as_str())
        .unwrap_or_default();
    if kind != KIND {
        return Some(format!(
            "is a `{kind}` and states `{KEY}`, and only an `{KIND}` is for one agent tool. \
             Remove the member"
        ));
    }
    let values = values(projection);
    if values.is_empty() {
        return Some(format!(
            "states an empty `{KEY}`, so it is for no tool and writes nothing. Name a tool, or \
             remove the member to write the files under every selection"
        ));
    }
    let twice = values
        .iter()
        .enumerate()
        .find(|(at, value)| values[..*at].contains(value))?;
    Some(format!(
        "names `{}` twice in `{KEY}`. Name each tool once",
        twice.1
    ))
}
