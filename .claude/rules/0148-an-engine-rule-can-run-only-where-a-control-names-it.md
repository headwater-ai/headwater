---
paths:
  - 'engine/crates/check/src/document_untyped.rs'
  - 'engine/crates/check/src/register.rs'
"headwater:generated": "agent_rules. `headwater generate` writes this file, and `headwater generate --check` holds it. Edit the corpus, not this file."
---

[148 — An engine rule can run only where a control names it](../../docs/decisions/0148-an-engine-rule-can-run-only-where-a-control-names-it.md) (`docs/decisions/0148-an-engine-rule-can-run-only-where-a-control-names-it.md`) governs these files. An engine rule can be opt-in: it makes an instance only where a control of the lock names it. Where no control names it, the register does not count it as unbound. `census.document.untyped` is the first such rule, so a file that no shelf claims stays a census row and no finding by default. No person has accepted that document.

Read that document before you edit these files.
