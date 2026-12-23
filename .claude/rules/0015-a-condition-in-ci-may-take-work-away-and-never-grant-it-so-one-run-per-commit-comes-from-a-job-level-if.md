---
paths:
  - '.github/workflows/ci.yml'
  - 'tools/ci/probe-gate.sh'
  - 'tools/ci/merge-gate.sh'
  - 'tools/ci/merge-gate-fixtures.sh'
  - 'tools/ci/probe-gate-fixtures.sh'
"headwater:generated": "agent_rules. `headwater generate` writes this file, and `headwater generate --check` holds it. Edit the corpus, not this file."
---

[A condition in CI may take work away and never grant it, so one run per commit comes from a job-level if](../../docs/process/decisions/0015-a-condition-in-ci-may-take-work-away-and-never-grant-it-so-one-run-per-commit-comes-from-a-job-level-if.md) (`docs/process/decisions/0015-a-condition-in-ci-may-take-work-away-and-never-grant-it-so-one-run-per-commit-comes-from-a-job-level-if.md`) governs these files. The job-level if skips a duplicate pull_request run and grants nothing. No trigger filter replaces it, and each job name stays a literal. No person has accepted that document.

Read that document before you edit these files.
