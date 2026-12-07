---
paths:
  - '.github/workflows/ci.yml'
  - 'tools/ci/route.sh'
  - 'tools/ci/route-fixtures.sh'
"headwater:generated": "agent_rules. `headwater generate` writes this file, and `headwater generate --check` holds it. Edit the corpus, not this file."
---

[A router sends a push or merge group run to a hosted runner when the self-hosted pool is full, and it can only take work away](../../docs/process/decisions/0018-a-router-sends-a-push-or-merge-group-run-to-a-hosted-runner-when-the-self-hosted-pool-is-full-and-it-can-only-take-work-away.md) (`docs/process/decisions/0018-a-router-sends-a-push-or-merge-group-run-to-a-hosted-runner-when-the-self-hosted-pool-is-full-and-it-can-only-take-work-away.md`) governs these files. The route job counts the jobs on the self-hosted label and outputs overflow, and a push keeps one slot free for merge groups. A failure in it gives an empty output and changes no routing. No person has accepted that document.

Read that document before you edit these files.
