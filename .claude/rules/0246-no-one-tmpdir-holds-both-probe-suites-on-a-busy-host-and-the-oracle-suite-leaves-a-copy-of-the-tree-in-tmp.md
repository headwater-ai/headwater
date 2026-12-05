---
paths:
  - 'tools/repo/scratch-cleanup-fixtures.sh'
"headwater:generated": "agent_rules. `headwater generate` writes this file, and `headwater generate --check` holds it. Edit the corpus, not this file."
---

[No one TMPDIR holds both probe suites on a busy host, and the oracle suite leaves a copy of the tree in /tmp](../../docs/process/obligations/0246-no-one-tmpdir-holds-both-probe-suites-on-a-busy-host-and-the-oracle-suite-leaves-a-copy-of-the-tree-in-tmp.md) (`docs/process/obligations/0246-no-one-tmpdir-holds-both-probe-suites-on-a-busy-host-and-the-oracle-suite-leaves-a-copy-of-the-tree-in-tmp.md`) governs these files. The oracle suite left a copy of the tree in /tmp, and three recorder cases failed when TMPDIR was off /tmp. #2164 discharged the first two items, so both suites now pass on /tmp and off it. The shared runner shares one small /tmp. No person has accepted that document.

Read that document before you edit these files.
