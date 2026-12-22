---
paths:
  - 'engine/crates/cli/src/hook.rs'
  - 'engine/crates/cli/src/harness_plugin.rs'
  - 'engine/crates/cli/harness/hooks/**'
  - 'engine/crates/cli/tests/hook_verb.rs'
  - 'engine/crates/cli/tests/init_hooks.rs'
  - 'engine/crates/cli/tests/init_harness_plugin.rs'
"headwater:generated": "agent_rules. `headwater generate` writes this file, and `headwater generate --check` holds it. Edit the corpus, not this file."
---

[headwater hook](../../docs/interfaces/headwater-hook.md) (`docs/interfaces/headwater-hook.md`) governs these files. What the engine answers when an agent harness calls it before a prompt, a read or an edit and at the end of a turn. It gives the input, the output for each harness and the exit status. No person has accepted that document.

Read that document before you edit these files.
