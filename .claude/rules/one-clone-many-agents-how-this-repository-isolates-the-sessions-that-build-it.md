---
paths:
  - '.githooks/pre-commit'
  - '.githooks/commit-msg'
  - '.githooks/pre-push'
  - 'engine/crates/cli/harness/hooks/lib.sh'
  - 'engine/crates/cli/harness/hooks/touch.sh'
  - 'tools/hw-cargo'
  - 'tools/cap-run'
  - 'tools/repo/retire-worktree.sh'
  - 'tools/run/run-dir.sh'
  - '/CLAUDE.md'
  - '/DEVELOPING.md'
  - '.claude/skills/hw-run-policy/SKILL.md'
  - '.claude/agents/hw-build.md'
"headwater:generated": "agent_rules. `headwater generate` writes this file, and `headwater generate --check` holds it. Edit the corpus, not this file."
---

[One clone, many agents: how this repository isolates the sessions that build it](../../docs/process/evaluations/one-clone-many-agents-how-this-repository-isolates-the-sessions-that-build-it.md) (`docs/process/evaluations/one-clone-many-agents-how-this-repository-isolates-the-sessions-that-build-it.md`) governs these files. Fifteen agent sessions share one clone through four rules, and each rule was written after a failure that read as a pass. No person has accepted that document.

Read that document before you edit these files.
