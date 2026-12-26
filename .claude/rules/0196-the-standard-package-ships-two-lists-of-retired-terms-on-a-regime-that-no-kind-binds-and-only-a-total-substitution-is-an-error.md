---
paths:
  - 'engine/crates/check/src/retired.rs'
  - 'engine/crates/cli/tests/shipped_terms.rs'
  - 'engine/crates/meta/meta-schema.yml'
  - 'taxonomy-source/headwater-standard/taxonomy.yml'
"headwater:generated": "agent_rules. `headwater generate` writes this file, and `headwater generate --check` holds it. Edit the corpus, not this file."
---

[The standard package ships two lists of retired terms on a regime that no kind binds, and only a total substitution is an error](../../docs/decisions/0196-the-standard-package-ships-two-lists-of-retired-terms-on-a-regime-that-no-kind-binds-and-only-a-total-substitution-is-an-error.md) (`docs/decisions/0196-the-standard-package-ships-two-lists-of-retired-terms-on-a-regime-that-no-kind-binds-and-only-a-total-substitution-is-an-error.md`) governs these files. `headwater/standard` 5.14.0 lists 39 filler words and wordy phrases on the `default` language regime, which no kind binds. 14 name a replacement and are errors. `not_after` exempts a term directly after a named word. No person has accepted that document.

Read that document before you edit these files.
