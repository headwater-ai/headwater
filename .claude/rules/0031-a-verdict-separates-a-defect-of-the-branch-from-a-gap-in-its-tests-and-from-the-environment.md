---
paths:
  - 'tools/run/cases-only-fixtures.sh'
  - 'tools/run/gate-fixtures.sh'
  - 'tools/run/mutants-fixtures.sh'
  - '.claude/agents/hw-verify.md'
  - '.claude/agents/hw-iterate.md'
  - 'tools/run/cases-only.sh'
  - 'tools/run/gate.sh'
  - 'tools/run/mutants.sh'
  - 'tools/run/pr-settled.sh'
  - 'tools/run/pr-settled-fixtures.sh'
  - 'tools/run/ci-wait.sh'
  - 'tools/run/ci-wait-fixtures.sh'
"headwater:generated": "agent_rules. `headwater generate` writes this file, and `headwater generate --check` holds it. Edit the corpus, not this file."
---

[A verdict separates a defect of the branch from a gap in its tests and from the environment](../../docs/process/decisions/0031-a-verdict-separates-a-defect-of-the-branch-from-a-gap-in-its-tests-and-from-the-environment.md) (`docs/process/decisions/0031-a-verdict-separates-a-defect-of-the-branch-from-a-gap-in-its-tests-and-from-the-environment.md`) governs these files. The verifier returns PASS, FAIL or BLOCKED. A surviving mutant with no behavior defect is a PASS with a case to add, and a check that main fails too is BLOCKED. Every veto of a PASS is counted. No person has accepted that document.

Read that document before you edit these files.
