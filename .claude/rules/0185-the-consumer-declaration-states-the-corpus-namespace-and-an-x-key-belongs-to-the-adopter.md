---
paths:
  - 'engine/crates/resolve/src/namespace.rs'
"headwater:generated": "agent_rules. `headwater generate` writes this file, and `headwater generate --check` holds it. Edit the corpus, not this file."
---

[The consumer declaration states the corpus namespace, and an x- key belongs to the adopter](../../docs/decisions/0185-the-consumer-declaration-states-the-corpus-namespace-and-an-x-key-belongs-to-the-adopter.md) (`docs/decisions/0185-the-consumer-declaration-states-the-corpus-namespace-and-an-x-key-belongs-to-the-adopter.md`) governs these files. `corpus.namespace` in `.headwater/taxonomy.yml` states the corpus namespace, so a corpus with no local change needs no overlay. A different value in the overlay is refused. The lock records the declared value outside the digest. A top-level key that starts with `x-` belongs to the adopter, and the engine never reads it. No person has accepted that document.

Read that document before you edit these files.
