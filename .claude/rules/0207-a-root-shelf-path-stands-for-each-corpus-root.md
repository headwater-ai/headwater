---
paths:
  - 'engine/crates/resolve/src/shelf_path.rs'
  - 'engine/crates/census/src/shelves.rs'
  - 'engine/crates/generate/src/shelf_index.rs'
"headwater:generated": "agent_rules. `headwater generate` writes this file, and `headwater generate --check` holds it. Edit the corpus, not this file."
---

[207 — A `{root}` shelf path stands for each corpus root](../../docs/decisions/0207-a-root-shelf-path-stands-for-each-corpus-root.md) (`docs/decisions/0207-a-root-shelf-path-stands-for-each-corpus-root.md`) governs these files. `{root}` in a shelf path stands for each corpus root. One declared shelf stays one shelf by name, and under several roots the lock holds a list of paths for it. `{shelf}` in an output is then each folder. The record also rules named roots, `{root:<id>}` in an output or a `governs` target, and a facet that takes its value from the root. No person has accepted that document.

Read that document before you edit these files.
