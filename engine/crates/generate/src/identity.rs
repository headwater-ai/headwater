// SPDX-License-Identifier: Apache-2.0
//! The `identity` block: what a generated document declares about itself.
//!
//! # Why a projection needs one at all
//!
//! A shelf index carries no front matter, and that is right for it. Nothing
//! cites `docs/decisions/README.md`, no edge names it, and a block on it would
//! state facts that no reader and no rule ever asks for.
//!
//! A projection that takes over the path of a document is a different artifact.
//! `docs/spec/open-questions.md` carries `HW-REG-open-questions`, and three
//! documents name that identifier. A file at that path with no front matter
//! holds no identifier, so it is no node, so every one of those three edges
//! resolves to nothing. The census admits a generated Markdown document that
//! carries the marker inside its front-matter block, and this block is what
//! makes an emitter able to write one.
//!
//! # The block is closed at three scalars
//!
//! `id`, `kind` and `name`. An identifier is minted once and is a declaration. A
//! kind is a declaration. A name is a declaration too: it is what the document
//! is called, and a taxonomy that requires the facet in the `name` role of a
//! generated document's kind is already asking for one. `decision_register`
//! requires `title`, and the tombstone at `docs/spec/open-questions.md` is a
//! `decision_register` that had no way to supply it, so
//! [`crate::label`] fell through to the identifier and a reader met
//! `HW-REG-open-questions` in the sidebar, the browser tab and the shelf's own
//! index page ([#627](https://github.com/headwater-ai/headwater/issues/627)).
//!
//! A summary, a status, a date and a body are prose, and no member here can
//! carry one. That is a rule about this block and never an exemption for the
//! document: [`crate::derived`] writes every other facet the kind requires, and
//! [HW-DR-0063](../../../../docs/decisions/0063-every-required-facet-of-a-generated-document-is-derived-and-the-emitter-composes-the-summary.md)
//! is why the values are computed rather than declared here.
//!
//! `name` is not prose either: it is a label, it cannot be a sentence, and
//! eight shelves of this repository already declare a free-text `title:` in a
//! taxonomy source that `crate::shelf_label` renders into a navigation key, a
//! heading and a served `<title>`. Admitting the same short string for a
//! document rather than for a shelf adds no class of prose that the taxonomy
//! source did not already hold.
//!
//! The member names the *role* and never the facet, for the reason
//! [`crate::label`] gives: `title` means something in one taxonomy and nothing
//! in the next.
//!
//! The refusal that this shape holds is the one the shelf-sections emitter
//! already made against a `template`: a taxonomy source sits outside the corpus
//! root, so prose written there moves to the one file that no census row covers
//! and no language regime binds. A member that took an open mapping of facets
//! would have re-admitted that prose under a different syntax, and the earlier
//! refusal would then have been a ruling about punctuation rather than about
//! substance. Two scalars cannot express a sentence, so it stays a ruling about
//! substance.
//!
//! # `kind` names a kind, and the shelf says what to write for it
//!
//! A declaration states the kind it wants and never the facet that carries it.
//! What the front matter needs in order to resolve that kind belongs to the
//! shelf that claims the output path:
//!
//! - a **heterogeneous** shelf declares a discriminator, so the block writes
//!   `{discriminator}: {kind}`, and the kind has to be one the shelf admits;
//! - a **homogeneous** shelf states the kind itself, and
//!   [The taxonomy model](../../../../docs/spec/taxonomy-model.md) forbids restating it,
//!   so the block writes no facet at all and the declared kind has to agree with
//!   the shelf's.
//!
//! A path that no shelf claims resolves to no kind however the block is
//! written, and the declaration is refused rather than written as a file that
//! reaches no index.
//!
//! # The edges are derived, and none of them is declared here
//!
//! [Q4](../../../../docs/spec/decisions.md#q4--relation-storage) rules that
//! front matter is the one place an edge is authored. A taxonomy source is not
//! front matter, so an `identity` block that listed relations would be the
//! second authoring location that Q4 refused.
//!
//! A generated document still owes edges, because `reciprocal: required` obliges
//! the far end of every such pair to declare its half. Those halves are not new
//! facts. Each one is the inverse of an edge that another document already
//! wrote, and the corpus already holds every part of it: the relation, the
//! direction and the identifier at each end. So the emitter derives them, and it
//! derives nothing else. A generated document carries the reciprocal half of
//! every edge that another document declares into it, and no other edge.
//!
//! The derivation reads the *raw* target of each incoming edge rather than the
//! resolved one, and that is what makes one pass enough. A resolved target needs
//! this document to be in the identifier index already, which it is not on the
//! run that first writes it. Reading the raw target gives the same answer on the
//! first run and on every run after it.

