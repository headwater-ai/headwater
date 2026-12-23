#!/bin/sh
# What holds `tools/run/integrate.sh`: `main` reads CI once and never waits,
# `check` reads the head, the closes and the clause check and refuses a head
# that moved, `ready` waits once until every required check of the ruleset
# has a success on the head and never takes a skipped or pending one for
# green, and `settle` waits once on the merge, then closes and releases, and
# both pass a `RE-ISSUE` through as exit 2.
#
# Run it from anywhere:
#     sh tools/run/integrate-fixtures.sh
#
# It needs `jq` and `git` and no network: `gh` on `PATH` is a fake, and
# `HW_CI_DONE` names a stub reader. The run directory is
# real, under `HEADWATER_RUN_ROOT`, so the release is held against the
# claims `run-dir.sh` wrote. The CI stub's answer is `HW_CI`, never `CI`:
# GitHub Actions exports `CI=true`.

set -u

root=$(cd "$(dirname "$0")/../.." && pwd)
tool="$root/tools/run/integrate.sh"
rundir="$root/tools/run/run-dir.sh"

if ! command -v jq >/dev/null 2>&1; then
    echo "no \`jq\` on the path, and run-dir.sh reads JSON lines with it." >&2
    exit 3
fi

scratch=$(mktemp -d) || exit 1
trap 'rm -rf "$scratch"' EXIT HUP INT TERM
export HEADWATER_RUN_ROOT="$scratch/runs"
export HEADWATER_USAGE_DIR="$scratch/no-usage"
export LOG="$scratch/log"
# run-dir.sh judges the main checkout of its own repository by default, and
# the host's can be any number of commits behind (#1811). A scratch repository
# with no origin/main gives it nothing to judge, so no case reads the host.
git init -q "$scratch/checkout"
export HW_RUN_CHECKOUT="$scratch/checkout"
unset HW_RUN_ALLOW_STALE

passed=0
failed=0
pass() { printf 'ok   %s\n' "$1"; passed=$((passed + 1)); }
fail() { printf 'FAIL %s\n  %s\n' "$1" "$2"; failed=$((failed + 1)); }
same() {
    if [ "$2" = "$3" ]; then pass "$1"; else fail "$1" "expected \`$2\`, got \`$3\`"; fi
}

mkdir -p "$scratch/bin"
# The fake answers the pulls head read, the closing-references query, the
# PATCH that closes an issue and the state re-read after it, and the two
# body reads clause-check makes. A pull request body that accounts for every
# clause of a one-clause issue is canned, so clause-check passes unless a
# case asks for a body that accounts for none. For `ready` it answers the
# ruleset's required contexts from `REQUIRED` (`unreadable` fails the read,
# `none` answers an empty list), the check runs on the commit
# from `RUNS` (rows `name|status|conclusion`, separated by `;`) and the
# mergeable read from `MERGEABLE`. For `settle` it answers the merge state
# from `MERGED` and `STATE`.
cat > "$scratch/bin/gh" <<'EOF'
#!/bin/sh
printf '%s\n' "$*" >> "$LOG"
case "$*" in
    *"/pulls/"*"--jq .head.sha") printf '%s\n' "${HEAD:-0123456789abcdef0123456789abcdef01234567}" ;;
    *"/pulls/"*"--jq .mergeable") printf '%s\n' "${MERGEABLE:-true}" ;;
    *"/pulls/"*"--jq .title") printf '%s\n' "${TITLE:-A change (#9)}" ;;
    *"/pulls/"*".merged"*) printf '%s\t%s\t%s\n' "${MERGED:-true}" "${STATE:-closed}" 1234567890abcdef1234567890abcdef12345678 ;;
    *"rules/branches/main"*) [ "${REQUIRED-x}" = unreadable ] && exit 1; [ "${REQUIRED-x}" = none ] && exit 0; printf '%s' "${REQUIRED:-Engine tests;headwater check (advisory)}" | tr ';' '\n'; echo ;;
    *"/check-runs"*) printf '%s' "${RUNS:-}" | tr ';|' '\n\t'; echo ;;
    *"api graphql"*) printf '%s\n' "${CLOSES:-[]}" ;;
    *"-X PATCH"*"-f state=closed"*) : ;;
    *"--jq .state") printf '%s\n' "${CLOSE_STATE:-closed}" ;;
    *"/pulls/"*"--jq .body") if [ "${ACCOUNTED:-1}" = 1 ]; then printf 'Closes #9\n\n- [x] #9.1 held\n'; else printf 'Closes #9\n'; fi ;;
    *"/issues/"*"--jq .body") printf '## Done when\n\n- [ ] the one clause\n' ;;
    *) exit 1 ;;
