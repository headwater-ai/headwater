#!/bin/sh
# The loop for one issue of a build-order run: build, gate, publish, wait for
# CI, verify and rework, until a verifier passes the branch or the loop stops.
# It needs no model (#2871, HW-PD-0034): a verdict has three words, and each has
# one act. `.claude/commands/next-run.md` starts it after an adjudication, and
# `.claude/skills/hw-run-parent/SKILL.md` says what a parent does with a report.
#
#     sh tools/run/iterate.sh start <run> <issue|none> mode=<mode> [issue-usd=<n>] [call-usd=<n>] [verify-usd=<n>] [again=yes]
#     sh tools/run/iterate.sh loop <run> <issue|none> mode=<mode> [the same]
#     sh tools/run/iterate.sh wait <run> <issue|none>
#
# `start` puts the loop in a unit of its own, prints `LOOP: <unit or pid>` and
# returns. The unit is `hw-iterate-<run>-<issue>`, from `systemd-run --user`,
# or a process of its own session where there is no user manager. So the end of
# the process that called `start` does not end the loop. `loop` is the loop
# itself, in the foreground, and `iterate.sh <run> <issue>` is the same thing.
# `wait` blocks until the loop has ended and prints its report. After 3,300
# seconds it prints `RE-ISSUE`, and the caller runs the same call again. In a run
# that drains it prints `DRAIN` for the loop of an issue that still runs, so that
# it does not hold the session of the parent open: the next session finds the
# checkpoint. The loop of `none` has no checkpoint, so no later session would hear
# of it, and `wait` stays until its report.
#
# `none` is the build of the run lessons, and a run can have several, each with a
# dispatch file of its own from `run-dir.sh dispatch <run> none iterate`.
#
# Run it from a checkout of `main`. Each script that it calls is the one beside
# it, and so is the list of attacks. A branch cannot change any of them.
#
# # THE EXITS
#
#     start   0 the loop runs (`LOOP:`), ran already (`LIVE:`) or had passed; 1 a `STOP:`; 2 a refusal
#               A first line can open `BEFORE:`, for `none` alone.
#     loop    0 PASS; 1 STOP; 2 a refusal; 3 BLOCKED; 143 a signal
#     wait    0 a report; 2 `RE-ISSUE`, `DRAIN` or a refusal
#
# # THE MODE
#
# `mode=` is the permission mode of every process that the loop starts, and
# `HW_ITERATE_MODE` gives it where the argument does not. There is no default,
# because a call with no mode takes the one of the user settings, which can be a
# bypass of every check. A bypass needs a ruling of the owner, so this script
# refuses one. It has no argument that passes more options to `claude`, because
# an option can widen the mode.
#
# The first `init` line of a stream says what mode the process got. When it is
# not the one that was asked for, the process is ended and the loop stops.
#
# Each builder and each verifier is denied the merge calls that an agent
# usually writes: `gh pr merge`, and through `gh api` the merge endpoint of a
# pull request and three GraphQL mutations. A deny rule matches the text of a
# command, where `*` is any text. So it is a guard against a mistake and not a
# wall: it does not stop a script that makes the call, `gh` by its path or with
# an option before its verb, a query that is in a file, or another client. It
# also denies a read of the merge endpoint.
#
# # THE PROCESSES
#
# The builder is one session for the whole slice, `claude -p --agent hw-build`,
# and each finding goes to it with `--resume`. Each verifier is a new session.
# The block of each verifier goes to the end of `verify-report.md`, and a `FAIL`
# also to `finding-<slice>-<round>.md` beside it, which the next attacks name.
# The first message of a process is the path that `run-dir.sh dispatch` prints.
# A later one is the path of the file with the finding, or the block of a
# verdict word for word.
#
# A process gets none of the harness variables of the caller. Its stream is
# kept whole. After it ends, these are read in this order:
#
#   1. The mode, as above. A stream with no `init` line is a stop.
#   2. A refusal, which is an entry of `permission_denials`. The result line
#      says `success` beside one. When the tool result of the entry opens
#      `PreToolUse:<tool> hook error`, a hook of this repository told the agent
#      to correct its call, and the loop counts it and goes on. Every other
#      entry is a stop that names the command, and so is an entry with no tool
#      result, because a doubt is not a pass. The loop never tries again in
#      another mode and never adds a rule.
#   3. The status 429, which is the limit of the plan. A resume at once would
#      meet it again, so it is a stop and not a death.
#   4. A budget, below.
#   5. No result, an error, another exit than 0, or no block: the process died.
#   6. The block, by the names of its lines and never by their place. A line
#      whose name this script does not know goes to the report.
#
# # THE ROUTING
#
#     a builder returns              gate.sh, build-note.sh, push, the pull request, `built`, ci-wait.sh, a verifier
#     a builder has no commit        STOP
#     a builder dies                 one resume; a second death in a row is a STOP
#     the gate or CI fails           the builder, with the path of the result file
#     CI fails on `main` too         `verified-blocked`, BLOCKED
#     a conflict                     gate.sh, which merges `origin/main`; no model
#     PASS                           `verified-pass`, PASS
#     PASS with a case               the builder, once; then cases-only.sh says if a new verify is due
#     FAIL                           `verified-fail`, a round, the builder with the block
#     BLOCKED                        by the first line of FIRED: a conflict, `red-on-main:` or `disk:`
#     a verifier dies, or its HEAD   one more verifier; then a STOP
#       is another commit
#
# A green CI counts only when the `pull_request` runs of the head exist,
# because the `push` runs are there first. `ci.yml` always has one.
# `engine-windows.yml` has one when the branch changes a path of its filter.
#
# # THE LIMITS, for one slice of an issue
#
# THREE FAILED ROUNDS. A `FAIL` is a round, and so is a veto of the parent,
# which is a `verified-fail` checkpoint whose `verify=` is not the report of a
# verifier. After the third, every `start` prints `STOP: #<issue> has 3 failed
# rounds`. Each round in `rounds=` of the checkpoint of another loop counts too,
# unless its stage is `verified-pass`. Such a checkpoint does not say how a round
# ended, and the agent that ran the loop before #2871 counted a PASS there. So
# after a takeover the limit can come before the third failure, and the `STOP`
# then says how many rounds come from that checkpoint. A veto of a PASS is the
# round of that PASS and not one more. EIGHT REPAIRS. A repair is a builder that is resumed or replaced for
# any cause, or a gate that a conflict asked for. No argument lifts either one.
# A new slice does, and only that:
#
#     an issue   an `adjudicated` checkpoint whose note has other bytes than the
#                note of the slice before
#     `none`     a dispatch file that is not the one of the slice before, once
#                that slice has a `PASS` or a `STOP` in its report. The same file
#                again prints the same report. `again=yes` goes on with a slice
#                that stopped, whatever the file says.
#
# A new slice of `none` prints `BEFORE:` with the verdict and the report of the
# one before it, in case nobody read that.
#
# THREE BUDGETS, in dollars:
#
#     call-usd     HW_ITERATE_CALL_USD     25   one call of the builder
#     verify-usd   HW_ITERATE_VERIFY_USD   10   one verifier
#     issue-usd    HW_ITERATE_ISSUE_USD    60   the slice, questions included
#
# They come from the transcripts of one session: 7 of 115 builders cost more
# than $25 over their whole life, the largest of 195 verifiers cost $8.70, and
# the largest of 68 issues cost $57. Those figures leave out the agents that a
# builder starts, which `total_cost_usd` includes, and most of the builders ran
# at `medium` effort, before #2875. So read them as low.
#
# `--max-budget-usd` counts one call, and `total_cost_usd` counts the session.
# So a call costs its total less the last total of its session. A call that
# ends with no result line costs its whole limit, because nobody knows what it
# cost. A call gets the smaller of its own limit and what is left for the slice.
#
# AFTER A STOP, `start` prints it again and starts nothing. `again=yes` clears
# it, except for the two limits above. A budget also needs a higher `issue-usd`.
#
# # THE STATE, in `<run>/iterate/<issue>/`
#
# `current` names the directory of the slice, which is the first 12 digits of
# the sha256 of the note, or for `none` of the dispatch file. A slice of `none`
# also ends its branch with that name, and it has a scratch directory of its own,
# `<scratch root>/lessons-<slice>/run-lessons-<run>/`, so that no note of an
# earlier slice is read as its own. The directory of a slice has:
#
#     next            the step that is due, written before the step
#     seen            the checkpoint as this loop last wrote or read it
#     due             a checkpoint that is not written yet
#     builder         the session and the tree of the builder
#     verify-tree     the one tree of every verifier
#     rounds, repairs, costs, refused, attacks, stopped
#     dispatch        for `none`, the dispatch file that the slice runs
#     applies         for `none`, the APPLY lines at its start, which a PASS marks as applied
#     open            the call that runs; child, its pid and start time
#     stream-<n>-*    the output of each process, and prompt-<n> what it was given
#     lock, owner, loop.log, report
#
# The loop does not read `drain`, and only the `wait` for an issue does. It needs no parent, so it
# goes on when one ends.
#
# A loop that starts again goes on from `next`. A checkpoint that differs from
# `seen` was written by somebody else, and it wins. A round that only its
# `rounds=` knows is an `OTHER` line in `rounds`, and in the report. A checkpoint
# that `run-dir.sh` refused is a stop, and the next `start` writes it before
# anything else. The loop holds `lock` for its whole life, and no child inherits
# it. When a process of a killed loop still runs, `start` names its pid and
# starts nothing beside it.
#
# # THE TREES
#
# `tools/repo/new-worktree.sh` makes two for each slice, and nothing retires
# them (HW-OBL-0248). A session reads `.claude/` from its tree, so the tree of
# the verifier goes back to `origin/main` before each verify. The branch would
# otherwise bring its own verifier. A dirty tree is left as it is, and the next
# verifier gets a new one.
#
# A resumed builder reads the settings of its own branch. When `permissions`
# in `.claude/settings.json` is not what it is at the merge base, or the tree
# has a `.claude/settings.local.json`, the loop stops. It does not read the
# hooks that a branch changes, and a hook can allow a call.
#
# # THE TWO QUESTIONS
#
# Each is one call of a small model with no tools, over one file, and the
# answer is one word. Any other text counts as no answer.
#
#   attacks   once, after the first build: `NONE`, or the key of one more
#             heading of `hw-verification-bar` that the change needs.
#   finding   only where a `verified-fail` checkpoint meets a loop with no state
#             of its own, `build.md` has a `## Follow-up`, and the head is newer
#             than the checkpoint: `VERIFY` when the finding is answered, and
#             `BUILD` when it is not. No answer is `BUILD`.
#
# # THE REPORT
#
#     VERDICT: PASS | STOP | BLOCKED
#     PR: #<number>
#     HEAD: <the commit to merge>
#     ROUNDS: <n>, then one line for each round, and the reason of a STOP
#     UNCHECKED: <from the last verify>
#     EXPLORE: <from the builder>
#     NOTES: <build.md>, <verify-report.md>
#     COST: $<sum> of $<limit>, <n> calls
#     REFUSED: <n> by a hook of this repository
#
# and then each line of a block that this script does not know.
#
# For a fixture: HW_ITERATE_POLL, the seconds between two polls (60),
# HW_ITERATE_TICK, between two reads of a stream that has no `init` line yet
# (1), HW_ITERATE_RUNS_LIMIT, for the `pull_request` runs (600), and
# HW_ITERATE_WAIT, the cap of `wait` (3300). It needs `jq`, `flock`, `setsid`
# and `/proc`.

