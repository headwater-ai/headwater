---
paths:
  - 'tools/site/export-site-src.sh'
  - 'mkdocs/hooks/published_indexes.py'
  - 'tools/site/build-site.sh'
"headwater:generated": "agent_rules. `headwater generate` writes this file, and `headwater generate --check` holds it. Edit the corpus, not this file."
---

[154 — A list with one row for each document is not stored where documents take consecutive numbers](../../docs/decisions/0154-a-list-with-one-row-for-each-document-is-not-stored-where-documents-take-consecutive-numbers.md) (`docs/decisions/0154-a-list-with-one-row-for-each-document-is-not-stored-where-documents-take-consecutive-numbers.md`) governs these files. Two pull requests that each add the next number of a shelf conflict on a stored list of its documents. The merge queue then ejects the second. Such a list is computed where it is read. The census and graph records read frozen fixture trees, and `corpus.json` and the lock record stay stored. No person has accepted that document.

Read that document before you edit these files.
