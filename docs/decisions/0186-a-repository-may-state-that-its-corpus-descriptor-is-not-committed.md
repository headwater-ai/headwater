---
id: HW-DR-0186
status: current
status_since: 2026-12-22
summary: "`descriptor: {committed: false}` in `.headwater/taxonomy.yml` states that a repository does not commit `.headwater/corpus.json`. `generate` still writes the file. `generate --check` passes where the file is absent or not current, and no gate compares the emitter set. The default does not change."
last_verified: 2026-12-22
title: "A repository may state that its corpus descriptor is not committed"
provenance:
  warrant: asserted
  agency: agent
  drafted_by: claude-opus-5-6
  activity: draft
  evidence_basis: evidenced
relations:
  constrains:
    - HW-DR-0014
    - HW-DR-0154
  governs:
    - engine/crates/resolve/src/descriptor.rs
  traces_to:
    - engine/crates/cli/tests/descriptor_committed.rs
---

# A repository may state that its corpus descriptor is not committed

## Context

`headwater generate` writes the corpus descriptor, `.headwater/corpus.json`, in every repository. [HW-DR-0014](0014-discovery-surface.md) fixes its path in the engine and makes it non-optional, so that a machine can find it with no taxonomy. [HW-DR-0154](0154-a-list-with-one-row-for-each-document-is-not-stored-where-documents-take-consecutive-numbers.md) lets three projection kinds state `committed: false` and refuses the member on every other kind.

An adopter that serves its corpus to no such machine must still commit the file. Where git ignores the file, `generate --check` exits 1 in each clean clone, because the file is absent. [#2578](https://github.com/headwater-ai/headwater/issues/2578) reports this, measured with engine 0.16.0. The adopter then runs `generate` in its lint job and asks git for a difference, in place of the gate that Headwater supplies.

## Decision

**1. The consumer declaration states it, in a top-level block.**

```yaml
descriptor:
  committed: false
```

The engine fixes the path of the descriptor, so no `projections` entry can carry the member. Whether a repository commits a file is a fact about that repository and not about its taxonomy, as `corpus.sites` is ([HW-DR-0179](0179-a-team-declares-how-its-site-reads-links-and-anchors-one-directory-at-a-time.md)). So the block is in `.headwater/taxonomy.yml` and not in the overlay, and it is not a source of the lock. It is at the top level because one descriptor names every corpus root of the repository. The engine refuses a block that it cannot read, and the message names the key. `committed: true` is the default, and the default does not change.

**2. `generate` still writes the file.** The other three kinds are not written in the tree. This one is, because an agent and the shipped orientation skill open it there. So the descriptor stays non-optional, and only its commit becomes a choice. Its bytes are the same with and without the statement.

**3. `generate --check` never fails because the file is absent or not current.** It prints a line that says so and that names `headwater generate`. A gate that fails on an ignored file fails on one machine and passes on another for the same commit. A file with no generated-file marker still fails, because a person wrote it. A directory at the path fails too, because `generate` cannot write over it.

**4. Neither `generate --check` nor `export --check` compares the emitter set.** The number in an ignored file does not say which engine wrote the committed projections. Each command prints one line that says that it did not compare the set, and why.

**5. `headwater export --into <dir>` writes the descriptor under `<dir>`.** HW-DR-0154 rules that this option writes each projection that states `committed: false`. So a site build has a copy to serve.

**6. The engine does not ask git about the file.** A repository that makes the statement and still tracks the file keeps a tracked file that can go stale, and no gate fails on it. Run `git rm --cached .headwater/corpus.json` in the same change.

## Consequences

- **A clean clone passes the gate without the file.** Every other projection is still held to regeneration, so a stale shelf index or a stale committed export still fails.
- **Cost: two engines that regenerate one repository in turn are not reported as two engines.** The emitter set in the committed descriptor is the only record of the engine that wrote the projections ([HW-OBL-0074](../obligations/0074-a-check-version-is-raised-by-hand-and-nothing-catches-a-stale.md)). Without it, a difference between two emitters reads as a corpus that moved. Pin one engine version for all writers with the `engine` key.
- **Cost: a machine that reads the repository on its forge finds no descriptor.** The statement is for a repository that no such machine reads, or that serves a copy from its site build.
- **An engine before the release that added this block ignores it.** Its `generate --check` exits 1 for the absent file, so the difference is reported and not silent.
- **This repository keeps its own descriptor committed.** The row of HW-DR-0154 that rules so stands.
- **The condition that reopens this decision** is an adopter that makes the statement, regenerates with two engines in turn, and is not told. The first remedy is a record of the emitter set in a file that the repository does commit.
