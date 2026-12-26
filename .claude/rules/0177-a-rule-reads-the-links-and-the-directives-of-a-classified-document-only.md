---
paths:
  - 'engine/crates/graph/src/links.rs'
  - 'engine/crates/check/src/suppression.rs'
"headwater:generated": "agent_rules. `headwater generate` writes this file, and `headwater generate --check` holds it. Edit the corpus, not this file."
---

[A rule reads the links and the directives of a classified document only](../../docs/decisions/0177-a-rule-reads-the-links-and-the-directives-of-a-classified-document-only.md) (`docs/decisions/0177-a-rule-reads-the-links-and-the-directives-of-a-classified-document-only.md`) governs these files. The three link rules and the suppression directives read classified documents only. An untyped or generated file under the root has no link read and no directive honored, with or without front matter. The owner accepted the cost: a broken link in an unclassified file goes unreported. No person has accepted that document.

Read that document before you edit these files.
