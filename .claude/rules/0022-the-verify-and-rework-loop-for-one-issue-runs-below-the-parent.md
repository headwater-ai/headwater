---
paths:
  - '.claude/agents/hw-iterate.md'
  - '.claude/commands/next-run.md'
  - '.claude/commands/next.md'
"headwater:generated": "agent_rules. `headwater generate` writes this file, and `headwater generate --check` holds it. Edit the corpus, not this file."
---

[The verify and rework loop for one issue runs below the parent](../../docs/process/decisions/0022-the-verify-and-rework-loop-for-one-issue-runs-below-the-parent.md) (`docs/process/decisions/0022-the-verify-and-rework-loop-for-one-issue-runs-below-the-parent.md`) governs these files. One agent per issue, hw-iterate, dispatches the builder and each verifier and sends every FAIL back to the same builder. It reports to the parent once per issue, and again only after the parent sends it a message. The parent rules the final PASS and never reads the branch with git show or git diff.

Read that document before you edit these files.
