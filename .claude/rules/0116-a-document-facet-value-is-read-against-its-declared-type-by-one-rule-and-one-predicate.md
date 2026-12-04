---
paths:
  - 'engine/crates/check/src/facet_type.rs'
"headwater:generated": "agent_rules. `headwater generate` writes this file, and `headwater generate --check` holds it. Edit the corpus, not this file."
---

[116 — A document facet value is read against its declared type by one rule and one predicate](../../docs/decisions/0116-a-document-facet-value-is-read-against-its-declared-type-by-one-rule-and-one-predicate.md) (`docs/decisions/0116-a-document-facet-value-is-read-against-its-declared-type-by-one-rule-and-one-predicate.md`) governs these files. One rule, facet.value.not_of_type, reads a document facet declared date, integer, boolean or duration against its type. It uses the meta-schema's own predicate, which now reads a date against the calendar, so 2026-02-30 fails both gates No person has accepted that document.

Read that document before you edit these files.
