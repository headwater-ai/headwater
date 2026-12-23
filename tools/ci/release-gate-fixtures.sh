#!/bin/sh
# SPDX-License-Identifier: Apache-2.0
#
# What holds `tools/ci/release-gate.sh` (#2630): a commit passes only with a
# completed `push` run of `.github/workflows/ci.yml` on `main` concluded
# `success` and a completed run of `.github/workflows/engine-windows.yml`
# concluded `success`. A green run on another branch, a red, running,
# cancelled or skipped run, an absent run, an API error and an empty answer
# each refuse, and the refusal names what is missing.
#
# Run it from anywhere:
#     sh tools/ci/release-gate-fixtures.sh
#
# It needs `jq` and no network and no token. `gh` is a fake on `PATH` for the
# length of this suite, in the shape `tools/run/ci-done-fixtures.sh` gives it:
# it logs its arguments, picks the raw response body of the endpoint it was
# asked for, and runs the script's own `--jq` program over that body with
# `jq -r`. So a change to a filter of the script fails a case here. A case
# writes a workflow run as `id|path|event|head_branch|status|conclusion`, with
# `-` for null, and `runs_json` turns the rows into the body of the runs
# endpoint. `RUNS=fail` makes the runs endpoint fail, and `RUNS=blank` makes
# it answer no bytes.

set -u

root=$(cd "$(dirname "$0")/../.." && pwd)
tool="$root/tools/ci/release-gate.sh"

if [ ! -f "$tool" ]; then
    echo "no script at \`tools/ci/release-gate.sh\`." >&2
    exit 1
fi
if ! command -v jq >/dev/null 2>&1; then
    echo "no \`jq\` on the path, and the fake \`gh\` of this suite runs the script's own \`--jq\` filters with it." >&2
    exit 1
fi

scratch=$(mktemp -d) || exit 1
trap 'rm -rf "$scratch"' EXIT HUP INT TERM

fakebin="$scratch/fakebin"
mkdir -p "$fakebin"
log="$scratch/gh.log"

full=0123456789abcdef0123456789abcdef01234567

cat > "$fakebin/gh" <<'EOF'
#!/bin/sh
printf '%s\n' "$*" >> "$LOG"
case "$*" in
    *"actions/runs?head_sha=0123456789abcdef0123456789abcdef01234567"*)
        [ "$RUNS" = fail ] && exit 1
        [ "$RUNS" = blank ] && exit 0
        body=$RUNS ;;
    *"actions/runs"*) body=$EMPTY ;;
    *"/commits/0123456 "* | *"/commits/v9.9.9 "* | *"/commits/0123456789abcdef0123456789abcdef01234567 "*) body=$COMMIT ;;
    *) exit 1 ;;
esac
filter=
prev=
for arg in "$@"; do
    [ "$prev" = "--jq" ] && filter=$arg
    prev=$arg
done
[ -n "$filter" ] || exit 1
jq -r "$filter" "$body"
EOF
chmod +x "$fakebin/gh"

runs="$scratch/runs.json"
commit="$scratch/commit.json"
empty="$scratch/empty.json"
printf '{"sha": "%s", "commit": {"message": "a commit"}}\n' "$full" > "$commit"
echo '{"total_count": 0, "workflow_runs": []}' > "$empty"

ci=.github/workflows/ci.yml
win=.github/workflows/engine-windows.yml

# Each argument is one workflow run row. The name is the one each workflow
# file states, and a row of another path is named `CI` too, so that a case
# can hold that the path decides and the name does not.
runs_json() {
    printf '%s\n' "$@" | jq -R -s --arg sha "$full" --arg win "$win" '
        {workflow_runs: [split("\n")[] | select(length > 0) | split("|") | map(if . == "-" then null else . end)
            | {id: (.[0] | tonumber), path: .[1], name: (if .[1] == $win then "Engine tests (Windows)" else "CI" end),
               event: .[2], head_branch: .[3], head_sha: $sha, status: .[4], conclusion: .[5]}]}
        | .total_count = (.workflow_runs | length)' > "$runs"
}

passed=0
failed=0

run() {
    : > "$log"
    PATH="$fakebin:$PATH" LOG="$log" RUNS="${RUNS:-$runs}" COMMIT="$commit" EMPTY="$empty" sh "$tool" "$@" > "$scratch/out" 2> "$scratch/err"
}

ok() { passed=$((passed + 1)); echo "  ok    $1"; }
bad() { failed=$((failed + 1)); echo "  FAIL  $1"; echo "        out: $(cat "$scratch/out")"; echo "        err: $(cat "$scratch/err")"; }

# `refused <case> <pattern>...`: exit 1, no `passes` line, and each pattern on
# standard error.
refused() {
    name=$1; shift
    run "$full"; status=$?
    good=1
    [ "$status" -eq 1 ] || good=0
    grep -q 'passes' "$scratch/out" && good=0
    for pattern in "$@"; do
        grep -q -e "$pattern" "$scratch/err" || good=0
    done
    if [ "$good" -eq 1 ]; then ok "$name"; else bad "$name (exit $status)"; fi
}

win_green="22|$win|push|main|completed|success"
ci_green="11|$ci|push|main|completed|success"

# DECISIVE (#2630): the steps that left the pull request run on `main` alone.
# A commit whose CI is green on its branch and has no run on `main` has never
# run them, and a release of it ships what no step tested.
echo "a commit whose CI run is green on a branch and absent on main is refused"
runs_json "11|$ci|push|build/2630-topic|completed|success" "$win_green"
refused "green on a branch, no run on main: refused, and the branch run is named" \
    'release-gate: 01234567 refused' 'no push run of CI on main' 'run 11 on build/2630-topic'