esac
EOF
chmod +x "$scratch/bin/gh"
cat > "$scratch/ci-done.sh" <<'EOF'
#!/bin/sh
printf 'ci-done %s\n' "$*" >> "$LOG"
case ${HW_CI:-green} in
    green) echo "ci-done: $(printf '%.8s' "$1") green" ;;
    red) echo "ci-done: $(printf '%.8s' "$1") red: fixtures clippy" ;;
    *) echo "ci-done: $(printf '%.8s' "$1") not finished: 1 of 2 workflow runs and 3 of 5 check runs complete." >&2; exit 1 ;;
esac
EOF
export HW_CI_DONE="$scratch/ci-done.sh"
# The stubs answer at once, so only a loaded runner meets the cap. A cap of 1
# failed "a Refs merge closes nothing" on the CI of PR #1904 at 469f79af. The
# cases that need the wait to run out set the cap to 1 themselves.
export HW_SETTLE_CAP=30 HW_SETTLE_POLL=1
sha=0123456789abcdef0123456789abcdef01234567
# Every required context with a push success, beside the pull_request run's
# skipped copies of the two jobs that run skips for a same-repository branch.
all_green='Engine tests|completed|success;Engine tests|completed|skipped;headwater check (advisory)|completed|success;headwater check (advisory)|completed|skipped'

run() {
    : > "$LOG"
    PATH="$scratch/bin:$PATH" HEAD="${HEAD:-$sha}" CLOSES="${CLOSES:-[]}" CLOSE_STATE="${CLOSE_STATE:-closed}" \
        ACCOUNTED="${ACCOUNTED:-1}" HW_CI="${HW_CI:-green}" RUNS="${RUNS:-$all_green}" sh "$tool" "$@"
}

printf '# main: one read of CI on the tip, never a wait, exit 0 whatever it says\n'
out=$(run main "$sha" 2>&1); status=$?
same 'green: exit 0 and the MAIN line' "0 MAIN: $sha green" "$status $out"
out=$(HW_CI=red run main "$sha" 2>&1); status=$?
same 'red: exit 0 and the checks named' "0 MAIN: $sha red: fixtures clippy" "$status $out"
out=$(HW_CI=pending run main "$sha" 2>&1); status=$?
same 'unfinished: exit 0, said, and not waited on' "0 1 1" "$status $(printf '%s' "$out" | grep -c "^MAIN: $sha unfinished") $(grep -c '^ci-done' "$LOG")"
git init -q "$scratch/repo"
git -C "$scratch/repo" -c user.name=t -c user.email=t@t commit -q --allow-empty -m first
git -C "$scratch/repo" branch -q -M main
git init -q --bare "$scratch/origin.git"
git -C "$scratch/repo" remote add origin "$scratch/origin.git"
git -C "$scratch/repo" push -q -u origin main 2>/dev/null
tip=$(git -C "$scratch/repo" rev-parse HEAD)
out=$(cd "$scratch/repo" && run main 2>&1); status=$?
same 'with no sha, the tip of origin/main is read' "0 MAIN: $tip green" "$status $out"
run main xyz >/dev/null 2>&1; status=$?
same 'a sha that is not hex is refused with exit 2' 2 "$status"

