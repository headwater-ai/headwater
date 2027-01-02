// SPDX-License-Identifier: Apache-2.0
//! Agent rules: one path-scoped rule file for each document that governs
//! code, in the GitHub Copilot form or the Claude Code form, or one
//! `AGENTS.md` in each governed directory, in the Codex form.
//!
//! [HW-DR-0115](../../../../docs/decisions/0115-an-agent-rules-file-is-a-budgeted-pointer-at-the-copilot-instructions-path.md)
//! states the Copilot form, the body and the budget, and
//! [HW-DR-0124](../../../../docs/decisions/0124-a-claude-code-rule-file-is-the-agent-rules-pointer-under-claude-rules-with-a-translated-paths-list.md)
//! states the Claude Code form.
//! [HW-DR-0140](../../../../docs/decisions/0140-a-codex-agents-md-is-the-agent-rules-pointer-in-each-governed-directory-and-yields-to-a-hand-written-one.md)
//! states the Codex form. This module implements the three and restates none
//! of them. A change to a form, the body or the budget figures is a change to
//! the record before it is a change here.
//!
//! # Which form
//!
//! An output that opens with `.claude/rules/` writes `paths`, a block list of
//! single-quoted patterns, each translated to the glob Claude Code reads. A
//! pattern with no `/` gains a leading `/`, and `[` is escaped `\[`. A
//! source with a pattern that holds `{` or `\` is withheld, and its path
//! joins [`Plan::pruned`], because Claude Code documents no escape for either.
//! An output of exactly `{dir}/AGENTS.md` writes one file for each directory
//! that a source governs, and holds one pointer entry for each source there,
//! as [`directories`] says. Every other output that holds `{dir}` is refused.
//! Every other output writes `applyTo`, as the rest of this header says.
//!
//! # Which documents are sources
//!
//! A document on a shelf that the declaration's `for` names, or on any shelf
//! when `for` is empty, as every other kind reads `for`. Of those, only a
//! document with at least one `governs` edge to an anchor: a rule file whose
//! `applyTo` admits nothing is a file no edit ever loads.
//!
//! The declaration's `filter` chooses among the documents before their
//! patterns are read (#2989), through [`crate::profile::Filter::admits`]. A
//! withheld document is no source: it costs no budget, shares no path and
//! fails nothing. The path it would own joins [`Plan::pruned`], so that a rule
//! an earlier run wrote for it is removed. The filter is this entry's own and
//! joins no profile
//! ([HW-DR-0169](../../../../docs/decisions/0169-a-filter-on-a-relation-view-chooses-its-start-documents-and-a-kind-that-cannot-apply-a-filter-refuses-one.md)).
//!
//! # What a file holds
//!
//! The front matter opens on line 1, because that is where a harness looks for
//! it. `applyTo` holds the `governs` patterns as the document declared them,
//! not the paths they matched, because the harness evaluates the glob itself
//! against the file being edited. It is quoted, because a plain scalar that
//! opens with `@` is a YAML error. The patterns join with `,` and no space,
//! which is the form Copilot reads. The marker is a front-matter member, as
//! [`headwater_mark::carries_marker`] reads one on a `.md` path.
//!
//! The body is a pointer: the document's label, its summary and a link to it.
//! Nothing of its body is copied unless the declaration names one section in
//! `copy_section`, so the rule file never states a rule the governing document
//! does not.
//!
//! # A copied section
//!
//! [HW-DR-0174](../../../../docs/decisions/0174-an-agent-rules-projection-may-copy-one-named-section-of-its-source-into-the-rule-file.md)
//! amends the pointer body. Where a declaration names a section, [`section`]
//! finds the first heading of the source, outside a block quote, whose text is
//! that name, and copies the source's own bytes from that heading to the next
//! heading at its level or above, or to the end of the body. The copy stands
//! between the pointer sentence and the last line. [`relinked`] rewrites each
//! relative link of the copy so it resolves from the rule file. The bytes are
//! the ones the census parsed, so the copy and the check of it read one file,
//! and an edit inside the section makes the rule stale under `--check`. A
//! source with no such section gets the pointer alone, and the plan names it.
//!
//! # The budget
//!
//! [`measure`] renders every rule and holds it against the declaration's
//! `budget`. A rule past `per_file` is withheld. The rest stand in the derived
//! reading precedence of their sources, and the prune drops them from the
//! satellite end until the total fits `aggregate` (#2090). A withheld rule is
//! an [`Unwritten`] that names the figure, and its path joins
//! [`Plan::pruned`], so that a marked copy an earlier run wrote there is stale
//! under `--check` and removed by a write rather than left to load. The check
//! rule `projection.budget.exceeded` reads [`readings`], which calls the same
//! [`measure`], so the rule and the prune cannot disagree. A source document is
//! never edited to fit: the projection writes rule files and nothing else.
//!
//! # A source with no path of its own
//!
//! [HW-DR-0171](../../../../docs/decisions/0171-an-agent-rules-output-names-each-source-by-its-stem-folder-or-identifier-and-a-source-with-no-path-of-its-own-fails-generate.md)
//! states the three placeholders and what fails. [`filled`] fills `{name}`,
//! the file stem of the source, `{folder}`, the directory that holds it, and
//! `{id}`, its identifier. Two sources whose output is one path own one path.
//! Neither is written, and the plan names both, because a file that one of
//! them silently overwrote would load the wrong document's pointer. A source
//! that cannot fill a placeholder is not written either. Each such source
//! joins [`Plan::unserved`], which fails `generate` and `generate --check`
//! alike, so a gate never stays green while a source gets no file.
//!
//! # An output that gives no source a path
//!
//! An output that names neither `{name}` nor `{id}`, or that holds `{dir}` in
//! a template other than `{dir}/AGENTS.md`, is no template for one file for
//! each source, so [`measure`] refuses the declaration and no source gets a
//! file. [`emit`] records it in [`Plan::pathless`], which fails the run as
//! [`Plan::unserved`] does, whatever the number of sources
//! ([HW-DR-0211](../../../../docs/decisions/0211-an-agent-rules-output-that-gives-no-source-a-path-fails-generate.md)).
//!
//! # Two declarations on one path
//!
//! The reader refuses two declarations with one template. Two templates that
//! differ can still name one path, as `{name}.instructions.md` over
//! `api-design.md` and `{name}.md` over `api-design.instructions.md` do. Two
//! budgets would then govern one file, and one run would write it under the
//! first while the second pruned it, so `generate` and `generate --check`
//! never agreed (#2111). [`Measurements`] measures every declaration before
//! any emits, and a path more than one names is withheld from all of them.
//! It is no output, it joins [`Plan::pruned`] once, so that a marked copy an
//! earlier run wrote is stale under `--check` and removed by a write, and one
//! [`Unwritten`] names every declaration by index.
//!
//! # A root in a subfolder
//!
//! A harness reads its rule directory at the top level of the repository and
//! reads each pattern from there. HW-DR-0128 states what a root below that
//! top level writes, and this module implements it. [`Projections::prefix`]
//! is the root's `git rev-parse --show-prefix`, such as `ctx/`. An output
//! under a directory of [`RULE_DIRECTORIES`] moves to the top level with the
//! prefix after that directory, so `.github/instructions/{name}.instructions.md`
//! writes `.github/instructions/ctx/api-design.instructions.md` there. Its
//! path in the plan is relative to the root, as every output's is, so it opens
//! with one `../` for each directory of the prefix. Each pattern and the
//! source path in the body gain the prefix, and the link is counted from the
//! file's directory at the top level. [`measure`] renders these bytes, so the
//! budget reads what `generate` writes. An empty prefix places every output
//! where it was, byte for byte, and so does an output under no rule directory.
use crate::copy::{self, section};
use crate::profile::Admission;
use crate::{
    label, shelf_index, shelf_of, Budget, Declaration, Kind, Output, Pathless, Plan, Projections,
    Unwritten,
};
use headwater_census::census::Census;
use headwater_census::harness::{DIRECTORY_FILE, RULE_DIRECTORIES};
use headwater_check::lifecycle_state::Standing;
use headwater_graph::anchors::{fill_target, normalize, CONSUMER};
use headwater_graph::declarations::Direction;
use headwater_graph::edges::Problem;
use headwater_graph::Target;
use headwater_query::Surface;
use std::collections::{BTreeMap, BTreeSet};

/// The placeholder for the source's file stem in `output`.
pub(crate) const NAME: &str = "{name}";

/// The placeholder for the source's identifier in `output` (HW-DR-0171).
pub(crate) const ID: &str = "{id}";

/// The placeholder for the name of the directory that holds the source in
/// `output` (HW-DR-0171).
pub(crate) const FOLDER: &str = "{folder}";

/// Every placeholder that [`filled`] fills.
pub(crate) const FILLED: [&str; 3] = [NAME, ID, FOLDER];

/// Every placeholder in `output`, in order: a `{`, one or more ASCII letters,
/// digits, `_` or `-`, and a `}`. Any other brace is text.
pub(crate) fn placeholders(output: &str) -> Vec<&str> {
    let mut found = Vec::new();
    let mut rest = output;
    let mut at = 0;
    while let Some(open) = rest.find('{') {
        let after = &rest[open + 1..];
        let length = after
            .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_' || c == '-'))
            .unwrap_or(after.len());
        let start = at + open;
        if length > 0 && after[length..].starts_with('}') {
            found.push(&output[start..start + length + 2]);
            at = start + length + 2;
        } else {
            at = start + 1;
        }
        rest = &output[at..];
    }
    found
}

