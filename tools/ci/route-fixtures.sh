#!/bin/sh
# SPDX-License-Identifier: Apache-2.0
#
# Fixtures for `tools/ci/route.sh`, the router that sends a `push` run to a
# hosted runner when the self-hosted pool is full (HW-PD-0029).
#
#     sh tools/ci/route-fixtures.sh
#
# A stub `gh` stands first on `PATH`. It answers the two API calls the router
# makes from planted JSON and applies the `--jq` filter the router gave it
# with `jq -r`, so the label and status filter is tested too. Each case
# plants a pool, runs the router with one `EVENT` and `SLOTS`, and reads the
# `overflow=` and `routed_at=` lines it wrote. The `report` cases run the
# router's second verb, which writes the line on how long a run took. The
# static cases at the end read `.github/workflows/ci.yml` for the half of the
# rule that lives in the workflow.
#
# The decisive pair: one job and two jobs in progress, nothing queued, three
# slots. A `push` run routes self-hosted on both, because `Engine tests`
# always runs hosted and no slot is kept, so a run needs one slot.
#
# It needs `sh`, `mktemp` and `jq`, and writes only under a temporary
# directory. With no `jq` it runs no case and exits 3, which the CI step
# reads as a skip.

set -u

root=$(cd "$(dirname "$0")/../.." && pwd)
tool=$root/tools/ci/route.sh

if ! command -v jq >/dev/null 2>&1; then
    echo "route-fixtures: no jq on PATH, so no case ran" >&2
    exit 3
fi

passed=0
failed=0
pass() { printf 'ok   %s\n' "$1"; passed=$((passed + 1)); }
fail() { printf 'FAIL %s\n  %s\n' "$1" "$2"; failed=$((failed + 1)); }
same() {
    if [ "$2" = "$3" ]; then pass "$1"; else fail "$1" "wanted '$2', got '$3'"; fi
}
contains() {
    case $3 in
        *"$2"*) pass "$1" ;;
        *) fail "$1" "wanted a line with '$2', got: $3" ;;
    esac
}

. "$root/tools/repo/scratch.sh"
scratch=$(mktemp -d "${TMPDIR:-/tmp}/route-fixtures.XXXXXX") || exit 1
scratch_root "$scratch" || exit 1
trap 'scratch_rm "$scratch"' EXIT
# Under dash an EXIT trap does not run on a signal, so INT and TERM exit, and
# the exit runs it.
trap 'exit 130' INT
trap 'exit 143' TERM

# The stub `gh`. `gh api <url> --jq <filter>`: a URL with `/jobs` answers
# from `jobs.<run id>.json`, any other URL from `runs.<status>.json`, and a
# file that is not there answers as an empty list. A `fail` file in the pool
# makes every call fail.
mkdir -p "$scratch/bin"
cat > "$scratch/bin/gh" <<'STUB'
#!/bin/sh
[ "$1" = api ] || { echo "stub gh: only api" >&2; exit 2; }
url=$2
[ "$3" = --jq ] || { echo "stub gh: no --jq" >&2; exit 2; }
filter=$4
[ -e "$ROUTE_POOL/fail" ] && { echo "stub gh: planted failure" >&2; exit 1; }
case $url in
    */jobs\?*)
        id=${url%/jobs\?*}
        id=${id##*/}
        file=$ROUTE_POOL/jobs.$id.json
        [ -e "$file" ] || { echo '{"jobs":[]}' | jq -r "$filter"; exit; }
        ;;
    *status=*)
        status=${url#*status=}
        status=${status%%&*}
        file=$ROUTE_POOL/runs.$status.json
        [ -e "$file" ] || { echo '{"workflow_runs":[]}' | jq -r "$filter"; exit; }
        ;;
    *) echo "stub gh: unknown url $url" >&2; exit 2 ;;
esac
jq -r "$filter" "$file"
STUB
chmod +x "$scratch/bin/gh"

