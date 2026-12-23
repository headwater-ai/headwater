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
# It also reads `release.yml` and `engine-windows.yml` as text, because no pull
# request runs a release workflow (HW-PD-0012): the `publish` job needs the
# `gate` job, the `gate` job runs the script on the tag of the run, and the
# Windows workflow runs on every push to `main` with no filter, and each
# commit of `main` keeps its run. A copy of the two files with one edit holds each sentence.
#
# It needs `jq`, and `python3` with `PyYAML` for the two workflow files, and
# no network and no token. Without either it is red, never skipped. `gh` is a fake on `PATH` for the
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
    'release-gate: 01234567 refused' '^release-gate: CI on main: no push run of CI on main, only run 11 on build/2630-topic (push: success)$'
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
runs_json "11|$ci|pull_request|topic|completed|skipped" "12|$ci|push|topic|in_progress|-" "$win_green"
refused "two runs on a branch are each named with what they are" 'only run 11 on topic (pull_request: skipped), run 12 on topic (push: in_progress)$'

echo "a branch whose name only contains main is not main"
runs_json "11|$ci|push|maintenance|completed|success" "$win_green"
refused "a green push run on maintenance" 'no push run of CI on main, only run 11 on maintenance (push: success)$'
runs_json "11|$ci|push|not-main|completed|success" "$win_green"
refused "a green push run on not-main" 'no push run of CI on main'

echo "a conclusion that is not success is not green, whatever it is"
runs_json "11|$ci|push|main|completed|neutral" "$win_green"
refused "CI neutral on main" 'CI on main: run 11 concluded neutral'
runs_json "11|$ci|push|main|completed|timed_out" "$win_green"
refused "CI timed out on main" 'CI on main: run 11 concluded timed_out'
runs_json "$ci_green" "22|$win|push|main|completed|neutral"
refused "Windows neutral" 'Engine tests (Windows): run 22 concluded neutral'
runs_json "$ci_green" "22|$win|push|main|completed|timed_out"
refused "Windows timed out" 'Engine tests (Windows): run 22 concluded timed_out'

echo "a run on main that is not a push run does not count"
runs_json "11|$ci|pull_request|main|completed|success" "$win_green"
refused "a pull_request run whose head branch is named main" 'no push run of CI on main'
runs_json "11|$ci|push|-|completed|success" "$win_green"
refused "a push run with no head branch" 'no push run of CI on main'

echo "the path of the workflow decides, and its name does not"
runs_json "11|.github/workflows/other.yml|push|main|completed|success" "$win_green"
refused "a green run named CI from another file" 'no push run of CI on main'

runs_json "$ci_green" "22|.github/workflows/other-windows.yml|push|main|completed|success"
refused "a green run from another Windows file, with no run of engine-windows.yml" 'Engine tests (Windows): no run on this commit'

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

runs_json "$ci_green" "23|$win|workflow_dispatch|main|completed|success" "22|$win|push|main|completed|failure"
run "$full"; status=$?
if [ "$status" -eq 0 ] && grep -qx 'release-gate: Engine tests (Windows): run 23 success' "$scratch/out" && [ ! -s "$scratch/err" ]; then ok "a green run listed before a red one passes too, and the green run is the one named"; else bad "green then red Windows (exit $status)"; fi
runs_json "12|$ci|push|main|completed|success" "11|$ci|push|main|completed|failure" "$win_green"
run "$full"; status=$?
if [ "$status" -eq 0 ] && grep -qx 'release-gate: CI on main: run 12 success' "$scratch/out"; then ok "and so does a green CI run on main listed before a red one"; else bad "green then red CI (exit $status)"; fi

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
if [ "$(grep -c . "$scratch/err")" -eq 1 ]; then ok "  and it says nothing of a run it could not read"; else bad "  an API error was also read as an empty list"; fi
unset RUNS

echo "a tag or a short sha is resolved before the runs endpoint is asked"
runs_json "$ci_green" "$win_green"
run v9.9.9; s1=$?
asked=$(grep -c "head_sha=$full" "$log")
run 0123456; s2=$?
if [ "$s1" -eq 0 ] && [ "$s2" -eq 0 ] && [ "$asked" -eq 1 ] && grep -q "head_sha=$full" "$log"; then ok "the runs endpoint is asked with the full sha"; else bad "resolve (exit $s1, $s2)"; fi
if grep -q "actions/runs?head_sha=$full&per_page=100 " "$log"; then ok "  and for a page of 100 runs, because the default page of 30 can end before the run on main"; else bad "  the runs request names no page of 100: $(grep actions/runs "$log")"; fi