use crate::derived::Composed;
use crate::{DeclaredIdentity, Kind};
use headwater_census::shelves::{DeclarationError, ShelfBody};
use headwater_graph::declarations::Direction;
use headwater_graph::Reciprocal;
use headwater_query::Surface;
use headwater_yaml::value::{Mapping, Value};
use headwater_yaml::Span;

/// Read the `identity` block of one `projections` entry.
///
/// A kind whose output is not a document of the corpus is refused here rather
/// than at the emitter, because the refusal is a property of the declaration and
/// a reader of the taxonomy is the person who can act on it.
pub(crate) fn read(
    body: &Mapping,
    kind: Kind,
    index: usize,
    span: Span,
    errors: &mut Vec<DeclarationError>,
) -> Option<DeclaredIdentity> {
    let node = body.get("identity")?;
    if !writes_a_document(kind) {
        errors.push(DeclarationError {
            message: format!(
                "`projections.{index}` states an `identity`, and `{}` does not write a document \
                 of this corpus. An identity says which document a generated file is, and only a \
                 projection that writes Markdown into the corpus produces one",
                kind.name()
            ),
            span,
        });
        return None;
    }
    let Value::Map(block) = &node.value else {
        errors.push(DeclarationError {
            message: format!(
                "`projections.{index}.identity` is {}, and an identity is a block",
                node.value.kind_name()
            ),
            span: node.span,
        });
        return None;
    };
    let id = scalar(block, "id", index, node.span, errors);
    let kind = scalar(block, "kind", index, node.span, errors);
    let name = optional_scalar(block, "name");
    Some(DeclaredIdentity {
        id: id?,
        kind: kind?,
        name,
    })
}

/// Whether a kind writes a Markdown document into the corpus.
///
/// The three that do are the two shelf emitters and the probe result.
/// `graph_export` writes JSON, which is not a document of this corpus whatever
/// its front matter would say. The unbuilt kinds are refused for the same reason
/// the generator gives for not emitting them: no document states the artifact's
/// form, so nothing states whether it is a document.
///
/// A probe result is the case that makes the block earn its keep a second time.
/// [AI integration](../../../../docs/spec/ai-integration.md) asks a result to be citable, and a rate that no document can name is a
/// number a reader reaches only by opening the file it happens to sit in.
fn writes_a_document(kind: Kind) -> bool {
    matches!(
        kind,
        Kind::ShelfIndex | Kind::ShelfSections | Kind::ProbeResult
    )
}

/// A member the block may state and need not.
///
/// A missing `name` is the shape every declaration had before the member
/// existed, so it is not an error. An empty one is: a declaration that wrote
/// `name: ""` asked for a label and would get the identifier, which is the
/// defect rather than the fix. It is reported as absent so that the required
/// facet reports missing where a check reads it, rather than the block writing
/// a blank facet that resolves to nothing.
fn optional_scalar(block: &Mapping, member: &str) -> Option<String> {
    block
        .get(member)
        .and_then(|node| node.value.as_scalar())
        .map(|scalar| scalar.text.trim().to_string())
        .filter(|text| !text.is_empty())
}

fn scalar(
    block: &Mapping,
    member: &str,
    index: usize,
    span: Span,
    errors: &mut Vec<DeclarationError>,
) -> Option<String> {
    match block.get(member).and_then(|node| node.value.as_scalar()) {
        Some(scalar) if !scalar.text.trim().is_empty() => Some(scalar.text.clone()),
        _ => {
            errors.push(DeclarationError {
                message: format!("`projections.{index}.identity` states no `{member}`"),
                span,
            });
            None
        }
    }
}

