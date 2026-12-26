---
paths:
  - 'engine/crates/check/src/language.rs'
  - 'engine/crates/cli/tests/exempt_check.rs'
  - 'engine/crates/meta/meta-schema.yml'
"headwater:generated": "agent_rules. `headwater generate` writes this file, and `headwater generate --check` holds it. Edit the corpus, not this file."
---

[A language regime exempts one check of the controlled language by name, and the four names are a closed set](../../docs/decisions/0201-a-language-regime-exempts-one-check-of-the-controlled-language-by-name-and-the-four-names-are-a-closed-set.md) (`docs/decisions/0201-a-language-regime-exempts-one-check-of-the-controlled-language-by-name-and-the-four-names-are-a-closed-set.md`) governs these files. `exempt` on a language regime turns off one of four checks by name: `sentence_length`, `semicolon`, `contraction` or `spelling`. An absent member exempts nothing. A retired term is not in the set, because removing its entry turns it off. No person has accepted that document.

Read that document before you edit these files.
