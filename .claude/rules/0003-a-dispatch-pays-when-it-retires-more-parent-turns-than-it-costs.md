---
paths:
  - 'tools/run/run-census.sh'
"headwater:generated": "agent_rules. `headwater generate` writes this file, and `headwater generate --check` holds it. Edit the corpus, not this file."
---

[A dispatch pays when it retires more parent turns than it costs](../../docs/process/decisions/0003-a-dispatch-pays-when-it-retires-more-parent-turns-than-it-costs.md) (`docs/process/decisions/0003-a-dispatch-pays-when-it-retires-more-parent-turns-than-it-costs.md`) governs these files. The unit of orchestration cost is one parent turn at full context. So a dispatch is worth making only when it retires more parent turns than the one it spends. The integrator passes that test, and a fresh agent per poll fails it. No person has accepted that document.

Read that document before you edit these files.
