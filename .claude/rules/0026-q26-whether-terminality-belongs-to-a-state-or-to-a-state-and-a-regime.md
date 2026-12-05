---
paths:
  - 'engine/crates/resolve/src/rules.rs'
  - 'engine/crates/check/src/lifecycle_state.rs'
  - 'engine/crates/check/src/dependency.rs'
"headwater:generated": "agent_rules. `headwater generate` writes this file, and `headwater generate --check` holds it. Edit the corpus, not this file."
---

[26 — Whether terminality belongs to a state, or to a state and a regime](../../docs/decisions/0026-q26-whether-terminality-belongs-to-a-state-or-to-a-state-and-a-regime.md) (`docs/decisions/0026-q26-whether-terminality-belongs-to-a-state-or-to-a-state-and-a-regime.md`) governs these files. Terminality stays a property of a state alone, because the per-regime reading is available at both call sites and costs the deferral that keeps one defect one finding. No published tradition wants the collision, and two that met it minted a second state name.

Read that document before you edit these files.
