---
id: HW-OBL-0246
status: current
status_since: 2026-11-24
summary: "The oracle suite left a copy of the tree in /tmp, and three recorder cases failed when TMPDIR was off /tmp. #2164 discharged the first two items, so both suites now pass on /tmp and off it. The shared runner shares one small /tmp."
last_verified: 2026-11-30
title: "No one TMPDIR holds both probe suites on a busy host, and the oracle suite leaves a copy of the tree in /tmp"
waiting_on: build
provenance:
  warrant: asserted
relations:
  governs:
    - tools/repo/scratch-cleanup-fixtures.sh
---

# No one TMPDIR holds both probe suites on a busy host, and the oracle suite leaves a copy of the tree in /tmp

## Context

`hw-run-policy` sends a finding about the build order, its tooling or the CI of this repository to this shelf. Run `20261122-0114` wrote intake lines 2, 6, 9, 129, 140, 142 and 163. The product owner ruled each one RECORD into this record, which its end-of-run report calls P1. Line 163 adds no new gap. This record checked each script item again on `0cdd96298`, by the file and the symbol it names. The quota failures and the CI runs are as the run reported them, and this record did not measure them again.

## Obligation

**The oracle suite leaves its scratch directory behind.** Until #2164, `tools/probe/oracle-fixtures.sh` made one directory with `mktemp -d "${TMPDIR:-/tmp}/oracle-fixtures.XXXXXX"` and set no `trap`. Each case copied the base tree into it. When its caller died, a directory of 3 to 5 GB stayed in `/tmp`. On 2026-11-22 such directories filled the user quota of the 16G `/tmp` tmpfs, and `rustc` and every Bash result of a builder failed with `EDQUOT`. On 2026-11-24 the suite failed 48 of 198 cases on the same quota while other builds ran, and all 198 held with `TMPDIR` on `/home/james/projects`.

**No one TMPDIR holds both probe suites.** Until #2164, three confinement cases of `tools/probe/probe-record-fixtures.sh` failed with `TMPDIR` on `/mnt/build`. With `TMPDIR` on `/tmp`, the oracle suite fails on the quota when builds run in parallel. So a builder on a busy host has no `TMPDIR` on which `tools/run/pre-pr.sh` passes, and can only run it again when `/tmp` has room. `pre-pr.sh` reports the quota failure as a fixture failure and not as a full disk.

**The shared runner shares one small /tmp.** On 2026-11-24 the shared runner ran out of space three times. Two of them were a branch CI run on `merge_provocation.rs` and a merge group on the `cp` of the oracle suite under `/tmp`. Two `sccache` startup timeouts came on the same day. The host `/tmp` is a 16G tmpfs that two `Runner.Listener` processes and the build stages share, and `/` was at 94%. Each such failure costs one CI cycle and holds a slot for 20 to 40 minutes.

## Discharge

Each item discharges alone. The first discharges when `oracle-fixtures.sh` removes its directory on every exit, or a sweep removes stale ones. The second discharges when one `TMPDIR` lets both suites pass, or `pre-pr.sh` names a full disk as a full disk. The third discharges when the runner has a `/tmp` that the jobs cannot fill, or a change records why it stays. The record discharges when every item has.

**Items 1 and 2 are discharged (#2164, 2026-11-30).** `oracle-fixtures.sh` now sets an `EXIT` trap, and `INT` and `TERM` exit so that `dash` runs it. It also removes each case tree after the last case that reads it. `probe-oracle-fixtures.sh` sets the same trap. `tools/repo/scratch-cleanup-fixtures.sh` holds these traps. It fails when a script that `pre-pr.sh` or a CI workflow runs keeps a `mktemp` result that no `EXIT` trap removes. The measurements used an empty `TMPDIR` under `/mnt/build`, sampled once a second, against a base tree of 106,482,690 bytes. Before the change, a run peaked at 6,604,719,038 bytes, which is 62 times the base. A `kill -TERM` after 60 seconds left 2,768,783,713 bytes. After the change, a run peaked at 430,988,438 bytes, which is 4.05 times the base. The directory was empty after a pass and after a `kill -TERM`. Two runs at once on `/tmp`, at commit `09aed0fbb`, both held 198 of 198 cases and left no `oracle-fixtures.*` directory. `probe-record-fixtures.sh` held 756 of 756 cases on `/tmp` on the same day. So `/tmp` holds both suites, which is the first condition of item 2. A host with less free quota than two runs need, about 0.9 GB, still fails, and `pre-pr.sh` still reports that as a fixture failure.

**Item 2 also holds off `/tmp` (#2164, 2026-11-30).** The driver binds its probe log and its configuration directory into the session at their host paths. So a `TMPDIR` under `/mnt` put `/mnt` in the root of the session, and the two cases that read that root failed. The third case made its workspace "under `/tmp`" in the scratch directory, which is not under `/tmp` when `TMPDIR` is not. `probe-record-fixtures.sh` now keeps the probe log and the scratch of the driver in its own directory under `/var/tmp`. It makes that one workspace with `mktemp` under `/tmp`. With `TMPDIR` on an empty directory under `/mnt/build`, the suite held 757 of 757 cases and left the directory empty. Before the change, the same run failed the three cases and left 95 session streams in the directory.

**Item 3 stays open.** The change lowers the share of the runner's `/tmp` that the oracle suite takes, and it does not change the runner.
