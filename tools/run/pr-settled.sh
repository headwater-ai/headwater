#!/bin/sh
# The condition that a head waits on before a verifier starts: GitHub has
# computed `mergeable` for the pull request, and CI on the commit has finished.
# `ci-wait.sh` polls it for the loop script.
#
#     sh tools/run/pr-settled.sh <PR> <sha>
#     sh tools/run/wait-for.sh 'sh tools/run/pr-settled.sh <PR> <sha>'
#
# Before this script, `.claude/agents/hw-verify.md` gave the verifier two waits, one on
# `mergeable` by branch through `gh pr list` and one on `ci-done.sh`, each
# capped at four minutes and each re-issued on its own. Two waits are two
# Bash timeouts and two `RE-ISSUE` loops in a stage whose whole job after the
# attacks is to wait, and the first condition was retyped by every verifier
# with its own quoting. One condition, one wait, in the shape `ci-done.sh`
# already has.
#
# Exit 1 while either half is not ready, with one line on stderr saying
# which. Exit 0 once both are, printing:
#
#     mergeable: <true|false> (<mergeable_state>)
#     <what ci-done.sh printed, its last line green or red>
#     pr-settled: #<PR> at <sha> settled
#
# and `head: <api sha>, not <sha>` before the last line when the pull
# request's head has moved past the commit the verifier detached at. CI was
# read on the commit the attacks ran on, and the newer push is unverified:
# the verifier reports that line under `RAN`.
#
# When CI on <sha> is red, it also reads CI on `main`, once and with no wait,
# and prints before the last line:
#
#     red-on-main: <checks> (main <sha>)
#
# naming each red check of <sha> that is red on that commit of `main` too. A
# check that is red on `main` is not a finding against the branch: of the
# FAIL verdicts read on 2026-12-22, about one in four named a check that
# `main` already failed, a conflict or an unfinished run, and each one cost a
# rework round that had nothing to repair. The line is a reading and never a
# verdict. `.claude/agents/hw-verify.md` says a verdict is `BLOCKED` only when
# the line names every red check, so one red check that `main` passes keeps
# the verdict a `FAIL`.
#
# The commit of `main` is the newest of its last five whose CI has finished
# with no cancelled run. The tip alone was blind: of the 34 red branch heads
# that finished from 2026-12-25 to 2026-12-29, 22 finished while CI on the tip
# was still running. The commit this takes was at most four back for all 34.
# A commit with a cancelled run is passed over, because it tested nothing and
# reads as red. `main` keeps one CI run waiting, and a newer merge cancels it:
# 11 of the 76 commits of `main` in that window had a cancelled run, and
# ci-done.sh read the three that were tried as `red: workflow CI`. A run that
# ci-done.sh marks as superseded does not count, because another run of that
# workflow answers it.
#
# No line is printed when that commit is green, when none of the five has
# finished, or when they cannot be read: an absent line proves nothing, and it
# is never read as "the branch caused it".
#
# `gh pr view` fails on this repository (projectCards), so the read is
# `gh api` on `pulls/<PR>`, where `mergeable` is null until GitHub has
# computed it and `mergeable_state` reads `unknown` for the same window. An
# empty answer is an error and not a verdict (#1357), so the condition fails
# on it. `HW_CI_DONE` names the CI reader, for a fixture.

set -u

root=$(cd "$(dirname "$0")/../.." && pwd)
repo=headwater-ai/headwater
ci_done=${HW_CI_DONE:-$root/tools/run/ci-done.sh}

usage() {
    sed -n '/^#     sh tools\/run\/pr-settled.sh/p' "$0" | sed 's/^# *//' >&2
    exit 2
}

[ $# -eq 2 ] || usage
pr=$1 sha=$2
case $pr in '' | *[!0-9]*) echo "pr-settled: \`$pr\` is not a pull request number." >&2; exit 2 ;; esac
case $sha in '' | *[!0-9a-f]*) echo "pr-settled: \`$sha\` is not a commit: seven to forty lower-case hex digits." >&2; exit 2 ;; esac
[ ${#sha} -ge 7 ] && [ ${#sha} -le 40 ] || { echo "pr-settled: \`$sha\` is not a commit: seven to forty lower-case hex digits." >&2; exit 2; }

fields=$(gh api "repos/$repo/pulls/$pr" --jq '"\(.mergeable) \(.mergeable_state) \(.head.sha)"' 2>/dev/null)
# shellcheck disable=SC2086
set -- $fields
if [ $# -ne 3 ]; then
    echo "pr-settled: #$pr: GitHub answered nothing for the pull request, which is an error and not a verdict." >&2
    exit 1
fi
mergeable=$1 state=$2 head=$3
case $mergeable in
    true | false) ;;
    *) echo "pr-settled: #$pr: mergeable is still being computed (mergeable=$mergeable, state=$state)." >&2; exit 1 ;;
esac
if [ "$state" = unknown ]; then
    echo "pr-settled: #$pr: mergeable_state is still unknown." >&2
    exit 1
fi

ci=$(sh "$ci_done" "$sha" 2>&1)
status=$?
if [ "$status" -ne 0 ]; then
    printf '%s\n' "$ci" | tail -n 1 >&2
    exit 1
fi

printf 'mergeable: %s (%s)\n' "$mergeable" "$state"
printf '%s\n' "$ci"
red=$(printf '%s\n' "$ci" | tail -n 1 | sed -n 's/^ci-done: [0-9a-f]* red: //p')
if [ -n "$red" ]; then
    main_red=
    for main_sha in $(gh api "repos/$repo/commits?sha=main&per_page=5" --jq '.[].sha' 2>/dev/null); do
        main_ci=$(sh "$ci_done" "$main_sha" 2>/dev/null) || continue
        printf '%s\n' "$main_ci" | grep '^run [0-9]* cancelled ' | grep -qv ' (superseded, .*)$' && continue
        main_red=$(printf '%s\n' "$main_ci" | tail -n 1 | sed -n 's/^ci-done: [0-9a-f]* red: //p')
        break
    done
    if [ -n "$main_red" ]; then
        both=$(RED="$red" MAIN_RED="$main_red" awk 'BEGIN {
            n = split(ENVIRON["MAIN_RED"], m, ", "); for (i = 1; i <= n; i++) on_main[m[i]] = 1
            n = split(ENVIRON["RED"], r, ", ")
            for (i = 1; i <= n; i++) if (r[i] in on_main) out = out (out == "" ? "" : ", ") r[i]
            print out }')
        [ -n "$both" ] && printf 'red-on-main: %s (main %.8s)\n' "$both" "$main_sha"
    fi
fi
case $head in
    "$sha"*) ;;
    *) printf 'head: %s, not %s\n' "$head" "$sha" ;;
esac
printf 'pr-settled: #%s at %s settled\n' "$pr" "$sha"
