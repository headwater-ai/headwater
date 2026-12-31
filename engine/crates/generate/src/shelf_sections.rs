// SPDX-License-Identifier: Apache-2.0
//! The shelf sections: one heading for each document on a shelf.
//!
//! # What this kind is for, and how it differs from a shelf index
//!
//! [`crate::shelf_index`] writes one bullet for each document. A bullet carries
//! no anchor, so nothing outside the file can cite one row of it. This kind
//! writes one **heading** for each document, and a heading is an address: a
//! reader, an evaluation and an agent can all cite `file.md#the-heading` and
//! land on the row rather than on the file.
//!
//! That is the whole of the difference, and it is why the two are two kinds
//! rather than one kind with a member. A member that changed the emitted shape
//! would be read by one kind and ignored by seven, which is the position that
//! the meta-schema's `kind` value set exists to avoid. The declaration names
//! the shape it wants, and an emitter answers to that name.
//!
//! # The heading text comes from a facet, and the facet is reached by its role
//!
//! A heading is prose, and this module writes none of it. The text is the value
//! of the facet in the `name` role, which
//! [the taxonomy model](../../../../docs/spec/taxonomy-model.md#the-meta-schema)
//! carries in the closed role registry. Three candidates were argued and two
//! are refused.
//!
//! - **The identifier.** `HW-DR-0009` is minted once and never edited, which
//!   makes it the stable choice and the useless one. An index of identifiers is
//!   the artifact that the decision-record entry declared `title` to escape.
//! - **A template on the declaration.** The largest of the three, and the one
//!   that puts authored prose in a taxonomy source. The taxonomy is not under
//!   the corpus root, so no census row covers it, no language regime binds it,
//!   and no rule reads its links. Prose that a corpus governs would move to the
//!   one file that the corpus cannot see.
//!   [Q4](../../../../docs/spec/decisions.md#q4--relation-storage) refused a
//!   second authoring location for an edge. This is the same refusal for prose,
//!   and prose is the thing the system exists to govern.
//! - **A facet, read by role.** What ships. A role is the taxonomy's own
//!   statement of what a value is for, and it is the only thing an emitter may
//!   read. Reading the facet by *name* would bind this module to `title`, which
//!   means something in the decision-record entry and nothing outside it.
//!   [`headwater_query::Surface::summary`] already takes this posture over the
//!   `scent` role, and this is that rule applied a second time.
//!
//! So a projection interpolates a path into a path, and a facet value into a
//! body. It interpolates nothing that an author wrote in a taxonomy.
//!
//! # Every decline is whole, and never per document
//!
//! A file with one section missing is worse than no file. A reader cannot see
//! the absence, and a citation into the missing section fails with no statement
//! anywhere about why. So a shelf whose documents cannot all be named produces
//! no file at all, and the plan reports the document that stopped it. That is
//! [the assurance model](../../../../docs/spec/assurance-model.md)'s rule against a silent
//! pass, applied to a write.
//!
//! # Two documents may not carry one name
//!
//! Two headings with one text produce one anchor, and a citation cannot say
//! which of the two it meant. Markdown renderers disambiguate by appending an
//! ordinal, so the second anchor depends on the reading order, which a corpus
//! edit moves. Reported, and no file written.

use crate::{pointers, Declaration, Kind, Output, Plan, Region, Unwritten};
use headwater_census::census::Census;
use headwater_query::{Document, Pointer, Surface};

/// The placeholder a shelf sections output path may carry, as for an index.
const SHELF: &str = "{shelf}";

/// One document, with the heading that stands for it.
struct Section {
    name: String,
    pointer: Pointer,
    /// ` (draft)`, ` (superseded)` and the like for a document whose state is
    /// not live, and nothing otherwise. See [`crate::unlive_marks`].
    mark: Option<String>,
}

