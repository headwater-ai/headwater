---
id: HW-DR-0147
status: current
status_since: 2026-12-07
summary: "An add in the adopter's overlay and an add in a selected bundle that state one leaf are the add collision of the taxonomy model. So taxonomy diff counts a bundle release that adds the leaf as an addressability break. Two lists also get the add_to repair. An overlay add into a list never merges"
last_verified: 2026-12-07
title: "147 — An overlay add that writes a leaf a bundle adds is a collision, and taxonomy diff reports it under addressability"
provenance:
  warrant: asserted
  agency: agent
  drafted_by: claude-opus-5-5
  activity: draft
  evidence_basis: evidenced
relations:
  traces_to:
    - HW-SPEC-taxonomy-model
    - HW-DR-0095
    - HW-DR-0121
---

# 147 — An overlay add that writes a leaf a bundle adds is a collision, and taxonomy diff reports it under addressability

## Context

The package `headwater/standard` 5.9.0 is a minor release. Its `decision-record` bundle added `kinds.obligation_record.facets.optional: [owner]`. Under 5.8.1, an adopter had written the same line in the `add` block of their overlay. Under 5.9.0 that overlay stops resolving. [#2345](https://github.com/headwater-ai/headwater/issues/2345) reports the break, and it asks for one of two outcomes: the overlay resolves, or `taxonomy diff` reports the release as a break.

The adjudication of #2345 measured four cells, one for each release and each form of the overlay line:

| Package | `add` | `add_to` |
|---|---|---|
| 5.8.1 | resolves | refused: the list is not declared, and lists never silently merge |
| 5.9.0 | refused: the two `add` operations do not commute | resolves |

So 0 of the 2 forms resolve under both releases. The adopter must move the line to `add_to` in the same commit that vendors 5.9.0 or a later release.

`taxonomy diff` from the 5.8.1 consumer against the 5.9.0 artifact exited 1, and all six dimensions read `not measured`. The verdict said that the run decides nothing about the version. The cause is the layer that carries the new key. [The taxonomy model](../spec/taxonomy-model.md#customization-by-composition) names a base release that adds a key that the overlay already added a collision. The resolver raises that case as `AddCollides`, and `taxonomy diff` counts it under `addressability`. 5.9.0 added the key in a bundle. The resolver then raised the pair earlier, in the confluence check, as two operations that do not commute. No dimension reads that refusal.

## Decision

An `add` in the adopter's overlay and an `add` in a selected bundle that state one leaf are the `add` collision of the taxonomy model. The adopter's overlay applies after every bundle that it selects ([HW-DR-0095](0095-q67-one-library-entry-may-address-the-keys-of-an-entry-it-names-in-requires-and-confluence-holds-over-the-dependency-order.md) and #2022), so the bundle's value is the declaration that is already there. The resolver raises the pair as `AddCollides` against the adopter's operation, in every input order, and it names the bundle as the declaring file. Every other pair that does not commute keeps its confluence refusal, and that includes two bundles beside an adopter's overlay. The hub layer of an assembly applies after the bundles that its recipe selects in the same way ([HW-DR-0145](0145-an-assembly-overlay-is-a-hub-layer-that-may-add-override-and-remove-and-it-applies-after-every-bundle-it-selects.md)), so an `add` of the hub layer over a leaf that a bundle adds is the same collision.

This one change reaches three readers:

- `taxonomy resolve` names the collision and its remedy.
- `taxonomy diff` counts it under `addressability` as broken, so the release requires a major version.
- `taxonomy diff` prints the judgment task with both declarations.

When both declarations are lists, the task names a third repair. The overlay states only its own items under `add_to`, which appends them to the list that the package declares. `add_to` needs the package to declare the list, so the repair is refused against a release that does not declare it. A collision of two values that are not both lists keeps the two repairs that it had before, in the same words.

**The scope is a measured collision, not a possible one.** The break counts only where an overlay in front of the diff collides. Any overlay may add any key. A rule that counted every new leaf that some overlay may add would make every addition a major release. That contradicts versioning by measured compatibility, and [HW-DR-0121](0121-the-compatibility-measurement-keeps-six-dimensions-and-a-path-an-adopter-s-tree-carries-is-the-engine-s-to-state.md) keeps the six dimensions. A consumer runs the diff over their own overlay. A publisher runs it over the reference overlays that the taxonomy model asks for.

**Rejected: an overlay `add` into a list merges with the list of the bundle.** There are four reasons:

1. The taxonomy model says that lists never silently merge, and that a collision is never an automatic promotion. A merging `add` is an automatic promotion to `add_to`.
2. An overlay that wrote `add` to state the whole list would silently inherit the items of the package. Those items are upstream decisions that nobody read.
3. `add` would get two meanings that depend on the base. The symmetric preconditions of the operations exist to prevent that.
4. Two bundles that both `add` one list would need a third rule.

**Named and not chosen: an `add_to` that creates an absent list.** With it, one overlay line resolves under both 5.8.1 and 5.9.0. It relaxes a precondition that is symmetric with the precondition of `remove_from`, and it is next to the open [HW-OBL-0031](../obligations/0031-list-extension-in-an-add-only-overlay.md). A reopen of this record considers it first.

**The 5.9.0 shape does not resolve.** The original `add` line still fails under 5.9.0 and every later release. The refusal now says why and what to do. The changelog of the engine release that ships this record names the break of 5.9.0 and the `add_to` repair.

**Reopen this record** if an adopter reports a second break of this shape. The condition is that the adopter read the collision task and found no repair that resolves under both releases. Reopen it also if the owner rules that a minor release must never stop an overlay from resolving.

## Consequences

- `headwater/standard` does not change. 5.9.0 stays a published minor release, and the changelog names the break.
- The confluence check reads which source is the adopter's overlay, and it reports the collision with the values of both sides. The diff verb needs no change, because it already classifies and prints `AddCollides`.
- The case table of the resolver holds the collision and its `add_to` repair. A test of `taxonomy diff` holds the 5.8.1 to 5.9.0 shape as an `addressability` break.
- The `headwater/standard` release measured `diff` only over the overlay of this repository, and no overlay there adds a leaf that a bundle adds. That is why 5.9.0 shipped as a minor release. Reference overlays that a publisher keeps beside its reference corpora would have found the break.
