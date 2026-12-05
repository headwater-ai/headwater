---
paths:
  - 'docs/taxonomies/decision-record/bundle.yml'
  - '.headwater/overlay.yml'
  - 'engine/crates/check/src/facet_required.rs'
"headwater:generated": "agent_rules. `headwater generate` writes this file, and `headwater generate --check` holds it. Edit the corpus, not this file."
---

[119 — A kind requires a facet while another facet holds a named value](../../docs/decisions/0119-a-kind-requires-a-facet-while-another-facet-holds-a-named-value.md) (`docs/decisions/0119-a-kind-requires-a-facet-while-another-facet-holds-a-named-value.md`) governs these files. A kind names a facet it owes only while another facet holds one value, under `facets.require_when`. An obligation record owes `waiting_on` while it is `current` and not after it is `discharged`. No person has accepted that document.

Read that document before you edit these files.
