---
paths:
  - 'engine/crates/resolve/src/namespace.rs'
"headwater:generated": "agent_rules. `headwater generate` writes this file, and `headwater generate --check` holds it. Edit the corpus, not this file."
---

[The consumer declaration states the corpus namespace, and an x- key belongs to the adopter](../../docs/decisions/0185-the-consumer-declaration-states-the-corpus-namespace-and-an-x-key-belongs-to-the-adopter.md) (`docs/decisions/0185-the-consumer-declaration-states-the-corpus-namespace-and-an-x-key-belongs-to-the-adopter.md`) governs these files. `corpus.namespace` in `.headwater/taxonomy.yml` states the corpus namespace, with no overlay. A different value in the overlay is refused. The lock records the declared value. The engine never reads a top-level `x-` key. No person has accepted that document.

Read that document before you edit these files.
