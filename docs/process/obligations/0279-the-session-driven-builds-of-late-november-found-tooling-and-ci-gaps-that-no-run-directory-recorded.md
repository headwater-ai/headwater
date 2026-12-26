---
id: HW-OBL-0279
status: current
status_since: 2026-12-05
summary: "Builds from 2026-11-26 to 2026-12-05 found gaps in the tooling, the CI and the records, and with no run directory none reached a ruling."
last_verified: 2026-12-05
title: "The session-driven builds of late November found tooling and CI gaps that no run directory recorded"
waiting_on: build
provenance:
  warrant: asserted
  drafted_by: claude-opus-5-5
---

# The session-driven builds of late November found tooling and CI gaps that no run directory recorded

## Context

From 2026-11-26 to 2026-12-05, every build ran in a session with no run directory, so no product-owner pass ruled what the builds found. The intake roundup of 2026-12-05 collected those lines and ruled each one. This record holds the lines ruled Record that are about the build order, its tooling, this repository's CI or the process records. [HW-OBL-0277](../../obligations/0277-the-session-driven-builds-of-late-november-left-edges-verification-dates-and-record-text-for-a-person-to-settle.md) holds the lines about the corpus.

The product owner checked these on `main` at `0f1485961`. The title of HW-OBL-0246 still reads "the oracle suite leaves a copy of the tree in /tmp". `engine/crates/probe/src/grade.rs` states the `NN-` arm of the name match in a doc comment alone. A line that names no file or symbol checked is as the build recorded it.

## Obligation

1. **Nothing compares a release pull request with the owner's release ruling.** The changelog of the v0.8.7 release pull request listed #2238 and #2225. The owner's ruling of the release ([comment 7411696159](https://github.com/headwater-ai/headwater/issues/2219#issuecomment-7411696159)) said that #2238 ships in the release after. The parent caught the difference by chance. A release dispatch could carry the ruling's lists of what ships and what waits, word for word, and the release guide could name that check.
2. **An engine test assumes `TMPDIR` is in no git work tree.** `a_change_the_flag_named_reaches_the_verdict_and_not_only_the_parser` in `engine/crates/cli/tests/wiring.rs` reads `0 with a prior version` when `TMPDIR` is inside another work tree, such as `~/.claude`, and nothing states the assumption (#1492).
3. **`sh tools/probe/probe-oracle-fixtures.sh --cargo` failed 10 of 214 cases on the #1471 branch.** In none of them did the branch change a file that the case reads. The reference patches of `r2-paragraph-limit`, `r2-check-counts` and `r2-numbered-heading` fail to apply. The reference changes of `r3-index`, `r3-lifecycle` and `r3-pattern-module` exit 101. The `language.rs` hunk failed on `main` at `01b482225` too, and the rest were not run on `main`.
4. **CI runs `tools/probe/probe-record-fixtures.sh` with `TMPDIR` unset.** The two confinement cases that read the session's root, and the case for a workspace under `/tmp`, are red only off `/tmp`. So a mutant that undoes the fix of slice E of #2164 passes CI. Since 2026-12-22 CI does not run the suite. `tools/probe/grader-check.sh` runs it before a paid run, with the `TMPDIR` of the caller.
5. **HW-OBL-0246 says what slice A of #2164 made false.** Its title and its heading say in the present tense that the oracle suite leaves a copy of the tree in `/tmp`. Its first item names `oracle-fixtures.sh` as the only discharge. It does not name `tools/repo/scratch-cleanup-fixtures.sh`, which now holds the trap for every script that `pre-pr.sh` or a workflow runs. Its `governs` names only that suite, and its prose makes claims about the three probe scripts. HW-OBL-0145 says the CI job carries 55 steps, and slice C added one more. Nobody has checked whether the drift judge of HW-OBL-0252 covers the new suite in both `ci.yml` and `tools/run/pre-pr.sh`.
6. **HW-OBL-0252 may be closed or narrowed.** The pull request for #1489 re-pinned the nine `governs` edges of HW-PD-0013 to HW-PD-0020 and of the two-triggers evaluation, which the record names. HW-SPEC-orchestration-architecture still warns `relation.target.suspect` on `hw-build.md`, `next-run.md`, `hw-queue.md` and `hw-adjudicate.md` (#2162). HW-PD-0007 and HW-PD-0013 to HW-PD-0021 went suspect on the citation-only edits of #2137. A person re-reads each warning that remains and stamps it again.
7. **No CI job runs `taxonomy publish --check` over the second package**, `headwater/decision-records` (#2199, PR #2233). The verify of that pull request left one mutant advisory: the level of `lock.current` is not held.
8. **No check reads the PowerShell blocks of the install route** (#1601, PR #2234). Three advisory mutants survived: the ARM target in the `install.sh` of the `headwater-check` action, the Windows `runs-on`, and the list of cmdlets against `adopter_interface.py`.
9. **The `NN-` arm of the name match in the probe grader is stated in a code comment alone.** `docs/subsystems/measurement.md` does not state it, and no decision says whether it stays after the old transcripts are regraded (#2137).
10. **`tools/probe/leak.py` reads every rule under `.claude/rules/` that has `paths:` as always loaded.** Once agent rules are a measured treatment, that count is too high. `.headwater/probe.yml` keeps `.claude/rules` under `instrument`, so no arm of a campaign holds the agent rules. Nobody has asked whether they should be a measured layer (#2198).

## Discharge

Each item discharges when the change it names merges. It also discharges when a ruling says that it stays as it is, and this record quotes the ruling. The record discharges when all ten have discharged.
