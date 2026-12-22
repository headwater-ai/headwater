---
paths:
  - 'engine/crates/check/src/sections.rs'
  - 'engine/crates/check/src/placeholder.rs'
"headwater:generated": "agent_rules. `headwater generate` writes this file, and `headwater generate --check` holds it. Edit the corpus, not this file."
---

[182 — A kind requires a section while a facet holds a named value](../../docs/decisions/0182-a-kind-requires-a-section-while-a-facet-holds-a-named-value.md) (`docs/decisions/0182-a-kind-requires-a-section-while-a-facet-holds-a-named-value.md`) governs these files. A kind names a section it owes only while a facet holds one value, under `sections.require_when`. An accepted proposal owes `## Review`, a proposed one does not, and `new` writes no heading that the opening state does not owe. No person has accepted that document.

Read that document before you edit these files.
