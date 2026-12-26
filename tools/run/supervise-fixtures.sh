#!/bin/sh
# What holds `tools/run/supervise.sh`, the loop that restarts a build-order
# parent every few merges (#1275).
#
# A stub `claude` stands in for the model. Each session it runs the script
# `<stub>/<n>.sh` if there is one, which prints canned stream-json calls and
# appends merges to the run's log, and it records its arguments, its pid and
# whether `drain` existed when it started. Every stop condition is provoked
# once, the drain is provoked on each of its two triggers, and a signal to the
# loop is held to leave no session behind. The last cases hold `--service`
# (#2722): its unit with a stub `systemd-run`, and the kill of a child inside a
# real unit where the host has a systemd user session.
#
# Run it from anywhere:
#     sh tools/run/supervise-fixtures.sh
#
# It needs `jq` and `mkfifo`, and it writes only under a temporary directory.

set -u

root=$(cd "$(dirname "$0")/../.." && pwd)
tool="$root/tools/run/supervise.sh"

if ! command -v jq >/dev/null 2>&1; then
    echo "no \`jq\` on the path, and the tool under test reads JSON with it." >&2
    exit 3
fi

scratch=$(mktemp -d) || exit 1
trap 'rm -rf "$scratch"' EXIT HUP INT TERM
export HEADWATER_RUN_ROOT="$scratch/runs"
export HW_SUPERVISE_TREE="$scratch/tree"
export HW_SUPERVISE_CLAUDE="$scratch/bin/claude"
mkdir -p "$HEADWATER_RUN_ROOT" "$HW_SUPERVISE_TREE" "$scratch/bin"
# The loop calls `run-dir.sh next`, which judges the main checkout of its own
# repository by default, and the host's can be any number of commits behind
# (#1811). A scratch repository with no origin/main gives it nothing to judge.
git init -q "$scratch/checkout"
export HW_RUN_CHECKOUT="$scratch/checkout"
unset HW_RUN_ALLOW_STALE
# The loop must set this itself, so the host's value cannot pass the case.
unset CLAUDE_CODE_PRINT_BG_WAIT_CEILING_MS
# A session the run loop started exports its own thresholds (THRESHOLD=300000,
# K=12), and with them 12 of 51 cases failed inside such a session (#1997).
# Each case sets the value it tests, so the host's value is cleared first.
unset HW_SUPERVISE_THRESHOLD HW_SUPERVISE_K HW_SUPERVISE_FIVE_HOUR HW_SUPERVISE_ARGS HW_SUPERVISE_FF
# The loop makes its own scratch root, under a cache that is not the host's.
unset HEADWATER_SCRATCH CLAUDE_JOB_DIR
export XDG_CACHE_HOME="$scratch/cache"

passed=0
failed=0
pass() { printf 'ok   %s\n' "$1"; passed=$((passed + 1)); }
fail() { printf 'FAIL %s\n  %s\n' "$1" "$2"; failed=$((failed + 1)); }
same() {
    if [ "$2" = "$3" ]; then pass "$1"; else fail "$1" "expected \`$2\`, got \`$3\`"; fi
}

# The unset above holds only while it names every variable the loop exports.
# Run inside a loop session, a name it drops is still set here (#1997).
same 'none of the loop thresholds reaches the cases' '' \
    "$(env | grep -E '^HW_SUPERVISE_(THRESHOLD|K|FIVE_HOUR|ARGS|FF)=' | cut -d= -f1 | tr '\n' ' ')"

cat > "$HW_SUPERVISE_CLAUDE" <<'EOF'
#!/bin/sh
n=$(( $(cat "$STUB/count" 2>/dev/null || echo 0) + 1 ))
echo "$n" > "$STUB/count"
printf '%s\n' "$*" > "$STUB/args-$n"
if [ -e "$RUN/drain" ]; then echo yes; else echo no; fi > "$STUB/drain-at-start-$n"
echo "$$" > "$STUB/pid-$n"
printf '%s\n' "${CLAUDE_CODE_PRINT_BG_WAIT_CEILING_MS-unset}" > "$STUB/bg-ceiling-$n"
printf '%s\n' "${HEADWATER_SCRATCH-unset}" > "$STUB/scratch-$n"
call() { printf '{"type":"assistant","message":{"id":"m%s","usage":{"input_tokens":0,"cache_read_input_tokens":%s}}}\n' "$1" "$2"; }
# The stream's own shape: every line carries `parent_tool_use_id`, null on a
# call of the parent and the id of the dispatch on a call of a subagent.
pcall() { printf '{"type":"assistant","parent_tool_use_id":null,"message":{"id":"m%s","usage":{"input_tokens":0,"cache_read_input_tokens":%s}}}\n' "$1" "$2"; }
subcall() { printf '{"type":"assistant","parent_tool_use_id":"toolu_x","message":{"id":"m%s","usage":{"input_tokens":0,"cache_read_input_tokens":%s}}}\n' "$1" "$2"; }
# The two other lines `run-census.sh --context` does not count: a line an
# older transcript marks as a subagent's, and a line no model was called for.
sidecall() { printf '{"type":"assistant","parent_tool_use_id":null,"isSidechain":true,"message":{"id":"m%s","usage":{"input_tokens":0,"cache_read_input_tokens":%s}}}\n' "$1" "$2"; }
syncall() { printf '{"type":"assistant","parent_tool_use_id":null,"message":{"id":"m%s","model":"<synthetic>","usage":{"input_tokens":0,"cache_read_input_tokens":%s}}}\n' "$1" "$2"; }
# A call of the parent in a transcript that writes the sidechain key on every line.
fcall() { printf '{"type":"assistant","parent_tool_use_id":null,"isSidechain":false,"message":{"id":"m%s","usage":{"input_tokens":0,"cache_read_input_tokens":%s}}}\n' "$1" "$2"; }
# A call of the parent whose context is split over the three usage fields:
# input, cache-read and cache-write, in that order.
wcall() { printf '{"type":"assistant","parent_tool_use_id":null,"message":{"id":"m%s","usage":{"input_tokens":%s,"cache_read_input_tokens":%s,"cache_creation_input_tokens":%s}}}\n' "$1" "$2" "$3" "$4"; }
merge() { printf '{"iter":1,"issue":%s,"pr":1,"merge":"abc1234","verdict":"MERGE","proved":"p","opened":[],"closed":[]}\n' "$1" >> "$RUN/log.jsonl"; }
[ -f "$STUB/$n.sh" ] && . "$STUB/$n.sh"
printf '{"type":"result","subtype":"success"}\n'
exit 0
EOF
chmod u+x "$HW_SUPERVISE_CLAUDE"

