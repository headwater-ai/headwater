---
paths:
  - 'tools/probe/arms/hooks/.claude/settings.json'
  - '.headwater/probe.yml'
  - 'tools/probe/oracles/**'
  - 'tools/probe/oracle-fixtures.sh'
  - 'tools/probe/oracle-args/**'
  - 'tools/probe/oracle-cases/**'
  - 'tools/probe/probe-oracle-fixtures.sh'
  - 'tools/probe/grader-check.sh'
  - 'tools/probe/grader-check-fixtures.sh'
  - 'tools/probe/campaign-fixtures.sh'
  - 'tools/probe/ablate.sh'
  - 'tools/probe/additive-campaign.spec'
  - 'tools/probe/additive-screening.spec'
  - 'tools/probe/try.sh'
  - 'tools/probe/additive-launch.env'
  - 'tools/probe/declared.py'
  - 'tools/probe/usage.py'
  - 'tools/probe/additive-dry-run.sh'
  - 'tools/probe/leak.py'
  - 'tools/probe/seal.sh'
  - 'tools/probe/try-fixtures.sh'
  - 'tools/probe/probe-record-fixtures.sh'
  - 'tools/probe/phrasing.sh'
  - 'tools/probe/campaign.sh'
  - 'tools/probe/plan-memo.sh'
"headwater:generated": "agent_rules. `headwater generate` writes this file, and `headwater generate --check` holds it. Edit the corpus, not this file."
---

[112 — The additive campaign measures eleven actions by five layers in seven scenarios](../../docs/decisions/0112-the-additive-campaign-measures-eleven-actions-by-five-layers-in-seven-scenarios.md) (`docs/decisions/0112-the-additive-campaign-measures-eleven-actions-by-five-layers-in-seven-scenarios.md`) governs these files. The 0.07 campaign grades 11 canonical actions against 5 layers in 7 scenarios over 44 probes. Phase A tunes each layer pooled over the tuning probes, with a 22-session screen and a 145-session confirmation. Phase B reports held-out numbers per action. This record also keeps the probe shape, the verdict rule and the fixed model. No person has accepted that document.

Read that document before you edit these files.
