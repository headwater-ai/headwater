---
paths:
  - '.headwater/packages/headwater-standard/taxonomy.yml'
  - 'docs/taxonomies/decision-record/bundle.yml'
  - 'engine/crates/meta/meta-schema.yml'
  - 'engine/crates/resolve/src/rules.rs'
  - 'engine/crates/meta/src/identifier.rs'
"headwater:generated": "agent_rules. `headwater generate` writes this file, and `headwater generate --check` holds it. Edit the corpus, not this file."
---

[25 — Where the namespace goes in an identifier, and who declares it](../../docs/decisions/0025-q25-where-the-namespace-goes-in-an-identifier-and-who-declares-it.md) (`docs/decisions/0025-q25-where-the-namespace-goes-in-an-identifier-and-who-declares-it.md`) governs these files. The namespace opens every identifier, and a published source declares no namespace at all, because any constant it wrote would be minted by every adopter of it at once.

Read that document before you edit these files.
