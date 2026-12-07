---
paths:
  - 'engine/crates/check/src/bound_facet.rs'
  - 'engine/crates/check/src/placement.rs'
  - 'engine/crates/census/src/census.rs'
  - 'engine/crates/census/src/resolve.rs'
  - 'engine/crates/census/src/shelves.rs'
  - 'engine/crates/generate/src/identity.rs'
"headwater:generated": "agent_rules. `headwater generate` writes this file, and `headwater generate --check` holds it. Edit the corpus, not this file."
---

[139 — A bound facet takes its value from its folder](../../docs/decisions/0139-a-bound-facet-takes-its-value-from-its-folder.md) (`docs/decisions/0139-a-bound-facet-takes-its-value-from-its-folder.md`) governs these files. A bound facet takes its value from its folder, and every reader reads that value. A stated value that differs is an error unless the shelf names the facet `overridable`. A stated value that equals the folder is a warning. No person has accepted that document.

Read that document before you edit these files.