/// The front-matter block a generated document at `output` carries, or the
/// reason it cannot carry one.
///
/// The marker is a member of the block rather than a line above it. A file whose
/// first line is a comment puts the fences on line two, where no front-matter
/// parser looks for them, so a document that declares an identity and a file
/// that carries a first-line marker are two shapes and never one.
pub(crate) fn front_matter(
    surface: &Surface<'_>,
    identity: &DeclaredIdentity,
    output: &str,
    projection: Kind,
    composed: &Composed<'_>,
) -> Result<String, String> {
    let discriminator = placement(surface, identity, output)?;
    let config = surface.config();
    let mut out = String::from("---\n");
    out.push_str(&headwater_mark::marker_member(projection.name()));
    out.push('\n');
    out.push_str(&format!("{}: {}\n", config.identifier_facet, identity.id));
    // Every facet the block itself writes, so that the derivation below states
    // a facet once and the refusal after it names only what neither answers.
    let mut written = vec![config.identifier_facet.clone()];
    if let Some((facet, value)) = discriminator {
        out.push_str(&format!("{facet}: {value}\n"));
        written.push(facet);
    }
    if let Some(name) = &identity.name {
        let Some(facet) = surface.name_facet() else {
            return Err(format!(
                "declares the name `{name}`, and this taxonomy puts no facet in the `name` role.                  A name is written under the facet that carries one, and a taxonomy that                  declares none names no document at all"
            ));
        };
        out.push_str(&format!("{facet}: {name}\n"));
        written.push(facet.to_string());
    }
    // A facet the claiming shelf's path binds is written by omission, and so is
    // one that takes its value from the corpus root (HW-DR-0207). The place is
    // its value (HW-DR-0139), and the census fills that value for a
    // generated row as it does for a typed one, so every reader reads it.
    // Stating it would be the second truth that ruling removes. It counts as
    // written so that neither the layout derivation below nor the refusal
    // after it answers for it again (#2320).
    for facet in given_by_place(surface, output) {
        if !written.contains(&facet) {
            written.push(facet);
        }
    }
    let derived = crate::derived::members(surface, identity, output, composed, &written)?;
    for (facet, value) in derived.values {
        out.push_str(&format!("{facet}: {value}\n"));
        written.push(facet);
    }
    unwritable(surface, identity, &written, &derived.unsupplied)?;
    let owed = reciprocals(surface, identity, output);
    if !owed.is_empty() {
        out.push_str(&format!("{}:\n", config.relations_facet));
        let mut written = String::new();
        for (relation, target) in &owed {
            if *relation != written {
                out.push_str(&format!("  {relation}:\n"));
                written = relation.clone();
            }
            out.push_str(&format!("    - {target}\n"));
        }
    }
    out.push_str("---\n\n");
    Ok(out)
}

/// Every facet that the place of `output` gives: each one the path of the shelf
/// claiming it binds, in pattern order, and each one its corpus root gives.
/// Empty where no shelf claims the path.
fn given_by_place(surface: &Surface<'_>, output: &str) -> Vec<String> {
    crate::shelf_of(output, surface)
        .map(|shelf| surface.taxonomy().supplied_at(shelf, output))
        .unwrap_or_default()
        .into_iter()
        .map(|(facet, _)| facet)
        .collect()
}

