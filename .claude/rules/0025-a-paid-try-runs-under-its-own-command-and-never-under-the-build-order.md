---
paths:
  - '.claude/commands/next-experiment.md'
  - 'tools/probe/try.sh'
  - 'tools/probe/additive-launch.env'
"headwater:generated": "agent_rules. `headwater generate` writes this file, and `headwater generate --check` holds it. Edit the corpus, not this file."
---

[A paid try runs under its own command and never under the build order](../../docs/process/decisions/0025-a-paid-try-runs-under-its-own-command-and-never-under-the-build-order.md) (`docs/process/decisions/0025-a-paid-try-runs-under-its-own-command-and-never-under-the-build-order.md`) governs these files. A paid try of the tuning round runs under `/next-experiment` in a session of its own. The build order never queues an issue labeled `paid-experiment`. The first try went through the build order and took 14 agents and 632 turns. No person has accepted that document.

Read that document before you edit these files.
