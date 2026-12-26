#!/bin/sh
# What holds `tools/run/ci-done.sh`: a commit with no workflow run, a running
# workflow, or a check run still going is not finished; a finished commit is
# reported green or red by name and red still exits 0; a cancelled run that
# another run of the same workflow on the same commit superseded is left out,
# with its check runs, and a lone cancelled run stays red; a required check
# with only skipped runs is not finished, and a pull_request run supersedes no
# cancelled push run; a short sha is
# resolved before the runs endpoint is asked; and the legacy combined-status
# endpoint, which answers `pending` forever on this repository, is never read.
#
# Run it from anywhere:
#     sh tools/run/ci-done-fixtures.sh
#
# It needs `jq` and no network and no token. `gh` is a fake on `PATH` for the
# length of this suite. It logs its arguments, picks the raw response body of
# the endpoint it was asked for, takes the program after `--jq`, and runs it
# with `jq -r` over that body. So every case that reaches `gh` runs the
# script's own filter, and a change to a filter fails a case here. A case
# writes a workflow run as `id|status|conclusion|name|check_suite_id|head_branch`,
# with `|event` after it when the event is not `push`,
# and a check run as `status|conclusion|name|check_suite.id`, and `runs_json`
# and `checks_json` turn the rows into the JSON body of the runs endpoint and
# of the check-runs endpoint, with `null` for each `-`. The ruleset is a fixed
# body that requires two checks, and `RULES` names another one.

set -u

root=$(cd "$(dirname "$0")/../.." && pwd)
tool="$root/tools/run/ci-done.sh"

if [ ! -f "$tool" ]; then
    echo "no script at \`tools/run/ci-done.sh\`." >&2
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
    *"/commits/0123456"*"/check-runs"*) body=$CHECKS ;;
    *"actions/runs?head_sha=0123456789abcdef0123456789abcdef01234567"*) body=$RUNS ;;
    *"actions/runs"*) body=$EMPTY ;;
    *"rules/branches/main "*) body=$RULES ;;
    *"/commits/0123456 "* | *"/commits/0123456789abcdef0123456789abcdef01234567 "*) body=$COMMIT ;;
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
checks="$scratch/checks.json"
commit="$scratch/commit.json"
empty="$scratch/empty.json"
printf '{"sha": "%s", "commit": {"message": "a commit"}}\n' "$full" > "$commit"
echo '{"total_count": 0, "workflow_runs": []}' > "$empty"
rules="$scratch/rules.json"
echo '[{"type": "deletion"}, {"type": "required_status_checks", "parameters": {"required_status_checks": [{"context": "Engine tests"}, {"context": "headwater check (advisory)"}]}}]' > "$rules"

