---
paths:
  - 'site/_headers'
  - 'tools/site/site-footer.html'
  - 'tools/site/check-site-analytics.py'
  - 'tools/site/site-analytics-fixtures.sh'
"headwater:generated": "agent_rules. `headwater generate` writes this file, and `headwater generate --check` holds it. Edit the corpus, not this file."
---

[The hand-built pages count visits with Google Analytics, and a visitor in the EEA, the United Kingdom or Switzerland gets no cookie](../../docs/decisions/0205-the-hand-built-pages-count-visits-with-google-analytics-and-a-visitor-in-the-eea-the-united-kingdom-or-switzerland-gets-no-cookie.md) (`docs/decisions/0205-the-hand-built-pages-count-visits-with-google-analytics-and-a-visitor-in-the-eea-the-united-kingdom-or-switzerland-gets-no-cookie.md`) governs these files. The owner ruled that Google Analytics stays and must work. Each hand-built page carries one tag, and its content policy admits the tag by a hash and two host names. A visitor in Europe gets no cookie and is not in the reports. The generated half carries no tag. No person has accepted that document.

Read that document before you edit these files.
