---
paths:
  - 'engine/crates/generate/src/site_nav.rs'
  - 'tools/site/check-site-noindex.py'
  - 'tools/site/site-noindex-fixtures.sh'
  - 'mkdocs/overrides/js/shelf-tabs.js'
"headwater:generated": "agent_rules. `headwater generate` writes this file, and `headwater generate --check` holds it. Edit the corpus, not this file."
---

[107 — The process shelves stay published, in a labeled section of the site that a search engine does not index](../../docs/decisions/0107-the-process-shelves-stay-published-in-a-labeled-section-of-the-site-that-a-search-engine-does-not-index.md) (`docs/decisions/0107-the-process-shelves-stay-published-in-a-labeled-section-of-the-site-that-a-search-engine-does-not-index.md`) governs these files. The process shelves stay on the published site, in their own labeled section that carries a robots noindex. One `sections` member of `site_nav` declares the section, and dropping the pages was refused because public pages cite them No person has accepted that document.

Read that document before you edit these files.