set -u

root=$(cd "$(dirname "$0")/../.." && pwd -P)
repo=headwater-ai/headwater
run_dir="$root/tools/run/run-dir.sh"
max_fails=3
max_repairs=8
poll=${HW_ITERATE_POLL:-60}
tick=${HW_ITERATE_TICK:-1}
runs_limit=${HW_ITERATE_RUNS_LIMIT:-600}
wait_cap=${HW_ITERATE_WAIT:-3300}
# The `paths:` of the `pull_request` trigger of `engine-windows.yml`. A case
# compares the two.
windows_paths='^(engine/.*|\.github/workflows/engine-windows\.yml)$'
tab=$(printf '\t')

refuse() { printf 'iterate: %s\n' "$1" >&2; exit 2; }
usage() {
    sed -n '/^#     sh tools\/run\/iterate.sh/p' "$0" | sed 's/^# *//' >&2
    exit 2
}

# --- the arguments ---------------------------------------------------------------
verb=loop
case ${1:-} in start | loop | wait) verb=$1; shift ;; esac
[ $# -ge 2 ] || usage
run=$1 issue=$2
shift 2
case $issue in
    none) who='the run-lessons loop' ;;
    '' | *[!0-9]*) refuse "\`$issue\` is not an issue number or \`none\`." ;;
    *) who="#$issue" ;;
esac
mode=${HW_ITERATE_MODE:-}
issue_usd=${HW_ITERATE_ISSUE_USD:-60}
call_usd=${HW_ITERATE_CALL_USD:-25}
verify_usd=${HW_ITERATE_VERIFY_USD:-10}
again=''
[ "$verb" != wait ] || [ $# -eq 0 ] || usage
for pair in "$@"; do
    case $pair in
        mode=*) mode=${pair#*=} ;;
        issue-usd=*) issue_usd=${pair#*=} ;;
        call-usd=*) call_usd=${pair#*=} ;;
        verify-usd=*) verify_usd=${pair#*=} ;;
        again=yes) again=yes ;;
        *) refuse "\`$pair\` is no argument of \`$verb\`." ;;
    esac
done
if [ "$verb" != wait ]; then
    case $mode in
        '') refuse 'needs `mode=<mode>`, the permission mode of every process it starts. It has no default.' ;;
        *[!A-Za-z]*) refuse "\`$mode\` is not a permission mode." ;;
        *[Bb][Yy][Pp][Aa][Ss][Ss]* | *[Ss][Kk][Ii][Pp]*) refuse "\`$mode\` turns every permission check off, and that needs a ruling of the owner." ;;
    esac
    for usd in "$issue_usd" "$call_usd" "$verify_usd"; do
        printf '%s\n' "$usd" | grep -qE '^[0-9]+(\.[0-9]+)?$' || refuse "\`$usd\` is not a number of dollars."
    done
fi
for need in jq flock setsid git sha256sum; do
    command -v "$need" > /dev/null 2>&1 || refuse "\`$need\` is not on the path."
done
[ -r /proc/self/stat ] || refuse 'there is no /proc here, so a process cannot be known by its start time.'

main=$(cd "$(git -C "$root" rev-parse --path-format=absolute --git-common-dir)/.." && pwd -P) || exit 2
case $run in
    */*) dir=$run ;;
    *) dir=${HEADWATER_RUN_ROOT:-$main/.git/headwater-run}/$run ;;
esac
dir=$(cd "$dir" 2> /dev/null && pwd -P) || refuse "there is no run directory at \`$run\`."
runid=${dir##*/}
home=$dir/iterate/$issue
handover=$dir/handover/$issue
unit="hw-iterate-$runid-$issue"

# --- small readers -----------------------------------------------------------------
# t: a command that must not inherit the lock.
t() { "$@" 9>&-; }
sha_of() { sha256sum | cut -c1-64; }
# lines FILE: how many it has. No file has none.
lines() { if [ -f "$1" ]; then wc -l < "$1" | tr -d ' '; else echo 0; fi; }
one() { cat "$1" 2> /dev/null; }
# put FILE TEXT: whole or not at all.
put() { printf '%s\n' "$2" > "$1.part" && mv -f "$1.part" "$1" || refuse "cannot write $1."; }
goto() { put "$state/next" "$*"; }
say() { printf '%s %s\n' "$(date -u +%Y-%m-%dT%H:%M:%SZ)" "$*"; }
# flat: a text on one line, cut.
flat() { tr -s '\t\n' ' ' | sed 's/ *$//' | cut -c1-500; }
last_lines() { tail -n 3 "$1" 2> /dev/null | flat; }
# checkpoint KEY, dispatched KEY: a field of the checkpoint, and of the
# dispatch that `run-dir.sh accept` wrote.
checkpoint() { sed -n "s/^$1 //p" "$handover" 2> /dev/null | tail -n 1; }
dispatched() { sed -n "s/^$1: *//p" "$dispatch" 2> /dev/null | head -n 1; }
# started PID: the start time of a process that runs, and nothing for one that
# is gone or that nobody has waited for yet. The name of a process can hold a
# space or a bracket, so the fields are counted from the last bracket.
started() { sed 's/.*) //' "/proc/$1/stat" 2> /dev/null | awk '$1 != "Z" { print $20 }'; }
# held DIR: a loop holds the lock of this slice.
held() { [ -e "$1/lock" ] && ! (exec 8>> "$1/lock"; flock -n -s 8); }
# survivor DIR: the pid of a process that a killed loop left alive.
survivor() {
    [ -s "$1/child" ] || return 1
    read -r left_pid left_start left_what < "$1/child"
    [ -n "$left_start" ] && [ "$(started "$left_pid")" = "$left_start" ]
}
# count TEXT FILE: how many of its lines hold TEXT, and 0 for no file.
count() { cat "$2" 2> /dev/null | grep -cF -e "$1" || :; }
# The rounds that count toward the limit: each FAIL and veto, and each round that
# only the checkpoint of another loop knows.
counted() { cat "$state/rounds" 2> /dev/null | grep -cE '^(FAIL|OTHER)' || :; }
spent() { awk -F "$tab" '{ s += $5 } END { printf "%.4f", s }' "$state/costs" 2> /dev/null; }
usd() { awk -v n="$1" 'BEGIN { printf "%.2f", n }'; }
# less A B: is A a smaller number than B?
less() { awk -v a="$1" -v b="$2" 'BEGIN { exit !(a + 0 < b + 0) }'; }

