#!/bin/sh
# What holds `tools/run/pre-pr.sh`: the steps run in the order the build
# definition states, a default run leaves the workspace suite to CI and says
# so on its first line, `--full` runs it, a recorded suite failure outlives a
# default run, the four probe suites run only by name, the first failure stops the rest and is named, a
# conflict with `origin/main` is aborted and named, what the regenerate
# moved is listed, the n8n fixture suite alone runs blessed and what it wrote
# is listed, and the main checkout and `main` are refused. It holds the
# partial run (#2248): `--only` and `--failed` rerun only what they name, a
# partial run never prints `PRE-PR: ok` and still ends on `LOGS:`, a
# green `--full` run clears the record `--failed` reads, and a name that is neither a
# step nor a suite is refused. It holds the concurrent batch: two suites
# that fail at once are both named, a job bound of one runs them one after
# the other, the n8n suite never overlaps the batch, and a killed pre-pr.sh
# leaves no suite running. It holds the site review: a finding stops the run
# and is named, and a host with no browser is a skip that the first line
# states, never a bare pass. It also
# holds the default fixture list to the suites CI runs: a tree with a crate
# that has no row in `engine/README.md` fails pre-pr, and every fixture
# script a workflow runs is in the default list or named in pre-pr.sh as
# not run there, with a reason (#1995). It holds that a branch named
# `release-*` whose merges bring in a parent `origin/main` does not hold fails
# at the merge, and that a branch with another name is not read (#2431).
#
# Run it from anywhere:
#     sh tools/run/pre-pr-fixtures.sh
#
# It needs `git`, `tar`, `cargo` and `python3`, and no browser: three site
# cases run the real `tools/site/review-site.py` with a browser that is not
# there, or with one that prints nothing. The README case runs the real
# `tools/engine/engine-readme-fixtures.sh`, which calls
# `cargo metadata --locked` once. A bare origin, a main checkout and a
# builder's worktree live under a temporary directory. `HW_CARGO` names a
# stub wrapper that logs what it was asked and fails on request,
# `HEADWATER_ENGINE` a stub engine that logs, moves a file on `generate`
# and fails on request, `HW_SITE_REVIEW` a stub site review that logs and
# exits as `SITE_EXIT` says, and `HW_PRE_PR_FIXTURES` fixture scripts in the
# tree that fail on request, mark their start and end in the log, or sleep.

set -u

root=$(cd "$(dirname "$0")/../.." && pwd)
tool="$root/tools/run/pre-pr.sh"

. "$root/tools/repo/scratch.sh"
scratch=$(mktemp -d) || exit 1
scratch_root "$scratch" || exit 1
trap 'scratch_rm "$scratch"' EXIT HUP INT TERM

passed=0
failed=0
pass() { printf 'ok   %s\n' "$1"; passed=$((passed + 1)); }
fail() { printf 'FAIL %s\n  %s\n' "$1" "$2"; failed=$((failed + 1)); }
same() {
    if [ "$2" = "$3" ]; then pass "$1"; else fail "$1" "expected \`$2\`, got \`$3\`"; fi
}

cat > "$scratch/cargo" <<'EOF'
#!/bin/sh
printf 'cargo %s\n' "$1" >> "$LOG"
[ "${FAIL_AT:-}" = "cargo-$1" ] && { echo "$1 failed"; exit 1; }
exit 0
EOF
cat > "$scratch/engine" <<'EOF'
#!/bin/sh
printf 'engine %s\n' "$*" >> "$LOG"
case "$1 ${2:-}" in
    'generate --root') printf 'regenerated\n' > "$3/docs/derived.md" ;;
    'change '*)
        [ "${FAIL_AT:-}" = engine-change ] && { echo 'the change could not be described' >&2; exit 2; }
        printf '%s/manifest\n' "$3" ;;
esac
case "${FAIL_AT:-} $*" in 'engine-check-change check --strict --change '*) echo 'ungoverned'; exit 1 ;; esac
[ "${FAIL_AT:-}" = "engine-$1${2:+ $2}" ] && { echo "$1 failed"; exit 1; }
exit 0
EOF
cat > "$scratch/review.py" <<'EOF'
import os, sys
with open(os.environ["LOG"], "a") as log:
    log.write("review %s\n" % " ".join(sys.argv[1:]))
sys.exit(int(os.environ.get("SITE_EXIT") or 0))
EOF
chmod +x "$scratch/cargo" "$scratch/engine"
export HW_SITE_REVIEW="$scratch/review.py"
export HW_CARGO="$scratch/cargo" HEADWATER_ENGINE="$scratch/engine" LOG="$scratch/log"
export HEADWATER_SCRATCH="$scratch/jobtmp"
export HW_PRE_PR_FIXTURES='t/ok.sh t/bad.sh'

git init -q --bare "$scratch/origin.git"
git -C "$scratch" clone -q "$scratch/origin.git" main 2>/dev/null
main="$scratch/main"
git -C "$main" config user.name t
git -C "$main" config user.email t@t
mkdir -p "$main/docs" "$main/t" "$main/.t"
printf 'stale\n' > "$main/docs/derived.md"
printf 'exit 0\n' > "$main/t/ok.sh"
printf '[ "${FAIL_AT:-}" = fixture ] && exit 1; exit 0\n' > "$main/t/bad.sh"
# Two suites that mark their start and end in the log a second apart, and
# fail on request: run at once, both starts come before either end.
for m in m1 m2; do
    printf 'printf '"'"'start %s\\n'"'"' >> "$LOG"; sleep 1; printf '"'"'end %s\\n'"'"' >> "$LOG"\n[ "${FAIL_AT:-}" = fixture ] && exit 1; exit 0\n' "$m" "$m" > "$main/t/$m.sh"
done
# A suite that records its pid and then sleeps, so a case can kill pre-pr.sh
# under it and see whether the suite outlives it.
printf 'printf '"'"'%%s\\n'"'"' $$ > "$LOG.long"; exec sleep 30\n' > "$main/.t/long.sh"
# A suite under a directory whose name opens with a dot, as `.claude/` is in
# the default list, which fails on request.
printf '[ "${FAIL_AT:-}" = fixture ] && exit 1; exit 0\n' > "$main/.t/dot.sh"
printf 'one\n' > "$main/shared.txt"
git -C "$main" add -A
git -C "$main" -c user.name=t -c user.email=t@t commit -q -m first
git -C "$main" branch -q -M main
git -C "$main" push -q -u origin main 2>/dev/null
git -C "$main" worktree add -q "$scratch/wt" -b issue-7 2>/dev/null
wt="$scratch/wt"
printf 'the build\n' > "$wt/build.txt"
git -C "$wt" add -A
git -C "$wt" -c user.name=t -c user.email=t@t commit -q -m 'the build'
# origin/main moves on, by one commit the branch does not have.
git -C "$scratch" clone -q -b main "$scratch/origin.git" other 2>/dev/null
printf 'later\n' > "$scratch/other/later.txt"
git -C "$scratch/other" add -A
git -C "$scratch/other" -c user.name=t -c user.email=t@t commit -q -m later
git -C "$scratch/other" push -q origin HEAD:main 2>/dev/null
later=$(git -C "$scratch/other" rev-parse --short HEAD)

logs="$scratch/jobtmp/issue-7/pre-pr/issue-7"

run() {
    : > "$LOG"
    (cd "$wt" && FAIL_AT="${FAIL_AT:-}" sh "$tool" "$@")
}

