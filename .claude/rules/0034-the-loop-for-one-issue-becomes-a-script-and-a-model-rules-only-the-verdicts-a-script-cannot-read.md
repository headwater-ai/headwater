---
paths:
  - '.claude/commands/next-run.md'
  - '.claude/commands/next.md'
  - 'tools/run/iterate-fixtures.sh'
  - 'tools/run/iterate.sh'
"headwater:generated": "agent_rules. `headwater generate` writes this file, and `headwater generate --check` holds it. Edit the corpus, not this file."
---

[The loop for one issue becomes a script, and a model rules only the verdicts a script cannot read](../../docs/process/decisions/0034-the-loop-for-one-issue-becomes-a-script-and-a-model-rules-only-the-verdicts-a-script-cannot-read.md) (`docs/process/decisions/0034-the-loop-for-one-issue-becomes-a-script-and-a-model-rules-only-the-verdicts-a-script-cannot-read.md`) governs these files. A script, tools/run/iterate.sh, owns build, verify and rework for one issue. It starts the builder and each verifier as processes, routes each verdict and stops at the third FAIL. A model answers two one-word questions, and the parent keeps the veto of a PASS. No person has accepted that document.

Read that document before you edit these files.
