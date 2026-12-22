---
paths:
  - 'engine/crates/resolve/src/first_run.rs'
  - 'engine/crates/cli/src/setup.rs'
"headwater:generated": "agent_rules. `headwater generate` writes this file, and `headwater generate --check` holds it. Edit the corpus, not this file."
---

[The engine names the last released standard package and its digest, and its setup advice is one order](../../docs/decisions/0170-the-engine-names-the-last-released-standard-package-and-its-digest-and-its-setup-advice-is-one-order.md) (`docs/decisions/0170-the-engine-names-the-last-released-standard-package-and-its-digest-and-its-setup-advice-is-one-order.md`) governs these files. The engine names the address and the digest of the last released `headwater/standard`. `check`, `init`, `vendor` and `resolve` print the steps left in one order: `init`, `vendor`, one namespace line, `resolve`. A declared `taxonomy.location` makes the `vendor` step one command with no argument. `vendor` writes the installed version over `0.0.0`, and `init` never writes a digest. No person has accepted that document.

Read that document before you edit these files.