printf '# --full: every step passes, in the stated order, and the block says what moved\n'
out=$(run 7 --full 2>&1); status=$?
same 'exit 0' 0 "$status"
same '  and the first line is PRE-PR: ok' 'PRE-PR: ok' "$(printf '%s\n' "$out" | head -n 1)"
same '  and origin/main was merged, one commit brought in' "MERGED: origin/main at $later, 1 commits brought in" "$(printf '%s\n' "$out" | grep '^MERGED:')"
same '  and the branch now has that commit' 1 "$(ls "$wt/later.txt" 2>/dev/null | grep -c .)"
same '  and the steps ran in order: fmt, the site review, build, generate, test, generate --check, check --strict' \
    "cargo fmt|review site|cargo build|engine generate --root $wt|cargo test|engine generate --check --root $wt|engine check --strict --root $wt|engine change BASE $logs/change --root $wt|engine check --strict --change $logs/change/manifest --root $wt" \
    "$(sed "s/^engine change $(git -C "$wt" merge-base origin/main HEAD) /engine change BASE /" "$LOG" | paste -sd'|')"
same '  and the block names each' 'BUILT: '"$scratch/engine"'|GENERATED: ok|SUITE: pass|FMT: ok|SITE: ok|CHECK: ok|FIXTURES: ok' \
    "$(printf '%s\n' "$out" | grep -E '^(BUILT|GENERATED|SUITE|FMT|SITE|CHECK|FIXTURES):' | paste -sd'|')"
same '  and what the regenerate moved is listed' 'MOVED: docs/derived.md' "$(printf '%s\n' "$out" | grep '^MOVED:')"
same '  and the logs are under the issue'"'"'s scratch' "LOGS: $scratch/jobtmp/issue-7/pre-pr/issue-7" "$(printf '%s\n' "$out" | grep '^LOGS:')"
same '  and one log per step is there' 1 "$(ls "$scratch/jobtmp/issue-7/pre-pr/issue-7/suite.log" 2>/dev/null | grep -c .)"
same '  and the fixture logs are named by their path' 2 "$(ls "$scratch/jobtmp/issue-7/pre-pr/issue-7/" | grep -c '^t-')"
git -C "$wt" checkout -q -- docs/derived.md

printf '\n# the default run leaves the workspace suite to CI, and says so\n'
scratch_rm "$scratch/jobtmp/issue-7"
out=$(run 7 2>&1); status=$?
same 'exit 0, and the first line says that the suite was not run' '0 PRE-PR: ok, workspace suite not run' "$status $(printf '%s\n' "$out" | head -n 1)"
same '  and the SUITE line leaves it to CI and names --full' 'SUITE: not run, left to CI (`--full` runs it here)' "$(printf '%s\n' "$out" | grep '^SUITE:')"
same '  and every other step ran in the same order, with no cargo test' \
    "cargo fmt|review site|cargo build|engine generate --root $wt|engine generate --check --root $wt|engine check --strict --root $wt|engine change BASE $logs/change --root $wt|engine check --strict --change $logs/change/manifest --root $wt" \
    "$(sed "s/^engine change $(git -C "$wt" merge-base origin/main HEAD) /engine change BASE /" "$LOG" | paste -sd'|')"
same '  and the block names each of them' 'BUILT: '"$scratch/engine"'|GENERATED: ok|FMT: ok|SITE: ok|CHECK: ok|FIXTURES: ok' \
    "$(printf '%s\n' "$out" | grep -E '^(BUILT|GENERATED|FMT|SITE|CHECK|FIXTURES):' | paste -sd'|')"
same '  and there is no suite log' 0 "$(ls "$scratch/jobtmp/issue-7/pre-pr/issue-7/" | grep -c '^suite\.log$')"
git -C "$wt" checkout -q -- docs/derived.md

printf '\n# the first failure stops the rest and is named\n'
out=$(FAIL_AT=cargo-test run 7 --full 2>&1); status=$?
same 'a failed suite is exit 1' 1 "$status"
same '  and the first line names the step' 'PRE-PR: failed at suite' "$(printf '%s\n' "$out" | head -n 1)"
same '  and the SUITE line names its log' "SUITE: fail ($scratch/jobtmp/issue-7/pre-pr/issue-7/suite.log)" "$(printf '%s\n' "$out" | grep '^SUITE:')"
same '  and fmt ran before it, and the later steps were not reached' 'FMT: ok|CHECK: not reached|FIXTURES: not reached' "$(printf '%s\n' "$out" | grep -E '^(FMT|CHECK|FIXTURES):' | paste -sd'|')"
git -C "$wt" checkout -q -- docs/derived.md
out=$(FAIL_AT=cargo-fmt run 7 --full 2>&1); status=$?
same 'a failed format check is exit 1' 1 "$status"
same '  and the first line names the step' 'PRE-PR: failed at fmt' "$(printf '%s\n' "$out" | head -n 1)"
same '  and nothing slow ran: no build, no suite' 0 "$(grep -cE 'cargo (build|test)' "$LOG")"
same '  and the later steps were not reached' 'BUILT: not reached|SUITE: not reached|CHECK: not reached' "$(printf '%s\n' "$out" | grep -E '^(BUILT|SUITE|CHECK):' | paste -sd'|')"
out=$(FAIL_AT=cargo-fmt run 7 2>&1)
same '  and a default run that fails still says the suite is left to CI' 'SUITE: not run, left to CI (`--full` runs it here)' "$(printf '%s\n' "$out" | grep '^SUITE:' | sed 's/;.*//')"
out=$(FAIL_AT='engine-check --strict' run 7 2>&1); status=$?
same 'a failed commit gate names which half' "CHECK: fail, check --strict ($scratch/jobtmp/issue-7/pre-pr/issue-7/check.log)" "$(printf '%s\n' "$out" | grep '^CHECK:')"
git -C "$wt" checkout -q -- docs/derived.md
# PRE-PR: ok passed a head that CI refused in "The change this branch carries",
# because no step here read the change of the branch (#2497).
out=$(FAIL_AT=engine-check-change run 7 2>&1); status=$?
same 'a finding on the change of the branch alone fails the gate, and is named apart from the whole-tree run' \
    "1 PRE-PR: failed at check|CHECK: fail, check --strict --change ($logs/check-change.log)|ungoverned" \
    "$status $(printf '%s\n' "$out" | grep -E '^(PRE-PR|CHECK):' | paste -sd'|')|$(cat "$logs/check-change.log")"
git -C "$wt" checkout -q -- docs/derived.md
out=$(FAIL_AT=engine-change run 7 2>&1); status=$?
same '  and so does a change the engine cannot describe, with the reason in the log' \
    "1 CHECK: fail, headwater change ($logs/change.log)|the change could not be described" \
    "$status $(printf '%s\n' "$out" | grep '^CHECK:')|$(cat "$logs/change.log")"
git -C "$wt" checkout -q -- docs/derived.md
# SSH to github.com hung on the run host for hours on 2026-12-18, and the
# fetch waited with it, with no line that said so (#2443).
mkdir -p "$scratch/slow"
printf '#!/bin/sh\n[ "$1" != fetch ] || exec sleep 20\nexec %s "$@"\n' "$(command -v git)" > "$scratch/slow/git"
chmod +x "$scratch/slow/git"
out=$(PATH="$scratch/slow:$PATH" HW_FETCH_TIMEOUT=1 run 7 2>&1); status=$?
same 'a fetch that hangs is stopped at its bound, and the block says so' \
    "1 PRE-PR: failed at fetch|MERGED: fetch stopped after 1 s with no answer ($logs/fetch.log)" \
    "$status $(printf '%s\n' "$out" | grep -E '^(PRE-PR|MERGED):' | paste -sd'|')"
