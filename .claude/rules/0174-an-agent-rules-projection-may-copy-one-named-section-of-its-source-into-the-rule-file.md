---
paths:
  - 'engine/crates/generate/src/agent_rules.rs'
"headwater:generated": "agent_rules. `headwater generate` writes this file, and `headwater generate --check` holds it. Edit the corpus, not this file."
---

[An agent_rules projection may copy one named section of its source into the rule file](../../docs/decisions/0174-an-agent-rules-projection-may-copy-one-named-section-of-its-source-into-the-rule-file.md) (`docs/decisions/0174-an-agent-rules-projection-may-copy-one-named-section-of-its-source-into-the-rule-file.md`) governs these files. An agent_rules projection that states `copy_section` copies the section of each source under that heading after the pointer, verbatim but with LF line ends and with no reference definition. The copy counts against the budget. Relative links resolve from the rule file. A source with no such section gets the pointer and a report line. The {dir}/AGENTS.md form refuses the member. No person has accepted that document.

Read that document before you edit these files.
