#!/bin/sh
# SPDX-License-Identifier: Apache-2.0
#
# The merge gate: decides whether the `headwater` job of
# `.github/workflows/ci.yml` runs four suites before a merge (#2630).
#
#     sh tools/ci/merge-gate.sh
#
# The four suites are `.githooks/fixtures.sh`,
# `tools/engine/color-fixtures.sh`, `.claude/hooks/fixtures.sh` and
# `tools/site/figures-fixtures.sh`. Over the 30 green push runs to 2026-12-23
# their steps had medians of 116, 592, 203 and 438 seconds on a self-hosted
# runner (n=27), and of 131, 585, 224 and 559 seconds on a hosted one (n=3).
# That is more than half of the job that every pull request waits on. After
# the merge, the push run on `main` runs each one, and a release is cut only
# from a commit whose run on `main` is green (HW-PD-0036).
#
# It reads `EVENT`, `GITHUB_REF`, `GITHUB_OUTPUT` and `GITHUB_STEP_SUMMARY`
# from the environment, and it reads no git history. It appends one line,
# `after_merge=true` or `after_merge=false`, to `$GITHUB_OUTPUT`, and prints
# one line that says why. It writes `false` in two cases only:
#
# - a `push` whose `GITHUB_REF` is a ref other than `refs/heads/main`
# - a `pull_request` event
#
# A push to `main`, every other event, an `EVENT` that is unset or empty, and
# a `push` whose `GITHUB_REF` is unset or empty each write `true`. It exits 0
# always, because a gate that fails a job grants nothing, and a gate that
# says skip on a value it cannot read takes away a check that was owed
# (HW-PD-0015). The steps that read the output skip on the literal `false`
# alone, so a gate that wrote nothing runs every suite.
#
# The `pull_request` arm is a deliberate difference from
# `tools/ci/probe-gate.sh`, which runs its suite on every pull request. A pull
# request from a fork has no `push` run in this repository, so its
# `pull_request` run is the only run it has. Without this arm an outside
# contributor keeps the whole wait that the issue takes away from everybody
# else.
#
# The output is named for what it decides, so that a later output of this
# script, such as one that names the paths a change touches, can stand beside
# it. `tools/ci/merge-gate-fixtures.sh` holds each sentence above, and it
# holds that the workflow reads the output in five places and no other.

say() {
  echo "merge-gate: $1"
  if [ -n "${GITHUB_OUTPUT:-}" ]; then
    echo "after_merge=$2" >> "$GITHUB_OUTPUT"
  fi
  if [ "$2" = false ] && [ -n "${GITHUB_STEP_SUMMARY:-}" ]; then
    echo "Four suites did not run, because $1: \`.githooks/fixtures.sh\`, \`tools/engine/color-fixtures.sh\`, \`.claude/hooks/fixtures.sh\` and \`tools/site/figures-fixtures.sh\`. The push run on \`main\` runs them after the merge." >> "$GITHUB_STEP_SUMMARY"
  fi
  exit 0
}

case "${EVENT:-}" in
  pull_request)
    say "a pull request runs the four suites after its merge" false
    ;;
  push)
    if [ -z "${GITHUB_REF:-}" ]; then
      say "a push that names no ref runs the four suites" true
    fi
    if [ "$GITHUB_REF" = refs/heads/main ]; then
      say "a push to main runs the four suites" true
    fi
    say "a push to $GITHUB_REF, which is not main, runs the four suites after its merge" false
    ;;
  *)
    say "a ${EVENT:-unnamed} run runs the four suites" true
    ;;
esac
