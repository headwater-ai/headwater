---
paths:
  - 'tools/site/sitemap.py'
  - 'tools/site/refresh-crawler-files.sh'
  - '.githooks/fixtures.sh'
"headwater:generated": "agent_rules. `headwater generate` writes this file, and `headwater generate --check` holds it. Edit the corpus, not this file."
---

[48 — The served sitemap is derived from the served directory](../../docs/decisions/0048-the-served-sitemap-is-derived-from-the-served-directory.md) (`docs/decisions/0048-the-served-sitemap-is-derived-from-the-served-directory.md`) governs these files. The sitemap a reader gets is derived from the directory that is served, by one walk that both halves call. Nobody types a page list, and the assembled directory is the only place the union exists. No person has accepted that document.

Read that document before you edit these files.
