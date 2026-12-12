---
id: HW-DR-0150
status: current
status_since: 2026-12-07
summary: "Shelf specificity compares the literal positions before the first `**` from the left, then the count of literal characters. So a shelf pair behind a leading `*` resolves as the same pair at the root does. A pairwise comparison is rejected because it is not transitive, and a leading `**` stays a tie."
last_verified: 2026-12-07
title: "150 — A literal segment beats a wildcard at one position before the first any-depth segment"
provenance:
  warrant: asserted
  agency: agent
  drafted_by: claude-opus-5-5
  activity: draft
  evidence_basis: evidenced
relations:
  governs:
    - engine/crates/meta/src/pattern.rs
  traces_to:
    - HW-SPEC-taxonomy-model
    - HW-OBL-0060
    - HW-DR-0139
---

# 150 — A literal segment beats a wildcard at one position before the first any-depth segment

## Context

[The taxonomy model](../spec/taxonomy-model.md#kind-resolution) rules that the most specific shelf wins and that a tie is a validation error. It did not state the order. [HW-OBL-0060](../obligations/0060-the-most-specific-shelf-wins-names-no-order.md) recorded that gap. The engine compared two values: the count of leading literal segments, and then the count of literal characters in the whole pattern. [HW-DR-0139](0139-a-bound-facet-takes-its-value-from-its-folder.md) ranks a bound segment `{name}` as a wildcard with no literal character.

That order fails behind a leading wildcard. An adopter declares `docs/specifications/architecture/**` and `docs/specifications/*/technical.md`, and the first wins on the leading count. The same pair behind `docs/*/` has a leading count of 1 on each side. Both patterns hold 30 literal characters, because `architecture` and `technical.md` each have 12, so validation refused the pair as a coin flip. With `arch` in place of `architecture`, the old order gave the win to the other shelf. A count of characters decided the order, and that count tells nothing about which pattern fixes more of the path. [#2343](https://github.com/headwater-ai/headwater/issues/2343) asked for an order that a literal segment wins at the same position.

## Decision

`Pattern::specificity` returns one value for each pattern, and the values have a total order. Two values compare in two steps:

1. **The literal positions before the first `**`.** Take the segments before the first `**`, or all of them in a pattern with no `**`. Write 1 for a literal segment and 0 for a wildcard segment or a bound segment. Compare the two vectors from the left, and read a missing position as 0. The engine removes the trailing zeros before it compares, so `[1, 0]` and `[1]` are equal.
2. **The count of literal characters in the whole pattern.** A `*`, a `?`, a bound segment and `**` add no character.

The positions stop at the first `**`. After a `**`, one index can point to different path segments in the two patterns, so "the same position" has no meaning there. Thus `docs/**/a/**` and `docs/**/b/**` still tie. So do `docs/*/**` and `docs/**/*`, which match the same set of paths.

**A pairwise comparison is rejected.** The alternative compares two patterns position by position and stops where either pattern has a `**`. That comparison is not transitive. Take P = `d/**/*aaaaaaaaaaaaa*`, Q = `d/*/x/*` and R = `d/*/*/*bbbbbbbbbbbbbbbbbbbbbbb*`. All three match `d/z/x/aaaaaaaaaaaaabbbbbbbbbbbbbbbbbbbbbbb`, and the pairwise comparison gives P over Q, R over P and Q over R. A sort in `shelf_for` would then pick the winner by the order of declaration, which is the coin flip again. The determinism rule reads pairs only, so it would not see the cycle. A value for each pattern cannot make a cycle. The test `specificity_is_transitive_on_the_triple_a_pairwise_comparator_cycles_on` holds this triple.

**This order refuses no pair that the old order resolved.** Two equal values have equal vectors, so they have equal leading counts and equal character counts. The leading count is the run of leading 1s in the vector, so the old leading count keeps each winner it decided.

## Consequences

- `docs/*/specifications/architecture/**` beats `docs/*/specifications/*/technical.md`, so `docs/team/specifications/architecture/technical.md` resolves to the `architecture` shelf. The validation case `a-literal-beats-a-wildcard-at-one-position` in `engine/crates/resolve/fixtures/validate/` holds this, and it holds the `docs/**/a/**` tie as the one finding.
- A winner changes only where the leading counts are equal. The old character count must also choose the pattern that has the wildcard at the first different position. An example is `x/*/a/**` against `x/*/*/longliteral.md`, where the first now wins. On 2026-12-08, this repository held 753 pairs of shelf paths that one file declares together, in 73 files. The order of 0 of them changed, apart from the new validation case. An adopter corpus can hold such a pair.
- `RULE_SET` in `engine/crates/resolve/src/rules.rs` goes up by one, because the determinism rule accepts a taxonomy that it refused before. A lock at the earlier rule set needs one `headwater taxonomy resolve`.
- [HW-OBL-0060](../obligations/0060-the-most-specific-shelf-wins-names-no-order.md) is discharged.
- **The condition that reopens this decision.** The order ranks no segment after a leading `**`, so `**/specifications/architecture/**` and `**/specifications/*/technical.md` still tie. This decision opens again when an adopter needs such a pair to resolve. The probable remedy is a rank that reads the segments after the last `**` from the end, and that is a separate decision.