# --- wait ------------------------------------------------------------------------------
if [ "$verb" = wait ]; then
    since=$(date +%s)
    while :; do
        state=$home/$(one "$home/current")
        [ -s "$home/current" ] && [ -d "$state" ] || refuse "no loop of $who has started in run $runid."
        if ! held "$state"; then
            if [ -s "$state/report" ]; then cat "$state/report"; else
                printf 'VERDICT: STOP\nROUNDS: %s\nSTOP the loop is gone and left no report. Its log is %s\n' "$(counted)" "$state/loop.log"
            fi
            exit 0
        fi
        if [ "$issue" != none ] && [ -e "$dir/drain" ]; then
            echo "DRAIN: the loop of $who goes on without this session"
            exit 2
        fi
        if [ $(($(date +%s) - since)) -ge "$wait_cap" ]; then
            echo "RE-ISSUE: the loop of $who still runs after $wait_cap s. Run the same call again."
            exit 2
        fi
        sleep "$(awk -v p="$poll" 'BEGIN { print (p < 5 ? p : 5) }')"
    done
fi

# --- the scratch directory and the slice ---------------------------------------------------
if [ -z "${HEADWATER_SCRATCH:-}" ]; then
    [ -n "${CLAUDE_JOB_DIR:-}" ] || refuse 'no HEADWATER_SCRATCH and no CLAUDE_JOB_DIR, so there is no scratch directory.'
    HEADWATER_SCRATCH=$CLAUDE_JOB_DIR/tmp
fi
HEADWATER_SCRATCH=$(cd "$HEADWATER_SCRATCH" 2> /dev/null && pwd) || refuse 'the scratch root is not a directory.'
export HEADWATER_SCRATCH
if [ "$issue" = none ]; then scratch=$HEADWATER_SCRATCH/run-lessons-$runid; else scratch=$HEADWATER_SCRATCH/issue-$issue; fi
dispatch=$scratch/dispatch-iterate.md

# reported: the slice of `none` in `state` has ended, and its report says how.
reported() {
    case $(sed -n 1p "$state/report" 2> /dev/null) in
        'VERDICT: PASS') ;;
        # The loop that `again=yes` starts reads this too, before it removes the report.
        'VERDICT: STOP') [ -s "$state/stopped" ] && [ -z "$again" ] ;;
        *) false ;;
    esac
}
# open_slice: sets `state`, and makes it for a new slice.
open_slice() {
    slice=$(one "$home/current")
    state=''
    [ -z "$slice" ] || [ ! -d "$home/$slice" ] || state=$home/$slice
    if [ "$issue" = none ]; then
        [ -z "$state" ] || reported || return 0
    else
        [ -s "$handover" ] || refuse "$who has no checkpoint in run $runid. \`run-dir.sh accept\` writes the first."
        [ -z "$state" ] || [ "$(checkpoint stage)" = adjudicated ] || return 0
    fi
    # `none` has no note but the run id, and no checkpoint.
    if [ "$issue" = none ]; then
        note=$(dispatched note) branch=$(dispatched branch)
        [ -n "$note" ] && [ -n "$branch" ] || {
            [ -z "$state" ] || return 0
            refuse "there is no dispatch at $dispatch. \`run-dir.sh dispatch $runid none iterate\` writes it."
        }
        want=$(sha_of < "$dispatch" | cut -c1-12)
        [ "$want" != "$slice" ] || [ -z "$state" ] || return 0
        branch=$branch-$want
    else
        note=$(checkpoint note) branch=$(checkpoint branch)
        [ -f "$note" ] || refuse "the note of the checkpoint, \`$note\`, is not a file."
        want=$(sha_of < "$note" | cut -c1-12)
        [ "$want" != "$slice" ] || [ -z "$state" ] || return 0
        [ -n "$(dispatched branch)" ] || refuse "there is no dispatch at $dispatch. \`run-dir.sh accept\` writes it."
        [ -n "$branch" ] || branch=$(dispatched branch)
        [ "$branch" = "$(dispatched branch)" ] || refuse "the checkpoint names the branch \`$branch\` and the dispatch \`$(dispatched branch)\`. Run \`run-dir.sh accept\` again."
    fi
    # The slice before it still runs, so it is the one to speak of.
    if [ -n "$state" ] && { held "$state" || survivor "$state"; }; then return 0; fi
    [ "$issue" != none ] || [ -z "$state" ] ||
        echo "BEFORE: $(sed -n 1p "$state/report"), PR $(sed -n 's/^PR: //p' "$state/report" | head -n 1), $state/report"
    slice=$want state=$home/$want
    mkdir -p "$state" || refuse "cannot make $state."
    put "$state/note" "$note"
    put "$state/branch" "$branch"
    [ "$issue" != none ] || cp "$dispatch" "$state/dispatch" || refuse "cannot copy $dispatch."
    [ "$issue" != none ] || sh "$run_dir" applies "$dir" > "$state/applies" || refuse "cannot read the APPLY lines of $dir."
    waits=$(dispatched waits-on)
    put "$state/waits-on" "${waits:-none}"
    dispatched attacks | tr ';' '\n' | sed 's/^ *//; s/ *$//' | grep . > "$state/attacks"
    put "$home/current" "$slice"
}

