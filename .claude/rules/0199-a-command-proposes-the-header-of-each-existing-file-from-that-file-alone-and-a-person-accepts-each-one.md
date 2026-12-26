---
paths:
  - 'engine/crates/scaffold/src/headers.rs'
  - 'engine/crates/cli/src/headers.rs'
"headwater:generated": "agent_rules. `headwater generate` writes this file, and `headwater generate --check` holds it. Edit the corpus, not this file."
---

[A command proposes the header of each existing file, from that file alone, and a person accepts each one](../../docs/decisions/0199-a-command-proposes-the-header-of-each-existing-file-from-that-file-alone-and-a-person-accepts-each-one.md) (`docs/decisions/0199-a-command-proposes-the-header-of-each-existing-file-from-that-file-alone-and-a-person-accepts-each-one.md`) governs these files. `headwater infer --headers` writes front matter into pages that have none, from the text and the name of each file alone. Each line is marked as proposed. No date comes from git, and no command writes `last_verified` or `accepted_by`. No person has accepted that document.

Read that document before you edit these files.
