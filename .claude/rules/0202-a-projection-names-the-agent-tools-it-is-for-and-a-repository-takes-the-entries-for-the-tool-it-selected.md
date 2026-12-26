---
paths:
  - 'engine/crates/resolve/src/tool.rs'
  - 'engine/crates/resolve/tests/tool.rs'
  - 'engine/crates/cli/src/harness_selection.rs'
  - 'engine/crates/cli/tests/harness_projection.rs'
"headwater:generated": "agent_rules. `headwater generate` writes this file, and `headwater generate --check` holds it. Edit the corpus, not this file."
---

[A projection names the agent tools it is for, and a repository takes the entries for the tool it selected](../../docs/decisions/0202-a-projection-names-the-agent-tools-it-is-for-and-a-repository-takes-the-entries-for-the-tool-it-selected.md) (`docs/decisions/0202-a-projection-names-the-agent-tools-it-is-for-and-a-repository-takes-the-entries-for-the-tool-it-selected.md`) governs these files. `harness: [<tool>...]` on an `agent_rules` projection names the tools it is for. A resolve drops each entry that does not name the tool of the `harness:` line, and `unselected` stands for no line. The rule files of a package use `{id}`, with 2048 bytes for one file and 196608 in all. No person has accepted that document.

Read that document before you edit these files.
