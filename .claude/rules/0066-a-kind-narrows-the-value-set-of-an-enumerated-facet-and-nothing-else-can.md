---
paths:
  - 'engine/crates/check/src/facet_value.rs'
  - 'engine/crates/resolve/src/rules.rs'
"headwater:generated": "agent_rules. `headwater generate` writes this file, and `headwater generate --check` holds it. Edit the corpus, not this file."
---

[66 — A kind narrows the value set of an enumerated facet, and nothing else can](../../docs/decisions/0066-a-kind-narrows-the-value-set-of-an-enumerated-facet-and-nothing-else-can.md) (`docs/decisions/0066-a-kind-narrows-the-value-set-of-an-enumerated-facet-and-nothing-else-can.md`) governs these files. A kind states which values of an enumerated facet it means, under `facets.values`. A lifecycle regime, a shelf discriminator and `facets.forbid` each narrow a value set. None of the three reaches a facet with no state machine behind it. No person has accepted that document.

Read that document before you edit these files.
