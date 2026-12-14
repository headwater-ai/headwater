---
id: HW-OBL-0060
title: "\"The most specific shelf wins\" names no order"
status: discharged
status_since: 2026-12-07
waiting_on: build
last_verified: 2026-12-07
summary: "The taxonomy model rules that the most specific shelf pattern wins, and it never states what makes one pattern more specific."
provenance:
  warrant: accepted
  agency: mixed
  drafted_by: claude-opus-5
  activity: draft+revise
  accepted_by: j.baxter
  evidence_basis: evidenced
relations:
  traces_to:
    - HW-SPEC-taxonomy-model
    - HW-DR-0150
---

# "The most specific shelf wins" names no order

## Context

[The taxonomy model](../spec/taxonomy-model.md#kind-resolution) rules that the most specific shelf pattern wins, and that a tie is a schema-validation error rather than a runtime coin-flip. It never states what makes one pattern more specific than another. It never states which glob constructs a shelf path may hold either.

## Obligation

The engine decided both, and a decision of that class belongs to the meta-schema.

## Discharge

Until the meta-schema takes it, `engine/crates/meta/src/pattern.rs` states the order: first the count of leading segments that hold no wildcard, then the count of literal characters.

On 2026-11-26, #2101 put the rank of one construct into [the taxonomy model](../spec/taxonomy-model.md). A bound `{name}` segment of a shelf path ranks as a wildcard segment with no literal character. [The taxonomy model](../spec/taxonomy-model.md) still does not state how a wildcard segment ranks against a literal one, so this obligation stays open.

On 2026-12-07, #2343 discharged this obligation. Step 1 of [kind resolution](../spec/taxonomy-model.md#kind-resolution) now names the five forms of a shelf path segment and states the order of specificity. A literal segment beats a wildcard segment at the same position before the first `**`, and the count of literal characters decides after that. [HW-DR-0150](../decisions/0150-a-literal-segment-beats-a-wildcard-at-one-position-before-the-first-any-depth-segment.md) records the order and the alternative it rejects.
