---
id: HW-OBL-0030
title: "The provenance block belongs to the engine, and nothing states its shape"
status: discharged
status_since: 2026-11-28
last_verified: 2026-11-28
waiting_on: build
summary: "Authoring and lifecycle gives the provenance block to the engine and states no shape for it, so a read depends on a key that nothing validates."
provenance:
  warrant: accepted
  agency: mixed
  drafted_by: claude-opus-5
  activity: draft+revise
  accepted_by: j.baxter
  evidence_basis: evidenced
relations:
  traces_to:
    - HW-SPEC-authoring-and-lifecycle
    - HW-SPEC-ai-integration
---

# The provenance block belongs to the engine, and nothing states its shape

## Context

[Authoring and lifecycle](../spec/authoring-and-lifecycle.md#provenance-is-recorded-not-assumed) puts the shape of the provenance block with the engine rather than with a taxonomy. It also says that four engine rules turn on the warrant. The [meta-schema](https://github.com/headwater-ai/headwater/blob/main/engine/crates/meta/meta-schema.yml) declares no provenance block. Since [#1438](https://github.com/headwater-ai/headwater/issues/1438), `warrant.value.not_permitted` and `warrant.acceptance.unpaired` read the warrant and the acceptor in it. No check reads the shape of the block as a whole.

## Obligation

The query surface is the first code to read `provenance.warrant`, because [AI integration](../spec/ai-integration.md#intent-time-routing) makes a pointer state the `asserted` warrant beside the summary. So a read depends on a key that nothing validates. A document that misspells the key gets a pointer with no warning on it, and every rule that [authoring and lifecycle](../spec/authoring-and-lifecycle.md) promises is still absent.

## Discharge

**Onboarding was the obvious place to settle this and it settled the other half instead.** `headwater init` and `headwater infer` write no provenance block into any document, and the reason is not the missing shape. `accepted_by` records a human act, so a verb that wrote one across a corpus would assert an acceptance that nobody performed. The [first typing of this corpus](../spec/open-obligations.md#what-the-first-typing-of-this-corpus-found) already did that once by hand, and [the retrofit record](0057-a-retrofit-cannot-recover-the-two-dates-or-the-acceptance.md) states the result. A scaffolder that mints one document is where a warrant can be true.

**The scaffolder mints one document, and it writes the one member that checks read.** `headwater new` writes the facets that a kind requires. Since [#1409](https://github.com/headwater-ai/headwater/issues/1409), it also writes `warrant: asserted`, because nobody has accepted the new document yet. Two checks read that member on the document, and `warrant.evidence.unsupported` reads it on each evidence edge onto the document. The scaffolder writes no other member of the block. No taxonomy declares the rest of the block. A member that the scaffolder writes and no check reads is the drift that this record is about. So each document that `headwater new` writes carries `warrant: asserted` alone, and each hand-typed document carries a full block. The documents that the scaffolder wrote before #1409 carry no block, and nothing adds one to them.

**The acceptance half stays where it was, and the drafting half is now answerable.** `accepted_by` records a human act, and a run of a verb is not one. `warrant`, `agency`, `drafted_by` and `activity` describe who produced the text. A scaffolder does not know all four about the document it just wrote. It knows the warrant. It knows `activity: scaffold` only until an author writes the body. The engine does not know who ran the verb, so it cannot write `drafted_by`. The same verb runs for a person and for an agent, so it cannot write `agency`. What closes this record is a shape that a check reads.


**[#1492](https://github.com/headwater-ai/headwater/issues/1492) states the shape and puts one rule on it, and this record is discharged.** [Authoring and lifecycle](../spec/authoring-and-lifecycle.md#provenance-is-recorded-not-assumed) now lists the seven members of the block in a table. The table gives the kind of value each member takes and the rule that reads it, and the set is closed. `provenance.shape.invalid` reads that shape on every typed document. It reports three defects, and each finding is an error that names the member. They are a block that is not a mapping, a member outside the seven, and a member of another kind. So `warant: accepted` now stops a strict run. [The contract of the verb](../interfaces/headwater-check.md#description) states the rule, and `headwater/standard` 5.1.0 binds it to `OB-WARRANT-6`. The engine spells the set once, as `PROVENANCE_MEMBERS` in `headwater-doc`.

**The drafting half is not paid.** The warrant table says that an `asserted` document requires `drafted_by` and `activity`, and no rule reads that row. The scaffolder writes every new `asserted` document and knows neither member, so a rule that read the row would report every document that `headwater new` writes. [HW-OBL-0274](0274-the-asserted-row-requires-drafted-by-and-activity-and-the-scaffolder-knows-neither.md) holds that question for the owner.

## The recorder contract is the instance with no other field

**A transcript is the artifact of this corpus whose whole value turns on the warrant.** [The recorder contract](../spec/the-recorder-contract.md) states what a recorder writes, and every value in that list is a value a person can type. The lock digest and the selection digest are both printed by `headwater probe plan`. So a recorded transcript and a typed one are one file to every check here. `provenance.warrant` is the only field that separates them, and it is the field this record says has no shape. A shelf index prints it and `docs/probe-runs/` has no index, so the one reader it has does not reach the artifact that needs it.

That does not raise the priority of a shape. It names the reader a shape would serve. A rate is derived from the events rather than typed, so a forged rate needs a forged event log. The warrant is what a reader consults to decide whether to count the events at all.
