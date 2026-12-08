---
paths:
  - 'engine/crates/check/src/suppression.rs'
"headwater:generated": "agent_rules. `headwater generate` writes this file, and `headwater generate --check` holds it. Edit the corpus, not this file."
---

[143 — A sentence-scoped suppression covers the sentence before its comment](../../docs/decisions/0143-a-sentence-scoped-suppression-covers-the-sentence-before-its-comment.md) (`docs/decisions/0143-a-sentence-scoped-suppression-covers-the-sentence-before-its-comment.md`) governs these files. A `scope=sentence` directive covers the last sentence of its block that starts before the comment. The comment's place is the anchor, so the directive moves with its sentence, and a sentence index or a quoted fragment was rejected. No person has accepted that document.

Read that document before you edit these files.