/// `output` with each placeholder of [`FILLED`] filled for the source at
/// `path` whose identifier is `id`, or why the source cannot fill one.
///
/// One pass, so a value that holds a placeholder is never filled again. Any
/// other placeholder stays as it is: the reader refuses it before a plan is
/// made, and `{dir}` is the per-directory form's (HW-DR-0140).
pub(crate) fn filled(output: &str, path: &str, id: Option<&str>) -> Result<String, String> {
    let mut expanded = String::new();
    let mut from = 0;
    for placeholder in placeholders(output) {
        let start = from + output[from..].find(placeholder).unwrap_or(0);
        expanded.push_str(&output[from..start]);
        from = start + placeholder.len();
        let value = match placeholder {
            NAME => {
                let name = shelf_index::file_name(path);
                name.strip_suffix(".md").unwrap_or(&name).to_string()
            }
            FOLDER => match path.rsplit_once('/') {
                Some((directory, _)) => directory
                    .rsplit('/')
                    .next()
                    .unwrap_or(directory)
                    .to_string(),
                None => {
                    return Err(format!(
                        "is at the root of the corpus, so it has no folder to fill `{FOLDER}`"
                    ))
                }
            },
            ID => match id {
                None => {
                    return Err(format!(
                        "declares no identifier, so it has none to fill `{ID}`"
                    ))
                }
                Some(id) if id.is_empty() || id.starts_with('.') || id.contains(['/', '\\']) => {
                    return Err(format!(
                        "has the identifier `{id}`, which is not one file name, so it cannot \
                         fill `{ID}`"
                    ))
                }
                Some(id) => id.to_string(),
            },
            other => other.to_string(),
        };
        expanded.push_str(&value);
    }
    expanded.push_str(&output[from..]);
    Ok(expanded)
}

/// The placeholder for a governed directory in `output` (HW-DR-0140).
pub(crate) const DIR: &str = "{dir}";

/// The relation a source governs code by.
const GOVERNS: &str = "governs";

/// The directory Claude Code reads path-scoped rules from, relative to the
/// repository root. An output under it is written in the Claude Code form
/// (HW-DR-0124).
pub(crate) const CLAUDE_RULES: &str = ".claude/rules/";

/// Whether `output` writes one `AGENTS.md` in each governed directory
/// (HW-DR-0140). Only the exact template `{dir}/AGENTS.md` does.
pub(crate) fn per_directory(output: &str) -> bool {
    output
        .strip_prefix(DIR)
        .and_then(|rest| rest.strip_prefix('/'))
        == Some(DIRECTORY_FILE)
}

/// Where the rule file of one source lands, for a root whose path below the
/// top level of its work tree is a given prefix (HW-DR-0128).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Placed {
    /// The path in the plan, relative to the root, as every output's is.
    pub(crate) path: String,
    /// The same file, relative to the top level of the work tree.
    pub(crate) top: String,
    /// What each pattern and the source path gain: the prefix where the file
    /// moved to the top level, and nothing where it did not.
    pub(crate) prefix: String,
}

/// Where the rule file at `expanded`, an output [`filled`] for one source,
/// lands under a root whose `git rev-parse --show-prefix` is `prefix`.
///
/// An output under a rule directory, under a root below the top level, moves
/// to the top level with the prefix after that directory. Every other output
/// stays where its declaration puts it, relative to the root, and so does
/// every output of a root at the top level or outside a work tree.
pub(crate) fn placed(expanded: &str, prefix: &str) -> Placed {
    let expanded = expanded.to_string();
    let under = RULE_DIRECTORIES.iter().find_map(|directory| {
        expanded
            .strip_prefix(directory)
            .and_then(|rest| rest.strip_prefix('/'))
            .map(|rest| (directory, rest))
    });
    match under {
        Some((directory, rest)) if !prefix.is_empty() => {
            let top = format!("{directory}/{prefix}{rest}");
            Placed {
                path: format!("{}{top}", above(prefix)),
                top,
                prefix: prefix.to_string(),
            }
        }
        _ => Placed {
            path: expanded.clone(),
            top: expanded,
            prefix: String::new(),
        },
    }
}

/// One `../` for each directory of `prefix`: the walk from the root up to the
/// top level of its work tree. Empty for an empty prefix.
pub(crate) fn above(prefix: &str) -> String {
    prefix
        .split('/')
        .filter(|directory| !directory.is_empty())
        .map(|_| "../")
        .collect()
}

/// The front-matter form of one rule file, chosen by the directory of its
/// output, because a harness reads a rule file by its directory (HW-DR-0124).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Form {
    /// `applyTo`, the patterns joined by `,`, which GitHub Copilot reads.
    Copilot,
    /// `paths`, a list of translated patterns, which Claude Code reads.
    Claude,
}

impl Form {
    fn of(output: &str) -> Form {
        if output.starts_with(CLAUDE_RULES) {
            Form::Claude
        } else {
            Form::Copilot
        }
    }
}

/// What becomes of one rule under the declaration's budget.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fate {
    /// Written.
    Written,
    /// Not written, because the file alone is past `per_file`.
    OverFile,
    /// Not written, because the rules before it in the reading order already
    /// fill `aggregate`.
    Pruned,
}

/// One rule this declaration would write if no budget bound it.
#[derive(Clone, Debug)]
pub struct Candidate {
    /// The path of the rule file.
    pub path: String,
    /// The source document it points at.
    pub source: String,
    /// The rendered file, marker included.
    pub bytes: String,
    pub fate: Fate,
    /// The name of the section copied into the file, which is a layer a
    /// finding names to trim (HW-DR-0174). `None` where none was copied.
    pub section: Option<String>,
}

impl Candidate {
    /// The size the budget reads: the bytes of the file as written.
    pub fn size(&self) -> u64 {
        self.bytes.len() as u64
    }
}

/// Every rule one declaration would write, held against its budget.
///
/// The emitter and the check rule both read this, so the file `generate`
/// withholds and the file the finding names are one measurement.
#[derive(Clone, Debug)]
pub struct Measured {
    /// Every rule with a path of its own, in derived reading precedence of
    /// its source: a nucleus before its satellite, and a governing document
    /// before the one it governs.
    pub candidates: Vec<Candidate>,
    /// The paths two sources share, which neither writes. Not measured,
    /// because neither is a rule.
    pub collisions: Vec<Unwritten>,
    /// The sources that hold a placeholder of the output they cannot fill,
    /// each at the source's own path, because the output names none for it
    /// (HW-DR-0171). Not measured, because none is a rule.
    pub unfilled: Vec<Unwritten>,
    /// The sources that hold no section of the name the declaration copies,
    /// each at the source's own path. Each one's rule is written with the
    /// pointer alone and is measured, so the run passes (HW-DR-0174).
    pub lacking: Vec<Unwritten>,
    /// The `governs` targets of an admitted source that no rule file states,
    /// each at the source's own path: a target that binds nothing, and, in the
    /// per-directory form, a pattern for the consumers of the corpus that
    /// matches nothing here (HW-DR-0210). The run passes.
    pub left_out: Vec<Unwritten>,
    /// The path of every source of [`Measured::collisions`] and
    /// [`Measured::unfilled`]: the sources the output gives no path of their
    /// own, which [`Plan::unserved`] fails the run for (HW-DR-0171).
    pub unserved: Vec<String>,
    /// The paths of the sources whose patterns the output's form cannot
    /// state, which are not written and are pruned: a Claude Code rule over a
    /// pattern that holds `{` or `\` (HW-DR-0124). Not measured, because
    /// neither is a rule.
    pub untranslatable: Vec<Unwritten>,
    /// The patterns a per-directory output does not write, because their
    /// directory is the root, where a file loads in every session
    /// (HW-DR-0140). Not pruned, because no run writes that path.
    pub withheld: Vec<Unwritten>,
    /// The paths the sources that the filter withholds would own, which are
    /// pruned. A path here can also be the path of an admitted source, so the
    /// plan drops each one that it writes (#2989). Not reported, because the
    /// declaration asked for it. In the per-directory form it also holds each
    /// path that a pattern of [`Measured::left_out`] would have, so that a
    /// file from when the pattern matched is removed.
    pub filtered: Vec<String>,
    /// Whether the filter withheld a document and left no source, which the
    /// plan reports at the declaration (#2989).
    pub filtered_out: bool,
    /// Whether each candidate is one entry of a per-directory file, so that
    /// several candidates share one path (HW-DR-0140).
    pub per_directory: bool,
    /// The bytes of every candidate that is not past `per_file`, together.
    pub total: u64,
    pub budget: Option<Budget>,
}

