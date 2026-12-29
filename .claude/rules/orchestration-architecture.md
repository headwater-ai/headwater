---
paths:
  - '.claude/commands/next-run.md'
  - '.claude/commands/next.md'
  - '.claude/commands/next-experiment.md'
  - '.claude/agents/hw-queue.md'
  - '.claude/agents/hw-adjudicate.md'
  - '.claude/agents/hw-iterate.md'
  - '.claude/agents/hw-build.md'
  - '.claude/agents/hw-explore.md'
  - '.claude/agents/hw-verify.md'
  - '.claude/agents/hw-integrate.md'
  - '.claude/skills/hw-run-policy/SKILL.md'
  - '.claude/skills/hw-run-parent/SKILL.md'
  - '.claude/agents/fixtures.sh'
  - 'tools/run/build-note-fixtures.sh'
  - 'tools/run/build-note.py'
  - 'tools/run/build-note.sh'
  - 'tools/run/iterate-fixtures.sh'
  - 'tools/run/iterate.sh'
  - '.claude/skills/hw-verification-bar/SKILL.md'
"headwater:generated": "agent_rules. `headwater generate` writes this file, and `headwater generate --check` holds it. Edit the corpus, not this file."
---

[Orchestration architecture](../../docs/process/specs/orchestration-architecture.md) (`docs/process/specs/orchestration-architecture.md`) governs these files. The six stages of a build-order run, what each one owns and never does, where the veto sits, and how claims order the merges. No person has accepted that document.

Read that document before you edit these files.
