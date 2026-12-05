---
paths:
  - 'engine/crates/graph/src/anchors.rs'
  - 'engine/crates/graph/src/edges.rs'
  - 'engine/crates/meta/src/pattern.rs'
  - 'engine/crates/query/src/lib.rs'
  - 'engine/crates/query/src/route.rs'
"headwater:generated": "agent_rules. `headwater generate` writes this file, and `headwater generate --check` holds it. Edit the corpus, not this file."
---

[74 — A code path anchor is a pattern over the tree, and it binds when the pattern matches at least one entry](../../docs/decisions/0074-a-code-path-anchor-is-a-pattern-over-the-tree-and-it-binds-when-the-pattern-matches-at-least-one-entry.md) (`docs/decisions/0074-a-code-path-anchor-is-a-pattern-over-the-tree-and-it-binds-when-the-pattern-matches-at-least-one-entry.md`) governs these files. A `code_path` anchor is a pattern in the shelf language or a list of them, and a bare path matches one entry. An edge binds when every pattern matches at least one entry, and a query matches a path against the patterns.

Read that document before you edit these files.
