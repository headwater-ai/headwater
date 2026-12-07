---
paths:
  - 'engine/crates/generate/src/lib.rs'
  - 'engine/crates/census/src/census.rs'
  - 'engine/crates/check/src/suppression.rs'
  - 'engine/crates/lock/src/lib.rs'
"headwater:generated": "agent_rules. `headwater generate` writes this file, and `headwater generate --check` holds it. Edit the corpus, not this file."
---

[135 — A refusal of init, check or generate names the front matter, the directive or the declaration that caused it](../../docs/decisions/0135-a-refusal-of-init-check-or-generate-names-the-front-matter-the-directive-or-the-declaration-that-caused-it.md) (`docs/decisions/0135-a-refusal-of-init-check-or-generate-names-the-front-matter-the-directive-or-the-declaration-that-caused-it.md`) governs these files. A message that stops an adopter names the thing that the adopter must change. That is the front matter of an untyped file, the directive form, the missing `init` step, or the `output` that owns a path. The author can act only on what a message names, and #1984 found two messages that named a step that failed. No person has accepted that document.

Read that document before you edit these files.
