#!/bin/sh
# What holds `tools/run/ci-wait.sh`: the wait of a loop script on CI for one
# head of a pull request ends in one of six states, each with its own exit,
# and `ci-result.md` says which and carries the failing lines of each check
# that the builder has to repair.
#
# Run it from anywhere:
#     sh tools/run/ci-wait-fixtures.sh
#
# It needs `jq` and no network and no token. The real `pr-settled.sh` and
# `ci-done.sh` run in every case, because the join of the three is what the
# loop trusts, and only `gh` is a fake on `PATH`. It picks the raw body of the
# endpoint it was asked for and runs the caller's own `--jq` filter over it, so
# a change to a filter fails a case here.
#
# A case is a directory. `pulls` holds one line, `<mergeable> <state> <head>`,
# for each read of the pull request, and its last line answers every later
# read. `runs.<sha>` holds `id|status|conclusion|name|suite` for each workflow
# run and `checks.<sha>` holds `id|status|conclusion|name|suite|app` for each
# check run. `runs.<sha>.<n>` and `checks.<sha>.<n>` stand in for the first <n>
# reads. `main` lists the commits of main, the newest first, and `log.<id>` is
# the log of one job: a job with no such file answers 404, and one with a
# `late.<id>` file answers 404 once. The logs are cut from failed jobs of this
# repository's CI of 2026-12-28.

set -u

root=$(cd "$(dirname "$0")/../.." && pwd)
tool="$root/tools/run/ci-wait.sh"

if ! command -v jq >/dev/null 2>&1; then
    echo "no \`jq\` on the path, and the fake \`gh\` of this suite runs the scripts' own \`--jq\` filters with it." >&2
    exit 1
fi

# The trap deletes what this suite made and nothing else: a directory that is
# no link, directly under the directory given to `mktemp`, with this suite's
# prefix. Any other value of the variable is left where it is.
scratch_root=${TMPDIR:-/tmp}
scratch=$(mktemp -d "$scratch_root/ci-wait-fixtures.XXXXXX") || exit 1
remove_scratch() {
    [ -n "${scratch:-}" ] && [ -d "$scratch" ] && [ ! -L "$scratch" ] || return 0
    [ "${scratch%/*}" = "$scratch_root" ] || return 0
    case ${scratch##*/} in ci-wait-fixtures.??????) rm -rf -- "$scratch" ;; esac
}
trap 'remove_scratch' EXIT
trap 'exit 129' HUP
trap 'exit 130' INT
trap 'exit 143' TERM

passed=0
failed=0
pass() { printf 'ok   %s\n' "$1"; passed=$((passed + 1)); }
fail() { printf 'FAIL %s\n  %s\n' "$1" "$2"; failed=$((failed + 1)); }
same() {
    if [ "$2" = "$3" ]; then pass "$1"; else fail "$1" "expected \`$2\`, got \`$3\`"; fi
}

mkdir -p "$scratch/bin"
cat > "$scratch/bin/gh" <<'GH'
#!/bin/sh
# gh api <endpoint> [--jq <filter>]
printf '%s\n' "$*" >> "$CASE/calls"
endpoint=$2
filter=.
[ "${3:-}" = --jq ] && filter=$4
nth() { # <counter name>: how many reads this one is
    n=$(($(cat "$CASE/n.$1" 2>/dev/null || echo 0) + 1))
    echo "$n" > "$CASE/n.$1"
}
runs_json() {
    jq -R -s '{workflow_runs: [split("\n")[] | select(. != "") | split("|") | map(if . == "-" or . == "" then null else . end)
        | {id: (.[0] | tonumber), status: .[1], conclusion: .[2], name: .[3], check_suite_id: (.[4] | tonumber),
           head_branch: "build/x", event: "push", html_url: "https://ci/run/\(.[0])"}]}'
}
checks_json() {
    jq -R -s '{check_runs: [split("\n")[] | select(. != "") | split("|") | map(if . == "-" or . == "" then null else . end)
        | {id: (.[0] | tonumber), status: .[1], conclusion: .[2], name: .[3], check_suite: {id: (.[4] | tonumber)},
           app: {slug: (.[5] // "github-actions")}, html_url: "https://ci/job/\(.[0])"}]}'
}
case $endpoint in
    repos/headwater-ai/headwater/pulls/77)
        nth pulls
        line=$(sed -n "${n}p" "$CASE/pulls")
        [ -n "$line" ] || line=$(tail -n 1 "$CASE/pulls")
        [ "$line" = nothing ] && exit 1
        # shellcheck disable=SC2086
        set -- $line
        body=$(printf '{"mergeable": %s, "mergeable_state": "%s", "head": {"sha": "%s"}}' "$1" "$2" "$3") ;;
    'repos/headwater-ai/headwater/commits?sha=main&per_page=5')
        body=$(jq -R -s '[split("\n")[] | select(. != "") | {sha: .}]' "$CASE/main") ;;
    'repos/headwater-ai/headwater/actions/runs?head_sha='*)
        sha=${endpoint#*head_sha=}; sha=${sha%%&*}
        nth "runs.$sha"
        file="$CASE/runs.$sha"
        for early in "$CASE/runs.$sha".*; do
            [ -f "$early" ] && [ "$n" -le "${early##*.}" ] && file=$early && break
        done
        [ -f "$file" ] || file=/dev/null
        body=$(runs_json < "$file") ;;
    repos/headwater-ai/headwater/commits/*/check-runs*)
        sha=${endpoint#*commits/}; sha=${sha%%/*}
        nth "checks.$sha"
        file="$CASE/checks.$sha"
        for early in "$CASE/checks.$sha".*; do
            [ -f "$early" ] && [ "$n" -le "${early##*.}" ] && file=$early && break
        done
        [ -f "$file" ] || file=/dev/null
        body=$(checks_json < "$file") ;;
    repos/headwater-ai/headwater/rules/branches/main)
        body='[{"type": "required_status_checks", "parameters": {"required_status_checks": [{"context": "Engine tests"}]}}]' ;;
    repos/headwater-ai/headwater/actions/jobs/*/logs)
        id=${endpoint#*jobs/}; id=${id%%/*}
        nth "log.$id"
        if [ -f "$CASE/log.$id" ] && { [ "$n" -gt 1 ] || [ ! -f "$CASE/late.$id" ]; }; then cat "$CASE/log.$id"; exit 0; fi
        echo '{"message": "Not Found", "status": "404"}'
        echo 'gh: Not Found (HTTP 404)' >&2
        exit 1 ;;
    repos/headwater-ai/headwater/commits/*)
        body=$(printf '{"sha": "%s"}' "${endpoint##*/}") ;;
    *) echo "fake gh: no answer for $endpoint" >&2; exit 1 ;;