printf '\n# check: the head, the closes and the clause check, before the merge\n'
out=$(CLOSES='[9]' run check 77 2>&1); status=$?
same 'exit 0 when the clause check passes' 0 "$status"
same '  and the block' "HEAD: $sha|CLOSES: [9]|clause-check: #9, 1 of 1 clauses marked met." "$(printf '%s\n' "$out" | paste -sd'|')"
out=$(CLOSES='[9]' ACCOUNTED=0 run check 77 2>&1); status=$?
same 'exit 1 when the clause check refuses' 1 "$status"
same '  and the refusal reaches the integrator' 1 "$(printf '%s\n' "$out" | grep -c 'clause-check: #77 refused')"
out=$(CLOSES='[9]' run check 77 "$sha" 2>&1); status=$?
same 'with the ruled sha, and the head at it: exit 0' 0 "$status"
out=$(CLOSES='[9]' run check 77 0123456 2>&1); status=$?
same 'a seven-digit ruled sha that prefixes the head is the same commit' 0 "$status"
out=$(CLOSES='[9]' run check 77 fedcba9876543210fedcba9876543210fedcba98 2>&1); status=$?
same 'a head that moved past the ruled sha: exit 1' 1 "$status"
same '  and the HEAD MOVED line names both' "HEAD MOVED: #77 is at $sha, and the ruling was at fedcba9876543210fedcba9876543210fedcba98. The parent rules it again." "$(printf '%s\n' "$out" | grep '^HEAD MOVED')"
same '  and nothing further was read' 0 "$(grep -c graphql "$LOG")"
out=$(CLOSES='[]' run check 77 2>&1); status=$?
same 'a Refs pull request closes nothing and owes no clause' "0 clause-check: #77 closes no issue, so it owes no clause." "$status $(printf '%s\n' "$out" | tail -n 1)"

printf '\n# ready: a skipped or pending required check is never green (HW-PD-0030)\n'
# DECISIVE: the pull_request run has finished and skipped the two jobs it
# skips for a same-repository branch, and the push run has not registered
# yet. ci-done.sh counts skipped as passing and says green, and a merge on
# that reading lands a head no required job has tested.
skipped_only='Engine tests|completed|skipped;headwater check (advisory)|completed|skipped'
out=$(HW_SETTLE_CAP=1; RUNS=$skipped_only run ready 77 "$sha" 2>&1); status=$?
same 'skipped-only required checks under a green ci-done: not ready, RE-ISSUE exit 2' "2 0" "$status $(printf '%s\n' "$out" | grep -c '^READY')"
out=$(RUNS=$skipped_only run ready-once 77 "$sha" 2>&1); status=$?
same '  and ready-once exits 1 and names both skipped contexts' "1 ready: 01234567 waiting on: Engine tests (skipped only), headwater check (advisory) (skipped only)" "$status $out"
pending='Engine tests|in_progress|-;Engine tests|completed|skipped;headwater check (advisory)|completed|success'
out=$(RUNS=$pending run ready-once 77 "$sha" 2>&1); status=$?
same 'a required check still in progress: not ready' "1 ready: 01234567 waiting on: Engine tests (in_progress)" "$status $out"
absent='Engine tests|completed|success'
out=$(RUNS=$absent run ready-once 77 "$sha" 2>&1); status=$?
same 'a required check with no run at all: not ready' "1 ready: 01234567 waiting on: headwater check (advisory) (no run)" "$status $out"
out=$(run ready 77 "$sha" 2>&1); status=$?
same 'push success beside a pull_request skip: READY, exit 0' "0 READY: $sha" "$status $out"
same '  and the required contexts came from the ruleset' 1 "$(grep -c 'rules/branches/main' "$LOG")"
# #2630: `ready` waited 7 minutes on PR #2606 for `Engine tests (Windows)`
# after both required checks were green. It reads CI in the mode that waits
# only on what a rule requires, and `main` still reads every run.
same '  and ready read CI with --required, so an optional run in progress does not hold it' "ci-done $sha --required" "$(grep '^ci-done' "$LOG")"
optional_running="$all_green;Engine tests (Windows)|in_progress|-"
out=$(RUNS=$optional_running run ready-once 77 "$sha" 2>&1); status=$?
same 'both required checks green and an optional check in progress: READY' "0 READY: $sha" "$status $out"
run main "$sha" >/dev/null 2>&1
same 'main reads CI in the default mode, which waits on every run' "ci-done $sha" "$(grep '^ci-done' "$LOG")"
out=$(REQUIRED='Engine tests;headwater check (advisory);A third check' run ready-once 77 "$sha" 2>&1); status=$?
same 'a check that the ruleset still requires and no job reports: not ready' "1 ready: 01234567 waiting on: A third check (no run)" "$status $out"
out=$(REQUIRED='Engine tests' RUNS='Engine tests|completed|success' run ready-once 77 "$sha" 2>&1); status=$?
same 'the contexts are what the ruleset names, not a list in the script' "0 READY: $sha" "$status $out"
out=$(REQUIRED=unreadable run ready-once 77 "$sha" 2>&1); status=$?
same 'a ruleset that cannot be read is not ready' "1 ready: the required checks of main could not be read from the ruleset." "$status $out"
out=$(REQUIRED=none run ready-once 77 "$sha" 2>&1); status=$?
same 'a ruleset read that names no required check is not ready either' "1 ready: the ruleset of main names no required check, so nothing proves a head ready." "$status $out"
out=$(HW_CI=red run ready 77 "$sha" 2>&1); status=$?
same 'red CI: exit 0 and the checks named' "0 RED: $sha: fixtures clippy" "$status $out"
out=$(HW_CI=pending run ready-once 77 "$sha" 2>&1); status=$?
same 'CI not finished: not ready' 1 "$status"
out=$(MERGEABLE=false run ready 77 "$sha" 2>&1); status=$?
same 'not mergeable: CONFLICTING, exit 0, and CI was not read' "0 CONFLICTING: #77 0" "$status $out $(grep -c '^ci-done' "$LOG")"
out=$(MERGEABLE=null run ready 77 "$sha" 2>&1); status=$?
same 'mergeable not computed yet reads as no conflict' "0 READY: $sha" "$status $out"
run ready 77 >/dev/null 2>&1; status=$?
same 'ready without a sha is a usage error' 2 "$status"

