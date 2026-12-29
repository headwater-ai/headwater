---
id: HW-OBL-0290
status: current
status_since: 2026-12-26
summary: "Eighty-three intake items of run 20261223-0201 about the build order, its tooling and this repository's CI. None names an outside reader. Each names the file and the symbol to read."
last_verified: 2026-12-26
title: "The runs of 2026-12-18 to 2026-12-26 found run-tooling, CI and build-order record gaps that no outside reader meets"
waiting_on: build
provenance:
  warrant: asserted
  drafted_by: claude-opus-5-6
---

# The runs of 2026-12-18 to 2026-12-26 found run-tooling, CI and build-order record gaps that no outside reader meets

## Context

The product owner ruled the intake lines of run `20261223-0201` between 2026-12-22 and 2026-12-26. Lines carried from run `20261214-2328s1` are among them. The items below name the build order, its tooling, its records or the CI of this repository, and none names a reader outside it. [HW-OBL-0287](0287-the-builds-of-2026-12-17-and-2026-12-18-found-run-tooling-ci-and-release-guide-gaps-that-no-outside-reader-meets.md) is the same kind of list for the days before.

Each item was checked on `main` when its line was ruled, by the file and the symbol that it names. The product owner read the quoted sentences again on 2026-12-26, on `main` at `d44763638`, and marked each item that a later change had settled. That reading did not run a mutant, a timing or a race again. The intake cites the numbers of this list, so a settled item keeps its number. A finding whose remedy is one line of a run file is not here: the end-of-run pull request applies it.

## Obligation

