#!/bin/sh
# The integrator's steps around the one merge call it makes itself.
#
#     sh tools/run/integrate.sh main [<sha>]              CI on the tip of origin/main, read once and never waited on
#     sh tools/run/integrate.sh check <PR> [<sha>]        the head, what the merge closes, and the clause check
#     sh tools/run/integrate.sh ready <PR> <sha>          one capped wait until the head is ready to merge, red, or conflicting
#     sh tools/run/integrate.sh ready-once <PR> <sha>     the same reading once, with no wait
#     sh tools/run/integrate.sh settle <run> <PR> [<issue>]
#                                                         one capped wait on the merge, then the closes and the release
#
# The merge call itself, `gh pr merge <PR> --squash --match-head-commit
# <sha>`, stays the integrator's own. The harness's permission classifier
# reads that command by its text, and a refusal there is the owner's to lift
# and never a script's to route around (`.claude/agents/hw-integrate.md`,
# *Merge each once it is ready*). Everything before it and after it never
# varies, and each half was three to six commands an integrator typed for
# each pull request, in the shapes worktree isolation refuses when joined.
# HW-PD-0030 retired the merge queue, so the integrator merges each pull
# request itself.
#
# `main` reads `tools/run/ci-done.sh` on the tip of `origin/main`, or on the
# sha given, with no wait. It prints `MAIN: <sha> green`, `MAIN: <sha> red:
# <checks>` or `MAIN: <sha> unfinished` and exits 0 in every case, because
# the line is the report: a red one is the first line of `LEFT`, and the
# next integrator reads it again. Nothing rebuilds after a merge: CI on
# `main` runs `headwater generate --check` on every push, so a stale fold on
# `main` is this line and never a rebuild in a serial slot (45 of 45
# post-merge regenerates in runs to 2026-10-17 moved nothing).
#
# `check` prints `HEAD: <sha>`, `CLOSES: [...]` and what `clause-check`
# prints. It exits 1 when `clause-check` refuses, and with `HEAD MOVED:`
# when a sha is given and the pull request's head is not that commit: the
# ruling was on a commit that is no longer the branch, and the parent rules
# again. The integrator merges only after a check that exited 0.
#
# `ready` runs `wait-for.sh 'integrate.sh ready-once <PR> <sha>'` once, so it
# is run in the foreground with a Bash timeout of 300000 and run again on
# `RE-ISSUE`, which it passes through as exit 2. Once the reading is final it
# prints one line and exits 0:
#
#     READY: <sha>                                  CI on <sha> is green, and every required check has a success
#     RED: <sha>: <checks>                          CI on <sha> finished red, as `ci-done.sh` names it
#     CONFLICTING: #<PR>                            GitHub reads the pull request as not mergeable
#
# Ready is stricter than `ci-done.sh` green. The `pull_request` run of a
# same-repository branch skips the required jobs that its `push` run runs.
# `ci-done.sh` refuses a required check that has only skipped runs, and says
# nothing of one that has no run at all. So `ready-once` also
# reads the required contexts from the `Protect main` ruleset, never from a
# list in this file, and wants a completed check run concluded `success` on
# <sha> for each one. A required context that is pending, that has only
# skipped runs, or that has no run yet is not ready, and `ready-once` exits 1
# and names it on standard error. A ruleset it cannot read, or one that
# names no required check, is not ready either: a reading of nothing proves
# nothing, and the parent rules on that line. `ready-once` prints the same lines, and is the condition `ready`
# hands to the wait.
#
# `settle` runs once after the merge call, and waits through `wait-for.sh`
# on the pull request until GitHub reads it merged or closed, because the
# read can lag the merge. It passes `RE-ISSUE` through as exit 2, and then
# prints, by the case:
#
#     MERGED: <sha> for #<PR>                       then CLOSED: #<N> for each issue the merge closes,
#                                                   and RELEASED: ... for each of those and for <issue>
#     LEFT: #<PR> closed without a merge            closed, and not by a merge
#
# `close` re-reads the state and refuses to report a close that did not
# take, as `gh-issue.sh` says, so a `LEFT: #<N> close` line is one the
# integrator carries into its own `LEFT`. The optional <issue> is the ruled
# issue of a `Refs` pull request, whose claims are released although the
# merge closes nothing. `HW_CI_DONE` names the CI reader, `HW_SETTLE_CAP`
# and `HW_SETTLE_POLL` the seconds of both waits, and `HEADWATER_RUN_ROOT`
# the runs, for a fixture.

set -u

root=$(cd "$(dirname "$0")/../.." && pwd)
repo=headwater-ai/headwater
self="$root/tools/run/integrate.sh"
ci_done=${HW_CI_DONE:-$root/tools/run/ci-done.sh}
settle_cap=${HW_SETTLE_CAP:-240}
settle_poll=${HW_SETTLE_POLL:-30}
gh_issue="$root/tools/run/gh-issue.sh"
run_dir="$root/tools/run/run-dir.sh"

