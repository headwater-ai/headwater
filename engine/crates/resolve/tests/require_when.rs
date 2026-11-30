// SPDX-License-Identifier: Apache-2.0
//! What `taxonomy validate` refuses about `kinds.<name>.facets.require_when`.
//!
//! [HW-DR-0119](../../../../docs/decisions/0119-a-kind-requires-a-facet-while-another-facet-holds-a-named-value.md)
//! adds a member that names a facet a kind owes only while another facet holds
//! a named value (#2161). Each refusal below is a declaration that says
//! something the rest of the chain contradicts, and `referential integrity` or
//! `kind inheritance` refuses each one. Every case asserts the text of the
//! refusal, because the text is what an adopter reads to learn what to write.

use headwater_resolve::{resolve, Role, Source};

/// The taxonomy every case conditions, with `{kinds}` replaced per case.
const BASE: &str = "\
taxonomy: acme/require-when
version: 1.0.0

facets:
  status:
    values: [current, discharged]
    volatility: mutable
    guidance:
      current: the debt is still owed
      discharged: the debt is paid
  waiting_on:
    values: [build, ruling]
    volatility: mutable
    guidance:
      build: a change to the tree pays it
      ruling: a person's decision pays it
  summary:
    role: scent
    required: true
    volatility: mutable

purposes:
  hold_debt: {intent: state what the corpus still owes}

