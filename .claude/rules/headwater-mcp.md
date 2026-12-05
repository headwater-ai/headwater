---
paths:
  - 'engine/crates/cli/src/lib.rs'
  - 'engine/crates/cli/src/main.rs'
  - 'engine/crates/query/src/mcp.rs'
  - 'engine/crates/query/src/mcp/stale.rs'
  - 'engine/crates/query/src/lib.rs'
  - 'engine/crates/query/src/kinds.rs'
  - 'engine/crates/census/src/walk.rs'
"headwater:generated": "agent_rules. `headwater generate` writes this file, and `headwater generate --check` holds it. Edit the corpus, not this file."
---

[headwater mcp](../../docs/interfaces/headwater-mcp.md) (`docs/interfaces/headwater-mcp.md`) governs these files. How the stdio MCP server exposes read tools and optional writes, names its walk in every read answer, and replaces a stale walk on refresh.

Read that document before you edit these files.
