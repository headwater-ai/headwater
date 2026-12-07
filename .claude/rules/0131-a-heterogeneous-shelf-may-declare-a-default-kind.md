---
paths:
  - 'engine/crates/census/src/shelves.rs'
  - 'engine/crates/census/src/resolve.rs'
  - 'engine/crates/meta/meta-schema.yml'
"headwater:generated": "agent_rules. `headwater generate` writes this file, and `headwater generate --check` holds it. Edit the corpus, not this file."
---

[131 — A heterogeneous shelf may declare a default kind](../../docs/decisions/0131-a-heterogeneous-shelf-may-declare-a-default-kind.md) (`docs/decisions/0131-a-heterogeneous-shelf-may-declare-a-default-kind.md`) governs these files. A heterogeneous shelf may name a `default_kind`, the kind of a document that states no discriminator. So only the exception pages state a kind, and a stated value still chooses among the shelf's `kinds`. No person has accepted that document.

Read that document before you edit these files.
