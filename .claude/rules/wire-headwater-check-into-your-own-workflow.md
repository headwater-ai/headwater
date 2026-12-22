---
paths:
  - 'integrations/headwater-check/**'
  - 'integrations/headwater-upkeep/**'
"headwater:generated": "agent_rules. `headwater generate` writes this file, and `headwater generate --check` holds it. Edit the corpus, not this file."
---

[Wire headwater check into your own workflow](../../docs/how-to/wire-headwater-check-into-your-own-workflow.md) (`docs/how-to/wire-headwater-check-into-your-own-workflow.md`) governs these files. A composite action runs headwater check --strict against your own corpus, with the released binary alone: no clone, no Rust toolchain, no cargo. No person has accepted that document.

Read that document before you edit these files.