/// Measure every rule of one declaration and settle its fate.
///
/// A rule past `per_file` is withheld. The rest stand in derived reading
/// precedence, and the prune drops them from the satellite end until the
/// total is at or under `aggregate`, which keeps the longest head of the
/// order that fits. A smaller rule further down is not admitted into the gap,
/// because that would keep a satellite and drop its nucleus. HW-DR-0115 says
/// why the order is the one `route` and `explain` already give.
///
/// `prefix` is the root's path below the top level of its work tree, which
/// [`Projections::prefix`] carries, and [`placed`] says what it moves.
///
/// `Err` where the output names neither `{name}` nor `{id}` and is not
/// `{dir}/AGENTS.md`, or holds `{dir}` in any other template, which is no
/// measurement at all. [`emit`] fails the run on either one.
pub fn measure(
    surface: &Surface<'_>,
    census: &Census,
    declaration: &Declaration,
    prefix: &str,
) -> Result<Measured, Unwritten> {
    if declaration.output.contains(DIR) && !per_directory(&declaration.output) {
        return Err(Unwritten {
            at: declaration.output.clone(),
            kind: Kind::AgentRules,
            reason: format!(
                "the output holds `{DIR}`, and HW-DR-0140 admits it only as the whole \
                 template `{DIR}/{DIRECTORY_FILE}`, the file Codex reads in each directory. \
                 Write `{DIR}/{DIRECTORY_FILE}`, or name the file by `{NAME}`"
            ),
        });
    }
    if !declaration.output.contains(NAME)
        && !declaration.output.contains(ID)
        && !per_directory(&declaration.output)
    {
        return Err(Unwritten {
            at: declaration.output.clone(),
            kind: Kind::AgentRules,
            reason: format!(
                "the output names no `{NAME}` and no `{ID}`, so every source would own this \
                 one path. HW-DR-0115 writes one file for each source, named by its file stem, \
                 and HW-DR-0171 admits its identifier too"
            ),
        });
    }

    let filter = &declaration.membership.filter;
    let (admitted, refused): (Vec<_>, Vec<_>) = surface
        .documents()
        .into_iter()
        .filter(|document| {
            declaration.shelves.is_empty()
                || shelf_of(document.path, surface)
                    .is_some_and(|shelf| declaration.shelves.contains(&shelf.name))
        })
        .partition(|document| {
            filter.admits(&declaration.membership.name, document.facets) == Admission::Carried
        });
    let withheld_any = !refused.is_empty();
    let left_out = unstated(surface, declaration, &admitted, prefix);
    let mut sources = governing(surface, admitted);
    let filtered_out = withheld_any && sources.is_empty();
    let filtered: BTreeSet<String> = governing(surface, refused)
        .iter()
        .flat_map(|(document, patterns)| paths_of(declaration, document, patterns, prefix))
        .collect();
    let filtered: Vec<String> = filtered.into_iter().collect();
    sources.sort_by(|a, b| a.0.path.cmp(b.0.path));
    if per_directory(&declaration.output) {
        let mut measured = directories(surface, declaration, sources);
        measured.filtered.extend(filtered);
        measured.filtered_out = filtered_out;
        measured.left_out.extend(left_out);
        return Ok(measured);
    }

    let mut by_path: BTreeMap<String, Vec<_>> = BTreeMap::new();
    let mut unfilled = Vec::new();
    let mut unserved = Vec::new();
    for (document, patterns) in sources {
        let expanded = match filled(&declaration.output, document.path, document.id) {
            Ok(expanded) => expanded,
            Err(why) => {
                unserved.push(document.path.to_string());
                unfilled.push(Unwritten {
                    at: document.path.to_string(),
                    kind: Kind::AgentRules,
                    reason: format!(
                        "this source {why}, so `{}` names no rule path for it and no file is \
                         written. HW-DR-0171 fails the run for it. Change the output template",
                        declaration.output
                    ),
                });
                continue;
            }
        };
        let placed = placed(&expanded, prefix);
        let mut stated: Vec<String> = Vec::new();
        for governed in patterns {
            let pattern = stated_as(governed.pattern, governed.consumer, &placed.prefix);
            if !stated.contains(&pattern) {
                stated.push(pattern);
            }
        }
        by_path
            .entry(placed.path.clone())
            .or_default()
            .push((document, stated, placed));
    }

    // The parsed source of each row, read only where a section is copied.
    let parsed: BTreeMap<&str, &headwater_doc::Document> = match declaration.copy_section {
        Some(_) => census
            .rows
            .iter()
            .filter_map(|row| Some((row.path.as_str(), row.document.as_deref()?)))
            .collect(),
        None => BTreeMap::new(),
    };
    let form = Form::of(&declaration.output);
    let mut lacking = Vec::new();
    let mut copied: BTreeMap<String, String> = BTreeMap::new();
    let mut collisions = Vec::new();
    let mut untranslatable = Vec::new();
    let mut pointers = Vec::new();
    let mut rendered: BTreeMap<String, (String, String)> = BTreeMap::new();
    for (path, owners) in by_path {
        if let [(document, patterns, placed)] = owners.as_slice() {
            if let Some(refused) = untranslated(form, patterns) {
                untranslatable.push(Unwritten {
                    at: path,
                    kind: Kind::AgentRules,
                    reason: format!(
                        "`{}` governs `{refused}`, and Claude Code documents no escape for a \
                         literal `{{` or `\\` in a rule's `paths`, so the rule would load on \
                         files the document does not govern. HW-DR-0124 withholds it. \
                         Write the pattern without the character, or declare a Copilot output",
                        document.path
                    ),
                });
                continue;
            }
            let pointer = surface.pointer(document);
            // A retired source has no rule to copy, and it is owed no section
            // (#2775).
            let copied_name = declaration
                .copy_section
                .as_deref()
                .filter(|_| !pointer.lifecycle.retired());
            let text = match copied_name {
                None => None,
                Some(name) => {
                    let found = parsed
                        .get(document.path)
                        .and_then(|parsed| section(parsed, name))
                        .map(|found| {
                            let (text, left) = relinked(
                                &found,
                                &format!("{}{}", placed.prefix, document.path),
                                placed,
                            );
                            for link in left {
                                lacking.push(Unwritten {
                                    at: document.path.to_string(),
                                    kind: Kind::AgentRules,
                                    reason: format!(
                                        "the section `{name}` holds the link `{link}`, and its \
                                         rule file leaves it as written, so it does not resolve \
                                         from the rule file. HW-DR-0174 names it here. Write it \
                                         as a Markdown link with a plain destination"
                                    ),
                                });
                            }
                            text
                        });
                    if found.is_none() {
                        lacking.push(Unwritten {
                            at: document.path.to_string(),
                            kind: Kind::AgentRules,
                            reason: format!(
                                "this source has no section headed `{name}`, so its rule file \
                                 holds the pointer alone. HW-DR-0174 writes it and names it \
                                 here. Add the section, or leave the rule a pointer"
                            ),
                        });
                    } else {
                        copied.insert(pointer.path.clone(), name.to_string());
                    }
                    found
                }
            };
            rendered.insert(
                pointer.path.clone(),
                (
                    path.clone(),
                    render(
                        form,
                        placed,
                        &pointer,
                        &replacements(surface, &pointer),
                        patterns,
                        text.as_deref(),
                    ),
                ),
            );
            pointers.push(pointer);
            continue;
        }
        let named: Vec<String> = owners
            .iter()
            .map(|(document, _, _)| format!("`{}`", document.path))
            .collect();
        unserved.extend(
            owners
                .iter()
                .map(|(document, _, _)| document.path.to_string()),
        );
        let reason = match declaration.output.contains(NAME)
            && !declaration.output.contains(ID)
            && !declaration.output.contains(FOLDER)
        {
            true => format!(
                "{} share one file stem and so one rule path. HW-DR-0115 refuses, and does \
                 not overwrite, so neither is written. Add `{FOLDER}` or `{ID}` to the output \
                 template, or rename one of them",
                named.join(" and ")
            ),
            false => format!(
                "{} fill `{}` with one rule path. HW-DR-0115 refuses, and does not \
                 overwrite, so neither is written. Change the output template, or rename one \
                 of them",
                named.join(" and "),
                declaration.output
            ),
        };
        collisions.push(Unwritten {
            at: path,
            kind: Kind::AgentRules,
            reason,
        });
    }

    surface.by_precedence(&mut pointers);
    let mut candidates: Vec<Candidate> = pointers
        .into_iter()
        .filter_map(|pointer| {
            let (path, bytes) = rendered.remove(&pointer.path)?;
            Some(Candidate {
                path,
                section: copied.remove(&pointer.path),
                source: pointer.path,
                bytes,
                fate: Fate::Written,
            })
        })
        .collect();

    let mut total = 0;
    if let Some(budget) = declaration.budget {
        for candidate in &mut candidates {
            if candidate.size() > budget.per_file {
                candidate.fate = Fate::OverFile;
            }
        }
        let mut kept = 0;
        let mut full = false;
        for candidate in &mut candidates {
            if candidate.fate == Fate::OverFile {
                continue;
            }
            total += candidate.size();
            if full || kept + candidate.size() > budget.aggregate {
                full = true;
                candidate.fate = Fate::Pruned;
                continue;
            }
            kept += candidate.size();
        }
    } else {
        total = candidates.iter().map(Candidate::size).sum();
    }

    Ok(Measured {
        candidates,
        collisions,
        unfilled,
        lacking,
        left_out,
        unserved,
        untranslatable,
        withheld: Vec::new(),
        filtered,
        filtered_out,
        per_directory: false,
        total,
        budget: declaration.budget,
    })
}

/// One bound `governs` pattern of a source.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Governed {
    /// The pattern, without the mark of a pattern for the consumers.
    pattern: String,
    /// Whether the pattern is for the consumers of the corpus (HW-DR-0210).
    consumer: bool,
    /// Whether it matches an entry of this tree other than the per-directory
    /// file it would have. Always true for a pattern that is not for the
    /// consumers.
    matches: bool,
}

/// One line for each `governs` target of `documents` that declares no edge or
/// binds nothing, and that the rule file does not state for another target of
/// the same source (HW-DR-0210).
fn unstated(
    surface: &Surface<'_>,
    declaration: &Declaration,
    documents: &[headwater_query::Document<'_>],
    prefix: &str,
) -> Vec<Unwritten> {
    let mut out: Vec<Unwritten> = Vec::new();
    for document in documents {
        let lost = lost_targets(surface, document.path);
        if lost.is_empty() {
            continue;
        }
        let bound = patterns(surface, document.path);
        let unwritten = match bound.is_empty() {
            true => ", and no target of this source binds, so no file is written for it",
            false => "",
        };
        // The file of a name form, and the prefix its patterns take. A
        // per-directory file has one path for each target and no prefix.
        let named = match per_directory(&declaration.output) {
            true => None,
            false => Some(
                filled(&declaration.output, document.path, document.id).map_or_else(
                    |_| (declaration.output.clone(), String::new()),
                    |expanded| {
                        let placed = placed(&expanded, prefix);
                        (placed.path, placed.prefix)
                    },
                ),
            ),
        };
        let prefix = named.as_ref().map_or("", |(_, prefix)| prefix.as_str());
        let stated: BTreeSet<String> = bound
            .into_iter()
            .filter(|governed| {
                named.is_some() || (governed.matches && !directory_of(&governed.pattern).is_empty())
            })
            .map(|governed| stated_as(governed.pattern, governed.consumer, prefix))
            .collect();
        for (target, loss) in lost {
            let read = fill_target(target, surface.graph().named_roots())
                .and_then(|(filled, consumer)| Ok((normalize(&filled)?, consumer)));
            if let Ok((pattern, consumer)) = read {
                if stated.contains(&stated_as(pattern, consumer, prefix)) {
                    continue;
                }
            }
            let file = match &named {
                Some((file, _)) => file.clone(),
                None => directory_path(surface, target),
            };
            let (how, remedy) = match loss {
                Loss::Target if target.trim().starts_with(CONSUMER) => (
                    ", which binds nothing here",
                    "`headwater check` says why it binds nothing. Correct the target".to_string(),
                ),
                Loss::Target => (
                    ", which binds nothing here",
                    format!(
                        "`headwater check` says why it binds nothing. Correct the target, or open \
                         it with `{CONSUMER}/` where it is a pattern for the consumers of this \
                         corpus"
                    ),
                ),
                Loss::List => (
                    " in a list that binds nothing here",
                    format!(
                        "`headwater check` names the member that binds nothing. Correct that \
                         member. A member for the consumers of this corpus opens with \
                         `{CONSUMER}/`"
                    ),
                ),
                Loss::Repeated => (
                    ", which repeats another target of it and adds no edge",
                    "`headwater check` reports the repeat. Delete one of the two, or write both \
                     in one list"
                        .to_string(),
                ),
            };
            let line = Unwritten {
                at: document.path.to_string(),
                kind: Kind::AgentRules,
                reason: format!(
                    "this source governs `{target}`{how}, so `{file}` does not state \
                     it{unwritten}. HW-DR-0210 names it here, and {remedy}"
                ),
            };
            if !out.contains(&line) {
                out.push(line);
            }
        }
    }
    out
}

/// A pattern as a rule file holds it, before the form translates it. The
/// prefix is the folder of this root in this repository, so a pattern for the
/// consumers never takes it (HW-DR-0210).
fn stated_as(pattern: String, consumer: bool, prefix: &str) -> String {
    match consumer {
        true => pattern,
        false => format!("{prefix}{pattern}"),
    }
}

/// The per-directory file that a target which binds nothing would have.
fn directory_path(surface: &Surface<'_>, target: &str) -> String {
    let directory = fill_target(target, surface.graph().named_roots())
        .and_then(|(filled, _)| normalize(&filled))
        .map(|pattern| directory_of(&pattern))
        .unwrap_or_default();
    match directory.as_str() {
        "" => DIRECTORY_FILE.to_string(),
        directory => format!("{directory}/{DIRECTORY_FILE}"),
    }
}

/// Each document that governs a path, with the patterns it declares.
fn governing<'a>(
    surface: &Surface<'_>,
    documents: Vec<headwater_query::Document<'a>>,
) -> Vec<(headwater_query::Document<'a>, Vec<Governed>)> {
    documents
        .into_iter()
        .filter_map(|document| {
            let patterns = patterns(surface, document.path);
            (!patterns.is_empty()).then_some((document, patterns))
        })
        .collect()
}