if ! grep -q 'Windows' "$scratch/err"; then ok "  and the Windows run, which is green, is not named as missing"; else bad "  the green Windows run was named"; fi

echo "both runs green passes"
runs_json "$ci_green" "$win_green"
run "$full"; status=$?
if [ "$status" -eq 0 ] && grep -qx 'release-gate: 01234567 passes' "$scratch/out" \
    && grep -qx 'release-gate: CI on main: run 11 success' "$scratch/out" \
    && grep -qx 'release-gate: Engine tests (Windows): run 22 success' "$scratch/out" && [ ! -s "$scratch/err" ]; then
    ok "exit 0, and each run it read is named"
else bad "both green (exit $status)"; fi

echo "the CI run on main red, in progress, cancelled or skipped is refused"
runs_json "11|$ci|push|main|completed|failure" "$win_green"
refused "red on main" 'CI on main: run 11 concluded failure'
runs_json "11|$ci|push|main|in_progress|-" "$win_green"
refused "in progress on main" 'CI on main: run 11 is in_progress'
runs_json "11|$ci|push|main|queued|-" "$win_green"
refused "queued on main" 'CI on main: run 11 is queued'
runs_json "11|$ci|push|main|completed|cancelled" "$win_green"
refused "cancelled on main" 'CI on main: run 11 concluded cancelled'
runs_json "11|$ci|push|main|completed|skipped" "$win_green"
refused "skipped on main" 'CI on main: run 11 concluded skipped'
runs_json "11|$ci|push|main|completed|-" "$win_green"
refused "completed with no conclusion on main" 'CI on main: run 11 concluded -'

echo "a red run on main beside a green run on a branch is refused"
runs_json "11|$ci|push|main|completed|failure" "12|$ci|push|topic|completed|success" "$win_green"
refused "the branch run answers nothing for main" 'CI on main: run 11 concluded failure'

echo "a run on main that is not a push run does not count"
runs_json "11|$ci|pull_request|main|completed|success" "$win_green"
refused "a pull_request run whose head branch is named main" 'no push run of CI on main'
runs_json "11|$ci|push|-|completed|success" "$win_green"
refused "a push run with no head branch" 'no push run of CI on main'

echo "the path of the workflow decides, and its name does not"
runs_json "11|.github/workflows/other.yml|push|main|completed|success" "$win_green"
refused "a green run named CI from another file" 'no push run of CI on main'

echo "the Windows run red, running, cancelled, skipped or absent is refused"
runs_json "$ci_green" "22|$win|push|main|completed|failure"
refused "Windows red" 'Engine tests (Windows): run 22 concluded failure'
if ! grep -q 'CI on main' "$scratch/err"; then ok "  and the green CI run is not named as missing"; else bad "  the green CI run was named"; fi
runs_json "$ci_green" "22|$win|push|main|in_progress|-"
refused "Windows in progress" 'Engine tests (Windows): run 22 is in_progress'
runs_json "$ci_green" "22|$win|push|main|completed|cancelled"
refused "Windows cancelled" 'Engine tests (Windows): run 22 concluded cancelled'
runs_json "$ci_green" "22|$win|push|main|completed|skipped"
refused "Windows skipped" 'Engine tests (Windows): run 22 concluded skipped'
runs_json "$ci_green"
refused "Windows absent" 'Engine tests (Windows): no run on this commit'

echo "a Windows run a person started on the commit counts, and a later green run answers an earlier red one"
runs_json "$ci_green" "22|$win|push|main|completed|cancelled" "23|$win|workflow_dispatch|main|completed|success"
run "$full"; status=$?
if [ "$status" -eq 0 ] && grep -qx 'release-gate: Engine tests (Windows): run 23 success' "$scratch/out"; then ok "a workflow_dispatch run concluded success passes"; else bad "dispatch Windows (exit $status)"; fi

echo "both missing names both"
runs_json "11|$ci|push|topic|completed|success"
refused "neither requirement met" 'no push run of CI on main' 'Engine tests (Windows): no run on this commit'

echo "nothing reads as green by default"
runs_json
refused "an empty list of runs" 'no push run of CI on main' 'Engine tests (Windows): no run on this commit'
RUNS=blank
refused "an answer of no bytes" 'no push run of CI on main' 'Engine tests (Windows): no run on this commit'
RUNS=fail
refused "an API error on the runs endpoint" 'the workflow runs of 01234567 could not be read'
unset RUNS

echo "a tag or a short sha is resolved before the runs endpoint is asked"
runs_json "$ci_green" "$win_green"
run v9.9.9; s1=$?
asked=$(grep -c "head_sha=$full" "$log")
run 0123456; s2=$?
if [ "$s1" -eq 0 ] && [ "$s2" -eq 0 ] && [ "$asked" -eq 1 ] && grep -q "head_sha=$full" "$log"; then ok "the runs endpoint is asked with the full sha"; else bad "resolve (exit $s1, $s2)"; fi

echo "no commit is a usage error, and one gh cannot resolve is refused"
run; s1=$?
run nonsense; s2=$?
if [ "$s1" -eq 2 ] && [ "$s2" -eq 1 ] && grep -q 'cannot resolve `nonsense`' "$scratch/err" && ! grep -q passes "$scratch/out"; then ok "exit 2 with no argument, exit 1 on an unknown ref"; else bad "refusal (exit $s1, $s2)"; fi

echo "$passed passed; $failed failed"
[ "$failed" -eq 0 ]