printf '#!/bin/sh\n[ "$1" != fetch ] || { echo "no route to origin" >&2; exit 128; }\nexec %s "$@"\n' "$(command -v git)" > "$scratch/slow/git"
out=$(PATH="$scratch/slow:$PATH" run 7 2>&1); status=$?
same '  and a fetch that fails at once stops the run too, with its reason in the log' \
    "1 PRE-PR: failed at fetch|MERGED: fetch failed ($logs/fetch.log)|no route to origin" \
    "$status $(printf '%s\n' "$out" | grep -E '^(PRE-PR|MERGED):' | paste -sd'|')|$(cat "$logs/fetch.log")"
# With no HW_FETCH_TIMEOUT the bound is 120 seconds. A bound of 0 is none.
mkdir -p "$scratch/bound"
printf '#!/bin/sh\nprintf "%%s\\n" "$1" > "%s"\nshift\nexec "$@"\n' "$scratch/bound/seen" > "$scratch/bound/timeout"
chmod +x "$scratch/bound/timeout"
out=$(unset HW_FETCH_TIMEOUT; PATH="$scratch/bound:$PATH" run 7 --only merge 2>&1); status=$?
same '  and the fetch is bounded at 120 seconds where the caller names no bound' '0 120' "$status $(cat "$scratch/bound/seen" 2>/dev/null)"
rm -f "$logs/failed"
out=$(FAIL_AT=fixture run 7 2>&1); status=$?
same 'a failed fixture suite is exit 1, and every suite still ran' "1 2" "$status $(ls "$scratch/jobtmp/issue-7/pre-pr/issue-7/" | grep -c '^t-')"
same '  and the FIXTURES line names the one that failed' 'FIXTURES: failed: t/bad.sh' "$(printf '%s\n' "$out" | grep '^FIXTURES:')"
git -C "$wt" checkout -q -- docs/derived.md

scratch_rm "$scratch/jobtmp/issue-7"
printf '\n# the site review stops the run on a finding, and no browser is a skip, never a pass\n'
# PRs #2360, #2368 and #2369 met this finding in CI: a page of site/ that
# scrolls sideways at phone width, which no step of pre-pr.sh read.
site_lines() { printf '%s\n' "$out" | grep -E '^(PRE-PR|SITE|BUILT):' | paste -sd'|'; }
first() { printf '%s\n' "$out" | head -n 1; }
site_log="$scratch/jobtmp/issue-7/pre-pr/issue-7/site.log"
out=$(SITE_EXIT=1 run 7 2>&1); status=$?
same 'a page the review flags is exit 1, named, and nothing is built after it' \
    "1 PRE-PR: failed at site|BUILT: not reached|SITE: fail ($site_log)" "$status $(site_lines)"
out=$(run 7 --failed 2>&1); status=$?
same '  and --failed reruns that step alone' '0 PRE-PR: partial ok (site)|review site' "$status $(first)|$(paste -sd'|' "$LOG")"
out=$(SITE_EXIT=2 run 7 --only site 2>&1); status=$?
same 'exit 2 of the review, an unmet assumption, is a failure and no skip' '1 PRE-PR: partial, failed at site (site)' "$status $(first)"
out=$(SITE_EXIT=3 run 7 --failed 2>&1); status=$?
same 'no browser on a partial run is exit 0, and the first line says skipped' '0 PRE-PR: partial ok, site review skipped (site)' "$status $(first)"
same '  and the skip does not clear the recorded failure' site "$(cat "$scratch/jobtmp/issue-7/pre-pr/issue-7/failed" 2>/dev/null)"
out=$(SITE_EXIT=3 run 7 2>&1); status=$?
same 'no browser on a default run is exit 0, and the first line and the SITE line both say skipped' \
    "0 PRE-PR: ok, workspace suite not run, site review skipped|BUILT: $scratch/engine|SITE: skipped, no browser on this host, so no page was read ($site_log)" "$status $(site_lines)"
same '  and the steps after it still ran' 1 "$(grep -c '^engine check --strict --root' "$LOG")"
same '  and that run keeps the recorded failure too, because it read no page' site "$(cat "$scratch/jobtmp/issue-7/pre-pr/issue-7/failed" 2>/dev/null)"
git -C "$wt" checkout -q -- docs/derived.md
out=$(SITE_EXIT=3 run 7 --full 2>&1); status=$?
same '  and with --full the skip is the only one that the first line names' '0 PRE-PR: ok, site review skipped' "$status $(first)"
git -C "$wt" checkout -q -- docs/derived.md
# The real script, with no stub: the default path resolves, the argument is
# the directory it reads, and the statuses are the ones it really returns.
real() { out=$(cd "$wt" && env -u HW_SITE_REVIEW HEADWATER_CHROME="$1" sh "$tool" 7 --only site 2>&1); status=$?; }
real "$scratch/no-such-browser"
same 'the real review with no browser is the skip' '0 PRE-PR: partial ok, site review skipped (site)' "$status $(first)"
real "$(command -v true)"
same 'the real review with no site/ to read is a failure, and its log says why' '1 no directory at `site`.' "$status $(cat "$site_log" 2>/dev/null)"
mkdir -p "$wt/site"
printf '<!doctype html><title>t</title><p>a page\n' > "$wt/site/index.html"
real "$(command -v true)"
same 'the real review that flags a page of site/ is a failure, and its log counts it' '1 1' "$status $(grep -c '^1 page flagged, out of 1 served pages' "$site_log" 2>/dev/null)"
scratch_rm "$wt/site"

printf '\n# the status files of the run before go, and nothing else does\n'
# The step deleted this directory with a recursive delete and read no path.
mkdir -p "$scratch/kept/deep" "$logs"
printf '0\n' > "$scratch/kept/job-other.status"
printf 'deep\n' > "$scratch/kept/deep/file"
scratch_rm "$logs/jobs"
ln -s "$scratch/kept" "$logs/jobs"
out=$(run 7 --only t/ok.sh 2>&1); status=$?
same 'a link in place of the directory is exit 2, and what it names is not deleted' \
    '2 pre-pr: '"$logs"'/jobs is a link, so the status files of the run before are not deleted through it.|0 deep' \
    "$status $out|$(cat "$scratch/kept/job-other.status" "$scratch/kept/deep/file" 2>/dev/null | paste -sd' ')"
rm -f "$logs/jobs"
mkdir "$logs/jobs"
printf '0\n' > "$logs/jobs/job-gone.status"
printf 'mine\n' > "$logs/jobs/note"
out=$(run 7 --only t/ok.sh 2>&1); status=$?
same '  and in the directory a status of an earlier run goes, and a file of another name stays' \
    '0 job-t-ok.sh.pid job-t-ok.sh.status note' "$status $(ls "$logs/jobs" | paste -sd' ')"
rm -f "$logs/jobs/note"

