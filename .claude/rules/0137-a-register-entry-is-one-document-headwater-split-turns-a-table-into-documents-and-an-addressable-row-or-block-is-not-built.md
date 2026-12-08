---
paths:
  - 'engine/crates/cli/src/split.rs'
  - 'engine/crates/scaffold/src/split.rs'
"headwater:generated": "agent_rules. `headwater generate` writes this file, and `headwater generate --check` holds it. Edit the corpus, not this file."
---

[137 — A register entry is one document, headwater split turns a table into documents, and an addressable row or block is not built](../../docs/decisions/0137-a-register-entry-is-one-document-headwater-split-turns-a-table-into-documents-and-an-addressable-row-or-block-is-not-built.md) (`docs/decisions/0137-a-register-entry-is-one-document-headwater-split-turns-a-table-into-documents-and-an-addressable-row-or-block-is-not-built.md`) governs these files. Each entry of a register is one document, and `headwater split` turns a register table or a file of headed sections into one document per entry. A row or a block inside a document does not get an identifier of its own. The owner ruled it on 2026-12-05, to revisit only when an adopter shows a table that cannot be split. No person has accepted that document.

Read that document before you edit these files.