esac
printf '%s\n' "$body" | jq -r "$filter"
GH
# It records what it bounds, so a case can hold that no call runs without it.
cat > "$scratch/bin/timeout" <<'BOUND'
#!/bin/sh
printf '%s\n' "$*" >> "$CASE/bounded"
[ "$1 $2" = '-k 10' ] || exit 125
shift 3
exec "$@"
BOUND
chmod +x "$scratch/bin/gh" "$scratch/bin/timeout"

head=0123456789abcdef0123456789abcdef01234567
other=89abcdef0123456789abcdef0123456789abcdef
m1=aaaaaaa1aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
m2=bbbbbbb2bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb
tab=$(printf '\t')

# A new case: a mergeable pull request at the head, and a main whose tip is
# unfinished and whose second commit is green.
new_case() {
    case_dir="$scratch/$1"
    mkdir -p "$case_dir/out"
    echo "true clean $head" > "$case_dir/pulls"
    printf '%s\n%s\n' "$m1" "$m2" > "$case_dir/main"
    echo '900|in_progress|-|CI|90' > "$case_dir/runs.$m1"
    echo '901|completed|success|CI|91' > "$case_dir/runs.$m2"
    echo '902|completed|success|Engine tests|91|' > "$case_dir/checks.$m2"
    : > "$case_dir/calls"
}
rows() { # <file> <row>...
    file="$case_dir/$1"; shift
    printf '%s\n' "$@" > "$file"
}
run() { # runs the tool over the case, its status in `status` and line 1 in `line`
    CASE=$case_dir PATH="$scratch/bin:$PATH" HW_CI_POLL="${POLL:-0}" HW_CI_LIMIT="${LIMIT:-60}" \
        HW_CI_START_LIMIT="${START:-60}" sh "$tool" 77 "$head" "$case_dir/out" > "$case_dir/stdout" 2> "$case_dir/stderr"
    status=$?
    line=$(sed -n 1p "$case_dir/out/ci-result.md" 2>/dev/null)
}
result() { cat "$case_dir/out/ci-result.md" 2>/dev/null; }
count() { result | grep -c -- "$1"; }
calls() { grep -c -- "$1" "$case_dir/calls"; }

