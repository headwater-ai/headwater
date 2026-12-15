---
paths:
  - 'engine/crates/graph/src/index.rs'
"headwater:generated": "agent_rules. `headwater generate` writes this file, and `headwater generate --check` holds it. Edit the corpus, not this file."
---

[166 — An id value is a claimed identifier only where a scheme covers it](../../docs/decisions/0166-an-id-value-is-a-claimed-identifier-only-where-a-scheme-covers-it.md) (`docs/decisions/0166-an-id-value-is-a-claimed-identifier-only-where-a-scheme-covers-it.md`) governs these files. An `id` value is an identifier of the corpus where the kind of its document declares an identifier scheme, or where the pattern of a declared scheme admits the value. Any other `id`, such as the `index` that a site generator writes, belongs to another tool. The engine keeps it in the index, and the rules that compare identifiers do not read it. No person has accepted that document.

Read that document before you edit these files.
