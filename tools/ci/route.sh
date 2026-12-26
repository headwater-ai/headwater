#!/bin/sh
# SPDX-License-Identifier: Apache-2.0
#
# The CI router: decides whether a `push` run's `build` job goes to the
# self-hosted pool or overflows to a hosted runner (HW-PD-0029).
#
#     sh tools/ci/route.sh
#     sh tools/ci/route.sh report
#
# The `route` job of `.github/workflows/ci.yml` runs the first form. It reads
# `EVENT`, `SLOTS`, `GH_TOKEN`, `GITHUB_REPOSITORY`, `GITHUB_RUN_ID` and
# `GITHUB_OUTPUT` from the environment, calls `gh` from `PATH`, and appends
# one `routed_at=<epoch seconds>` line and one `overflow=true` or
# `overflow=false` line to `$GITHUB_OUTPUT`. It exits 0 on every error it can
# see, and writes `overflow=false` then, which routes by `vars.CI_RUNNER`
# alone. It knows two events: a `push`, which it measures, and every other
# event, which never reaches self-hosted.
#
# The last step of `build`, of `headwater` and of `site` runs `report`. It reads `ROUTED_AT`,
# `STARTED_AT` and `NOW` (epoch seconds; `NOW` defaults to the clock),
# prints one line on how long the run took since the route, and appends it
# to `$GITHUB_STEP_SUMMARY` when that is set. From 90 minutes on, it prints a
# warning annotation too, so that a slow run stays visible (owner,
# 2026-12-16). It always exits 0.
#
# `tools/ci/route-fixtures.sh` holds both.

if [ "${1-}" = report ]; then
  now=${NOW:-$(date +%s)}
  case ${ROUTED_AT-}:${STARTED_AT-}:$now in
    *[!0-9:]*|:*|*::*|*:)
      line="time since route unknown: routed_at or the job start is missing or not a count"
      ;;
    *)
      waited=$(( (STARTED_AT - ROUTED_AT + 30) / 60 ))
      ran=$(( (now - STARTED_AT + 30) / 60 ))
      total=$(( (now - ROUTED_AT + 30) / 60 ))
      line="waited $waited min for a runner, ran $ran min, $total min since route; the alarm is at 90"
      if [ $((now - ROUTED_AT)) -ge 5400 ]; then
        echo "::warning title=A run past 90 minutes::$line"
      fi
      ;;
  esac
  echo "route: $line"
  [ -n "${GITHUB_STEP_SUMMARY-}" ] && echo "$line" >> "$GITHUB_STEP_SUMMARY"
  exit 0
fi

echo "routed_at=$(date +%s)" >> "$GITHUB_OUTPUT"
fallback() {
  echo "route: $1; falling back to vars.CI_RUNNER"
  echo "overflow=false" >> "$GITHUB_OUTPUT"
  exit 0
}
if [ "$EVENT" != push ]; then
  echo "route: a $EVENT run never reaches self-hosted -> hosted"
  echo "overflow=true" >> "$GITHUB_OUTPUT"
  exit 0
fi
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
# One job of a run asks for the pool: `Engine tests` always runs hosted.
if [ "$queued" -eq 0 ] && [ $((busy + 1)) -le "$SLOTS" ]; then
  route=self-hosted overflow=false
else
  route=hosted overflow=true
fi
echo "route: $EVENT, $busy in progress, $queued queued, $SLOTS slots -> $route"
echo "overflow=$overflow" >> "$GITHUB_OUTPUT"
