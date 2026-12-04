---
paths:
  - 'engine/crates/resolve/src/roots.rs'
"headwater:generated": "agent_rules. `headwater generate` writes this file, and `headwater generate --check` holds it. Edit the corpus, not this file."
---

[125 — A monorepo is one corpus whose declaration lists several roots under one lock](../../docs/decisions/0125-a-monorepo-is-one-corpus-whose-declaration-lists-several-roots-under-one-lock.md) (`docs/decisions/0125-a-monorepo-is-one-corpus-whose-declaration-lists-several-roots-under-one-lock.md`) governs these files. A monorepo with one documentation set per service is one corpus, with one lock and one graph. Its declaration lists the roots under corpus.roots. A link between two roots is an ordinary link, and one claim store keeps identifiers unique. Separate corpora with separate locks still meet only through harvests. No person has accepted that document.

Read that document before you edit these files.
