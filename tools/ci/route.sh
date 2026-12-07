#!/bin/sh
# SPDX-License-Identifier: Apache-2.0
#
# The CI router: decides whether a `push` or `merge_group` run goes to the
# self-hosted pool or overflows to a hosted runner (HW-PD-0018).
#
#     sh tools/ci/route.sh
#
# The `route` job of `.github/workflows/ci.yml` runs it. It reads `EVENT`,
# `SLOTS`, `GH_TOKEN`, `GITHUB_REPOSITORY`, `GITHUB_RUN_ID` and
# `GITHUB_OUTPUT` from the environment, calls `gh` from `PATH`, and appends
# one `overflow=true` or `overflow=false` line to `$GITHUB_OUTPUT`. It exits
# 0 on every error it can see, and writes `overflow=false` then, which
# routes by `vars.CI_RUNNER` alone. `tools/ci/route-fixtures.sh` holds it.

fallback() {
  echo "route: $1; falling back to vars.CI_RUNNER"
  echo "overflow=false" >> "$GITHUB_OUTPUT"
  exit 0
}
if [ "$EVENT" != push ] && [ "$EVENT" != merge_group ]; then
  echo "route: a $EVENT run never reaches self-hosted -> hosted"
  echo "overflow=true" >> "$GITHUB_OUTPUT"
  exit 0
fi
# A `push` run leaves one slot free, so that a merge group can start while
# one job of another run is still running (HW-PD-0018, owner 2026-12-07).
# The kept slot is half of a merge group's two jobs, and the sum form below
# reads the same at every pool size.
if [ "$EVENT" = push ]; then reserve=1; else reserve=0; fi
case $SLOTS in ''|*[!0-9]*) fallback "CI_SELF_HOSTED_SLOTS is '$SLOTS', not a count" ;; esac
runs=
for status in queued in_progress waiting pending requested; do
  page=$(gh api "repos/$GITHUB_REPOSITORY/actions/runs?status=$status&per_page=100" --jq '.workflow_runs[].id') \
    || fallback "listing $status runs failed"
  runs="$runs $page"
done
queued=0
busy=0
for id in $(printf '%s\n' $runs | sort -u); do
  [ "$id" = "$GITHUB_RUN_ID" ] && continue
  counts=$(gh api "repos/$GITHUB_REPOSITORY/actions/runs/$id/jobs?filter=latest&per_page=100" \
    --jq '[.jobs[] | select(.labels | index("headwater"))] | "\(map(select(.status == "queued" or .status == "waiting" or .status == "pending")) | length) \(map(select(.status == "in_progress")) | length)"') \
    || fallback "listing the jobs of run $id failed"
  case $counts in
    *[!0-9\ ]*|'') fallback "the jobs of run $id read '$counts'" ;;
  esac
  set -- $counts
  queued=$((queued + $1))
  busy=$((busy + $2))
done
if [ "$queued" -eq 0 ] && [ $((busy + 2 + reserve)) -le "$SLOTS" ]; then
  route=self-hosted overflow=false
else
  route=hosted overflow=true
fi
echo "route: $EVENT, $busy in progress, $queued queued, $SLOTS slots, $reserve kept for merge groups -> $route"
echo "overflow=$overflow" >> "$GITHUB_OUTPUT"
