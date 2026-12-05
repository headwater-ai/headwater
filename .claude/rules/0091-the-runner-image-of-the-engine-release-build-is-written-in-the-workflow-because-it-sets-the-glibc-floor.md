---
paths:
  - '.github/workflows/release.yml'
  - '.github/workflows/release-taxonomy.yml'
"headwater:generated": "agent_rules. `headwater generate` writes this file, and `headwater generate --check` holds it. Edit the corpus, not this file."
---

[91 — The runner image of the engine release build is written in the workflow because it sets the glibc floor](../../docs/decisions/0091-the-runner-image-of-the-engine-release-build-is-written-in-the-workflow-because-it-sets-the-glibc-floor.md) (`docs/decisions/0091-the-runner-image-of-the-engine-release-build-is-written-in-the-workflow-because-it-sets-the-glibc-floor.md`) governs these files. release.yml names each runner image and never reads CI_RUNNER, because the image sets the glibc floor that README.md states. The build is --locked. No person has accepted that document.

Read that document before you edit these files.