# --- the end of a loop -----------------------------------------------------------------------
# field NAME FILE: the value of one line of a block, with the lines that belong
# to it. A name can be in bold or quoted, and a remark in brackets can follow it.
line_name='^[ \t>]*[*_`#]*[ \t]*[A-Z][A-Z-]*[*_`]*[ \t]*([(][^)]*[)])?[*_`]*[ \t]*:'
field() {
    [ -f "$2" ] || return 0
    awk -v want="$1" -v re="$line_name" '
        match($0, re) {
            name = substr($0, 1, RLENGTH); rest = substr($0, RLENGTH + 1)
            sub(/[(].*/, "", name); gsub(/[^A-Z-]/, "", name)
            on = name == want
            if (on) { sub(/^[*_`]+/, "", rest); sub(/^[ \t]+/, "", rest); print rest }
            next
        }
        on
    ' "$2" | sed -e 's/[[:space:]]*$//' | awk 'NF { for (; blank > 0; blank--) if (seen) print ""; blank = 0; print; seen = 1; next } { blank++ }'
}
# strangers FILE: the lines of a block whose name this script does not know.
strangers() {
    [ -f "$1" ] || return 0
    awk -v re="$line_name" '
        BEGIN { n = split("VERDICT HEAD RAN FIRED HELD CASES FOLLOWUPS UNCHECKED BRANCH PR FIXTURE PUSHED EXPLORE UPKEEP", k, " "); for (i = 1; i <= n; i++) known[k[i]] = 1 }
        match($0, re) { name = substr($0, 1, RLENGTH); sub(/[(].*/, "", name); gsub(/[^A-Z-]/, "", name); on = !(name in known) }
        on && NF
    ' "$1"
}
write_report() { # VERDICT [REASON]
    {
        printf 'VERDICT: %s\n' "$1"
        printf 'PR: %s\n' "$(sed 's/^/#/' "$state/pr" 2> /dev/null | grep . || echo none)"
        printf 'HEAD: %s\n' "$(one "$state/head" | grep . || echo none)"
        printf 'ROUNDS: %s\n' "$(lines "$state/rounds")"
        [ ! -f "$state/rounds" ] || awk -F "$tab" '{ print NR ". " $1 " " $3 }' "$state/rounds"
        [ -z "${2:-}" ] || printf '%s %s\n' "$1" "$2"
        printf 'UNCHECKED: %s\n' "$(field UNCHECKED "$state/verify-block" | grep . || echo 'no verifier wrote this line')"
        [ ! -s "$state/unheld" ] || cat "$state/unheld"
        printf 'EXPLORE: %s\n' "$(field EXPLORE "$state/builder-block" | grep . || echo 'the builder wrote no such line')"
        printf 'NOTES: %s, %s\n' "$scratch/build.md" "$verify_report"
        printf 'COST: $%s of $%s, %s calls\n' "$(usd "$(spent)")" "$(usd "$issue_usd")" "$(lines "$state/costs")"
        printf 'REFUSED: %s by a hook of this repository\n' "$(count "${tab}hook$tab" "$state/refused")"
        one "$state/asked"
        strangers "$state/builder-block"
        strangers "$state/verify-block"
    } > "$state/report.part"
    mv -f "$state/report.part" "$state/report"
}
# The target of the verify slot is 10-13 GB, so it goes before any report.
clean_slot() { [ -z "${running:-}" ] || t sh "$root/tools/run/verify-setup.sh" --clean "$issue" < /dev/null 2>&1; }
stop() { # KIND REASON, where the kind is `limit`, `budget` or `other`
    printf '%s\t%s\t%s\n' "$1" "$issue_usd" "$2" > "$state/stopped"
    write_report STOP "$2"
    clean_slot
    printf 'STOP: %s\n' "$2"
    exit 1
}
# stage NAME [KEY=VALUE...]: the checkpoint. DRAIN and STALE go to the log. One
# that is refused stays in `due`, and `preflight` writes it.
stage() {
    [ "$issue" != none ] || return 0
    printf '%s\n' "$@" > "$state/due"
    attacks=$(sed 's/,/ /g; s/[[:space:]][[:space:]]*/-/g' "$state/attacks" 2> /dev/null | paste -sd, -)
    [ -z "$attacks" ] || set -- "$@" "attacks=$attacks"
    said=$(t sh "$run_dir" stage "$dir" "$issue" "$@" "branch=$branch" "pr=$(one "$state/pr")" "rounds=$(counted)" \
        "note=$note" "build=$scratch/build.md" 2>&1) ||
        stop other "run-dir.sh refused the checkpoint \`$1\`: $(printf '%s\n' "$said" | flat)"
    cp "$handover" "$state/seen"
    rm -f "$state/due"
    [ -z "$said" ] || [ -z "${running:-}" ] || say "$said"
}
within_limit() {
    [ "$(counted)" -ge "$max_fails" ] || return 0
    others=$(grep -c '^OTHER' "$state/rounds" || :)
    [ "$others" -gt 0 ] || stop limit "$who has $max_fails failed rounds"
    stop limit "$who has $(counted) rounds that count toward the limit of $max_fails. $others of them come from the checkpoint of another loop, which does not say how they ended"
}
over_budget() { stop budget "budget, \$$(usd "$(spent)") of \$$(usd "$issue_usd") spent${1:+, $1}"; }

# --- before a loop: what the checkpoint and the state say ------------------------------------
# sync_checkpoint: a checkpoint that somebody else wrote sets the next step.
sync_checkpoint() {
    fresh=''
    [ -f "$state/next" ] || fresh=yes
    if [ "$issue" = none ]; then
        [ -z "$fresh" ] || goto fresh
        return
    fi
    cmp -s "$handover" "$state/seen" && return
    pr=$(checkpoint pr) stage_now=$(checkpoint stage) finding=$(checkpoint verify)
    [ -z "$pr" ] || put "$state/pr" "${pr#\#}"
    case $stage_now in
        adjudicated) goto fresh ;;
        built) goto ci - ;;
        verified-blocked) goto gate ;;
        verified-pass)
            [ -s "$state/head" ] || refuse "another loop passed $who. Its verdict is in \`$finding\`."
            goto passed "$(one "$state/head")" ;;
        verified-fail)
            [ -s "$finding" ] || refuse "the finding of the checkpoint, \`$finding\`, is not a file with text."
            goto finding "$finding"
            if [ "$finding" != "$verify_report" ] && ! [ "$finding" -ef "$verify_report" ]; then
                # A veto. A new PASS makes the same file a new veto.
                key="veto:$(sha_of < "$finding"):$(cat "$state/rounds" 2> /dev/null | grep -c '^PASS' || :)"
                grep -qF "$key" "$state/rounds" 2> /dev/null ||
                    printf 'FAIL\t%s\tthe veto of the parent, %s\n' "$key" "$finding" >> "$state/rounds"
                put "$state/attacks" "The list of the veto in $finding, and nothing else"
                [ -n "$fresh" ] || goto resume "$finding"
            fi ;;
        ruled-merge) refuse "$who is ruled for a merge, so its loop is over." ;;
        *) refuse "the checkpoint has the stage \`$stage_now\`, which this loop does not know." ;;
    esac
    # The rounds that another loop counted. A veto is one of them, because the
    # agent before #2871 counted the PASS that it refuses. So this comes after it. A
    # `verified-pass` ends the loop, and the limit has nothing to end.
    before=$(checkpoint rounds)
    case $before in '' | *[!0-9]*) before=0 ;; esac
    [ "$stage_now" != verified-pass ] || before=0
    have=$(counted)
    while [ "$have" -lt "$before" ]; do
        printf 'OTHER\tbefore\ta round of another loop, whose checkpoint does not say how it ended\n' >> "$state/rounds"
        have=$((have + 1))
    done
    rm -f "$state/cases" "$state/unheld"
    cp "$handover" "$state/seen"
}
# preflight: it ends the script when there is nothing to start.
preflight() {
    if survivor "$state"; then
        echo "STOP: pid $left_pid ($left_what) of a loop that was killed still runs. Nothing starts beside it. End that pid, or wait for it."
        exit 1
    fi
    if [ -s "$state/due" ]; then
        if cmp -s "$handover" "$state/seen"; then
            set --
            while IFS= read -r field; do set -- "$@" "$field"; done < "$state/due"
            stage "$@"
        else
            rm -f "$state/due"
        fi
    fi
    sync_checkpoint
    within_limit
    if [ -s "$state/stopped" ]; then
        IFS=$tab read -r kind at_usd why < "$state/stopped"
        # A loop that was killed between the two files of a stop.
        [ -s "$state/report" ] || write_report STOP "$why"
        case $kind:$again in
            limit:*) again='' ;;
            budget:yes) less "$at_usd" "$issue_usd" || { again='' why="$why. It needs a higher \`issue-usd\` than $at_usd"; } ;;
        esac
        [ -n "$again" ] || { echo "STOP: $why"; exit 1; }
        rm -f "$state/stopped" "$state/deaths" "$state/verify-deaths" "$state/conflict" "$state/no-fetch"
    fi
    read -r step arg < "$state/next"
    if [ "$step" = passed ]; then
        [ "$(sed -n 1p "$state/report" 2> /dev/null)" = 'VERDICT: PASS' ] || write_report PASS
        cat "$state/report"
        exit 0
    fi
}

open_slice
if [ "$issue" = none ]; then
    scratch=$HEADWATER_SCRATCH/lessons-${state##*/}/run-lessons-$runid
    # The file at the first path can be the one of the next slice by now.
    dispatch=$state/dispatch
fi
verify_report=$scratch/verify-report.md
exec 9>> "$state/lock"
if ! flock -w 2 9; then
    echo "LIVE: $(one "$state/owner")"
    exit 0
fi
branch=$(one "$state/branch") note=$(one "$state/note") slice=${state##*/}
preflight

# --- start ---------------------------------------------------------------------------------------
if [ "$verb" = start ]; then
    rm -f "$state/owner"
    exec 9>&-
    set -- loop "$dir" "$issue" "mode=$mode" "issue-usd=$issue_usd" "call-usd=$call_usd" "verify-usd=$verify_usd"
    log=$state/loop.log
    : >> "$log"
    if command -v systemd-run > /dev/null 2>&1 && systemctl --user show -p Version > /dev/null 2>&1; then
        # A unit has none of the environment of this process.
        export HW_ITERATE_UNIT="$unit"
        set -- -- sh "$root/tools/run/iterate.sh" "$@"
        for name in $(awk 'BEGIN { for (n in ENVIRON) print n }'); do
            case $name in
                PATH | XDG_CACHE_HOME | CLAUDE_CONFIG_DIR | CLAUDE_JOB_DIR | HW_* | HEADWATER_*) set -- "--setenv=$name" "$@" ;;
            esac
        done
        systemd-run --user --collect --quiet --unit="$unit" --same-dir -p OOMPolicy=continue \
            -p "StandardOutput=append:$log" -p "StandardError=append:$log" "$@" || { echo "iterate: the unit $unit did not start." >&2; exit 1; }
    else
        setsid sh "$root/tools/run/iterate.sh" "$@" >> "$log" 2>&1 < /dev/null &
    fi
    tries=0
    while [ ! -s "$state/owner" ]; do
        tries=$((tries + 1))
        [ "$tries" -lt 200 ] || { echo "iterate: the loop did not start. Read $log." >&2; exit 1; }
        sleep 0.1
    done
    echo "LOOP: $(one "$state/owner")"
    exit 0
fi

# --- the loop: children and signals -------------------------------------------------------------------
# `run-dir.sh dispatch` puts its files under the scratch root, so a slice of
# `none` gets a root of its own.
if [ "$issue" = none ]; then export HEADWATER_SCRATCH="${scratch%/*}"; fi
running=yes
child='' napper=''
rm -f "$state/report"
put "$state/owner" "${HW_ITERATE_UNIT:-pid $$}"
unset HW_ITERATE_UNIT
trees=$main/.claude/worktrees

# Every child runs in a session of its own and is waited for, because a shell
# runs no trap while a foreground child runs.
end_child() {
    [ -n "$child" ] || return 0
    kill -TERM "$child" 2> /dev/null
    tries=0
    while [ -n "$(started "$child")" ] && [ "$tries" -lt 600 ]; do tries=$((tries + 1)); sleep 0.2; done
    [ -z "$(started "$child")" ] || kill -KILL "$child" 2> /dev/null
    # What it started and left behind. The group has the pid of the child.
    kill -TERM "-$child" 2> /dev/null
}
ended() {
    trap '' TERM INT HUP
    [ -z "$napper" ] || kill "$napper" 2> /dev/null
    end_child
    rm -f "$state/child"
    say 'ENDED: a signal ended the loop. `start` goes on from here.'
    exit 143
}
trap ended TERM INT HUP
nap() { sleep "$1" 9>&- & napper=$!; wait "$napper"; napper=''; }
# spawn DIR IN OUT ERR COMMAND...: leaves the pid in `child`.
spawn() {
    at=$1 in=$2 so=$3 se=$4
    shift 4
    (cd "$at" && exec setsid "$@") < "$in" > "$so" 2> "$se" 9>&- &
    child=$!
    put "$state/child" "$child $(started "$child") ${what:-$*}"
    what=''
}
reap() { wait "$child"; status=$?; child=''; rm -f "$state/child"; }
# work NAME DIR COMMAND...: a script of this repository, to its end. Its streams
# are `<state>/NAME.out` and `.err`, and its exit is in `status`.
work() {
    out=$state/$1.out err=$state/$1.err
    at_dir=$2
    shift 2
    spawn "$at_dir" /dev/null "$out" "$err" "$@"
    reap
}

# --- one `claude` call ------------------------------------------------------------------------------------
# as_child: what the shell that becomes the child runs first. It drops what a
# child must not take from the caller of this loop.
as_child='for name in $(awk "BEGIN { for (n in ENVIRON) print n }"); do
    case $name in CLAUDECODE | CLAUDE_PID | CLAUDE_EFFORT | CLAUDE_JOB_DIR | CLAUDE_CODE_* | HW_ITERATE_* | HW_CARGO_SLOT) unset "$name" ;; esac
done
export CLAUDE_CODE_PRINT_BG_WAIT_CEILING_MS=0'
init_modes() { jq -rR 'fromjson? | select(type == "object" and .type == "system" and .subtype == "init") | .permissionMode // "none"' "$1" 2> /dev/null; }
# result FILTER: a field of the last result line of the stream.
result() { jq -rRn "[inputs | fromjson? | select(type == \"object\" and .type == \"result\")] | last // empty | $1 // empty" "$stream" 2> /dev/null; }

# call KIND AGENT --session-id|--resume SESSION TREE PROMPT LIMIT
call() {
    left=$(awk -v a="$issue_usd" -v b="$(spent)" 'BEGIN { printf "%.4f", a - b }')
    ! less "$left" 1 || over_budget
    limit=$7
    ! less "$left" "$limit" || limit=$left
    n=$(($(lines "$state/costs") + 1))
    kind=$1 session=$4 stream=$state/stream-$n-$1.jsonl asked_mode=$mode
    cp "$6" "$state/prompt-$n"
    printf '%s\t%s\t%s\t%s\t%s\t%s\n' "$kind" "$session" "$limit" "$stream" "$mode" "$n" > "$state/open"
    say "CALL: $n $kind $3 $session, at most \$$(usd "$limit")"
    slot=''
    [ "$kind" != verify ] || slot="HW_CARGO_SLOT=$verify_slot"
    what="claude, $kind"
    spawn "$5" "$state/prompt-$n" "$stream" "$state/stream-$n-$kind.err" \
        sh -c 'eval "$1"; shift; [ -z "$1" ] || export "$1"; shift; exec "$@"' claude "$as_child" "$slot" \
        claude -p --agent "$2" "$3" "$session" \
        --permission-mode "$mode" --permission-prompts none --strict-mcp-config \
        --disallowedTools 'Bash(gh pr merge*)' 'Bash(gh api *pulls/*/merge*)' 'Bash(gh api *mergePullRequest*)' \
        'Bash(gh api *enablePullRequestAutoMerge*)' 'Bash(gh api *enqueuePullRequest*)' --max-budget-usd "$limit" \
        --output-format stream-json --verbose
    # The mode is read while the process runs, so that one with a wrong mode
    # does no work.
    while :; do
        got=$(init_modes "$stream" | head -n 1)
        [ -z "$got" ] || break
        [ -n "$(started "$child")" ] || break
        nap "$tick"
    done
    [ -z "$got" ] || [ "$got" = "$mode" ] || end_child
    reap
    settle
}

# settle: what the call cost, one line of `costs`.
settle() {
    total=$(result .total_cost_usd)
    before=$(awk -F "$tab" -v s="$session" '$2 == s && $3 != "-" { t = $3 } END { print t }' "$state/costs" 2> /dev/null)
    cost=$(awk -v t="$total" -v b="$before" -v l="$limit" 'BEGIN { if (t == "") print l; else if (b != "" && t + 0 >= b + 0) printf "%.4f", t - b; else print t }')
    printf '%s\t%s\t%s\t%s\t%s\n' "$kind" "$session" "${total:--}" "$limit" "$cost" >> "$state/costs"
    rm -f "$state/open"
    say "COST: $n $kind \$$(usd "$cost"), \$$(usd "$(spent)") of \$$(usd "$issue_usd")"
}

# block NAME: the last text of the main session that has a line NAME, from that
# line on. A process can write more after its block, and an agent that it
# started can write a block of its own.
block() {
    jq -rRn --arg name "$1" '
        [inputs | fromjson? | select(type == "object")
            | if .type == "assistant" and .parent_tool_use_id == null and .isSidechain != true
              then (.message.content? | arrays | .[] | objects | select(.type == "text") | .text)
              elif .type == "result" then (.result | strings) else empty end
            | select(split("\n") | any(test("^[ \\t>]*[*_`#]*[ \\t]*" + $name + "[*_`]*[ \\t]*:")))] | last // empty' "$stream" 2> /dev/null |
        awk -v re="^[ \\t>]*[*_\`#]*[ \\t]*$1[*_\`]*[ \\t]*:" '
            $0 ~ re { text = ""; on = 1 }
            # A block inside a fence ends with it, and a fence inside a block is
            # a part of it.
            /^[ \t>]*```/ { if (!on) fenced = !fenced; else if (fenced) on = fenced = 0 }
            on { text = text $0 "\n" }
            END { printf "%s", text }'
}

# refusals: the entries of `permission_denials` that are not in `refused` yet,
# as `<id> <hook|stop> <tool> <command>`.
refusals() {
    jq -rRn '
        [inputs | fromjson? | select(type == "object")] as $all
        | ([$all[] | select(.type == "user") | .message.content? | arrays | .[] | objects | select(.type == "tool_result")
            | {key: (.tool_use_id // ""), value: (.content | if type == "string" then . elif type == "array" then (map(.text? // "") | join("")) else "" end)}]
            | from_entries) as $said
        | [$all[] | select(.type == "result") | .permission_denials? | arrays | .[] | objects] | unique_by(.tool_use_id // .) | .[]
        | (.tool_use_id // "-") as $id
        | [$id, (if ($said[$id] // "") | test("^PreToolUse:[^ ]+ hook error") then "hook" else "stop" end), (.tool_name // "a tool"),
            ((.tool_input.command? // .tool_input.file_path? // (.tool_input | tojson)) | tostring | gsub("\\s+"; " ") | .[0:300])] | @tsv' "$stream" 2> /dev/null |
        while IFS=$tab read -r id how tool text; do
            [ "$id" = - ] || ! cut -f1 "$state/refused" 2> /dev/null | grep -qxF "$id" || continue
            printf '%s\t%s\t%s\t%s\n' "$id" "$how" "$tool" "$text"
        done
}

# readings: the order of the header. It stops the loop, or leaves `dead` or
# `lived` in `outcome` and the block in `<state>/<kind>-block`.
readings() {
    case $kind in builder) name=BRANCH kept=$scratch/builder-block.md ;; *) name=VERDICT kept='' ;; esac
    block "$name" > "$state/block.part"
    modes=$(init_modes "$stream" | sort -u)
    if [ -z "$modes" ]; then
        [ "$kind" != builder ] || rm -f "$state/builder-started"
        stop other "the $kind process wrote no init line, so its mode is not known: $(last_lines "$state/stream-$n-$kind.err")"
    fi
    [ "$kind" != builder ] || put "$state/builder-started" "$session"
    [ "$modes" = "$asked_mode" ] || stop other "the $kind process was given the mode \`$asked_mode\` and its init line says \`$(printf '%s\n' "$modes" | flat)\`"
    # The block is kept first, so that no stop below loses it.
    if [ -s "$state/block.part" ]; then
        if [ -n "$kept" ]; then cp "$state/block.part" "$kept"; else keep_verdict "$state/block.part"; fi
    fi
    refusals > "$state/refused.part"
    if [ -s "$state/refused.part" ]; then
        cat "$state/refused.part" >> "$state/refused"
        bad=$(awk -F "$tab" '$2 == "stop" { out = out (out == "" ? "" : "; ") "refused " $3 " " $4 } END { print out }' "$state/refused.part")
        [ -z "$bad" ] || stop other "$bad"
        say "REFUSED: by a hook of this repository, $(lines "$state/refused.part")"
    fi
    [ "$(result .api_error_status)" != 429 ] || stop other "plan limit, $(result .result | flat)"
    case $(result .subtype) in *max_budget*) over_budget "and the $kind call $n ended on its limit of \$$(usd "$limit")" ;; esac
    outcome=lived
    if [ "$status" -ne 0 ] || [ "$(result .is_error)" = true ] || [ -z "$(result .type)" ] || [ ! -s "$state/block.part" ]; then
        outcome=dead
        say "DIED: $kind $session, exit $status, $(result .subtype) $(last_lines "$state/stream-$n-$kind.err")"
        return
    fi
    mv -f "$state/block.part" "$state/$kind-block"
}
# keep_verdict FILE: the block goes to the end of the report file, which a
# parent rules from and `run-dir.sh followups` reads. A verifier that wrote it
# there itself has done this already. Only what the file gained since the call
# began can say so: two rounds on one commit can have the same three lines.
same_lines() { for name in VERDICT HEAD FOLLOWUPS; do field "$name" "$1" | tr -d '*_`' | tr -s ' \t\n' ' '; echo; done; }
report_was() { # SIZE: the size, and what the first SIZE bytes are
    printf '%s %s\n' "$1" "$(head -c "$1" "$verify_report" 2> /dev/null | sha_of)"
}
keep_verdict() {
    if [ -s "$verify_report" ]; then
        old=$(one "$state/report-was") size=${old%% *}
        # A verifier can also write the whole file again.
        [ -n "$old" ] && [ "$(report_was "$size")" = "$old" ] || size=0
        tail -c "+$((size + 1))" "$verify_report" |
            awk -v re="$line_name" '$0 ~ re && /VERDICT/ { text = "" ; on = 1 } on { text = text $0 "\n" } END { printf "%s", text }' > "$state/last.part"
        [ "$(same_lines "$state/last.part")" != "$(same_lines "$1")" ] || return 0
        echo >> "$verify_report"
    fi
    cat "$1" >> "$verify_report"
}

# ask NAME FILE: one cold question. The answer is in `answer`, empty for none.
ask() {
    n=$(($(lines "$state/costs") + 1))
    kind=question session=ask-$1-$n limit=0.25 stream=$state/stream-$n-question.jsonl
    left=$(awk -v a="$issue_usd" -v b="$(spent)" 'BEGIN { printf "%.4f", a - b }')
    ! less "$left" 1 || over_budget
    printf '%s\t%s\t%s\t%s\t%s\t%s\n' "$kind" "$session" "$limit" "$stream" manual "$n" > "$state/open"
    what='claude, question'
    spawn "$scratch" "$2" "$stream.raw" "$state/stream-$n-question.err" \
        sh -c 'eval "$1"; shift; exec "$@"' claude "$as_child" \
        claude -p --model claude-sonnet-5-6 --safe-mode --tools '' --permission-mode manual --permission-prompts none \
        --strict-mcp-config --no-session-persistence --max-budget-usd 0.25 --output-format json
    reap
    jq -c 'if type == "array" then .[] else . end' "$stream.raw" > "$stream" 2> /dev/null
    settle
    answer=''
    [ "$status" -ne 0 ] || [ "$(result .is_error)" = true ] || answer=$(result .result | awk 'NF' | sed 's/^[[:space:]]*//; s/[[:space:]]*$//')
    say "ASKED: $1, \`$(printf '%s' "$answer" | tr '\n' ' ' | cut -c1-80)\`"
}

# --- shared acts ----------------------------------------------------------------------------------------------
# repair WHY: one of the eight.
repair() {
    [ "$(lines "$state/repairs")" -lt "$max_repairs" ] || stop limit "$who has had $max_repairs repairs, and the next one was for $1"
    printf '%s\n' "$1" >> "$state/repairs"
    say "REPAIR: $(lines "$state/repairs") of $max_repairs, $1"
}
# api PATH FILTER: three tries, because one failed call is the network.
api() {
    for try in 1 2 3; do
        [ "$try" = 1 ] || nap "$poll"
        answer=$(t timeout -k 10 120 gh api "repos/$repo/$1" --jq "$2" 2> "$state/gh.err") && return 0
    done
    stop other "GitHub did not answer for \`$1\`: $(last_lines "$state/gh.err")"
}
new_tree() { # KIND [HW_CARGO_SLOT=...]: a tree at `origin/main`, in `tree`
    name=iterate-$issue-$slice-$1 i=1
    tree=$trees/$name
    while [ -e "$tree" ] || t git -C "$root" worktree list --porcelain | grep -qxF "worktree $tree"; do
        i=$((i + 1)) tree=$trees/$name-$i
    done
    say "TREE: $tree"
    work tree "$root" env -u HW_CARGO_SLOT ${2:+"$2"} sh "$root/tools/repo/new-worktree.sh" --name "${tree##*/}" --detach origin/main
    [ "$status" -eq 0 ] || stop other "new-worktree.sh made no tree at $tree: $(last_lines "$err")"
}
local_settings() { # TREE: rules that no reviewer has seen
    [ ! -e "$1/.claude/settings.local.json" ] && [ ! -L "$1/.claude/settings.local.json" ] ||
        stop other "$1/.claude/settings.local.json is there, and it can widen what a process may do"
}
same_permissions() { # TREE
    local_settings "$1"
    base=$(t git -C "$1" merge-base origin/main HEAD 2> /dev/null) || stop other "$1 has no merge base with origin/main"
    was=$(t git -C "$1" show "$base:.claude/settings.json" 2> /dev/null | jq -S .permissions 2> /dev/null)
    now=$(jq -S .permissions "$1/.claude/settings.json" 2> /dev/null)
    [ "$was" = "$now" ] || stop other "the branch changes \`permissions\` in $1/.claude/settings.json, and a resumed builder would run by them"
}
conflict() { # SHA
    [ "$(one "$state/conflict")" != "$1" ] || stop other "GitHub reports a conflict on $1 again, and the gate did not move that head"
    put "$state/conflict" "$1"
    repair "a conflict with main on $1"
    goto gate
}
blocked() { # LINE FILE
    goto gate
    stage verified-blocked "verify=$2"
    write_report BLOCKED "$1"
    clean_slot
    cat "$state/report"
    exit 3
}
pass() { # SHA
    put "$state/head" "$1"
    goto pass "$1"
    [ "$issue" = none ] || { [ "$(checkpoint stage)" = verified-pass ] && cmp -s "$handover" "$state/seen"; } ||
        stage verified-pass "verify=$verify_report"
    [ "$issue" != none ] || t sh "$run_dir" followups "$dir" none "$verify_report" 2>&1
    # A slice that an older version of this script opened has no such file.
    [ ! -f "$state/applies" ] || t sh "$run_dir" applied "$dir" "$(one "$state/pr")" "$state/applies" 2>&1
    write_report PASS
    goto passed "$1"
    clean_slot
    cat "$state/report"
    exit 0
}

# --- the builder ----------------------------------------------------------------------------------------------------
builder_tree() { cut -f2 "$state/builder" 2> /dev/null; }
# step_fresh [FINDING]: the first builder, or one in place of a builder whose
# session or tree is gone.
step_fresh() {
    if [ -f "$state/builder-started" ] && [ -d "$(builder_tree)" ]; then
        goto resume "$scratch/dispatch-build.md"
        return
    fi
    tree=$(builder_tree)
    if [ -z "$tree" ] || [ ! -d "$tree" ]; then
        new_tree build
        printf '%s\t%s\n' - "$tree" > "$state/builder"
    fi
    rm -f "$state/builder-started"
    ! grep -q '^builder' "$state/costs" 2> /dev/null || repair 'a new builder in place of one that is gone'
    same_permissions "$tree"
    session=$(cat /proc/sys/kernel/random/uuid)
    printf '%s\t%s\n' "$session" "$tree" > "$state/builder"
    set -- "${1:-}" "branch=$branch" "waits-on=$(one "$state/waits-on")"
    if [ "$issue" != none ]; then
        case $(checkpoint stage) in adjudicated) set -- "$@" "note=$note" ;; *) set -- "$@" "handover=$handover" ;; esac
    fi
    [ ! -s "$state/attacks" ] || set -- "$@" "attacks=$(paste -sd';' "$state/attacks" | sed 's/;/; /g')"
    finding=$1
    shift
    said=$(t sh "$run_dir" dispatch "$dir" "$issue" build "$@" 2>&1) || stop other "run-dir.sh wrote no build dispatch: $said"
    file=${said##*DISPATCH: }
    # The two lines that `dispatch` has no field for.
    sed -n '/^fix-first:/p' "$dispatch" >> "$file" 2> /dev/null
    [ -z "$finding" ] || printf '%-14s%s\n' finding: "$finding" >> "$file"
    put "$state/message" "$file"
    call builder hw-build --session-id "$session" "$tree" "$state/message" "$call_usd"
    after_builder
}
# step_resume HOW FILE: the builder gets the path of FILE, or its text.
step_resume() {
    tree=$(builder_tree) session=$(cut -f1 "$state/builder" 2> /dev/null)
    if [ ! -f "$state/builder-started" ] || [ ! -d "$tree" ]; then
        goto fresh "$2"
        return
    fi
    same_permissions "$tree"
    repair "$1 $2"
    if [ "$1" = tell ]; then cp "$2" "$state/message"; else put "$state/message" "$2"; fi
    call builder hw-build --resume "$session" "$tree" "$state/message" "$call_usd"
    after_builder
}
after_builder() {
    readings
    if [ "$outcome" = dead ]; then
        # The end of the loop took this one with it, so it is no death.
        [ -n "${recovered:-}" ] || echo "$session" >> "$state/deaths"
        {
            printf 'Your last process ended before you returned your block. Your tree and your session have what it did. Go on from there, and return the block. This is what you were given:\n\n'
            cat "$state/prompt-$n"
        } > "$state/go-on-$n.md"
        goto resume "$state/go-on-$n.md"
        [ "$(lines "$state/deaths")" -lt 2 ] || stop other "the builder died twice in a row, session $session"
        return
    fi
    rm -f "$state/deaths"
    tree=$(builder_tree)
    if [ "$(t git -C "$tree" rev-list --count origin/main..HEAD 2> /dev/null || echo 0)" = 0 ]; then
        goto resume "$scratch/dispatch-build.md"
        stop other "the builder returned with no commit above origin/main: $(flat < "$state/builder-block")"
    fi
    if [ ! -s "$state/cases" ]; then goto gate; return; fi
    head=$(t git -C "$tree" rev-parse HEAD)
    if [ "$head" = "$(one "$state/cases")" ]; then
        printf 'The builder added no case for: %s\n' "$(field CASES "$state/verify-block" | flat)" > "$state/unheld"
        rm -f "$state/cases"
        pass "$head"
    fi
    goto cases
}

# --- the gate and the pull request ----------------------------------------------------------------------------------------
# read_gate FILE: line 1 and the exit of gate.sh must agree. `gated` is `pass` or
# `fail`, and `head` is the commit that the gate read, which can be one that the
# gate made.
read_gate() {
    first=$(sed -n 1p "$1" 2> /dev/null)
    head=$(sed -n '2s/^HEAD: //p' "$1" 2> /dev/null)
    case $status:$first in
        '0:GATE: pass') gated=pass ;;
        '1:GATE: fail at '*) gated=fail ;;
        *) stop other "gate.sh ended with $status and line 1 of ${1##*/} is \`$first\`: $(last_lines "$err")" ;;
    esac
    printf '%s\n' "$head" | grep -qE '^[0-9a-f]{40}$' || stop other "gate.sh named no head in ${1##*/}"
    say "GATE: $gated, $head"
}
step_gate() {
    tree=$(builder_tree)
    if [ -z "$tree" ] || [ ! -d "$tree" ]; then goto fresh; return; fi
    rm -f "$state/cases"
    work gate "$tree" sh "$root/tools/run/gate.sh" "$issue" "$scratch"
    read_gate "$scratch/gate-result.txt"
    if [ "$gated" = pass ]; then
        rm -f "$state/no-fetch"
        goto publish "$head"
    elif grep -q "^SAID: pre-pr${tab}PRE-PR: failed at fetch" "$scratch/gate-result.txt"; then
        [ ! -f "$state/no-fetch" ] || stop other 'the gate could not fetch origin, twice'
        put "$state/no-fetch" yes
        nap "$poll"
    else
        rm -f "$state/no-fetch"
        goto resume "$scratch/gate-result.txt"
    fi
}
push() { # TREE SHA
    # Nothing runs in the tree between the gate and this line.
    if [ "$(t git -C "$1" rev-parse HEAD)" != "$2" ]; then
        goto gate
        stop other "$1 is not at $2, which the gate passed, so nothing was pushed"
    fi
    work push "$1" timeout -k 10 300 git push -u origin "HEAD:refs/heads/$branch"
    [ "$status" -eq 0 ] || stop other "the push of $2 was refused: $(last_lines "$err")"
    put "$state/head" "$2"
}
find_pr() {
    api "pulls?state=open&base=main&head=${repo%%/*}:$branch&per_page=10" '.[] | "\(.number) \(.title)"'
    pr=$(printf '%s\n' "$answer" | sed -n '1s/ .*//p') old_title=$(printf '%s\n' "$answer" | sed -n '1s/^[0-9]* //p')
}
step_publish() { # SHA
    tree=$(builder_tree)
    # The body goes first, so that a refusal of it costs no run of CI.
    for part in note body; do
        work build-note "$tree" sh "$root/tools/run/build-note.sh" "$part" "$issue" "$scratch"
        case $status in
            0) ;;
            1)
                { echo "build-note.sh $part refused what you wrote in $scratch:"; cat "$err"; } > "$scratch/note-refused.txt"
                goto resume "$scratch/note-refused.txt"
                return ;;
            *) stop other "build-note.sh $part ended with $status: $(last_lines "$err")" ;;
        esac
    done
    push "$tree" "$1"
    title=$(cat "$scratch/pr-title.txt")
    find_pr
    if [ -z "$pr" ]; then
        work create "$tree" timeout -k 10 120 gh pr create --repo "$repo" --base main --head "$branch" --title "$title" --body-file "$scratch/pr-body.md"
        pr=$(sed -n 's|^https://.*/pull/\([0-9][0-9]*\)$|\1|p' "$out" | tail -n 1)
        [ -n "$pr" ] || find_pr
        [ -n "$pr" ] || stop other "there is no pull request after \`gh pr create\`, which ended with $status: $(last_lines "$err")"
    else
        work patch "$tree" timeout -k 10 120 sh "$root/tools/run/gh-issue.sh" patch-body "$pr" "$scratch/pr-body.md"
        [ "$status" -eq 0 ] || stop other "the body of #$pr was not written: $(last_lines "$err")"
        if [ "$old_title" != "$title" ]; then
            work patch "$tree" timeout -k 10 120 gh api -X PATCH "repos/$repo/pulls/$pr" -f "title=$title"
            [ "$status" -eq 0 ] || stop other "the title of #$pr was not written: $(last_lines "$err")"
        fi
    fi
    put "$state/pr" "$pr"
    say "PUBLISHED: #$pr at $1"
    [ -f "$state/asked" ] || ask_attacks
    goto ci "$1"
    stage built
}
# ask_attacks: the first question, once.
key_of() { tr 'A-Z' 'a-z' | sed 's/[^a-z0-9][^a-z0-9]*/-/g; s/^-//; s/-$//'; }
ask_attacks() {
    : > "$state/asked"
    key_of < "$state/attacks" > "$state/keys-chosen"
    # Two headings are no attack that a verifier can run.
    printf 'a-defect-below-the-bar\na-second-opinion-from-a-different-model\n' >> "$state/keys-chosen"
    sed -n 's/^## //p' "$root/.claude/skills/hw-verification-bar/SKILL.md" > "$state/headings"
    key_of < "$state/headings" | grep -vxF -f "$state/keys-chosen" > "$state/keys"
    {
        printf 'A verifier will attack a change with the attacks below. Read the note of the builder. Does the change need one more attack of the list of keys?\nAnswer with one word: NONE, or one key of the list as it is written. Write nothing else.\n\n# The attacks\n\n'
        cat "$state/attacks"
        printf '\n# The keys\n\n'
        cat "$state/keys"
        printf '\n# The note of the builder\n\n'
        cat "$scratch/build.md"
    } > "$state/ask-attacks.md"
    ask attacks "$state/ask-attacks.md"
    [ "$answer" != NONE ] || return 0
    if [ -n "$answer" ] && [ "$(printf '%s\n' "$answer" | wc -l)" -eq 1 ] && grep -qxF -e "$answer" "$state/keys"; then
        while IFS= read -r heading; do
            [ "$(printf '%s\n' "$heading" | key_of)" != "$answer" ] || printf '%s\n' "$heading" >> "$state/attacks"
        done < "$state/headings"
        return 0
    fi
    put "$state/asked" "ASKED: the question for one more attack got no answer that counts, \`$(printf '%s' "$answer" | tr '\n' ' ' | cut -c1-80)\`, so none was added"
}

