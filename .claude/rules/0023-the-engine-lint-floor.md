---
paths:
  - 'engine/Cargo.toml'
"headwater:generated": "agent_rules. `headwater generate` writes this file, and `headwater generate --check` holds it. Edit the corpus, not this file."
---

[23 — The engine lint floor](../../docs/decisions/0023-the-engine-lint-floor.md) (`docs/decisions/0023-the-engine-lint-floor.md`) governs these files. A published Rust guideline set is not installed as a skill, because a skill carries no rule of its own. Twenty-two lints are declared once in the workspace manifest, and each was chosen by measuring the corpus rather than by adopting a list.

Read that document before you edit these files.
