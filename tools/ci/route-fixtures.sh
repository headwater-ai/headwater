#!/bin/sh
# SPDX-License-Identifier: Apache-2.0
#
# Fixtures for `tools/ci/route.sh`, the router that sends a `push` or
# `merge_group` run to a hosted runner when the self-hosted pool is full
# (HW-PD-0018).
#
#     sh tools/ci/route-fixtures.sh
#
# A stub `gh` stands first on `PATH`. It answers the two API calls the router
# makes from planted JSON and applies the `--jq` filter the router gave it
# with `jq -r`, so the label and status filter is tested too. Each case
# plants a pool, runs the router with one `EVENT` and `SLOTS`, and reads the
# `overflow=` line it wrote.
#
# The decisive pair: one job in progress, nothing queued, three slots. A
# `push` run overflows to hosted, because one slot is kept for merge groups,
# and a `merge_group` run on the same counts routes self-hosted.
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

scratch=$(mktemp -d "${TMPDIR:-/tmp}/route-fixtures.XXXXXX") || exit 1
trap 'rm -rf "$scratch"' EXIT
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
# standard output in `$log`, its exit status in `$status` and the value of
# its `overflow=` line in `$overflow`.
route() {
    out=$scratch/out.$1.$2.$3
    rm -f "$out"
    log=$(PATH="$scratch/bin:$PATH" ROUTE_POOL=$scratch/pool.$1 EVENT=$2 SLOTS=$3 \
        GH_TOKEN=stub GITHUB_REPOSITORY=acme/repo GITHUB_RUN_ID=${4:-999} \
        GITHUB_OUTPUT=$out sh "$tool" 2>&1)
    status=$?
    overflow=$(sed -n 's/^overflow=//p' "$out" 2>/dev/null)
}

# The decisive pair: the only state the reserve changes.
pool one 1 0
route one push 3
same "one job running, push, 3 slots: hosted (one slot kept for merge groups)" true "$overflow"
contains "the log line names the kept slot" "1 kept for merge groups" "$log"
route one merge_group 3
same "one job running, merge group, 3 slots: self-hosted" false "$overflow"
contains "the log line names the event" "route: merge_group" "$log"

pool empty 0 0
route empty push 3
same "empty pool, push: self-hosted" false "$overflow"
route empty merge_group 3
same "empty pool, merge group: self-hosted" false "$overflow"

pool run 2 0
route run push 3
same "one push run in, push: hosted" true "$overflow"
# The half-run limit, held on purpose: the kept slot is half a merge-group run.
route run merge_group 3
same "one push run in, merge group: hosted (the reserve is one slot)" true "$overflow"

pool full 3 0
route full merge_group 3
same "full pool, merge group: hosted" true "$overflow"

pool queued 0 1
route queued merge_group 3
same "a job queued, merge group: hosted" true "$overflow"
route queued push 3
same "a job queued, push: hosted" true "$overflow"

route empty push 2
same "two slots, push: hosted" true "$overflow"
route empty merge_group 2
same "two slots, merge group: self-hosted" false "$overflow"
route empty merge_group 0
same "zero slots, merge group: hosted" true "$overflow"
route empty push 4
same "four slots, push: self-hosted" false "$overflow"

route empty pull_request 3
same "a pull request run: hosted" true "$overflow"
contains "a pull request names why" "never reaches self-hosted" "$log"

# Run 1 is the router's own run: its one job is not counted.
route one push 3 1
same "the router's own run is not counted" false "$overflow"

pool unlabeled 0 0 1
route unlabeled push 3
same "a job without the headwater label is not counted" false "$overflow"

# A run that only one status list names is still counted, for each of the
# five statuses the router lists, and a job that waits at `waiting` or
# `pending` counts as queued.
only waiting waiting waiting 1
route waiting merge_group 3
same "a run listed only as waiting, its job waiting: hosted" true "$overflow"
only pending pending pending 1
route pending merge_group 3
same "a run listed only as pending, its job pending: hosted" true "$overflow"
only requested requested in_progress 2
route requested merge_group 3
same "two runs listed only as requested, each with a job running: hosted" true "$overflow"
only qonly queued queued 1
route qonly merge_group 3
same "a run listed only as queued, its job queued: hosted" true "$overflow"
only ionly in_progress in_progress 2
route ionly merge_group 3
same "two runs listed only as in progress, each with a job running: hosted" true "$overflow"

route empty push x
same "slots not a count: falls back" false "$overflow"
contains "slots not a count: says so" "falling back" "$log"

pool broken 0 0
: > "$scratch/pool.broken/fail"
route broken push 3
same "gh fails: falls back" false "$overflow"
contains "gh fails: says so" "falling back" "$log"
same "gh fails: exits 0" 0 "$status"

printf '\n%d passed, %d failed\n' "$passed" "$failed"
[ "$failed" -eq 0 ]
