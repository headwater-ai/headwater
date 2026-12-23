---
paths:
  - '.github/workflows/release.yml'
  - '.github/workflows/engine-windows.yml'
  - 'tools/ci/release-gate.sh'
  - 'tools/ci/release-gate-fixtures.sh'
"headwater:generated": "agent_rules. `headwater generate` writes this file, and `headwater generate --check` holds it. Edit the corpus, not this file."
---

[A release is cut from a commit whose full suite is green on main, and a gate script refuses any other](../../docs/process/decisions/0036-a-release-is-cut-from-a-commit-whose-full-suite-is-green-on-main-and-a-gate-script-refuses-any-other.md) (`docs/process/decisions/0036-a-release-is-cut-from-a-commit-whose-full-suite-is-green-on-main-and-a-gate-script-refuses-any-other.md`) governs these files. release.yml creates a release only when tools/ci/release-gate.sh reads a green push run of CI on main and a green Windows run on the tagged commit. A green branch run does not count. No person has accepted that document.

Read that document before you edit these files.
