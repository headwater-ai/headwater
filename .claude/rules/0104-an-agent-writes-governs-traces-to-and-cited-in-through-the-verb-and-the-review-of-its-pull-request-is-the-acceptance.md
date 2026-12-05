---
paths:
  - 'taxonomy-source/headwater-standard/taxonomy.yml'
  - '.headwater/overlay.yml'
  - 'engine/crates/scaffold/src/lib.rs'
"headwater:generated": "agent_rules. `headwater generate` writes this file, and `headwater generate --check` holds it. Edit the corpus, not this file."
---

[104 — An agent writes governs, traces_to and cited_in through the verb, and the review of its pull request is the acceptance](../../docs/decisions/0104-an-agent-writes-governs-traces-to-and-cited-in-through-the-verb-and-the-review-of-its-pull-request-is-the-acceptance.md) (`docs/decisions/0104-an-agent-writes-governs-traces-to-and-cited-in-through-the-verb-and-the-review-of-its-pull-request-is-the-acceptance.md`) governs these files. `headwater new --relates` writes `governs`, `traces_to` and `cited_in` and refuses a target that binds to nothing. A reviewed pull request accepts each edge No person has accepted that document.

Read that document before you edit these files.
