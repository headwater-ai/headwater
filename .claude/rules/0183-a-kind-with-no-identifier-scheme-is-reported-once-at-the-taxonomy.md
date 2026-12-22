---
paths:
  - 'engine/crates/check/src/identity.rs'
"headwater:generated": "agent_rules. `headwater generate` writes this file, and `headwater generate --check` holds it. Edit the corpus, not this file."
---

[183 — A kind with no identifier scheme is reported once, at the taxonomy](../../docs/decisions/0183-a-kind-with-no-identifier-scheme-is-reported-once-at-the-taxonomy.md) (`docs/decisions/0183-a-kind-with-no-identifier-scheme-is-reported-once-at-the-taxonomy.md`) governs these files. `identifier.unusable` gives one error on the lock for a kind that a relation admits, that names no identifier scheme, and that has documents with no `id`. `taxonomy validate` and `taxonomy resolve` name each such kind and refuse none. A lost `relations:` block and an `id` that is not a scalar stay on their document. No person has accepted that document.

Read that document before you edit these files.