printf '\n# a partial run reruns what it names, and never prints PRE-PR: ok\n'
# A builder repairing one failure reruns that step or suite alone (#2248).
# The PRE-PR: ok a pull request cites must come from a run with no selection, so a
# partial run whose every selected step passes still prints another first
# line, and still ends on the LOGS: line that the builder's wait reads.
pre=$(git -C "$wt" rev-parse HEAD)
out=$(run 7 --only fmt,suite 2>&1); status=$?
same 'a partial run whose steps all pass is exit 0' 0 "$status"
same '  and its first line is not PRE-PR: ok: it says partial and names the selection' 'PRE-PR: partial ok (fmt suite)' "$(printf '%s\n' "$out" | head -n 1)"
same '  and its last line is LOGS:' "LOGS: $scratch/jobtmp/issue-7/pre-pr/issue-7" "$(printf '%s\n' "$out" | tail -n 1)"
same '  and only the named steps ran, in the stated order, with no build and no merge' 'cargo fmt|cargo test' "$(paste -sd'|' "$LOG")"
same '  and HEAD did not move' "$pre" "$(git -C "$wt" rev-parse HEAD)"
same '  and the steps it did not name say so' 'MERGED: not selected|BUILT: not selected|CHECK: not selected|FIXTURES: not selected' "$(printf '%s\n' "$out" | grep -E '^(MERGED|BUILT|CHECK|FIXTURES):' | paste -sd'|')"
out=$(FAIL_AT=cargo-test run 7 --only suite 2>&1); status=$?
same 'a partial run that fails is exit 1' 1 "$status"
same '  and its first line names the step and the selection' 'PRE-PR: partial, failed at suite (suite)' "$(printf '%s\n' "$out" | head -n 1)"
same '  and its last line is LOGS:' "LOGS: $scratch/jobtmp/issue-7/pre-pr/issue-7" "$(printf '%s\n' "$out" | tail -n 1)"
rm -f "$scratch/jobtmp/issue-7/pre-pr/issue-7/"t-*.log
out=$(run 7 --only t/ok.sh 2>&1); status=$?
same 'a partial run of one suite is exit 0, and is partial' '0 PRE-PR: partial ok (t/ok.sh)' "$status $(printf '%s\n' "$out" | head -n 1)"
same '  and it rebuilt the engine first, because a suite runs it' 'cargo build' "$(paste -sd'|' "$LOG")"
same '  and only that suite ran' 't-ok.sh.log' "$(ls "$scratch/jobtmp/issue-7/pre-pr/issue-7/" | grep '^t-' | paste -sd'|')"
git -C "$wt" checkout -q -- docs/derived.md
out=$(run 7 --only generate 2>&1); status=$?
same 'a partial generate rebuilds the engine before it regenerates' 'cargo build|engine generate --root '"$wt" "$(paste -sd'|' "$LOG")"
git -C "$wt" checkout -q -- docs/derived.md

printf '\n# --failed reruns what the previous run recorded as failed\n'
# The failed `--only suite` above is still on record, and a default run keeps it.
scratch_rm "$scratch/jobtmp/issue-7"
out=$(FAIL_AT=fixture run 7 2>&1)
git -C "$wt" checkout -q -- docs/derived.md
rm -f "$scratch/jobtmp/issue-7/pre-pr/issue-7/"t-*.log
out=$(run 7 --failed 2>&1); status=$?
same 'after a full run failed one suite, --failed reruns that suite alone' '0 PRE-PR: partial ok (t/bad.sh)' "$status $(printf '%s\n' "$out" | head -n 1)"
same '  and no other suite ran' 't-bad.sh.log' "$(ls "$scratch/jobtmp/issue-7/pre-pr/issue-7/" | grep '^t-' | paste -sd'|')"
(cd "$wt" && sh "$tool" 7 --failed) > "$scratch/out" 2> "$scratch/err"; status=$?
same '  and once it passed the record is empty, so a second --failed is refused' 2 "$status"
same '  with a pre-pr: line' 1 "$(grep -c '^pre-pr: ' "$scratch/err")"
out=$(FAIL_AT=cargo-test run 7 --full 2>&1)
git -C "$wt" checkout -q -- docs/derived.md
out=$(run 7 --failed 2>&1); status=$?
same 'after a full run failed the suite step, --failed reruns that step alone' '0 PRE-PR: partial ok (suite)|cargo test' "$status $(printf '%s\n' "$out" | head -n 1)|$(paste -sd'|' "$LOG")"
# A default run does not run the suite, so it proves nothing about a suite
# that failed, whether that run passes or fails.
failed_record="$scratch/jobtmp/issue-7/pre-pr/issue-7/failed"
out=$(FAIL_AT=cargo-test run 7 --full 2>&1)
git -C "$wt" checkout -q -- docs/derived.md
out=$(run 7 2>&1); status=$?
git -C "$wt" checkout -q -- docs/derived.md
same 'a recorded suite failure survives a default run that passes' '0 PRE-PR: ok, workspace suite not run|suite' "$status $(printf '%s\n' "$out" | head -n 1)|$(paste -sd'|' "$failed_record")"
same '  and the SUITE line names the recorded failure' 'SUITE: not run, left to CI (`--full` runs it here); an earlier run recorded it as failed, and `--failed` reruns it' "$(printf '%s\n' "$out" | grep '^SUITE:')"
out=$(FAIL_AT=fixture run 7 2>&1)
git -C "$wt" checkout -q -- docs/derived.md
same '  and one that fails adds its own failure beside it' 'suite|t/bad.sh' "$(tr ' ' '\n' < "$failed_record" | grep . | paste -sd'|')"
out=$(run 7 --failed 2>&1); status=$?
git -C "$wt" checkout -q -- docs/derived.md
same '  and --failed then reruns both' '0 PRE-PR: partial ok (suite t/bad.sh)|1' "$status $(printf '%s\n' "$out" | head -n 1)|$(grep -c '^cargo test$' "$LOG")"
out=$(FAIL_AT=fixture run 7 --only t/ok.sh,t/bad.sh 2>&1)
out=$(run 7 --only t/ok.sh 2>&1)
out=$(run 7 --failed 2>&1); status=$?
same 'a partial run that passes one suite keeps the other recorded failure' 'PRE-PR: partial ok (t/bad.sh)' "$(printf '%s\n' "$out" | head -n 1)"
out=$(FAIL_AT=fixture run 7 --only t/bad.sh 2>&1)
out=$(FAIL_AT=cargo-test run 7 --only suite 2>&1)
git -C "$wt" checkout -q -- docs/derived.md
out=$(run 7 --full 2>&1); status=$?
git -C "$wt" checkout -q -- docs/derived.md
(cd "$wt" && sh "$tool" 7 --failed) > /dev/null 2>&1; status=$?
same 'a green --full run clears the record, so --failed after it is refused' 2 "$status"

printf '\n# a selection that names nothing pre-pr.sh runs is refused\n'
: > "$LOG"
(cd "$wt" && sh "$tool" 7 --only nonesuch) > "$scratch/out" 2> "$scratch/err"; status=$?
same 'an unknown step or suite is exit 2' 2 "$status"
same '  and the refusal opens pre-pr: and names it' 1 "$(grep -c '^pre-pr: .*nonesuch' "$scratch/err")"
same '  and nothing ran' 0 "$(grep -c . "$LOG")"
(cd "$wt" && sh "$tool" 7 --only) > /dev/null 2>&1; status=$?
same '--only with no names is a usage error' 2 "$status"
(cd "$wt" && sh "$tool" 7 --every) > "$scratch/out" 2> "$scratch/err"; status=$?
same 'an unknown option is exit 2 with a pre-pr: line' '2 1' "$status $(grep -c '^pre-pr: ' "$scratch/err")"
for beside in '--only suite' --failed; do
    : > "$LOG"
    # shellcheck disable=SC2086
    (cd "$wt" && sh "$tool" 7 --full $beside) > "$scratch/out" 2> "$scratch/err"; status=$?
    same "--full beside $beside is exit 2 with a pre-pr: line, and nothing ran" '2 1 0' "$status $(grep -c '^pre-pr: ' "$scratch/err") $(grep -c . "$LOG")"