/// Every path that `declaration` gives `document` when nothing withholds it:
/// one file in a name form, and one for each governed directory below the root
/// in the per-directory form. Empty for a source that cannot fill the output,
/// which no run ever wrote.
fn paths_of(
    declaration: &Declaration,
    document: &headwater_query::Document<'_>,
    patterns: &[Governed],
    prefix: &str,
) -> Vec<String> {
    if per_directory(&declaration.output) {
        return patterns
            .iter()
            .map(|governed| directory_of(&governed.pattern))
            .filter(|directory| !directory.is_empty())
            .map(|directory| format!("{directory}/{DIRECTORY_FILE}"))
            .collect();
    }
    filled(&declaration.output, document.path, document.id)
        .map(|expanded| placed(&expanded, prefix).path)
        .into_iter()
        .collect()
}

/// The directory a `governs` pattern maps to, relative to the root: its
/// segments before the first that holds `*` or `?`, the two characters the
/// pattern language reads as a wildcard. A pattern with neither names one
/// path, and maps to its parent. Empty for the root itself (HW-DR-0140).
fn directory_of(pattern: &str) -> String {
    let segments: Vec<&str> = pattern.split('/').collect();
    let end = segments
        .iter()
        .position(|segment| segment.contains(['*', '?']))
        .unwrap_or(segments.len().saturating_sub(1));
    segments[..end]
        .iter()
        .filter(|segment| !segment.is_empty())
        .copied()
        .collect::<Vec<_>>()
        .join("/")
}

/// The opening of every per-directory file, before its first entry: the
/// marker in front matter, as [`render`] writes it, and one sentence that
/// says what the entries are.
fn directory_head() -> String {
    format!(
        "---\n{}\n---\n\nEach document below governs files in this directory or below it. \
         Read the document before you edit a file that it governs.\n\n",
        headwater_mark::marker_member(Kind::AgentRules.name())
    )
}

/// One entry of the per-directory file in `directory`: the pointer to one
/// source, with the patterns of that source that map to the directory, so
/// that a reader can tell which files of the directory it governs. The entry
/// of a retired source sends the reader to what replaced it (#2775).
fn directory_entry(
    directory: &str,
    pointer: &headwater_query::Pointer,
    replacements: &[headwater_query::Pointer],
    patterns: &[String],
) -> String {
    let link = shelf_index::link_destination(&shelf_index::relative(directory, &pointer.path));
    let named: Vec<String> = patterns
        .iter()
        .map(|pattern| format!("`{pattern}`"))
        .collect();
    let governs = match pointer.lifecycle.retired() {
        true => "no longer governs",
        false => "governs",
    };
    let mut out = format!(
        "- [{}]({link}) ({}) {governs} {}.",
        shelf_index::link_text(&label(pointer)),
        shelf_index::code_span(&pointer.path),
        named.join(", ")
    );
    if pointer.lifecycle.retired() {
        out.push_str(&retired(pointer, replacements, |path| {
            (
                shelf_index::link_destination(&shelf_index::relative(directory, path)),
                path.to_string(),
            )
        }));
        out.push_str(match replacements {
            _ if dead_end(replacements) => {
                " None of these documents is in force. Do not take a rule from them.\n"
            }
            [] => " Do not take a rule from that document.\n",
            [_] => " Read the replacement in its place.\n",
            _ => " Read the replacements in its place.\n",
        });
        return out;
    }
    if let Some(summary) = pointer.summary.as_deref() {
        out.push_str(&format!(" {summary}"));
    }
    if pointer.unwarranted {
        out.push_str(" No person has accepted that document.");
    }
    out.push_str(&unlive(pointer));
    out.push('\n');
    out
}

/// The documents that replaced a retired source, as pointers, so that a rule
/// file can name each one and say whether a person accepted it. Empty for
/// every other source.
fn replacements(
    surface: &Surface<'_>,
    pointer: &headwater_query::Pointer,
) -> Vec<headwater_query::Pointer> {
    pointer
        .lifecycle
        .replaced_by
        .iter()
        .filter_map(|successor| surface.find(&successor.path))
        .map(|document| surface.pointer(&document))
        .collect()
}

/// Whether a source was replaced and no replacement is in force, so that a rule
/// file has no document to send the agent to. [`headwater_query::Lifecycle`]
/// names a live end alone where one exists, so the replacements are all live
/// or none is.
fn dead_end(replacements: &[headwater_query::Pointer]) -> bool {
    !replacements.is_empty() && !replacements.iter().any(|it| it.lifecycle.live())
}

/// What a rule file says of a replacement that is not in force: its state, or
/// that another document replaced it where its state is still a live one.
fn out_of_force(replacement: &headwater_query::Pointer) -> String {
    let lifecycle = &replacement.lifecycle;
    match &lifecycle.state {
        _ if lifecycle.live() => String::new(),
        Some(state) if lifecycle.standing != Some(Standing::Live) => {
            format!(", whose state is `{state}`")
        }
        _ => ", which another document replaced".to_string(),
    }
}

/// The sentence of a retired source: its state, and each document that
/// replaced it as a link, or that no replacement in force is named (#2775,
/// #2404). It stands where the
/// summary of a live source stands, because that summary states the replaced
/// ruling as a fact.
///
/// `place` gives the link and the shown path of a document, counted from the
/// file. A state that is still live is left out: the supersession landed and
/// `check --fix` has not yet moved the state, and the replacement says enough.
fn retired(
    pointer: &headwater_query::Pointer,
    replacements: &[headwater_query::Pointer],
    place: impl Fn(&str) -> (String, String),
) -> String {
    let state = pointer
        .lifecycle
        .state
        .as_deref()
        .filter(|_| pointer.lifecycle.standing != Some(Standing::Live));
    let named: Vec<String> = replacements
        .iter()
        .map(|replacement| {
            let (link, shown) = place(&replacement.path);
            format!(
                "[{}]({link}) ({}{}{})",
                shelf_index::link_text(&label(replacement)),
                shelf_index::code_span(&shown),
                out_of_force(replacement),
                match replacement.unwarranted {
                    true => ", which no person has accepted",
                    false => "",
                }
            )
        })
        .collect();
    match (state, named.is_empty()) {
        (Some(state), true) => {
            format!(" Its state is `{state}`, and no replacement in force is named.")
        }
        (Some(state), false) => format!(
            " Its state is `{state}`, and {} replaced it.",
            named.join(" and ")
        ),
        (None, true) => " No replacement in force is named.".to_string(),
        (None, false) => format!(" {} replaced it.", named.join(" and ")),
    }
}

/// The sentence of a source that is not retired and not live, such as a
/// draft. Empty for a live one.
fn unlive(pointer: &headwater_query::Pointer) -> String {
    match &pointer.lifecycle.state {
        Some(state) if !pointer.lifecycle.live() => {
            format!(" Its state is `{state}`, which is not a live state.")
        }
        _ => String::new(),
    }
}

/// The bytes of the per-directory file that holds `entries`, in order.
pub(crate) fn directory_file<'e>(entries: impl Iterator<Item = &'e str>) -> String {
    let mut out = directory_head();
    for entry in entries {
        out.push_str(entry);
    }
    out
}