printf '\n# settle: one wait on the merge, then the closes and the release\n'
r=$(sh "$rundir" start s1 2>/dev/null)
sh "$rundir" queue "$r" 9 'title=Nine' milestone=none reader=x artifacts=x scope=narrow >/dev/null
sh "$rundir" claim "$r" 9 issue-9 a9 b9 >/dev/null
out=$(CLOSES='[9]' run settle "$r" 77 2>&1); status=$?
same 'merged: exit 0' 0 "$status"
same '  and the block: MERGED, CLOSED, RELEASED' "MERGED: 1234567890abcdef1234567890abcdef12345678 for #77|CLOSED: #9|RELEASED: 2 artifacts held by #9" "$(printf '%s\n' "$out" | paste -sd'|')"
same '  and the close was asked and re-read' 1 "$(grep -c 'X PATCH repos/headwater-ai/headwater/issues/9 -f state=closed' "$LOG")"
same '  and the claims are gone' 0 "$(ls "$r/claims/artifacts" 2>/dev/null | grep -c .)"
same '  and the merge state was read once' 1 "$(grep -c '\.merged' "$LOG")"
sh "$rundir" claim "$r" 9 issue-9 a9 >/dev/null
out=$(CLOSES='[9]' CLOSE_STATE=open run settle "$r" 77 2>&1); status=$?
same 'a close that did not take is a LEFT line, and the release still happens' "MERGED: 1234567890abcdef1234567890abcdef12345678 for #77|LEFT: #9 close did not take; run \`sh tools/run/gh-issue.sh close 9\`|RELEASED: 1 artifacts held by #9" "$(printf '%s\n' "$out" | paste -sd'|')"
sh "$rundir" queue "$r" 10 'title=Ten' milestone=none reader=x artifacts=x scope=narrow >/dev/null
sh "$rundir" claim "$r" 10 issue-10 a10 >/dev/null
out=$(CLOSES='[]' run settle "$r" 78 10 2>&1); status=$?
same 'a Refs merge closes nothing, and releases the ruled issue it was given' "0|MERGED: 1234567890abcdef1234567890abcdef12345678 for #78|RELEASED: 1 artifacts held by #10" "$status|$(printf '%s\n' "$out" | paste -sd'|')"

