// SPDX-License-Identifier: Apache-2.0
//! The shelf index: every document on a shelf, in the order the corpus derives.
//!
//! # The order is not the file order
//!
//! [The taxonomy model](../../../../docs/spec/taxonomy-model.md#reading-precedence-is-derived) derives
//! reading precedence from the relation family and the nucleus, and names three
//! consumers: a routing result, the document a conflict is reported against, and
//! "reading order in generated indexes". This is the third one. It calls the
//! same [`headwater_query::Surface::by_precedence`] that `route` calls, so an
//! index and a route never disagree about which of two documents a reader opens
//! first.
//!
//! # `{shelf}` is the shelf's directory
//!
//! The one declaration this repository's package ships writes
//! `output: "{shelf}/README.md"`, and no document states what `{shelf}` holds.
//! It is not the shelf's name: a name is not a path, and `decisions/README.md`
//! would put the index outside the corpus root that holds the shelf. It is the
//! shelf's directory, which this module reads as the literal prefix of the
//! shelf's `path` glob. `docs/decisions/**` gives `docs/decisions`.
//!
//! A shelf whose path opens with `{root}` stands in one folder under each of
//! several corpus roots, and `{shelf}` is then each of them: one file for each
//! folder, and each file lists the documents under its own folder alone
//! ([HW-DR-0207]). An output with no `{shelf}` is one file, and it lists the
//! whole shelf. [The taxonomy model](../../../../docs/spec/taxonomy-model.md)
//! states both readings.
//!
//! [HW-DR-0207]: ../../../../docs/decisions/0207-a-root-shelf-path-stands-for-each-corpus-root.md

use crate::profile::Admission;
use crate::{pointers, shelf_of, Declaration, Kind, Output, Plan, Show, Unwritten};
use headwater_census::census::Census;
use headwater_census::shelves::Shelf;
use headwater_query::{Document, Pointer, Surface};
use headwater_resolve::declared_overlay::Place;
use std::collections::BTreeMap;

/// The placeholder a shelf index's output path may carry.
pub(crate) const SHELF: &str = "{shelf}";

/// The documents of a shelf that this declaration's filter admits. For an
/// entry of a named profile that states no filter, that is the profile's
/// filter, which [`crate::Projections::read`] gave it (#2397).
///
/// `projections[].filter` is declared in the meta-schema for every projection
/// kind, and it reached one caller: the graph export. A shelf projection took
/// every document on the shelf and never asked, so a declared filter validated,
/// resolved, generated and was discarded at exit 0. Both shelf emitters call
/// this, and an empty filter admits everything, which is what a declaration
/// that states none says.
pub(crate) fn admitted<'a>(
    declaration: &Declaration,
    on_shelf: Vec<Document<'a>>,
) -> Vec<Document<'a>> {
    let filter = &declaration.membership.filter;
    if filter.is_empty() {
        return on_shelf;
    }
    on_shelf
        .into_iter()
        .filter(|document| {
            filter.admits(&declaration.membership.name, document.facets) == Admission::Carried
        })
        .collect()
}

/// What a declaration whose filter admits nothing says, which is not what an
/// empty shelf says.
///
/// An index of an empty shelf asserts that a shelf is there. A filter that
/// names a value no document of the shelf states is a declaration that produced
/// nothing, and a reader acts on the difference.
pub(crate) fn filtered_out(declaration: &Declaration, shelf: &str) -> String {
    format!(
        "the shelf `{shelf}` holds documents and the `{}` filter admits none of them, so this \
         declaration writes nothing",
        declaration.membership.name
    )
}

/// Why one shelf projection with one `identity` writes no file for a shelf that
/// stands in several folders, or `None` where it writes one file: the same
/// identifier would name each of them, as it would over several shelves.
pub(crate) fn repeats_identity(declaration: &Declaration, shelf: &Shelf) -> Option<String> {
    let folders = folders_of(shelf);
    (declaration.identity.is_some() && declaration.output.contains(SHELF) && folders.len() > 1)
        .then(|| {
            format!(
                "the shelf `{}` stands in {} folders ({}), and the declaration states one \
                 `identity`, so every file it wrote would carry the same identifier",
                shelf.name,
                folders.len(),
                quoted(&folders)
            )
        })
}

fn quoted(paths: &[String]) -> String {
    let quoted: Vec<String> = paths.iter().map(|path| format!("`{path}`")).collect();
    quoted.join(", ")
}

/// The documents of a whole shelf that the declaration lists, or why it lists
/// none.
pub(crate) fn listed<'a>(
    surface: &Surface<'a>,
    declaration: &Declaration,
    name: &str,
) -> Result<Vec<Document<'a>>, String> {
    let on_shelf = standing(surface, name);
    // An index of nothing is a file that asserts a shelf exists. This
    // repository's package declares indexes for two shelves that hold no
    // document, and writing them would create two directories for two
    // shelves the tree does not have. Reported, and not written.
    if on_shelf.is_empty() {
        return Err(format!(
            "the shelf `{name}` holds no document, and an index of nothing asserts that a shelf \
             is there"
        ));
    }
    let on_shelf = admitted(declaration, on_shelf);
    match on_shelf.is_empty() {
        true => Err(filtered_out(declaration, name)),
        false => Ok(on_shelf),
    }
}