# pool <name> <busy> <queued> [<unlabeled>]: plants a pool. Each busy or
# queued `headwater` job is in a run of its own, and each unlabeled job runs
# in a run of its own too. Every run is listed under both `in_progress` and
# `queued`, so a router that counts a run once per status list counts it
# twice.
pool() {
    dir=$scratch/pool.$1
    mkdir -p "$dir"
    ids=
    n=0
    i=0
    while [ "$i" -lt "$2" ]; do
        n=$((n + 1)); i=$((i + 1))
        printf '{"jobs":[{"status":"in_progress","labels":["self-hosted","headwater"]}]}\n' > "$dir/jobs.$n.json"
        ids="$ids${ids:+,}$n"
    done
    i=0
    while [ "$i" -lt "$3" ]; do
        n=$((n + 1)); i=$((i + 1))
        printf '{"jobs":[{"status":"queued","labels":["headwater"]}]}\n' > "$dir/jobs.$n.json"
        ids="$ids${ids:+,}$n"
    done
    i=0
    while [ "$i" -lt "${4:-0}" ]; do
        n=$((n + 1)); i=$((i + 1))
        printf '{"jobs":[{"status":"in_progress","labels":["ubuntu-latest"]},{"status":"queued","labels":["ubuntu-latest"]}]}\n' > "$dir/jobs.$n.json"
        ids="$ids${ids:+,}$n"
    done
    list=$(printf '{"workflow_runs":[%s]}' "$(printf '%s' "$ids" | sed 's/[0-9][0-9]*/{"id":&}/g')")
    printf '%s\n' "$list" > "$dir/runs.in_progress.json"
    printf '%s\n' "$list" > "$dir/runs.queued.json"
}

# only <name> <run status> <job status> <count>: plants <count> runs that
# only the `<run status>` list names, each with one `headwater` job at
# `<job status>`. A router that does not list runs at that status counts
# none of them.
only() {
    dir=$scratch/pool.$1
    mkdir -p "$dir"
    ids=
    i=0
    while [ "$i" -lt "$4" ]; do
        i=$((i + 1))
        printf '{"jobs":[{"status":"%s","labels":["headwater"]}]}\n' "$3" > "$dir/jobs.$i.json"
        ids="$ids${ids:+,}{\"id\":$i}"
    done
    printf '{"workflow_runs":[%s]}\n' "$ids" > "$dir/runs.$2.json"
}

# route <pool> <event> <slots> [<own run id>]: runs the router and leaves its
# standard output in `$log`, its exit status in `$status`, the value of its
# `overflow=` line in `$overflow` and the value of its `routed_at=` line in
# `$routed_at`.
route() {
    out=$scratch/out.$1.$2.$3
    rm -f "$out"
    log=$(PATH="$scratch/bin:$PATH" ROUTE_POOL=$scratch/pool.$1 EVENT=$2 SLOTS=$3 \
        GH_TOKEN=stub GITHUB_REPOSITORY=acme/repo GITHUB_RUN_ID=${4:-999} \
        GITHUB_OUTPUT=$out sh "$tool" 2>&1)
    status=$?
    overflow=$(sed -n 's/^overflow=//p' "$out" 2>/dev/null)
    routed_at=$(sed -n 's/^routed_at=//p' "$out" 2>/dev/null)
}

# numeric <name> <value>: passes when the value is a count of seconds.
numeric() {
    case $2 in
        ''|*[!0-9]*) fail "$1" "wanted a count of seconds, got '$2'" ;;
        *) pass "$1" ;;
    esac
}

# The decisive pair. `Engine tests` always runs hosted and no slot is kept,
# so a `push` needs one free slot: one job running on three slots routes
# self-hosted, and three running route hosted.
pool one 1 0
route one push 3
same "one job running, push, 3 slots: self-hosted (one job per run, no slot kept)" false "$overflow"
contains "the log line names the event and the counts" "route: push, 1 in progress, 0 queued, 3 slots" "$log"
pool run 2 0
route run push 3
same "two jobs running, push, 3 slots: self-hosted" false "$overflow"
pool full 3 0
route full push 3
same "full pool, push: hosted" true "$overflow"

pool empty 0 0
route empty push 3
same "empty pool, push: self-hosted" false "$overflow"
route empty push 1
same "one slot, empty pool, push: self-hosted" false "$overflow"
route one push 1
same "one slot, one job running, push: hosted" true "$overflow"
route empty push 0
same "zero slots, push: hosted (the off switch)" true "$overflow"

pool queued 0 1
route queued push 3
same "a job queued, push: hosted" true "$overflow"

# The router knows two events. A `merge_group` is not one of them (the merge
# queue was removed on 2026-12-17), so it routes like a pull request.
route empty merge_group 3
same "a merge group run on an empty pool: hosted (not an event the router knows)" true "$overflow"
contains "a merge group names why" "never reaches self-hosted" "$log"
route empty pull_request 3
same "a pull request run: hosted" true "$overflow"
contains "a pull request names why" "never reaches self-hosted" "$log"

# Three running on three slots overflow, and run 1 is the router's own run:
# its one job is not counted, so the pool reads two and fits.
route full push 3 1
same "the router's own run is not counted" false "$overflow"