# One log line as Actions writes it, and as a Windows runner does with a CR.
at='2026-12-28T11:53:33.9019172Z '
esc=$(printf '\033')
cr=$(printf '\r')
log() { for l in "$@"; do printf '%s%s\n' "$at" "$l"; done; }
wlog() { for l in "$@"; do printf '%s%s%s\n' "$at" "$l" "$cr"; done; }

# Cut from job 161778639665, with the 500 passing lines that a run with
# `--no-fail-fast` prints after the failure (job 161705219997 printed 4,894).
engine_log() {
    log '##[group]Run mkdir -p "$RUNNER_TEMP/hw-tmp"' '##[endgroup]' 'a line of the step before' \
        '##[group]Run cargo test --locked --workspace' "${esc}[36;1mcargo test --locked --workspace${esc}[0m" 'shell: /usr/bin/bash -e {0}' '##[endgroup]' \
        '   Compiling headwater-fetch v0.20.2' '   Compiling headwater-generate v0.20.2' '   Compiling headwater-audit v0.20.2' \
        '   Compiling headwater-cli v0.20.2' '   Compiling headwater-sweep v0.20.2' '   Compiling the sixth line, which no part names'
    wlog 'test fixtures::a_whole_run_renders ... ok' "test fixtures::a_filtered_run_renders_the_recorded_json ... ${esc}[31mFAILED${esc}[0m"
    log "thread 'fixtures::a_filtered_run_renders_the_recorded_json' (6558) panicked at crates/adapter/tests/fixtures.rs:501:5:" \
        'assertion `left == right` failed: filtered.json moved' "  left: \"$(awk 'BEGIN { while (i++ < 400) printf "x" }')\"" 'the third line after the panic' 'error: test failed, to rerun pass `-p headwater-adapter --test main`'
    awk -v at="$at" 'BEGIN { while (i++ < 500) print at "test passing::case_" i " ... ok" }'
    log 'error: 1 target failed:' '    `-p headwater-adapter --test main`' '##[error]Process completed with exit code 101.' \
        '##[group]Run sudo umount "$RUNNER_TEMP/mount-point"' '##[endgroup]' '##[error]a line of the cleanup' 'Post job cleanup.'
}