/// Measure a per-directory output (HW-DR-0140): one candidate for each pair
/// of a source and a directory that one of its patterns maps to, in derived
/// reading precedence of the sources, and in path order of the directories of
/// one source. The bytes of a candidate are its entry alone, and
/// [`directory_file`] adds the head once for each file.
///
/// `per_file` bounds one directory file, its head included: the entries of
/// one file are admitted in the reading order, and the first that does not
/// fit drops it and every entry after it, as [`measure`] drops a satellite
/// before its nucleus. `aggregate` bounds every file together, and the prune
/// drops entries from the satellite end of the global order. A file with no
/// entry left is not written. A pattern whose directory is the root is
/// withheld. A pattern for the consumers that matches nothing here is left out,
/// because its file would make a directory for code that this corpus does not
/// hold, and the path it would have is pruned (HW-DR-0210).
fn directories<'a>(
    surface: &Surface<'a>,
    declaration: &Declaration,
    sources: Vec<(headwater_query::Document<'a>, Vec<Governed>)>,
) -> Measured {
    let mut withheld = Vec::new();
    let mut left_out = Vec::new();
    let mut stale = BTreeSet::new();
    let mut mapped: BTreeMap<String, BTreeMap<String, Vec<String>>> = BTreeMap::new();
    let mut pointers = Vec::new();
    for (document, patterns) in sources {
        let mut by_directory: BTreeMap<String, Vec<String>> = BTreeMap::new();
        let mut top = Vec::new();
        for Governed {
            pattern, matches, ..
        } in patterns
        {
            let directory = directory_of(&pattern);
            if !matches {
                let file = match directory.is_empty() {
                    true => DIRECTORY_FILE.to_string(),
                    false => {
                        let file = format!("{directory}/{DIRECTORY_FILE}");
                        stale.insert(file.clone());
                        file
                    }
                };
                left_out.push(Unwritten {
                    at: document.path.to_string(),
                    kind: Kind::AgentRules,
                    reason: format!(
                        "this source governs `{pattern}` for the consumers of this corpus, and \
                         no other file here matches it, so `{file}` does not state it. \
                         HW-DR-0210 makes no directory for code that this corpus does not hold. \
                         Declare an output with `{NAME}` to give the pattern to a consumer"
                    ),
                });
                continue;
            }
            if directory.is_empty() {
                top.push(format!("`{pattern}`"));
                continue;
            }
            let held = by_directory.entry(directory).or_default();
            if !held.contains(&pattern) {
                held.push(pattern);
            }
        }
        if !top.is_empty() {
            withheld.push(Unwritten {
                at: DIRECTORY_FILE.to_string(),
                kind: Kind::AgentRules,
                reason: format!(
                    "`{}` governs {}, whose directory is the root. Codex reads an \
                     `{DIRECTORY_FILE}` there in every session, so a pointer there is \
                     standing context and not scoped context. HW-DR-0140 withholds it. \
                     Govern a path below the root",
                    document.path,
                    top.join(", ")
                ),
            });
        }
        if by_directory.is_empty() {
            continue;
        }
        let pointer = surface.pointer(&document);
        mapped.insert(pointer.path.clone(), by_directory);
        pointers.push(pointer);
    }
    surface.by_precedence(&mut pointers);

    let mut candidates = Vec::new();
    for pointer in &pointers {
        let Some(by_directory) = mapped.remove(&pointer.path) else {
            continue;
        };
        let replacing = replacements(surface, pointer);
        for (directory, patterns) in by_directory {
            candidates.push(Candidate {
                path: format!("{directory}/{DIRECTORY_FILE}"),
                source: pointer.path.clone(),
                bytes: directory_entry(&directory, pointer, &replacing, &patterns),
                fate: Fate::Written,
                section: None,
            });
        }
    }

    let head = directory_head().len() as u64;
    let mut total = 0;
    match declaration.budget {
        Some(budget) => {
            let mut filled: BTreeMap<String, (u64, bool)> = BTreeMap::new();
            for candidate in &mut candidates {
                let (size, full) = filled
                    .entry(candidate.path.clone())
                    .or_insert((head, false));
                if *full || *size + candidate.size() > budget.per_file {
                    *full = true;
                    candidate.fate = Fate::OverFile;
                    continue;
                }
                *size += candidate.size();
            }
            // `counted` holds the files whose head `total` has read, and
            // `opened` the files whose head the kept entries already paid.
            let mut counted: BTreeSet<String> = BTreeSet::new();
            let mut opened: BTreeSet<String> = BTreeSet::new();
            let mut kept = 0;
            let mut full = false;
            for candidate in &mut candidates {
                if candidate.fate == Fate::OverFile {
                    continue;
                }
                let opening = |set: &BTreeSet<String>| match set.contains(&candidate.path) {
                    true => 0,
                    false => head,
                };
                total += candidate.size() + opening(&counted);
                let cost = candidate.size() + opening(&opened);
                counted.insert(candidate.path.clone());
                if full || kept + cost > budget.aggregate {
                    full = true;
                    candidate.fate = Fate::Pruned;
                    continue;
                }
                kept += cost;
                opened.insert(candidate.path.clone());
            }
        }
        None => {
            let files: BTreeSet<&str> = candidates
                .iter()
                .map(|candidate| candidate.path.as_str())
                .collect();
            total = candidates.iter().map(Candidate::size).sum::<u64>() + head * files.len() as u64;
        }
    }

    Measured {
        candidates,
        collisions: Vec::new(),
        unfilled: Vec::new(),
        lacking: Vec::new(),
        left_out,
        unserved: Vec::new(),
        untranslatable: Vec::new(),
        withheld,
        filtered: stale.into_iter().collect(),
        filtered_out: false,
        per_directory: true,
        total,
        budget: declaration.budget,
    }
}

/// The budget reading of every `agent_rules` declaration that states a budget,
/// for the check rule `projection.budget.exceeded` (#2090).
///
/// A declaration with no budget gives no reading, because `taxonomy validate`
/// refuses it, and one whose output names no `{name}` gives none, because the
/// plan already refuses it.
pub fn readings(
    surface: &Surface<'_>,
    census: &Census,
    projections: &Projections,
) -> Vec<headwater_check::agent_budget::Reading> {
    projections
        .declared
        .iter()
        .enumerate()
        .filter(|(_, declaration)| declaration.kind == Kind::AgentRules)
        .filter_map(|(index, declaration)| {
            let budget = declaration.budget?;
            let measured = measure(surface, census, declaration, &projections.prefix).ok()?;
            let mut over: Vec<headwater_check::agent_budget::Over> = match measured.per_directory {
                true => over_directories(&measured),
                false => measured
                    .candidates
                    .iter()
                    .filter(|candidate| candidate.fate == Fate::OverFile)
                    .map(|candidate| headwater_check::agent_budget::Over {
                        path: candidate.path.clone(),
                        source: candidate.source.clone(),
                        bytes: candidate.size(),
                        section: candidate.section.clone(),
                    })
                    .collect(),
            };
            over.sort_by(|a, b| a.path.cmp(&b.path));
            Some(headwater_check::agent_budget::Reading {
                index,
                output: declaration.output.clone(),
                per_file: budget.per_file,
                aggregate: budget.aggregate,
                over,
                total: measured.total,
                pruned: measured
                    .candidates
                    .iter()
                    .filter(|candidate| candidate.fate == Fate::Pruned)
                    .count(),
            })
        })
        .collect()
}

/// One reading for each per-directory file that `per_file` cuts short
/// (HW-DR-0140): the bytes the file would hold with the first entry that did
/// not fit, and the source of that entry. One for each file and not one for
/// each entry, because the entries after the first that did not fit are
/// dropped for its sake and not for their own size.
fn over_directories(measured: &Measured) -> Vec<headwater_check::agent_budget::Over> {
    let head = directory_head().len() as u64;
    let mut admitted: BTreeMap<&str, u64> = BTreeMap::new();
    let mut over: Vec<headwater_check::agent_budget::Over> = Vec::new();
    for candidate in &measured.candidates {
        let size = admitted.entry(candidate.path.as_str()).or_insert(head);
        if candidate.fate != Fate::OverFile {
            *size += candidate.size();
            continue;
        }
        if over.iter().any(|reading| reading.path == candidate.path) {
            continue;
        }
        over.push(headwater_check::agent_budget::Over {
            path: candidate.path.clone(),
            source: candidate.source.clone(),
            bytes: *size + candidate.size(),
            section: None,
        });
    }
    over
}

/// The measurement of every `agent_rules` declaration of one plan, taken
/// before any of them emits, and the paths more than one of them names.
pub(crate) struct Measurements {
    /// Each declaration's measurement, by its index in
    /// [`Projections::declared`], until [`emit`] takes it.
    measured: BTreeMap<usize, Result<Measured, Unwritten>>,
    /// Every candidate path two or more declarations name, with the indices
    /// that name it in ascending order.
    shared: BTreeMap<String, Vec<usize>>,
}

impl Measurements {
    pub(crate) fn of(surface: &Surface<'_>, census: &Census, projections: &Projections) -> Self {
        let measured: BTreeMap<usize, Result<Measured, Unwritten>> = projections
            .declared
            .iter()
            .enumerate()
            .filter(|(_, declaration)| declaration.kind == Kind::AgentRules)
            .map(|(index, declaration)| {
                (
                    index,
                    measure(surface, census, declaration, &projections.prefix),
                )
            })
            .collect();
        let mut by_path: BTreeMap<String, Vec<usize>> = BTreeMap::new();
        for (index, result) in &measured {
            let Ok(measured) = result else { continue };
            for candidate in &measured.candidates {
                let indices = by_path.entry(candidate.path.clone()).or_default();
                // A per-directory declaration names one path once for each
                // entry, and it is still one declaration (HW-DR-0140).
                if indices.last() != Some(index) {
                    indices.push(*index);
                }
            }
        }
        by_path.retain(|_, indices| indices.len() > 1);
        Measurements {
            measured,
            shared: by_path,
        }
    }
}