# One slot: a counted unlabeled job (running or queued) would overflow.
pool unlabeled 0 0 1
route unlabeled push 1
same "a job without the headwater label is not counted" false "$overflow"

# A run that only one status list names is still counted, for each of the
# five statuses the router lists, and a job that waits at `waiting` or
# `pending` counts as queued.
only waiting waiting waiting 1
route waiting push 3
same "a run listed only as waiting, its job waiting: hosted" true "$overflow"
only pending pending pending 1
route pending push 3
same "a run listed only as pending, its job pending: hosted" true "$overflow"
only requested requested in_progress 2
route requested push 2
same "two runs listed only as requested, each with a job running, 2 slots: hosted" true "$overflow"
only qonly queued queued 1
route qonly push 3
same "a run listed only as queued, its job queued: hosted" true "$overflow"
only ionly in_progress in_progress 2
route ionly push 2
same "two runs listed only as in progress, each with a job running, 2 slots: hosted" true "$overflow"

route empty push x
same "slots not a count: falls back" false "$overflow"
contains "slots not a count: says so" "falling back" "$log"

pool broken 0 0
: > "$scratch/pool.broken/fail"
route broken push 3
same "gh fails: falls back" false "$overflow"
contains "gh fails: says so" "falling back" "$log"
same "gh fails: exits 0" 0 "$status"

# `routed_at` is the second output, written on every path, so that the last
# step of each job of the check can say how long the run took from the route.
route empty push 3
numeric "routed_at on a self-hosted route is a count of seconds" "$routed_at"
route full push 3
numeric "routed_at on a hosted route is a count of seconds" "$routed_at"
route empty pull_request 3
numeric "routed_at on a pull request is a count of seconds" "$routed_at"
route broken push 3
numeric "routed_at on a fallback is a count of seconds" "$routed_at"

# report: `route.sh report` reads ROUTED_AT, STARTED_AT and NOW (seconds) and
# prints one line, which it also appends to `$GITHUB_STEP_SUMMARY`. It never
# fails. Past 90 minutes from the route it adds a warning annotation.
report() {
    summary=$scratch/summary.$1
    rm -f "$summary"
    log=$(ROUTED_AT=$2 STARTED_AT=$3 NOW=$4 GITHUB_STEP_SUMMARY=$summary sh "$tool" report 2>&1)
    status=$?
    written=$(cat "$summary" 2>/dev/null)
}
report short 1000 1180 2980
contains "report: the wait, the run and the total in minutes" "waited 3 min for a runner, ran 30 min, 33 min since route" "$log"
contains "report: the line goes to the step summary" "33 min since route" "$written"
same "report: exits 0" 0 "$status"
case $log in
    *'::warning'*) fail "report: 33 minutes raises no warning" "got: $log" ;;
    *) pass "report: 33 minutes raises no warning" ;;
esac
# Minutes round to the nearest: 50 s is 1 min, and 110 s is 2.
report round 1000 1050 1110
contains "report: minutes round to the nearest" "waited 1 min for a runner, ran 1 min, 2 min since route" "$log"
report long 1000 1060 6460
contains "report: past 90 minutes warns" "::warning" "$log"
contains "report: the warning names the 91 minutes" "91 min since route" "$log"
report edge 0 0 5400
contains "report: exactly 90 minutes warns" "::warning" "$log"
report unknown '' 1060 6460
contains "report: no routed_at says unknown" "unknown" "$log"
same "report: no routed_at exits 0" 0 "$status"
report garbage abc 1060 6460
contains "report: a routed_at that is not a count says unknown" "unknown" "$log"
same "report: a routed_at that is not a count exits 0" 0 "$status"

