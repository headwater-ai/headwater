---
paths:
  - 'engine/crates/yaml/src/**'
  - 'engine/crates/ref/src/**'
  - 'engine/crates/meta/src/**'
  - 'engine/crates/resolve/src/**'
  - 'engine/crates/lock/src/**'
  - 'engine/crates/hash/src/**'
"headwater:generated": "agent_rules. `headwater generate` writes this file, and `headwater generate --check` holds it. Edit the corpus, not this file."
---

[Taxonomy resolution](../../docs/subsystems/taxonomy-resolution.md) (`docs/subsystems/taxonomy-resolution.md`) governs these files. How six crates load taxonomy sources, prove that overlays commute, merge them, resolve references last, and write the content-hashed lock. No person has accepted that document.

Read that document before you edit these files.