/// Emit the declaration at `index`, from the measurement [`Measurements::of`]
/// took. A path another declaration also names is not written. The
/// declaration with the lowest index prunes it and reports it, once for all of
/// them.
pub(crate) fn emit(
    measurements: &mut Measurements,
    index: usize,
    declaration: &Declaration,
    plan: &mut Plan,
) {
    let Some(result) = measurements.measured.remove(&index) else {
        return;
    };
    let measured = match result {
        Ok(measured) => measured,
        Err(refused) => {
            // Both refusals of `measure` meet here, so neither one can leave
            // the run green (#2500).
            plan.pathless.push(Pathless {
                index,
                output: declaration.output.clone(),
            });
            plan.unwritten.push(refused);
            return;
        }
    };
    let mut written: Vec<Output> = Vec::new();
    let mut withheld: Vec<Unwritten> = Vec::new();
    // The entries of each per-directory file that it writes, in the reading
    // order, and every path that dropped an entry (HW-DR-0140).
    let mut entries: BTreeMap<String, Vec<&str>> = BTreeMap::new();
    let mut dropped: BTreeSet<String> = BTreeSet::new();
    let mut reported: BTreeSet<&str> = BTreeSet::new();
    for candidate in &measured.candidates {
        if let Some(indices) = measurements.shared.get(&candidate.path) {
            // Every declaration names its own source, so the run names each
            // source the shared path leaves with no file (HW-DR-0171).
            plan.unserved.push(candidate.source.clone());
            if indices.first() == Some(&index) && reported.insert(candidate.path.as_str()) {
                plan.pruned.push(candidate.path.clone());
                let named: Vec<String> = indices
                    .iter()
                    .map(|index| format!("`projections.{index}`"))
                    .collect();
                withheld.push(Unwritten {
                    at: candidate.path.clone(),
                    kind: Kind::AgentRules,
                    reason: format!(
                        "{} each name this path, so two budgets would govern one file. \
                         Neither writes it, and a write removes a copy an earlier run left. \
                         Change one output template",
                        named.join(" and ")
                    ),
                });
            }
            continue;
        }
        let budget = measured.budget.unwrap_or(Budget {
            per_file: u64::MAX,
            aggregate: u64::MAX,
        });
        let reason = match candidate.fate {
            Fate::Written if measured.per_directory => {
                entries
                    .entry(candidate.path.clone())
                    .or_default()
                    .push(&candidate.bytes);
                continue;
            }
            Fate::Written => {
                written.push(Output {
                    bytes: candidate.bytes.clone(),
                    path: candidate.path.clone(),
                    kind: Kind::AgentRules,
                    committed: true,
                    declared: Some(declaration.output.clone()),
                });
                continue;
            }
            Fate::OverFile if measured.per_directory => format!(
                "the entry for `{}` would take this file past `budget.per_file`, which is {}, \
                 so it is not written here, and neither is any entry after it. HW-DR-0140 \
                 keeps the longest head of the reading order that fits. Trim the `summary` \
                 of `{}`, or raise `budget.per_file`",
                candidate.source, budget.per_file, candidate.source
            ),
            Fate::OverFile => match &candidate.section {
                None => format!(
                    "the rule for `{}` is {} bytes, and `budget.per_file` is {}, so it is not \
                     written. Trim the `summary` of `{}`, or raise `budget.per_file`",
                    candidate.source,
                    candidate.size(),
                    budget.per_file,
                    candidate.source
                ),
                Some(section) => format!(
                    "the rule for `{}` is {} bytes with its `{section}` section, and \
                     `budget.per_file` is {}, so it is not written. Shorten the `{section}` \
                     section or the `summary` of `{}`, drop `copy_section`, or raise \
                     `budget.per_file`",
                    candidate.source,
                    candidate.size(),
                    budget.per_file,
                    candidate.source
                ),
            },
            Fate::Pruned => format!(
                "the rules of `{}` total {} bytes, and `budget.aggregate` is {}, so the rule \
                 for `{}` is pruned. HW-DR-0115 prunes from the satellite end of the reading \
                 order",
                declaration.output, measured.total, budget.aggregate, candidate.source
            ),
        };
        match measured.per_directory {
            true => {
                dropped.insert(candidate.path.clone());
            }
            false => plan.pruned.push(candidate.path.clone()),
        }
        withheld.push(Unwritten {
            at: candidate.path.clone(),
            kind: Kind::AgentRules,
            reason,
        });
    }
    // A file that keeps an entry is written with the entries it keeps. A file
    // that keeps none is pruned, so that a marked copy an earlier run wrote is
    // stale under `--check` and removed by a write.
    plan.pruned.extend(
        dropped
            .into_iter()
            .filter(|path| !entries.contains_key(path)),
    );
    for (path, kept) in entries {
        written.push(Output {
            bytes: directory_file(kept.into_iter()),
            path,
            kind: Kind::AgentRules,
            committed: true,
            declared: Some(declaration.output.clone()),
        });
    }
    // Path order, as before the budget, so that the plan does not move with
    // the reading order of sources that all fit.
    written.sort_by(|a, b| a.path.cmp(&b.path));
    withheld.sort_by(|a, b| a.at.cmp(&b.at));
    plan.outputs.extend(written);
    plan.unwritten.extend(withheld);
    plan.unwritten.extend(measured.collisions);
    plan.unwritten.extend(measured.unfilled);
    plan.unwritten.extend(measured.lacking);
    plan.unwritten.extend(measured.left_out);
    plan.unserved.extend(measured.unserved);
    plan.unwritten.extend(measured.withheld);
    // The plan drops each of these that it writes, once every output is known.
    plan.pruned.extend(measured.filtered);
    if measured.filtered_out {
        plan.unwritten.push(Unwritten {
            at: declaration.output.clone(),
            kind: Kind::AgentRules,
            reason: format!(
                "the filter of `projections.{index}` admits no document that governs a path, so \
                 this declaration writes nothing. Change `projections.{index}.filter`, or remove \
                 the entry"
            ),
        });
    }
    for refused in measured.untranslatable {
        plan.pruned.push(refused.at.clone());
        plan.unwritten.push(refused);
    }
}

/// The `governs` edges that the document at `path` declares, in declared order.
fn governs_edges<'s>(
    surface: &'s Surface<'_>,
    path: &'s str,
) -> impl Iterator<Item = &'s headwater_graph::edges::Edge> {
    surface.graph().edges.iter().filter(move |edge| {
        edge.declared == GOVERNS
            && matches!(edge.direction, Direction::AsDeclared)
            && edge.source.path == path
    })
}

/// The `governs` patterns the document at `path` declares, in declared order
/// and once each. An unbound or withheld target holds no pattern. One pattern
/// with the mark of the consumers and without it is two here, because a
/// repository prefix goes on one of them alone.
fn patterns(surface: &Surface<'_>, path: &str) -> Vec<Governed> {
    let mut out: Vec<Governed> = Vec::new();
    for edge in governs_edges(surface, path) {
        if let Target::Anchor { patterns, .. } = &edge.target {
            for member in patterns {
                // A per-directory file is an entry of its own directory, so a
                // pattern such as `src/**` matches the file that this verb
                // wrote for it. That file alone is no code here.
                let own = format!("{}/{DIRECTORY_FILE}", directory_of(&member.pattern));
                let governed = Governed {
                    pattern: member.pattern.clone(),
                    consumer: member.consumer,
                    matches: !member.consumer || member.matched.iter().any(|path| *path != own),
                };
                if !out.contains(&governed) {
                    out.push(governed);
                }
            }
        }
    }
    out
}

/// Why a `governs` target gives the rule files no pattern.
#[derive(Clone, Copy)]
enum Loss {
    /// It is the whole entry, and it binds nothing.
    Target,
    /// It is a member of a list that binds nothing. The member itself can
    /// match, because one dead member unbinds the list.
    List,
    /// The entry has the identity of an earlier one, so it declares no edge.
    Repeated,
}

/// The `governs` targets of the document at `path` that give no pattern, as
/// written: each one that binds nothing, and then each one that repeats an
/// earlier entry. An entry that is a list gives every member, because no
/// member of it reaches a rule file by that entry.
fn lost_targets<'s>(surface: &'s Surface<'_>, path: &'s str) -> Vec<(&'s str, Loss)> {
    let mut out = Vec::new();
    for edge in governs_edges(surface, path) {
        if matches!(edge.target, Target::Unbound(_)) {
            let loss = match edge.raw_targets.len() {
                1 => Loss::Target,
                _ => Loss::List,
            };
            out.extend(edge.raw_targets.iter().map(|raw| (raw.as_str(), loss)));
        }
    }
    for reported in &surface.graph().problems {
        match &reported.problem {
            Problem::RepeatedTriple { relation, raws, .. }
                if relation == GOVERNS && reported.path == path =>
            {
                out.extend(raws.iter().map(|raw| (raw.as_str(), Loss::Repeated)));
            }
            _ => {}
        }
    }
    out
}

/// The `applyTo` line: the patterns joined by `,` inside one double-quoted
/// YAML scalar, with `\` and `"` escaped, because a path may hold either.
fn apply_to(patterns: &[String]) -> String {
    format!(
        "applyTo: \"{}\"\n",
        patterns
            .join(",")
            .replace('\\', "\\\\")
            .replace('"', "\\\"")
    )
}

/// The first pattern of a Claude Code rule that holds a character Claude
/// Code's glob reads as syntax and documents no escape for: `{` opens a brace
/// expansion, and `\` is an escape. A Copilot rule translates nothing, so it
/// refuses nothing.
fn untranslated(form: Form, patterns: &[String]) -> Option<&str> {
    match form {
        Form::Copilot => None,
        Form::Claude => patterns
            .iter()
            .find(|pattern| pattern.contains(['{', '\\']))
            .map(String::as_str),
    }
}

/// One Headwater `governs` pattern as Claude Code's glob reads the same
/// paths, before quoting. A pattern with no `/` matches at the root alone in
/// Headwater and at every depth in Claude Code, so it gains a leading `/`. A
/// `[` is literal in Headwater and opens a bracket expression in Claude Code,
/// so it is escaped `\[`, the form the vendor page documents inside single
/// quotes. The caller has already refused `{` and `\`.
fn claude_pattern(pattern: &str) -> String {
    let escaped = pattern.replace('[', "\\[");
    if pattern.contains('/') {
        escaped
    } else {
        format!("/{escaped}")
    }
}

/// The `paths` member: one block-list item for each pattern, translated, in
/// a single-quoted YAML scalar with each `'` doubled. Single quotes, because
/// the vendor's `\[` is literal only inside them, and because a plain `*`
/// reads as an alias, which fails the parse and loads the rule everywhere.
fn paths(patterns: &[String]) -> String {
    let mut out = String::from("paths:\n");
    for pattern in patterns {
        out.push_str(&format!(
            "  - '{}'\n",
            claude_pattern(pattern).replace('\'', "''")
        ));
    }
    out
}

/// The rule file at `placed`, whose `patterns` already carry its prefix. The
/// link is counted from the file's directory at the top level to the source
/// under the same prefix, and the body names the source by that path, so both
/// read from where the harness reads (HW-DR-0128).
///
/// A `section` stands between the pointer sentence and the last line, with one
/// blank line on each side (HW-DR-0174). `None` writes the pointer alone.
///
/// A retired source gives a redirect in place of the pointer: its state, and a
/// link to each of its `replacements`, with no summary (#2775).
fn render(
    form: Form,
    placed: &Placed,
    pointer: &headwater_query::Pointer,
    replacements: &[headwater_query::Pointer],
    patterns: &[String],
    section: Option<&str>,
) -> String {
    let mut out = String::from("---\n");
    out.push_str(&match form {
        Form::Copilot => apply_to(patterns),
        Form::Claude => paths(patterns),
    });
    out.push_str(&headwater_mark::marker_member(Kind::AgentRules.name()));
    out.push_str("\n---\n\n");
    let place = |path: &str| {
        let source = format!("{}{path}", placed.prefix);
        let link = shelf_index::link_destination(&shelf_index::relative(
            &shelf_index::parent_of(&placed.top),
            &source,
        ));
        (link, source)
    };
    let (link, source) = place(&pointer.path);
    let opening = format!(
        "[{}]({link}) ({})",
        shelf_index::link_text(&label(pointer)),
        shelf_index::code_span(&source)
    );
    if pointer.lifecycle.retired() {
        out.push_str(&format!("{opening} no longer governs these files."));
        out.push_str(&retired(pointer, replacements, place));
        out.push_str(match replacements {
            _ if dead_end(replacements) => {
                "\n\nNone of these documents is in force. Do not take a rule for these files from them.\n"
            }
            [] => "\n\nDo not take a rule for these files from that document.\n",
            [_] => "\n\nRead the replacement before you edit these files.\n",
            _ => "\n\nRead the replacements before you edit these files.\n",
        });
        return out;
    }
    out.push_str(&format!("{opening} governs these files."));
    if let Some(summary) = pointer.summary.as_deref() {
        out.push_str(&format!(" {summary}"));
    }
    if pointer.unwarranted {
        out.push_str(" No person has accepted that document.");
    }
    out.push_str(&unlive(pointer));
    if let Some(section) = section {
        out.push_str("\n\n");
        out.push_str(section);
    }
    out.push_str("\n\nRead that document before you edit these files.\n");
    out
}