fn standing<'a>(surface: &Surface<'a>, name: &str) -> Vec<Document<'a>> {
    surface
        .documents()
        .into_iter()
        .filter(|document| shelf_of(document.path, surface).is_some_and(|s| s.name == name))
        .collect()
}

/// Every file this declaration writes for one shelf, with the documents each
/// one lists. A file that would list nothing is reported in `plan` and left
/// out.
///
/// `{shelf}` stands for each folder of the shelf, so a shelf that stands under
/// several corpus roots gets one file in each, of that folder's documents
/// (HW-DR-0207). The folders that hold nothing share one line of the report,
/// because a hub can declare twenty shelves for a corpus of five roots, and a
/// line for each pair would bury the rest. The plan holds one entry for each
/// path all the same, and [`Plan::one_line`] names the reason they share.
pub(crate) fn files<'a>(
    surface: &Surface<'a>,
    declaration: &Declaration,
    shelf: &Shelf,
    plan: &mut Plan,
) -> Vec<(String, Vec<Document<'a>>)> {
    let output = &declaration.output;
    let kind = declaration.kind;
    let members = shelf.path.members();
    if members.len() == 1 || !output.contains(SHELF) {
        let path = match folders_of(shelf).as_slice() {
            [folder] => placed(output, folder),
            _ => output.clone(),
        };
        return match listed(surface, declaration, &shelf.name) {
            Ok(documents) => vec![(path, documents)],
            Err(reason) => {
                plan.unwritten.push(Unwritten {
                    at: path,
                    kind,
                    reason,
                });
                Vec::new()
            }
        };
    }

    let mut out = Vec::new();
    let mut empty = Vec::new();
    let mut unadmitted = Vec::new();
    let on_shelf = standing(surface, &shelf.name);
    for member in members {
        let folder = directory_of(member.source());
        let held: Vec<_> = on_shelf
            .iter()
            .filter(|document| member.matches(document.path))
            .cloned()
            .collect();
        if held.is_empty() {
            empty.push(folder);
            continue;
        }
        let held = admitted(declaration, held);
        match held.is_empty() {
            true => unadmitted.push(folder),
            false => out.push((placed(output, &folder), held)),
        }
    }
    let name = &shelf.name;
    for (folders, reason) in [
        (
            &empty,
            format!(
                "the shelf `{name}` holds no document in {}, and an index of nothing asserts \
                 that a shelf is there",
                quoted(&empty)
            ),
        ),
        (
            &unadmitted,
            format!(
                "the shelf `{name}` holds documents in {} and the `{}` filter admits none of \
                 them, so this declaration writes nothing there",
                quoted(&unadmitted),
                declaration.membership.name
            ),
        ),
    ] {
        if !folders.is_empty() {
            plan.one_line.insert(reason.clone());
            for folder in folders {
                plan.unwritten.push(Unwritten {
                    at: placed(output, folder),
                    kind,
                    reason: reason.clone(),
                });
            }
        }
    }
    out
}