/// The reason no block can be written when the kind requires a facet that
/// nothing writing this file can answer.
///
/// # What this reads
///
/// The whole required set of the kind, against everything the file actually
/// carries: the three members of this block, every facet the path of the
/// claiming shelf binds or the corpus root gives, and every facet [`crate::derived`] computed. A facet left in the gap is one no author can
/// add, because a generated document's only writer is this engine, and one no
/// check reads, because the census excuses a marked file from every document
/// rule. So it would be silently absent forever, which is what
/// [#780](https://github.com/headwater-ai/headwater/issues/780) reported.
///
/// **The gap is empty over this repository.** `governed_document` requires
/// `status`, `status_since`, `last_verified` and `summary`, both generated kinds
/// inherit all four, and `decision_register` adds `doc_type`, `sequence` and
/// `title`. The block writes three of those, the derivation writes the rest, and
/// the two declarations this corpus makes are written whole. What this refusal
/// now guards is a taxonomy that requires a facet in no role this engine reads,
/// in no shelf layout and in no shelf path binding: `tier` and `arm` on a probe
/// transcript are that shape, and no projection writes one. A facet the shelf
/// path binds is written by omission, because the folder is its value
/// (HW-DR-0139, #2320).
///
/// # Why the refusal is here and not at the read
///
/// The declaration is read by [`crate::Projections::read`], which takes the
/// resolved taxonomy as a `&Mapping` and holds no shape, so it can resolve no
/// kind against the facets that kind requires. This function has a
/// [`Surface`], and [`Surface::shape`] carries `required_facets`. It also has
/// the shelf that claims the output path, which is what decides whether the
/// discriminator is a facet the block writes at all.
///
/// # Two causes, and two sentences
///
/// A facet in no role this engine reads, no shelf layout and no path binding is
/// the taxonomy's defect, and the sentence below says so. A facet in a role the engine derives,
/// whose sources carry no value, is not: the repair is a value on a source
/// document, and `unsupplied` carries that cause from [`crate::derived`]. Until
/// #820 both got the first sentence, which sent the reader to a taxonomy where
/// nothing was wrong.
fn unwritable(
    surface: &Surface<'_>,
    identity: &DeclaredIdentity,
    written: &[String],
    unsupplied: &[(String, String)],
) -> Result<(), String> {
    let missing: Vec<String> = surface
        .shape()
        .required_facets(&identity.kind)
        .into_iter()
        .filter(|facet| !written.contains(facet))
        .collect();
    if missing.is_empty() {
        return Ok(());
    }
    let kind = &identity.kind;
    let cause_of = |facet: &String| {
        unsupplied
            .iter()
            .find(|(named, _)| named == facet)
            .map(|(_, cause)| cause.as_str())
    };
    let mut reasons: Vec<String> = missing
        .iter()
        .filter_map(|facet| {
            cause_of(facet).map(|cause| {
                format!(
                    "declares the kind `{kind}`, and `{kind}` requires the facet `{facet}`, which \
                     this file cannot carry: {cause}"
                )
            })
        })
        .collect();
    let unread: Vec<&String> = missing
        .iter()
        .filter(|facet| cause_of(facet).is_none())
        .collect();
    if unread.is_empty() {
        return Err(reasons.join(". "));
    }
    let facets = unread
        .iter()
        .map(|facet| format!("`{facet}`"))
        .collect::<Vec<_>>()
        .join(", ");
    reasons.insert(
        0,
        format!(
            "declares the kind `{kind}`, and `{kind}` requires the facet {facets}, which nothing \
         writing this file can supply. This block writes the identifier, the discriminator of a \
         heterogeneous shelf and the facet in the `name` role, and the engine derives a state, \
         the two dates and the summary, and it omits a facet the shelf path binds because the \
         folder supplies it. A facet outside all of those carries no role this engine reads, no \
         shelf layout names it and no shelf path binds it. A generated document is the one document whose only \
         writer is this engine, so such a facet is one no author can add and no check reads"
        ),
    );
    Err(reasons.join(". "))
}

/// The reason no file can be written when the kind requires a section that the
/// body this emitter composed does not carry.
///
/// # Why this is a second refusal and not a clause of the first
///
/// [`unwritable`] above reads `facets.require` against the front-matter block,
/// and it can answer before a body exists because a block is a set of values
/// this engine either writes or does not. A section contract is about the body,
/// and the body of a generated document is composed out of the corpus rather
/// than out of the contract: a shelf-sections page writes the shelf label and
/// the name of each document on the shelf, a shelf index writes the label
/// alone, and a probe result writes the headings its own report shape names.
/// Nothing on any of those paths reads `sections.require`.
///
/// So the two refusals have two repairs. A facet outside every role is a
/// taxonomy that asks for what nothing can write. A section is one an emitter
/// could in principle write and this engine never does, and the repair is the
/// kind: a kind whose population a projection writes states the section
/// contract that projection keeps, or states none.
///
/// # Why it reads the composed body rather than the contract alone
///
/// Refusing every non-empty `sections.require` would be the cheaper rule and it
/// would report a file that is correct. A shelf whose label is the heading a
/// contract names satisfies that contract, and this function says so. What it
/// does not do is call such a file safe: the heading is the shelf's name or a
/// document's, so it moves when either is renamed, and the run after the rename
/// is the one that reports it. That is the same posture `generate --check`
/// takes over every other byte of a generated file.
///
/// The comparison itself is [`headwater_check::sections::absent_from_source`],
/// which is the one the check layer applies to an authored document: a heading
/// at any level, matched on its text with case and surrounding space removed.
/// A second copy here would let the emitter and the rule disagree about what a
/// heading satisfies.
///
/// # What reaches it
///
/// The three emitters that write a front-matter block, which are the three
/// callers of [`front_matter`]: [`crate::shelf_sections`],
/// [`crate::shelf_index`] and [`crate::probe_result`]. A generated file with no
/// `identity` is no document of the corpus, so it resolves to no kind and no
/// kind requires anything of it.
pub(crate) fn unheld(surface: &Surface<'_>, kind: &str, bytes: &str) -> Result<(), String> {
    let required = surface.shape().required_sections(kind);
    if required.is_empty() {
        return Ok(());
    }
    let missing = headwater_check::sections::absent_from_source(bytes, &required);
    if missing.is_empty() {
        return Ok(());
    }
    let sections = missing
        .iter()
        .map(|section| format!("`{section}`"))
        .collect::<Vec<_>>()
        .join(", ");
    Err(format!(
        "declares the kind `{kind}`, and `{kind}` requires the section {sections}, which the body \
         of this file does not carry. A generated body is composed from the corpus and never from \
         a section contract: no emitter of this engine reads `sections.require`, and the headings \
         it writes are a shelf's name and the names of the documents on it. The repair is the \
         kind rather than the declaration. A generated document is the one document whose only \
         writer is this engine, so a heading it does not write is one no author can add and one \
         `section.required.missing` never reads"
    ))
}

