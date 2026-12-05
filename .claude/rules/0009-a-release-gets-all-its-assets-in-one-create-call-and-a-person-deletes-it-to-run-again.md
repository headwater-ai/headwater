---
paths:
  - '.github/workflows/release.yml'
  - '.github/workflows/release-taxonomy.yml'
"headwater:generated": "agent_rules. `headwater generate` writes this file, and `headwater generate --check` holds it. Edit the corpus, not this file."
---

[A release gets all its assets in one create call, and a person deletes it to run again](../../docs/process/decisions/0009-a-release-gets-all-its-assets-in-one-create-call-and-a-person-deletes-it-to-run-again.md) (`docs/process/decisions/0009-a-release-gets-all-its-assets-in-one-create-call-and-a-person-deletes-it-to-run-again.md`) governs these files. A release is immutable once gh release create returns, so every asset goes into that one call. A second run refuses, and a person deletes the release to retry. No person has accepted that document.

Read that document before you edit these files.
