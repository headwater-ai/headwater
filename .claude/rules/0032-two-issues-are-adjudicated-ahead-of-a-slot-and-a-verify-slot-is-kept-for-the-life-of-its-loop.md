---
paths:
  - 'tools/run/run-dir.sh'
  - 'tools/run/verify-setup.sh'
  - '.claude/agents/hw-iterate.md'
  - '.claude/agents/hw-verify.md'
"headwater:generated": "agent_rules. `headwater generate` writes this file, and `headwater generate --check` holds it. Edit the corpus, not this file."
---

[Two issues are adjudicated ahead of a slot, and a verify slot is kept for the life of its loop](../../docs/process/decisions/0032-two-issues-are-adjudicated-ahead-of-a-slot-and-a-verify-slot-is-kept-for-the-life-of-its-loop.md) (`docs/process/decisions/0032-two-issues-are-adjudicated-ahead-of-a-slot-and-a-verify-slot-is-kept-for-the-life-of-its-loop.md`) governs these files. The parent adjudicates two issues before a slot is free, and takes the one whose footprint is unclaimed. The verify slot of an issue stays in the pool until its loop reports, which measured 41 s against 212 s. No person has accepted that document.

Read that document before you edit these files.