printf '\n# settle: closed without a merge\n'
out=$(MERGED=false STATE=closed run settle "$r" 77 2>&1); status=$?
same 'closed and not merged: a LEFT line' "0 LEFT: #77 closed without a merge" "$status $out"
same '  and no close was asked' 0 "$(grep -c 'state=closed' "$LOG")"

printf '\n# settle: the wait that runs out is a RE-ISSUE, passed through as exit 2\n'
out=$(HW_SETTLE_CAP=1; MERGED=false STATE=open run settle "$r" 77 2>&1); status=$?
same 'exit 2' 2 "$status"
same '  and the RE-ISSUE line is the last' 1 "$(printf '%s\n' "$out" | tail -n 1 | grep -c 'RE-ISSUE')"

printf '\n# next: every step for every ruling, and it stops at the merge call\n'
export HW_MAIN_SHA=$sha
msha=1234567890abcdef1234567890abcdef12345678
rule() { sh "$rundir" integrate "$1" "$2" "issue=$3" "branch=issue-$3" ruling=merge "footprint=$4" "sha=${5:-$sha}" >/dev/null; }
n1=$(sh "$rundir" start next-one 2>/dev/null)
sh "$rundir" claim "$n1" 9 issue-9 a9 >/dev/null
rule "$n1" 77 9 a9
out=$(CLOSES='[9]' run next "$n1" 2>&1); status=$?
same 'a ready head stops at the merge call, as a line to run' "0|MERGE: gh pr merge 77 --squash --match-head-commit $sha" "$status|$out"
same '  and the script made no merge call' 0 "$(grep -c 'pr merge' "$LOG")"
same '  and nothing is in the ledger yet' 0 "$(grep -c . "$n1/log.jsonl")"
out=$(CLOSES='[9]' run next "$n1" 2>&1); status=$?
same 'the call after the merge settles it and prints the block' "0|MAIN: $sha green|MERGED: $msha for #77|EJECTED: nothing|WROTE BACK: CLOSED: #9|WROTE BACK: RELEASED: 1 artifacts held by #9|LEFT: nothing|DONE" "$status|$(printf '%s\n' "$out" | paste -sd'|')"
same '  and the ledger line records the merge and what it closes' "9|77|$msha|merge|[9]" "$(jq -r '"\(.issue)|\(.pr)|\(.merge)|\(.verdict)|\(.closed | tostring)"' "$n1/log.jsonl")"
same '  and what was proved is the clause check and CI' 1 "$(jq -r .proved "$n1/log.jsonl" | grep -c 'clause-check: #9, 1 of 1 clauses marked met.; CI green on 01234567 with a success for each required check')"
same '  and the queue is empty and the state is gone' "0|0" "$(sh "$rundir" integrations "$n1" | grep -c .)|$(ls "$n1" | grep -c '^integrating$')"

n2=$(sh "$rundir" start next-red 2>/dev/null)
rule "$n2" 78 10 b
out=$(HW_CI=red run next "$n2" 2>&1); status=$?
same 'a red head is ejected, with no merge line' "0|1|0" "$status|$(printf '%s\n' "$out" | grep -c "^EJECTED: #78: RED: $sha: fixtures clippy$")|$(printf '%s\n' "$out" | grep -c '^MERGE: ')"
same '  and its ledger line says ejected' ejected "$(jq -r .merge "$n2/log.jsonl")"
n3=$(sh "$rundir" start next-conflict 2>/dev/null)
rule "$n3" 79 11 c
out=$(MERGEABLE=false run next "$n3" 2>&1)
same 'a conflicting pull request is ejected' 1 "$(printf '%s\n' "$out" | grep -c '^EJECTED: #79: CONFLICTING: #79$')"
n4=$(sh "$rundir" start next-moved 2>/dev/null)
rule "$n4" 80 12 d
out=$(HEAD=fedcba9876543210fedcba9876543210fedcba98 run next "$n4" 2>&1)
same 'a head that moved past the ruling is a LEFT line, and no merge line' "1|0" "$(printf '%s\n' "$out" | grep -c '^LEFT: #80 HEAD MOVED: ')|$(printf '%s\n' "$out" | grep -c '^MERGE: ')"
same '  and its ledger line holds no merge' null "$(jq -r '.merge | tostring' "$n4/log.jsonl")"
n5=$(sh "$rundir" start next-clause 2>/dev/null)
rule "$n5" 81 9 e
out=$(CLOSES='[9]' ACCOUNTED=0 run next "$n5" 2>&1)
same 'a body that accounts for no clause is a LEFT line, and no merge line' "1|0" "$(printf '%s\n' "$out" | grep -c '^LEFT: #81 ')|$(printf '%s\n' "$out" | grep -c '^MERGE: ')"

