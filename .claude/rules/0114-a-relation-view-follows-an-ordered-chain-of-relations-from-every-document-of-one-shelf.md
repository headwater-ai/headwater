---
paths:
  - 'engine/crates/generate/src/relation_view.rs'
"headwater:generated": "agent_rules. `headwater generate` writes this file, and `headwater generate --check` holds it. Edit the corpus, not this file."
---

[114 — A relation view follows an ordered chain of relations from every document of one shelf](../../docs/decisions/0114-a-relation-view-follows-an-ordered-chain-of-relations-from-every-document-of-one-shelf.md) (`docs/decisions/0114-a-relation-view-follows-an-ordered-chain-of-relations-from-every-document-of-one-shelf.md`) governs these files. A relation view is a matrix with one row per path from each document of one shelf through an ordered chain of relations. A missing link is an empty cell, and a cell states the status, the stamp or freshness, and the observation of its document No person has accepted that document.

Read that document before you edit these files.
