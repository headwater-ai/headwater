---
paths:
  - 'engine/crates/generate/src/agent_rules.rs'
"headwater:generated": "agent_rules. `headwater generate` writes this file, and `headwater generate --check` holds it. Edit the corpus, not this file."
---

[An agent_rules output names each source by its stem, folder or identifier, and a source with no path of its own fails generate](../../docs/decisions/0171-an-agent-rules-output-names-each-source-by-its-stem-folder-or-identifier-and-a-source-with-no-path-of-its-own-fails-generate.md) (`docs/decisions/0171-an-agent-rules-output-names-each-source-by-its-stem-folder-or-identifier-and-a-source-with-no-path-of-its-own-fails-generate.md`) governs these files. An agent_rules output names a source by `{name}`, `{folder}` and `{id}`. Validate refuses every other placeholder. A source that the template cannot give a path of its own gets no file, and `generate` and `generate --check` exit 1 and name it. A budget prune, a Claude Code pattern with a brace and the root of an AGENTS.md stay report lines No person has accepted that document.

Read that document before you edit these files.
