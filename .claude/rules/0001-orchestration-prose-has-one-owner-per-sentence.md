---
paths:
  - '.claude/commands/next-run.md'
"headwater:generated": "agent_rules. `headwater generate` writes this file, and `headwater generate --check` holds it. Edit the corpus, not this file."
---

[Orchestration prose has one owner per sentence](../../docs/process/decisions/0001-orchestration-prose-has-one-owner-per-sentence.md) (`docs/process/decisions/0001-orchestration-prose-has-one-owner-per-sentence.md`) governs these files. Every sentence of orchestration prose has exactly one home, decided by who must obey it and whether it changes per dispatch. So the command holds only what the parent decides and each agent loads only what it must obey. No person has accepted that document.

Read that document before you edit these files.