pub(crate) fn emit(
    surface: &Surface<'_>,
    _census: &Census,
    declaration: &Declaration,
    plan: &mut Plan,
) {
    let taxonomy = surface.taxonomy();
    // An empty `for` covers every shelf, which is what a declaration that names
    // none says. Naming them is the common case and this repository's package
    // does name them.
    let wanted: Vec<String> = match declaration.shelves.is_empty() {
        true => taxonomy.shelves.iter().map(|s| s.name.clone()).collect(),
        false => declaration.shelves.clone(),
    };

    // One output path for several shelves is a collision, and the engine says so
    // rather than writing each shelf over the last. Referential integrity checks
    // that a named shelf exists; nothing checks that the output separates them.
    if wanted.len() > 1 && !declaration.output.contains(SHELF) {
        plan.unwritten.push(Unwritten {
            at: declaration.output.clone(),
            kind: Kind::ShelfIndex,
            reason: format!(
                "covers {} shelves and its output holds no `{SHELF}`, so every shelf would be \
                 written over the last one",
                wanted.len()
            ),
        });
        return;
    }

    // See [`crate::shelf_sections`]: one identity cannot name several files.
    if wanted.len() > 1 && declaration.identity.is_some() {
        plan.unwritten.push(Unwritten {
            at: declaration.output.clone(),
            kind: Kind::ShelfIndex,
            reason: format!(
                "covers {} shelves and states one `identity`, so every file it wrote would carry \
                 the same identifier",
                wanted.len()
            ),
        });
        return;
    }

    // An identity makes the index a document of the corpus, which is read in
    // the tree, and the pointer page that stands at the path of an index
    // declared `committed: false` carries no front matter. The two do not
    // combine (HW-DR-0154).
    if !declaration.committed && declaration.identity.is_some() {
        plan.unwritten.push(Unwritten {
            at: declaration.output.clone(),
            kind: Kind::ShelfIndex,
            reason: "states `committed: false` and an `identity`, and a document of the corpus \
                     is read in the tree, so its list cannot be built at publish time alone"
                .to_string(),
        });
        return;
    }

    for name in wanted {
        let Some(shelf) = taxonomy.shelves.iter().find(|shelf| shelf.name == name) else {
            plan.unwritten.push(Unwritten {
                at: format!("{} for {name}", declaration.output),
                kind: Kind::ShelfIndex,
                reason: "names a shelf this taxonomy does not declare".to_string(),
            });
            continue;
        };
        if let Some(reason) = repeats_identity(declaration, shelf) {
            plan.unwritten.push(Unwritten {
                at: declaration.output.clone(),
                kind: Kind::ShelfIndex,
                reason,
            });
            continue;
        }

        for (path, on_shelf) in files(surface, declaration, shelf, plan) {
            let mut ordered = pointers(surface, &on_shelf);
            surface.by_precedence(&mut ordered);
            // `show: [state]` marks every state that is not live, and an index
            // that does not ask marks the terminal ones alone, as it always has.
            let marks = match declaration.show.state {
                true => crate::unlive_marks(surface, &on_shelf),
                false => crate::terminal_marks(surface, &on_shelf),
            };
            let groups = match declaration.show.bound_facets {
                true => grouping(shelf, &on_shelf),
                false => None,
            };
            let front = match &declaration.identity {
                None => None,
                Some(identity) => {
                    // The summary names the shelf and counts nothing, for the
                    // reason the sentence under the heading gives (#1058).
                    let composed = crate::derived::Composed {
                        summary: format!(
                        "One row for each document on the `{name}` shelf, with the cue that each \
                         of them states."
                    ),
                        sources: on_shelf.iter().map(|document| document.path).collect(),
                        // An index lists withdrawn documents beside current ones,
                        // and a withdrawn row does not withdraw the index.
                        state: None,
                    };
                    match crate::identity::front_matter(
                        surface,
                        identity,
                        &path,
                        Kind::ShelfIndex,
                        &composed,
                    ) {
                        Ok(block) => Some(block),
                        Err(reason) => {
                            plan.unwritten.push(Unwritten {
                                at: path,
                                kind: Kind::ShelfIndex,
                                reason,
                            });
                            continue;
                        }
                    }
                }
            };
            let bytes = render(
                &crate::shelf_label(shelf),
                &path,
                &ordered,
                &marks,
                front.as_deref(),
                !declaration.committed,
                &Layout {
                    show: declaration.show,
                    groups,
                },
            );
            if let Some(declared) = &declaration.identity {
                if let Err(reason) = crate::identity::unheld(surface, &declared.kind, &bytes) {
                    plan.unwritten.push(Unwritten {
                        at: path,
                        kind: Kind::ShelfIndex,
                        reason,
                    });
                    continue;
                }
            }
            // An index declared `committed: false` is two files at one path
            // (HW-DR-0154). The tree holds a pointer page, whose bytes name no
            // document and no count, so two branches that each add a document
            // leave it as it was. `headwater export --into` writes the full list,
            // and the site build serves that one in its place.
            if !declaration.committed {
                plan.outputs.push(Output {
                    bytes: pointer_page(&crate::shelf_label(shelf), &path),
                    path: path.clone(),
                    kind: Kind::ShelfIndex,
                    committed: true,
                    declared: Some(declaration.output.clone()),
                });
            }
            plan.outputs.push(Output {
                bytes,
                path,
                kind: Kind::ShelfIndex,
                committed: declaration.committed,
                declared: Some(declaration.output.clone()),
            });
        }
    }
}

/// The page the tree holds at the path of a shelf index declared `committed:
/// false` (HW-DR-0154).
///
/// It names the shelf and says where the list is, and it names no document and
/// no count, so its bytes are a function of the shelf's title and the path
/// alone. A reader who follows a link to the index, or opens the directory on
/// a forge, finds a page that says why the list is not here and how to build
/// it. `generate --check` holds it like any committed output.
pub(crate) fn pointer_page(shelf: &str, output: &str) -> String {
    let mark = headwater_mark::marker(Kind::ShelfIndex.name(), output)
        .unwrap_or_else(|| format!("<!-- {} -->", headwater_mark::MARKER));
    format!(
        "{mark}\n\n# {shelf}\n\nThe list of the documents on this shelf is built when the site is \
         published, and this repository does not store it. Two changes that each add the next \
         document of this shelf would both change one line of a stored list, and so they \
         would conflict.\n\nTo read the list without the site, open the files in this \
         directory, or run `headwater export --into <dir>` and open `<dir>/{output}`.\n"
    )
}

