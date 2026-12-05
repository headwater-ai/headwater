---
paths:
  - '.github/workflows/release-taxonomy.yml'
"headwater:generated": "agent_rules. `headwater generate` writes this file, and `headwater generate --check` holds it. Edit the corpus, not this file."
---

[89 — A taxonomy release publishes the source at the tagged commit and never ships the vendored copy](../../docs/decisions/0089-a-taxonomy-release-publishes-the-source-at-the-tagged-commit-and-never-ships-the-vendored-copy.md) (`docs/decisions/0089-a-taxonomy-release-publishes-the-source-at-the-tagged-commit-and-never-ships-the-vendored-copy.md`) governs these files. The taxonomy release runs taxonomy publish on taxonomy-source/ at the tag and never zips .headwater/packages/, so the artifact and the tag make one claim. No person has accepted that document.

Read that document before you edit these files.