/// [`copy::relinked`] for a rule file at `placed`: the copy lands in the
/// directory of the file at the top level of the work tree (HW-DR-0128).
fn relinked(found: &copy::Section, source: &str, placed: &Placed) -> (String, Vec<String>) {
    copy::relinked(found, source, &shelf_index::parent_of(&placed.top))
}

#[cfg(test)]
mod tests {
    use super::{
        apply_to, directory_of, filled, paths, per_directory, placed, placeholders, relinked,
        untranslated, Form,
    };
    use crate::copy::{resolved, section};

    /// The section of `source` headed `name`, links rewritten for a rule file
    /// at `.github/instructions/x.md` over a source at `docs/a/b.md`.
    fn copied(source: &str, name: &str) -> Option<String> {
        let document = headwater_doc::parse(source).expect("it parses");
        let found = section(&document, name)?;
        Some(
            relinked(
                &found,
                "docs/a/b.md",
                &placed(".github/instructions/x.md", ""),
            )
            .0,
        )
    }

    /// A section ends at the next heading at its level or above, and runs
    /// through every deeper heading under it. The last section runs to the end
    /// of the body (HW-DR-0174).
    #[test]
    fn a_section_runs_to_the_next_heading_at_its_level_or_above() {
        let source = "---\nid: X\n---\n\n# Title\n\n## One\n\nFirst.\n\n### Deeper\n\nStill one.\n\n## Two\n\nSecond.\n\n# Next\n\nAfter.\n";
        assert_eq!(
            copied(source, "One").as_deref(),
            Some("## One\n\nFirst.\n\n### Deeper\n\nStill one.")
        );
        assert_eq!(copied(source, "Two").as_deref(), Some("## Two\n\nSecond."));
        assert_eq!(
            copied(source, "Deeper").as_deref(),
            Some("### Deeper\n\nStill one.")
        );
        assert_eq!(copied(source, "Next").as_deref(), Some("# Next\n\nAfter."));
        assert_eq!(copied(source, "Three"), None, "no heading has that text");
        assert_eq!(copied(source, "one"), None, "the match is exact");
    }

    /// A `#` line inside a fence is code, not a heading, and a heading inside
    /// a block quote belongs to another author. Neither opens a section, and
    /// neither ends one.
    #[test]
    fn a_fenced_or_quoted_heading_neither_opens_nor_ends_a_section() {
        let source = "---\nid: X\n---\n\n## Rules\n\n```sh\n## Other\n```\n\n> ## Other\n\nEnd.\n\n## Other\n\nReal.\n";
        assert_eq!(
            copied(source, "Rules").as_deref(),
            Some("## Rules\n\n```sh\n## Other\n```\n\n> ## Other\n\nEnd.")
        );
        assert_eq!(
            copied(source, "Other").as_deref(),
            Some("## Other\n\nReal.")
        );
    }

    /// A setext heading is a heading, and closing `#` marks are not part of
    /// the text. A source with CRLF line ends is copied with LF, the line end
    /// of the rest of the rule file (HW-DR-0174).
    #[test]
    fn a_setext_heading_and_closing_marks_are_read_and_crlf_is_written_as_lf() {
        let source = "---\nid: X\n---\n\nRules\n-----\n\nDo this.\n\n## Next ##\n\nThen.\n";
        assert_eq!(
            copied(source, "Rules").as_deref(),
            Some("Rules\n-----\n\nDo this.")
        );
        assert_eq!(
            copied(source, "Next").as_deref(),
            Some("## Next ##\n\nThen.")
        );
        let crlf = "---\r\nid: X\r\n---\r\n\r\n## Rules\r\n\r\nDo this.\r\n\r\n## Next\r\n";
        assert_eq!(
            copied(crlf, "Rules").as_deref(),
            Some("## Rules\n\nDo this.")
        );
    }

    /// The name is the text a reader sees: an explicit `{#id}` is not part
    /// of it, and inline markup is not either.
    #[test]
    fn a_heading_matches_on_its_text_without_an_explicit_id_or_markup() {
        let source = "---\nid: X\n---\n\n## Rules for *agents* {#agents}\n\nDo this.\n";
        assert_eq!(
            copied(source, "Rules for agents").as_deref(),
            Some("## Rules for *agents* {#agents}\n\nDo this.")
        );
    }

    /// A relative destination is counted from the source and written from the
    /// rule file. A fragment alone names the source. An external one, an
    /// absolute path, and a path above the top level are left as written.
    #[test]
    fn a_destination_is_rewritten_from_the_rule_file_or_left_as_written() {
        let from = ".github/instructions";
        for (written, expected) in [
            ("c.md", Some("../../docs/a/c.md")),
            ("./c.md#x", Some("../../docs/a/c.md#x")),
            ("../d/e.md?q=1#y", Some("../../docs/d/e.md?q=1#y")),
            ("#here", Some("../../docs/a/b.md#here")),
            ("https://example.com/x.md", None),
            ("mailto:a@example.com", None),
            ("/docs/a/c.md", None),
            ("../../../c.md", None),
            ("", None),
        ] {
            assert_eq!(
                resolved(written, "docs/a/b.md", from).as_deref(),
                expected,
                "{written}"
            );
        }
        // The path of the source is encoded, and what the author wrote is a
        // destination already, so it keeps its bytes. The folders of the copy
        // are encoded for the comparison alone, so a folder that the two share
        // is not climbed.
        for (written, from, expected) in [
            ("#here", ".x/y", "../../docs/a%20%231/b%3F%2520.md#here"),
            ("c.md", ".x/y", "../../docs/a%20%231/c.md"),
            ("c%20d.md#x", ".x/y", "../../docs/a%20%231/c%20d.md#x"),
            ("c d.md?q=1", ".x/y", "../../docs/a%20%231/c d.md?q=1"),
            ("../e.md", ".x/y", "../../docs/e.md"),
            ("c.md", "docs/a #1/z", "../c.md"),
            ("#here", "docs/a #1", "b%3F%2520.md#here"),
        ] {
            assert_eq!(
                resolved(written, "docs/a #1/b?%20.md", from).as_deref(),
                Some(expected),
                "{written} from {from}"
            );
        }
    }

    /// Each link form keeps what it held besides its destination: a title, an
    /// angle-bracketed destination, an image inside a link. A reference link
    /// becomes an inline one, because its definition may be outside the
    /// section.
    #[test]
    fn each_link_form_is_rewritten_in_place() {
        let source = "---\nid: X\n---\n\n## Rules\n\n[a](c.md \"Title\") [b](<c d.md>) [![i](p.png)](c.md) [r][ref] [ref][] [ref] <https://x.example> [e](https://x.example/c.md)\n\n## After\n\n[ref]: c.md\n";
        assert_eq!(
            copied(source, "Rules").as_deref(),
            Some(
                "## Rules\n\n[a](../../docs/a/c.md \"Title\") [b](<../../docs/a/c d.md>) [![i](../../docs/a/p.png)](../../docs/a/c.md) [r](../../docs/a/c.md) [ref](../../docs/a/c.md) [ref](../../docs/a/c.md) <https://x.example> [e](https://x.example/c.md)"
            )
        );
        // A destination written with an escape or an entity is matched as
        // written and rewritten from what the parse read. A character that a
        // destination must escape is escaped again.
        let escaped = "---\nid: X\n---\n\n## Rules\n\n[x](c\\_d.md) [y](c&amp;d.md \"T\") [z](<c\\>d.md>) [w](c\\\\d.md) [r][e]\n\n[e]: c\\_d.md\n";
        assert_eq!(
            copied(escaped, "Rules").as_deref(),
            Some(
                "## Rules\n\n[x](../../docs/a/c_d.md) [y](../../docs/a/c&d.md \"T\") [z](<../../docs/a/c\\>d.md>) [w](../../docs/a/c\\\\d.md) [r](../../docs/a/c_d.md)\n\n[e]: c\\_d.md"
            )
        );
        // An `href` in an `<a>` tag is rewritten the way a destination is,
        // inline in a paragraph and in an HTML block, in each quote style. An
        // external `href`, one in a code span, one in a fence and one in a
        // comment are left as written.
        let html = "---\nid: X\n---\n\n## Rules\n\nSee <a href=\"c.md\">h</a> and <A class=x HREF=#s>s</A>, not `<a href=\"c.md\">`.\n\n<p><a title=\"t\" href='c.md'>b</a>\n<a\n  href=\"../d/e.md#f\">e</a></p>\n\n<a href=\"https://x.example/c.md\">x</a> <!-- <a href=\"c.md\"> -->\n\n```html\n<a href=\"c.md\">f</a>\n```\n";
        assert_eq!(
            copied(html, "Rules").as_deref(),
            Some(
                "## Rules\n\nSee <a href=\"../../docs/a/c.md\">h</a> and <A class=x HREF=../../docs/a/b.md#s>s</A>, not `<a href=\"c.md\">`.\n\n<p><a title=\"t\" href='../../docs/a/c.md'>b</a>\n<a\n  href=\"../../docs/d/e.md#f\">e</a></p>\n\n<a href=\"https://x.example/c.md\">x</a> <!-- <a href=\"c.md\"> -->\n\n```html\n<a href=\"c.md\">f</a>\n```"
            )
        );
    }

