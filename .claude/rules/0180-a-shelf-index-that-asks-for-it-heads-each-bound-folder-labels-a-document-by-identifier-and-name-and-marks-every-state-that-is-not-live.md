---
paths:
  - 'engine/crates/generate/src/shelf_index.rs'
"headwater:generated": "agent_rules. `headwater generate` writes this file, and `headwater generate --check` holds it. Edit the corpus, not this file."
---

[A shelf index that asks for it heads each bound folder, labels a document by identifier and name, and marks every state that is not live](../../docs/decisions/0180-a-shelf-index-that-asks-for-it-heads-each-bound-folder-labels-a-document-by-identifier-and-name-and-marks-every-state-that-is-not-live.md) (`docs/decisions/0180-a-shelf-index-that-asks-for-it-heads-each-bound-folder-labels-a-document-by-identifier-and-name-and-marks-every-state-that-is-not-live.md`) governs these files. A shelf_index entry that states `show` can head each folder value that the shelf path binds. It can label a row `ID — name` and mark every state that is not live. An entry with no `show` keeps its flat list and its terminal marks, and emitter set 2 escapes its link text. The member names no facet, so it does not bring back `group_by`. No person has accepted that document.

Read that document before you edit these files.
