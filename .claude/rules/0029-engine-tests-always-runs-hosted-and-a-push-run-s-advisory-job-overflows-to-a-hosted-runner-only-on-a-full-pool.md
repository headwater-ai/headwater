---
paths:
  - '.github/workflows/ci.yml'
  - 'tools/ci/route.sh'
  - 'tools/ci/route-fixtures.sh'
"headwater:generated": "agent_rules. `headwater generate` writes this file, and `headwater generate --check` holds it. Edit the corpus, not this file."
---

[Engine tests always runs hosted, and a push run's advisory job overflows to a hosted runner only on a full pool](../../docs/process/decisions/0029-engine-tests-always-runs-hosted-and-a-push-run-s-advisory-job-overflows-to-a-hosted-runner-only-on-a-full-pool.md) (`docs/process/decisions/0029-engine-tests-always-runs-hosted-and-a-push-run-s-advisory-job-overflows-to-a-hosted-runner-only-on-a-full-pool.md`) governs these files. Engine tests always runs hosted, so a push run asks the self-hosted pool for one slot and keeps none. The router knows a push and nothing else, writes routed_at, and the advisory job reports its time since the route. No person has accepted that document.

Read that document before you edit these files.
