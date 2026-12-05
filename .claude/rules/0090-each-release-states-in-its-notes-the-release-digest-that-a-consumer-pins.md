---
paths:
  - '.github/workflows/release.yml'
  - '.github/workflows/release-taxonomy.yml'
"headwater:generated": "agent_rules. `headwater generate` writes this file, and `headwater generate --check` holds it. Edit the corpus, not this file."
---

[90 — Each release states in its notes the release digest that a consumer pins](../../docs/decisions/0090-each-release-states-in-its-notes-the-release-digest-that-a-consumer-pins.md) (`docs/decisions/0090-each-release-states-in-its-notes-the-release-digest-that-a-consumer-pins.md`) governs these files. An engine release and a taxonomy release each print the headwater/standard release.digest in their notes, so an adopter pins it from the tag they downloaded. No person has accepted that document.

Read that document before you edit these files.
