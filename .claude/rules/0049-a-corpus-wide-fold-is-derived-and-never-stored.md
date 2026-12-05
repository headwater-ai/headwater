---
paths:
  - '/.gitattributes'
"headwater:generated": "agent_rules. `headwater generate` writes this file, and `headwater generate --check` holds it. Edit the corpus, not this file."
---

[49 — A corpus-wide fold is derived and never stored](../../docs/decisions/0049-a-corpus-wide-fold-is-derived-and-never-stored.md) (`docs/decisions/0049-a-corpus-wide-fold-is-derived-and-never-stored.md`) governs these files. A recorded artifact holds one record per entity and derives every total, because two branches that each add one document write the same new total and a merge takes it without a conflict.

Read that document before you edit these files.
