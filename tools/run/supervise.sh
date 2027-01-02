#!/bin/sh
# Restart the build-order parent every few merges, so its context stays small.
#
# A parent that runs a whole build order in one session pays for its own
# length on every call. Run `20260927-0443` (session `b5554ef1`, #1275) spent
# 245M context tokens over 1,368 parent calls, a mean of 179k per call: the
# first call was 52k, and the context grew about 1.2k per call between seven
# compactions made by hand. The bar #1275 sets is a mean under 120k per call,
# counted over every parent session of a run.
#
#     sh tools/run/supervise.sh <run-id> [N]
#
# This is the loop that holds a run to that bar. It runs one parent session at
# a time as `claude -p "/next-run --resume <run-id>"` with stream-json output,
# reads the context of each call from the stream at no cost to the parent, and
# creates `<run>/drain` when a call passes the threshold or the session has
# made K merges. `tools/run/run-dir.sh` prints `DRAIN` on the `claim`, `stage`
# and `next` calls the parent already makes, the parent starts no new stage,
# and it exits once nothing is in flight. This script then removes `drain` and
# starts the next session, which resumes from `handover/`. A subagent runs
# inside its parent's process and ends with it, so a drain to zero before the
# exit is the only way a restart loses nothing (the owner's ruling 1 on #1275).
#
# The stream carries the calls of every subagent too. `claude -p` writes each
# one with the `tool_use` id of its dispatch in `parent_tool_use_id`, and a
# call of the parent carries that key as null. The threshold reads the calls
# of the parent alone, and so does `run-census.sh --context`: a builder runs
# far past 130k. In run 20261028-2310 the reader took such calls for the
# parent's: no call of the parent passed 130k, 14 of its 20 sessions hold a
# subagent call past it (the largest 266,550), and the run made 20 sessions
# for 20 merges.
#
# The first session of a run stays interactive, because it puts the product
# owner's rulings to the owner. This script takes over from that run id.
#
# The defaults, and the measurement behind each (run 20260927-0443):
#
#     threshold 130000  HW_SUPERVISE_THRESHOLD, context of one call that starts
#                       the drain. A session starts near 60k and grows about
#                       1.2k per call; drained from 130k it peaks near 142k,
#                       with a mean near 100k, which is under the 120k bar.
#     K 4               HW_SUPERVISE_K, merges per session, a ceiling behind
#                       the threshold. About 30 parent calls per closed issue
#                       today; about 6 is right after #1274 and #1276.
#     five-hour 90      HW_SUPERVISE_FIVE_HOUR, the used percentage of the
#                       plan's 5-hour window in the last `usage.jsonl` sample
#                       at which no new session starts.
#     N                 the second argument, total merges for this loop; no
#                       cap when it is absent.
#
# The trade-off, measured: a drain to zero takes 25 min at the median and 35 at
# p75 (adjudicate 2.8/3.4 min, first build 27.8/37.9, rework build 15.6/24.1,
# verify 6.0/10.0, integrate 29.2/35.2, median/p75). A restart costs about 50k
# of one-hour cache write, paid back in about 20 calls at the smaller context.
# At 2.5 merges per hour and a restart every four merges, stop-and-drain loses
# an estimated 13-15% of throughput, which the owner accepted for the simpler
# design.
#
# It stops, and prints `STOPPED: <reason>`, on the first of these:
#
#     stale       the main checkout is still behind origin/main after the
#                 fast-forward, because it is dirty, not on main or diverged:
#                 the harness reads the agent definitions from its working
#                 tree, so a session would dispatch old ones (#1811). The
#                 line is `tools/run/stale-main.sh`'s, after `STALE: `.
#     empty       `run-dir.sh next` prints EMPTY, `resume` prints no handover
#                 and `integrations` lists no pull request
#     merges      N merges are reached
#     session     a session exited without a drain: it stopped on the stop
#                 condition of `.claude/commands/next-run.md`, or a human did
#     idle        two sessions in a row merged nothing
#     five-hour   the last usage sample is at or past HW_SUPERVISE_FIVE_HOUR
#     claude      the session exited with a status other than 0
#
# A merge is a line of `log.jsonl` whose `merge` is a commit sha, since the
# `verdict` field has held thirty spellings over the runs so far.
#
# Each session's stream is kept at `<run>/supervise/session-<n>.jsonl`, in the
# transcript's shape, so `sh tools/run/run-census.sh --context` reads the bar
# over all of them; the loop prints that line when it stops. The stream keeps
# the subagent calls, and that line counts the calls of the parent alone.
#
# Every session of one loop gets one scratch root in HEADWATER_SCRATCH: the
# value the caller set, else `$CLAUDE_JOB_DIR/tmp`, else
# `~/.cache/headwater/scratch/<run-id>` (or under XDG_CACHE_HOME). With none,
# `run-dir.sh dispatch` refuses, and each resumed parent of run 20261223-0201
# had to find the root from a handover.
#
# How the first session starts it (#2722):
#
#     HW_SUPERVISE_TREE=<tree> sh tools/run/supervise.sh --service <run-id> [N]
#
# `--service` runs the loop as a systemd user service of its own, named
# `hw-supervise-<run-id>`, with `OOMPolicy=continue`. Started as a plain child
# of a session, the loop lives in the unit of that session's terminal, and
# the default policy of the user manager is `stop`: one process of a unit that
# the kernel kills for memory ends every process of the unit. On 2026-12-24
# one test binary did that three times, at 23 to 25 GB, and each kill took the
# parent, every subagent and the loop with it. With `continue`, the kill takes
# the one process, and its caller reads the failure.
#
#   - The call waits for the unit and then prints the loop's lines from
#     `STOPPED:` on, so a session that runs it in the background wakes once. A
#     caller that dies does not end the loop. The loop writes to
#     `<run>/supervise/service.log` and not to its caller, whose pipe can close.
#   - A service starts with none of the caller's environment. It is handed
#     PATH, XDG_CACHE_HOME, CLAUDE_CONFIG_DIR, CLAUDE_JOB_DIR and every HW_*
#     and HEADWATER_* variable. A credential that a session takes from the
#     environment is not handed over, because the unit's properties show it.
#   - `systemctl --user stop hw-supervise-<run-id>` ends the loop and its
#     session. A test binary runs in a scope of its own, so it runs on.
#   - It survives the kill of a child of a session. When the kernel kills
#     `claude` itself, the loop stops on `claude, session <n> exited`.
#   - A second `--service` start on a run whose unit is running is refused and
#     exits 2, because two loops on one run would each start a parent. A loop
#     started without `--service`, or in a unit of another name, is not seen.
#   - On a host with no systemd user session it says so and exits 1. Run the
#     same command without `--service` there, and the loop has no protection.
#
# Run it from its own worktree (`sh tools/repo/new-worktree.sh`), never the
# main checkout; HW_SUPERVISE_TREE names another directory for the sessions
# to run in, and a main checkout is refused. HW_SUPERVISE_CLAUDE names the
# binary (default `claude`), and HW_SUPERVISE_ARGS adds arguments after the
# fixed ones, such as a permission mode. `sh tools/run/supervise-fixtures.sh`
# holds every stop with a stub `claude`, so no fixture calls a model. The
# loop leaves no process behind: a signal to it ends the session it started.
#
# Before each session it runs `tools/run/fast-forward-main.sh` on the tree,
# which fast-forwards the main checkout, the one the worktree's git dir is
# nested under, to `origin/main`, and prints `FAST-FORWARD: main at <sha>` or
# `FAST-FORWARD: skipped, <reason>`. It also rebuilds the engine there when that
# is older than the sources. `run-dir.sh start` runs the same script
# for the first session, so the move has one copy (#1997). The move was the
# integrator's, after each merge, in a serial slot that cost every run one
# stage's wait per pull request; here it costs nothing. The parent
# runs the same script after a merge inside a session, unless a pending commit
# touches `.claude/`, `.githooks/` or `tools/run/`: that move waits for this
# one (owner, 2026-12-25). The move matters because
# `core.hooksPath` is absolute to that checkout: a stale one runs stale hooks
# under every worktree. It is skipped, and said, when the checkout is not on
# `main`, is not clean, or cannot fetch; it never rebases, resets or stashes.
# HW_SUPERVISE_FF=0 turns it off here, and the stale check still runs.

