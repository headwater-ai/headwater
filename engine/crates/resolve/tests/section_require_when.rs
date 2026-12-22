// SPDX-License-Identifier: Apache-2.0
//! What `taxonomy validate` refuses about `kinds.<name>.sections.require_when`.
//!
//! [HW-DR-0182](../../../../docs/decisions/0182-a-kind-requires-a-section-while-a-facet-holds-a-named-value.md)
//! adds a member that names a section a kind owes only while a facet holds a
//! named value (#2374). Each refusal below is a declaration that says
//! something the rest of the chain contradicts, and `referential integrity` or
//! `kind inheritance` refuses each one. Every case asserts the text of the
//! refusal, because the text is what an adopter reads to learn what to write.

use headwater_resolve::{resolve, Role, Source};

/// The taxonomy every case conditions, with `{kinds}` replaced per case.
const BASE: &str = "\
taxonomy: acme/section-require-when
version: 1.0.0

facets:
  status:
    values: [proposed, accepted]
    volatility: mutable
    guidance:
      proposed: the motion is open
      accepted: the motion is decided
  summary:
    role: scent
    required: true
    volatility: mutable

purposes:
  decide: {intent: record a choice and what it rests on}

identifier_schemes:
  note_id: {pattern: \"NOTE-{namespace}-{slug}\", namespace: FIX, allocation: minted-once}

kinds:
{kinds}
shelves:
  proposals:
    path: proposals/**
    homogeneous: true
    kind: proposal
";

fn source(kinds: &str) -> Source {
    let text = BASE.replace("{kinds}\n", kinds);
    Source::from_text("section-require-when.yml", Role::Taxonomy, &text)
        .expect("the source loads and the meta-schema accepts it")
}

fn messages(sources: &[Source]) -> Vec<String> {
    let resolution = resolve(sources).expect("the sources resolve");
    resolution
        .validate()
        .iter()
        .map(|error| headwater_resolve::render_errors(std::slice::from_ref(error)))
        .collect()
}

/// The messages the source is refused with, in the order the rules ran.
fn refusals(kinds: &str) -> Vec<String> {
    messages(&[source(kinds)])
}

fn only(kinds: &str) -> String {
    let refusals = refusals(kinds);
    assert_eq!(refusals.len(), 1, "{refusals:#?}");
    refusals.into_iter().next().expect("the one refusal")
}

/// An abstract parent that conditions `Review` and the two-word
/// `Release criteria`, and a concrete child.
const BASELINE: &str = "  motion:
    abstract: true
    purpose: decide
    identifier: {scheme: note_id}
    facets:
      require: [status]
    sections:
      require: [Context]
      optional: [Notes]
      require_when:
        Review: {status: accepted}
        Release criteria: {status: accepted}
  proposal:
    is_a: motion
    identifier: {scheme: note_id}
";

/// The member as an adopter writes it is accepted, a two-word key and
/// `sections.optional` beside it included, and this case is the denominator
/// for every refusal below.
#[test]
fn a_condition_on_a_declared_facet_and_value_is_accepted() {
    assert!(refusals(BASELINE).is_empty(), "{:#?}", refusals(BASELINE));
}

/// A child may require outright what its parent requires under a condition,
/// because that strengthens the contract.
#[test]
fn a_child_that_requires_the_section_outright_is_accepted() {
    let kinds = BASELINE.replace(
        "    is_a: motion\n",
        "    is_a: motion\n    sections:\n      require: [review]\n",
    );
    assert!(refusals(&kinds).is_empty(), "{:#?}", refusals(&kinds));
}

#[test]
fn an_undeclared_condition_facet_is_refused() {
    let message =
        only(&BASELINE.replace("Review: {status: accepted}", "Review: {phase: accepted}"));
    assert!(
        message.contains("kinds.motion.sections.require_when.Review"),
        "{message}"
    );
    assert!(message.contains("phase"), "{message}");
}

#[test]
fn a_condition_value_outside_the_value_set_is_refused() {
    let message = only(&BASELINE.replace("Review: {status: accepted}", "Review: {status: open}"));
    assert!(
        message.contains("kinds.motion.sections.require_when.Review"),
        "{message}"
    );
    assert!(
        message.contains("is owed while `status` is `open`, which is not one of its values"),
        "{message}"
    );
}

#[test]
fn an_empty_condition_is_refused() {
    let message = only(&BASELINE.replace("Review: {status: accepted}", "Review: {}"));
    assert!(
        message.contains("kinds.motion.sections.require_when.Review"),
        "{message}"
    );
    assert!(
        message.contains("requires `Review` under no condition at all. `sections.require`"),
        "{message}"
    );
}

/// A condition on a section the chain requires outright is an un-require on
/// every document the condition misses, and the names compare as headings.
#[test]
fn a_condition_on_a_section_the_kind_requires_outright_is_refused() {
    let message = only(&BASELINE.replace("require: [Context]", "require: [Context, review ]"));
    assert!(
        message.contains("kinds.motion.sections.require_when.Review"),
        "{message}"
    );
    assert!(
        message.contains(
            "requires `Review` under a condition, and this kind or a kind above it already \
             requires it on every document"
        ),
        "{message}"
    );
}

#[test]
fn a_child_that_conditions_a_section_its_parent_requires_is_refused() {
    let kinds = BASELINE.replace(
        "    is_a: motion\n",
        "    is_a: motion\n    sections:\n      require_when:\n        Context: {status: accepted}\n",
    );
    let message = only(&kinds);
    assert!(
        message.contains("kinds.proposal.sections.require_when.Context"),
        "{message}"
    );
    assert!(
        message.contains("already requires it on every document"),
        "{message}"
    );
}

#[test]
fn two_kinds_in_one_chain_that_condition_one_section_are_refused() {
    let kinds = BASELINE.replace(
        "    is_a: motion\n",
        "    is_a: motion\n    sections:\n      require_when:\n        REVIEW: {status: proposed}\n",
    );
    let message = only(&kinds);
    assert!(
        message.contains("kinds.proposal.sections.require_when.REVIEW"),
        "{message}"
    );
    assert!(
        message.contains(
            "requires `REVIEW` under a condition, and `motion` above it names the same section \
             under one"
        ),
        "{message}"
    );
}

#[test]
fn two_keys_that_name_one_heading_are_refused() {
    let kinds = BASELINE.replace(
        "        Review: {status: accepted}\n",
        "        Review: {status: accepted}\n        review: {status: accepted}\n",
    );
    let message = only(&kinds);
    assert!(
        message.contains("kinds.motion.sections.require_when.review"),
        "{message}"
    );
    assert!(
        message.contains("names `review`, and `Review` in the same map names the same heading"),
        "{message}"
    );
}

/// A facet named only under a section condition is read by the kind, so
/// `facet canons` does not refuse it as a facet no kind reads.
#[test]
fn a_facet_named_only_under_a_section_condition_is_read() {
    let kinds = BASELINE.replace("      require: [status]\n", "      optional: [summary]\n");
    let all = refusals(&kinds);
    assert!(
        !all.iter()
            .any(|message| message.contains("status") && message.contains("facet canons")),
        "{all:#?}"
    );
}

/// The same facet with no read anywhere is refused by relevance, which makes
/// the case above a measurement of the section condition and not of a rule
/// that never fires.
#[test]
fn the_same_facet_read_by_nothing_is_refused_by_relevance() {
    let kinds = BASELINE
        .replace("      require: [status]\n", "      optional: [summary]\n")
        .replace(
            "        Review: {status: accepted}\n",
            "        Review: {summary: x}\n",
        )
        .replace(
            "        Release criteria: {status: accepted}\n",
            "        Release criteria: {summary: x}\n",
        );
    let all = refusals(&kinds);
    assert!(
        all.iter()
            .any(|message| message.contains("`facets.status`") && message.contains("facet canons")),
        "{all:#?}"
    );
}

/// A facet whose role is `carried` may not be read by a declaration, and a
/// section condition is a read.
#[test]
fn a_carried_facet_named_under_a_section_condition_is_refused() {
    let text = BASE.replace("{kinds}\n", BASELINE).replace(
        "  status:\n    values: [proposed, accepted]\n",
        "  status:\n    role: carried\n    values: [proposed, accepted]\n",
    );
    let source = Source::from_text("section-require-when.yml", Role::Taxonomy, &text)
        .expect("the source loads");
    let all = messages(&[source]);
    assert!(
        all.iter()
            .any(|message| message.contains("kinds.motion.sections.require_when.Review")),
        "{all:#?}"
    );
}

/// The keys are not addresses, so an overlay changes the clause by `override`
/// of the whole map, and a two-word key is accepted there.
#[test]
fn an_overlay_overrides_the_whole_map() {
    let overlay = Source::from_text(
        "overlay.yml",
        Role::Overlay,
        "extends: acme/section-require-when@1.0.0\n\noverride:\n  kinds.motion.sections.require_when:\n    Release criteria: {status: proposed}\n",
    )
    .expect("the overlay loads");
    let resolution = resolve(&[source(BASELINE), overlay]).expect("the sources resolve");
    assert!(resolution.validate().is_empty());
    let rendered = resolution.render();
    assert!(rendered.contains("Release criteria"), "{rendered}");
    assert!(!rendered.contains("Review:"), "{rendered}");
}

/// An overlay that adds the member to a kind that declares a section
/// contract without one merges with what is there.
#[test]
fn an_overlay_adds_the_member_beside_an_inherited_contract() {
    let kinds = BASELINE.replace(
        "      require_when:\n        Review: {status: accepted}\n        Release criteria: {status: accepted}\n",
        "",
    );
    let overlay = Source::from_text(
        "overlay.yml",
        Role::Overlay,
        "extends: acme/section-require-when@1.0.0\n\nadd:\n  kinds.motion.sections.require_when:\n    Release criteria: {status: accepted}\n",
    )
    .expect("the overlay loads");
    let resolution = resolve(&[source(&kinds), overlay]).expect("the sources resolve");
    assert!(
        resolution.validate().is_empty(),
        "{:#?}",
        resolution.validate()
    );
    let rendered = resolution.render();
    assert!(rendered.contains("Release criteria"), "{rendered}");
    assert!(rendered.contains("Context"), "{rendered}");
}