printf '# two red checks, one of them red on the newest finished commit of main too\n'
new_case mixed
rows "runs.$head" '10|completed|failure|CI|1' '11|completed|failure|Engine tests (Windows)|2'
rows "checks.$head" '100|completed|failure|Engine tests|1|' '101|completed|failure|Engine tests (Windows)|2|' '102|completed|success|Site|1|' '107|completed|skipped|Deploy the site|1|' '108|completed|neutral|A neutral check|1|'
rows "runs.$m2" '20|completed|success|CI|3' '21|completed|failure|Engine tests (Windows)|4'
rows "checks.$m2" '200|completed|success|Engine tests|3|' '201|completed|failure|Engine tests (Windows)|4|'
engine_log > "$case_dir/log.100"
echo 'the Windows log' > "$case_dir/log.101"
run
same 'exit 1, and line 1 names the one check that main passes' '1|CI: red at Engine tests' "$status|$line"
same '  and line 2 is the head' "HEAD: $head" "$(result | sed -n 2p)"
same '  and the check that main fails is on the RED-ON-MAIN line, with the commit read' 'RED-ON-MAIN: Engine tests (Windows) (main bbbbbbb2)' "$(result | grep '^RED-ON-MAIN:')"
same '  and nowhere else' 1 "$(count 'Windows')"
same '  and there is one CHECK line, with its conclusion, log and URL' "CHECK: Engine tests${tab}failure${tab}$case_dir/out/ci-log-100.txt${tab}https://ci/job/100" "$(result | grep '^CHECK:')"
same '  and its excerpt opens on the log' "FAILED: Engine tests${tab}$case_dir/out/ci-log-100.txt" "$(result | grep '^FAILED:')"
same '  and holds the failing test from the middle, with no color and no carriage return' 1 "$(count '^  test fixtures::a_filtered_run_renders_the_recorded_json \.\.\. FAILED$')"
same '  and the panic with the two lines after it, and not the third' '1|1|1|0' "$(count 'panicked at crates')|$(count 'filtered.json moved')|$(count '^    left: "xxx')|$(count 'the third line after')"
same '  and the error line in the middle' 1 "$(count '^  error: test failed, to rerun')"
same '  and the first five lines of the step, and not the sixth' '1|1|0' "$(count '^     Compiling headwater-fetch v')|$(count 'headwater-sweep v')|$(count 'the sixth line')"
same '  and the last 25 lines of the step, to its error line' '22|1' "$(count 'passing::case_')|$(count '^  ##\[error\]Process completed with exit code 101\.$')"
same '  and no line of the step before, of the cleanup or of a timestamp' '0|0|0' "$(count 'the step before')|$(count 'the cleanup')|$(count '2026-12-28T')"
same '  and a long line is cut at 300 characters' '  303' "$(result | awk '{ if (length($0) > m) m = length($0) } END { print "  " m - 2 }')"
same '  and the whole log is on disk' "$(wc -l < "$case_dir/log.100")" "$(wc -l < "$case_dir/out/ci-log-100.txt" 2>/dev/null)"
same '  and the log of the check that main fails is not fetched' 0 "$(calls 'jobs/101')"
same '  and each read of the check runs asks for a page of 100' 'yes|0' "$([ "$(calls '/check-runs')" -ge 2 ] && echo yes)|$(grep '/check-runs' "$case_dir/calls" | grep -cv 'check-runs?per_page=100 ')"
same '  and nothing was written to GitHub' 0 "$(grep -cvE '^api [^ ]+( --jq .*)?$' "$case_dir/calls")"
same '  and the pull request, the condition, the red checks and the log are each read under a bound' 'pulls/77|pr-settled.sh|actions/runs|check-runs|jobs/100' "$(for part in pulls/77 pr-settled.sh actions/runs check-runs jobs/100; do grep -m1 -o -- "$part" "$case_dir/bounded"; done | paste -sd'|')"

printf '\n# green, and a green that arrives after some polls\n'
new_case green
rows "runs.$head" '10|completed|success|CI|1'
rows "checks.$head" '100|completed|success|Engine tests|1|'
run
same 'exit 0, and the file is the line and the head' "0|CI: green|HEAD: $head" "$status|$(result | paste -sd'|')"
same '  and stdout is line 1' 'CI: green' "$(cat "$case_dir/stdout")"
new_case later
rows "runs.$head" '10|completed|success|CI|1'
rows "runs.$head.2" '10|in_progress|-|CI|1'
rows "checks.$head" '100|completed|success|Engine tests|1|'
rows pulls nothing nothing "null unknown $head" "true clean $head"
run
same 'an empty answer, an uncomputed mergeable and an unfinished run are not yet: exit 0 at the end' '0|CI: green' "$status|$line"

printf '\n# every red check is red on main\n'
new_case on-main
rows "runs.$head" '11|completed|failure|Engine tests (Windows)|2' '10|completed|success|CI|1'
rows "checks.$head" '101|completed|failure|Engine tests (Windows)|2|' '100|completed|success|Engine tests|1|'
rows "runs.$m2" '21|completed|failure|Engine tests (Windows)|4'
rows "checks.$m2" '201|completed|failure|Engine tests (Windows)|4|'
run
same 'exit 3' '3|CI: red-on-main Engine tests (Windows)' "$status|$line"
same '  and no CHECK line, and no log fetched' '0|0' "$(count '^CHECK:')|$(calls '/logs')"
new_case comma
rows "runs.$head" '10|completed|failure|CI|1'
rows "checks.$head" '100|completed|failure|Build (linux, arm)|1|' '101|completed|failure|Build (linux, amd)|1|'
rows "runs.$m2" '20|completed|failure|CI|3'
rows "checks.$m2" '200|completed|failure|Build (linux, arm)|3|'
run
same 'a check with a comma in its name is matched whole' '1|CI: red at Build (linux, amd)|RED-ON-MAIN: Build (linux, arm) (main bbbbbbb2)' "$status|$line|$(result | grep '^RED-ON-MAIN:')"

