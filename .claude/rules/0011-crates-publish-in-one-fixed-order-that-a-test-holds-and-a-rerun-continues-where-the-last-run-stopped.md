---
paths:
  - '.github/workflows/publish-crates.yml'
"headwater:generated": "agent_rules. `headwater generate` writes this file, and `headwater generate --check` holds it. Edit the corpus, not this file."
---

[Crates publish in one fixed order that a test holds, and a rerun continues where the last run stopped](../../docs/process/decisions/0011-crates-publish-in-one-fixed-order-that-a-test-holds-and-a-rerun-continues-where-the-last-run-stopped.md) (`docs/process/decisions/0011-crates-publish-in-one-fixed-order-that-a-test-holds-and-a-rerun-continues-where-the-last-run-stopped.md`) governs these files. publish-crates.yml walks one leaves-first crate list that publish_order.rs holds, skips a published crate, waits for the index, and waits out a 429. No person has accepted that document.

Read that document before you edit these files.
