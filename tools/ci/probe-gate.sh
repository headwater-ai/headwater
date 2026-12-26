#!/bin/sh
# SPDX-License-Identifier: Apache-2.0
#
# The probe gate: decides whether the `headwater` job of
# `.github/workflows/ci.yml` runs its probe suite (#2447).
#
#     sh tools/ci/probe-gate.sh
#
# The suite is `tools/probe/try-fixtures.sh`. On a hosted runner it took a
# median of 2.0 minutes of a push run (n=58, 2026-12-15 to 2026-12-16), and a
# branch that changes no probe path gains nothing from it. Until 2026-12-22
# the gate also decided the two grader suites, which the owner then took out
# of CI: `tools/probe/grader-check.sh` runs them before a paid run.
#
# It reads `EVENT`, `GITHUB_REF`, `GITHUB_OUTPUT` and `GITHUB_STEP_SUMMARY`
# from the environment and the git repository of the current directory. It
# appends one `run=true` or `run=false` line to `$GITHUB_OUTPUT` and prints one
# line that says why. It writes `false` only on a `push` to a branch other than
# `main` whose change, from its merge base with `origin/main` to `HEAD`, names
# no path under `tools/probe/`, no `.headwater/probe.yml` and no
# `.github/workflows/ci.yml`. Every other event, and every error it can see,
# writes `true`. It exits 0 always, because a gate that fails a job grants
# nothing and a gate that says skip on an error takes away a check that was
# owed (HW-PD-0015).
#
# The merge base and not the previous push: a later push that changes only the
# engine, on a branch whose earlier commit changed a probe path, still runs the
# suite.
#
# Each path is read as git wrote it, with two settings. `--no-renames` prints
# both sides of a rename, so a move out of a probe path names the old path.
# `core.quotepath=off` prints a non-ASCII name as it is. A name git still has
# to quote, one with a quote, a backslash or a control character, opens with
# `"`, and the gate reads it as a probe path, because it cannot read it.
# `tools/ci/probe-gate-fixtures.sh` holds each sentence above.

say() {
  echo "probe-gate: $1"
  if [ -n "${GITHUB_OUTPUT:-}" ]; then
    echo "run=$2" >> "$GITHUB_OUTPUT"
  fi
  if [ "$2" = false ] && [ -n "${GITHUB_STEP_SUMMARY:-}" ]; then
    echo "The suite \`tools/probe/try-fixtures.sh\` did not run: $1. The push run on \`main\` runs it." >> "$GITHUB_STEP_SUMMARY"
  fi
  exit 0
}

if [ "${EVENT:-}" != push ]; then
  say "a ${EVENT:-unnamed} run runs the probe suite" true
fi
if [ "${GITHUB_REF:-}" = refs/heads/main ]; then
  say "a push to main runs the probe suite" true
fi
base=$(git merge-base origin/main HEAD 2>/dev/null) || say "no merge base with origin/main, so the suite runs" true
changed=$(git -c core.quotepath=off diff --no-renames --name-only "$base" HEAD 2>/dev/null) || say "git diff from $base failed, so the suite runs" true
hit=$(printf '%s\n' "$changed" | grep -m 1 -e '^tools/probe/' -e '^\.headwater/probe\.yml$' -e '^\.github/workflows/ci\.yml$' -e '^"')
if [ -n "$hit" ]; then
  say "this branch changes $hit since its merge base with origin/main" true
fi
say "this branch changes no probe path since its merge base with origin/main" false