# The workflow text that the router's rule rests on (HW-PD-0029). Each case
# reads `.github/workflows/ci.yml` as text, job by job. `HW_CI_YML` names
# another copy of it, which is how a case is seen to fail.
ci=${HW_CI_YML:-$root/.github/workflows/ci.yml}
awk '/^jobs:/ { in_jobs = 1; next }
     in_jobs && /^[^ #]/ { in_jobs = 0 }
     in_jobs && /^  [A-Za-z0-9_-]+:[ ]*$/ { job = $1; sub(/:$/, "", job); next }
     in_jobs && job != "" { print job "\t" $0 }' "$ci" > "$scratch/jobs.tsv"
job_key() {
    grep -E "^$1	    $2:" "$scratch/jobs.tsv" | cut -f2- | sed "s/^    $2: *//"
}
same "ci.yml: Engine tests always runs hosted" "ubuntu-latest" "$(job_key engine runs-on)"
if grep -qE "^engine	    needs:" "$scratch/jobs.tsv"; then
    fail "ci.yml: Engine tests needs no other job" "$(grep -E "^engine	    needs:" "$scratch/jobs.tsv" | cut -f2-)"
else
    pass "ci.yml: Engine tests needs no other job"
fi
if awk '/^on:/ { on = 1; next } on && /^[^ #]/ { on = 0 } on && /^  merge_group:/ { found = 1 } END { exit !found }' "$ci"; then
    fail "ci.yml: no merge_group trigger" "the on: block names merge_group"
else
    pass "ci.yml: no merge_group trigger"
fi
same "ci.yml: route outputs routed_at" '${{ steps.measure.outputs.routed_at }}' "$(grep -E "^route	      routed_at:" "$scratch/jobs.tsv" | cut -f2- | sed 's/^ *routed_at: *//')"
same "ci.yml: route has no if: of its own" "" "$(job_key route if)"
# The check `headwater check (advisory)` runs in three jobs (HW-PD-0037).
# `build` is the one job of a run that the router can send to the pool, and
# each of the two jobs that take its binary runs hosted, so a push run still
# asks the pool for one slot.
for job in build headwater site; do
    case $(job_key "$job" if) in
        '${{ !cancelled() && '*) pass "ci.yml: the if: of $job opens with !cancelled()" ;;
        *) fail "ci.yml: the if: of $job opens with !cancelled()" "if: $(job_key "$job" if)" ;;
    esac
done
same "ci.yml: build needs route" "route" "$(job_key build needs)"
same "ci.yml: build runs where the router sends it" '${{ (github.event_name == '"'push'"' || github.event_name == '"'merge_group'"') && needs.route.outputs.overflow != '"'true'"' && fromJSON(vars.CI_RUNNER || '"'"'["ubuntu-latest"]'"'"') || fromJSON('"'"'["ubuntu-latest"]'"'"') }}' "$(job_key build runs-on)"
for job in headwater site; do
    same "ci.yml: $job needs route and build" "[route, build]" "$(job_key "$job" needs)"
    same "ci.yml: $job always runs hosted" "ubuntu-latest" "$(job_key "$job" runs-on)"
done
same "ci.yml: the verdict job always runs hosted" "ubuntu-latest" "$(job_key verdict runs-on)"
same "ci.yml: one job reads the overflow of the router" 1 "$(grep -c 'needs\.route\.outputs\.overflow' "$scratch/jobs.tsv")"
# The report step: last in each of the three jobs, on every run that was not
# cancelled, never failing the job, fed by `routed_at` and the job's start
# time, which a step before it writes.
for job in build headwater site; do
    hw=$(grep -E "^$job	" "$scratch/jobs.tsv" | cut -f2- | grep -vE '^ *#')
    start_line=$(printf '%s\n' "$hw" | grep -nF 'echo "HW_JOB_STARTED_AT=$(date +%s)" >> "$GITHUB_ENV"' | cut -d: -f1)
    report_line=$(printf '%s\n' "$hw" | grep -nF 'run: sh tools/ci/route.sh report' | cut -d: -f1)
    last_step=$(printf '%s\n' "$hw" | grep -nE '^      - ' | tail -1 | cut -d: -f1)
    report_step=$(printf '%s\n' "$hw" | sed -n "${last_step:-1},\$p")
    if [ -n "$start_line" ] && [ -n "$report_line" ] && [ "$start_line" -lt "$report_line" ]; then
        pass "ci.yml: $job writes its start time before the report step"
    else
        fail "ci.yml: $job writes its start time before the report step" "start line '${start_line}', report line '${report_line}'"
    fi
    contains "ci.yml: the report step is the last step of $job" "run: sh tools/ci/route.sh report" "$report_step"
    contains "ci.yml: the report step of $job runs unless the run was cancelled" 'if: ${{ !cancelled() }}' "$report_step"
    contains "ci.yml: the report step of $job never fails the job" "continue-on-error: true" "$report_step"
    contains "ci.yml: the report step of $job reads routed_at" 'ROUTED_AT: ${{ needs.route.outputs.routed_at }}' "$report_step"
    contains "ci.yml: the report step of $job reads the start time" 'STARTED_AT: ${{ env.HW_JOB_STARTED_AT }}' "$report_step"
done

printf '\n%d passed, %d failed\n' "$passed" "$failed"
[ "$failed" -eq 0 ]