echo "no commit is a usage error, and one gh cannot resolve is refused"
run; s1=$?
run nonsense; s2=$?
if [ "$s1" -eq 2 ] && [ "$s2" -eq 1 ] && grep -q 'cannot resolve `nonsense`' "$scratch/err" && ! grep -q passes "$scratch/out"; then ok "exit 2 with no argument, exit 1 on an unknown ref"; else bad "refusal (exit $s1, $s2)"; fi
if ! grep -q 'actions/runs' "$log" && [ "$(grep -c . "$scratch/err")" -eq 1 ]; then ok "  and no run is asked for a commit that did not resolve"; else bad "  the runs endpoint was asked with no commit"; fi

# No pull request runs `release.yml` (HW-PD-0012), so the wiring is read from
# the text. `wiring <dir>` prints one line for each thing that is wrong in the
# two workflow files of <dir>, and nothing when the release is held.
wiring_py='
import sys
try:
    import yaml
except ImportError:
    print("PyYAML is not installed, so no workflow can be read")
    sys.exit(0)
d = sys.argv[1]
def load(name):
    try:
        with open(d + "/" + name) as f:
            doc = yaml.safe_load(f)
    except Exception as e:
        print(name + " cannot be read: " + str(e).splitlines()[0])
        return None
    if not isinstance(doc, dict):
        print(name + " is not a mapping")
        return None
    return doc
def needs(job):
    n = job.get("needs", [])
    return [n] if isinstance(n, str) else list(n or [])
rel = load("release.yml")
if rel is not None:
    jobs = rel.get("jobs") or {}
    gate = jobs.get("gate")
    if not isinstance(gate, dict):
        print("release.yml has no job `gate`")
    else:
        runs = [st for st in gate.get("steps") or [] if "release-gate.sh" in str(st.get("run", ""))]
        if len(runs) != 1 or str(runs[0].get("run", "")).strip() != "sh tools/ci/release-gate.sh \"$TAG\"":
            print("the `gate` job does not run `sh tools/ci/release-gate.sh \"$TAG\"` in one step, with nothing after it that could pass a refusal")
        else:
            env = runs[0].get("env") or {}
            if env.get("TAG") != "${{ needs.tag.outputs.tag }}":
                print("the gate step does not read the tag from the output of the `tag` job")
            if not env.get("GH_TOKEN"):
                print("the gate step sets no GH_TOKEN, so `gh` reads nothing and every release is refused")
        if "continue-on-error" in gate or any("continue-on-error" in st for st in gate.get("steps") or []):
            print("the `gate` job carries `continue-on-error`, so a refusal passes")
        if any("if" in st for st in runs):
            print("the gate step carries a condition, so it can skip and the job still passes")
        if "tag" not in needs(gate):
            print("the `gate` job does not need the `tag` job")
        if (gate.get("permissions") or {}).get("actions") != "read":
            print("the `gate` job does not ask for `actions: read`, so it cannot read a workflow run")
        pub = jobs.get("publish") or {}
        if gate.get("if") != pub.get("if"):
            print("the `gate` job and the `publish` job have different conditions, so one can run without the other")
        for name in ("gate", "publish"):
            cond = str((jobs.get(name) or {}).get("if", ""))
            if any(word in cond for word in ("always(", "failure(", "cancelled(", "success(")):
                print("the condition of the `" + name + "` job names a status function, so the job can run after a job it needs has failed")
    writers = 0
    for name, job in jobs.items():
        if not isinstance(job, dict):
            continue
        perms = job.get("permissions") or {}
        if isinstance(perms, dict) and perms.get("contents") == "write":
            writers += 1
            if "gate" not in needs(job):
                print("the job `" + name + "` writes to the repository and does not need `gate`")
    if writers == 0:
        print("no job of release.yml asks for `contents: write`, so this reader cannot find the job that creates the release")
    top = rel.get("permissions") or {}
    if not isinstance(top, dict) or top.get("contents") == "write":
        print("release.yml grants `contents: write` to every job, so a job outside `gate` can create a release")
win = load("engine-windows.yml")
if win is not None:
    on = win.get(True, win.get("on")) or {}
    push = on.get("push") if isinstance(on, dict) else None
    if not isinstance(push, dict) or push.get("branches") != ["main"]:
        print("engine-windows.yml does not run on a push to `main` and to no other branch")
    elif any(k in push for k in ("paths", "paths-ignore", "branches-ignore", "tags", "tags-ignore")):
        print("the push trigger of engine-windows.yml carries a filter, so a commit of `main` can have no Windows run")
    if not isinstance(on, dict) or "workflow_dispatch" not in on:
        print("engine-windows.yml has no `workflow_dispatch` trigger, so nobody can start the run that a refused commit needs")
    for name, job in (win.get("jobs") or {}).items():
        if isinstance(job, dict) and "if" in job:
            print("the job `" + name + "` of engine-windows.yml carries a condition, so a push to `main` can start a run that tests nothing")
    conc = win.get("concurrency") or {}
    if not isinstance(conc, dict) or conc.get("cancel-in-progress") != "${{ github.ref != \x27refs/heads/main\x27 }}":
        print("engine-windows.yml can cancel a run on `main`, so a commit of `main` can have no Windows run")
    elif conc.get("group") != "${{ github.workflow }}-${{ github.ref == \x27refs/heads/main\x27 && github.sha || github.ref }}":
        print("the concurrency group of engine-windows.yml does not name the commit on `main`, so a newer run can replace one that waits")