# --- CI ----------------------------------------------------------------------------------------------------------------------
pr_head() { api "pulls/$(one "$state/pr")" .head.sha; head=$answer; }
# has_runs SHA: the `pull_request` runs that this branch starts are there.
has_runs() {
    api "actions/runs?head_sha=$1&event=pull_request&per_page=100" '.workflow_runs[].path'
    printf '%s\n' "$answer" | sed 's/@.*//' > "$state/pr-runs"
    missing=ci.yml
    grep -qxF .github/workflows/ci.yml "$state/pr-runs" || return 1
    missing=engine-windows.yml
    # A diff that cannot be read asks for the run.
    if t git -C "$root" -c core.quotePath=false diff --name-only "origin/main...$1" > "$state/changed" 2> /dev/null; then
        grep -qE "$windows_paths" "$state/changed" || return 0
    fi
    grep -qxF .github/workflows/engine-windows.yml "$state/pr-runs"
}
step_ci() { # SHA, or `-` for the head that the pull request has
    [ -s "$state/pr" ] || stop other 'there is no pull request to wait on'
    if [ "$1" = - ]; then pr_head; set -- "$head"; goto ci "$1"; fi
    put "$state/head" "$1"
    green_since=''
    while :; do
        work ci-wait "$root" sh "$root/tools/run/ci-wait.sh" "$(one "$state/pr")" "$1" "$scratch"
        first=$(sed -n 1p "$scratch/ci-result.md" 2> /dev/null)
        say "$first"
        case $status:$first in
            '0:CI: green')
                has_runs "$1" && break
                green_since=${green_since:-$(date +%s)}
                [ $(($(date +%s) - green_since)) -lt "$runs_limit" ] ||
                    stop other "CI is green on $1 and there is no pull_request run of $missing after $runs_limit s"
                nap "$poll" ;;
            '1:CI: red at '*) goto resume "$scratch/ci-result.md"; return ;;
            '3:CI: red-on-main '*) blocked "red-on-main: $(sed -n 's/^RED-ON-MAIN: //p' "$scratch/ci-result.md" | head -n 1)" "$scratch/ci-result.md" ;;
            '4:CI: conflict') conflict "$1"; return ;;
            *) stop other "ci-wait.sh ended with $status and \`$first\` $(last_lines "$err")" ;;
        esac
    done
    rm -f "$state/conflict"
    goto verify "$1"
}

