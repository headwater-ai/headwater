---
paths:
  - 'engine/crates/resolve/src/shelf_path.rs'
"headwater:generated": "agent_rules. `headwater generate` writes this file, and `headwater generate --check` holds it. Edit the corpus, not this file."
---

[146 — A shelf path that opens with `{root}` is read from the corpus root](../../docs/decisions/0146-a-shelf-path-that-opens-with-root-is-read-from-the-corpus-root.md) (`docs/decisions/0146-a-shelf-path-that-opens-with-root-is-read-from-the-corpus-root.md`) governs these files. A shelf path whose first segment is `{root}` is read from the corpus root. `taxonomy resolve` writes the filled path and the roots into the lock. A publisher keeps `{root}`. Under several roots it stands for each of them (HW-DR-0207). `root` is reserved and never binds a facet. No person has accepted that document.

Read that document before you edit these files.
