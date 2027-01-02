---
paths:
  - 'engine/crates/graph/src/anchors.rs'
  - 'engine/crates/graph/src/edges.rs'
  - 'engine/crates/generate/src/agent_rules.rs'
"headwater:generated": "agent_rules. `headwater generate` writes this file, and `headwater generate --check` holds it. Edit the corpus, not this file."
---

[210 — A `governs` pattern that opens with `{consumer}` is for the consumers of the corpus and can match nothing here](../../docs/decisions/0210-a-governs-pattern-that-opens-with-consumer-is-for-the-consumers-of-the-corpus-and-can-match-nothing-here.md) (`docs/decisions/0210-a-governs-pattern-that-opens-with-consumer-is-for-the-consumers-of-the-corpus-and-can-match-nothing-here.md`) governs these files. A `governs` target such as `{consumer}/**/*Test.java` is a pattern for the repositories that read a hub. It binds with zero entries where the hub holds no such file, and a rule file states it without the mark. An unmarked pattern that matches nothing stays an error. No person has accepted that document.

Read that document before you edit these files.
