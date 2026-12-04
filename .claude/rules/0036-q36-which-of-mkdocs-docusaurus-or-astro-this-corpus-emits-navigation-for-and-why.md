---
paths:
  - '/mkdocs.yml'
  - '.headwater/nav.yml'
"headwater:generated": "agent_rules. `headwater generate` writes this file, and `headwater generate --check` holds it. Edit the corpus, not this file."
---

[36 — Which of MkDocs, Docusaurus, or Astro this corpus emits navigation for, and why](../../docs/decisions/0036-q36-which-of-mkdocs-docusaurus-or-astro-this-corpus-emits-navigation-for-and-why.md) (`docs/decisions/0036-q36-which-of-mkdocs-docusaurus-or-astro-this-corpus-emits-navigation-for-and-why.md`) governs these files. MkDocs is the pick. Its `nav:` is data and not code, and Astro has no native nav format to emit at all.

Read that document before you edit these files.
