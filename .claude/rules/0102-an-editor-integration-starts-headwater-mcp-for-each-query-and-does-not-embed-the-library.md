---
paths:
  - 'integrations/vscode/client.js'
  - 'integrations/vscode/extension.js'
  - 'integrations/vscode/relay.js'
  - 'integrations/jetbrains/src/main/java/ai/headwater/jetbrains/Client.java'
"headwater:generated": "agent_rules. `headwater generate` writes this file, and `headwater generate --check` holds it. Edit the corpus, not this file."
---

[102 — An editor integration starts headwater mcp for each query and does not embed the library](../../docs/decisions/0102-an-editor-integration-starts-headwater-mcp-for-each-query-and-does-not-embed-the-library.md) (`docs/decisions/0102-an-editor-integration-starts-headwater-mcp-for-each-query-and-does-not-embed-the-library.md`) governs these files. An editor plugin is a client of headwater mcp: it starts the server for each query, sends one read request and stops it. The library stays embeddable, but no editor host embeds it. No person has accepted that document.

Read that document before you edit these files.
