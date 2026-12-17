---
paths:
  - 'engine/crates/graph/src/scope.rs'
  - 'engine/crates/check/src/scope_ratchet.rs'
  - 'engine/crates/check/src/scope_unreached.rs'
"headwater:generated": "agent_rules. `headwater generate` writes this file, and `headwater generate --check` holds it. Edit the corpus, not this file."
---

[A governed scope entry may name a folder marker, and a folder that nothing reaches is one finding and one debt](../../docs/decisions/0175-a-governed-scope-entry-may-name-a-folder-marker-and-a-folder-that-nothing-reaches-is-one-finding-and-one-debt.md) (`docs/decisions/0175-a-governed-scope-entry-may-name-a-folder-marker-and-a-folder-that-nothing-reaches-is-one-finding-and-one-debt.md`) governs these files. A governed scope entry may name one marker file, such as `pom.xml`. The deepest folder above a file that holds it is the file's unit. The ratchet reports a new unit that nothing reaches once, and a unit that stood unreached is old debt. The opt-in rule `relation.scope.unreached` reports each unreached unit, and a pair at the unit's path holds it No person has accepted that document.

Read that document before you edit these files.
