---
paths:
  - '.github/workflows/release.yml'
  - '.github/workflows/release-taxonomy.yml'
  - '.github/workflows/publish-crates.yml'
"headwater:generated": "agent_rules. `headwater generate` writes this file, and `headwater generate --check` holds it. Edit the corpus, not this file."
---

[88 — An engine release and a taxonomy release have disjoint tag namespaces and are cut independently](../../docs/decisions/0088-an-engine-release-and-a-taxonomy-release-have-disjoint-tag-namespaces-and-are-cut-independently.md) (`docs/decisions/0088-an-engine-release-and-a-taxonomy-release-have-disjoint-tag-namespaces-and-are-cut-independently.md`) governs these files. An engine tag matches v* and a taxonomy tag matches taxonomy/headwater-standard/v*, so neither release waits on the other and requires_engine is the only link. No person has accepted that document.

Read that document before you edit these files.
