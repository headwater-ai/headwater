---
paths:
  - '.github/workflows/release.yml'
  - '.github/workflows/release-taxonomy.yml'
  - '.github/workflows/publish-crates.yml'
"headwater:generated": "agent_rules. `headwater generate` writes this file, and `headwater generate --check` holds it. Edit the corpus, not this file."
---

[The release workflows are separate from CI, one tag value serves both entry points, and fixtures read them statically](../../docs/process/decisions/0012-the-release-workflows-are-separate-from-ci-one-tag-value-serves-both-entry-points-and-fixtures-read-them-statically.md) (`docs/process/decisions/0012-the-release-workflows-are-separate-from-ci-one-tag-value-serves-both-entry-points-and-fixtures-read-them-statically.md`) governs these files. Release workflows are files apart from ci.yml and read the tag from one output of a tag job. No pull request runs them, so fixtures read their text. No person has accepted that document.

Read that document before you edit these files.
