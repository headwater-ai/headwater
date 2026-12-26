---
paths:
  - 'tools/site/indexnow.py'
  - 'tools/site/site-indexnow-fixtures.sh'
"headwater:generated": "agent_rules. `headwater generate` writes this file, and `headwater generate --check` holds it. Edit the corpus, not this file."
---

[197 — The sitemap states the date of the last commit to the source of a page, and a deploy tells IndexNow which dates moved](../../docs/decisions/0197-the-sitemap-states-the-date-of-the-last-commit-to-the-source-of-a-page-and-a-deploy-tells-the-indexnow-engines-which-dates-moved.md) (`docs/decisions/0197-the-sitemap-states-the-date-of-the-last-commit-to-the-source-of-a-page-and-a-deploy-tells-the-indexnow-engines-which-dates-moved.md`) governs these files. The assembled sitemap carries a lastmod that git states for the source of each page, and none where git states no true date. After a production deploy, one script sends the URLs whose date moved to the IndexNow engines, with a committed public key file. No person has accepted that document.

Read that document before you edit these files.
