---
id: HW-DR-0145
status: current
status_since: 2026-12-07
summary: "An assembly overlay is the hub layer. It may add, override and remove at any address. It applies after the base and every selected bundle, in the order of the adopter's overlay. Each repository pins the flattened package that publish --assembly writes, and it writes one overlay for its local values. The owner ruled it on 2026-12-08."
last_verified: 2026-12-22
title: "145 — An assembly overlay is a hub layer that may add, override and remove, and it applies after every bundle it selects"
provenance:
  warrant: asserted
  agency: agent
  drafted_by: claude-opus-5-5
  activity: measure+draft
  evidence_basis: evidenced
relations:
  constrains:
    - HW-DR-0053
    - HW-DR-0095
  traces_to:
    - HW-DR-0025
    - HW-DR-0044
    - HW-SPEC-distribution-and-federation
---

# 145 — An assembly overlay is a hub layer that may add, override and remove, and it applies after every bundle it selects

## Context

[HW-DR-0053](0053-a-package-manifest-declares-no-selection-a-recipe-declares-one-and-a-flattened-manifest-records-provenance.md) rules that a recipe "may name one overlay that holds the connections which span two or more of those bundles". The engine held that clause in `validate_glue` in `engine/crates/resolve/src/assembly.rs`. It refused each operation that restated a leaf of the base or of a selected bundle. It also refused each operation that was not an `add` of a relation between kinds of two selected bundles.

An adopter runs one organization taxonomy over six repositories, and the adopter's requirement R1 asks for one place to state it. The organization adds kinds, changes a lifecycle and removes declarations that it does not use. The narrow overlay could do none of these. So the adopter used two workarounds:

