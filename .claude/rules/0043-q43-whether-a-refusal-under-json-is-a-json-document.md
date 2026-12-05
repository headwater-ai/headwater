---
paths:
  - 'engine/crates/cli/src/main.rs'
  - 'engine/crates/cli/src/lib.rs'
  - 'engine/crates/cli/tests/json.rs'
"headwater:generated": "agent_rules. `headwater generate` writes this file, and `headwater generate --check` holds it. Edit the corpus, not this file."
---

[43 — Whether a refusal under `--json` is a JSON document](../../docs/decisions/0043-q43-whether-a-refusal-under-json-is-a-json-document.md) (`docs/decisions/0043-q43-whether-a-refusal-under-json-is-a-json-document.md`) governs these files. A refusal is an English sentence on standard error and never a JSON document, because `--json` names the shape of an artifact and moves no stream and no grammar.

Read that document before you edit these files.
