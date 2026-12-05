---
paths:
  - '.github/workflows/ci.yml'
"headwater:generated": "agent_rules. `headwater generate` writes this file, and `headwater generate --check` holds it. Edit the corpus, not this file."
---

[CI concurrency is per ref, and every ref but main cancels a superseded run](../../docs/process/decisions/0017-ci-concurrency-is-per-ref-and-every-ref-but-main-cancels-a-superseded-run.md) (`docs/process/decisions/0017-ci-concurrency-is-per-ref-and-every-ref-but-main-cancels-a-superseded-run.md`) governs these files. A newer push cancels the older run on the same branch or pull request. Runs on main never cancel, because each merge needs its own verdict. No person has accepted that document.

Read that document before you edit these files.