printf '\n# the same workflow is red on main by another check\n'
new_case same-workflow
rows "runs.$head" '10|completed|failure|CI|1'
rows "checks.$head" '100|completed|failure|Engine tests|1|'
rows "runs.$m2" '20|completed|failure|CI|3'
rows "checks.$m2" '200|completed|failure|Site|3|'
run
same 'exit 1: a red workflow in common blocks nothing' '1|CI: red at Engine tests' "$status|$line"
same '  and no RED-ON-MAIN line' 0 "$(count '^RED-ON-MAIN:')"

printf '\n# a conflict, whatever the push run says\n'
new_case conflict
rows "runs.$head" '10|completed|success|CI|1'
rows "checks.$head" '100|completed|success|Engine tests|1|'
rows pulls "false dirty $head"
run
same 'mergeable false in two polls over a green push run: exit 4' '4|CI: conflict' "$status|$line"
same '  and CI is not read' 0 "$(calls 'actions/runs')"
new_case one-false
rows "runs.$head" '10|completed|success|CI|1'
rows "checks.$head" '100|completed|success|Engine tests|1|'
rows pulls "false dirty $head" "null unknown $head" "false dirty $head" "true clean $head"
run
same 'mergeable false in no two polls in a row is no conflict' '0|CI: green' "$status|$line"
new_case stale-false
rows "runs.$head" '10|completed|success|CI|1'
rows "checks.$head" '100|completed|success|Engine tests|1|'
rows pulls "false dirty $other" "false dirty $other" "true clean $head"
run
same 'mergeable false for the head before, then true for this one: no conflict' '0|CI: green' "$status|$line"
new_case false-apart
rows "runs.$head" '10|completed|success|CI|1'
rows "checks.$head" '100|completed|success|Engine tests|1|'
rows pulls "false dirty $head" "true clean $other" "false dirty $head" "true clean $head"
run
same 'another head between two polls that read false is no conflict' '0|CI: green' "$status|$line"
new_case false-inside
rows "runs.$head" '10|completed|success|CI|1'
rows "checks.$head" '100|completed|success|Engine tests|1|'
rows pulls "true clean $head" "false dirty $head"
run
same 'mergeable that turns false between the two reads of one poll is not green' '4|CI: conflict' "$status|$line"

printf '\n# a head that moved\n'
new_case moved
rows "runs.$head" '10|completed|success|CI|1'
rows "checks.$head" '100|completed|success|Engine tests|1|'
rows pulls "true clean $other"
run
same 'another head for three polls: exit 5, and a green on the old head is never read' "5|CI: moved $other|0" "$status|$line|$(calls 'actions/runs')"
same '  and it took three reads' 3 "$(calls 'pulls/77')"
new_case moved-back
rows "runs.$head" '10|completed|success|CI|1'
rows "checks.$head" '100|completed|success|Engine tests|1|'
rows pulls "true clean $other" "true clean $other" "null unknown $head" "true clean $other" "true clean $head"
run
same 'another head in no three polls in a row has not moved' '0|CI: green' "$status|$line"
new_case moved-inside
rows "runs.$head" '10|completed|success|CI|1'
rows "checks.$head" '100|completed|success|Engine tests|1|'
rows pulls "true clean $head" "true clean $other"
run
same 'a head that moves between the two reads of one poll is not green' "5|CI: moved $other" "$status|$line"