    /// A relative link the copy cannot rewrite is returned as the source
    /// writes it, for the run to name: an `href` that holds a character
    /// reference, a tag whose quote never closes, an inline destination with a
    /// reference this does not decode, and an image inside a reference link,
    /// which is written whole. An external one is left and not named.
    #[test]
    fn a_relative_link_the_copy_cannot_rewrite_is_returned_to_be_named() {
        let source = "---\nid: X\n---\n\n## Rules\n\n<a href=\"c.md?a&amp;b\">a</a> <a href=\"https://x.example/?a&amp;b\">x</a> [n](c&nbsp;d.md) [![i](p.png)][ref] [ok](c.md)\n\n<p><a href=\"c.md>b</p>\n\n## After\n\n[ref]: c.md\n";
        let document = headwater_doc::parse(source).expect("it parses");
        let found = section(&document, "Rules").expect("the section is found");
        let (text, left) = relinked(
            &found,
            "docs/a/b.md",
            &placed(".github/instructions/x.md", ""),
        );
        assert_eq!(
            left,
            [
                "href=\"c.md?a&amp;b\"",
                "<a href=\"c.md>b</p>",
                "[n](c&nbsp;d.md)",
                "![i](p.png)",
            ],
            "{text}"
        );
        assert!(text.contains("[ok](../../docs/a/c.md)"), "{text}");

        // A fragment alone becomes the source's path, with a space in it
        // encoded. A quote in that path would end an `href` in the same
        // quotes, and one with no quotes cannot hold it.
        let source = "---\nid: X\n---\n\n## Rules\n\n<a href=#s>s</a> <a href=\"#t\">t</a> <a href='#u'>u</a>\n";
        let document = headwater_doc::parse(source).expect("it parses");
        let found = section(&document, "Rules").expect("the section is found");
        let (text, left) = relinked(
            &found,
            "docs/a/b c'.md",
            &placed(".github/instructions/x.md", ""),
        );
        assert_eq!(left, ["href=#s", "href='#u'"], "{text}");
        assert!(
            text.contains("<a href=\"../../docs/a/b%20c'.md#t\">t</a>"),
            "{text}"
        );
    }

    /// A placeholder is a brace around one or more name characters, and any
    /// other brace is text: a glob's `{a,b}` and a lone `{` are not one.
    #[test]
    fn a_placeholder_is_a_name_in_braces_and_every_other_brace_is_text() {
        for (output, found) in [
            (
                ".github/instructions/{name}.instructions.md",
                vec!["{name}"],
            ),
            (
                "hw-{folder}-{name}-{id}.md",
                vec!["{folder}", "{name}", "{id}"],
            ),
            (
                "{component}/{Name}/{a_b-1}",
                vec!["{component}", "{Name}", "{a_b-1}"],
            ),
            ("{}{a,b}{ x}{{name}}", vec!["{name}"]),
            ("{name", vec![]),
            ("no braces", vec![]),
        ] {
            assert_eq!(placeholders(output), found, "{output}");
        }
    }

    /// Each of the three placeholders fills from the source, in one pass, and
    /// a source that cannot fill one says why (HW-DR-0171).
    #[test]
    fn an_output_fills_name_folder_and_id_and_a_source_that_cannot_says_why() {
        let output = "hw-{folder}-{name}-{id}.md";
        assert_eq!(
            filled(output, "docs/specs/a/technical.md", Some("SCR-TS-a")),
            Ok("hw-a-technical-SCR-TS-a.md".to_string())
        );
        // One pass: an identifier that holds a placeholder is not filled again.
        assert_eq!(
            filled("{id}-{name}.md", "docs/x.md", Some("{name}")),
            Ok("{name}-x.md".to_string())
        );
        assert_eq!(
            filled("{name}.md", "top.md", None),
            Ok("top.md".to_string()),
            "a source needs no identifier and no folder to fill `{{name}}` alone"
        );
        for (output, path, id, says) in [
            (
                "{folder}-{name}.md",
                "top.md",
                Some("X-1"),
                "root of the corpus",
            ),
            ("{id}.md", "docs/x.md", None, "declares no identifier"),
            (
                "{id}.md",
                "docs/x.md",
                Some("a/b"),
                "`a/b`, which is not one file name",
            ),
            (
                "{id}.md",
                "docs/x.md",
                Some("a\\b"),
                "which is not one file name",
            ),
            (
                "{id}.md",
                "docs/x.md",
                Some(".hidden"),
                "which is not one file name",
            ),
            (
                "{id}.md",
                "docs/x.md",
                Some(""),
                "which is not one file name",
            ),
        ] {
            let why = filled(output, path, id).expect_err(output);
            assert!(why.contains(says), "{output} {path} {id:?}: {why}");
        }
    }

    /// A pattern maps to its segments before the first wildcard, and a
    /// literal path to its parent. `[` and `{` are literal in the pattern
    /// language, so they do not end the directory (HW-DR-0140).
    /// The row of a per-directory file: the label escaped as link text, the
    /// link counted from the directory, the source path, the patterns, the
    /// summary and the clause for a source that nobody accepted (#2551).
    #[test]
    fn a_directory_entry_escapes_its_label_and_names_the_source_and_its_patterns() {
        let pointer = headwater_query::Pointer {
            path: "docs/standards/api-design.md".to_string(),
            id: Some("SCR-STD-api-design".to_string()),
            kind: "standard".to_string(),
            name: Some("Retries ] and [ backoff".to_string()),
            purpose: None,
            summary: Some("One standard.".to_string()),
            unwarranted: true,
            outside: None,
            lifecycle: Default::default(),
        };
        assert_eq!(
            super::directory_entry(
                "src/api",
                &pointer,
                &[],
                &["src/api/**".to_string(), "src/api/*.rs".to_string()]
            ),
            "- [Retries \\] and \\[ backoff](../../docs/standards/api-design.md) \
             (`docs/standards/api-design.md`) governs `src/api/**`, `src/api/*.rs`. One standard. \
             No person has accepted that document.\n"
        );
    }

    #[test]
    fn a_pattern_maps_to_the_directory_before_its_first_wildcard() {
        for (pattern, directory) in [
            ("src/api/**", "src/api"),
            ("src/**/*.rs", "src"),
            ("src/a?/x.rs", "src"),
            ("engine/crates/cli/src/lib.rs", "engine/crates/cli/src"),
            ("src/[v1]/{x}/**", "src/[v1]/{x}"),
            ("Cargo.toml", ""),
            ("*.toml", ""),
            ("**", ""),
        ] {
            assert_eq!(directory_of(pattern), directory, "{pattern}");
        }
    }

    /// Only the whole template `{dir}/AGENTS.md` is the per-directory form.
    #[test]
    fn only_the_whole_template_is_the_per_directory_form() {
        assert!(per_directory("{dir}/AGENTS.md"));
        for output in [
            "{dir}/CLAUDE.md",
            "x/{dir}/AGENTS.md",
            "{dir}/{name}/AGENTS.md",
            "{dir}AGENTS.md",
            ".github/instructions/{name}.instructions.md",
        ] {
            assert!(!per_directory(output), "{output}");
        }
    }

    /// Each item of the `paths` member loads back as a string, translated: a
    /// slash-less pattern anchored with `/`, a `[` escaped `\[`, and a `'`
    /// kept inside its doubled quote. A plain `*` would be a YAML alias.
    #[test]
    fn a_paths_member_loads_back_to_the_translated_patterns() {
        let patterns = vec![
            "*.toml".to_string(),
            "src/[v1]/**".to_string(),
            "src/it's/**".to_string(),
            "@generated/**".to_string(),
        ];
        let member = paths(&patterns);
        let loaded = headwater_yaml::load(&member)
            .unwrap_or_else(|errors| panic!("{member} does not load: {errors:?}"))
            .value;
        let items: Vec<String> = loaded
            .as_map()
            .and_then(|members| members.get("paths"))
            .and_then(|node| node.value.as_seq())
            .unwrap_or_else(|| panic!("{member} holds no `paths` list"))
            .iter()
            .map(|item| {
                item.value
                    .as_scalar()
                    .map(|scalar| scalar.text.clone())
                    .unwrap_or_else(|| panic!("{member} holds an item that is not a string"))
            })
            .collect();
        assert_eq!(
            items,
            vec!["/*.toml", "src/\\[v1]/**", "src/it's/**", "@generated/**"],
            "{member}"
        );
    }

    /// A Claude Code rule refuses a brace and a backslash, and a Copilot rule
    /// refuses neither.
    #[test]
    fn a_brace_or_a_backslash_is_untranslatable_for_claude_code_alone() {
        let brace = vec!["src/api/**".to_string(), "src/{a,b}/**".to_string()];
        let backslash = vec!["src/back\\slash/**".to_string()];
        let plain = vec!["src/[v1]/**".to_string(), "Cargo.toml".to_string()];
        assert_eq!(untranslated(Form::Claude, &brace), Some("src/{a,b}/**"));
        assert_eq!(
            untranslated(Form::Claude, &backslash),
            Some("src/back\\slash/**")
        );
        assert_eq!(untranslated(Form::Claude, &plain), None);
        assert_eq!(untranslated(Form::Copilot, &brace), None);
        assert_eq!(untranslated(Form::Copilot, &backslash), None);
        assert_eq!(Form::of(".claude/rules/{name}.md"), Form::Claude);
        assert_eq!(
            Form::of(".github/instructions/{name}.instructions.md"),
            Form::Copilot
        );
    }

    /// Each pattern loads back from the line as the source declared it. The
    /// `source-tree` resolver binds a path with a `"` and the CLI case holds
    /// it there, and this case holds the `\` that no CLI case can reach.
    #[test]
    fn an_apply_to_line_loads_back_to_the_declared_patterns_with_a_quote_and_a_backslash() {
        let patterns = vec![
            "src/q\"uote/**".to_string(),
            "src/back\\slash/**".to_string(),
            "@generated/**".to_string(),
        ];
        let line = apply_to(&patterns);
        let loaded = headwater_yaml::load(&line)
            .unwrap_or_else(|errors| panic!("{line} does not load: {errors:?}"))
            .value;
        let text = loaded
            .as_map()
            .and_then(|members| members.get("applyTo"))
            .and_then(|node| node.value.as_scalar())
            .map(|scalar| scalar.text.clone())
            .unwrap_or_else(|| panic!("{line} holds no `applyTo` string"));
        assert_eq!(text, patterns.join(","), "{line}");
    }
}
