---
paths:
  - '/README.md'
  - 'tools/headwater-bootstrap.sh'
"headwater:generated": "agent_rules. `headwater generate` writes this file, and `headwater generate --check` holds it. Edit the corpus, not this file."
---

[72 — The binary is the only interface an adopter must run, and every integration point outside it is declared](../../docs/decisions/0072-the-binary-is-the-only-interface-an-adopter-must-run-and-every-integration-point-outside-it-is-declared.md) (`docs/decisions/0072-the-binary-is-the-only-interface-an-adopter-must-run-and-every-integration-point-outside-it-is-declared.md`) governs these files. An adopter reaches the whole governed loop through the binary. Two integration points sit outside it and the list is closed against growth. Git plumbing meets the necessity test, and so does the opt-in fetch of the first engine, which #3016 builds. A network fetch left the list under HW-DR-0075, and a verb writes the change manifest. No person has accepted that document.

Read that document before you edit these files.
