---
id: HW-DR-0182
status: current
status_since: 2026-12-22
summary: "A kind names a section it owes only while a facet holds one value, under `sections.require_when`. An accepted proposal owes `## Review`, a proposed one does not, and `new` writes no heading that the opening state does not owe."
last_verified: 2026-12-22
title: "182 — A kind requires a section while a facet holds a named value"
provenance:
  warrant: asserted
  drafted_by: claude-opus-5-5
relations:
  traces_to:
    - HW-DR-0119
    - HW-DR-0139
    - HW-OBL-0123
  governs:
    - engine/crates/check/src/sections.rs
    - engine/crates/check/src/placeholder.rs
---

# 182 — A kind requires a section while a facet holds a named value

## Context

An adopter writes proposals that open at `proposed` and later reach `accepted`. An accepted proposal records its review under `## Review`, and a proposed one has no review yet. The adopter recorded this as R14, and [#2374](https://github.com/headwater-ai/headwater/issues/2374) carries it.

A section contract had two members, `require` and `optional`. `sections.require` held every document of the kind to the heading in every state. `sections.optional` held no document to it. So an accepted proposal with no `## Review` passed with no finding. On 2026-12-22 the clause `sections: {require_when: {Review: {status: accepted}}}` was refused at resolve, because the meta-schema did not declare it.

[HW-DR-0119](0119-a-kind-requires-a-facet-while-another-facet-holds-a-named-value.md) gave facets the same clause, `facets.require_when`. The rule that it extends in the [taxonomy model](../spec/taxonomy-model.md) groups facet and section requirements together, but the record does not cover a section. A section has a heading where a facet has a key, and the scaffolder writes a prompt under a section heading. So the section clause needs answers that HW-DR-0119 does not give.

## Decision

**A kind names a section it owes only under a condition, under `kinds.<name>.sections.require_when`.** Each key is a section heading. Each value is a condition: a map from a facet to the one value that facet must carry. The meta-schema moves from 0.26.0 to 0.27.0, and the member is optional.

    kinds.proposal:
      sections:
        require: [Context]
        require_when:
          Review: {status: accepted}

**The condition reads as `facets.require_when` reads.** Every pair must hold on the document's resolved front matter, so a value that a bound folder supplies counts ([HW-DR-0139](0139-a-bound-facet-takes-its-value-from-its-folder.md)). An absent condition facet does not hold. One function, `condition_holds` in `engine/crates/check/src/shape.rs`, is the test for both clauses. `section.required.missing` reads the condition at edition 3. Its message and its severity do not change.

**The contract still lists the section.** `Shape::required_sections` names a conditionally owed section, as `Shape::required_facets` names a conditionally owed facet. So `explain`, `taxonomy kinds` and MCP still name it. `Shape::section_condition` says when it is owed, and `Shape::sections_owed` is the list at the values of one document.

**`taxonomy validate` refuses five declarations under `kind inheritance`, and `referential integrity` refuses an undeclared condition facet.** It refuses an empty condition, and a condition value outside the facet's value set. It refuses a condition on a section that the chain already requires outright. It refuses a second kind in one chain that conditions the same section. It refuses two keys of one map that name one heading. Section names compare as a heading compares them: trimmed and in lower case. A child may require outright what a parent requires under a condition, because that makes the contract stronger.

**`headwater new` and `headwater split` write only the sections owed at the values they write.** The values are the fields of the run and the folders that the path binds. A new proposal opens at `proposed`, so it gets no `## Review`, and the report names the section and its condition. `split` writes a section that the entry supplies whatever the condition says, because the text is the author's. This differs from facets, where `new` asks for a conditional facet anyway. A heading written early would carry the section prompt, and `scaffold.placeholder.unwritten` would warn about a section that nothing owes yet.

**`scaffold.placeholder.unwritten` reads only the sections the document owes at its own values, at edition 3.** An empty `## Review` on a proposed proposal gives no finding. On an accepted proposal it gives the warning that edition 2 added.

**The keys of `sections.require_when` are not overlay addresses.** A heading can hold a space, as `Release criteria` does, and no address can name it. The meta-schema declares the member `addressable: false`, as it declares `facet_values`. An overlay changes the clause by `override` of the whole map, or by `add` of a map where the kind declares none.

**`RULE_SET` stays at 7.** `provenance.require` and `carried` added accepted members without a raise. No lock written before this change can hold the member. An older engine refuses the member at resolve, so it cannot pass a document that the new clause refuses.

## Consequences

**A generated document is held to the whole list.** `identity::unheld` in `engine/crates/generate/src/identity.rs` reads `Shape::required_sections` and no condition. That is stricter than `check`, and it is safe. A generated document that omits a conditional section is refused, even where its state does not owe the section. No shipped package generates a document of a kind that declares the clause.

**A package that uses the member raises its `requires_engine` to the release that ships it.** An engine before that release refuses the member at resolve. `headwater/standard` 5.12.0 declares no section condition and does not change.

**What reopens each choice.** Write the heading with the prompt from the start, as for facets, if an adopter asks for it. An adopter can ask for it in a template that they fill in later. The placeholder rule can also gain a posture per state. Change the map to a sequence of `{section, when}` blocks if an overlay needs to change one clause of a multi-word section without the whole map. Raise `RULE_SET` to 8 if a reader of a lock is found that an older engine accepts while it ignores an unknown member.

**[HW-OBL-0123](../obligations/0123-a-facet-that-applies-to-one-value-of-another-facet-has-nowhere-to-say-so.md) stays open.** It is about facets, and this record does not change a sentence of it.
