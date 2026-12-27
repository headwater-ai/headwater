---
paths:
  - 'engine/crates/check/src/successor_absent.rs'
"headwater:generated": "agent_rules. `headwater generate` writes this file, and `headwater generate --check` holds it. Edit the corpus, not this file."
---

[A replaced document that names no replacement is a warning, and no agent is told that nothing replaced it](../../docs/decisions/0204-a-replaced-document-that-names-no-replacement-is-a-warning-and-no-agent-is-told-that-nothing-replaced-it.md) (`docs/decisions/0204-a-replaced-document-that-names-no-replacement-is-a-warning-and-no-agent-is-told-that-nothing-replaced-it.md`) governs these files. `lifecycle.successor.absent` warns about a document at the state that a succession relation sets, when no document is named as its replacement. It never fails a strict run on its own. The bracket and the rule file say that no replacement in force is named, because a missing link does not prove that nothing replaced it. No person has accepted that document.

Read that document before you edit these files.