/// The discriminator the shelf that claims this path needs, and the reason no
/// block can be written when the placement and the declared kind disagree.
fn placement(
    surface: &Surface<'_>,
    identity: &DeclaredIdentity,
    output: &str,
) -> Result<Option<(String, String)>, String> {
    let Some(shelf) = crate::shelf_of(output, surface) else {
        return Err(format!(
            "declares the identity `{}`, and no shelf claims `{output}`. A document off every \
             shelf resolves to no kind, so the file would carry an identifier that no index \
             reads",
            identity.id
        ));
    };
    match &shelf.body {
        ShelfBody::Homogeneous { kind } if kind == &identity.kind => Ok(None),
        ShelfBody::Homogeneous { kind } => Err(format!(
            "declares the kind `{}`, and the shelf `{}` holds `{kind}` alone. A homogeneous \
             shelf states the kind, and no facet may restate it",
            identity.kind, shelf.name
        )),
        ShelfBody::Heterogeneous {
            discriminator,
            kinds,
            ..
        } => match kinds.contains(&identity.kind) {
            true => Ok(Some((discriminator.clone(), identity.kind.clone()))),
            false => Err(format!(
                "declares the kind `{}`, and the shelf `{}` admits {}",
                identity.kind,
                shelf.name,
                kinds
                    .iter()
                    .map(|kind| format!("`{kind}`"))
                    .collect::<Vec<_>>()
                    .join(", ")
            )),
        },
    }
}

/// Every reciprocal half this document owes, as `(relation, target)`, sorted so
/// that two runs over one corpus write one file.
///
/// The far end of the half that exists is the document that owes the other half,
/// which is the rule `relation.reciprocity.missing` reports against. This writes
/// the half rather than reporting it.
fn reciprocals(
    surface: &Surface<'_>,
    identity: &DeclaredIdentity,
    output: &str,
) -> Vec<(String, String)> {
    let declarations = surface.relations();
    let mut owed: Vec<(String, String)> = Vec::new();
    for edge in &surface.graph().edges {
        // A document does not owe itself a reciprocal half. The edge would be
        // one this emitter wrote on an earlier run, and reading it back would
        // make the output a function of its own last version.
        if edge.source.path == output || edge.raw_target.trim() != identity.id {
            continue;
        }
        let Some(relation) = declarations
            .relations
            .iter()
            .find(|known| known.name == edge.declared)
        else {
            continue;
        };
        if relation.reciprocal != Reciprocal::Required {
            continue;
        }
        // Whichever name the far end wrote, this end owes the other one.
        let name = match edge.direction {
            Direction::AsDeclared => relation
                .inverse
                .clone()
                .unwrap_or_else(|| relation.name.clone()),
            Direction::Inverse => relation.name.clone(),
        };
        // A source with no identifier is no node, so the edge it declares is
        // one this document cannot answer. The reciprocity rule reports that
        // pair; this emitter writes no half for it.
        if edge.source.id.trim().is_empty() {
            continue;
        }
        owed.push((name, edge.source.id.clone()));
    }
    owed.sort();
    owed.dedup();
    owed
}