set -u

root=$(cd "$(dirname "$0")/../.." && pwd)
rundir_tool="$root/tools/run/run-dir.sh"

service=
[ "${1:-}" != --service ] || { service=1; shift; }
id=${1:-}
cap=${2:-}
[ -n "$id" ] || { echo "usage: sh tools/run/supervise.sh [--service] <run-id> [N]" >&2; exit 2; }
case $cap in ''|*[!0-9]*) [ -z "$cap" ] || { echo "supervise: N is a number of merges, got \`$cap\`." >&2; exit 2; } ;; esac
command -v jq >/dev/null 2>&1 || { echo "supervise: \`jq\` is not on the path." >&2; exit 3; }

threshold=${HW_SUPERVISE_THRESHOLD:-130000}
k=${HW_SUPERVISE_K:-4}
five_hour=${HW_SUPERVISE_FIVE_HOUR:-90}
claude=${HW_SUPERVISE_CLAUDE:-claude}
tree=${HW_SUPERVISE_TREE:-$root}
# `claude -p` stops background work ten minutes after the session's last turn
# unless this is 0, and a parent ends its turn while `iterate.sh wait` runs in
# the background: session 1 of run 20261028-2310 lost "Build #1869" that way,
# when the loop was an agent, and stopped `session` at 0 merges.
export CLAUDE_CODE_PRINT_BG_WAIT_CEILING_MS=0

