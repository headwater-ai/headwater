---
paths:
  - '.claude/hooks/wait.sh'
  - 'tools/run/wait-for.sh'
  - '.claude/skills/hw-run-policy/SKILL.md'
"headwater:generated": "agent_rules. `headwater generate` writes this file, and `headwater generate --check` holds it. Edit the corpus, not this file."
---

[A subagent waits in the foreground, because a background wait wakes its parent](../../docs/process/decisions/0021-a-subagent-waits-in-the-foreground-because-a-background-wait-wakes-its-parent.md) (`docs/process/decisions/0021-a-subagent-waits-in-the-foreground-because-a-background-wait-wakes-its-parent.md`) governs these files. A stage runs its bounded wait in the foreground and keeps its turn. A background wait ends the stage's turn, and each attempt then wakes the parent at its full context.

Read that document before you edit these files.
