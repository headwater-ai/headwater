---
paths:
  - 'tools/site/review-site.py'
  - 'tools/site/site-review-fixtures.sh'
  - 'tools/site/site-figures-fixtures.sh'
  - 'tools/site/fixtures/survey-sample/**'
"headwater:generated": "agent_rules. `headwater generate` writes this file, and `headwater generate --check` holds it. Edit the corpus, not this file."
---

[110 — A headless review of the nine hand-built pages joins CI, and the review of the generated half stays a run by hand](../../docs/decisions/0110-a-headless-review-of-the-nine-hand-built-pages-joins-ci-and-the-review-of-the-generated-half-stays-a-run-by-hand.md) (`docs/decisions/0110-a-headless-review-of-the-nine-hand-built-pages-joins-ci-and-the-review-of-the-generated-half-stays-a-run-by-hand.md`) governs these files. CI reads each hand-built page at 390 and 1280 pixels wide, and nine pages took 2.4 seconds. The same reading over 623 generated pages flags 81 for one table defect, so it stays a run by hand until that defect is fixed. No person has accepted that document.

Read that document before you edit these files.