done
(cd "$wt" && HW_PRE_PR_JOBS=0 sh "$tool" 7) > "$scratch/out" 2> "$scratch/err"; status=$?
same 'a job bound that is not a positive number is exit 2 with a pre-pr: line' '2 1' "$status $(grep -c '^pre-pr: ' "$scratch/err")"

printf '\n# the fixture suites run at once, and every failure is named\n'
out=$(FAIL_AT=fixture HW_PRE_PR_FIXTURES='t/ok.sh t/m1.sh t/m2.sh' run 7 2>&1); status=$?
same 'two suites that fail at once are exit 1' 1 "$status"
same '  and both are named, in the order of the list' 'FIXTURES: failed: t/m1.sh t/m2.sh' "$(printf '%s\n' "$out" | grep '^FIXTURES:')"
same '  and they ran at once: both started before either ended' 'start|start|end|end' "$(grep -E '^(start|end) ' "$LOG" | cut -d' ' -f1 | paste -sd'|')"
same '  and each log is there under its name' 2 "$(ls "$scratch/jobtmp/issue-7/pre-pr/issue-7/" | grep -cE '^t-m[12]\.sh\.log$')"
git -C "$wt" checkout -q -- docs/derived.md
out=$(HW_PRE_PR_JOBS=1 HW_PRE_PR_FIXTURES='t/m1.sh t/m2.sh' run 7 2>&1); status=$?
same 'with a bound of one job they run one after the other' '0 start m1|end m1|start m2|end m2' "$status $(grep -E '^(start|end) ' "$LOG" | paste -sd'|')"
git -C "$wt" checkout -q -- docs/derived.md
# The default list opens with three suites under `.claude/`, so a state file
# named for one of them opens with a dot. The first full run of #2248 waited
# on those three forever, because `ls` did not count them as finished. Under
# `timeout`, a run that never ends fails here rather than hanging the suite.
out=$(cd "$wt" && FAIL_AT=fixture HW_PRE_PR_JOBS=1 HW_PRE_PR_FIXTURES='.t/dot.sh t/ok.sh t/bad.sh' timeout 60 sh "$tool" 7 2>&1); status=$?
same 'a suite under a dot directory counts as finished, and its failure is named' '1 FIXTURES: failed: .t/dot.sh t/bad.sh' "$status $(printf '%s\n' "$out" | grep '^FIXTURES:')"
git -C "$wt" checkout -q -- docs/derived.md
# The n8n suite writes the tree, and another suite copies what it writes, so
# it never overlaps the batch. A stub at its path marks its start and end.
mkdir -p "$wt/tools/taxonomy"
printf 'printf '"'"'start n8n\\n'"'"' >> "$LOG"; sleep 1; printf '"'"'end n8n\\n'"'"' >> "$LOG"\n' > "$wt/tools/taxonomy/n8n-fixtures.sh"
out=$(HW_PRE_PR_FIXTURES='t/m1.sh tools/taxonomy/n8n-fixtures.sh t/m2.sh' run 7 2>&1); status=$?
same 'the suite that writes the tree runs alone, after the batch' '0 start|start|end|end|start n8n|end n8n' \
    "$status $(grep -E '^(start|end) ' "$LOG" | sed 's/ m[12]$//' | paste -sd'|')"
scratch_rm "$wt/tools"
git -C "$wt" checkout -q -- docs/derived.md
# The Actions runner ignores SIGPIPE, so a script that writes to a reader that
# stopped early gets a write error there and died quietly here: PR #2739
# passed this gate and failed 26 cases in CI. Each suite is started the same way.
printf 'sh -c '"'"'kill -PIPE $$; echo "pipe ignored" >> "$LOG"'"'"'\nexit 0\n' > "$wt/t/pipe.sh"
cp "$wt/t/pipe.sh" "$wt/t/pipe2.sh"
mkdir -p "$wt/tools/taxonomy"
cp "$wt/t/pipe.sh" "$wt/tools/taxonomy/n8n-fixtures.sh"
out=$(HW_PRE_PR_FIXTURES='t/pipe.sh t/pipe2.sh tools/taxonomy/n8n-fixtures.sh' run 7 2>&1); status=$?
same 'every suite, in the batch and alone, runs with SIGPIPE ignored, as the CI runner runs it' '0 3' "$status $(grep -c '^pipe ignored$' "$LOG")"
scratch_rm "$wt/t/pipe.sh" "$wt/t/pipe2.sh" "$wt/tools"
git -C "$wt" checkout -q -- docs/derived.md
# A pre-pr.sh killed in the batch takes its suites with it.
: > "$LOG.long"
(cd "$wt" && HW_PRE_PR_FIXTURES='.t/long.sh' exec sh "$tool" 7) > "$scratch/out" 2>&1 &
prepr=$!
n=0
while [ ! -s "$LOG.long" ] && [ "$n" -lt 50 ]; do sleep 0.2; n=$((n + 1)); done
long=$(cat "$LOG.long")
kill -TERM "$prepr" 2>/dev/null
wait "$prepr" 2>/dev/null
sleep 1
if [ -z "$long" ]; then
    fail 'a pre-pr.sh killed while a suite runs takes the suite with it' 'the suite never started'
elif kill -0 "$long" 2>/dev/null; then
    kill "$long"
    fail 'a pre-pr.sh killed while a suite runs takes the suite with it' "pid $long still ran a second after"
else
    pass 'a pre-pr.sh killed while a suite runs takes the suite with it'
fi
git -C "$wt" checkout -q -- docs/derived.md
# A suite that starts a child of its own and waits on it: the stop reaches
# the child too, not only the suite's shell.
printf 'sleep 30 &\nprintf '"'"'%%s\\n'"'"' $! > "$LOG.kid"\nwait\n' > "$wt/t/kid.sh"
: > "$LOG.kid"
(cd "$wt" && HW_PRE_PR_FIXTURES='t/kid.sh' exec sh "$tool" 7) > "$scratch/out" 2>&1 &
prepr=$!
n=0
while [ ! -s "$LOG.kid" ] && [ "$n" -lt 50 ]; do sleep 0.2; n=$((n + 1)); done
kid=$(cat "$LOG.kid")
kill -TERM "$prepr" 2>/dev/null
wait "$prepr" 2>/dev/null
sleep 1
if [ -z "$kid" ]; then
    fail '  and the child a suite started goes with it' 'the suite never started its child'
elif kill -0 "$kid" 2>/dev/null; then
    kill "$kid"
    fail '  and the child a suite started goes with it' "pid $kid still ran a second after"
else
    pass '  and the child a suite started goes with it'
fi
rm -f "$wt/t/kid.sh"
git -C "$wt" checkout -q -- docs/derived.md

printf '\n# a conflict with origin/main is aborted and named\n'
printf 'two\n' > "$scratch/other/shared.txt"
git -C "$scratch/other" -c user.name=t -c user.email=t@t commit -q -am 'theirs'
git -C "$scratch/other" push -q origin HEAD:main 2>/dev/null
printf 'three\n' > "$wt/shared.txt"
git -C "$wt" -c user.name=t -c user.email=t@t commit -q -am 'ours'
before=$(git -C "$wt" rev-parse HEAD)
out=$(run 7 2>&1); status=$?
same 'exit 1' 1 "$status"
same '  and the first line names the merge' 'PRE-PR: failed at merge' "$(printf '%s\n' "$out" | head -n 1)"
same '  and the MERGED line names the file' 'MERGED: conflict on shared.txt' "$(printf '%s\n' "$out" | grep '^MERGED:' | sed 's/ *$//')"
same '  and the merge was aborted: HEAD is where it was' "$before" "$(git -C "$wt" rev-parse HEAD)"
same '  and no MERGE_HEAD is left' 0 "$(ls "$main/.git/worktrees/wt" | grep -c '^MERGE_HEAD$')"
same '  and nothing was built' 0 "$(grep -c . "$LOG")"
git -C "$wt" reset -q --hard origin/main