# fresh <run-id> ['']: a run directory and a stub directory for it, with a
# queue of #10, #11 and #12, or an empty queue when a second argument is given.
fresh() {
    RUN="$HEADWATER_RUN_ROOT/$1" STUB="$scratch/stub-$1"
    mkdir -p "$RUN" "$STUB"
    : > "$RUN/log.jsonl"
    # The queue is written through run-dir.sh, as hw-queue writes it, because
    # `next` reads queue.jsonl and refuses a run that holds only a typed queue.md.
    : > "$RUN/queue.jsonl"
    if [ $# -le 1 ]; then
        for n in 10 11 12; do
            sh "$root/tools/run/run-dir.sh" queue "$RUN" "$n" "title=Issue $n" milestone=none reader=x artifacts=x scope=narrow >/dev/null
        done
    fi
    export RUN STUB
}

printf '# a call past the threshold starts the drain, and the next session starts clean\n'
fresh ctx
printf 'call 1 60000\ncall 2 140000\nmerge 10\n' > "$STUB/1.sh"
printf 'call 3 50000\n' > "$STUB/2.sh"
out=$(sh "$tool" ctx 2>&1); status=$?
same 'the loop exits 0 when it stops' 0 "$status"
same '  and the call past 130000 drains session 1' 1 "$(printf '%s\n' "$out" | grep -c '^DRAIN: session 1, a call at context 140000$')"
same '  and a second session starts once the first exits' 2 "$(cat "$STUB/count")"
same '  and drain is removed before it starts' no "$(cat "$STUB/drain-at-start-2")"
same '  and each session is the resume form of next-run' '-p /next-run --resume ctx --output-format stream-json --verbose' "$(cat "$STUB/args-2")"
same '  and each session runs with no ceiling on its background waits, so claude -p does not stop its subagents' \
    '0|0' "$(cat "$STUB/bg-ceiling-1")|$(cat "$STUB/bg-ceiling-2")"
same '  and each session has one scratch root outside the git directory, so that run-dir.sh dispatch is not refused' \
    "$scratch/cache/headwater/scratch/ctx|$scratch/cache/headwater/scratch/ctx" "$(cat "$STUB/scratch-1")|$(cat "$STUB/scratch-2")"
same '  and a session that exits without a drain stops the loop, and says why' \
    'STOPPED: session, session 2 exited without a drain' "$(printf '%s\n' "$out" | grep '^STOPPED')"
same '  and the context line is read over both sessions' \
    'context  transcripts 2  calls 3  mean 83333  max 140000' "$(printf '%s\n' "$out" | grep '^context')"
same '  and no stream pipe is left in the run' 0 "$(ls -A "$RUN/supervise" | grep -c '^\.stream')"

fresh scratch-job
CLAUDE_JOB_DIR="$scratch/job" sh "$tool" scratch-job >/dev/null 2>&1
same 'the job directory of the loop is the scratch root where there is one' "$scratch/job/tmp" "$(cat "$STUB/scratch-1")"
fresh scratch-set
HEADWATER_SCRATCH="$scratch/named" CLAUDE_JOB_DIR="$scratch/job" sh "$tool" scratch-set >/dev/null 2>&1
same '  and a root the caller names is kept' "$scratch/named" "$(cat "$STUB/scratch-1")"

printf '\n# a subagent call past the threshold starts no drain, and a parent call past it still does (#1275)\n'
# `claude -p` writes the calls of every subagent into the parent's stream, and
# a builder runs far past 130000. In run 20261028-2310 the reader took those
# for the parent's and restarted it about every merge. Session 1 holds a
# subagent call at 200000, records whether `drain` exists once the reader has
# had time to act on it, and ends with no drain. Session 2 holds a parent call
# at 140000 in the stream's own shape, which drains it.
fresh sub
printf 'subcall 1 200000\npcall 2 60000\nsleep 1\nif [ -e "$RUN/drain" ]; then echo yes; else echo no; fi > "$STUB/drain-after-subcall"\n' > "$STUB/1.sh"
out=$(sh "$tool" sub 2>&1); status=$?
same 'the loop exits 0 when it stops' 0 "$status"
same '  and a subagent call at 200000 prints no DRAIN line' 0 "$(printf '%s\n' "$out" | grep -c '^DRAIN')"
same '  and it creates no drain file while the session runs' no "$(cat "$STUB/drain-after-subcall")"
same '  and the session ends without a drain' \
    'STOPPED: session, session 1 exited without a drain' "$(printf '%s\n' "$out" | grep '^STOPPED')"
same '  and the context line at STOPPED counts the call of the parent alone' \
    'context  transcripts 1  calls 1  mean 60000  max 60000' "$(printf '%s\n' "$out" | grep '^context')"
# The loop and the counter read one population, so a sidechain line and a
# synthetic line start no drain either, each in a session of its own.
for kind in sidecall syncall; do
    fresh "pop-$kind"
    printf '%s 1 200000\npcall 2 60000\n' "$kind" > "$STUB/1.sh"
    out=$(sh "$tool" "pop-$kind" 2>&1)
    same "a $kind line at 200000 starts no drain, and the context line does not count it" \
        'STOPPED: session, session 1 exited without a drain|context  transcripts 1  calls 1  mean 60000  max 60000' \
        "$(printf '%s\n' "$out" | grep '^STOPPED')|$(printf '%s\n' "$out" | grep '^context')"
done
# A skipped line is not a call at context 0: the loop does nothing on it, and
# it counts the merges on the next call of the parent. Four merges are made
# before a subagent line, and the drain starts on the parent line behind it.
fresh skip
printf 'merge 10\nmerge 11\nmerge 12\nmerge 10\nsubcall 1 1000\nsleep 1\nif [ -e "$RUN/drain" ]; then echo yes; else echo no; fi > "$STUB/drain-after-sub"\npcall 2 5000\nsleep 1\nif [ -e "$RUN/drain" ]; then echo yes; else echo no; fi > "$STUB/drain-after-parent"\n' > "$STUB/1.sh"
out=$(sh "$tool" skip 4 2>&1)
same 'four merges and then a subagent line start no drain, and the parent line behind it does' \
    'no|yes' "$(cat "$STUB/drain-after-sub")|$(cat "$STUB/drain-after-parent")"
# The threshold is passed, not reached: a call of the parent at 130000 exactly
# starts no drain.
fresh edge
printf 'pcall 1 130000\n' > "$STUB/1.sh"
out=$(sh "$tool" edge 2>&1)
same 'a call of the parent at 130000 exactly starts no drain' \
    '0|STOPPED: session, session 1 exited without a drain' \
    "$(printf '%s\n' "$out" | grep -c '^DRAIN')|$(printf '%s\n' "$out" | grep '^STOPPED')"
# A line marked `isSidechain: false` is a call of the parent, and it drains.
fresh side-false
printf 'fcall 1 140000\n' > "$STUB/1.sh"
out=$(sh "$tool" side-false 2>&1)
same 'a parent line with isSidechain false at 140000 drains' \
    'DRAIN: session 1, a call at context 140000' "$(printf '%s\n' "$out" | grep '^DRAIN' | head -n 1)"
# The context of a call is its input, cache-read and cache-write tokens
# together: 10000 of input, 90000 read and 40000 written is a call at 140000,
# and it drains. Without any one of the three it is at 130000 or under, and
# 130000 starts no drain.
fresh cache-write
printf 'wcall 1 10000 90000 40000\n' > "$STUB/1.sh"
out=$(sh "$tool" cache-write 2>&1)
same 'a parent call of 10000 input, 90000 cache-read and 40000 cache-write tokens drains at 140000' \
    'DRAIN: session 1, a call at context 140000' "$(printf '%s\n' "$out" | grep '^DRAIN' | head -n 1)"
fresh subp
printf 'subcall 1 200000\npcall 2 140000\nmerge 10\n' > "$STUB/1.sh"
printf 'pcall 3 50000\n' > "$STUB/2.sh"
out=$(sh "$tool" subp 2>&1)
same 'a parent call at 140000 behind a subagent call at 200000 drains on the parent call' \
    'DRAIN: session 1, a call at context 140000' "$(printf '%s\n' "$out" | grep '^DRAIN')"

printf '\n# K merges start the drain, and N merges stop the loop\n'
fresh kay
printf 'merge 10\nmerge 11\ncall 1 1000\n' > "$STUB/1.sh"
out=$(HW_SUPERVISE_K=2 sh "$tool" kay 2 2>&1)
same 'K merges drain the session' 1 "$(printf '%s\n' "$out" | grep -c '^DRAIN: session 1, 2 merges$')"
same '  and N merges stop the loop before another session' 'STOPPED: merges, 2 of 2 reached' "$(printf '%s\n' "$out" | grep '^STOPPED')"
same '  and one session ran' 1 "$(cat "$STUB/count")"

fresh late
printf 'call 1 1000\nmerge 10\nmerge 11\n' > "$STUB/1.sh"
printf 'call 2 1000\n' > "$STUB/2.sh"
out=$(HW_SUPERVISE_K=2 sh "$tool" late 2>&1)
same 'merges made after the last call still count as a drain at the end of the session' 2 "$(cat "$STUB/count")"

printf '\n# two sessions in a row that merge nothing\n'
fresh idle
printf 'call 1 140000\n' > "$STUB/1.sh"
printf 'call 2 140000\n' > "$STUB/2.sh"
printf 'call 3 140000\n' > "$STUB/3.sh"
out=$(sh "$tool" idle 2>&1)
same 'stop the loop' 'STOPPED: idle, two sessions in a row merged nothing' "$(printf '%s\n' "$out" | grep '^STOPPED')"
same '  after the second' 2 "$(cat "$STUB/count")"

printf '\n# the queue and handover/ hold nothing\n'
fresh empty ''
out=$(sh "$tool" empty 2>&1)
same 'the loop stops before any session' 'STOPPED: empty, the queue and handover/ hold nothing to dispatch' "$(printf '%s\n' "$out" | grep '^STOPPED')"
same '  and never calls claude' 0 "$(cat "$STUB/count" 2>/dev/null || echo 0)"
fresh inflight ''
mkdir -p "$RUN/handover"
printf 'stage built\n' > "$RUN/handover/10"
printf 'merge 10\n' > "$STUB/1.sh"
out=$(sh "$tool" inflight 2>&1)
same 'an unlogged handover is in flight, so a session runs' 1 "$(cat "$STUB/count" 2>/dev/null || echo 0)"
# A ruled pull request in the integrator queue is in flight even when resume
# prints nothing for its issue, as when the issue is ruled gated after its
# slice was queued (run 20261028-2310, PR #1896).
fresh queued ''
printf '{"pr":1,"issue":10,"branch":"b","sha":"abc1234","footprint":"x","ruling":"merge"}\n' > "$RUN/integrate.jsonl"
printf 'merge 10\n' > "$STUB/1.sh"
out=$(sh "$tool" queued 2>&1)
same 'a pull request the integrator queue still lists is in flight, so a session runs' 1 "$(cat "$STUB/count" 2>/dev/null || echo 0)"

printf '\n# the 5-hour window\n'
fresh usage
printf '{"five_hour":{"used_percentage":95.2}}\n' > "$RUN/usage.jsonl"
out=$(sh "$tool" usage 2>&1)
same 'at 95% the loop stops before any session' 'STOPPED: five-hour, the window is at 95% and the limit is 90%' "$(printf '%s\n' "$out" | grep '^STOPPED')"
same '  and never calls claude' 0 "$(cat "$STUB/count" 2>/dev/null || echo 0)"

printf '\n# a session that fails\n'
fresh broken
printf 'exit 3\n' > "$STUB/1.sh"
out=$(sh "$tool" broken 2>&1)
same 'stops the loop and names the status' 'STOPPED: claude, session 1 exited 3' "$(printf '%s\n' "$out" | grep '^STOPPED')"

printf '\n# refusals\n'
sh "$tool" no-such-run >/dev/null 2>&1; status=$?
same 'a run directory that does not exist is refused with exit 2' 2 "$status"
fresh main
git init -q "$scratch/main-checkout" 2>/dev/null
HW_SUPERVISE_TREE="$scratch/main-checkout" sh "$tool" main >/dev/null 2>"$scratch/err"; status=$?
same 'a main checkout is refused with exit 2' 2 "$status"
same '  and never calls claude' 0 "$(cat "$STUB/count" 2>/dev/null || echo 0)"
sh "$tool" main x >/dev/null 2>&1; status=$?
same 'an N that is not a number is refused with exit 2' 2 "$status"

printf '\n# the main checkout is fast-forwarded before each session, and only by a fast-forward\n'
# A bare origin, a main checkout cloned from it, and a worktree of that
# checkout as the tree the sessions run in. A second clone pushes a commit;
# the loop brings the main checkout to it before the first session starts.
ffdir="$scratch/ff"
mkdir -p "$ffdir"
git init -q --bare "$ffdir/origin.git"
git -C "$ffdir" clone -q "$ffdir/origin.git" main-checkout 2>/dev/null
git -C "$ffdir/main-checkout" -c user.name=t -c user.email=t@t commit -q --allow-empty -m first
git -C "$ffdir/main-checkout" branch -q -M main
git -C "$ffdir/main-checkout" push -q -u origin main 2>/dev/null
git -C "$ffdir/main-checkout" worktree add -q "$ffdir/wt" -b wt 2>/dev/null
git -C "$ffdir" clone -q -b main "$ffdir/origin.git" other 2>/dev/null
git -C "$ffdir/other" -c user.name=t -c user.email=t@t commit -q --allow-empty -m second
git -C "$ffdir/other" push -q origin HEAD:main 2>/dev/null
want=$(git -C "$ffdir/other" rev-parse --short HEAD)
fresh ff
printf 'call 1 140000\n' > "$STUB/1.sh"
printf 'call 2 140000\n' > "$STUB/2.sh"
out=$(HW_SUPERVISE_TREE="$ffdir/wt" sh "$tool" ff 2>&1)
same 'the loop prints the fast-forward before the first session' "FAST-FORWARD: main at $want" "$(printf '%s\n' "$out" | grep '^FAST-FORWARD' | head -n 1)"
same '  and the main checkout is at origin/main' "$want" "$(git -C "$ffdir/main-checkout" rev-parse --short HEAD)"
same '  and still on main' main "$(git -C "$ffdir/main-checkout" symbolic-ref --short HEAD)"
same '  and the worktree the sessions ran in did not move' wt "$(git -C "$ffdir/wt" symbolic-ref --short HEAD)"
same '  and the loop does not stop stale (#1811)' 0 "$(printf '%s\n' "$out" | grep -c '^STOPPED: stale')"
git -C "$ffdir/main-checkout" -c user.name=t -c user.email=t@t commit -q --allow-empty -m local-only
git -C "$ffdir/other" -c user.name=t -c user.email=t@t commit -q --allow-empty -m third
git -C "$ffdir/other" push -q origin HEAD:main 2>/dev/null
local_sha=$(git -C "$ffdir/main-checkout" rev-parse --short HEAD)
fresh ff2
printf 'call 1 140000\n' > "$STUB/1.sh"
printf 'call 2 140000\n' > "$STUB/2.sh"
out=$(HW_SUPERVISE_TREE="$ffdir/wt" sh "$tool" ff2 2>&1)
same 'a main checkout that has diverged is left where it is, and the loop says so' \
    "FAST-FORWARD: skipped, $ffdir/main-checkout does not fast-forward to origin/main" "$(printf '%s\n' "$out" | grep '^FAST-FORWARD' | head -n 1)"
same '  and its HEAD is untouched' "$local_sha" "$(git -C "$ffdir/main-checkout" rev-parse --short HEAD)"
same '  and no rebase or merge is in progress' 0 "$(ls "$ffdir/main-checkout/.git" | grep -cE '^(MERGE_HEAD|rebase-merge|rebase-apply)$')"
ff2_stale="STALE: main checkout at $local_sha, origin/main at $(git -C "$ffdir/other" rev-parse --short HEAD), 1 commits behind. Run: git -C $ffdir/main-checkout merge --ff-only origin/main"
same '  and the loop stops stale, with the STALE line after its prefix (#1811)' "STOPPED: stale, ${ff2_stale#STALE: }" "$(printf '%s\n' "$out" | grep '^STOPPED' | head -n 1)"
same '  and runs no session on it' 0 "$(cat "$STUB/count" 2>/dev/null || echo 0)"
git -C "$ffdir/main-checkout" reset -q --hard origin/main
git -C "$ffdir/other" -c user.name=t -c user.email=t@t commit -q --allow-empty -m fourth
git -C "$ffdir/other" push -q origin HEAD:main 2>/dev/null
git -C "$ffdir/main-checkout" fetch -q origin
: > "$ffdir/main-checkout/dirty"
fresh ffdirty
printf 'call 1 140000\n' > "$STUB/1.sh"
out=$(HW_SUPERVISE_TREE="$ffdir/wt" sh "$tool" ffdirty 2>&1)
same 'a main checkout that is dirty and behind is skipped by the fast-forward' "FAST-FORWARD: skipped, $ffdir/main-checkout is not clean" "$(printf '%s\n' "$out" | grep '^FAST-FORWARD' | head -n 1)"
same '  and the loop stops stale' 1 "$(printf '%s\n' "$out" | grep -c '^STOPPED: stale, main checkout at .*, 1 commits behind\. Run: git -C .* merge --ff-only origin/main$')"
same '  and calls claude 0 times' 0 "$(cat "$STUB/count" 2>/dev/null || echo 0)"
out=$(HW_SUPERVISE_FF=0 HW_SUPERVISE_TREE="$ffdir/wt" sh "$tool" ffdirty 2>&1)
same '  and with HW_SUPERVISE_FF=0 the check still runs and stops stale' 1 "$(printf '%s\n' "$out" | grep -c '^STOPPED: stale, ')"
# `next` prints a STALE line before EMPTY when the checkout it judges is
# behind, and the loop reads its last line, so an empty run still stops empty.
fresh ffempty ''
out=$(HW_RUN_CHECKOUT="$ffdir/main-checkout" sh "$tool" ffempty 2>&1)
same 'an empty queue stops empty when next prints a STALE line before EMPTY' 1 "$(printf '%s\n' "$out" | grep -c '^STOPPED: empty')"
rm -f "$ffdir/main-checkout/dirty"
git -C "$ffdir/main-checkout" merge -q --ff-only origin/main
: > "$ffdir/main-checkout/dirty"
fresh ff3
printf 'call 1 140000\n' > "$STUB/1.sh"
printf 'call 2 140000\n' > "$STUB/2.sh"
out=$(HW_SUPERVISE_TREE="$ffdir/wt" sh "$tool" ff3 2>&1)
same 'a main checkout that is not clean is skipped' "FAST-FORWARD: skipped, $ffdir/main-checkout is not clean" "$(printf '%s\n' "$out" | grep '^FAST-FORWARD' | head -n 1)"
rm -f "$ffdir/main-checkout/dirty"
fresh ff4
printf 'call 1 140000\n' > "$STUB/1.sh"
printf 'call 2 140000\n' > "$STUB/2.sh"
out=$(HW_SUPERVISE_FF=0 HW_SUPERVISE_TREE="$ffdir/wt" sh "$tool" ff4 2>&1)
same 'HW_SUPERVISE_FF=0 turns it off' 'FAST-FORWARD: skipped, HW_SUPERVISE_FF=0' "$(printf '%s\n' "$out" | grep '^FAST-FORWARD' | head -n 1)"
# The check runs before every session, not only the first: session 1 drains
# while origin/main moves and the dirty checkout cannot follow it.
: > "$ffdir/main-checkout/dirty"
fresh ffmid
printf 'call 1 140000\ngit -C %s -c user.name=t -c user.email=t@t commit -q --allow-empty -m mid\ngit -C %s push -q origin HEAD:main 2>/dev/null\ngit -C %s fetch -q origin\n' \
    "$ffdir/other" "$ffdir/other" "$ffdir/main-checkout" > "$STUB/1.sh"
printf 'call 2 140000\n' > "$STUB/2.sh"
out=$(HW_SUPERVISE_TREE="$ffdir/wt" sh "$tool" ffmid 2>&1)
same 'a checkout that falls behind during session 1 stops stale before session 2' "1|1" \
    "$(printf '%s\n' "$out" | grep -c '^STOPPED: stale, ')|$(cat "$STUB/count" 2>/dev/null || echo 0)"
rm -f "$ffdir/main-checkout/dirty"
git -C "$ffdir/main-checkout" merge -q --ff-only origin/main
# A main checkout on another branch, which the fast-forward never moves.
git -C "$ffdir/main-checkout" checkout -q -b feature
git -C "$ffdir/other" -c user.name=t -c user.email=t@t commit -q --allow-empty -m off-main
git -C "$ffdir/other" push -q origin HEAD:main 2>/dev/null
git -C "$ffdir/main-checkout" fetch -q origin
fresh ffbranch
printf 'call 1 140000\n' > "$STUB/1.sh"
out=$(HW_SUPERVISE_TREE="$ffdir/wt" sh "$tool" ffbranch 2>&1)
same 'a main checkout on another branch and behind is skipped by the fast-forward' "FAST-FORWARD: skipped, $ffdir/main-checkout is on \`feature\`, not main" "$(printf '%s\n' "$out" | grep '^FAST-FORWARD' | head -n 1)"
same '  and the loop stops stale and calls claude 0 times' "1|0" "$(printf '%s\n' "$out" | grep -c '^STOPPED: stale, ')|$(cat "$STUB/count" 2>/dev/null || echo 0)"
git -C "$ffdir/main-checkout" checkout -q main
git -C "$ffdir/main-checkout" merge -q --ff-only origin/main
same 'a tree that is no worktree is skipped, and the loop runs' 1 "$(printf '%s\n' "$(sh "$tool" idle 2>&1)" | grep -c 'FAST-FORWARD: skipped, .* is not a worktree of a main checkout' | sed 's/^[1-9][0-9]*$/1/')"
same '  and it does not stop stale (#1811)' 0 "$(sh "$tool" idle 2>&1 | grep -c '^STOPPED: stale')"

printf '\n# a signal to the loop leaves no session behind\n'
fresh signal
printf 'call 1 1000\nexec sleep 60\n' > "$STUB/1.sh"
sh "$tool" signal > "$scratch/signal.out" 2>&1 &
loop=$!
tries=0
while [ ! -s "$STUB/pid-1" ] && [ "$tries" -lt 50 ]; do
    sleep 0.1
    tries=$((tries + 1))
done
stub=$(cat "$STUB/pid-1" 2>/dev/null)
sleep 0.3
kill -TERM "$loop"
wait "$loop"; status=$?
same 'the loop exits on TERM' 130 "$status"
sleep 0.2
if [ -n "$stub" ] && kill -0 "$stub" 2>/dev/null; then
    fail '  and the session it started is gone' "pid $stub is alive"
    kill "$stub" 2>/dev/null
else
    pass '  and the session it started is gone'
fi
same '  and no stream pipe is left in the run' 0 "$(ls -A "$RUN/supervise" | grep -c '^\.stream')"

printf '\n# --service runs the loop as a unit of its own, which outlives the kill of a child (#2722)\n'
# The stub writes its arguments down, one on a line, and runs what follows
# `--` with its output on the file the properties name, as the service manager
# does. STUB_UNIT=dies stands for a unit that is stopped before the loop says
# why, STUB_UNIT=fails for one that ends with status 3 and says nothing,
# STUB_UNIT=quiet for one that ends clean and says nothing, STUB_UNIT=stops for
# one that says why, adds a context line and ends with status 4, STUB_UNIT=active for a run whose
# unit is running, STUB_UNIT=race for a unit that starts between the check and
# the start, and STUB_UNIT=none for a host with no user session.
unitbin="$scratch/unitbin"
mkdir -p "$unitbin"
cat > "$unitbin/systemd-run" <<'EOF'
#!/bin/sh
printf '%s\n' "$@" > "$STUB/unit-args"
[ "${STUB_UNIT:-}" != none ] || { echo 'Failed to connect to user scope bus' >&2; exit 1; }
[ "${STUB_UNIT:-}" != dies ] || exit 1
[ "${STUB_UNIT:-}" != fails ] || exit 3
[ "${STUB_UNIT:-}" != quiet ] || exit 0
case ${STUB_UNIT:-} in active | race) echo 'Failed to start transient service unit: Unit was already loaded' >&2; exit 1 ;; esac
out=
while [ "$1" != -- ]; do
    case $1 in StandardOutput=append:*) out=${1#StandardOutput=append:} ;; esac
    shift
done
shift
case $out in /*) ;; *) echo "Path $out is not absolute." >&2; exit 1 ;; esac
[ "${STUB_UNIT:-}" != stops ] || { printf 'STOPPED: a reason\ncontext: a line after it\n' >> "$out"; exit 4; }
"$@" >> "$out" 2>&1
EOF
cat > "$unitbin/systemctl" <<'EOF'
#!/bin/sh
[ "${STUB_UNIT:-}" != none ] || { echo 'Failed to connect to user scope bus' >&2; exit 1; }
case " $* " in *' is-active hw-supervise-twice.service '*) [ "${STUB_UNIT:-}" = active ] || exit 3 ;; *' is-active '*) exit 3 ;; esac
EOF
chmod u+x "$unitbin/systemd-run" "$unitbin/systemctl"
served() { PATH="$unitbin:$PATH" sh "$tool" --service "$@"; }
fresh served
printf 'STOPPED: an older loop\n' > "$scratch/older"
mkdir -p "$RUN/supervise"
cp "$scratch/older" "$RUN/supervise/service.log"
printf 'call 1 1000\nmerge 10\n' > "$STUB/1.sh"
out=$(XDG_CACHE_HOME="$scratch/c" CLAUDE_CONFIG_DIR="$scratch/d" CLAUDE_JOB_DIR="$scratch/j" HW_CARGO_SLOTS=5 HEADWATER_SCRATCH="$scratch/s" OTHER_VALUE=x served served 7 2>&1); status=$?
same 'the client exits 0 when the loop stops' 0 "$status"
same '  and it wakes its caller on the stop line of this loop alone' 'STOPPED: session, session 1 exited without a drain' \
    "$(printf '%s\n' "$out" | grep '^STOPPED')"
same '  and the loop wrote its output to the file and not to the client' '1|0' \
    "$(grep -c '^SESSION: 1' "$RUN/supervise/service.log")|$(printf '%s\n' "$out" | grep -c '^SESSION: 1')"
same '  and the older line is still in the file' 1 "$(grep -cx 'STOPPED: an older loop' "$RUN/supervise/service.log")"
unit_has() { grep -cxF -e "$1" "$STUB/unit-args"; }
same '  and the unit outlives the kill of a child' 1 "$(unit_has 'OOMPolicy=continue')"
same '  and it is named for the run' 1 "$(unit_has '--unit=hw-supervise-served')"
same '  and the client waits for it in the user manager' '1|1|1' "$(unit_has --user)|$(unit_has --wait)|$(unit_has --collect)"
same '  and systemd-run adds no line of its own to what the caller reads' 1 "$(unit_has --quiet)"
same '  and it runs in the directory of the caller' 1 "$(unit_has --same-dir)"
same '  and standard error goes to the file too' 1 "$(unit_has "StandardError=append:$RUN/supervise/service.log")"
for name in PATH HW_SUPERVISE_TREE HW_SUPERVISE_CLAUDE HW_CARGO_SLOTS HEADWATER_RUN_ROOT HEADWATER_SCRATCH \
    XDG_CACHE_HOME CLAUDE_CONFIG_DIR CLAUDE_JOB_DIR; do
    same "  and it is handed $name" 1 "$(unit_has "--setenv=$name")"
done
same '  and nothing the loop does not read' 0 "$(grep -c 'OTHER_VALUE\|--setenv=HOME' "$STUB/unit-args")"
same '  and the loop is the script with the run id and N, and no --service' "$tool|served|7" \
    "$(sed -n '/^--$/,$p' "$STUB/unit-args" | sed 1,2d | paste -sd '|' -)"
out=$(STUB_UNIT=dies served served 2>&1); status=$?
same 'a unit that ends with no stop line is said, and the older stop line is not read as its own' '1|1|0' \
    "$status|$(printf '%s\n' "$out" | grep -c 'no STOPPED line')|$(printf '%s\n' "$out" | grep -c '^STOPPED')"
STUB_UNIT=quiet served served > /dev/null 2>&1; status=$?
same '  and a clean exit with no stop line is still a failure' 1 "$status"
out=$(STUB_UNIT=fails served served 2>&1); status=$?
same '  and a unit that fails with no stop line hands its status on' 3 "$status"
same '  and a host that has a user session is not told to start a second loop' 0 "$(printf '%s\n' "$out" | grep -c 'without --service')"
out=$(STUB_UNIT=stops served served 2>&1); status=$?
same 'a unit that says why it stopped and fails hands on both' '4|STOPPED: a reason' "$status|$(printf '%s\n' "$out" | grep '^STOPPED')"
same '  and the lines after the stop line reach the caller too' 'STOPPED: a reason|context: a line after it' \
    "$(printf '%s\n' "$out" | sed -n '/^STOPPED: /,$p' | paste -sd '|' -)"
fresh twice
rm -f "$STUB/unit-args"
out=$(STUB_UNIT=active served twice 2>&1); status=$?
same 'a run whose unit is running is refused, and no unit starts' '2|1|0' \
    "$status|$(printf '%s\n' "$out" | grep -c 'hw-supervise-twice is already running')|$(ls "$STUB" | grep -c unit-args)"
same '  and nothing names the way without --service, which would be a second loop' 0 "$(printf '%s\n' "$out" | grep -c 'without --service')"
out=$(STUB_UNIT=race served twice 2>&1); status=$?
same '  and neither does a start that lost to another' '1|0' "$status|$(printf '%s\n' "$out" | grep -c 'without --service')"
fresh relative
printf 'call 1 1000\nmerge 10\n' > "$STUB/1.sh"
out=$(cd "$HEADWATER_RUN_ROOT/.." && HEADWATER_RUN_ROOT=$(basename "$HEADWATER_RUN_ROOT") served relative 2>&1); status=$?
same 'a relative HEADWATER_RUN_ROOT is taken, as the plain loop takes it' '0|STOPPED: session, session 1 exited without a drain' \
    "$status|$(printf '%s\n' "$out" | grep '^STOPPED')"
fresh nosession
out=$(STUB_UNIT=none served nosession 2>&1); status=$?
same 'a host with no user session runs no session, and the way without --service is named' '1|1|0' \
    "$status|$(printf '%s\n' "$out" | grep -c 'without --service')|$(cat "$STUB/count" 2>/dev/null || echo 0)"
rm -f "$STUB/unit-args"
out=$(served no-such-run 2>&1); status=$?
same 'a run that does not exist is refused before a unit starts' '2|0' "$status|$(ls "$STUB" | grep -c unit-args)"

# The unit for real. Session 1 caps its own unit at 64M, so that the kernel
# kills the child that passes it, and it stays alive for three seconds after:
# the default OOMPolicy, `stop`, ends the unit inside them. The hog bounds its
# address space at 1G, so it takes no host's memory if the cap does not hold.
real=$(systemd-run --user --scope --quiet --collect -p MemoryMax=64M -- \
    sh -c 'cat "/sys/fs/cgroup$(cut -d: -f3 /proc/self/cgroup)/memory.max"' 2>/dev/null) || real=
if [ "$real" = 67108864 ]; then
    oom="fixture-oom-$$"
    fresh "$oom"
    # The unit is handed neither STUB nor RUN, so the stub is named with both.
    printf '#!/bin/sh\nexport STUB=%s RUN=%s\nexec %s "$@"\n' "$STUB" "$RUN" "$HW_SUPERVISE_CLAUDE" > "$scratch/bin/claude-unit"
    chmod u+x "$scratch/bin/claude-unit"
    cat > "$STUB/1.sh" <<EOF
systemctl --user set-property --runtime hw-supervise-$oom.service MemoryMax=64M MemorySwapMax=0
sh -c 'ulimit -v 1048576; exec awk "BEGIN { s = \\"x\\"; while (1) s = s s }"'
echo "child \$?" > "\$STUB/child"
sleep 3
merge 10
call 1 140000
EOF
    printf 'call 2 1000\n' > "$STUB/2.sh"
    out=$(HW_SUPERVISE_CLAUDE="$scratch/bin/claude-unit" sh "$tool" --service "$oom" 2>&1); status=$?
    same 'a child of session 1 is killed at the cap of the unit' 'child 137' "$(cat "$STUB/child" 2>/dev/null)"
    same '  and the loop goes on to session 2 and stops by itself' '0|2|STOPPED: session, session 2 exited without a drain' \
        "$status|$(cat "$STUB/count" 2>/dev/null)|$(printf '%s\n' "$out" | grep '^STOPPED')"
else
    printf 'skip no systemd user session here enforces MemoryMax, so no child of a real unit was killed\n'
fi

printf '\n%s passed, %s failed\n' "$passed" "$failed"
[ "$failed" -eq 0 ]