/// One line for each shelf of the taxonomy that no `shelf_index` declaration
/// covers, in the taxonomy's shelf order (#1988).
///
/// [`emit`] visits only the shelves a declaration names, so a shelf that an
/// overlay adds and that no declaration names got no index and no line. The
/// adopter could not tell a shelf the engine skipped from one it forgot. A
/// declaration with an empty `for` covers every shelf, so it leaves nothing
/// here. A shelf that a `shelf_sections` or `site_nav` covers still gets the
/// line, because the line is about the index.
///
/// `at` names the shelf and is no corpus path: [`crate::orphaned`] matches
/// `at` against the path of a marked file, and a path here would excuse one.
///
/// `overlay` is the place that the line tells its reader to edit (#2759).
pub(crate) fn uncovered(
    surface: &Surface<'_>,
    declared: &[Declaration],
    overlay: &Place,
) -> Vec<Unwritten> {
    let indexes: Vec<&Declaration> = declared
        .iter()
        .filter(|declaration| declaration.kind == Kind::ShelfIndex)
        .collect();
    if indexes
        .iter()
        .any(|declaration| declaration.shelves.is_empty())
    {
        return Vec::new();
    }
    surface
        .taxonomy()
        .shelves
        .iter()
        .filter(|shelf| {
            !indexes
                .iter()
                .any(|declaration| declaration.shelves.contains(&shelf.name))
        })
        .map(|shelf| {
            let name = &shelf.name;
            Unwritten {
                at: format!("shelf `{name}`"),
                kind: Kind::ShelfIndex,
                reason: format!(
                    "no `shelf_index` declaration names the shelf `{name}`, so no index is \
                     written for it. To add one, name `{name}` in the `for` of a `shelf_index` \
                     declaration, or declare `{{kind: shelf_index, for: [{name}], output: \
                     \"{{shelf}}/README.md\"}}` under `add_to: projections:` in {}",
                    overlay.quoted()
                ),
            }
        })
        .collect()
}

/// Each directory a shelf stands in: [`directory_of`] each member of its path,
/// so one for each corpus root where the path has one for each.
pub(crate) fn folders_of(shelf: &Shelf) -> Vec<String> {
    (shelf.path.members().iter())
        .map(|member| directory_of(member.source()))
        .collect()
}

/// The directory a shelf's glob claims: everything before the first glob
/// construct, with no trailing separator.
///
/// The pattern is read in its plain form, so `./decisions/**` claims
/// `decisions`. A shelf that sits at the repository root, `*.md` or `./**`,
/// claims the empty directory, and [`placed`] is how an output is written
/// under it (#2528).
pub(crate) fn directory_of(pattern: &str) -> String {
    let pattern = headwater_census::pattern::plain(pattern);
    let stop = pattern.find(['*', '?', '[', '{']).unwrap_or(pattern.len());
    pattern[..stop].trim_end_matches('/').to_string()
}

/// `output` with [`SHELF`] filled by `directory`, which [`directory_of`] gave.
///
/// The repository root is the empty directory. A join of it would write
/// `/README.md` for `{shelf}/README.md`, which is an absolute path, so there
/// `{shelf}/` is read away and the output is `README.md`. A `{shelf}` with no
/// `/` after it is `.` under the repository root.
pub(crate) fn placed(output: &str, directory: &str) -> String {
    match directory {
        "" => output.replace(&format!("{SHELF}/"), "").replace(SHELF, "."),
        _ => output.replace(SHELF, directory),
    }
}

/// What a `show` member asks of the rows, and the headings it groups them
/// under (HW-DR-0180).
///
/// The default is an index that states no `show`, and [`render`] writes its
/// flat list of names with the terminal marks alone. Its link text is escaped
/// as in every other form (#2551).
#[derive(Default)]
pub(crate) struct Layout {
    pub(crate) show: Show,
    /// The bound facets in pattern order, and the value each document holds
    /// for each of them, keyed by path. `None` where `show` does not name
    /// `bound_facets`, and where the shelf path binds nothing.
    pub(crate) groups: Option<Groups>,
}

/// The headings of a grouped index.
pub(crate) struct Groups {
    /// The facets the shelf path binds, in pattern order.
    pub(crate) facets: Vec<String>,
    /// The value of each of those facets that a document holds, keyed by path.
    pub(crate) values: BTreeMap<String, Vec<String>>,
}