printf '\n# a release branch merges only origin/main, never the head of an open pull request (#2431)\n'
# An open pull request is a branch on origin that main does not hold. The
# v0.12.0 release branch merged one (#2421) and met it again as an add/add
# conflict when it merged (#2427).
git -C "$scratch/other" switch -q -c pr-head
printf 'pr\n' > "$scratch/other/pr.txt"
git -C "$scratch/other" add -A
git -C "$scratch/other" -c user.name=t -c user.email=t@t commit -q -m 'an open pull request'
git -C "$scratch/other" push -q origin pr-head 2>/dev/null
git -C "$scratch/other" switch -q main
git -C "$wt" fetch -q origin
git -C "$wt" switch -q -c release-v9.9.9
printf 'version\n' > "$wt/version.txt"
git -C "$wt" add -A
git -C "$wt" -c user.name=t -c user.email=t@t commit -q -m 'the release'
git -C "$wt" -c user.name=t -c user.email=t@t merge -q --no-edit origin/pr-head
foreign=$(git -C "$wt" rev-parse --short HEAD)
out=$(run 7 2>&1); status=$?
same 'a release branch that merged the head of an open pull request: exit 1' 1 "$status"
same '  and the first line names the merge' 'PRE-PR: failed at merge' "$(printf '%s\n' "$out" | head -n 1)"
same '  and the MERGED line names the merge commit and the rule' \
    "MERGED: release branch merged $foreign, whose parent origin/main does not hold; a release branch merges only origin/main (docs/process/how-to/cut-a-release.md)" \
    "$(printf '%s\n' "$out" | grep '^MERGED:')"
same '  and nothing was built' 0 "$(grep -c . "$LOG")"
# The same history on a branch with another name is not read.
git -C "$wt" switch -q -c issue-7-pr
out=$(run 7 2>&1); status=$?
same '  the same history on a branch not named release-* passes the merge' 'PRE-PR: ok, workspace suite not run' "$(printf '%s\n' "$out" | head -n 1)"
git -C "$wt" checkout -q -- docs/derived.md
# A release branch whose only merges are of origin/main passes, and the merge
# pre-pr.sh itself makes is one of them.
git -C "$wt" switch -q -c release-v9.9.8 "$(git -C "$wt" rev-parse origin/main~1)"
printf 'version\n' > "$wt/version.txt"
git -C "$wt" add -A
git -C "$wt" -c user.name=t -c user.email=t@t commit -q -m 'the release'
out=$(run 7 2>&1); status=$?
same '  a release branch that merges only origin/main passes' 'PRE-PR: ok, workspace suite not run' "$(printf '%s\n' "$out" | head -n 1)"
same '  and pre-pr.sh made a merge commit there' 1 "$(git -C "$wt" rev-list --merges --count origin/main..HEAD)"
git -C "$wt" checkout -q -- docs/derived.md
git -C "$wt" switch -q issue-7
git -C "$wt" reset -q --hard origin/main

printf '\n# refusals, each with exit 2 and nothing run\n'
: > "$LOG"
(cd "$main" && sh "$tool" 7) >/dev/null 2>"$scratch/err"; status=$?
same 'the main checkout is refused' 2 "$status"
same '  and says so' 1 "$(grep -c 'main checkout' "$scratch/err")"
# `main` can be checked out in one worktree at a time, so the main checkout
# steps off it for the length of this case.
git -C "$main" switch -q --detach
git -C "$wt" switch -q main
(cd "$wt" && sh "$tool" 7) >/dev/null 2>"$scratch/err"; status=$?
same 'a worktree on main is refused' 2 "$status"
same '  and says so' 1 "$(grep -c 'runs on its own branch' "$scratch/err")"
git -C "$wt" switch -q --detach
(cd "$wt" && sh "$tool" 7) >/dev/null 2>"$scratch/err"; status=$?
same 'a detached worktree is refused' 2 "$status"
git -C "$wt" switch -q issue-7
git -C "$main" switch -q main
(cd "$wt" && sh "$tool" seven) >/dev/null 2>&1; status=$?
same 'an issue that is not a number is refused' 2 "$status"
(cd "$wt" && sh "$tool") >/dev/null 2>&1; status=$?
same 'no argument is a usage error' 2 "$status"
same '  and nothing ran' 0 "$(grep -c . "$LOG")"
out=$(cd "$wt" && sh "$tool" none 2>&1); status=$?
same 'none is the run-lessons build, with its own scratch' "0 LOGS: $scratch/jobtmp/run-lessons/pre-pr/issue-7" "$status $(printf '%s\n' "$out" | grep '^LOGS:')"

# Two builders of two slices of one issue share a scratch root, and so do two
# run-lessons builds, and each run then deleted the status files of the other
# (#2405, #2452). The key holds the branch, which no two worktrees share.
git -C "$wt" switch -q -c build/7-slice-b
out=$(run 7 2>&1); undo_b=$(run none 2>&1)
same 'two branches of one issue keep their logs apart, and so do two run-lessons builds' \
    "LOGS: $scratch/jobtmp/issue-7/pre-pr/build~7-slice-b|LOGS: $scratch/jobtmp/run-lessons/pre-pr/build~7-slice-b" \
    "$(printf '%s\n' "$out" | grep '^LOGS:')|$(printf '%s\n' "$undo_b" | grep '^LOGS:')"
git -C "$wt" checkout -q -- docs/derived.md
out=$(HEADWATER_SCRATCH= CLAUDE_JOB_DIR="$scratch/job" run 7 --only fmt 2>&1)
same '  under the job directory too, where no scratch root is named' "LOGS: $scratch/job/tmp/issue-7/pre-pr/build~7-slice-b" "$(printf '%s\n' "$out" | grep '^LOGS:')"
git -C "$wt" switch -q issue-7

