---
paths:
  - 'engine/crates/cli/harness/hooks/lib.sh'
  - 'engine/crates/cli/harness/hooks/intent.sh'
  - 'engine/crates/cli/harness/hooks/review.sh'
"headwater:generated": "agent_rules. `headwater generate` writes this file, and `headwater generate --check` holds it. Edit the corpus, not this file."
---

[55 — A hook reads a wire format through the engine and not through an interpreter](../../docs/decisions/0055-a-hook-reads-a-wire-format-through-the-engine-and-not-through-an-interpreter.md) (`docs/decisions/0055-a-hook-reads-a-wire-format-through-the-engine-and-not-through-an-interpreter.md`) governs these files. A harness payload is read by a verb of this engine rather than by an interpreter a session does not otherwise require. The verb answers nothing about a corpus, so it is no second answer to a question that another verb answers. No person has accepted that document.

Read that document before you edit these files.
