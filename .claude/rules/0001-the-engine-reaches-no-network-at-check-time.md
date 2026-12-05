---
paths:
  - 'engine/crates/graph/src/anchors.rs'
  - 'engine/Cargo.lock'
"headwater:generated": "agent_rules. `headwater generate` writes this file, and `headwater generate --check` holds it. Edit the corpus, not this file."
---

[The engine reaches no network at check time](../../docs/requirements/0001-the-engine-reaches-no-network-at-check-time.md) (`docs/requirements/0001-the-engine-reaches-no-network-at-check-time.md`) governs these files. The engine opens no network connection while it reads a corpus, so a check runs offline and a resolution result stays reproducible. No person has accepted that document.

Read that document before you edit these files.