pub(crate) fn emit(
    surface: &Surface<'_>,
    census: &Census,
    declaration: &Declaration,
    plan: &mut Plan,
) {
    if let Some(region) = &declaration.region {
        fill(surface, census, declaration, region, plan);
        return;
    }
    let taxonomy = surface.taxonomy();
    let wanted: Vec<String> = match declaration.shelves.is_empty() {
        true => taxonomy.shelves.iter().map(|s| s.name.clone()).collect(),
        false => declaration.shelves.clone(),
    };

    if wanted.len() > 1 && !declaration.output.contains(SHELF) {
        plan.unwritten.push(Unwritten {
            at: declaration.output.clone(),
            kind: Kind::ShelfSections,
            reason: format!(
                "covers {} shelves and its output holds no `{SHELF}`, so every shelf would be \
                 written over the last one",
                wanted.len()
            ),
        });
        return;
    }

    // An identity is one document's, and a declaration that covers several
    // shelves writes several files. Writing one identifier into each of them
    // mints a collision that the identifier index would report against files
    // nobody wrote by hand.
    if wanted.len() > 1 && declaration.identity.is_some() {
        plan.unwritten.push(Unwritten {
            at: declaration.output.clone(),
            kind: Kind::ShelfSections,
            reason: format!(
                "covers {} shelves and states one `identity`, so every file it wrote would carry \
                 the same identifier",
                wanted.len()
            ),
        });
        return;
    }

    for name in wanted {
        let Some(shelf) = taxonomy.shelves.iter().find(|shelf| shelf.name == name) else {
            plan.unwritten.push(Unwritten {
                at: format!("{} for {name}", declaration.output),
                kind: Kind::ShelfSections,
                reason: "names a shelf this taxonomy does not declare".to_string(),
            });
            continue;
        };
        if let Some(reason) = crate::shelf_index::repeats_identity(declaration, shelf) {
            plan.unwritten.push(Unwritten {
                at: declaration.output.clone(),
                kind: Kind::ShelfSections,
                reason,
            });
            continue;
        }

        for (path, on_shelf) in crate::shelf_index::files(surface, declaration, shelf, plan) {
            let sections = match named(surface, &on_shelf) {
                Ok(sections) => sections,
                Err(reason) => {
                    plan.unwritten.push(Unwritten {
                        at: path,
                        kind: Kind::ShelfSections,
                        reason,
                    });
                    continue;
                }
            };

            // The identity of the file, before its body, because a declaration that
            // cannot say what the file is produces no file at all. A block written
            // after the sections would put a document in the corpus that carries an
            // identifier nothing resolves.
            let front = match &declaration.identity {
                None => None,
                Some(identity) => {
                    // The one required facet nothing derives. It names the shelf
                    // and counts nothing: a count here is a fold that a text merge
                    // of two branches writes wrong with no conflict (#1058), and
                    // other pages copy this summary, so the count would reach them
                    // too.
                    let composed = crate::derived::Composed {
                        summary: format!(
                        "One heading for each document on the `{name}` shelf, so that a citation \
                         naming one of them resolves in this file."
                    ),
                        sources: on_shelf.iter().map(|document| document.path).collect(),
                        // The same reading as the shelf index: one withdrawn
                        // section does not withdraw the file that holds it.
                        state: None,
                    };
                    match crate::identity::front_matter(
                        surface,
                        identity,
                        &path,
                        Kind::ShelfSections,
                        &composed,
                    ) {
                        Ok(block) => Some(block),
                        Err(reason) => {
                            plan.unwritten.push(Unwritten {
                                at: path,
                                kind: Kind::ShelfSections,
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
                &sections,
                front.as_deref(),
            );
            // The body half of the same question `front_matter` asked of the block.
            // It runs here rather than there because a section contract is about
            // headings, and the headings do not exist until this line.
            if let Some(declared) = &declaration.identity {
                if let Err(reason) = crate::identity::unheld(surface, &declared.kind, &bytes) {
                    plan.unwritten.push(Unwritten {
                        at: path,
                        kind: Kind::ShelfSections,
                        reason,
                    });
                    continue;
                }
            }
            plan.outputs.push(Output {
                bytes,
                path,
                kind: Kind::ShelfSections,
                committed: true,
                declared: Some(declaration.output.clone()),
            });
        }
    }
}

/// Fill the region `region` of the authored file the declaration names
/// ([HW-DR-0181](../../../../docs/decisions/0181-a-shelf-sections-projection-may-fill-a-marked-region-of-an-authored-document-with-the-full-text-of-each-document-on-its-shelf.md)).
///
/// Each entry is a heading with the document's name, the pointer line, and
/// the document's whole body. The heading stands one level below the nearest
/// heading above the region, and the body's headings move to stand below it.
/// Each relative link of a body is rewritten from the file's directory, so a
/// link in a copy names its source and never a copy.
///
/// The emitter reads the file as the census read it, for the level and for
/// the headings outside the region. Whether the file and its region are there
/// is [`crate::run`]'s to refuse, because a refusal there fails the run and a
/// line here does not. So where the census holds no such region, the emitter
/// writes the region as though no heading stood above it, and the run then
/// refuses it.
///
/// Every decline is whole, for the reason this module's header gives.
fn fill(
    surface: &Surface<'_>,
    census: &Census,
    declaration: &Declaration,
    region: &str,
    plan: &mut Plan,
) {
    let path = declaration.output.clone();
    let at = headwater_graph::anchors::region_identity(&path, region);
    let decline = |plan: &mut Plan, reason: String| {
        plan.unwritten.push(Unwritten {
            at: at.clone(),
            kind: Kind::ShelfSections,
            reason,
        });
    };
    // The declaration reader admits a region over exactly one shelf.
    let [name] = declaration.shelves.as_slice() else {
        decline(
            plan,
            "a region is filled from exactly one shelf".to_string(),
        );
        return;
    };
    if !surface
        .taxonomy()
        .shelves
        .iter()
        .any(|shelf| &shelf.name == name)
    {
        decline(
            plan,
            format!("names the shelf `{name}`, which this taxonomy does not declare"),
        );
        return;
    }
    let listed = crate::shelf_index::listed(surface, declaration, name);
    let sections = match listed.and_then(|on_shelf| named(surface, &on_shelf)) {
        Ok(sections) => sections,
        Err(reason) => {
            decline(plan, reason);
            return;
        }
    };
    let parsed: std::collections::BTreeMap<&str, &headwater_doc::Document> = census
        .rows
        .iter()
        .filter_map(|row| Some((row.path.as_str(), row.document.as_deref()?)))
        .collect();
    let (above, outside) = match parsed.get(path.as_str()) {
        Some(target) => placement(target, &path, region),
        None => (1, Vec::new()),
    };
    let entry = above + 1;
    if entry > 6 {
        decline(
            plan,
            format!(
                "the nearest heading above the region is at level {above}, so each entry would \
                 stand at level {entry}, past level 6"
            ),
        );
        return;
    }
    if let Some(section) = sections
        .iter()
        .find(|section| outside.contains(&section.name))
    {
        decline(
            plan,
            format!(
                "`{}` is named `{}`, and `{path}` heads a section outside the region with that \
                 text, so the entry would take that heading's anchor",
                section.pointer.path, section.name
            ),
        );
        return;
    }
    let base = crate::shelf_index::parent_of(&path);
    let mut bytes = String::new();
    for section in &sections {
        bytes.push_str(&format!(
            "\n{} {}\n\n",
            "#".repeat(usize::from(entry)),
            section.name
        ));
        bytes.push_str(&pointer_line(&base, section));
        bytes.push('\n');
        let Some(copied) = parsed
            .get(section.pointer.path.as_str())
            .and_then(|document| crate::copy::body(document))
        else {
            continue;
        };
        if copied.holds("headwater:region") || copied.holds("headwater:endregion") {
            decline(
                plan,
                format!(
                    "`{}` holds a region marker, and a copy of it would put one region inside \
                     another",
                    section.pointer.path
                ),
            );
            return;
        }
        let shift = match copied.highest() {
            Some(highest) => i16::from(entry) + 1 - i16::from(highest),
            None => 0,
        };
        let copied = match copied.shifted(shift) {
            Ok(copied) => copied,
            Err(reason) => {
                decline(plan, format!("in `{}`, {reason}", section.pointer.path));
                return;
            }
        };
        let (text, left) = crate::copy::relinked(&copied, &section.pointer.path, &base);
        for link in left {
            plan.unwritten.push(Unwritten {
                at: section.pointer.path.clone(),
                kind: Kind::ShelfSections,
                reason: format!(
                    "the body holds the link `{link}`, and the region `{at}` leaves it as \
                     written, so it does not resolve from that file. Write it as a Markdown link \
                     with a plain destination"
                ),
            });
        }
        if !text.is_empty() {
            bytes.push('\n');
            bytes.push_str(&text);
            bytes.push('\n');
        }
    }
    bytes.push('\n');
    plan.regions.push(Region {
        path,
        name: region.to_string(),
        bytes,
    });
}

/// Where the region `region` of the authored `target` stands: the level of
/// the nearest heading above its opening marker, 1 where none is, and the
/// text of each heading outside it. A file that holds no such region reads as
/// one with no heading at all, and [`crate::run`] refuses it.
fn placement(target: &headwater_doc::Document, path: &str, region: &str) -> (u8, Vec<String>) {
    let Some((body, opens)) = target.body_source() else {
        return (1, Vec::new());
    };
    let Ok(range) = headwater_graph::anchors::region_range(body.as_bytes(), path, region) else {
        return (1, Vec::new());
    };
    let mut above = 1;
    let mut outside = Vec::new();
    for heading in target.body.headings() {
        let Some(at) = heading.span.start.offset.checked_sub(opens) else {
            continue;
        };
        if range.contains(&at) {
            continue;
        }
        if let Some(level) = heading.opens_section().filter(|_| at < range.start) {
            above = level;
        }
        outside.push(heading.text().trim().to_string());
    }
    (above, outside)
}

/// The sections of one file, in reading order, one for each document it lists,
/// or why it is not written: a document the taxonomy cannot name, and two
/// documents with one name.
fn named(surface: &Surface<'_>, on_shelf: &[Document<'_>]) -> Result<Vec<Section>, String> {
    let mut ordered = pointers(surface, on_shelf);
    surface.by_precedence(&mut ordered);

    // The heading of each document, in the order the sections will be
    // written. A document the taxonomy cannot name stops the whole file.
    let mut sections = Vec::new();
    // This kind takes no `show`, so the mark has no condition: every state
    // that is not live is marked, as an index that states `show: [state]`
    // marks it (#2551, emitter set 2).
    let marks = crate::unlive_marks(surface, on_shelf);
    for pointer in ordered {
        let Some(document) = on_shelf
            .iter()
            .find(|document| document.path == pointer.path)
        else {
            continue;
        };
        match surface.name(document) {
            Some(text) => sections.push(Section {
                name: text,
                mark: marks.get(&pointer.path).cloned(),
                pointer,
            }),
            None => return Err(unnamed(surface, &pointer)),
        }
    }
    if let Some(reason) = collision(&sections) {
        return Err(reason);
    }
    Ok(sections)
}

/// Why one document could not be named, stated so that a reader knows whether
/// to edit the taxonomy or the document.
///
/// The two cases are far apart. A taxonomy with no facet in the `name` role
/// cannot name anything, so no document on the shelf is at fault and the repair
/// is a declaration. A taxonomy that has the facet and a document that leaves it
/// empty is one document short, and the repair is in that document.
fn unnamed(surface: &Surface<'_>, pointer: &Pointer) -> String {
    match surface.name_facet() {
        Some(facet) => format!(
            "`{}` declares no `{facet}`, and a section needs a heading that the corpus states. \
             A file with one section missing hides the document it dropped",
            pointer.path
        ),
        None => "this taxonomy declares no facet in the `name` role, and a heading is the value \
                 of that facet. Declare one, or write a `shelf_index` instead"
            .to_string(),
    }
}

/// Two sections whose headings would produce one anchor.
fn collision(sections: &[Section]) -> Option<String> {
    for (at, section) in sections.iter().enumerate() {
        if let Some(first) = sections[..at]
            .iter()
            .find(|earlier| earlier.name == section.name)
        {
            return Some(format!(
                "`{}` and `{}` both declare the name `{}`. Two headings with one text share one \
                 anchor, so a citation cannot say which document it meant",
                first.pointer.path, section.pointer.path, section.name
            ));
        }
    }
    None
}

fn render(shelf: &str, output: &str, sections: &[Section], front: Option<&str>) -> String {
    let mut out = String::new();
    // One marker, in whichever of the two places the file's shape admits. A
    // document declares an identity, so its marker is a member of the block; a
    // list declares none, so its marker is the first line. Writing both would
    // say one thing twice and leave a comment above the fences, where no
    // front-matter parser reads it.
    match front {
        Some(block) => out.push_str(block),
        None => {
            let mark = headwater_mark::marker(Kind::ShelfSections.name(), output)
                .unwrap_or_else(|| format!("<!-- {} -->", headwater_mark::MARKER));
            out.push_str(&mark);
            out.push_str("\n\n");
        }
    }
    out.push_str("# ");
    out.push_str(shelf);
    out.push_str("\n\n");
    // No count of the sections, for the reason [`crate::shelf_index`] gives.
    out.push_str(
        "The documents on this shelf, in the reading order this corpus derives. Each heading \
         below is the name that the document declares, so a citation of a heading is a citation \
         of a document.\n",
    );
    let base = crate::shelf_index::parent_of(output);
    for section in sections {
        out.push_str(&format!("\n## {}\n\n", section.name));
        out.push_str(&pointer_line(&base, section));
        out.push('\n');
    }
    out
}

/// The line under one heading: the identifier linked from `base`, the mark
/// of a state that is not live, the summary and the warrant note. The mark
/// stands here and never in the heading, because a citation names the
/// heading. A `shelf_sections` file and a region (HW-DR-0181) write the same
/// line.
fn pointer_line(base: &str, section: &Section) -> String {
    let mut line = String::new();
    let target = crate::shelf_index::link_destination(&crate::shelf_index::relative(
        base,
        &section.pointer.path,
    ));
    let label = section
        .pointer
        .id
        .clone()
        .unwrap_or_else(|| crate::shelf_index::file_name(&section.pointer.path));
    // The heading carries the name and this line carries the identifier,
    // and the two together are what one row of this kind says. So this is
    // the one emitter of the three that does not call [`crate::label`].
    // `label` answers the question "one string for this document, and the
    // caller has room for exactly one": [`crate::shelf_index`] writes a
    // bullet and [`crate::site_nav`] writes a navigation entry, and each
    // has room for one. This kind has room for two, because a heading is
    // the address a citation lands on and the line under it is the link.
    // Reading the name in both places would print it twice and drop the
    // identifier from the only rendered surface that still shows one.
    //
    // The two emitters therefore differ in what they show and never in
    // what they claim. `docs/decisions/README.md` renders a decision as
    // `[Q1 — Implementation language](…)`, and
    // `docs/spec/open-questions.md` renders the same decision as a
    // heading `## Q1 — Implementation language` over `[HW-DR-0001](…)`.
    // A reader of the second learns one more thing about the same row.
    // The file name stays the fall-through for a document with no
    // identifier, because a poor label is better than a missing link.
    //
    // It also keeps this module out of the business of guessing whether a
    // summary ends a sentence, which is punctuation that no facet states.
    line.push_str(&format!(
        "[{}]({target})",
        crate::shelf_index::link_text(&label)
    ));
    // On the link line and never in the heading: a heading is the address
    // a citation lands on, and a state change must not move it.
    if let Some(mark) = &section.mark {
        line.push_str(mark);
    }
    if let Some(summary) = &section.pointer.summary {
        line.push_str(&format!(" — {summary}"));
    }
    // Distribution and federation (docs/spec/distribution-and-federation.md) rules that an emitter which cannot carry the warrant does not
    // carry the content. Markdown carries it, so the section says it.
    match (&section.pointer.outside, section.pointer.unwarranted) {
        (Some(warrant), _) => line.push_str(&format!(
            " (warrant `{warrant}` is not one of the four values, so no acceptance is read \
             from it)"
        )),
        (None, true) => line.push_str(" (asserted, and no human has accepted it)"),
        (None, false) => {}
    }
    line
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The sections of a region go below the heading that the page puts above
    /// it, and a heading in a footnote is not that one (#2817). Its text is
    /// still a name that no entry can take, because it is an address (#2892).
    #[test]
    fn a_heading_in_a_footnote_is_not_the_heading_above_a_region() {
        let source = "---\nid: X\n---\n\n## A\n\n[^1]: #### B\n\n<!-- headwater:region r -->\n<!-- headwater:endregion r -->\n";
        let document = headwater_doc::parse(source).expect("it parses");
        assert_eq!(
            placement(&document, "x.md", "r"),
            (2, vec!["A".to_string(), "B".to_string()])
        );
    }

    fn pointer(path: &str, id: &str) -> Pointer {
        Pointer {
            path: path.to_string(),
            id: Some(id.to_string()),
            kind: "decision".to_string(),
            name: None,
            purpose: None,
            summary: Some("a summary".to_string()),
            unwarranted: false,
            outside: None,
            lifecycle: Default::default(),
        }
    }

    fn section(path: &str, id: &str, name: &str) -> Section {
        Section {
            name: name.to_string(),
            pointer: pointer(path, id),
            mark: None,
        }
    }

    /// The property the whole kind exists for: a heading, and therefore an
    /// anchor, for each document.
    #[test]
    fn every_document_gets_a_heading() {
        let sections = vec![
            section("d/0001.md", "DR-1", "Q1 — Implementation language"),
            section("d/0002.md", "DR-2", "Q2 — Schema format"),
        ];
        let out = render("decisions", "d/README.md", &sections, None);
        assert!(out.contains("\n## Q1 — Implementation language\n"), "{out}");
        assert!(out.contains("\n## Q2 — Schema format\n"), "{out}");
        assert!(
            out.starts_with("<!-- headwater:generated shelf_sections."),
            "{out}"
        );
        assert_eq!(out.matches("\n## ").count(), 2, "{out}");
    }

    /// A warrant outside [authoring and lifecycle](../../../../docs/spec/authoring-and-lifecycle.md)'s closed set is stated as what it is, and is
    /// not called `asserted` (#1438). An `asserted` one keeps its sentence.
    #[test]
    fn a_warrant_outside_the_closed_set_is_stated_and_not_called_asserted() {
        let mut outside = section("d/0001.md", "DR-1", "Q1");
        outside.pointer.unwarranted = true;
        outside.pointer.outside = Some("proposed".to_string());
        let mut asserted = section("d/0002.md", "DR-2", "Q2");
        asserted.pointer.unwarranted = true;
        let out = render("decisions", "d/README.md", &[outside, asserted], None);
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

    /// The body under a heading is exactly the row that the shelf index
    /// writes, so the two kinds never disagree about how one document reads.
    #[test]
    fn the_section_body_carries_the_cue_then_the_destination() {
        let sections = vec![section("d/0001.md", "DR-1", "Q1")];
        let out = render("decisions", "d/README.md", &sections, None);
        assert!(out.contains("[DR-1](0001.md) — a summary"), "{out}");
    }

    /// Two documents with one name would produce one anchor, and the second
    /// anchor a renderer mints depends on the order. Refused.
    #[test]
    fn two_documents_with_one_name_are_refused() {
        let sections = vec![
            section("d/0001.md", "DR-1", "Relation storage"),
            section("d/0002.md", "DR-2", "Relation storage"),
        ];
        let reason = collision(&sections).expect("the collision is reported");
        assert!(reason.contains("d/0001.md"), "{reason}");
        assert!(reason.contains("d/0002.md"), "{reason}");
        assert!(reason.contains("Relation storage"), "{reason}");
    }

    /// A document declares an identity, and the marker moves inside the block.
    /// A comment above the fences would put the block on line two, where no
    /// front-matter parser reads it, so the two shapes have to be exclusive.
    #[test]
    fn an_identity_block_carries_the_marker_and_the_body_follows_it() {
        let sections = vec![section("d/0001.md", "DR-1", "Q1 — Implementation language")];
        let block = "---\n\"headwater:generated\": \"shelf_sections. x\"\nid: HW-REG-x\n---\n\n";
        let out = render(
            "decisions",
            "docs/spec/open-questions.md",
            &sections,
            Some(block),
        );
        assert!(out.starts_with("---\n"), "{out}");
        assert!(
            headwater_mark::carries_marker("docs/spec/open-questions.md", &out),
            "{out}"
        );
        assert!(out.contains("\n---\n\n# decisions\n"), "{out}");
        assert!(out.contains("\n## Q1 — Implementation language\n"), "{out}");
        // One marker, and never two. A file that carried both would state one
        // fact twice, which is the drift a generated file exists to remove.
        assert_eq!(out.matches(headwater_mark::MARKER).count(), 1, "{out}");
    }

    /// The shape that shipped first, unchanged: no identity, so a first-line
    /// comment and no front matter at all.
    #[test]
    fn a_list_with_no_identity_keeps_its_first_line_marker() {
        let sections = vec![section("d/0001.md", "DR-1", "Q1")];
        let out = render("decisions", "d/README.md", &sections, None);
        assert!(
            out.starts_with("<!-- headwater:generated shelf_sections."),
            "{out}"
        );
        assert!(!out.contains("\n---\n"), "{out}");
    }

    #[test]
    fn distinct_names_collide_with_nothing() {
        let sections = vec![
            section("d/0001.md", "DR-1", "One"),
            section("d/0002.md", "DR-2", "Two"),
        ];
        assert!(collision(&sections).is_none());
    }
}
