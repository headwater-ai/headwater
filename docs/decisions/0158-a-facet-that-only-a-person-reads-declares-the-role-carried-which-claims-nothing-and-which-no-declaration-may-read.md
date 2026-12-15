---
id: HW-DR-0158
status: current
status_since: 2026-12-15
summary: "A facet that only a person reads, such as a reviewer, declares `role: carried`. The engine types and exports it and no rule reads it. Any number of facets may hold the role, which is outside the registry of seven engine roles. A declaration that reads a carried facet is refused."
last_verified: 2026-12-15
title: "A facet that only a person reads declares the role carried, which claims nothing and which no declaration may read"
provenance:
  warrant: asserted
  agency: agent
  drafted_by: claude-opus-5-5
  activity: measure+draft
  evidence_basis: evidenced
relations:
  traces_to:
    - HW-SPEC-taxonomy-model
---

# A facet that only a person reads declares the role carried, which claims nothing and which no declaration may read

## Context

An adopter's decision records hold the options, the recommendation and the reviewer of each decision, in 294 records ([#2108](https://github.com/headwater-ai/headwater/issues/2108)). A person reads each one, and no rule acts on any of them. The relevance canon of the [taxonomy model](../spec/taxonomy-model.md#facet-acceptance-tests) refused such a facet with `relevance: nothing reads it`. The one way past the refusal was to list the facet under `facets.optional` on a kind. No check, generator or scaffolder reads `optional`, so that entry stated something that nothing acted on.

The owner ruled on 2026-12-14, in session, "all as recommended" ([the ruling on the issue](https://github.com/headwater-ai/headwater/issues/2108#issuecomment-7696118549)). The recommendation was the facet role `carried`: the facet is declared, typed and exported, and no rule reads it. A facet that nothing reads and that does not declare the role is still refused.

A role meant two things before this record. It was engine-significant, so a lookup found the facet by it. And at most one facet held it, because `role uniqueness` refused a second holder. The adopter needs three carried facets, so the role cannot follow the second rule.

## Decision

**`carried` is a value of `facet.role`, and it is not in the registry of engine roles.** The registry stays closed at seven: `state`, `state_entered`, `created`, `freshness`, `scent`, `name` and `former_identifier`. `carried` claims nothing, so no lookup resolves it and any number of facets may hold it. A core may not require it, so `core_requirement.facet_role` does not list it. A boolean `carried: true` was rejected. It departs from the word that the owner ruled, and it lets one facet be carried and hold an engine role together.

**A carried facet passes relevance.** The meta-schema version is 0.20.0, a minor, because a source that wrote no role declares none.

**A declaration that reads a carried facet is refused under the facet canons.** The refusal names the address that reads the facet, and the remedy: remove the role, or remove the read. The role is then false, and the resolver can decide that from the schema. These are reads: a kind's `require`, `require_when` (the facet it owes and its condition), `forbid` and `values`. A shelf's `discriminator` and a `{name}` in its `path` or `layout` are reads. So are a relation's `inherits` and `invalid_when`, an expectation's `when`, a projection's `filter` and `output`, and a `{name}` in an identifier pattern. The last one is not in the relevance count, and this record does not add it there.

**`optional` on a kind is not a read.** It states which kind expects the facet and enforces nothing.

**"Typed" means that three value rules still read a carried facet**: `facet.value.blank`, `facet.value.not_of_type` and `facet.value.not_permitted`. Each reads every declared facet against its own declaration. So "read by no rule" means no rule other than those three.

## Consequences

The refusal of a read goes one step past the Done-when of #2108, and it rests on the words of the ruling. It keeps two paths of the engine unreachable. If a kind could require a carried facet, `headwater new --facet` would answer that the role decides the value, which is false. And `headwater sweep` would drop the facet from the choices it offers, because it skips a facet that holds any role. A refusal can be relaxed later without breaking an adopter, and a refusal added later breaks one. An adopter whose package marks a facet carried, and who wants a kind to require it, removes `facets.<name>.role` in the overlay.

No rule set bump. `RULE_SET` stays at 7, though structural conformance now accepts a value that it refused. A bump guards a lock whose stored verdict would now differ. No lock written before this change can hold `carried`, and the new refusal fires only on a facet that holds it. A bump would make every adopter re-resolve for nothing. Earlier widenings of the meta-schema, such as `former_identifier`, took no bump for the same reason.

An older engine never skips the role in silence. With an honest engine floor, it refuses the package before any source loads. With a floor that is too low, it refuses the source at structural conformance, as a value outside the value set. So a package that declares `role: carried` raises `requires_engine` to the first release that accepts the role. Nothing checks that at publish today, and [#2081](https://github.com/headwater-ai/headwater/issues/2081) owns that check. `headwater/standard` does not declare the role, so its floor does not move.

The meta-schema has no list type. A carried facet whose value is a list declares no `type`, because a list under `type: string` is `facet.value.blank`. `headwater new --facet` sets only a facet that the kind requires, so an author types a carried value by hand.
