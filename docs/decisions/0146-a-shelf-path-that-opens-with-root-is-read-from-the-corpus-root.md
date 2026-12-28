---
id: HW-DR-0146
status: current
status_since: 2026-12-08
summary: "A shelf path whose first segment is `{root}` is read from the corpus root. `taxonomy resolve` writes the filled path and the roots into the lock. A publisher keeps `{root}`. Under several roots it stands for each of them (HW-DR-0207). `root` is reserved and never binds a facet."
last_verified: 2026-12-08
title: "146 — A shelf path that opens with `{root}` is read from the corpus root"
provenance:
  warrant: asserted
  agency: agent
  drafted_by: claude-opus-5-5
  activity: draft
  evidence_basis: evidenced
relations:
  governs:
    - engine/crates/resolve/src/shelf_path.rs
  traces_to:
    - HW-DR-0125
    - HW-DR-0139
    - HW-DR-0025
    - HW-DR-0131
    - HW-DR-0141
---

# 146 — A shelf path that opens with `{root}` is read from the corpus root

## Context

The engine matches a shelf path against the path of a file from the repository root. The corpus root has no effect on that match. An organization that shares one taxonomy across several repositories cannot know where each repository keeps its corpus. One repository uses `docs`, one uses `docs/planner` and one uses `doc/engineering`. So one shared shelf types the documents of one repository at most. An adopter measured this on engine 0.8.9: 2 of 3 documents were untyped, with 0 findings and exit 0 ([#2340](https://github.com/headwater-ai/headwater/issues/2340), epic [#2337](https://github.com/headwater-ai/headwater/issues/2337)). The owner ruled on 2026-12-08 that the adopter must be able to delete their custom overlay composer. This change is one part of that goal.

## Decision

**A shelf path whose first segment is exactly `{root}` is read from the corpus root.** `taxonomy resolve` replaces that segment with the declared root and writes the result into the lock. So `{root}/proposals/**` is `docs/proposals/**` under `corpus.root: docs` and `proposals/**` under `corpus.root: .`. The root is read in its normal form, so `./docs/` and `docs` give one path. A path that does not open with `{root}` keeps its meaning byte for byte. So the form is off by default, and the lock of a taxonomy that writes no `{root}` does not change. `engine/crates/resolve/src/shelf_path.rs` is the one place that fills a shelf path.

**The form is a segment and not a flag.** Three reasons decided it:

1. A flag on the overlay does not survive the hub layer of [#2338](https://github.com/headwater-ai/headwater/issues/2338). `publish --assembly` flattens the hub overlay into a package, and after that nothing records which shelf came from which overlay. So the flag must become a flag on each shelf, and that is a longer way to write `{root}`.
2. A flag in the consumer declaration moves every shelf, the shelves of the base package too. A hub would then have to override each base shelf. `{root}` is per shelf, so a shelf written from the repository root and a shelf written from the corpus root live in one taxonomy.
3. The path states its own base. A reader of a package sees `{root}/proposals/**` and knows the base without a second key.

**The fill runs inside the resolution.** It runs after the merge and the corpus namespace fill, and before the references resolve and the rules run. So the determinism rule, the census tie and every reader of a shelf path read the filled path and never see `{root}`.

**The placement is strict.** `{root}` must be the whole first segment, with at least one segment after it. A `{root}` in another segment or inside a segment, such as `docs/{root}/x/**` or `x{root}/y/**`, is refused at `shelves.<name>.path`. The refusal names the source that wrote the path.

**`root` is a reserved placeholder name.** A whole `{name}` segment binds the facet `name` ([HW-DR-0139](0139-a-bound-facet-takes-its-value-from-its-folder.md)), except where `name` is reserved. Referential integrity and determinism skip the reserved names when they read the bindings of a shelf path. A `{root}` that reaches the rules unfilled is refused, because no consumer declaration was read to fill it. Determinism refuses a facet named `root` in a package or an overlay, because a shelf path could never bind that facet. It refuses the namespace names of #2339 as a facet for the same reason. On 2026-12-08 no package or overlay on `main` declared a facet named `root`, and none wrote `{root}`, so the reservation changes no shipped taxonomy. Because the reservation changes what the rules accept, `RULE_SET` goes from 5 to 6. #2339 took 5 for the namespace names, and it landed first.

**Several roots are refused.** A lock records one shelf path as one string. One declared shelf under several roots needs several paths. That needs a shelf path that is a list in the lock, which changes every reader of a shelf path. Or it needs one shelf for each root, which breaks every reference to a shelf by name. So a `{root}` shelf under `corpus.roots` with more than one root is refused. The refusal names the remedy: override the `path` of that shelf in the consumer's overlay with one path from the repository root. A shelf written from the repository root under `corpus.roots` does not change. **Reopen condition:** a consumer with several roots needs one declared shelf under each root. The remedy then is a list-valued shelf path in the lock, and that is a change to the readers and a decision of its own.

**Amendment, 2026-12-28.** The reopen condition above is met ([#2842](https://github.com/headwater-ai/headwater/issues/2842)), and [HW-DR-0207](0207-a-root-shelf-path-stands-for-each-corpus-root.md) replaces the paragraph before this one. A `{root}` shelf under several roots stands for each root, and its path in the lock is a list. The override stays available, and it is no longer necessary.

**A publisher keeps `{root}`.** `taxonomy publish` and `publish --assembly` read no consumer declaration, so the published package carries `{root}` and each consumer fills its own root. The publisher validates a copy that is filled under one deferred root, the literal segment `ROOT`. That follows the deferred namespace of [HW-DR-0025](0025-q25-where-the-namespace-goes-in-an-identifier-and-who-declares-it.md). So a tie between two `{root}` shelves is found at publish. A tie between a `{root}` shelf and a shelf from the repository root depends on the root of the consumer. So the resolve of the consumer finds it.

**The lock records the roots it filled.** A lock that filled `{root}` into at least one shelf path writes a top-level `corpus_roots:` block with those roots. A lock that filled none writes no block. Since HW-DR-0207 an output that took a root also writes the block, and the block is a mapping where the roots have identifiers. The block is outside the digest, for the reasons the `founded:` block is, so the lock `format` stays 3. `taxonomy.lock.stale` reads the block. Where the roots in the consumer declaration are not the recorded roots, the lock is stale, as an error on `.headwater/taxonomy.yml`. Without this clause, a change of `corpus.root` with no resolve leaves every `{root}` shelf on the old root. Then `check --strict` exits 0 with the documents untyped. That is the defect of #2340 again. The rule version of `taxonomy.lock.stale` goes from 3 to 4.

**`taxonomy migrate` and `taxonomy diff` resolve their candidate under the consumer's roots.** Otherwise `diff` compares an unfilled candidate with a filled lock and reports every `{root}` corpus as a moved base.

## Consequences

**Out of scope.** These stay as they are:

- `{namespace}` and `{namespace_lower}` in a shelf path or a layout belong to [#2339](https://github.com/headwater-ai/headwater/issues/2339). That change adds its names to `shelf_path.rs`: a constant in `RESERVED`, a member of `Placeholders` and of `Filled`, and the `layout` member in `MEMBERS`.
- The `outside_root` list of a language regime and `corpus.exclude` are still read from the repository root. A projection output was on this list until 2026-12-28, when an adopter reported a hub that declares one under the corpus root. [HW-DR-0207](0207-a-root-shelf-path-stands-for-each-corpus-root.md) rules how an output reads `{root}`, and the engine fills it.
- The meta-schema does not change: `path` stays a string. No package changes, so the lock of this repository and the package versions do not move.

**[HW-DR-0125](0125-a-monorepo-is-one-corpus-whose-declaration-lists-several-roots-under-one-lock.md) holds.** One corpus with several roots keeps one lock. A `{root}` shelf under several roots has one path for each of them in that lock.

**HW-DR-0139 holds.** A `{domain}` binding after `{root}` keeps its segment at its place in the filled path. `{root}/design/{domain}/**` under `docs/planner` binds `domain` at segment 3. The census reads the lock, and the lock holds no `{root}`, so the census never sees one. `overridable: [root]` is refused as it is today, because the filled path binds no `root`.

**HW-DR-0141 holds.** The containment tests read the filled path, and the literal prefix of that path is a root that the same tests already hold.

**HW-DR-0131 holds.** It decides which kind a document takes on a shelf that it matched. This record changes only which path the shelf matches.
