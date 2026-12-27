---
paths:
  - 'engine/crates/query/src/lifecycle.rs'
"headwater:generated": "agent_rules. `headwater generate` writes this file, and `headwater generate --check` holds it. Edit the corpus, not this file."
---

[Every answer an agent reads marks a document that is not in force and names what replaced it](../../docs/decisions/0198-every-answer-an-agent-reads-marks-a-document-that-is-not-in-force-and-names-what-replaced-it.md) (`docs/decisions/0198-every-answer-an-agent-reads-marks-a-document-that-is-not-in-force-and-names-what-replaced-it.md`) governs these files. `route`, `explain`, the hooks and the MCP tools always list a superseded, deprecated or draft document. One bracket gives its state and its replacement. A generated rule file for a replaced document drops the old summary and sends the agent to the replacement. Where no replacement in force is named, the file says so. No person has accepted that document.

Read that document before you edit these files.
