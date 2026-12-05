---
paths:
  - 'tools/measure/sibling-corpus.sh'
  - 'tools/measure/sibling-corpus-fixtures.sh'
  - 'engine/crates/api/src/live.rs'
  - 'engine/crates/check/src/harvest_live.rs'
  - 'engine/crates/api/src/corpora.rs'
  - 'engine/crates/check/src/corpora.rs'
"headwater:generated": "agent_rules. `headwater generate` writes this file, and `headwater generate --check` holds it. Edit the corpus, not this file."
---

[127 — A harvests entry reads a corpus in the same repository live, and every corpus in a repository is checked for an identifier clash](../../docs/decisions/0127-a-harvests-entry-reads-a-corpus-in-the-same-repository-live-and-every-corpus-in-a-repository-is-checked-for-an-identifier-clash.md) (`docs/decisions/0127-a-harvests-entry-reads-a-corpus-in-the-same-repository-live-and-every-corpus-in-a-repository-is-checked-for-an-identifier-clash.md`) governs these files. A harvests entry can name a corpus in the same repository and one of its exports. The engine reads that corpus live, with no committed file and no digest. One relation can point into several live sources, and the identifier picks the source. Every corpus under the git top level is compared for an identifier clash, which is an error. No derived export is stored. No person has accepted that document.

Read that document before you edit these files.