1. **`tools/run/pre-pr.sh` runs neither `cargo doc` nor `mkdocs build --strict`.** A broken link in a doc comment (PR #2541) and a link out of `docs/` (PR #2542) passed `PRE-PR: ok` and failed in CI.
2. **A stale engine in the main checkout turned the strict review off, and no agent was told (#2373).** The review hook used the engine of the main checkout, which stood at 0.9.0 from 2026-12-14 to 2026-12-22. The reason reached the person alone. This replaces the guess on the cause in HW-OBL-0287 item 2.
3. **`sh .claude/agents/fixtures.sh` gives 139 of 140 in a checkout with nested worktrees.** The failing case is "every cited ruling is on the graph". The likely cause is that it also reads `.claude/worktrees/`, and nobody proved it.
4. **The cargo pool gives a wrong binary and can fill its volume (#2352).** A test run that does not build the command line leaves the `headwater` of another tree at `engine/target/debug/`. On 2026-12-22 three builds filled `/mnt/build`, and the prune of `tools/hw-cargo` freed nothing.
5. **A stopped `tools/run/pre-pr.sh` leaves its children running (#2350, #2306).** One left child rewrote two fixture files from an older engine.
6. **`tools/probe/campaign.sh` waits with no end on an empty lock (#2575).** `slice/lock` exists and holds no process number, so its holder never counts as gone. A full `/tmp` is the inferred cause. `campaign-fixtures.sh` also fails when a tracked file changes in its run, and does not say that the run is void (#1648).
7. **Records that name a deleted hook path.** HW-OBL-0224, HW-OBL-0225, HW-OBL-0233 and HW-OBL-0240 name scripts under `.claude/hooks/` that moved to `engine/crates/cli/harness/hooks/` (#1648). HW-DR-0092 reads suspect on `tools/cite/check-citations-fixtures.sh`, and HW-PD-0007 and HW-PD-0021 on `.claude/hooks/wait.sh`.
8. **`run-dir.sh rulings` marks a question answered by its issue number alone.** An older `OWNER` line on the same issue counts as the answer. Three questions on #1648 and #2576 read "answered: yes" from a line that answers none of them. Only a line dated on or after the question can answer it. Settled on 2026-12-27 by the pull request that discharged [HW-OBL-0255](0255-a-ruling-block-reads-as-answered-when-any-owner-line-of-any-date-names-its-issue.md).
9. **A stage that ends its turn on a background job wakes the parent (#2551, #2630).** The harness tells the parent of the run as well as the stage above. Each wake costs a read of the whole context of the parent. HW-PD-0021 names no remedy for a long job of a builder.
10. **`tools/run/mutants.sh` stops at 1,500 s with most mutants unread (#2437, #2535).** It read 15 of 47 and 7 of 15. `HW_MUTANTS_CAP` is a ceiling, so a person sets it.
11. **`tools/run/supervise.sh` starts its count of sessions again at 1 (#1275).** Later sessions append to `session-1.jsonl`, so `run-census.sh --context` counts too few. The first interactive session of a run is outside the loop and outside its context limit.
12. **Three texts say that "a call" passes the threshold, where it is a call of the parent (#1275).** They are in the orchestration architecture, HW-PD-0035 and `DEVELOPING.md`. HW-PD-0023 declares no edge to `tools/run/run-census.sh`, and nothing governs `run-census-fixtures.sh`.
13. **A commit on `main` can have no CI run (#2630).** The `concurrency` group of `.github/workflows/ci.yml` is per branch, so a newer push replaces a waiting run. HW-PD-0017 says that runs on `main` never cancel. On 2026-12-26 no commit after `2f77055f6` had a green verdict, because run 51816003850 waited for a runner that was gone. The release gate refuses each such commit.
14. **An integrator's report repeated its `LEFT:` line nine times (#2630).** It printed the line once for each attempt of its wait.
15. **HW-PD-0032 says that a live issue holds one verify target "in the pool"**, which is false when `HW_CARGO_POOL_RESERVED` is set (#2638). HW-PD-0031 and HW-PD-0032 read suspect.
16. **Two time limits include the wait for a reserved slot (#2638).** They are `timeout "$cap"` in `tools/run/mutants.sh` and the 600,000 ms for the engine build in `.claude/agents/hw-verify.md`.
17. **An issue that `accept` finds held can lose its place (#2528).** #1607, accepted later, claimed the path that #2528 waited for.
18. **`pre-pr.sh --only` refuses three suites that its header lists as not run (#2630).** They are `tools/engine/color-fixtures.sh`, `tools/site/figures-fixtures.sh` and `.githooks/fixtures.sh`.
19. **HW-PD-0029 says that a slot stays busy for about 43 minutes.** The median of 30 runs to 2026-12-23 was 2,317 s (#2630).
20. **A `PASS` can rest on no engine test (#2630).** `.claude/agents/hw-verify.md` says that CI runs the suite, clippy and the format check. A branch that names no engine path gets a green `Engine tests` with none of them.
21. **HW-PD-0036 states what `tools/ci/merge-gate.sh` does and declares no edge to it** (#2630).
22. **`tools/site/refresh-figures.sh` refuses a binary older than any engine source (#1763).** An edit to one comment turns 13 of 29 cases of `figures-fixtures.sh` red until a rebuild.
23. **Some `sed` lines in the tutorial cases of `tools/repo/readme-fixtures.sh` have no guard (#2621).** A `sed` whose pattern is absent changes nothing, and the case still runs.
24. **The start of `sccache` timed out twice on the self-hosted runner (#1607).** Each time cost about 40 minutes. One retry, or a longer `SCCACHE_STARTUP_TIMEOUT`, is a remedy to weigh.
25. **No gate ties the sentence on fixed dates in the tutorial to the dates in its blocks** (#2621). `.claude/tutorial/drive.py` can refuse a day that is not `STATED_DATE`.
26. **HW-PD-0015 reads suspect on `.github/workflows/ci.yml`** (#2637). Item 45 holds the whole list.
27. **`fixture_readme_readers` in `tools/repo/library-index-fixtures.sh` finds a reader by three strings (#2630).** A script that holds the strings for another reason fails the suite.
28. **The comment of the library index step in `ci.yml` says that the suite holds "none of the prose"**, and case group 7 reads prose (#2653).
29. **`pre-pr.sh` can fail its merge step with no conflict (#1275).** The commit gate runs the engine from before the merge when `main` brings a new emitter set. It happened once, and nobody reproduced it.
30. **`mutants.sh` runs each test target of `headwater-cli` for each mutant (#2612, #2661).** One mutant takes about 70 s. A filter on the target is the other remedy for item 10.
31. **`tools/ci/probe-gate.sh` matches paths with no `LC_ALL=C` (#2630).** A path that is not valid UTF-8 can pass unseen. `merge-gate.sh` had the same defect and has its repair.
32. **The evaluation of the build order as a system of agents is `asserted`.** HW-PD-0021 and HW-PD-0022 trace to it and read `warrant.evidence.unsupported` until the owner reads it (#1483). HW-PD-0022 is superseded since 2026-12-30, and it traces to nothing. HW-PD-0034 traces to the evaluation in its place.
33. **No case holds `status=0` after a suite in `ci.yml` (#2630).** The mutant is in the verify report of PR #2647.
34. **HW-OBL-0225 names `hw_engine` in `.claude/hooks/lib.sh`**, which is not on the tree (#1483).
35. **HW-OBL-0224 and HW-OBL-0227 keep `last_verified: 2026-10-13`** beside later items, and the orchestration architecture reads suspect on `.claude/agents/fixtures.sh` (#1483).
36. **HW-OBL-0209 is discharged on a fixture that now reads a marker and not the words (#1483).** The owner rules whether it opens again.
37. **`docs/process/how-to/cut-a-release.md` reads suspect** on `engine/Cargo.toml` and `engine/crates/cli/tests/publish_order.rs` (#2640, #2654).
38. **HW-PD-0012 says that its fixtures are the only run that the release files get between two releases.** `tools/ci/release-gate-fixtures.sh` reads all three workflows since #2640.
39. **The amendment of 2026-12-23 in HW-PD-0012 names a hand run of `release.yml` alone.** A hand run of the other two workflows meets the gate too (#2640).
40. **Records on the release workflows need a new reading (#2640).** HW-PD-0010, HW-PD-0011, HW-PD-0012 and HW-DR-0088 read suspect on 2026-12-26. HW-PD-0009, HW-DR-0090 and HW-DR-0091 no longer do.
41. **The header of `.github/workflows/yank-crates.yml` says 23 crates**, and `publish-crates.yml` lists 28 (#2640).
42. **`.codex/hooks.json` and `.github/hooks/hooks.json` hold no `SessionStart` entry, and nothing compares them with `.claude/settings.json`** (#2613).
43. **A debug binary was replaced by an older build in one builder's tree on 2026-12-24 (#2661).** It is one observation of the effect in item 4.
44. **A bless with no filter can race (#2637).** `printed.rs` can write a lock again while `engine_requirement.rs` copies the same tree. `pre-pr.sh --full` blesses with no filter.
45. **Records that read suspect on `.github/workflows/ci.yml`.** They are HW-PD-0013 to HW-PD-0017, HW-PD-0019, HW-PD-0029, HW-PD-0037 and the evaluation of two triggers (#2637, #1607).
46. **Four mutants of the release gate survive (#2640).** They are a `defaults.run.shell` on `gate`, a second job that reads the token in lower case, a second job with `secrets: inherit`, and `repository:` on the checkout of the publisher.
47. **Settled.** The changelog entry of v0.18.0 names the three verbs (#2654).
48. **The comment above `hw_no_engine_line` in `.claude/hooks/lib.local.sh` names two hooks that print the line.** The entry on `SessionStart` prints it too (#2613).
49. **`probe-oracle-fixtures.sh --cargo` fails 13 of 214 cases (#2637).** Patches of seven `cli` oracles no longer apply. It must be settled before a paid probe run reads a `cli` oracle.
50. **`test_target_judge` accepts a file that the compiler does not read (#2637).** The case is a `#[path]` line above `mod`. No root of the tree has it. Two mutants of the judge survive case 12 of `tools/engine/build-declaration-fixtures.sh`.
51. **A bless of the adapter fixtures races with a reader.** `engine/crates/adapter/tests/fixtures.rs` writes `fixture.json` while `interface_page.rs` reads it. It failed once, at the release of v0.18.0.
52. **Step 5 of the engine release in `cut-a-release.md` omits `.headwater/taxonomy.yml`**, which step 1 requires on a minor version.
53. **`tools/taxonomy/n8n-fixtures.sh` moves totals under a bless and leaves the prose beside them (#2632).** The totals of the n8n worked example are correct today, and the next bless can part them from the text.
54. **Nobody knows what moves the wait of an integrator to the background.** The definitions forbid it, and it happened on PR #2635 and PR #2679. It needs a measurement.
55. **`tools/run/copilot-dispatch.sh` records confirmations on copilot-cli 1.0.83**, and the host runs a later version with another last event (#2691).
56. **No case fails when one of the five tag lines of `wire-headwater-check-into-your-own-workflow.md` names the old release (#2654).** The next release moves these lines.
57. **A cancelled job of `install-routes.yml` does not start the `report` job (#2654).** The outage of 2026-12-22 is over. The gap in the report stays.
58. **`pre-pr.sh` merges `origin/main` before each push (#2557).** So a push that adds cases alone cannot stay such a push when `main` moved, and a full verify follows. Settled on 2026-12-27: `.claude/agents/hw-build.md` has a builder run it with `--only` and without the step `merge` before such a push.
59. **`run-dir.sh integrate footprint=` does not narrow the claim that `accept` recorded (#2557).** The claims of a dead loop hold other issues until somebody releases them by hand.
60. **`hw_local_review` in `.claude/hooks/lib.local.sh` replaces the whole review moment (#2652).** So this repository never sees the advisory that an adopter gets.
61. **`mutants.sh` left 16 of 52 mutants of #2692 unread**, in the functions that the change touched most. Items 10 and 30 hold the cause.
62. **`run-dir.sh resume` does not read the state of an issue (#2557).** It printed work for an issue that was closed.
63. **A test of the report width fails when a CI job crosses midnight UTC (#2691).** `the_width_a_caller_asks_for_lays_the_report_out_and_is_held_to_the_band` in `engine/crates/cli/tests/width.rs` compares reports of separate runs, and each prints the date.
64. **HW-PD-0013, HW-PD-0015 and HW-PD-0016 describe the jobs of `ci.yml` from before #2680.** Each needs a dated amendment that points at HW-PD-0037. HW-PD-0015 reads suspect on `tools/ci/merge-gate-fixtures.sh`.
65. **HW-OBL-0145 says that the job `headwater` carries the name `headwater check (advisory)`.** The job `verdict` carries it since #2680. The record is `accepted`, so a person edits it.
66. **The evaluation of two triggers counts two jobs, and says that each condition opens with `!cancelled()`.** Six jobs exist, and `verdict` opens with `always()` (#2680).
67. **Comments in three workflows name the `headwater` job for what `build` or `site` does (#2680).** They are in `deploy-site.yml`, `preview-site.yml` and `integrations-jetbrains.yml`.
68. **The hosted `headwater` job restores no cargo registry, and three of its suites download it (#2680).** Nobody measured what a cache of the registry saves.
69. **HW-PD-0037 names `tools/ci/merge-gate-fixtures.sh` and declares no edge to it** (#2680).
70. **`docs/process/explanations/where-a-ci-job-runs.md` keeps `last_verified: 2026-12-16`** after #2680 edited it.
71. **Two decision records describe a release workflow wrongly (#1607).** HW-PD-0010 says that `release-taxonomy.yml` reads the version from the release record, and it reads `package.yml`. HW-PD-0012 says that each later job reads the output of the `tag` job, and `deploy-site` and `readme-apt` do not.
72. **The disk floor reads the volume of the cargo pool alone.** On 2026-12-25 the volume of the worktrees had 975 MB free, with 216 worktrees. No stage may retire one, so the parent removed 100 by hand.
73. **`tools/run/cases-only.sh` passes a change to a file by its name (#2680).** The rules that refuse a `ci.yml` are the program `wiring_py` inside `tools/ci/merge-gate-fixtures.sh`. So a change to a gate can reach a `PASS` with no verify.
74. **Texts of `ci.yml` are behind two changes.** Two comments say that the digest and the `taxonomy vendor` command come from the front page, and they come from the tutorial (#2620). The step "The merge gate decides whether four suites run before the merge" leaves out the path outputs (#2714).
75. **HW-PD-0029 and HW-PD-0037 read suspect on `ci.yml`**, and HW-PD-0037 on `tools/ci/verdict-fixtures.sh` (#1607).
76. **No tool names a failed run that no rule requires (#2719).** The Windows run of PR #2728 failed seconds before the merge, and `main` went red. Neither `integrate.sh ready` nor the report of the integrator names such a run.
77. **The step "A pooled cargo slot links each worktree's own crates" of `ci.yml` also holds the memory cap**, and its name and comment do not say so (#2722).
78. **HW-PD-0023 does not say that the first session starts the loop with `supervise.sh --service`** (#2722).
79. **The symptom table of `diagnose-an-isolation-failure.md` has no row for `signal: 9, SIGKILL`**, a test past the cap of `tools/hw-cargo` (#2722).
80. **`/tmp` of the build host refused writes for a moment on 2026-12-25 (#2722).** The message was `Disk quota exceeded`, and 5 of 11 loopback cases failed. The directory held 3,395 entries of old runs.
81. **Edges that read suspect after #2722.** They are HW-PD-0007, HW-PD-0021 and the orchestration architecture on `.claude/skills/hw-run-policy/SKILL.md`, and HW-PD-0023 on `tools/run/supervise-fixtures.sh`.
82. **`tools/hw-cargo` gives a wrong reason when `HW_CARGO_TEST_MEMORY` is 1M or less (#2722).** The probe is killed, cargo runs with no cap, and the message blames the systemd session.
83. **`cut-a-release.md` does not name `FIRST_ENGINE` in `engine/crates/resolve/src/one_file.rs` (#2732).** It is 0.19.0. Nothing fails when the release that carries the one-file package has another version.

## Discharge

An item on a tool, a workflow or a fixture discharges when a merged change settles it, with a case where one can exist. An item on a record or an edge discharges when a merged change corrects it, or when a person records that it stands. Items 10, 32 and 36 wait on the owner. Items 3, 24, 29, 54 and 68 wait on a measurement. This record discharges when every item has discharged.
