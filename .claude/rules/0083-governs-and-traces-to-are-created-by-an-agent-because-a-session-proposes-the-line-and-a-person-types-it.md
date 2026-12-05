---
paths:
  - 'taxonomy-source/headwater-standard/taxonomy.yml'
"headwater:generated": "agent_rules. `headwater generate` writes this file, and `headwater generate --check` holds it. Edit the corpus, not this file."
---

[83 — Governs and traces_to are created by an agent, because a session proposes the line and a person types it](../../docs/decisions/0083-governs-and-traces-to-are-created-by-an-agent-because-a-session-proposes-the-line-and-a-person-types-it.md) (`docs/decisions/0083-governs-and-traces-to-are-created-by-an-agent-because-a-session-proposes-the-line-and-a-person-types-it.md`) governs these files. The base package declares `created_by: agent` on `governs` and `traces_to`, because no verb writes either edge and a person types the line a session proposes No person has accepted that document.

Read that document before you edit these files.