usage() {
    sed -n '/^#     sh tools\/run\/integrate.sh/p' "$0" | sed 's/^# *//' >&2
    exit 2
}

need_number() {
    case $1 in
        '' | *[!0-9]*) echo "integrate: \`$2\` wants a number, got \`$1\`." >&2; exit 2 ;;
    esac
}

need_sha() {
    case $1 in '' | *[!0-9a-f]*) echo "integrate: \`$1\` is not a commit: seven to forty lower-case hex digits." >&2; exit 2 ;; esac
    [ ${#1} -ge 7 ] && [ ${#1} -le 40 ] || { echo "integrate: \`$1\` is not a commit: seven to forty lower-case hex digits." >&2; exit 2; }
}

main_ci() {
    if [ -n "${1:-}" ]; then
        sha=$1
        need_sha "$sha"
    else
        git fetch -q origin || { echo "integrate: git fetch origin failed." >&2; exit 1; }
        sha=$(git rev-parse origin/main) || exit 1
    fi
    out=$(sh "$ci_done" "$sha" 2>&1)
    status=$?
    if [ "$status" -ne 0 ]; then
        printf 'MAIN: %s unfinished (%s)\n' "$sha" "$(printf '%s\n' "$out" | tail -n 1)"
        return 0
    fi
    last=$(printf '%s\n' "$out" | tail -n 1)
    case $last in
        *' green') printf 'MAIN: %s green\n' "$sha" ;;
        *' red: '*) printf 'MAIN: %s red: %s\n' "$sha" "${last##* red: }" ;;
        *) printf 'MAIN: %s %s\n' "$sha" "$last" ;;
    esac
}

check() {
    pr=$1 ruled=${2:-}
    need_number "$pr" check
    [ -z "$ruled" ] || need_sha "$ruled"
    head=$(gh api "repos/$repo/pulls/$pr" --jq .head.sha 2>/dev/null)
    case $head in
        '' | *[!0-9a-f]*) echo "integrate: the head of #$pr could not be read from GitHub." >&2; exit 1 ;;
    esac
    printf 'HEAD: %s\n' "$head"
    if [ -n "$ruled" ]; then
        case $head in
            "$ruled"*) ;;
            *) printf 'HEAD MOVED: #%s is at %s, and the ruling was at %s. The parent rules it again.\n' "$pr" "$head" "$ruled"; exit 1 ;;
        esac
    fi
    closes=$(sh "$gh_issue" closes "$pr") || { echo "integrate: could not read what #$pr closes." >&2; exit 1; }
    printf 'CLOSES: %s\n' "$closes"
    sh "$gh_issue" clause-check "$pr"
}

ready_once() {
    pr=$1 sha=$2
    need_number "$pr" ready
    need_sha "$sha"
    short=$(printf '%.8s' "$sha")
    mergeable=$(gh api "repos/$repo/pulls/$pr" --jq .mergeable 2>/dev/null)
    if [ "$mergeable" = false ]; then
        printf 'CONFLICTING: #%s\n' "$pr"
        return 0
    fi
    out=$(sh "$ci_done" "$sha" 2>&1)
    status=$?
    if [ "$status" -ne 0 ]; then
        printf 'ready: %s\n' "$(printf '%s\n' "$out" | tail -n 1)" >&2
        exit 1
    fi
    last=$(printf '%s\n' "$out" | tail -n 1)
    case $last in
        *' green') ;;
        *' red: '*) printf 'RED: %s: %s\n' "$sha" "${last##* red: }"; return 0 ;;
        *) printf 'ready: %s\n' "$last" >&2; exit 1 ;;
    esac
    # Green above passes a required check that has no run. A required context
    # is met only by a completed run concluded success on this commit.
    required=$(gh api "repos/$repo/rules/branches/main" \
        --jq '.[] | select(.type == "required_status_checks") | .parameters.required_status_checks[].context' 2>/dev/null) || {
        echo 'ready: the required checks of main could not be read from the ruleset.' >&2
        exit 1
    }
    if [ -z "$(printf '%s' "$required" | tr -d '[:space:]')" ]; then
        echo 'ready: the ruleset of main names no required check, so nothing proves a head ready.' >&2
        exit 1
    fi
    runs=$(gh api "repos/$repo/commits/$sha/check-runs?per_page=100" \
        --jq '.check_runs[] | [.name, .status, (.conclusion // "-")] | @tsv' 2>/dev/null) || {
        printf 'ready: the check runs on %s could not be read.\n' "$short" >&2
        exit 1
    }
    waiting=$(printf '%s\n' "$required" | awk -F'\t' -v runs="$runs" '
        BEGIN {
            n = split(runs, row, "\n")
            for (i = 1; i <= n; i++) {
                split(row[i], f, "\t")
                if (f[1] == "") continue
                if (f[2] != "completed") pending[f[1]] = f[2]
                else if (f[3] == "success") ok[f[1]] = 1
                else concl[f[1]] = f[3]
            }
        }
        NF == 0 { next }
        ok[$0] { next }
        $0 in pending { print $0 " (" pending[$0] ")"; next }
        $0 in concl { print $0 " (" concl[$0] " only)"; next }
        { print $0 " (no run)" }' | paste -sd, - | sed 's/,/, /g')
    if [ -n "$waiting" ]; then
        printf 'ready: %s waiting on: %s\n' "$short" "$waiting" >&2
        exit 1
    fi
    printf 'READY: %s\n' "$sha"
}

