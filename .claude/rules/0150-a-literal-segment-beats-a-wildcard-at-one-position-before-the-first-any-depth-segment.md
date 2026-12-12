---
paths:
  - 'engine/crates/meta/src/pattern.rs'
"headwater:generated": "agent_rules. `headwater generate` writes this file, and `headwater generate --check` holds it. Edit the corpus, not this file."
---

[150 — A literal segment beats a wildcard at one position before the first any-depth segment](../../docs/decisions/0150-a-literal-segment-beats-a-wildcard-at-one-position-before-the-first-any-depth-segment.md) (`docs/decisions/0150-a-literal-segment-beats-a-wildcard-at-one-position-before-the-first-any-depth-segment.md`) governs these files. Shelf specificity compares the literal positions before the first `**` from the left, then the count of literal characters. So a shelf pair behind a leading `*` resolves as the same pair at the root does. A pairwise comparison is rejected because it is not transitive, and a leading `**` stays a tie. No person has accepted that document.

Read that document before you edit these files.
