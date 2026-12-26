---
paths:
  - 'tools/run/integrate.sh'
  - 'tools/run/integrate-fixtures.sh'
  - 'tools/run/ci-done.sh'
  - 'tools/run/ci-done-fixtures.sh'
  - '.github/workflows/ci.yml'
"headwater:generated": "agent_rules. `headwater generate` writes this file, and `headwater generate --check` holds it. Edit the corpus, not this file."
---

[Merges are direct squash merges of a head whose required checks passed, with no merge queue](../../docs/process/decisions/0030-merges-are-direct-squash-merges-of-a-head-whose-required-checks-passed-with-no-merge-queue.md) (`docs/process/decisions/0030-merges-are-direct-squash-merges-of-a-head-whose-required-checks-passed-with-no-merge-queue.md`) governs these files. There is no merge queue. The integrator squash-merges a ruled head once each required check of the ruleset has a success on that commit. A skip or a pending run is not a success. A red main is fixed forward. No person has accepted that document.

Read that document before you edit these files.