printf '\n# a crate with no README row fails pre-pr\n'
# #1959 (PR #1991) printed PRE-PR: ok and failed
# tools/engine/engine-readme-fixtures.sh in CI, on a new crate with no row in
# the "What is here" table of engine/README.md. This case runs the default
# list, not a stubbed one, over a tree that holds the real engine files and
# that suite, plus one crate directory with no row. The loop skips each
# default suite whose file is absent, so only the README suite runs. The
# suite calls `cargo metadata --locked` once, so this case needs `cargo`. It
# sources `tools/repo/scratch.sh`, so that file goes with it.
git -C "$root" ls-files -z -- engine tools/engine/engine-readme-fixtures.sh tools/repo/scratch.sh > "$scratch/engine-files"
(cd "$root" && tar --null -T "$scratch/engine-files" -cf -) | (cd "$wt" && tar -xf -)
mkdir -p "$wt/engine/crates/nonesuch"
printf 'a crate directory with no row in engine/README.md\n' > "$wt/engine/crates/nonesuch/README"
: > "$LOG"
out=$(cd "$wt" && env -u HW_PRE_PR_FIXTURES sh "$tool" 7 2>&1); status=$?
readme_log="$scratch/jobtmp/issue-7/pre-pr/issue-7/tools-engine-engine-readme-fixtures.sh.log"
same 'exit 1' 1 "$status"
same '  and the FIXTURES line names the README suite' 'FIXTURES: failed: tools/engine/engine-readme-fixtures.sh' "$(printf '%s\n' "$out" | grep '^FIXTURES:')"
same '  and its log fails the row judge' 1 "$(grep -c '^ *FAIL  *every crate in the tree has a row$' "$readme_log" 2>/dev/null)"
same '  and the log names the crate' 1 "$(grep -q 'nonesuch' "$readme_log" 2>/dev/null && echo 1 || echo 0)"
git -C "$wt" checkout -q -- docs/derived.md
# The same tree without that directory passes the row judge, so the failure
# above is the missing row. The suite as a whole still fails in this scratch
# tree, on its floor group, which counts statements of the Rust floor across
# tracked pages that are not copied here; so this reads the row judge alone.
scratch_rm "$wt/engine/crates/nonesuch"
out=$(cd "$wt" && env -u HW_PRE_PR_FIXTURES sh "$tool" 7 2>&1); status=$?
same 'the same tree with every crate in the table passes the row judge' 1 "$(grep -c '^ *ok  *every crate in the tree has a row$' "$readme_log" 2>/dev/null)"
same '  and its log names no nonesuch' 0 "$(grep -c 'nonesuch' "$readme_log" 2>/dev/null)"
scratch_rm "$wt/engine" "$wt/tools"
git -C "$wt" checkout -q -- docs/derived.md

printf '\n# the n8n fixture suite is blessed, and what it writes is listed\n'
# pre-pr.sh runs tools/taxonomy/n8n-fixtures.sh with HEADWATER_BLESS=1, so the
# n8n figures it re-records show on MOVED: beside the engine's blessed
# fixtures, and no other suite is run blessed (#2165). A stub at that path
# writes a page only when it is blessed, and records what each suite saw.
mkdir -p "$wt/tools/taxonomy"
cat > "$wt/tools/taxonomy/n8n-fixtures.sh" <<'EOF'
printf 'n8n %s\n' "${HEADWATER_BLESS-unset}" >> "$LOG"
[ -n "${HEADWATER_BLESS+set}" ] && printf 'blessed\n' > "$(dirname "$0")/../../docs/n8n.md"
exit 0
EOF
printf 'printf '"'"'other %%s\\n'"'"' "${HEADWATER_BLESS-unset}" >> "$LOG"\n' > "$wt/t/seen.sh"
: > "$LOG"
out=$(cd "$wt" && HW_PRE_PR_FIXTURES='tools/taxonomy/n8n-fixtures.sh t/seen.sh' sh "$tool" 7 2>&1); status=$?
same 'exit 0' 0 "$status"
same '  and the n8n suite ran blessed, after the batch, and the other suite did not' 'other unset|n8n 1' "$(grep -E '^(n8n|other) ' "$LOG" | paste -sd'|')"
same '  and the page the bless wrote is listed' 'MOVED: docs/n8n.md' "$(printf '%s\n' "$out" | grep '^MOVED: docs/n8n.md$')"
scratch_rm "$wt/tools" "$wt/t/seen.sh" "$wt/docs/n8n.md"
git -C "$wt" checkout -q -- docs/derived.md

printf '\n# every fixture suite CI runs is in the default list or excluded with a reason\n'
# The default list is kept by hand, because CI runs suites that need a built
# site, a browser, a release binary or minutes of run time. So pre-pr.sh names
# each CI suite it does not run on a line `#   not run here: <path>  <reason>`,
# and this judge reads both lists against the workflows. A new suite in CI
# fails here until somebody puts it in one list or the other (#1995).
#
# ci_suites DIR: every fixture script a non-comment line of a workflow under
# DIR runs, sorted and one per line.
ci_suites() {
    cat "$1"/*.yml | grep -v '^[[:space:]]*#' |
        grep -oE '(\.claude|\.githooks|tools)/[A-Za-z0-9_./-]*fixtures\.sh' | LC_ALL=C sort -u
}
# default_suites TOOL: the default list of a copy of pre-pr.sh, one per line.
default_suites() {
    sed -n 's/^fixtures=\${HW_PRE_PR_FIXTURES:-"\(.*\)"}$/\1/p' "$1" | tr ' ' '\n' | grep . | LC_ALL=C sort
}
# exclusions TOOL: `<path><TAB><reason>` for each exclusion line.
exclusions() {
    awk '/^#   not run here: / {
        path = $5; reason = $0
        sub(/^#   not run here: [^ ]*/, "", reason)
        gsub(/^[ \t]+|[ \t]+$/, "", reason)
        printf "%s\t%s\n", path, reason
    }' "$1"
}
# judge WORKFLOWS TOOL: one line per problem, nothing when the lists agree.
judge() {
    ci_suites "$1" > "$scratch/j-ci"
    default_suites "$2" > "$scratch/j-default"
    exclusions "$2" > "$scratch/j-excl"
    cut -f1 "$scratch/j-excl" | LC_ALL=C sort > "$scratch/j-excluded"
    LC_ALL=C sort -u "$scratch/j-default" "$scratch/j-excluded" > "$scratch/j-either"
    LC_ALL=C comm -23 "$scratch/j-ci" "$scratch/j-either" | sed 's/^/neither: /'
    LC_ALL=C comm -12 "$scratch/j-default" "$scratch/j-excluded" | sed 's/^/both: /'
    LC_ALL=C uniq -d "$scratch/j-excluded" | sed 's/^/excluded twice: /'
    LC_ALL=C comm -13 "$scratch/j-ci" "$scratch/j-excluded" | LC_ALL=C sort -u | sed 's/^/stale: /'
    awk -F'\t' '$2 == "" { print "no reason: " $1 }' "$scratch/j-excl"
    grep -E '[][*?]|/$' "$scratch/j-excluded" | sed 's/^/glob: /'
    # A reason that names the deploy job is read against that job: two suites
    # of ci.yml said it of a workflow that runs no suite.
    awk -F'\t' '$2 ~ /site deploy job/ { print $1 }' "$scratch/j-excl" | while read -r suite; do
        grep -v '^[[:space:]]*#' "$1/deploy-site.yml" | grep -qF "$suite" || echo "not in the deploy job: $suite"
    done
}

ci_count=$(ci_suites "$root/.github/workflows" | grep -c .)
excl_count=$(exclusions "$tool" | grep -c .)
default_count=$(default_suites "$tool" | grep -c .)
same 'CI runs more than 50 fixture suites, so the workflow reader still matches' yes "$([ "$ci_count" -gt 50 ] && echo yes || echo "no, $ci_count")"
same '  and pre-pr.sh names more than 40 exclusions, so the exclusion reader still matches' yes "$([ "$excl_count" -gt 40 ] && echo yes || echo "no, $excl_count")"
same '  and the default list holds more than 5 suites, so its reader still matches' yes "$([ "$default_count" -gt 5 ] && echo yes || echo "no, $default_count")"
same '  and the judge finds nothing on this tree' '' "$(judge "$root/.github/workflows" "$tool" | paste -sd'|' -)"

