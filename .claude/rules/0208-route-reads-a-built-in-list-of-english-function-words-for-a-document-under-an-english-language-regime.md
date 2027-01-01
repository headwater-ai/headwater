---
paths:
  - 'engine/crates/query/src/route.rs'
"headwater:generated": "agent_rules. `headwater generate` writes this file, and `headwater generate --check` holds it. Edit the corpus, not this file."
---

[Route reads a built-in list of English function words for a document under an English language regime](../../docs/decisions/0208-route-reads-a-built-in-list-of-english-function-words-for-a-document-under-an-english-language-regime.md) (`docs/decisions/0208-route-reads-a-built-in-list-of-english-function-words-for-a-document-under-an-english-language-regime.md`) governs these files. A word such as `on` or `where` is never the only reason that `route` offers a document whose kind is under an English tag. The engine holds the closed list. A term count cannot do this, because in a corpus of two documents `on` and `api` have the same counts. The list changes what is offered and never the order. No person has accepted that document.

Read that document before you edit these files.
