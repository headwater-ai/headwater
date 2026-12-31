---
paths:
  - 'engine/crates/check/src/identity.rs'
  - 'engine/crates/cli/src/schemeless.rs'
"headwater:generated": "agent_rules. `headwater generate` writes this file, and `headwater generate --check` holds it. Edit the corpus, not this file."
---

[183 — A kind with no identifier scheme is reported once, at the taxonomy](../../docs/decisions/0183-a-kind-with-no-identifier-scheme-is-reported-once-at-the-taxonomy.md) (`docs/decisions/0183-a-kind-with-no-identifier-scheme-is-reported-once-at-the-taxonomy.md`) governs these files. A kind that a relation admits and that names no identifier scheme gets one `identifier.unusable` error on the lock. It counts the documents that write no `id` or a blank one. `taxonomy validate` and `taxonomy resolve` name each such kind and refuse none. A lost `relations:` block and an `id` that is not a scalar stay on their document. No person has accepted that document.

Read that document before you edit these files.
