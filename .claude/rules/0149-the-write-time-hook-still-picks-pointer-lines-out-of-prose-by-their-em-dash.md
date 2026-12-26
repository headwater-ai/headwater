---
paths:
  - 'engine/crates/cli/harness/hooks/write.sh'
"headwater:generated": "agent_rules. `headwater generate` writes this file, and `headwater generate --check` holds it. Edit the corpus, not this file."
---

[The write-time hook still picks pointer lines out of prose by their em dash](../../docs/obligations/0149-the-write-time-hook-still-picks-pointer-lines-out-of-prose-by-their-em-dash.md) (`docs/obligations/0149-the-write-time-hook-still-picks-pointer-lines-out-of-prose-by-their-em-dash.md`) governs these files. The write-time hook still finds pointer lines by grepping for an em dash, so a document with no summary drops out in silence.

Read that document before you edit these files.
