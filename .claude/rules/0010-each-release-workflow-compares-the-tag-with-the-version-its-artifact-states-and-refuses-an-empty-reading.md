---
paths:
  - '.github/workflows/release.yml'
  - '.github/workflows/release-taxonomy.yml'
  - '.github/workflows/publish-crates.yml'
"headwater:generated": "agent_rules. `headwater generate` writes this file, and `headwater generate --check` holds it. Edit the corpus, not this file."
---

[Each release workflow compares the tag with the version its artifact states and refuses an empty reading](../../docs/process/decisions/0010-each-release-workflow-compares-the-tag-with-the-version-its-artifact-states-and-refuses-an-empty-reading.md) (`docs/process/decisions/0010-each-release-workflow-compares-the-tag-with-the-version-its-artifact-states-and-refuses-an-empty-reading.md`) governs these files. Each release workflow refuses a tag whose version differs from its artifact. It reads under pipefail and refuses an empty reading, because the default shell passed every tag. No person has accepted that document.

Read that document before you edit these files.
