---
paths:
  - 'tools/run/supervise.sh'
  - 'tools/run/supervise-fixtures.sh'
"headwater:generated": "agent_rules. `headwater generate` writes this file, and `headwater generate --check` holds it. Edit the corpus, not this file."
---

[A build-order parent restarts every few merges, drains to zero first, and resumes from the handover files on disk](../../docs/process/decisions/0023-a-build-order-parent-restarts-every-few-merges-drains-to-zero-first-and-resumes-from-the-handover-files-on-disk.md) (`docs/process/decisions/0023-a-build-order-parent-restarts-every-few-merges-drains-to-zero-first-and-resumes-from-the-handover-files-on-disk.md`) governs these files. A loop script restarts the build-order parent when a call of the parent passes 130k tokens of context or the session reaches four merges. The parent drains to zero before it exits, and the next session resumes from the handover file of each issue. No person has accepted that document.

Read that document before you edit these files.
