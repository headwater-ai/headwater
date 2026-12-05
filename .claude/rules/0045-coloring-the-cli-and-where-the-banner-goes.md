---
paths:
  - 'engine/crates/cli/src/lib.rs'
  - 'engine/crates/cli/src/paint.rs'
  - 'engine/crates/cli/src/main.rs'
  - 'engine/crates/cli/tests/help.rs'
  - 'engine/crates/cli/tests/width.rs'
"headwater:generated": "agent_rules. `headwater generate` writes this file, and `headwater generate --check` holds it. Edit the corpus, not this file."
---

[45 — Coloring the CLI, and where the banner goes](../../docs/decisions/0045-coloring-the-cli-and-where-the-banner-goes.md) (`docs/decisions/0045-coloring-the-cli-and-where-the-banner-goes.md`) governs these files. Color is sensed per stream and off by default in a pipe, and turned off everywhere by `--no-color` or `NO_COLOR`. A new masthead banner prints on the root help screen alone, off by `--no-banner` or `HEADWATER_NO_BANNER`.

Read that document before you edit these files.
