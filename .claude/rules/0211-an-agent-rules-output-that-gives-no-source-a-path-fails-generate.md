---
paths:
  - 'engine/crates/generate/src/agent_rules.rs'
"headwater:generated": "agent_rules. `headwater generate` writes this file, and `headwater generate --check` holds it. Edit the corpus, not this file."
---

[An agent_rules output that gives no source a path fails generate](../../docs/decisions/0211-an-agent-rules-output-that-gives-no-source-a-path-fails-generate.md) (`docs/decisions/0211-an-agent-rules-output-that-gives-no-source-a-path-fails-generate.md`) governs these files. An agent_rules output that names neither `{name}` nor `{id}`, or that holds `{dir}` in any template but `{dir}/AGENTS.md`, fails `generate` and `generate --check`. The closing sentence names the declaration. Every other projection is still written, and the number of sources does not matter. No person has accepted that document.

Read that document before you edit these files.