ready() {
    pr=$1 sha=$2
    need_number "$pr" ready
    need_sha "$sha"
    out=$(sh "$root/tools/run/wait-for.sh" --cap "$settle_cap" --poll "$settle_poll" "sh $self ready-once $pr $sha" 2>&1)
    status=$?
    if [ "$status" -ne 0 ]; then
        printf '%s\n' "$out" | tail -n 1 >&2
        exit "$status"
    fi
    printf '%s\n' "$out" | grep -E '^(READY|RED|CONFLICTING): ' | tail -n 1
}

# One read of the pull request's merge state, the condition `settle` waits on.
merge_state() {
    pr=$1
    need_number "$pr" settle
    row=$(gh api "repos/$repo/pulls/$pr" --jq '[.merged, .state, (.merge_commit_sha // "-")] | @tsv' 2>/dev/null)
    tab=$(printf '\t')
    merged=${row%%"$tab"*}
    rest=${row#*"$tab"}
    state=${rest%%"$tab"*}
    commit=${rest#*"$tab"}
    if [ "$merged" = true ]; then
        printf 'merge-state: #%s merged %s\n' "$pr" "$commit"
    elif [ "$state" = closed ]; then
        printf 'merge-state: #%s closed without a merge\n' "$pr"
    else
        printf 'merge-state: #%s not merged yet (%s)\n' "$pr" "${state:-unread}" >&2
        exit 1
    fi
}

settle() {
    run=$1 pr=$2 ruled=${3:-}
    need_number "$pr" settle
    [ -z "$ruled" ] || [ "$ruled" = none ] || need_number "$ruled" settle
    out=$(sh "$root/tools/run/wait-for.sh" --cap "$settle_cap" --poll "$settle_poll" "sh $self merge-state $pr" 2>&1)
    status=$?
    if [ "$status" -ne 0 ]; then
        printf '%s\n' "$out" | tail -n 1 >&2
        exit "$status"
    fi
    line=$(printf '%s\n' "$out" | grep '^merge-state:' | tail -n 1)
    case $line in
        "merge-state: #$pr merged "*)
            sha=${line##* }
            printf 'MERGED: %s for #%s\n' "$sha" "$pr"
            closes=$(sh "$gh_issue" closes "$pr" 2>/dev/null) || closes='[]'
            issues=$(printf '%s' "$closes" | tr -d '[] \n' | tr ',' ' ')
            released=''
            for n in $issues; do
                if sh "$gh_issue" close "$n" > /dev/null 2>&1; then
                    printf 'CLOSED: #%s\n' "$n"
                else
                    printf 'LEFT: #%s close did not take; run `sh tools/run/gh-issue.sh close %s`\n' "$n" "$n"
                fi
                sh "$run_dir" release "$run" "$n"
                released="$released $n"
            done
            if [ -n "$ruled" ] && [ "$ruled" != none ]; then
                case " $released " in
                    *" $ruled "*) ;;
                    *) sh "$run_dir" release "$run" "$ruled" ;;
                esac
            fi ;;
        *)
            printf 'LEFT: #%s %s\n' "$pr" "${line#merge-state: #"$pr" }" ;;
    esac
}

case ${1:-} in
    main) [ $# -le 2 ] || usage; main_ci "${2:-}" ;;
    check) [ $# -ge 2 ] && [ $# -le 3 ] || usage; check "$2" "${3:-}" ;;
    ready) [ $# -eq 3 ] || usage; ready "$2" "$3" ;;
    ready-once) [ $# -eq 3 ] || usage; ready_once "$2" "$3" ;;
    merge-state) [ $# -eq 2 ] || usage; merge_state "$2" ;;
    settle) [ $# -ge 3 ] && [ $# -le 4 ] || usage; settle "$2" "$3" "${4:-}" ;;
    *) usage ;;
esac
