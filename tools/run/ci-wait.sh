#!/bin/sh
# Waits until CI on one head of a pull request has an answer, and writes that
# answer to a file. It is for a loop script that starts a verifier only on a
# green head, so that no model waits for CI (#2873). That script is `iterate.sh`
# of #2871, and until it lands nothing calls this and a verifier waits for CI as
# `.claude/agents/hw-verify.md` says.
#
#     sh tools/run/ci-wait.sh <PR> <full sha> <scratch>
#
# AN AGENT MUST NOT RUN THIS. It blocks until it has an answer, for two hours
# at most, and a Bash call of an agent ends long before that. An agent waits
# with `sh tools/run/wait-for.sh 'sh tools/run/pr-settled.sh <PR> <sha>'`,
# whose cap HW-PD-0007 and HW-PD-0021 rule. Those two bound a turn of a model,
# and nothing here has one: this starts no model, posts nothing and pushes
# nothing.
#
# WHAT IT COSTS. A verifier that waits for CI runs its attacks beside the wait.
# In a loop with this script the wait comes before them, so a round is longer
# on the clock and cheaper in tokens. Over the runs of 2026-12-25 to
# 2026-12-29, CI took 15.5 minutes at the median (208 push runs) and `Engine
# tests (Windows)` took 30.5 (112 runs). The owner accepted that trade.
#
# WHAT IT WAITS ON is every run and not only the required checks. Most red
# checks that came back from a verifier were `Engine tests (Windows)`, which no
# rule requires, and `ci-done.sh --required` would start the verifier before
# that check is red.
#
# # THE END STATES
#
# The last write of `<scratch>/ci-result.md` has the state on line 1, and
# stdout has the same line. Read both the line and the exit: a shell that dies
# can also exit 1.
#
#     CI: green                             0  every run and check passed
#     CI: red at <check>[, <check>]         1  at least one red check passes on main
#     CI: red-on-main <check>[, <check>]    3  main fails every red check too
#     CI: conflict                          4  the pull request does not merge cleanly
#     CI: moved <head>                      5  the pull request has another head
#     CI: unfinished <what>                 5  a limit below, or a cancelled check
#
# Exit 2 is a wrong argument, with no call made. Exit 6 is a result that could
# not be written. A caller stops on 5, on 6 and on an exit not in this list.
#
# `red-on-main` rests on the `red-on-main:` line of `pr-settled.sh`, which
# HW-PD-0031 rules, and it needs that line to name every red check. A red
# workflow run is not a check when a red check run belongs to it: `workflow CI`
# is red on both sides whenever any two jobs of it fail.
#
# `cancelled` gives a builder nothing to repair. When each red check that main
# passes was cancelled, the state is `unfinished`. Beside a failure, a
# cancelled check has its `CHECK:` line and is not on line 1.
#
# # THE FILE, WHOSE FORMAT THIS SCRIPT OWNS
#
#     CI: <as above>
#     HEAD: <full sha>
#     RED-ON-MAIN: <check>[, <check>] (main <sha>)
#     CHECK: <check>\t<conclusion>\t<path of the log, or ->\t<url>
#     FAILED: <check>\t<path of the log, or ->
#       <the excerpt, each line indented two spaces>
#
# `RED-ON-MAIN:` is there only when main fails one of the red checks. Such a
# check has no other line in the file, because it is not the builder's to
# repair. There is one `CHECK:` line for each other red check run, and one
# `FAILED:` block for each of those that was not cancelled.
#
# The first write is `CI: waiting`, before the first poll, so the file of an
# earlier head is never read as this one. Each write goes to a temporary name
# in <scratch> and is renamed. A log is `<scratch>/ci-log-<job id>.txt`, whole.
# The script deletes nothing.
#
# The excerpt is of the failed step alone, from its `##[group]Run` to its
# `##[error]`, and it has three parts: the first 5 lines of output, the lines
# that name a failure, and the last 25 lines. The last lines alone miss the
# failure: `cargo test --no-fail-fast` failed at line 546 of one Windows log
# and ended at line 5440. A line is cut at 300 characters, and a check has 80
# lines at most.
#
# # THE POLL
#
# Each one reads `mergeable` and the head before CI, because a conflicting
# pull request still has `push` runs: `ci-done.sh` can print `green` for a head
# that no `pull_request` run ever read. `mergeable` counts only when the head
# that GitHub answers for is <sha>. After a push the API can answer for the
# head before it, and a stale `false` would send the builder to repair a
# conflict that it has just repaired. A `false` in two polls in a row is a
# conflict. Another head in three polls in a row has moved, and CI is never
# read for a head that the pull request does not have. An empty answer is not
# yet, and never a verdict (#1357).
#
#     HW_CI_POLL         seconds between two polls, 60. One poll is about six
#                        API calls, and several loops share 5,000 an hour.
#     HW_CI_LIMIT        seconds for the whole wait, 7200. Of 112 Windows runs,
#                        111 ended in 39 minutes and one took 144.
#     HW_CI_START_LIMIT  seconds with no workflow run at all, 600.