# Provoked: each kind of drift is named.
mkdir -p "$scratch/wf"
cp "$root"/.github/workflows/*.yml "$scratch/wf/"
printf '      - run: sh tools/x/nonesuch-fixtures.sh\n' >> "$scratch/wf/ci.yml"
same 'a suite CI runs that is in neither list is named' 'neither: tools/x/nonesuch-fixtures.sh' "$(judge "$scratch/wf" "$tool" | grep nonesuch)"
cp "$root"/.github/workflows/ci.yml "$scratch/wf/ci.yml"
printf '        # sh tools/x/commented-fixtures.sh once ran here\n' >> "$scratch/wf/ci.yml"
same 'a suite a workflow names only in a comment is not read as run' '' "$(judge "$scratch/wf" "$tool" | paste -sd'|' -)"
cp "$root"/.github/workflows/ci.yml "$scratch/wf/ci.yml"
printf '#   not run here: tools/engine/engine-readme-fixtures.sh  in the default list too\n' > "$scratch/both.sh"
cat "$tool" >> "$scratch/both.sh"
same 'a suite in both lists is named' 'both: tools/engine/engine-readme-fixtures.sh' "$(judge "$scratch/wf" "$scratch/both.sh" | grep '^both:')"
printf '#   not run here: tools/x/gone-fixtures.sh  CI stopped running it\n' > "$scratch/stale.sh"
cat "$tool" >> "$scratch/stale.sh"
same 'an exclusion CI no longer runs is named stale' 'stale: tools/x/gone-fixtures.sh' "$(judge "$scratch/wf" "$scratch/stale.sh" | grep '^stale:')"
printf '#   not run here: tools/run/wait-for-fixtures.sh\n' > "$scratch/bare.sh"
grep -v 'not run here: tools/run/wait-for-fixtures.sh ' "$tool" >> "$scratch/bare.sh"
same 'an exclusion with no reason is named' 'no reason: tools/run/wait-for-fixtures.sh' "$(judge "$scratch/wf" "$scratch/bare.sh" | grep '^no reason:')"
sed 's/^\(#   not run here: tools\/run\/wait-for-fixtures.sh\) .*/\1  a step of the site deploy job/' "$tool" > "$scratch/job.sh"
same 'a reason that puts a suite in the deploy job, which does not run it, is named' 'not in the deploy job: tools/run/wait-for-fixtures.sh' "$(judge "$root/.github/workflows" "$scratch/job.sh" | paste -sd'|' -)"
printf '#   not run here: tools/site/*-fixtures.sh  needs a built site\n' > "$scratch/glob.sh"
cat "$tool" >> "$scratch/glob.sh"
same 'an exclusion by glob is named' 'glob: tools/site/*-fixtures.sh' "$(judge "$scratch/wf" "$scratch/glob.sh" | grep '^glob:')"
printf '#   not run here: tools/run/wait-for-fixtures.sh  twice\n' > "$scratch/twice.sh"
cat "$tool" >> "$scratch/twice.sh"
same 'an exclusion named twice is named' 'excluded twice: tools/run/wait-for-fixtures.sh' "$(judge "$scratch/wf" "$scratch/twice.sh" | grep '^excluded twice:')"

printf '\n# the default list holds the suites CI runs that a green pre-pr once missed\n'
# #1959 (PR #1991) printed PRE-PR: ok and failed the engine README suite in CI. The eleven
# corpus suites after it read the corpus, run offline and take seconds, and the
# product owner ruled them in during run 20261122-0114, because #1959 also broke
# the README one in CI after PRE-PR: ok. The last two are a tutorial pin that
# moved (#2408) and an edit of `ci.yml` (#2680), which each failed in CI alone.
defaults=$(sed -n 's/^fixtures=\${HW_PRE_PR_FIXTURES:-"\(.*\)"}$/\1/p' "$tool")
for suite in tools/engine/engine-readme-fixtures.sh \
    tools/cite/check-citations-fixtures.sh tools/repo/decision-record-fixtures.sh tools/repo/decision-register-fixtures.sh \
    tools/repo/diataxis-facet-fixtures.sh tools/repo/diataxis-fixtures.sh tools/repo/integrations-fixtures.sh \
    tools/repo/library-index-fixtures.sh tools/repo/obligation-register-fixtures.sh tools/repo/readme-fixtures.sh \
    tools/repo/release-guide-fixtures.sh tools/taxonomy/n8n-fixtures.sh \
    tools/site/render-tutorial-fixtures.sh tools/ci/route-fixtures.sh; do
    case " $defaults " in
        *" $suite "*) pass "the default fixture list runs $suite" ;;
        *) fail "the default fixture list runs $suite" "it is not in \`$defaults\`" ;;
    esac
done

printf '\n# the four probe suites run by name alone, here and before a paid run\n'
# The owner took them out of CI and out of this script's default run on
# 2026-12-22: `tools/probe/grader-check.sh` runs them before a paid session.
by_name=$(sed -n "s/^by_name='\(.*\)'\$/\1/p" "$tool")
same 'the suites pre-pr.sh runs by name are the ones the check before a paid run runs' \
    "$(sed -n "s/^suites='\(.*\)'\$/\1/p" "$root/tools/probe/grader-check.sh" | tr ' ' '\n' | sed 's|.*|tools/probe/&.sh|' | LC_ALL=C sort | paste -sd' ' -)" \
    "$(printf '%s\n' "$by_name" | tr ' ' '\n' | LC_ALL=C sort | paste -sd' ' -)"
same '  and there are four' 4 "$(printf '%s\n' "$by_name" | wc -w | tr -d ' ')"
for suite in $by_name; do
    case " $defaults " in *" $suite "*) fail "the default list leaves out $suite" 'it is in the list' ;; *) pass "the default list leaves out $suite" ;; esac
    same '  and no workflow runs it' '' "$(ci_suites "$root/.github/workflows" | grep -xF "$suite")"
done
mkdir -p "$wt/tools/probe"
for suite in $by_name; do
    cat > "$wt/$suite" <<'EOF'
printf 'probe %s\n' "$(basename "$0")" >> "$LOG"
[ "${FAIL_AT:-}" != probe ]
EOF
done
probes() { grep '^probe ' "$LOG" | sed 's/^probe //' | LC_ALL=C sort | paste -sd'|'; }
undo() { git -C "$wt" checkout -q -- docs/derived.md; }
one=tools/probe/oracle-fixtures.sh
scratch_rm "$scratch/jobtmp/issue-7"
out=$(run 7 2>&1); status=$?; undo
same 'a default run starts none of them' '0|' "$status|$(probes)"
out=$(run 7 --full 2>&1); status=$?; undo
same '  and neither does --full' '0|' "$status|$(probes)"
out=$(run 7 --only fixtures 2>&1); status=$?
same '  nor --only fixtures' '0|' "$status|$(probes)"
for suite in $by_name; do
    out=$(run 7 --only "$suite" 2>&1); status=$?
    same "--only $suite runs it alone" "0 PRE-PR: partial ok ($suite)|${suite##*/}" "$status $(printf '%s\n' "$out" | head -n 1)|$(probes)"
done
out=$(FAIL_AT=probe run 7 --only "$one" 2>&1); status=$?
same 'one that fails by name fails the run' "1 PRE-PR: partial, failed at fixtures ($one)" "$status $(printf '%s\n' "$out" | head -n 1)"
out=$(run 7 2>&1); undo
out=$(run 7 --full 2>&1); undo
same '  and no run that skipped it clears the record' "$one" "$(cat "$scratch/jobtmp/issue-7/pre-pr/issue-7/failed" 2>/dev/null)"
out=$(run 7 --failed 2>&1); status=$?
same '  and --failed reruns it' "0|${one##*/}" "$status|$(probes)"
scratch_rm "$wt/tools"

printf '\n%s passed, %s failed\n' "$passed" "$failed"
[ "$failed" -eq 0 ]
