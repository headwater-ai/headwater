---
paths:
  - 'tools/site/refresh-figures.sh'
  - 'tools/site/deploy-site.sh'
  - 'tools/site/check-site-figures.sh'
  - 'tools/site/figures-fixtures.sh'
  - '.github/workflows/deploy-site.yml'
"headwater:generated": "agent_rules. `headwater generate` writes this file, and `headwater generate --check` holds it. Edit the corpus, not this file."
---

[97 — A figure on a hand-built page is measured when the site is published, and the committed page carries none](../../docs/decisions/0097-a-figure-on-a-hand-built-page-is-measured-when-the-site-is-published-and-the-committed-page-carries-none.md) (`docs/decisions/0097-a-figure-on-a-hand-built-page-is-measured-when-the-site-is-published-and-the-committed-page-carries-none.md`) governs these files. The pages under site/ commit every data-figure element empty. A CI job on each push to main measures the figures into the assembled copy and deploys it with wrangler. Two pull requests that add documents merge without a conflict on the pages.

Read that document before you edit these files.