if [ -n "${HEADWATER_RUN_ROOT:-}" ]; then
    runs=$HEADWATER_RUN_ROOT
else
    common=$(git -C "$root" rev-parse --git-common-dir) || exit 2
    case $common in /*) ;; *) common="$root/$common" ;; esac
    runs="$common/headwater-run"
fi
run="$runs/$id"
[ -d "$run" ] || { echo "supervise: $run is not a run directory. The first session makes it with \`run-dir.sh start\`." >&2; exit 2; }

gitdir=$(git -C "$tree" rev-parse --absolute-git-dir 2>/dev/null)
gitcommon=$(cd "$tree" 2>/dev/null && cd "$(git rev-parse --git-common-dir 2>/dev/null)" 2>/dev/null && pwd)
if [ -n "$gitdir" ] && [ "$gitdir" = "$gitcommon" ]; then
    echo "supervise: $tree is a main checkout, which the integrator owns. Run from a worktree made by tools/repo/new-worktree.sh." >&2
    exit 2
fi

mkdir -p "$run/supervise"

# The form the header states: this same script, with no --service, as a unit.
if [ -n "$service" ]; then
    unit="hw-supervise-$id"
    if systemctl --user --quiet is-active "$unit.service" 2>/dev/null; then
        echo "supervise: $unit is already running the loop of this run, and a run has one loop. \`systemctl --user status $unit\` shows it." >&2
        exit 2
    fi
    # The service manager takes an absolute path alone, and the root of the
    # runs can be a relative one.
    out="$(cd "$run" && pwd)/supervise/service.log"
    : >> "$out"
    from=$(($(wc -l < "$out") + 1))
    set --
    for name in $(awk 'BEGIN { for (n in ENVIRON) print n }'); do
        case $name in
            PATH | XDG_CACHE_HOME | CLAUDE_CONFIG_DIR | CLAUDE_JOB_DIR | HW_* | HEADWATER_*) set -- "$@" "--setenv=$name" ;;
        esac
    done
    echo "SERVICE: $unit, output in $out"
    systemd-run --user --wait --collect --quiet --unit="$unit" --same-dir -p OOMPolicy=continue \
        -p "StandardOutput=append:$out" -p "StandardError=append:$out" "$@" \
        -- sh "$root/tools/run/supervise.sh" "$id" ${cap:+"$cap"}
    status=$?
    # The lines this unit wrote alone, because a restarted loop appends.
    if tail -n "+$from" "$out" | grep -q '^STOPPED: '; then
        tail -n "+$from" "$out" | sed -n '/^STOPPED: /,$p'
        exit "$status"
    fi
    echo "supervise: $unit ended with status $status and no STOPPED line. Read $out." >&2
    # The advice is for a host that cannot start any unit. Where one can start,
    # the loop of this run may be alive, and the plain form would be a second.
    systemctl --user show -p Version >/dev/null 2>&1 \
        || echo "supervise: this host has no systemd user session, so run this command without --service." >&2
    [ "$status" -ne 0 ] || status=1
    exit "$status"
fi
# `run-dir.sh dispatch` and `pre-pr.sh` write under a scratch root, and a
# session started here has no CLAUDE_JOB_DIR of its own. The root is not in
# the run directory, because an isolated shell refuses a path under `.git`.
if [ -z "${HEADWATER_SCRATCH:-}" ]; then
    if [ -n "${CLAUDE_JOB_DIR:-}" ]; then
        HEADWATER_SCRATCH="$CLAUDE_JOB_DIR/tmp"
    else
        HEADWATER_SCRATCH="${XDG_CACHE_HOME:-$HOME/.cache}/headwater/scratch/$id"
    fi
    export HEADWATER_SCRATCH
fi
fifo="$run/supervise/.stream.$$"
cpid=''

cleanup() {
    [ -n "$cpid" ] && kill "$cpid" 2>/dev/null
    rm -f "$fifo"
}
trap 'cleanup; exit 130' INT TERM HUP
trap cleanup EXIT

merges() {
    [ -s "$run/log.jsonl" ] || { echo 0; return; }
    jq -s '[.[] | select((.merge // "") | type == "string" and test("^[0-9a-f]{7,40}$"))] | length' "$run/log.jsonl" 2>/dev/null || echo 0
}

stop() {
    echo "STOPPED: $1"
    set -- "$run"/supervise/session-*.jsonl
    [ -f "$1" ] && sh "$root/tools/run/run-census.sh" --context "$@"
    exit 0
}

# Some handover is one `resume` still prints, or some ruled pull request is
# one `integrations` still lists, so something is in flight. `resume` owns
# which handovers count: a `Refs` slice keeps its issue open. `resume` drops
# an issue ruled gated even while its slice waits in the integrator queue,
# and in run 20261028-2310 the loop stopped `empty` with PR #1896 queued.
handovers_open() {
    [ -n "$(sh "$rundir_tool" resume "$run" 2>/dev/null | grep -v '^DRAIN$')" ] \
        || [ -n "$(sh "$rundir_tool" integrations "$run" 2>/dev/null)" ]
}

# The move itself is tools/run/fast-forward-main.sh, which run-dir.sh start
# calls too, so there is one copy of it. Its line is printed whatever its
# exit status: a skip here is said, and the stale check below decides.
fast_forward() {
    [ "${HW_SUPERVISE_FF:-1}" != 0 ] || { echo "FAST-FORWARD: skipped, HW_SUPERVISE_FF=0"; return 0; }
    sh "$root/tools/run/fast-forward-main.sh" "$tree"
    return 0
}

start_merges=$(merges)
idle=0
n=0
while :; do
    fast_forward
    # The same check `run-dir.sh start` makes, on the main checkout of the
    # tree, whether or not the fast-forward ran. A tree that is no worktree of
    # a main checkout has nothing to judge.
    main=${gitcommon%/.git}
    if [ -n "$gitcommon" ] && [ "$main" != "$gitcommon" ] && [ -d "$main" ]; then
        stale=$(sh "$root/tools/run/stale-main.sh" "$tree") || stop "stale, ${stale#STALE: }"
    fi
    total=$(( $(merges) - start_merges ))
    [ -n "$cap" ] && [ "$total" -ge "$cap" ] && stop "merges, $total of $cap reached"
    if [ -s "$run/usage.jsonl" ]; then
        used=$(tail -n 1 "$run/usage.jsonl" | jq -r '.five_hour.used_percentage // 0 | floor' 2>/dev/null)
        [ "${used:-0}" -ge "$five_hour" ] && stop "five-hour, the window is at ${used}% and the limit is ${five_hour}%"
    fi
    rm -f "$run/drain"
    # The last line, because `next` prints a STALE line before its own.
    if [ "$(sh "$rundir_tool" next "$run" 2>/dev/null | tail -n 1)" = EMPTY ] && ! handovers_open; then
        stop "empty, the queue and handover/ hold nothing to dispatch"
    fi

    n=$((n + 1))
    log="$run/supervise/session-$n.jsonl"
    before=$(merges)
    echo "SESSION: $n"
    rm -f "$fifo"
    mkfifo "$fifo" || exit 1
    # shellcheck disable=SC2086
    (cd "$tree" && exec "$claude" -p "/next-run --resume $id" --output-format stream-json --verbose ${HW_SUPERVISE_ARGS:-}) > "$fifo" &
    cpid=$!
    # One reader for the whole stream: keep it, and turn each call of the
    # parent into its context. A line whose `parent_tool_use_id` is not null is
    # a call of a subagent, and it is kept and not read: see the header. The
    # loop sees the merge count after each call of the parent too. The reader
    # runs in the background and the loop blocks in `wait`, because a shell
    # runs a trap only once its foreground command returns, and a foreground
    # pipeline would hold a signal until the session ended by itself.
    tee -a "$log" < "$fifo" \
        | jq --unbuffered -R -r 'try fromjson catch empty | select(type == "object" and .type == "assistant")
            | select(.parent_tool_use_id == null and .isSidechain != true and .message.model != "<synthetic>")
            | (.message.usage // {}) | (.input_tokens // 0) + (.cache_read_input_tokens // 0) + (.cache_creation_input_tokens // 0)' \
        | while read -r ctx; do
            [ -e "$run/drain" ] && continue
            if [ "$ctx" -gt "$threshold" ]; then
                printf 'context %s past %s\n' "$ctx" "$threshold" > "$run/drain"
                echo "DRAIN: session $n, a call at context $ctx"
            elif [ $(( $(merges) - before )) -ge "$k" ]; then
                printf 'merges %s\n' "$k" > "$run/drain"
                echo "DRAIN: session $n, $k merges"
            fi
        done &
    rpid=$!
    wait "$cpid"
    status=$?
    cpid=''
    wait "$rpid"
    rm -f "$fifo"
    made=$(( $(merges) - before ))
    echo "SESSION-END: $n, $made merges, exit $status"
    [ "$status" -eq 0 ] || stop "claude, session $n exited $status"
    if [ ! -e "$run/drain" ] && [ "$made" -ge "$k" ]; then
        printf 'merges %s\n' "$made" > "$run/drain"
    fi
    [ -e "$run/drain" ] || stop "session, session $n exited without a drain"
    if [ "$made" -eq 0 ]; then
        idle=$((idle + 1))
        [ "$idle" -ge 2 ] && stop "idle, two sessions in a row merged nothing"
    else
        idle=0
    fi
done
