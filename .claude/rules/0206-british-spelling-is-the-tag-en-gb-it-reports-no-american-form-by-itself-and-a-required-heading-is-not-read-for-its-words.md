---
paths:
  - 'engine/crates/check/src/language.rs'
  - 'engine/crates/check/src/retired.rs'
  - 'engine/crates/check/src/sections.rs'
  - 'engine/crates/cli/tests/british_spelling.rs'
"headwater:generated": "agent_rules. `headwater generate` writes this file, and `headwater generate --check` holds it. Edit the corpus, not this file."
---

[British spelling is the tag en-GB, it reports no American form by itself, and a required heading is not read for its words](../../docs/decisions/0206-british-spelling-is-the-tag-en-gb-it-reports-no-american-form-by-itself-and-a-required-heading-is-not-read-for-its-words.md) (`docs/decisions/0206-british-spelling-is-the-tag-en-gb-it-reports-no-american-form-by-itself-and-a-required-heading-is-not-read-for-its-words.md`) governs these files. Each tag other than `en-US`, such as `en-GB` or `en-AU`, turns off the built-in American spelling list. The engine then reports only the pairs that `spellings` declares, and it does not check that a word is British or Australian. The heading of a section that the kind requires gets no spelling, contraction or retired-term finding, so `check --fix` cannot break the contract. No person has accepted that document.

Read that document before you edit these files.
