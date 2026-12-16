---
paths:
  - '.github/workflows/ci.yml'
  - 'tools/run/queue-done.sh'
  - 'tools/run/queue-done-fixtures.sh'
"headwater:generated": "agent_rules. `headwater generate` writes this file, and `headwater generate --check` holds it. Edit the corpus, not this file."
---

[Merges go through the GitHub merge queue, one squash commit per pull request](../../docs/process/decisions/0020-merges-go-through-the-github-merge-queue-one-squash-commit-per-pull-request.md) (`docs/process/decisions/0020-merges-go-through-the-github-merge-queue-one-squash-commit-per-pull-request.md`) governs these files. The integrator hands each ruled pull request to the GitHub merge queue. The queue tests up to five at once on the group tip, and lands one squash commit per pull request. No person has accepted that document.

Read that document before you edit these files.
