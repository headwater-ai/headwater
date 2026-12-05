---
paths:
  - 'engine/crates/query/src/mcp.rs'
  - 'engine/crates/query/src/mcp/stale.rs'
"headwater:generated": "agent_rules. `headwater generate` writes this file, and `headwater generate --check` holds it. Edit the corpus, not this file."
---

[123 — A long-lived server answers from a walk it names, says when the tree has left it, and walks again on refresh](../../docs/decisions/0123-a-long-lived-server-answers-from-a-walk-it-names-says-when-the-tree-has-left-it-and-walks-again-on-refresh.md) (`docs/decisions/0123-a-long-lived-server-answers-from-a-walk-it-names-says-when-the-tree-has-left-it-and-walks-again-on-refresh.md`) governs these files. Every answer of a long-lived headwater mcp names its walk. A stale walk that the server can see says so and names refresh. A write or a refresh ends the walk, and not the server. No person has accepted that document.

Read that document before you edit these files.