printf '\n# a wait that never ends\n'
new_case queued
rows "runs.$head" '10|in_progress|-|CI|1' '11|queued|-|Engine tests (Windows)|2'
rows "checks.$head" '100|completed|success|Engine tests|1|' '103|queued|-|Corpus and tools|1|'
began=$(date +%s)
POLL=20 LIMIT=1 run
same 'a queued job at the limit: exit 5, and each entry has its status' '5|CI: unfinished Corpus and tools (queued), workflow Engine tests (Windows) (queued)' "$status|$line"
same '  and the last sleep ends at the limit and not at the poll' yes "$([ $(($(date +%s) - began)) -lt 15 ] && echo yes)"
new_case never-computed
rows pulls "null unknown $head"
POLL=1 LIMIT=1 run
same 'a mergeable that is never computed at the limit: exit 5, and the line says so' '5|CI: unfinished mergeable is not computed' "$status|$line"
new_case no-run
POLL=1 START=1 run
same 'no run at all at the start limit: exit 5' '5|CI: unfinished no workflow run started' "$status|$line"
new_case late-start
rows "runs.$head" '10|in_progress|-|CI|1'
rows "runs.$head.1"
rows "checks.$head" '100|in_progress|-|Engine tests|1|'
POLL=1 START=2 LIMIT=4 run
same 'a run that started inside the start limit is held to the whole limit alone' '5|CI: unfinished Engine tests (in_progress)' "$status|$line"
new_case rerun
rows "runs.$head.1" '10|completed|failure|CI|1'
rows "checks.$head.1" '100|completed|failure|Engine tests|1|'
rows "runs.$head.2" '10|in_progress|-|CI|1'
rows "checks.$head.2" '109|in_progress|-|Engine tests|1|'
rows "runs.$head" '10|completed|success|CI|1'
rows "checks.$head" '109|completed|success|Engine tests|1|'
run
same 'a run that somebody starts again while the red is read is not yet' '0|CI: green' "$status|$line"
new_case rerun-done
rows "runs.$head.1" '10|completed|failure|CI|1'
rows "checks.$head.1" '100|completed|failure|Engine tests|1|'
rows "runs.$head" '10|completed|success|CI|1'
rows "checks.$head" '109|completed|success|Engine tests|1|'
run
same 'and a red that has turned green by the second read is read again' '0|CI: green' "$status|$line"

printf '\n# a cancelled check gives the builder nothing to repair\n'
new_case cancelled
rows "runs.$head" '10|completed|cancelled|CI|1'
rows "checks.$head" '100|completed|cancelled|Engine tests|1|'
run
same 'cancelled on a head that did not move: exit 5 and never 1' '5|CI: unfinished Engine tests (cancelled)' "$status|$line"
new_case three-cancelled
rows "runs.$head" '10|completed|cancelled|CI|1'
rows "checks.$head" '100|completed|cancelled|Engine tests|1|' '104|completed|cancelled|Site|1|' '103|completed|cancelled|Route|1|'
run
same 'and each cancelled check is named so' 'CI: unfinished Engine tests (cancelled), Site (cancelled), Route (cancelled)' "$line"
new_case cancelled-beside
rows "runs.$head" '10|completed|failure|CI|1'
rows "checks.$head" '100|completed|failure|Engine tests|1|' '104|completed|cancelled|Site|1|'
engine_log > "$case_dir/log.100"
log '##[group]Run a' '##[endgroup]' '##[error]The operation was canceled.' > "$case_dir/log.104"
run
same 'a failure beside a cancelled check: line 1 names the failure' '1|CI: red at Engine tests' "$status|$line"
same '  and the cancelled one has a CHECK line and no excerpt' "CHECK: Site${tab}cancelled${tab}-${tab}https://ci/job/104|1" "$(result | grep '^CHECK: Site')|$(count '^FAILED:')"
same '  and its log is not fetched, though it has one' 0 "$(calls 'jobs/104')"
new_case superseded
rows "runs.$head" '10|completed|cancelled|CI|1' '12|completed|failure|CI|5'
rows "checks.$head" '100|completed|cancelled|Site|1|' '105|completed|failure|Engine tests|5|'
engine_log > "$case_dir/log.105"
run
same 'the checks of a superseded run are not named' '1|CI: red at Engine tests|1' "$status|$line|$(count '^CHECK:')"
new_case twice
rows "runs.$head" '10|completed|failure|CI|1' '14|completed|failure|Nightly|8'
rows "checks.$head" '100|completed|failure|Engine tests|1|' '110|completed|failure|Engine tests|8|'
run
same 'one name red in two workflows is on line 1 once, with a CHECK line for each' '1|CI: red at Engine tests|2' "$status|$line|$(count '^CHECK: Engine tests')"

