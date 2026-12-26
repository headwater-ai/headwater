---
paths:
  - 'engine/crates/cli/tests/default_language.rs'
  - 'engine/crates/cli/tests/default_agent_rules.rs'
"headwater:generated": "agent_rules. `headwater generate` writes this file, and `headwater generate --check` holds it. Edit the corpus, not this file."
---

[The standard package reads the style of prose and writes agent rule files by default, and an overlay turns each one off](../../docs/decisions/0203-the-standard-package-reads-the-style-of-prose-and-writes-agent-rule-files-by-default-and-an-overlay-turns-each-one-off.md) (`docs/decisions/0203-the-standard-package-reads-the-style-of-prose-and-writes-agent-rule-files-by-default-and-an-overlay-turns-each-one-off.md`) governs these files. `headwater/standard` 6.0.0 binds its `default` language regime on `governed_document` with `controlled: ste-house`, and declares one `agent_rules` entry for each of three tools. One overlay line or block turns each default off, and no payload ships from 5.x. No person has accepted that document.

Read that document before you edit these files.