# --- the verifier ---------------------------------------------------------------------------------------------------------------
if [ "$issue" = none ]; then verify_slot=verify-lessons; else verify_slot=verify-$issue; fi
verify_tree() {
    tree=$(one "$state/verify-tree")
    if [ -n "$tree" ] && [ -d "$tree" ]; then
        t timeout -k 10 120 git -C "$tree" fetch -q origin 2> "$state/git.err" || stop other "the tree of the verifier could not fetch: $(last_lines "$state/git.err")"
        if [ -z "$(t git -C "$tree" status --porcelain 2>&1)" ] && t git -C "$tree" switch -q --detach origin/main; then
            local_settings "$tree"
            return
        fi
        say "TREE: $tree is not clean and stays as it is"
    fi
    new_tree verify "HW_CARGO_SLOT=$verify_slot"
    put "$state/verify-tree" "$tree"
    local_settings "$tree"
}
step_verify() { # SHA
    work trim "$root" sh "$root/tools/hw-cargo" --trim
    work disk "$root" sh "$root/tools/run/disk-free.sh" --floor 40
    [ "$status" -eq 0 ] || stop other "disk: $(cat "$out" "$err" | flat)"
    verify_tree
    set -- "branch=$branch" "pr=$(one "$state/pr")" "head=$1" "note=$note" "build=$scratch/build.md"
    [ ! -s "$state/attacks" ] || set -- "$@" "attacks=$(paste -sd';' "$state/attacks" | sed 's/;/; /g')"
    said=$(t sh "$run_dir" dispatch "$dir" "$issue" verify "$@" 2>&1) || stop other "run-dir.sh wrote no verify dispatch: $said"
    put "$state/message" "${said##*DISPATCH: }"
    put "$state/report-was" "$(report_was "$(wc -c < "$verify_report" 2> /dev/null | tr -d ' ' | grep . || echo 0)")"
    call verify hw-verify --session-id "$(cat /proc/sys/kernel/random/uuid)" "$tree" "$state/message" "$verify_usd"
    after_verify
}
# first_line TEXT: the first line with text, with no bullet and no bold.
first_line() { printf '%s\n' "$1" | awk 'NF { print; exit }' | sed -E 's/^[ \t>]*([-*+] |[0-9]+[.)] )?[*_`]*//; s/[*_`]*$//' | cut -c1-300; }
after_verify() {
    read -r _ sha < "$state/next"
    readings
    verdict='' at=''
    if [ "$outcome" = lived ]; then
        verdict=$(first_line "$(field VERDICT "$state/verify-block")" | sed 's/[*_`]//g')
        at=$(field HEAD "$state/verify-block" | grep -oE '[0-9a-f]{7,40}' | head -n 1)
        case $verdict in *'|'*) verdict='' ;; esac
        verdict=${verdict%%[!A-Z]*}
        case $sha in "${at:-none}"*) ;; *) say "HEAD: the verifier read \`$at\` and not $sha"; verdict='' ;; esac
    fi
    case $verdict in
        PASS | FAIL | BLOCKED) ;;
        *)
            [ -n "${recovered:-}" ] || echo "$sha" >> "$state/verify-deaths"
            [ "$(count "$sha" "$state/verify-deaths")" -lt 2 ] || stop other "two verifiers returned no verdict on $sha, the last in session $session"
            return ;;
    esac
    rm -f "$state/verify-deaths"
    fired=$(first_line "$(field FIRED "$state/verify-block")")
    say "VERDICT: $verdict, $fired"
    case $verdict in
        PASS)
            printf 'PASS\t%s\t%s\n' "$session" "$sha" >> "$state/rounds"
            cases=$(field CASES "$state/verify-block")
            if [ -z "$cases" ] || printf '%s\n' "$cases" | head -n 1 | grep -qiE '^[*_`]*none[*_`]*([[:space:],;(]|[.:-]([^[:alnum:]]|$)|$)'; then
                pass "$sha"
            fi
            # A later verify hides this block from the reader of the follow-ups.
            t sh "$run_dir" followups "$dir" "$issue" "$verify_report" 2>&1
            put "$state/cases" "$sha"
            put "$state/cases.md" "CASES: $cases"
            goto tell "$state/cases.md" ;;
        FAIL)
            printf 'FAIL\t%s\t%s\n' "$session" "$fired" >> "$state/rounds"
            round=$(lines "$state/rounds")
            cp "$state/verify-block" "$scratch/finding-$slice-$round.md"
            echo "The finding of round $round, in $scratch/finding-$slice-$round.md" >> "$state/attacks"
            goto tell "$state/verify-block"
            stage verified-fail "verify=$verify_report"
            [ "$issue" != none ] || t sh "$run_dir" followups "$dir" none "$verify_report" 2>&1
            within_limit ;;
        BLOCKED)
            case $fired in
                'mergeable: false'*) conflict "$sha" ;;
                red-on-main:*) blocked "$fired" "$verify_report" ;;
                *) stop other "the verifier is blocked: ${fired:-it names no cause}" ;;
            esac ;;
    esac
}
# step_cases: what the builder pushed for a `CASES` line.
step_cases() {
    tree=$(builder_tree) verified=$(one "$state/cases")
    work gate "$tree" sh "$root/tools/run/gate.sh" "$issue" "$scratch" --cases
    read_gate "$scratch/gate-cases.txt"
    if [ "$gated" = fail ]; then goto resume "$scratch/gate-cases.txt"; return; fi
    push "$tree" "$head"
    for try in 1 2; do
        work cases-only "$root" sh "$root/tools/run/cases-only.sh" "$verified" "$head"
        [ "$status" = 2 ] || break
        nap "$poll"
    done
    say "$(sed -n 1p "$out")"
    rm -f "$state/cases"
    [ "$status" -ne 0 ] || pass "$head"
    goto gate
}
# step_finding FILE: a `verified-fail` that this loop did not see. The second
# question is asked only where all three signs of an answer are there.
step_finding() {
    if grep -q '^## Follow-up' "$scratch/build.md" 2> /dev/null && [ -s "$state/pr" ]; then
        pr_head
        api "commits/$head" .commit.committer.date
        if [ "$(date -d "$answer" +%s 2> /dev/null || echo 0)" -gt "$(stat -c %Y "$handover")" ]; then
            {
                printf 'A verifier found what is below, and a builder answered it. Does the answer cover every finding?\nAnswer with one word: VERIFY when it does, or BUILD when it does not. Write nothing else.\n\n# The finding\n\n'
                cat "$1"
                printf '\n# The answer of the builder\n\n'
                sed -n '/^## Follow-up/,$p' "$scratch/build.md"
            } > "$state/ask-finding.md"
            ask finding "$state/ask-finding.md"
            if [ "$answer" = VERIFY ]; then goto ci "$head"; return; fi
        fi
    fi
    goto resume "$1"
}

# --- the steps ---------------------------------------------------------------------------------------------------------------------
say "LOOP: $who, slice $slice, branch $branch, mode $mode, \$$(usd "$issue_usd")"
# A call that a killed loop left open. Its stream can hold all of its answer.
if [ -s "$state/open" ]; then
    IFS=$tab read -r kind session limit stream asked_mode n < "$state/open"
    say "RECOVERED: call $n, $kind $session"
    [ -f "$stream" ] || : > "$stream"
    settle
    status=0 recovered=yes
    if [ -n "$(init_modes "$stream")" ]; then
        case $kind in
            builder) after_builder ;;
            verify) after_verify ;;
        esac
    fi
    recovered=''
fi
while :; do
    read -r step arg < "$state/next"
    say "STEP: $step $arg"
    case $step in
        fresh) step_fresh "$arg" ;;
        resume | tell) step_resume "$step" "$arg" ;;
        gate) step_gate ;;
        publish) step_publish "$arg" ;;
        ci) step_ci "$arg" ;;
        verify) step_verify "$arg" ;;
        cases) step_cases ;;
        pass) pass "$arg" ;;
        finding) step_finding "$arg" ;;
        *) stop other "the state names a step that this script does not know, \`$step\`" ;;
    esac
done