# Each argument is one workflow run row, with `|` between fields and `-` for
# null. It writes the body of `actions/runs?head_sha=`.
runs_json() {
    printf '%s\n' "$@" | jq -R -s --arg sha "$full" '
        {workflow_runs: [split("\n")[] | select(length > 0) | split("|") | map(if . == "-" then null else . end)
            | {id: (.[0] | tonumber), name: .[3], head_branch: .[5], head_sha: $sha, event: (.[6] // "push"), status: .[1], conclusion: .[2],
               check_suite_id: (.[4] | if . == null then null else tonumber end)}]}
        | .total_count = (.workflow_runs | length)' > "$runs"
}

# Each argument is one check run row, with `|` between fields and `-` for
# null. It writes the body of `commits/<sha>/check-runs`.
checks_json() {
    printf '%s\n' "$@" | jq -R -s --arg sha "$full" '
        {check_runs: [split("\n")[] | select(length > 0) | split("|") | map(if . == "-" then null else . end)
            | {head_sha: $sha, status: .[0], conclusion: .[1], name: .[2],
               check_suite: (.[3] | if . == null then null else {id: tonumber} end)}]}
        | .total_count = (.check_runs | length)' > "$checks"
}

passed=0
failed=0

run() {
    : > "$log"
    PATH="$fakebin:$PATH" LOG="$log" RUNS="$runs" CHECKS="$checks" COMMIT="$commit" EMPTY="$empty" RULES="${RULES:-$rules}" sh "$tool" "$@" > "$scratch/out" 2> "$scratch/err"
}

ok() { passed=$((passed + 1)); echo "  ok    $1"; }
bad() { failed=$((failed + 1)); echo "  FAIL  $1"; echo "        out: $(cat "$scratch/out")"; echo "        err: $(cat "$scratch/err")"; }

echo "a commit with no workflow run is not finished"
runs_json; checks_json
run "$full"; status=$?
if [ "$status" -eq 1 ] && grep -q 'no workflow run yet' "$scratch/err"; then ok "no run: exit 1, and the line says a conflicting pull request starts none"; else bad "no run (exit $status)"; fi

echo "a workflow still running is not finished, whatever its check runs say"
runs_json '11|in_progress|-|CI|9011|main'
checks_json 'completed|success|Lint|9011'
run "$full"; status=$?
if [ "$status" -eq 1 ] && grep -q '0 of 1 workflow runs and 1 of 1 check runs' "$scratch/err"; then ok "a running workflow behind finished check runs holds the wait"; else bad "running workflow (exit $status)"; fi

echo "a check run from outside Actions still going is not finished"
runs_json '11|completed|success|CI|9011|main'
checks_json 'completed|success|Lint|9011' 'in_progress|-|Workers Builds|9099'
run "$full"; status=$?
if [ "$status" -eq 1 ] && grep -q '1 of 1 workflow runs and 1 of 2 check runs' "$scratch/err"; then ok "a pending external check holds the wait"; else bad "external check (exit $status)"; fi

echo "a finished green commit exits 0 and names its run"
runs_json '11|completed|success|CI|9011|main' '12|completed|skipped|CI|9012|main'
checks_json 'completed|success|Lint|9011' 'completed|success|Engine tests|9011' 'completed|skipped|Engine tests|9012' 'completed|skipped|Deploy the site|9011'
run "$full"; status=$?
if [ "$status" -eq 0 ] && grep -q '^run 11 success CI$' "$scratch/out" && grep -q 'ci-done: 01234567 green' "$scratch/out"; then ok "green, with a skipped duplicate run and a skipped check that no rule requires"; else bad "green (exit $status)"; fi

echo "a finished red commit exits 0 and names what failed"
runs_json '11|completed|failure|CI|9011|main'
checks_json 'completed|success|Lint|9011' 'completed|failure|Engine tests|9011'
run "$full"; status=$?
if [ "$status" -eq 0 ] && grep -q 'ci-done: 01234567 red: Engine tests, workflow CI' "$scratch/out"; then ok "red ends the wait and names the check and the workflow"; else bad "red (exit $status)"; fi

echo "a workflow that failed before any job is red"
runs_json '11|completed|startup_failure|CI|9011|main'
checks_json
run "$full"; status=$?
if [ "$status" -eq 0 ] && grep -q 'red: workflow CI' "$scratch/out"; then ok "a startup failure with no check run is red"; else bad "startup failure (exit $status)"; fi

# d5aa24bd, run 20260924-0411: the merge commit of main was also the head of
# fix/809-derived-check-attr, whose CI run was cancelled. The main run passed,
# and the cancelled run's suite still carried two cancelled check runs.
echo "a cancelled run that a passed run of the same workflow superseded is not red (d5aa24bd)"
runs_json '11|completed|success|CI|9011|main' '12|completed|cancelled|CI|9012|fix/809-derived-check-attr'
checks_json 'completed|success|Lint|9011' 'completed|success|Engine tests|9011' 'completed|success|headwater check (advisory)|9011' \
    'completed|cancelled|Engine tests|9012' 'completed|cancelled|headwater check (advisory)|9012'
run "$full"; status=$?
if [ "$status" -eq 0 ] && grep -qx 'ci-done: 01234567 green' "$scratch/out" && grep -qx 'run 12 cancelled CI (superseded, fix/809-derived-check-attr)' "$scratch/out"; then ok "d5aa24bd: green, and the dropped run is named as superseded"; else bad "d5aa24bd (exit $status)"; fi

echo "a superseded run with no branch is named with branch -"
runs_json '11|completed|success|CI|9011|main' '12|completed|cancelled|CI|9012|-'
checks_json 'completed|success|Lint|9011' 'completed|cancelled|Lint|9012'
run "$full"; status=$?
if [ "$status" -eq 0 ] && grep -qx 'ci-done: 01234567 green' "$scratch/out" && grep -qx 'run 12 cancelled CI (superseded, -)' "$scratch/out"; then ok "a null head_branch reads as -"; else bad "null branch (exit $status)"; fi

echo "a lone cancelled run stays red"
runs_json '11|completed|cancelled|CI|9011|main'
checks_json 'completed|cancelled|Engine tests|9011'
run "$full"; status=$?
if [ "$status" -eq 0 ] && grep -qx 'ci-done: 01234567 red: Engine tests, workflow CI' "$scratch/out" && ! grep -q superseded "$scratch/out"; then ok "a lone cancelled run is red and not called superseded"; else bad "lone cancelled (exit $status)"; fi

echo "two cancelled runs of one workflow supersede neither"
runs_json '11|completed|cancelled|CI|9011|main' '12|completed|cancelled|CI|9012|topic'
checks_json 'completed|cancelled|Engine tests|9011' 'completed|cancelled|Lint|9012'
run "$full"; status=$?
if [ "$status" -eq 0 ] && grep -q 'red: Engine tests, Lint, workflow CI, workflow CI' "$scratch/out" && ! grep -q superseded "$scratch/out"; then ok "two cancelled runs stay red"; else bad "two cancelled (exit $status)"; fi

echo "a passed run of another workflow does not supersede a cancelled one"
runs_json '11|completed|success|Docs|9011|main' '12|completed|cancelled|CI|9012|main'
checks_json 'completed|success|Build site|9011' 'completed|cancelled|Engine tests|9012'
run "$full"; status=$?
if [ "$status" -eq 0 ] && grep -q 'red: Engine tests, workflow CI' "$scratch/out" && ! grep -q superseded "$scratch/out"; then ok "only a run of the same workflow supersedes"; else bad "other workflow (exit $status)"; fi

echo "a skipped run of the same workflow ran nothing and supersedes nothing"
runs_json '11|completed|skipped|CI|9011|main' '12|completed|cancelled|CI|9012|topic'
checks_json 'completed|cancelled|Engine tests|9012'
run "$full"; status=$?
if [ "$status" -eq 0 ] && grep -qx 'ci-done: 01234567 red: Engine tests, workflow CI' "$scratch/out" && ! grep -q superseded "$scratch/out"; then ok "a skipped sibling leaves the cancelled run red"; else bad "skipped sibling (exit $status)"; fi

echo "a failed run of the same workflow supersedes the cancelled one and stays red"
runs_json '11|completed|failure|CI|9011|main' '12|completed|cancelled|CI|9012|topic'
checks_json 'completed|failure|Engine tests|9011' 'completed|cancelled|Lint|9012'
run "$full"; status=$?
if [ "$status" -eq 0 ] && grep -qx 'ci-done: 01234567 red: Engine tests, workflow CI' "$scratch/out"; then ok "the failure is red, the superseded run and its check are not named"; else bad "failed sibling (exit $status)"; fi

echo "a completed run with no conclusion did not run, and supersedes nothing"
runs_json '11|completed|-|CI|9011|main' '12|completed|cancelled|CI|9012|topic'
checks_json 'completed|cancelled|Engine tests|9012'
run "$full"; status=$?
if [ "$status" -eq 0 ] && grep -qx 'ci-done: 01234567 red: Engine tests, workflow CI, workflow CI' "$scratch/out" && ! grep -q superseded "$scratch/out"; then ok "a null conclusion is -, and - never supersedes"; else bad "null conclusion (exit $status)"; fi

echo "a run on any branch supersedes, not only a run on main"
runs_json '11|completed|cancelled|CI|9011|hw/a' '12|completed|success|CI|9012|hw/b'
checks_json 'completed|cancelled|Engine tests|9011' 'completed|success|Engine tests|9012'
run "$full"; status=$?
if [ "$status" -eq 0 ] && grep -qx 'ci-done: 01234567 green' "$scratch/out" && grep -qx 'run 11 cancelled CI (superseded, hw/a)' "$scratch/out"; then ok "two feature branches: the cancelled one is superseded"; else bad "any branch (exit $status)"; fi

echo "a superseded run with no check suite drops no check that also has none"
runs_json '11|completed|success|CI|9011|main' '12|completed|cancelled|CI|-|topic'
checks_json 'completed|success|Lint|9011' 'completed|failure|Workers Builds|-'
run "$full"; status=$?
if [ "$status" -eq 0 ] && grep -qx 'ci-done: 01234567 red: Workers Builds' "$scratch/out"; then ok "a missing suite id is never a key: the external failure stays red"; else bad "null suite (exit $status)"; fi

# The pull_request run of a same-repository branch skips the engine suite,
# and pre-pr.sh leaves that suite to CI. So with no push run on the commit,
# nothing has run it, and every entry GitHub lists is complete.
echo "a required check whose only run was skipped is not finished"
runs_json '11|completed|success|CI|9011|topic|pull_request'
checks_json 'completed|success|Route|9011' 'completed|skipped|Engine tests|9011' 'completed|skipped|headwater check (advisory)|9011' 'completed|skipped|Deploy the site|9011'
run "$full"; status=$?
if [ "$status" -eq 1 ] && [ ! -s "$scratch/out" ] && grep -q 'only skipped runs: Engine tests, headwater check (advisory)\. ' "$scratch/err"; then ok "no push run: exit 1, and both skipped required checks are named"; else bad "skipped only (exit $status)"; fi
RULES="$scratch/no-such-ruleset"
run "$full"; status=$?
if [ "$status" -eq 1 ] && grep -q 'could not be read' "$scratch/err"; then ok "a ruleset that cannot be read is not finished"; else bad "unreadable ruleset (exit $status)"; fi
unset RULES

echo "a pull_request run does not supersede a cancelled push run"
runs_json '11|completed|success|CI|9011|topic|pull_request' '12|completed|cancelled|CI|9012|topic'
checks_json 'completed|success|Route|9011' 'completed|skipped|Engine tests|9011' 'completed|cancelled|Engine tests|9012'
run "$full"; status=$?
if [ "$status" -eq 0 ] && grep -qx 'ci-done: 01234567 red: Engine tests, workflow CI' "$scratch/out" && ! grep -q superseded "$scratch/out"; then ok "the cancelled suite is red, not dropped"; else bad "cancelled push run (exit $status)"; fi
runs_json '11|completed|success|CI|9011|topic' '12|completed|cancelled|CI|9012|topic|pull_request' '13|completed|cancelled|Preview|9013|topic|pull_request' '14|completed|success|Preview|9014|topic|pull_request'
checks_json 'completed|success|Engine tests|9011' 'completed|cancelled|Route|9012' 'completed|cancelled|Preview the site|9013' 'completed|success|Preview the site|9014'
run "$full"; status=$?
if [ "$status" -eq 0 ] && grep -qx 'ci-done: 01234567 green' "$scratch/out" && [ "$(grep -c superseded "$scratch/out")" -eq 2 ]; then ok "a push run and a pull_request run each supersede a cancelled pull_request run"; else bad "cancelled pull_request run (exit $status)"; fi

# #2630: `integrate.sh ready` waited on `Engine tests (Windows)`, which no rule
# requires, for 7 minutes after both required checks were green on PR #2606.
# `--required` takes that wait away and hides no failure it can already see.
win_running='12|in_progress|-|Engine tests (Windows)|9012|topic|pull_request'
echo "--required: both required checks green and the Windows run in progress is finished and green"
runs_json '11|completed|success|CI|9011|topic' "$win_running"
checks_json 'completed|success|Route|9011' 'completed|success|Engine tests|9011' 'completed|success|headwater check (advisory)|9011' 'in_progress|-|Engine tests (Windows)|9012'
run --required "$full"; status=$?
if [ "$status" -eq 0 ] && grep -qx 'ci-done: 01234567 green' "$scratch/out" && [ "$(tail -n 1 "$scratch/out")" = 'ci-done: 01234567 green' ] \
    && grep -qx 'run 12 in_progress Engine tests (Windows) (not waited on: no rule requires a check of it)' "$scratch/out" \
    && ! grep -q '^check ' "$scratch/out"; then
    ok "green, the last line is the verdict, and the run it did not wait on is printed once, without its check"
else bad "--required with an optional run in progress (exit $status)"; fi
run "$full" --required; s1=$?
if [ "$s1" -eq 0 ] && grep -qx 'ci-done: 01234567 green' "$scratch/out"; then ok "the flag is read after the commit too"; else bad "--required after the commit (exit $s1)"; fi
run "$full"; status=$?
if [ "$status" -eq 1 ] && grep -q '1 of 2 workflow runs and 3 of 4 check runs' "$scratch/err"; then ok "the default mode still waits on the same commit"; else bad "default mode on the same commit (exit $status)"; fi

echo "--required: an optional run that has completed red is still red"
runs_json '11|completed|success|CI|9011|topic' '12|completed|failure|Engine tests (Windows)|9012|topic|pull_request'
checks_json 'completed|success|Engine tests|9011' 'completed|success|headwater check (advisory)|9011' 'completed|failure|Engine tests (Windows)|9012'
run --required "$full"; status=$?
if [ "$status" -eq 0 ] && grep -qx 'ci-done: 01234567 red: Engine tests (Windows), workflow Engine tests (Windows)' "$scratch/out"; then ok "the mode hides no failure it can already see"; else bad "--required with an optional run red (exit $status)"; fi

echo "--required: a required check red beside an optional run in progress is red at once"
runs_json '11|completed|failure|CI|9011|topic' "$win_running"
checks_json 'completed|failure|Engine tests|9011' 'completed|success|headwater check (advisory)|9011' 'in_progress|-|Engine tests (Windows)|9012'
run --required "$full"; status=$?
if [ "$status" -eq 0 ] && grep -qx 'ci-done: 01234567 red: Engine tests, workflow CI' "$scratch/out"; then ok "red, and the running optional run is not named as a failure"; else bad "--required red required check (exit $status)"; fi

echo "--required: no required context complete yet is not finished"
runs_json '11|in_progress|-|CI|9011|topic' "$win_running"
checks_json 'completed|success|Route|9011' 'in_progress|-|Engine tests|9011' 'in_progress|-|headwater check (advisory)|9011' 'in_progress|-|Engine tests (Windows)|9012'
run --required "$full"; status=$?
if [ "$status" -eq 1 ] && [ ! -s "$scratch/out" ] && grep -q '0 of 2 workflow runs and 1 of 4 check runs' "$scratch/err"; then ok "every run holds the wait, as in the default mode"; else bad "--required with nothing required complete (exit $status)"; fi
checks_json 'completed|success|Route|9011'
run --required "$full"; status=$?
if [ "$status" -eq 1 ] && grep -q '0 of 2 workflow runs' "$scratch/err"; then ok "a required job behind needs: with no check run yet holds every run"; else bad "--required with no required check run (exit $status)"; fi

echo "--required: one required context complete and the other running is not finished"
runs_json '11|in_progress|-|CI|9011|topic' "$win_running"
checks_json 'completed|success|Engine tests|9011' 'in_progress|-|headwater check (advisory)|9011' 'in_progress|-|Engine tests (Windows)|9012'
run --required "$full"; status=$?
if [ "$status" -eq 1 ] && grep -q '0 of 2 workflow runs and 1 of 3 check runs' "$scratch/err"; then ok "each required context wants a completed run before a wait is taken away"; else bad "--required with one required context running (exit $status)"; fi

echo "--required: a second run of the workflow that owns a required check holds the wait"
runs_json '11|completed|success|CI|9011|topic' '13|in_progress|-|CI|9013|other'
checks_json 'completed|success|Engine tests|9011' 'completed|success|headwater check (advisory)|9011'
run --required "$full"; status=$?
if [ "$status" -eq 1 ] && grep -q '1 of 2 workflow runs' "$scratch/err"; then ok "its required jobs have no check run yet, and it is still waited on"; else bad "--required with a second CI run (exit $status)"; fi
runs_json '11|completed|success|CI|9011|topic' '13|in_progress|-|Preview|9013|topic'
checks_json 'completed|success|Engine tests|9011' 'completed|success|headwater check (advisory)|9011' 'in_progress|-|Engine tests|9013'
run --required "$full"; status=$?
if [ "$status" -eq 1 ] && grep -q '1 of 2 workflow runs' "$scratch/err"; then ok "a run of any workflow whose check suite owns a required check run holds the wait"; else bad "--required with a required check in another suite (exit $status)"; fi

echo "--required: a check run in progress that a required context names, or beside one in its suite, holds the wait"
runs_json '11|completed|success|CI|9011|topic'
checks_json 'completed|success|Engine tests|9011' 'completed|success|headwater check (advisory)|9011' 'in_progress|-|Engine tests|-'
run --required "$full"; status=$?
if [ "$status" -eq 1 ] && grep -q '1 of 1 workflow runs and 2 of 3 check runs' "$scratch/err"; then ok "a second run of a required check with no suite is waited on"; else bad "--required with a required check in progress and no suite (exit $status)"; fi
checks_json 'completed|success|Engine tests|9011' 'completed|success|headwater check (advisory)|9011' 'in_progress|-|Lint|9011'
run --required "$full"; status=$?
if [ "$status" -eq 1 ] && grep -q '1 of 1 workflow runs and 2 of 3 check runs' "$scratch/err"; then ok "a check in progress in the suite of a required check is waited on"; else bad "--required with a check in progress in a required suite (exit $status)"; fi

echo "--required: a running run with no check suite cannot be read, so it holds the wait"
runs_json '11|completed|success|CI|9011|topic' '12|in_progress|-|Engine tests (Windows)|-|topic|pull_request'
checks_json 'completed|success|Engine tests|9011' 'completed|success|headwater check (advisory)|9011'
run --required "$full"; status=$?
if [ "$status" -eq 1 ] && grep -q '1 of 2 workflow runs' "$scratch/err"; then ok "a missing suite id is a doubt, and a doubt waits"; else bad "--required with no suite id (exit $status)"; fi

echo "--required: a check from outside Actions that no rule requires is not waited on"
runs_json '11|completed|success|CI|9011|topic'
checks_json 'completed|success|Engine tests|9011' 'completed|success|headwater check (advisory)|9011' 'in_progress|-|Workers Builds|9099' 'queued|-|Another bot|-'
run --required "$full"; status=$?
if [ "$status" -eq 0 ] && grep -qx 'ci-done: 01234567 green' "$scratch/out" && grep -qx 'check Workers Builds in_progress (not waited on: no rule requires it)' "$scratch/out" \
    && grep -qx 'check Another bot queued (not waited on: no rule requires it)' "$scratch/out"; then ok "green, and each check it did not wait on is printed"; else bad "--required with an external check (exit $status)"; fi

echo "--required: a missing suite id is never the key of a required suite"
runs_json '11|completed|success|CI|9011|topic'
checks_json 'completed|success|Engine tests|-' 'completed|success|headwater check (advisory)|9011' 'in_progress|-|Workers Builds|-'
run --required "$full"; status=$?
if [ "$status" -eq 0 ] && grep -qx 'ci-done: 01234567 green' "$scratch/out" && grep -qx 'check Workers Builds in_progress (not waited on: no rule requires it)' "$scratch/out"; then ok "a required check with no suite does not make every check with no suite a required one"; else bad "--required with a required check and an external check, both with no suite (exit $status)"; fi

echo "--required: a required check with only skipped runs is still not finished"
runs_json '11|completed|success|CI|9011|topic|pull_request' "$win_running"
checks_json 'completed|success|Route|9011' 'completed|skipped|Engine tests|9011' 'completed|skipped|headwater check (advisory)|9011' 'in_progress|-|Engine tests (Windows)|9012'
run --required "$full"; status=$?
if [ "$status" -eq 1 ] && [ ! -s "$scratch/out" ] && grep -q '1 of 2 workflow runs' "$scratch/err"; then ok "a skipped run completes no required context, so every run holds the wait"; else bad "--required with skipped required checks (exit $status)"; fi

echo "--required: a ruleset that cannot be read, or that names no check, takes no wait away"
runs_json '11|completed|success|CI|9011|topic' "$win_running"
checks_json 'completed|success|Engine tests|9011' 'completed|success|headwater check (advisory)|9011' 'in_progress|-|Engine tests (Windows)|9012'
RULES="$scratch/no-such-ruleset"
run --required "$full"; status=$?
if [ "$status" -eq 1 ] && [ ! -s "$scratch/out" ] && grep -q 'could not be read' "$scratch/err" && ! grep -q 'names no required check' "$scratch/err"; then ok "an unreadable ruleset is not finished, and is not read as an empty one"; else bad "--required with an unreadable ruleset (exit $status)"; fi
echo '[{"type": "deletion"}]' > "$scratch/no-checks.json"
RULES="$scratch/no-checks.json"
run --required "$full"; status=$?
if [ "$status" -eq 1 ] && [ ! -s "$scratch/out" ] && grep -q 'names no required check' "$scratch/err"; then ok "a ruleset with no required check is not finished"; else bad "--required with no required check (exit $status)"; fi
unset RULES

echo "--required: the superseded-run rule still holds (HW-PO-0212)"
runs_json '11|completed|success|CI|9011|main' '14|completed|cancelled|CI|9014|fix/809-derived-check-attr' "$win_running"
checks_json 'completed|success|Engine tests|9011' 'completed|success|headwater check (advisory)|9011' 'completed|cancelled|Engine tests|9014' 'in_progress|-|Engine tests (Windows)|9012'
run --required "$full"; status=$?
if [ "$status" -eq 0 ] && grep -qx 'ci-done: 01234567 green' "$scratch/out" && grep -qx 'run 14 cancelled CI (superseded, fix/809-derived-check-attr)' "$scratch/out" \
    && grep -q '^run 12 in_progress Engine tests (Windows) (not waited on' "$scratch/out"; then ok "a superseded run is dropped and an optional run is not waited on, on one commit"; else bad "--required with a superseded run (exit $status)"; fi

echo "an option the script does not know is refused with exit 2"
run --optional "$full"; status=$?
if [ "$status" -eq 2 ] && grep -q 'does not know' "$scratch/err"; then ok "an unknown option is not read as a commit"; else bad "unknown option (exit $status)"; fi

echo "a short sha is resolved before the runs endpoint is asked"
runs_json '11|completed|success|CI|9011|main'
checks_json 'completed|success|Lint|9011'
run 0123456; status=$?
if [ "$status" -eq 0 ] && grep -q "head_sha=$full" "$log"; then ok "the runs endpoint is asked with the full sha"; else bad "short sha (exit $status)"; fi

echo "the legacy combined-status endpoint is never read"
if ! grep -q '/status' "$log"; then ok "no call reaches commits/<sha>/status"; else bad "a call read the status endpoint: $(grep /status "$log")"; fi

echo "no commit, or one gh cannot resolve, is refused with exit 2"
run; s1=$?
run nonsense; s2=$?
if [ "$s1" -eq 2 ] && [ "$s2" -eq 2 ] && grep -q 'cannot resolve' "$scratch/err"; then ok "a missing and an unknown commit both exit 2"; else bad "refusal (exit $s1, $s2)"; fi

echo "$passed passed; $failed failed"
[ "$failed" -eq 0 ]