printf '\n# a red with no log to read\n'
new_case no-log
rows "runs.$head" '10|completed|failure|CI|1' '13|completed|failure|Preview the site|6'
rows "checks.$head" '100|completed|failure|Engine tests|1|' '106|completed|failure|Workers build|7|cloudflare'
run
same 'a 404 log, an outside check and a startup failure: exit 1, each named' '1|CI: red at Engine tests, Workers build, workflow Preview the site' "$status|$line"
same '  and each CHECK line has no log' "Engine tests${tab}failure${tab}-${tab}https://ci/job/100|Workers build${tab}failure${tab}-${tab}https://ci/job/106|workflow Preview the site${tab}failure${tab}-${tab}https://ci/run/13" "$(result | sed -n 's/^CHECK: //p' | paste -sd'|')"
same '  and the body says that the log could not be read' 1 "$(count '^  The log could not be read')"
same '  and no log of the outside check is asked for' 0 "$(calls 'jobs/106')"
same '  and the 404 body is in no log file' 0 "$(find "$case_dir/out" -name 'ci-log-*.txt' | grep -c .)"
new_case late-log
rows "runs.$head" '10|completed|failure|CI|1'
rows "checks.$head" '100|completed|failure|Engine tests|1|'
{ log '##[group]Run a' '##[endgroup]' "$(awk 'BEGIN { while (i++ < 299) printf "x" }')$(printf '\303\251') and more" '##[error]x'; } > "$case_dir/log.100"
: > "$case_dir/late.100"
run
same 'a log that is not there at the first read is asked for again' "1|FAILED: Engine tests${tab}$case_dir/out/ci-log-100.txt" "$status|$(result | grep '^FAILED:')"
same '  and a cut does not split a character' 1 "$(result | LC_ALL=C grep -c '^  x*\.\.\.$')"

printf '\n# an excerpt has a cap\n'
new_case capped
rows "runs.$head" '10|completed|failure|CI|1'
rows "checks.$head" '100|completed|failure|Engine tests|1|'
{ log '##[group]Run sh a-suite.sh' '##[endgroup]'
  awk -v at="$at" 'BEGIN { while (i++ < 200) print at "  FAIL case " i }'
  log '##[error]the suite left 3 entries' 'a line between' '##[error]Process completed with exit code 1.' 'Post job cleanup.' '##[error]a later one'
} > "$case_dir/log.100"
run
same '80 lines, the last of them the count that is left out' '80|1' "$(count '^  ')|$(count '^  (124 more matching lines are left out')"
same '  and a second error line of the same step ends it' '1|0' "$(count '^  ##\[error\]Process completed')|$(count 'a later one')"

printf '\n# the file of an earlier head is never read as this one\n'
new_case planted
rows "runs.$head" '10|in_progress|-|CI|1'
rows "checks.$head" '100|in_progress|-|Engine tests|1|'
echo 'CI: green' > "$case_dir/out/ci-result.md"
CASE=$case_dir PATH="$scratch/bin:$PATH" HW_CI_POLL=3 sh "$tool" 77 "$head" "$case_dir/out" > /dev/null 2>&1 &
pid=$!
tries=0
while [ "$(calls 'actions/runs')" -eq 0 ] && [ "$tries" -lt 100 ]; do sleep 0.1; tries=$((tries + 1)); done
kill -TERM "$pid" 2>/dev/null
wait "$pid" 2>/dev/null; status=$?
same 'a wait that ends by TERM leaves `CI: waiting`' "143|CI: waiting|HEAD: $head" "$status|$(result | paste -sd'|')"

printf '\n# a result that cannot be written is never a pass\n'
new_case unwritten
rows "runs.$head" '10|completed|success|CI|1'
rows "checks.$head" '100|completed|success|Engine tests|1|'
mkdir "$case_dir/out/ci-result.md.part"
run
same 'exit 6, with no call made' '6|0' "$status|$(calls .)"

printf '\n# refusals, each with exit 2 and no call made\n'
new_case refusals
refuse() { # <what> <argument>...
    what=$1; shift
    CASE=$case_dir PATH="$scratch/bin:$PATH" HW_CI_POLL="${POLL:-0}" HW_CI_LIMIT=2 sh "$tool" "$@" > /dev/null 2>&1; status=$?
    same "$what" 2 "$status"
}
refuse 'two arguments' 77 "$head"
refuse 'a pull request that is not a number' x7 "$head" "$case_dir/out"
refuse 'a short sha' 77 0123456 "$case_dir/out"
refuse 'a name in place of a sha' 77 HEAD "$case_dir/out"
refuse 'a scratch that is no directory' 77 "$head" "$case_dir/absent"
POLL=soon refuse 'a poll that is no number' 77 "$head" "$case_dir/out"
same '  and gh was never called' 0 "$(calls .)"

printf '\n%s passed, %s failed\n' "$passed" "$failed"
[ "$failed" -eq 0 ]
