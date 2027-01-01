---
paths:
  - 'engine/crates/generate/src/relation_view.rs'
  - 'engine/crates/generate/src/agent_rules.rs'
"headwater:generated": "agent_rules. `headwater generate` writes this file, and `headwater generate --check` holds it. Edit the corpus, not this file."
---

[A filter on a relation view chooses its start documents, and a kind that cannot apply a filter refuses one](../../docs/decisions/0169-a-filter-on-a-relation-view-chooses-its-start-documents-and-a-kind-that-cannot-apply-a-filter-refuses-one.md) (`docs/decisions/0169-a-filter-on-a-relation-view-chooses-its-start-documents-and-a-kind-that-cannot-apply-a-filter-refuses-one.md`) governs these files. A filter on a relation_view removes the rows of the start documents it withholds, and every later cell still names its document. A kind that ignores a filter refuses one, and the filter of an agent_rules joins no profile. No person has accepted that document.

Read that document before you edit these files.
