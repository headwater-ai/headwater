---
paths:
  - '.github/workflows/ci.yml'
  - 'tools/ci/verdict.sh'
  - 'tools/ci/verdict-fixtures.sh'
  - 'tools/ci/verdict-wait.sh'
"headwater:generated": "agent_rules. `headwater generate` writes this file, and `headwater generate --check` holds it. Edit the corpus, not this file."
---

[The required check headwater check (advisory) is a verdict over the jobs that hold its steps, and one engine binary of the run serves them](../../docs/process/decisions/0037-the-required-check-headwater-check-advisory-is-a-verdict-over-the-jobs-that-hold-its-steps-and-one-engine-binary-of-the-run-serves-them.md) (`docs/process/decisions/0037-the-required-check-headwater-check-advisory-is-a-verdict-over-the-jobs-that-hold-its-steps-and-one-engine-binary-of-the-run-serves-them.md`) governs these files. The verdict job carries the required name headwater check (advisory), starts with the run so that its check run is pending, and is green only when build, headwater and site each ended in success. The build job alone can use the pool, and the other two download its binary on hosted runners. No person has accepted that document.

Read that document before you edit these files.
