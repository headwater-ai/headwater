---
paths:
  - '.claude/hooks/wait.sh'
  - 'tools/run/run-census.sh'
  - '.claude/skills/hw-run-policy/SKILL.md'
"headwater:generated": "agent_rules. `headwater generate` writes this file, and `headwater generate --check` holds it. Edit the corpus, not this file."
---

[A background wait caps below the cache lifetime and re-issues itself](../../docs/process/decisions/0007-a-background-wait-caps-below-the-cache-lifetime-and-re-issues-itself.md) (`docs/process/decisions/0007-a-background-wait-caps-below-the-cache-lifetime-and-re-issues-itself.md`) governs these files. A wait that might outlive the five-minute prompt-cache lifetime is wrapped in a timeout under it and re-issued on return. So a background wait still ends the turn without paying to rewrite a context the cache would otherwise have kept warm. No person has accepted that document.

Read that document before you edit these files.
