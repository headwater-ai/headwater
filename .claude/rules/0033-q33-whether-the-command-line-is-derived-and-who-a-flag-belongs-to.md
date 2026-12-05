---
paths:
  - 'engine/crates/cli/Cargo.toml'
  - 'engine/crates/cli/src/lib.rs'
  - 'engine/crates/cli/tests/wiring.rs'
  - 'engine/crates/cli/tests/verbs.rs'
"headwater:generated": "agent_rules. `headwater generate` writes this file, and `headwater generate --check` holds it. Edit the corpus, not this file."
---

[33 — Whether the command line is derived, and who a flag belongs to](../../docs/decisions/0033-q33-whether-the-command-line-is-derived-and-who-a-flag-belongs-to.md) (`docs/decisions/0033-q33-whether-the-command-line-is-derived-and-who-a-flag-belongs-to.md`) governs these files. `clap` derives the command line for 17 lock entries, and a flag belongs to the verb that reads it rather than to the binary.

Read that document before you edit these files.