set -u

root=$(cd "$(dirname "$0")/../.." && pwd)
repo=headwater-ai/headwater
poll=${HW_CI_POLL:-60}
limit=${HW_CI_LIMIT:-7200}
start_limit=${HW_CI_START_LIMIT:-600}

refuse() { echo "ci-wait: $1" >&2; echo "  sh tools/run/ci-wait.sh <PR> <full sha> <scratch>" >&2; exit 2; }

[ $# -eq 3 ] || refuse "needs a pull request, a commit and a scratch directory."
pr=$1 sha=$2 scratch=$3
case $pr in '' | *[!0-9]*) refuse "\`$pr\` is not a pull request number." ;; esac
case $sha in *[!0-9a-f]*) refuse "\`$sha\` is not a commit: forty lower-case hex digits." ;; esac
[ ${#sha} -eq 40 ] || refuse "\`$sha\` is not a commit: forty lower-case hex digits."
[ -d "$scratch" ] || refuse "\`$scratch\` is not a directory."
for n in "$poll" "$limit" "$start_limit"; do
    case $n in '' | *[!0-9]*) refuse "\`$n\` is not a number of seconds." ;; esac
done

result="$scratch/ci-result.md"
tab=$(printf '\t')

# A call on a stalled network must not hold a poll, as in `wait-for.sh`.
call() { timeout -k 10 120 "$@"; }

# write <line 1> <the lines after HEAD, or nothing>
write() {
    { printf '%s\nHEAD: %s\n' "$1" "$sha" && { [ -z "$2" ] || printf '%s\n' "$2"; }; } 2>/dev/null > "$result.part" &&
        mv -f "$result.part" "$result" && return 0
    echo "ci-wait: \`$result\` could not be written, so there is no answer." >&2
    exit 6
}

# finish <exit> <line 1> <the lines after HEAD, or nothing>
finish() {
    write "$2" "$3"
    printf '%s\n' "$2"
    exit "$1"
}

# read_ci: the workflow runs in `runs` and the check runs in `checks`, one row
# each. False when GitHub did not answer both.
read_ci() {
    runs=$(call gh api "repos/$repo/actions/runs?head_sha=$sha&per_page=100" \
        --jq '.workflow_runs[] | [.id, .status, (.conclusion // "-"), .name, (.check_suite_id // "-"), (.html_url // "-")] | @tsv' 2>/dev/null) || return 1
    checks=$(call gh api "repos/$repo/commits/$sha/check-runs?per_page=100" \
        --jq '.check_runs[] | [.id, .status, (.conclusion // "-"), .name, (.check_suite.id // "-"), (.html_url // "-"), (.app.slug // "-")] | @tsv' 2>/dev/null) || return 1
}

# excerpt <log>: the three parts of the failed step that the header names.
# The bytes that are no text go before the match, and awk reads bytes, so a cut
# takes off a character it would split.
excerpt() {
    LC_ALL=C tr -d '\r' < "$1" |
        LC_ALL=C sed -e "s/$(printf '\033')\[[0-9;?]*[A-Za-z]//g" -e 's/^[0-9][0-9-]*T[0-9:.]*Z \{0,1\}//' |
        LC_ALL=C awk '
            { text[NR] = $0 }
            ended { next }
            /^##\[error\]/ { last = NR; next }
            last && (/^##\[group\]/ || /^Post job cleanup/) { ended = 1; next }
            !last && /^##\[group\]Run/ { run = NR }
            END {
                if (!last) last = NR
                from = run + 1
                for (i = from; i <= last; i++) if (text[i] ~ /^##\[endgroup\]/) { from = i + 1; break }
                for (i = from; i <= last; i++) if (i < from + 5 || i > last - 25) { keep[i] = 1; kept++ }
                for (i = from; i <= last; i++) {
                    if (text[i] ~ /panicked at /) named = i + 2
                    if (i in keep) continue
                    if (i <= named || text[i] ~ /^test .* \.\.\. FAILED/ || text[i] ~ /^error/ || text[i] ~ /^ *FAIL /) match_at[++matches] = i
                }
                room = 80 - kept
                if (matches > room) { left = matches - (room - 1); matches = room - 1 }
                for (i = 1; i <= matches; i++) keep[match_at[i]] = 1
                for (i = from; i <= last; i++) if (i in keep) {
                    line = text[i]
                    if (length(line) > 300) { line = substr(line, 1, 300); sub(/[\300-\377][\200-\277]*$/, "", line); line = line "..." }
                    print "  " line
                }
                if (left) print "  (" left " more matching lines are left out; the whole log is at the path above)"
            }'
}

# fetch_log <job id>: the path of the whole log in `log`, or `-`. A second try
# one poll later, because a job that has just ended can have no log yet.
fetch_log() {
    log="$scratch/ci-log-$1.txt"
    for try in 1 2; do
        [ "$try" = 1 ] || sleep "$poll"
        if call gh api "repos/$repo/actions/jobs/$1/logs" > "$log.part" 2>/dev/null && [ -s "$log.part" ]; then
            mv -f "$log.part" "$log" && return 0
        fi
    done
    log=-
}

# names <rows>: the third field of each row, once, joined with a comma.
names() { printf '%s\n' "$1" | awk -F"$tab" 'NF && !($3 in seen) { seen[$3] = 1; out = out (out == "" ? "" : ", ") $3 } END { print out }'; }

# red: CI on the head has finished red, and `settled` holds what
# `pr-settled.sh` printed. It returns only when there is no answer yet.
red() {
    read_ci || { why='the red checks could not be read'; return; }
    # Somebody started a run again after `pr-settled.sh` read it.
    if printf '%s\n%s\n' "$runs" "$checks" | awk -F"$tab" 'NF && $2 != "completed" { open = 1 } END { exit !open }'; then
        why='a run started again while the red checks were read'
        return
    fi
    on_main=$(printf '%s\n' "$settled" | sed -n 's/^red-on-main: \(.*\) (main [0-9a-f]*)$/\1/p')
    main_sha=$(printf '%s\n' "$settled" | sed -n 's/^red-on-main: .* (main \([0-9a-f]*\))$/\1/p')
    superseded=$(printf '%s\n' "$settled" | sed -n 's/^run \([0-9]*\) cancelled .* (superseded, .*)$/\1/p' | paste -sd' ' -)
    # One row for each red entry: `main` or `branch`, conclusion, name, id or
    # `-` when it has no log, url. ci-done.sh owns what red means, and which
    # runs count for nothing.
    entries=$(RUNS="$runs" CHECKS="$checks" ON_MAIN="$on_main" SUPERSEDED="$superseded" awk -v t="$tab" '
        function bad(c) { return c != "success" && c != "skipped" && c != "neutral" }
        function row(c, name, id, url, as) {
            as = name; gsub(/,/, ", ", as) # as ci-done.sh writes a name that has a comma
            print (index(", " ENVIRON["ON_MAIN"] ", ", ", " as ", ") ? "main" : "branch") t c t name t id t url
        }
        BEGIN {
            nr = split(ENVIRON["RUNS"], run, "\n")
            for (i = 1; i <= nr; i++) if (split(run[i], f, t) >= 6 && index(" " ENVIRON["SUPERSEDED"] " ", " " f[1] " ")) { gone[f[1]] = 1; if (f[5] != "-") dead[f[5]] = 1 }
            nc = split(ENVIRON["CHECKS"], check, "\n")
            for (i = 1; i <= nc; i++) if (split(check[i], f, t) >= 7 && !(f[5] in dead) && bad(f[3])) {
                if (f[5] != "-") owner[f[5]] = 1
                row(f[3], f[4], f[7] == "github-actions" ? f[1] : "-", f[6])
            }
            for (i = 1; i <= nr; i++) if (split(run[i], f, t) >= 6 && !(f[1] in gone) && bad(f[3]) && !(f[5] in owner)) row(f[3], "workflow " f[4], "-", f[6])
        }')
    main_rows=$(printf '%s\n' "$entries" | grep "^main$tab")
    cancelled=$(printf '%s\n' "$entries" | grep "^branch${tab}cancelled$tab")
    defects=$(printf '%s\n' "$entries" | grep "^branch$tab" | grep -v "^branch${tab}cancelled$tab")
    [ -n "$entries" ] || { why='CI is red, and no red check could be read'; return; }

    body=
    add() { body="$body${body:+
}$1"; }
    [ -z "$main_rows" ] || add "RED-ON-MAIN: $(names "$main_rows") (main $main_sha)"
    if [ -z "$defects$cancelled" ]; then
        finish 3 "CI: red-on-main $(names "$main_rows")" "$body"
    fi
    blocks=
    while IFS=$tab read -r _ conclusion name id url; do
        [ -n "$name" ] || continue
        log=-
        [ "$conclusion" = cancelled ] || [ "$id" = - ] || fetch_log "$id"
        add "CHECK: $name$tab$conclusion$tab$log$tab$url"
        [ "$conclusion" != cancelled ] || continue
        if [ "$log" != - ]; then said=$(excerpt "$log")
        elif [ "$id" != - ]; then said='  The log could not be read. The URL above has it.'
        else said='  This has no Actions job, so it has no log. The URL above has it.'; fi
        blocks="$blocks${blocks:+
}FAILED: $name$tab$log
$said"
    done <<ROWS
$defects
$cancelled
ROWS
    [ -z "$blocks" ] || add "$blocks"
    if [ -z "$defects" ]; then
        finish 5 "CI: unfinished $(names "$cancelled" | sed 's/, / (cancelled), /g') (cancelled)" "$body"
    fi
    finish 1 "CI: red at $(names "$defects")" "$body"
}

# poll_once: one poll. It ends the script on an answer, and otherwise it leaves
# in `why` what the wait is on.
poll_once() {
    # shellcheck disable=SC2046
    set -- $(call gh api "repos/$repo/pulls/$pr" --jq '"\(.mergeable) \(.mergeable_state) \(.head.sha)"' 2>/dev/null)
    [ $# -eq 3 ] || { why="GitHub answered nothing for pull request $pr"; return; }
    if [ "$3" != "$sha" ]; then
        conflicts=0 moved=$((moved + 1)) why="the head of the pull request reads $3"
        [ "$moved" -lt 3 ] || finish 5 "CI: moved $3" ''
        return
    fi
    moved=0
    if [ "$1" = false ]; then
        conflicts=$((conflicts + 1)) why='mergeable read false once'
        [ "$conflicts" -lt 2 ] || finish 4 'CI: conflict' ''
        return
    fi
    conflicts=0
    [ "$1" = true ] || { why='mergeable is not computed'; return; }

    settled=$(call sh "$root/tools/run/pr-settled.sh" "$pr" "$sha" 2>&1)
    if [ $? -ne 0 ]; then
        why=$(printf '%s\n' "$settled" | tail -n 1)
        why=${why:-CI could not be read}
        case $why in
            *'no workflow run yet'*) no_run_since=${no_run_since:-$(date +%s)} ;;
            *'not finished'*) no_run_since= ;;
        esac
        return
    fi
    # It read the pull request again, and the answer can have changed since.
    why='the pull request changed while CI was read'
    printf '%s\n' "$settled" | grep -q '^mergeable: true ' || return
    printf '%s\n' "$settled" | grep -q '^head: ' && return
    printf '%s\n' "$settled" | grep -q '^ci-done: [0-9a-f]* green$' && finish 0 'CI: green' ''
    printf '%s\n' "$settled" | grep -q '^ci-done: [0-9a-f]* red: ' && red
}

# unfinished: each entry that is not complete, with its status, so that a
# queued job reads as the runner and not as the branch.
unfinished() {
    entries=
    read_ci && entries=$(RUNS="$runs" CHECKS="$checks" awk -v t="$tab" 'BEGIN {
        n = split(ENVIRON["CHECKS"], row, "\n")
        for (i = 1; i <= n; i++) if (split(row[i], f, t) >= 7 && f[2] != "completed") { owner[f[5]] = 1; out = out (out == "" ? "" : ", ") f[4] " (" f[2] ")" }
        n = split(ENVIRON["RUNS"], row, "\n")
        for (i = 1; i <= n; i++) if (split(row[i], f, t) >= 6 && f[2] != "completed" && !(f[5] in owner)) out = out (out == "" ? "" : ", ") "workflow " f[4] " (" f[2] ")"
        print out }')
    finish 5 "CI: unfinished ${entries:-$why}" ''
}

write 'CI: waiting' ''
start=$(date +%s)
conflicts=0 moved=0 no_run_since= why=
while :; do
    poll_once
    now=$(date +%s)
    [ -z "$no_run_since" ] || [ $((now - no_run_since)) -lt "$start_limit" ] || finish 5 'CI: unfinished no workflow run started' ''
    left=$((start + limit - now))
    [ "$left" -gt 0 ] || unfinished
    [ "$left" -lt "$poll" ] && sleep "$left" || sleep "$poll"
done