/// The headings of a shelf whose path binds a facet, or `None` for one whose
/// path binds nothing, which then writes its flat list (HW-DR-0180).
///
/// The value is the one every reader reads: the census fills a bound facet
/// from the folder (HW-DR-0139), so a stated value that differs on an
/// `overridable` shelf decides the heading. Where the facet holds no scalar,
/// or a blank one, the folder decides, so no document drops from the list.
pub(crate) fn grouping(shelf: &Shelf, documents: &[Document<'_>]) -> Option<Groups> {
    let facets: Vec<String> = shelf.path.binds().into_iter().map(str::to_string).collect();
    if facets.is_empty() {
        return None;
    }
    let values = documents
        .iter()
        .map(|document| {
            let folder = shelf.path.bindings(document.path).unwrap_or_default();
            let held = facets
                .iter()
                .map(|facet| {
                    let stated = document
                        .facets
                        .entry(facet)
                        .and_then(|entry| entry.value.value.as_scalar())
                        .map(|scalar| scalar.text.trim().to_string())
                        .filter(|text| !text.is_empty());
                    stated
                        .or_else(|| {
                            folder
                                .iter()
                                .find(|(name, _)| name == facet)
                                .map(|(_, value)| value.clone())
                        })
                        .unwrap_or_default()
                })
                .collect();
            (document.path.to_string(), held)
        })
        .collect();
    Some(Groups { facets, values })
}

fn render(
    shelf: &str,
    output: &str,
    ordered: &[Pointer],
    marks: &BTreeMap<String, String>,
    front: Option<&str>,
    published: bool,
    layout: &Layout,
) -> String {
    let mut out = String::new();
    // One marker, in whichever of the two places the file's shape admits: a
    // member of the front-matter block for an index that declares an identity,
    // and the first line for one that declares none. See
    // [`crate::shelf_sections`], which takes the same two shapes.
    //
    // `marker` answers `None` only for a format with no comment syntax, and a
    // shelf index is Markdown. The fallback is a plain line rather than an
    // unmarked file, because an unmarked generated file is the one thing this
    // module must never produce.
    match front {
        Some(block) => out.push_str(block),
        None => {
            // The full list of an index declared `committed: false` is
            // built by `headwater export` and compared by no gate, so its
            // marker says that and not that a gate holds it.
            let mark = match published {
                true => headwater_mark::published_marker(Kind::ShelfIndex.name(), output),
                false => headwater_mark::marker(Kind::ShelfIndex.name(), output),
            }
            .unwrap_or_else(|| format!("<!-- {} -->", headwater_mark::MARKER));
            out.push_str(&mark);
            out.push_str("\n\n");
        }
    }
    out.push_str("# ");
    out.push_str(shelf);
    out.push_str("\n\n");
    // No count of the rows. A count is a fold over the shelf that a text merge
    // of two branches writes wrong with no conflict (#1058, HW-DR-0049), and
    // the rows below already say how many there are.
    let Some(groups) = &layout.groups else {
        out.push_str("The documents on this shelf, in the reading order this corpus derives.\n\n");
        rows(&mut out, output, ordered, marks, layout.show);
        return out;
    };
    let named: Vec<String> = groups
        .facets
        .iter()
        .map(|facet| format!("`{facet}`"))
        .collect();
    let nested = match named.len() {
        1 => String::new(),
        _ => ", nested in that order".to_string(),
    };
    out.push_str(&format!(
        "The documents on this shelf, under a heading for each value of {}{nested}, in the \
         reading order this corpus derives within each heading.\n",
        named.join(" and ")
    ));
    // The whole shelf is in the reading order already, and a stable sort by
    // the heading values keeps that order inside each group. Groups follow
    // the bytes of each value, which is the path order of the sidebar
    // (HW-DR-0108).
    let none = Vec::new();
    let key = |pointer: &Pointer| groups.values.get(&pointer.path).unwrap_or(&none).clone();
    let mut grouped: Vec<Pointer> = ordered.to_vec();
    grouped.sort_by_key(key);
    let mut previous: Option<Vec<String>> = None;
    let mut start = 0;
    while start < grouped.len() {
        let current = key(&grouped[start]);
        let end = grouped[start..]
            .iter()
            .position(|pointer| key(pointer) != current)
            .map_or(grouped.len(), |at| start + at);
        // The first level at which this group differs from the last one, and
        // a heading for that level and every level under it.
        let from = match &previous {
            None => 0,
            Some(previous) => previous
                .iter()
                .zip(&current)
                .take_while(|(a, b)| a == b)
                .count(),
        };
        for (level, value) in current.iter().enumerate().skip(from) {
            let hashes = "#".repeat((level + 2).min(6));
            out.push_str(&format!("\n{hashes} {}\n", heading_text(value)));
        }
        out.push('\n');
        rows(&mut out, output, &grouped[start..end], marks, layout.show);
        previous = Some(current);
        start = end;
    }
    out
}

/// One bullet for each pointer, in the order given.
fn rows(
    out: &mut String,
    output: &str,
    ordered: &[Pointer],
    marks: &BTreeMap<String, String>,
    show: Show,
) {
    let base = parent_of(output);
    for pointer in ordered {
        let target = link_destination(&relative(&base, &pointer.path));
        // Every form escapes the label, with `show` or with none, so a title
        // that holds an unbalanced `[` or `]` stays one link (#2551, emitter
        // set 2). `paired_label` answers `crate::label` where the entry does
        // not ask for the identifier.
        let label = link_text(&paired_label(pointer, show.identifier));
        out.push_str(&format!("- [{label}]({target})"));
        // A terminal document is a record, and the row says so. See
        // [`crate::terminal_marks`].
        if let Some(mark) = marks.get(&pointer.path) {
            out.push_str(mark);
        }
        if let Some(summary) = &pointer.summary {
            out.push_str(&format!(" — {summary}"));
        }
        // Distribution and federation (docs/spec/distribution-and-federation.md) rules that an emitter which cannot carry the warrant does not
        // carry the content. Markdown can carry it, so this one says it rather
        // than withholding the row.
        match (&pointer.outside, pointer.unwarranted) {
            (Some(warrant), _) => out.push_str(&format!(
                " (warrant `{warrant}` is not one of the four values, so no acceptance is read \
                 from it)"
            )),
            (None, true) => out.push_str(" (asserted, and no human has accepted it)"),
            (None, false) => {}
        }
        out.push('\n');
    }
}

/// The label of a row of an index that states `show: [identifier]`: `ID —
/// name` where the document has both. With one of the two it is that one, and
/// with neither the file name, which is what [`crate::label`] answers.
/// `crate::label` is not changed, because `site_nav` reads it too.
fn paired_label(pointer: &Pointer, identifier: bool) -> String {
    match (identifier, &pointer.id, &pointer.name) {
        (true, Some(id), Some(name)) => format!("{id} — {name}"),
        _ => crate::label(pointer),
    }
}

/// Link text that a Markdown reader reads as the text it holds.
///
/// A closed code span is copied as it stands, because brackets inside one do
/// not end the link text. Outside one, `\`, `[`, `]` and `<` take a
/// backslash, and so does each backtick of a run that nothing closes. A line
/// break becomes a space, because link text is one line here. `*` and `_` are
/// left alone: a title that uses them for emphasis renders as it would in the
/// document itself.
pub(crate) fn link_text(text: &str) -> String {
    escape(text, &['\\', '[', ']', '<'])
}

/// `text` as a code span that ends where `text` ends. A run of backticks in
/// `text` closes a span that opens with as many, and the backtick left over
/// can then pair with a later one across a link. So the marks are one longer
/// than the longest run, and a space, which a reader drops, stands beside a
/// backtick at either end.
pub(crate) fn code_span(text: &str) -> String {
    let longest = text
        .split(|c| c != '`')
        .map(str::len)
        .max()
        .unwrap_or_default();
    let marks = "`".repeat(longest + 1);
    let pad = match text.starts_with('`') || text.ends_with('`') {
        true => " ",
        false => "",
    };
    format!("{marks}{pad}{text}{pad}{marks}")
}

/// The path of a document as a link destination that a Markdown reader reads
/// whole, and that decodes to the path (#2642). Each projection that writes a
/// link to a document writes it through this function (#2915).
///
/// Written raw, a space makes the link no link at all, and `#` and `?` start a
/// fragment and a query. Others do harm only in some names: a `)` with no `(`
/// before it ends the destination, `%` before two hexadecimal digits is an
/// escape, `&` can start an entity, `\` can escape what follows it, and `:`
/// after a word that can be a scheme takes the link out of the repository. A
/// `|` ends the cell of a table, inside a link too.
/// Each of them is percent-encoded wherever it stands, which is one rule in
/// place of a test for each case. So are `(`, `<`, `>`, the backtick, every
/// control character and all other white space, byte by byte.
/// Every other character stays, so an ordinary name keeps its bytes. `/` is
/// one of them, because it separates the folders of the path.
pub(crate) fn link_destination(path: &str) -> String {
    let mut out = String::with_capacity(path.len());
    for c in path.chars() {
        let encoded = matches!(
            c,
            '(' | ')' | '<' | '>' | '%' | '?' | '#' | '\\' | '&' | ':' | '`' | '|'
        ) || c.is_whitespace()
            || c.is_control();
        if encoded {
            for byte in c.to_string().bytes() {
                out.push_str(&format!("%{byte:02X}"));
            }
        } else {
            out.push(c);
        }
    }
    out
}

/// A heading value, which is a folder name and never means emphasis or code,
/// so `` ` ``, `*` and `_` take a backslash too.
pub(crate) fn heading_text(text: &str) -> String {
    let flat: String = text
        .chars()
        .map(|c| if c == '\n' || c == '\r' { ' ' } else { c })
        .collect();
    let mut out = String::new();
    for c in flat.chars() {
        if matches!(c, '\\' | '[' | ']' | '<' | '`' | '*' | '_') {
            out.push('\\');
        }
        out.push(c);
    }
    out
}

fn escape(text: &str, special: &[char]) -> String {
    let flat: Vec<char> = text
        .replace("\r\n", " ")
        .chars()
        .map(|c| if c == '\n' || c == '\r' { ' ' } else { c })
        .collect();
    let run_at = |at: usize| flat[at..].iter().take_while(|c| **c == '`').count();
    let mut out = String::new();
    let mut at = 0;
    while at < flat.len() {
        if flat[at] == '`' {
            let run = run_at(at);
            // A run closes at the next run of exactly its length.
            let mut probe = at + run;
            let mut close = None;
            while probe < flat.len() {
                if flat[probe] == '`' {
                    let length = run_at(probe);
                    if length == run {
                        close = Some(probe);
                        break;
                    }
                    probe += length;
                } else {
                    probe += 1;
                }
            }
            match close {
                Some(close) => {
                    out.extend(&flat[at..close + run]);
                    at = close + run;
                }
                None => {
                    for _ in 0..run {
                        out.push_str("\\`");
                    }
                    at += run;
                }
            }
            continue;
        }
        if special.contains(&flat[at]) {
            out.push('\\');
        }
        out.push(flat[at]);
        at += 1;
    }
    out
}

pub(crate) fn parent_of(path: &str) -> String {
    match path.rfind('/') {
        Some(at) => path[..at].to_string(),
        None => String::new(),
    }
}

pub(crate) fn file_name(path: &str) -> String {
    match path.rfind('/') {
        Some(at) => path[at + 1..].to_string(),
        None => path.to_string(),
    }
}

/// A link from the output to a document, relative to the output's own
/// directory. [`headwater_doc::relink::relative`] is the one copy of it.
pub(crate) use headwater_doc::relink::relative;

#[cfg(test)]
mod tests {
    use super::{
        code_span, directory_of, heading_text, link_destination, link_text, placed, relative,
        render,
    };

    /// #2528: a shelf at the repository root claims the empty directory, in
    /// every spelling of its path, and an output under it is a path from the
    /// repository root with no `/` and no `./` in front.
    #[test]
    fn a_shelf_at_the_repository_root_places_its_output_there() {
        for pattern in ["*.md", "./*.md", "**", "./**", "././*.md"] {
            assert_eq!(directory_of(pattern), "", "`{pattern}`");
        }
        for pattern in ["decisions/**", "./decisions/**", "decisions/./*.md"] {
            assert_eq!(directory_of(pattern), "decisions", "`{pattern}`");
        }
        assert_eq!(placed("{shelf}/README.md", ""), "README.md");
        assert_eq!(placed("{shelf}/views/{shelf}/a.md", ""), "views/a.md");
        assert_eq!(placed("out/{shelf}", ""), "out/.");
        assert_eq!(
            placed("{shelf}/README.md", "docs/adr"),
            "docs/adr/README.md"
        );
        assert_eq!(placed(".headwater/nav.yml", ""), ".headwater/nav.yml");
    }

    /// The escaping table of #2378: link text that a Markdown reader reads
    /// as the text it holds, so the row stays one link.
    #[test]
    fn link_text_keeps_a_row_one_link() {
        for (title, text) in [
            ("Retries ] and backoff", r"Retries \] and backoff"),
            ("A [x] box", r"A \[x\] box"),
            ("Bold <b> here", r"Bold \<b> here"),
            ("The `[0]` index", "The `[0]` index"),
            ("A `tick and ]", r"A \`tick and \]"),
            ("Ends in \\", r"Ends in \\"),
            ("Two ``a ` b`` spans", "Two ``a ` b`` spans"),
            ("Line\nbreak", "Line break"),
            ("Line\r\nbreak", "Line break"),
            ("*Stays* _as is_", "*Stays* _as is_"),
        ] {
            assert_eq!(link_text(title), text, "{title:?}");
        }
    }

    /// The destination table of #2642: every character that can end, bend
    /// or change a destination is encoded, and every other one keeps its
    /// bytes.
    #[test]
    fn link_destination_encodes_what_a_reader_would_not_read_as_the_path() {
        for (path, destination) in [
            ("0001-plain_name.v2~x.md", "0001-plain_name.v2~x.md"),
            ("../a folder/b.md", "../a%20folder/b.md"),
            ("a(b.md", "a%28b.md"),
            ("a)b.md", "a%29b.md"),
            ("a<b.md", "a%3Cb.md"),
            ("a>b.md", "a%3Eb.md"),
            ("a%20b.md", "a%2520b.md"),
            ("a?b.md", "a%3Fb.md"),
            ("a#b.md", "a%23b.md"),
            (r"a\b.md", "a%5Cb.md"),
            ("a&amp;b.md", "a%26amp;b.md"),
            ("note:b.md", "note%3Ab.md"),
            ("a`b.md", "a%60b.md"),
            ("a\tb.md", "a%09b.md"),
            ("a\nb.md", "a%0Ab.md"),
            ("a\u{1}b.md", "a%01b.md"),
            ("a\u{7f}b.md", "a%7Fb.md"),
            ("a\u{a0}b.md", "a%C2%A0b.md"),
            ("a\u{3000}b.md", "a%E3%80%80b.md"),
            ("caf\u{e9}-\u{65e5}.md", "caf\u{e9}-\u{65e5}.md"),
            ("a|b.md", "a%7Cb.md"),
            ("a*b*[c]!'\"+=,@$.md", "a*b*[c]!'\"+=,@$.md"),
        ] {
            assert_eq!(link_destination(path), destination, "{path:?}");
        }
    }

    /// The marks of a code span are longer than each run of backticks in the
    /// text, so nothing inside the text closes the span.
    #[test]
    fn a_code_span_ends_where_its_text_ends() {
        for (text, span) in [
            ("docs/a b.md", "`docs/a b.md`"),
            ("a`b.md", "``a`b.md``"),
            ("a``b`c.md", "```a``b`c.md```"),
            ("`a.md", "`` `a.md ``"),
            ("a.md`", "`` a.md` ``"),
        ] {
            assert_eq!(code_span(text), span, "{text:?}");
        }
    }

    /// A heading nests one level for each bound facet, from `##`, and stops
    /// at `######`, the deepest heading Markdown has. A seven-facet path puts
    /// its fifth, sixth and seventh values at level six.
    #[test]
    fn a_heading_nests_to_level_six_and_no_deeper() {
        let facets: Vec<String> = ["a", "b", "c", "d", "e", "f", "g"]
            .iter()
            .map(|facet| facet.to_string())
            .collect();
        let path = "d/a/b/c/d/e/f/g/x.md".to_string();
        let values = std::collections::BTreeMap::from([(path.clone(), facets.clone())]);
        let out = render(
            "deep",
            "d/README.md",
            &[Pointer {
                path,
                id: None,
                kind: "decision".to_string(),
                name: Some("X".to_string()),
                purpose: None,
                summary: None,
                unwarranted: false,
                outside: None,
                lifecycle: Default::default(),
            }],
            &std::collections::BTreeMap::new(),
            None,
            false,
            &super::Layout {
                show: crate::Show {
                    bound_facets: true,
                    ..crate::Show::default()
                },
                groups: Some(super::Groups { facets, values }),
            },
        );
        assert!(
            out.contains(
                "\n## a\n\n### b\n\n#### c\n\n##### d\n\n###### e\n\n###### f\n\n###### g\n\n- [X](a/b/c/d/e/f/g/x.md)\n"
            ),
            "{out}"
        );
    }

    /// A heading value is a folder name, so it never means emphasis or code.
    #[test]
    fn heading_text_escapes_emphasis_and_code_too() {
        assert_eq!(heading_text("billing"), "billing");
        assert_eq!(heading_text("a_b*c`d"), r"a\_b\*c\`d");
        assert_eq!(heading_text(r"x[y]<z\"), r"x\[y\]\<z\\");
    }
    use headwater_query::Pointer;

    /// A warrant outside [authoring and lifecycle](../../../../docs/spec/authoring-and-lifecycle.md)'s closed set is stated as what it is, and is
    /// not called `asserted` (#1438). An `asserted` one keeps its sentence.
    #[test]
    fn a_warrant_outside_the_closed_set_is_stated_and_not_called_asserted() {
        let pointer = |path: &str, outside: Option<&str>| Pointer {
            path: path.to_string(),
            id: None,
            kind: "decision".to_string(),
            name: None,
            purpose: None,
            summary: Some("a summary".to_string()),
            unwarranted: true,
            outside: outside.map(str::to_string),
            lifecycle: Default::default(),
        };
        let out = render(
            "decisions",
            "d/README.md",
            &[
                pointer("d/0001.md", Some("proposed")),
                pointer("d/0002.md", None),
            ],
            &std::collections::BTreeMap::new(),
            None,
            false,
            &super::Layout::default(),
        );
        assert!(
            out.contains(
                "a summary (warrant `proposed` is not one of the four values, so no acceptance \
                 is read from it)\n"
            ),
            "{out}"
        );
        assert!(
            out.contains("a summary (asserted, and no human has accepted it)\n"),
            "{out}"
        );
        assert_eq!(out.matches("asserted").count(), 1, "{out}");
    }

    /// The case a shelf index never reaches and a declared output path does.
    /// A leading `/` was the earlier answer, and a renderer reads it as a path
    /// on the host rather than as a path in the repository.
    #[test]
    fn a_document_outside_the_output_directory_is_reached_by_walking_up() {
        assert_eq!(
            relative("docs/spec", "docs/decisions/0001-a.md"),
            "../decisions/0001-a.md"
        );
        assert_eq!(relative("a/b/c", "d/e.md"), "../../../d/e.md");
    }

    /// The case a shelf index does reach, unchanged.
    #[test]
    fn a_document_under_the_output_directory_keeps_its_bare_name() {
        assert_eq!(
            relative("docs/decisions", "docs/decisions/0001-a.md"),
            "0001-a.md"
        );
        assert_eq!(
            relative("docs", "docs/decisions/0001-a.md"),
            "decisions/0001-a.md"
        );
        assert_eq!(relative("", "docs/a.md"), "docs/a.md");
    }
}
