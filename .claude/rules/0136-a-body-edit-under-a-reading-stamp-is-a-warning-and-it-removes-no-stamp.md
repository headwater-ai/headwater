---
paths:
  - 'engine/crates/check/src/body_changed.rs'
"headwater:generated": "agent_rules. `headwater generate` writes this file, and `headwater generate --check` holds it. Edit the corpus, not this file."
---

[136 — A body edit under a reading stamp is a warning, and it removes no stamp](../../docs/decisions/0136-a-body-edit-under-a-reading-stamp-is-a-warning-and-it-removes-no-stamp.md) (`docs/decisions/0136-a-body-edit-under-a-reading-stamp-is-a-warning-and-it-removes-no-stamp.md`) governs these files. `relation.source.body_changed` reports a reading stamp whose document changed its body as a warning, and nothing removes the stamp. No owner stated why it is a warning. This record reconstructs the reason from the check-layer rule that blocking belongs to the control, and from the OB-REL-15 rationale. No person has accepted that document.

Read that document before you edit these files.
