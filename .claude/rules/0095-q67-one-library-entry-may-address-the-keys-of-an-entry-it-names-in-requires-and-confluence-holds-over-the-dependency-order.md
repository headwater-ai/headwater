---
paths:
  - 'engine/crates/resolve/src/order.rs'
  - 'engine/crates/resolve/src/confluence.rs'
"headwater:generated": "agent_rules. `headwater generate` writes this file, and `headwater generate --check` holds it. Edit the corpus, not this file."
---

[95 — One library entry may address the keys of an entry it names in requires, and confluence holds over the dependency order](../../docs/decisions/0095-q67-one-library-entry-may-address-the-keys-of-an-entry-it-names-in-requires-and-confluence-holds-over-the-dependency-order.md) (`docs/decisions/0095-q67-one-library-entry-may-address-the-keys-of-an-entry-it-names-in-requires-and-confluence-holds-over-the-dependency-order.md`) governs these files. An entry that names another in requires may add into its keys, and the adopter's overlay may override or remove what a bundle adds. Every other pair still commutes only over disjoint leaves. No person has accepted that document.

Read that document before you edit these files.