'
wiring() { python3 -c "$wiring_py" "$1" 2>&1; }

# `broken <case> <file> <sed program> <pattern>`: a copy of the two workflows
# with one edit is refused, and the line names what is wrong.
broken() {
    rm -rf "$scratch/wf"; mkdir -p "$scratch/wf"
    cp "$root/.github/workflows/release.yml" "$root/.github/workflows/engine-windows.yml" "$scratch/wf/"
    sed "$3" "$scratch/wf/$2" > "$scratch/wf/$2.new" && mv "$scratch/wf/$2.new" "$scratch/wf/$2"
    if cmp -s "$scratch/wf/$2" "$root/.github/workflows/$2"; then
        failed=$((failed + 1)); echo "  FAIL  $1: the edit changed nothing, so this case proves nothing"
        return
    fi
    got=$(wiring "$scratch/wf")
    if printf '%s\n' "$got" | grep -q -e "$4"; then passed=$((passed + 1)); echo "  ok    $1"
    else failed=$((failed + 1)); echo "  FAIL  $1"; echo "        got: $got"; fi
}

echo "release.yml runs the gate before it creates a release, and engine-windows.yml runs on main"
got=$(wiring "$root/.github/workflows")
if [ -z "$got" ]; then passed=$((passed + 1)); echo "  ok    the two workflows of this tree hold the release to the gate"
else failed=$((failed + 1)); echo "  FAIL  the workflows of this tree"; echo "        got: $got"; fi
broken "publish without gate in its needs is refused" release.yml \
    's/^    needs: \[tag, gate, build,/    needs: [tag, build,/' 'the job `publish` writes to the repository and does not need `gate`'
broken "a gate step that cannot fail is refused" release.yml \
    's/^        run: sh tools\/ci\/release-gate.sh "\$TAG"$/        run: sh tools\/ci\/release-gate.sh "$TAG" || true/' 'does not run `sh tools/ci/release-gate.sh'
broken "a gate job without actions: read is refused" release.yml \
    '/^      actions: read$/d' 'does not ask for `actions: read`'
broken "a gate that reads another tag than the one the run is about is refused" release.yml \
    's/^          TAG: \${{ needs.tag.outputs.tag }}$/          TAG: ${{ github.ref_name }}/' 'does not read the tag from the output'
broken "a gate step with no token is refused" release.yml \
    '/^          GH_TOKEN: \${{ github.token }}$/d' 'sets no GH_TOKEN'
broken "a gate job with no condition, beside a publish job with one, is refused" release.yml \
    '/^  gate:$/,/^  publish:$/{/^    if: /d;}' 'have different conditions'
broken "a gate step that a condition skips is refused" release.yml \
    's/^      - name: The full suite is green on the commit of the tag$/&\n        if: false/' 'the gate step carries a condition'
broken "always() on both gate and publish is refused, though the two conditions are still the same" release.yml \
    's/^    if: \(github.event_name == .push. || inputs.publish\)$/    if: always() \&\& (\1)/' 'the condition of the `publish` job names a status function'
broken "a workflow that lets every job write is refused" release.yml \
    's/^  contents: read$/  contents: write/' 'grants `contents: write` to every job'
broken "a Windows workflow with no push trigger is refused" engine-windows.yml \
    '/^  push:$/,/^    branches: \[main\]$/d' 'does not run on a push to `main`'
broken "a Windows push trigger on every branch is refused" engine-windows.yml \
    's/^    branches: \[main\]$/    branches: ["**"]/' 'does not run on a push to `main`'
broken "a path filter on the Windows push trigger is refused" engine-windows.yml \
    's/^    branches: \[main\]$/    branches: [main]\n    paths: ["engine\/**"]/' 'carries a filter'
broken "a Windows workflow that nobody can start by hand is refused" engine-windows.yml \
    '/^  workflow_dispatch:$/d' 'has no `workflow_dispatch` trigger'
broken "a Windows job that a condition skips on a push is refused" engine-windows.yml \
    's/^    name: Engine tests (Windows)$/&\n    if: github.event_name != "push"/' 'of engine-windows.yml carries a condition'
broken "a Windows run on main that a newer push cancels is refused" engine-windows.yml \
    's/^  cancel-in-progress: .*$/  cancel-in-progress: true/' 'can cancel a run on `main`'
broken "a Windows run on main that waits, and that a newer run replaces, is refused" engine-windows.yml \
    's/^  group: .*$/  group: ${{ github.workflow }}-${{ github.ref }}/' 'does not name the commit on `main`'

echo "$passed passed; $failed failed"
[ "$failed" -eq 0 ]
