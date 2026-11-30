---
id: HW-DR-0119
status: current
status_since: 2026-11-30
summary: "A kind names a facet it owes only while another facet holds one value, under `facets.require_when`. An obligation record owes `waiting_on` while it is `current` and not after it is `discharged`."
last_verified: 2026-11-30
title: "119 — A kind requires a facet while another facet holds a named value"
provenance:
  warrant: asserted
  drafted_by: claude-opus-5-5
relations:
  constrains:
    - HW-DR-0030
  traces_to:
    - HW-OBL-0123
    - HW-DR-0088
  governs:
    - docs/taxonomies/decision-record/bundle.yml
    - .headwater/overlay.yml
    - engine/crates/check/src/facet_required.rs
---

# 119 — A kind requires a facet while another facet holds a named value

## Context

[HW-DR-0030](0030-q30-whether-what-an-obligation-waits-on-is-a-state-or-a-property-and-how-many-values-it-takes.md) made `waiting_on` a required facet of `obligation_record`, with four values and no residual. It reads the facet as a present-tense state: what the record waits on now. A discharged record waits on nothing. HW-DR-0030 still required a value on it, and said that the value "reads as what discharged it". It named that reading as an instance of [HW-OBL-0123](../obligations/0123-a-facet-that-applies-to-one-value-of-another-facet-has-nowhere-to-say-so.md), and the bundle comment said the same.

[#2161](https://github.com/headwater-ai/headwater/issues/2161) measured the cost at 90d037ca0. 86 of 273 obligation records stood at `status: discharged`, and each one carried a value. No reader of the facet saw the second meaning, because only a YAML comment stated it. `process_obligation` in the overlay copies the same requirement.

The language could not say "owed while open". A kind's facet contract had four members: `require`, `optional`, `forbid` and `values`. `facet.required.missing` read the kind alone and no document value. HW-OBL-0123 names a conditional requirement read by that rule as its first candidate.

The owner ruled on #2161 on 2026-11-30, option A: a record at `status: discharged` needs no `waiting_on`, and a record at `status: current` still fails without one.

## Decision

**A kind names a facet it owes only under a condition, under `kinds.<name>.facets.require_when`.** Each key is a facet. Each value is a condition: a map from a facet to the one value that facet must carry. The meta-schema moves from 0.13.0 to 0.14.0, and the member is optional.

    kinds.obligation_record:
      facets:
        require: [title]
        require_when:
          waiting_on: {status: current}

**The condition reads as an expectation's `when` reads.** Every pair must hold on the document's own front matter. An absent condition facet does not hold, so a record with no `status` owes `status` and not `waiting_on` as well. `facet.required.missing` is the one rule that reads the condition, at edition 2.

**The contract still lists the facet.** `Shape::required_facets` names a conditionally owed facet, so `headwater new`, `explain` and every other reader of the contract still name it. `headwater new` opens a record at `draft` and still asks for `--facet waiting_on=`. `Shape::requirement_condition` is the one answer that says when the facet is owed.

**`taxonomy validate` refuses six declarations under `kind inheritance`, and `referential integrity` refuses an undeclared facet.** It refuses an empty condition, and a condition on a facet the chain or the facet itself already requires outright. It refuses a condition on a forbidden facet, and a condition on the owed facet itself. It refuses a second kind in one chain that conditions the same facet. It also refuses a condition value outside the condition facet's value set. A child that forbids what a parent requires under a condition is refused, as for an outright requirement. A child may require outright what a parent requires under a condition, because that makes the contract stronger.

**The JSON Schema export owes the facet under `if` and `then`.** The facet leaves the kind's unconditional `required` array. An `allOf` branch requires it where every condition facet is present at its value. `engine/crates/generate/tests/differential.rs` holds the engine and the schema to one finding set over a document of each side, and the stock validator agrees.

**`obligation_record` and `process_obligation` owe `waiting_on` while `status` is `current`.** The ruling names `current` and `discharged`. `draft`, `superseded` and `deprecated` also pass without the facet. No obligation record of either shelf stands at any of the three today, and a terminal record has no present wait under HW-DR-0030. The parent session that dispatched #2161 accepted this scalar form on 2026-11-30. Holding `draft` too would need a list of values in the condition, which costs a second shape in the meta-schema and a second reader.

## Consequences

**HW-DR-0030 stands, narrowed at one point.** A discharged record may omit `waiting_on`. A value that a discharged record keeps reads as the wait it closed on. The 86 discharged records keep their values, because the ruling permits the omission and does not require it.

**`headwater/standard` moves to 5.3.0, and its engine floor rises to 0.8.5.** An engine at 0.8.4 refuses the closed member `require_when`. So the package says so in `requires_engine`, and the engine release that reads the member is cut before the package release ([HW-DR-0088](0088-an-engine-release-and-a-taxonomy-release-have-disjoint-tag-namespaces-and-are-cut-independently.md)). `headwater taxonomy diff` from 5.2.0 reports no broken dimension, so the version is a minor.

**HW-OBL-0123 stays open.** This is the first instance that the language now carries. The `oracle` and `round` sentinels of the probe harness could use the same member, and moving them is separate work.
