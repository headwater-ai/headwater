---
paths:
  - 'engine/crates/generate/src/shelf_sections.rs'
  - 'engine/crates/generate/src/copy.rs'
"headwater:generated": "agent_rules. `headwater generate` writes this file, and `headwater generate --check` holds it. Edit the corpus, not this file."
---

[A shelf sections projection may fill a marked region of an authored document with the full text of each document on its shelf](../../docs/decisions/0181-a-shelf-sections-projection-may-fill-a-marked-region-of-an-authored-document-with-the-full-text-of-each-document-on-its-shelf.md) (`docs/decisions/0181-a-shelf-sections-projection-may-fill-a-marked-region-of-an-authored-document-with-the-full-text-of-each-document-on-its-shelf.md`) governs these files. A shelf_sections that states `region` fills a marked region of an authored file. Each entry is a heading, the pointer line and the whole body of a shelf document. The rest of the file stays authored, and check reads the source and not the copy. No person has accepted that document.

Read that document before you edit these files.
