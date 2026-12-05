---
paths:
  - '.github/workflows/ci.yml'
"headwater:generated": "agent_rules. `headwater generate` writes this file, and `headwater generate --check` holds it. Edit the corpus, not this file."
---

[Self-hosted eligibility in CI is decided by the event alone, and a push to any branch is eligible](../../docs/process/decisions/0013-self-hosted-eligibility-in-ci-is-decided-by-the-event-alone-and-a-push-to-any-branch-is-eligible.md) (`docs/process/decisions/0013-self-hosted-eligibility-in-ci-is-decided-by-the-event-alone-and-a-push-to-any-branch-is-eligible.md`) governs these files. Only github.event_name decides whether a CI job may run on the self-hosted pool. A push is eligible on every branch, and a pull request never is. No person has accepted that document.

Read that document before you edit these files.
