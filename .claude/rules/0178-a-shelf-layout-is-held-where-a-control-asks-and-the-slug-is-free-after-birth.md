---
paths:
  - 'engine/crates/check/src/layout_held.rs'
  - 'engine/crates/meta/src/layout.rs'
"headwater:generated": "agent_rules. `headwater generate` writes this file, and `headwater generate --check` holds it. Edit the corpus, not this file."
---

[178 — A shelf layout is held where a control asks, and the slug is free after birth](../../docs/decisions/0178-a-shelf-layout-is-held-where-a-control-asks-and-the-slug-is-free-after-birth.md) (`docs/decisions/0178-a-shelf-layout-is-held-where-a-control-asks-and-the-slug-is-free-after-birth.md`) governs these files. An opt-in rule, `shelf.layout.not_met`, holds every part of a file name but the slug to the layout of its shelf. The slug is held to its alphabet only, and no rule compares it with the title, because the slug is free after birth. No person has accepted that document.

Read that document before you edit these files.
