---
paths:
  - 'engine/crates/paint/src/lib.rs'
"headwater:generated": "agent_rules. `headwater generate` writes this file, and `headwater generate --check` holds it. Edit the corpus, not this file."
---

[132 — Every verb that prints a document value writes it through headwater_paint::visible](../../docs/decisions/0132-every-verb-that-prints-a-document-value-writes-it-through-headwater-paint-visible.md) (`docs/decisions/0132-every-verb-that-prints-a-document-value-writes-it-through-headwater-paint-visible.md`) governs these files. Every verb that prints a value from a document as prose writes it through `headwater_paint::visible`. A control character is an instruction to a terminal or a CI log. `check` did so from #1970, and `explain`, `route`, `show` and `generate` did so from #2069. No person has accepted that document.

Read that document before you edit these files.