printf '\n# next: the order, and a ruling that arrives while it is live\n'
n6=$(sh "$rundir" start next-order 2>/dev/null)
sh "$rundir" claim "$n6" 20 issue-20 x >/dev/null
sh "$rundir" claim "$n6" 21 issue-21 x y z >/dev/null
rule "$n6" 90 20 x
rule "$n6" 91 21 x,y,z
out=$(run next "$n6" 2>&1)
same 'the widest footprint waits on the claim of a narrower one, which merges first' "MERGE: gh pr merge 90 --squash --match-head-commit $sha" "$out"
out=$(run next "$n6" 2>&1)
same '  and once that claim is released the wider one is next' "MERGE: gh pr merge 91 --squash --match-head-commit $sha" "$out"
rule "$n6" 92 22 w
out=$(run next "$n6" 2>&1)
same 'a ruling appended while the integrator is live is taken with no message' "MERGE: gh pr merge 92 --squash --match-head-commit $sha" "$out"
out=$(run next "$n6" 2>&1)
same '  and the block names all three merges' "3|1" "$(printf '%s\n' "$out" | grep -c '^MERGED: ')|$(printf '%s\n' "$out" | grep -c '^DONE$')"
same '  and the ledger holds three lines' 3 "$(grep -c . "$n6/log.jsonl")"
n7=$(sh "$rundir" start next-wide 2>/dev/null)
rule "$n7" 93 30 one
rule "$n7" 94 31 one,two
out=$(run next "$n7" 2>&1)
same 'with no claim in the way, the widest footprint merges first' "MERGE: gh pr merge 94 --squash --match-head-commit $sha" "$out"
n8=$(sh "$rundir" start next-held 2>/dev/null)
sh "$rundir" claim "$n8" 99 issue-99 q >/dev/null
rule "$n8" 95 40 q
out=$(run next "$n8" 2>&1)
same 'a pull request that waits on a claim nothing in the queue releases is a LEFT line' "1|0" "$(printf '%s\n' "$out" | grep -c '^LEFT: #95 waits on #99, ')|$(printf '%s\n' "$out" | grep -c '^MERGE: ')"