- A composer script writes the overlay of each repository from a shared file. No tool of Headwater reads the shared file, so the engine finds a clash in each repository and not once.
- A hub package puts 8 `override` leaves in a bundle. [Distribution and federation](../spec/distribution-and-federation.md#bundles-are-publisher-overlays-in-the-other-direction) forbids this, and engine 0.8.9 accepts it. The adopter also repeats 2 removals in each of the 6 repositories.

A measurement on 2026-12-08 confirmed the refusal. A hub over `headwater/standard` declared an assembly whose overlay added a kind, overrode `regimes.lifecycle.standard.transitions` and removed `shelves.specifications`. `headwater taxonomy publish --assembly` exited 1 with 3 refusals for 3 operations, and it wrote nothing.

The owner ruled on 2026-12-08, in two parts. The goal: "the adopter must be able to delete their custom overlay composer. Making the composer easier does not count." The form: "widen the assembly overlay into a hub layer. It may add, override and remove. `publish --assembly` flattens it, and each repository pins the flattened package and writes one overlay. This amends HW-DR-0053. An ordered overlay list and override in bundles are rejected." The issue is [#2338](https://github.com/headwater-ai/headwater/issues/2338), in the epic [#2337](https://github.com/headwater-ai/headwater/issues/2337).

## Decision

**An assembly overlay is the hub layer of its assembly.** It may hold `add`, `override`, `remove`, `add_to` and `remove_from` at any address, as the adopter's overlay may. `Source::hub` marks it, and `assembly::resolve` sets the mark.

**The hub layer takes the order of the adopter's overlay.** The owner ruled that order for the adopter's overlay on 2026-11-22 ([#2022](https://github.com/headwater-ai/headwater/issues/2022)), and [HW-DR-0095](0095-q67-one-library-entry-may-address-the-keys-of-an-entry-it-names-in-requires-and-confluence-holds-over-the-dependency-order.md) records it. These are the semantics:

- The hub layer applies after the base and after every selected bundle, whatever its position in the input. The order among the bundles does not change.
- Against a selected bundle, each operation of the hub layer is ordered and not tested. The exception is an `add` against an `add` that sets the same leaf. Two values for one leaf have no answer in any order, so the resolver refuses the pair.
- Against the base, an `add` of a key that the base declares is refused by the precondition of the merge. The remedy is `override`.
- The resolver still refuses two bundles that do not commute, whatever the hub layer writes.
- Inside the hub layer, operations apply in file order, as inside any one source.
- Every order of the inputs of an assembly writes one flattened taxonomy and one digest.

**The hub layer does not get the permission of the adopter's overlay to declare `namespace`.** A published source declares no namespace ([HW-DR-0025](0025-q25-where-the-namespace-goes-in-an-identifier-and-who-declares-it.md)). So `Source::hub` and `Source::adopter` are two marks. `order.rs` reads the two marks together, and `namespace.rs` reads only `adopter`. A consumer's sources hold no hub layer, and the sources of an assembly hold no adopter's overlay. So no rank between the two is necessary.

**Two refusals of the overlay stay.** The meta-schema check names the overlay file of the recipe. An overlay with no operation is refused, and the refusal tells the publisher to declare no `overlay` key.

**The flattened package is the form that a repository consumes.** `publish --assembly` resolves the recipe with its hub layer and writes the result as one flattened package. Every publish rule runs over that result: the resolver, referential integrity, the rules over the resolved taxonomy, and the projection gate. Each repository pins the flattened package by digest and writes one overlay for its own namespace and its local values. That overlay applies over the flattened package as the adopter's overlay applies over a base. The flattened package has no bundles, so the choices of the hub are base declarations to the repository, and the repository may override them.

**A recipe may live in the folder of the hub and pin upstream by digest.** This is the second amendment of the first enforcement point of HW-DR-0053, and [#2355](https://github.com/headwater-ai/headwater/issues/2355) builds it. Today `assembly::read` refuses a recipe whose `from.package` is not the package that carries it. So a hub must copy the package of upstream and add its recipe to the copy. `release::verify` can never hold that copy to the digest of upstream, because the added recipe is a file that the release record does not name. The ruled form is as follows:

- The hub vendors upstream without edits.
- The hub keeps its recipe and its overlay in a folder that it owns.
- The recipe's `from` adds `digest:`, and a recipe outside the package must declare it.
- Before it reads anything, publish verifies the vendored upstream against that digest. It refuses an edited upstream and writes nothing.

The first enforcement point then reads "an assembly reads the package that carries it, or the package that it pins by digest". A digest is a stronger tie than a shared directory. A recipe inside a package keeps its current form and declares no digest. Such a recipe is a file of the release that it would pin. So no digest can name that release, and `required_from` refuses the key there.

## Consequences

**The adopter can delete the composer.** The hub states the organization taxonomy once, as the recipe and the hub layer. Each repository holds one overlay of its own lines. `headwater taxonomy publish --assembly` finds a clash once, at the publish of the hub, and not in each repository. `engine/crates/cli/tests/hub_layer.rs` holds this: a hub layer that adds a kind, overrides a lifecycle and removes a shelf publishes. A consumer with an overlay of only `namespace:` and one facet value passes `check --strict`.

**A removal brings its references with it.** Referential integrity and the rules over the resolved taxonomy run over the hub layer as over any source. A hub that removes a shelf must also change a projection that names the shelf. A hub that adds a facet must give it a reader. The negative cases of `hub_layer.rs` show both refusals.

**Two alternatives were rejected, and the owner ruled both out.**

- An ordered list of overlays in the consumer declaration. It adds machinery to each consumer, and each repository finds a clash in the list on its own. The hub layer finds the clash once, at publish.
- `override` in a bundle. Add-only bundles over disjoint addresses commute, and that proves that every subset of bundles closed under `requires` resolves. One `override` in a bundle breaks that proof for every selection that holds it.

**The composer form still exists.** A composer pins the source package and selects bundles. It may take the overlay of the hub as its own overlay, and then the hub layer is the adopter's overlay of that composer.

**Amended on 2026-12-22 by [#2579](https://github.com/headwater-ai/headwater/issues/2579): a repository with no local values needs no overlay.** The text above says that each repository writes one overlay for its namespace and its local values. The declaration can now state the namespace, as `corpus.namespace` ([HW-DR-0185](0185-the-consumer-declaration-states-the-corpus-namespace-and-an-x-key-belongs-to-the-adopter.md)). So the overlay holds the local values alone, and a repository that has none writes no overlay.

**A bundle still holds no `override` and no `remove`.** [#2342](https://github.com/headwater-ai/headwater/issues/2342) refuses both in a bundle, and its refusal names the hub layer as the remedy.

**The comments of the shipped starter recipe and the admission rule of the bundles README still state the narrow rule.** Both are inside the vendored package, so an edit moves the package digest and the lock. The next change that publishes `headwater/standard` corrects them.