identifier_schemes:
  note_id: {pattern: \"NOTE-{namespace}-{slug}\", namespace: FIX, allocation: minted-once}

kinds:
{kinds}
shelves:
  debts:
    path: debts/**
    homogeneous: true
    kind: debt
";

/// The messages the source is refused with, in the order the rules ran. A
/// source that does not load fails here rather than returning an empty list.
fn refusals(kinds: &str) -> Vec<String> {
    let text = BASE.replace("{kinds}\n", kinds);
    let source = Source::from_text("require-when.yml", Role::Taxonomy, &text)
        .expect("the source loads and the meta-schema accepts it");
    let resolution = resolve(&[source]).expect("the source resolves");
    resolution
        .validate()
        .iter()
        .map(|error| headwater_resolve::render_errors(std::slice::from_ref(error)))
        .collect()
}

fn only(kinds: &str) -> String {
    let refusals = refusals(kinds);
    assert_eq!(refusals.len(), 1, "{refusals:#?}");
    refusals.into_iter().next().expect("the one refusal")
}

/// The one message of a case that renames the owed facet away from
/// `waiting_on`, which leaves `waiting_on` read by no kind. `facet canons`
/// then refuses it as well, and that second refusal is the relevance rule
/// working, not the case under test.
fn only_besides_relevance(kinds: &str) -> String {
    let all = refusals(kinds);
    let (unread, rest): (Vec<String>, Vec<String>) = all
        .into_iter()
        .partition(|message| message.contains("`facets.waiting_on`: facet canons: relevance"));
    assert_eq!(unread.len(), 1, "{unread:#?}");
    assert_eq!(rest.len(), 1, "{rest:#?}");
    rest.into_iter().next().expect("the one refusal")
}

/// An abstract parent that conditions `waiting_on`, and a concrete child.
const BASELINE: &str = "  record:
    abstract: true
    purpose: hold_debt
    identifier: {scheme: note_id}
    facets:
      require: [status]
      require_when:
        waiting_on: {status: current}
  debt:
    is_a: record
    identifier: {scheme: note_id}
";

/// The member as the decision-record bundle writes it is accepted, and this
/// case is the denominator for every refusal below.
#[test]
fn a_condition_on_a_declared_facet_and_value_is_accepted() {
    assert!(refusals(BASELINE).is_empty(), "{:#?}", refusals(BASELINE));
}

/// A child may require outright what its parent requires under a condition,
/// because that strengthens the contract.
#[test]
fn a_child_that_requires_the_facet_outright_is_accepted() {
    let kinds = BASELINE.replace(
        "    is_a: record\n",
        "    is_a: record\n    facets:\n      require: [waiting_on]\n",
    );
    assert!(refusals(&kinds).is_empty(), "{:#?}", refusals(&kinds));
}

#[test]
fn an_undeclared_owed_facet_is_refused() {
    let message =
        only_besides_relevance(&BASELINE.replace("        waiting_on: {", "        blocked_on: {"));
    assert!(
        message.contains("kinds.record.facets.require_when"),
        "{message}"
    );
    assert!(message.contains("blocked_on"), "{message}");
}

#[test]
fn an_undeclared_condition_facet_is_refused() {
    let message = only(&BASELINE.replace("{status: current}", "{phase: current}"));
    assert!(
        message.contains("kinds.record.facets.require_when.waiting_on"),
        "{message}"
    );
    assert!(message.contains("phase"), "{message}");
}

#[test]
fn a_condition_value_outside_the_value_set_is_refused() {
    let message = only(&BASELINE.replace("{status: current}", "{status: open}"));
    assert!(
        message.contains("kinds.record.facets.require_when.waiting_on"),
        "{message}"
    );
    assert!(
        message.contains("is owed while `status` is `open`, which is not one of its values"),
        "{message}"
    );
}

/// A condition on a facet the chain requires outright is an un-require on
/// every document the condition misses.
#[test]
fn a_condition_on_a_facet_a_parent_requires_outright_is_refused() {
    let kinds = BASELINE.replace(
        "      require: [status]\n",
        "      require: [status, waiting_on]\n",
    );
    let message = only(&kinds);
    assert!(
        message.contains("kinds.record.facets.require_when.waiting_on"),
        "{message}"
    );
    assert!(
        message.contains("already requires it on every document"),
        "{message}"
    );

    let child = "  record:
    abstract: true
    purpose: hold_debt
    identifier: {scheme: note_id}
    facets:
      require: [status, waiting_on]
  debt:
    is_a: record
    identifier: {scheme: note_id}
    facets:
      require_when:
        waiting_on: {status: current}
";
    let message = only(child);
    assert!(
        message.contains("kinds.debt.facets.require_when.waiting_on"),
        "{message}"
    );
    assert!(
        message.contains("already requires it on every document"),
        "{message}"
    );
}

/// A facet that declares `required: true` is owed on every document already.
#[test]
fn a_condition_on_a_facet_that_is_required_everywhere_is_refused() {
    let message =
        only_besides_relevance(&BASELINE.replace("        waiting_on: {", "        summary: {"));
    assert!(
        message.contains("kinds.record.facets.require_when.summary"),
        "{message}"
    );
    assert!(
        message.contains("the facet itself already requires it on every document"),
        "{message}"
    );
}

#[test]
fn a_condition_on_a_forbidden_facet_is_refused() {
    let kinds = BASELINE.replace(
        "      require: [status]\n",
        "      require: [status]\n      forbid: [waiting_on]\n",
    );
    let message = only(&kinds);
    assert!(
        message.contains("this kind or one above it forbids the same facet"),
        "{message}"
    );
}

/// A child that forbids a facet its parent requires under a condition voids
/// the parent's contract wherever the condition holds.
#[test]
fn a_child_that_forbids_a_conditional_requirement_is_refused() {
    let kinds = BASELINE.replace(
        "    is_a: record\n",
        "    is_a: record\n    facets:\n      forbid: [waiting_on]\n",
    );
    let message = only(&kinds);
    assert!(message.contains("kinds.debt.facets.forbid"), "{message}");
    assert!(
        message.contains("forbids `waiting_on`, and a kind above it requires the same facet"),
        "{message}"
    );
}

#[test]
fn two_kinds_in_one_chain_that_condition_one_facet_are_refused() {
    let kinds = BASELINE.replace(
        "    is_a: record\n",
        "    is_a: record\n    facets:\n      require_when:\n        waiting_on: {status: discharged}\n",
    );
    let message = only(&kinds);
    assert!(
        message.contains("kinds.debt.facets.require_when.waiting_on"),
        "{message}"
    );
    assert!(
        message.contains("and `record` above it names the same facet under one"),
        "{message}"
    );
}

#[test]
fn an_empty_condition_is_refused() {
    let message = only(&BASELINE.replace("{status: current}", "{}"));
    assert!(
        message.contains("requires `waiting_on` under no condition at all"),
        "{message}"
    );
}

#[test]
fn a_condition_on_the_owed_facet_itself_is_refused() {
    let message = only(&BASELINE.replace("{status: current}", "{waiting_on: build}"));
    assert!(
        message.contains("requires `waiting_on` while `waiting_on` itself is `build`"),
        "{message}"
    );
}

/// A facet named only under `require_when` is read by the kind, so `facet
/// canons` does not refuse it as a facet no kind reads.
#[test]
fn a_facet_named_only_under_the_condition_is_read() {
    let kinds = BASELINE;
    let all = refusals(kinds);
    assert!(
        !all.iter()
            .any(|message| message.contains("waiting_on") && message.contains("facet canons")),
        "{all:#?}"
    );
}
