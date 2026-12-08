---
id: HW-DR-0095
status: current
status_since: 2026-09-27
summary: "An entry that names another in requires may add into its keys, and the adopter's overlay may override or remove what a bundle adds. Every other pair still commutes only over disjoint leaves."
last_verified: 2026-09-27
title: "95 — One library entry may address the keys of an entry it names in requires, and confluence holds over the dependency order"
provenance:
  warrant: asserted
  agency: agent
  drafted_by: claude-opus-5.5
  activity: draft
  evidence_basis: evidenced
relations:
  governs:
    - engine/crates/resolve/src/order.rs
    - engine/crates/resolve/src/confluence.rs
  traces_to:
    - HW-OBL-0040
    - HW-DR-0040
    - HW-SPEC-taxonomy-model
    - HW-SPEC-distribution-and-federation
---

# 95 — One library entry may address the keys of an entry it names in requires, and confluence holds over the dependency order

## Context

[HW-OBL-0040](../obligations/0040-composition-between-two-library-entries-has-no-add-only-form.md) records that two library entries have no add-only way to share vocabulary. The first entry to claim an address owns it. A second entry cannot append to a list that the first entry declares. It also cannot add a required facet to a kind of the first entry. The `brd-prd` entry met this with the `relations.realizes` endpoint list of `standards-spec`. The `diataxis` entry met it with `kinds.<k>.facets.require` on the kinds of `design-spec`.

[#523](https://github.com/headwater-ai/headwater/issues/523) measured the optional half of the case. One entry lists a facet as `optional` on the abstract kind of the base. That facet reads over the kinds of another entry, and no new operation is necessary. The [fixtures README of the `diataxis` entry](https://github.com/headwater-ai/headwater/blob/main/docs/taxonomies/diataxis/fixtures/README.md#what-the-composition-did-not-need-and-what-it-could-not-do) records the run. The required half is the operation that HW-OBL-0040 holds, and the demonstration found no way around it.

[#524](https://github.com/headwater-ai/headwater/issues/524) put the question to the owner. The owner ruled on 2026-09-22, in [this comment on the issue](https://github.com/headwater-ai/headwater/issues/524#issuecomment-5770898653). The words of the ruling are these:

> **Ruling, owner, 2026-09-22.** Asked what form composition between two library entries takes, the owner chose: "Declared-dependency form". One entry may address keys of an entry it names as a dependency. The #523 measurement showed the optional half already works with no new operation, and no general extend-appends operation is added. This discharges the question HW-OBL-0040 holds open and gives #377 and #349 a form to build against. <!-- headwater allow=language.controlled.not_met scope=block until=2027-12-31 reason=accepted_deviation note=the ruling of the owner quoted verbatim -->

The issue holds the ruling, and this record points to it. This record adds nothing to the form. It states the form in the terms of the specification and derives what the form does to the confluence claim.

## Decision

**One library entry may address keys of an entry that it names as a dependency in `requires`.** That is the whole form. The dependent entry uses the operations that exist. It appends to a list of its dependency with `add_to`, for example an endpoint list of `relations.realizes` or a list at `kinds.<k>.facets.require`. It adds a key under a mapping of its dependency with `add`. An entry that does not name the other entry in `requires` cannot address its keys.

**No general operation that extends or appends is added.** The ruling excludes it by name. The optional-facet case needs nothing new, and #523 measured that.

**For this one purpose, `requires` is read.** [HW-DR-0040](0040-q40-whether-extends-bundle-requires-and-an-overlay-s-taxonomy-key-are-a-mechanism-or-a-label.md) ruled `requires` a label. This record narrows that ruling and does not supersede it. `requires` becomes the permission that lets one entry write into the keys of another, and nothing more. It does not expand a selection, and the other three keys of Q40 stay labels.

**The adopter's overlay applies after every bundle that the adopter selects.** The owner ruled this on 2026-11-22 ([#2022](https://github.com/headwater-ai/headwater/issues/2022)). The ruling reads: "An adopter's overlay is ordered after every bundle it selects, so it may `override` and `remove` what those bundles add." This is a second order, beside the order that `requires` makes, and it grants more. A dependent bundle may only add into its dependency. The adopter's overlay may also override and remove what a bundle adds. The derivation for confluence is the same as for `requires`: the bundle applies first, so the pair has one order. Two `add` operations that set one leaf are the exception, because two values for one leaf have no answer in any order. Two bundles keep the predicate, so the adopter's overlay does not hide a conflict between them. The hub layer of an assembly takes the same order and the same exception against the bundles that its recipe selects ([HW-DR-0145](0145-an-assembly-overlay-is-a-hub-layer-that-may-add-override-and-remove-and-it-applies-after-every-bundle-it-selects.md)).

**Bundles with no dependency between them apply in name order.** The owner ruled this on 2026-09-30 ([#1432](https://github.com/headwater-ai/headwater/issues/1432)): "No, sort them." The order of the `bundles:` list is therefore not part of the identity of a lock. Two orders of one selection write the same lock, byte for byte. This ruling changes only which ready bundle applies next. It does not change the order that `requires` makes or the order that puts the adopter's overlay last.

## Consequences

**Confluence is narrowed, and it is not given up.** The owner did not rule on this point. This paragraph derives it from the form. [The taxonomy model](../spec/taxonomy-model.md#customization-by-composition) claimed that every set of overlays gives one result in any legal order. [Distribution and federation](../spec/distribution-and-federation.md#bundles-are-publisher-overlays-in-the-other-direction) claimed that every subset of add-only bundles commutes. A dependent entry can write into a key of its dependency. That write reaches a node that the dependency wrote, so the two operations do not commute. The declared dependency orders the pair, and the dependency applies first. The declared dependencies make a partial order over the selected entries. Confluence holds over every order that respects it. Two entries with no dependency between them still commute only over disjoint leaves, and the resolver still refuses them where their leaves meet.

**The claim that every subset of bundles resolves is narrowed as well.** This consequence is also derived and not ruled. [HW-DR-0040](0040-q40-whether-extends-bundle-requires-and-an-overlay-s-taxonomy-key-are-a-mechanism-or-a-label.md) rules that `requires` does not add a bundle to a selection, and this record does not change that. So a selection can hold a dependent bundle and lack a bundle that it names in `requires`. The two halves of the form then behave differently in `engine/crates/resolve/src/merge.rs`. An `add_to` finds no list to append to, and the merge fails. An `add` under a missing mapping creates that mapping and succeeds. The merge is then clean, and the resolved taxonomy holds a stub node that no entry declares. The claim holds for every subset that is closed under `requires`. For the other selection, the resolver owes one refusal before the merge, for both halves. That refusal names the dependent bundle, the bundle missing from the selection, and the address of the write. HW-OBL-0040 held this work, and the resolver now does it in `engine/crates/resolve/src/order.rs`.

**The resolver reads the form.** `engine/crates/resolve/src/order.rs` applies each selected bundle after the bundles that it names in `requires`, and `engine/crates/resolve/src/confluence.rs` does not test the pair that this order makes. The engine change discharged HW-OBL-0040.

**This record does not do three things.** It does not change the resolver, and the engine change that HW-OBL-0040 held did that later. It does not fold the `brd-prd` finding that cites HW-OBL-0040 into that entry. It does not decide the kind set of the Diátaxis site entry ([#349](https://github.com/headwater-ai/headwater/issues/349)).