printf '\n# next: a merge call that was refused, one that did not take, and a wait that runs out\n'
n9=$(sh "$rundir" start next-refused 2>/dev/null)
rule "$n9" 96 50 r
rule "$n9" 196 150 rr
run next "$n9" >/dev/null 2>&1
out=$(run next "$n9" refused 2>&1); status=$?
same 'a refused merge call is a LEFT line with the command for the owner' "0|1" "$status|$(printf '%s\n' "$out" | grep -c "^LEFT: #96 the merge call was refused. The owner runs \`gh pr merge 96 --squash --match-head-commit $sha\`$")"
same '  and the merge state was never read' 0 "$(grep -c '\.merged' "$LOG")"
same '  and the ruling after it is not tried, and gets no merge line' "1|0" "$(printf '%s\n' "$out" | grep -c '^LEFT: #196 was not tried')|$(printf '%s\n' "$out" | grep -c '^MERGE: ')"
out=$(run next "$n9" refused 2>&1); status=$?
same 'refused with no merge call pending is exit 1' 1 "$status"
rm -rf "$n9/integrating"
n10=$(sh "$rundir" start next-open 2>/dev/null)
rule "$n10" 97 51 s
run next "$n10" >/dev/null 2>&1
HW_SETTLE_CAP=1 MERGED=false STATE=open run next "$n10" >/dev/null 2>&1; one=$?
HW_SETTLE_CAP=1 MERGED=false STATE=open run next "$n10" >/dev/null 2>&1; two=$?
out=$(HW_SETTLE_CAP=1 MERGED=false STATE=open run next "$n10" 2>&1); three=$?
same 'a settle that runs out is exit 2 twice, and the third is a LEFT line' "2|2|0|1" "$one|$two|$three|$(printf '%s\n' "$out" | grep -c '^LEFT: #97 is still open after its merge call')"
same '  and no merge call was ever made by the script' 0 "$(grep -c 'pr merge' "$LOG")"
n11=$(sh "$rundir" start next-wait 2>/dev/null)
rule "$n11" 98 52 t
out=$(HW_SETTLE_CAP=1 HW_CI=pending run next "$n11" 2>&1); status=$?
same 'a head whose CI is unfinished is exit 2, with RE-ISSUE last' "2|1" "$status|$(printf '%s\n' "$out" | tail -n 1 | grep -c 'RE-ISSUE')"
same '  and no merge call is pending' 0 "$(ls "$n11/integrating" | grep -c '^pending$')"
n12=$(sh "$rundir" start next-empty 2>/dev/null)
out=$(run next "$n12" 2>&1); status=$?
same 'a queue with no ruling prints the block at once' "0|MAIN: $sha green|MERGED: nothing|EJECTED: nothing|WROTE BACK: nothing|LEFT: nothing|DONE" "$status|$(printf '%s\n' "$out" | paste -sd'|')"
run next "$scratch/no-such-run" >/dev/null 2>&1; status=$?
same 'a run directory that does not exist is exit 1' 1 "$status"

printf '\n# next: what the ruling says against what the merge closes\n'
n13=$(sh "$rundir" start next-refs 2>/dev/null)
sh "$rundir" integrate "$n13" 60 issue=9 branch=issue-9 ruling=merge-refs footprint=u "sha=$sha" >/dev/null
out=$(TITLE='Closes #9: the first slice' run next "$n13" 2>&1)
same 'a merge-refs ruling whose title still closes the issue is a LEFT line, and no merge line' "1|0" "$(printf '%s\n' "$out" | grep -c '^LEFT: #60 is ruled merge-refs and its title still closes an issue')|$(printf '%s\n' "$out" | grep -c '^MERGE: ')"
n14=$(sh "$rundir" start next-refs-ok 2>/dev/null)
sh "$rundir" integrate "$n14" 61 issue=9 branch=issue-9 ruling=merge-refs footprint=u "sha=$sha" >/dev/null
out=$(TITLE='The first slice (#9)' run next "$n14" 2>&1)
same 'a merge-refs ruling whose title closes nothing goes to the merge call' "MERGE: gh pr merge 61 --squash --match-head-commit $sha" "$out"
rm -rf "$n14/integrating"
n15=$(sh "$rundir" start next-unclosed 2>/dev/null)
rule "$n15" 62 9 v
MERGED=true STATE=closed HW_SETTLE_CAP=30 run next "$n15" >/dev/null 2>&1
out=$(MERGED=true STATE=closed HW_SETTLE_CAP=30 run next "$n15" 2>&1)
same 'a merge ruling whose body does not close its issue merges, and says the issue stays open' "1|1" "$(printf '%s\n' "$out" | grep -c '^MERGED: ')|$(printf '%s\n' "$out" | grep -c '^LEFT: #62 is ruled merge for #9 and its body closes \[\], so #9 stays open')"
unset HW_MAIN_SHA

printf '\n# refusals\n'
run settle "$r" seventy >/dev/null 2>&1; status=$?
same 'a pull request that is not a number is refused with exit 2' 2 "$status"
run settle "$r" >/dev/null 2>&1; status=$?
same 'settle without a pull request is a usage error' 2 "$status"
run check >/dev/null 2>&1; status=$?
same 'check without a pull request is a usage error' 2 "$status"
run polish 1 >/dev/null 2>&1; status=$?
same 'a verb that does not exist is a usage error' 2 "$status"

printf '\n%s passed, %s failed\n' "$passed" "$failed"
[ "$failed" -eq 0 ]
