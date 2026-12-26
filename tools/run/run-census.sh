#!/bin/sh
# The census of one session transcript: what the parent's turns were spent on.
#
# [HW-PD-0003] sets the unit of orchestration cost at one parent turn at full
# context, and the measurement behind it was made by hand over a 207M-token
# transcript: 76 `gh pr view` calls, spread over 43 pull requests so that no
# single command repeated enough to look like a loop, cost 77 turns and 21.3M
# cache reads, 10.3% of the run, to carry 25 KB of answers. Nothing in a turn
# announces that, and a parent that counts its repeats misses the version
# spread thin. This is that measurement as a tool, so the next run is held to
# the numbers the evaluation records rather than to a memory of them.
#
#     sh tools/run/run-census.sh <session.jsonl> [top]
#     sh tools/run/run-census.sh --context <a.jsonl> [<b.jsonl>...]
#
# Three tables. The first groups every tool call by tool name. The second
# groups `Bash` calls by their leading verb, two words for `gh`, `git`,
# `cargo`, `sh` and `headwater`, one for the rest, with a leading environment
# assignment and a leading path dropped; a call is in exactly one row. The
# third counts what a `Bash` command mentions anywhere in its text, so a poll
# inside a `for` or an `until` loop is counted as the poll it is, and a call
# can be in several rows; that is the reading #685 made by hand, and the two
# tables together say both what a turn was for and what it ran. A row is the
# calls in that group, the distinct turns that made one, the cache reads
# those turns re-read, and that as a share of the whole session's cache reads.
#
# A fourth line follows the tables: the turns whose cache write outweighed
# their cache read after a gap past the prompt-cache lifetime, the tokens they
# rewrote, and what that cost at the turn's model's cache-write rate. On
# Sonnet 5 that is $2.50 per million tokens for the five-minute lifetime and
# $4.00 for the one-hour one, against $0.20 to have read the same tokens back.
# #983 measured why the class matters: a wait that ends the turn for longer
# than the cache holds a copy comes back to a discarded one and pays to write
# the whole context again rather than read it, twelve and a half times the
# price, and thirteen such wake-ups in one run cost $14.85 of a $130.73 total.
# A transcript with no timestamp on a turn reports zero rather than guessing.
#
# A fifth line, `growth`, says whether the transcript's late turns cost more
# than its early ones: the turns, the context at the turn at 10% and at 90% of
# them, and the cost of the first quarter of the turns against the last, with
# the ratio (#984). It reads any transcript, a session's or one agent's, and
# prices each turn by input, cache read, five-minute write, one-hour write
# and output at its own model's rates, from the one table below. A sixth,
# `context`, follows it: the calls, the mean context per call and the
# largest, which is the figure #1275 holds a parent to. `--context` prints
# that line alone, over several transcripts, and nothing else.
#
# A fleet section follows the tables, read from the agent transcripts the
# harness writes beside the session file: the share of the span with no agent
# in flight, the mean number in flight, the gap around each compaction, and
# the parent's turns per agent of each type. Its first line, `wakes`, counts
# the task notifications that woke the parent, with the ones an agent below
# depth one sent and the notices that landed mid-turn and woke nothing each
# stated apart, and a `woken by` line follows for each agent type and depth.
#
# Usage is taken once per `message.id`. One response is written to the log as
# several lines, one per content block, each carrying the same usage record,
# so a count per line inflates turns and tokens by about 2.3 times and does so
# unevenly. Every figure the evaluation cites is per message, and so is this.
# The input and cache figures are the same on every line of one message, but
# the output count grows as the response streams, so a message's usage is
# read from its last line.
#
# It gates nothing, it reads one session and the agent transcripts beside it,
# and it needs `jq`.

set -u

command -v jq >/dev/null 2>&1 || {
    echo "run-census: \`jq\` is not on the path." >&2
    exit 3
}

# The context line: over one transcript or several, the calls, the mean
# context per call and the largest. A call is one `message.id` within its own
# file, and its context is its input, cache read and cache write together,
# the same sum `growth` reads. #1275 set the bar for a parent at a mean under
# 120k per call, counted over every parent session of a run, which after a
# restart is several transcripts; `--context` takes them all at once:
#
#     sh tools/run/run-census.sh --context <a.jsonl> [<b.jsonl>...]
#
# Run 20260927-0443 read 179k over 1,368 parent calls in one session.
#
# It counts the calls of the parent alone. A stream that `claude -p` wrote
# with `--output-format stream-json`, which is what `tools/run/supervise.sh`
# keeps, carries the calls of every subagent too, each with the `tool_use` id
# of its dispatch in `parent_tool_use_id`; a call of the parent carries that
# key as null, and an interactive transcript has no such key. A line with a
# non-null `parent_tool_use_id` is no call here, a line marked
# `isSidechain: true` is none, and a line whose model is `<synthetic>` is
# none, because no model was called for it. Counted with them, run
# 20261028-2310 read 2,998 calls at a mean of 73,663; its parent made 609 at a
# mean of 63,825.
#
# The census of one file calls this with `sidechain=keep`: an agent's own
# transcript is sidechain lines throughout, and the file is the subject there.
context_line() {
    jq -R -r -n --arg sidechain "${sidechain:-skip}" '
        [inputs | try fromjson catch null
         | select(type == "object" and .type == "assistant")
         | select(.parent_tool_use_id == null and .message.model != "<synthetic>"
                  and ($sidechain == "keep" or .isSidechain != true))
         | {k: (input_filename + "\u0000" + (.message.id // "")),
            c: ((.message.usage.input_tokens // 0) + (.message.usage.cache_read_input_tokens // 0)
                + (.message.usage.cache_creation_input_tokens // 0))}]
        | group_by(.k) | map(last.c) as $c
        | ($c | length) as $n
        | "context  transcripts \($ARGS.positional | length)  calls \($n)  mean \(if $n > 0 then ($c | add / $n | round) else 0 end)  max \($c | max // 0)"
    ' "$@" --args "$@"
}

if [ "${1:-}" = "--context" ]; then
    shift
    [ $# -gt 0 ] || { echo "usage: sh tools/run/run-census.sh --context <a.jsonl> [<b.jsonl>...]" >&2; exit 2; }
    for f in "$@"; do
        [ -f "$f" ] || { echo "run-census: $f is not a file." >&2; exit 2; }
    done
    context_line "$@"
    exit 0
fi

file=${1:-}
top=${2:-20}
[ -n "$file" ] && [ -f "$file" ] || {
    echo "usage: sh tools/run/run-census.sh <session.jsonl> [top]" >&2
    exit 2
}

# A heredoc body is data a command writes and not a command it runs, and the
# measured run wrote its ledger with one, a `cat >> decisions.md << EOF`, a
# body, then `EOF`. Left in, a word the body happens to use, a stray `for`, a
# `cargo test` a subagent quoted in its own report, reads as a mention the
# parent never made. `strip_heredocs` removes the span below, once, before
# either table reads `.cmd`, so a call is judged on what it runs.

# One record per turn: id, cache reads, cache writes, timestamp, and the tool
# calls the turn made. `group_by(.id)` would answer the three tables above,
# which only sum and count, but the expiry class below reads the gap between
# one turn and the next, so the turns have to stay in the order the file
# wrote them. A message's lines are written together, so a reduce that folds
# a line into the previous turn when the id repeats and opens a new one when
# it does not keeps that order at one pass. A line the harness cut short, as
# it does when an agent is stopped mid-write, is skipped rather than ending
# the read, which the fleet section below already does for the same reason.
turns=$(jq -R -c -n '
    def strip_heredocs:
        gsub("<<-?[ \t]*['"'"'\"]?(?<marker>[A-Za-z_][A-Za-z0-9_]*)['"'"'\"]?\n(?:(?!^\\k<marker>$).)*\n[ \t]*\\k<marker>";
             ""; "sm");
    reduce (inputs | try fromjson catch null
            | select(type == "object" and .type == "assistant")) as $l
        ([];
         ({id: $l.message.id,
           model: ($l.message.model // null),
           in: ($l.message.usage.input_tokens // 0),
           out: ($l.message.usage.output_tokens // 0),
           cr: ($l.message.usage.cache_read_input_tokens // 0),
           cw: ($l.message.usage.cache_creation_input_tokens // 0),
           cw1h: ($l.message.usage.cache_creation.ephemeral_1h_input_tokens // 0),
           ts: ($l.timestamp // null),
           tools: [$l.message.content[]? | select(.type == "tool_use")
                   | {name: .name, cmd: (.input.command // "" | strip_heredocs)}]}) as $t
         | if length > 0 and .[-1].id == $t.id
           then .[-1] |= (.tools += $t.tools
                          | .out = $t.out | .in = $t.in | .cr = $t.cr
                          | .cw = $t.cw | .cw1h = $t.cw1h | .model = ($t.model // .model))
           else . + [$t] end)
' "$file")

# The rates, per million tokens, by model: input, cache read, five-minute
# cache write, one-hour cache write, output. Source: the Anthropic model and
# prompt-caching reference as the `claude-api` skill carried it on
# 2026-09-27 (platform.claude.com/docs/en/about-claude/pricing), where a
# five-minute write is 1.25 times the input rate and a one-hour write is 2
# times, and a cache read is 0.1 times except where the table says otherwise.
# The 5.6 models, Sonnet 5.5 and Haiku 5.5 were added from the same reference
# on 2026-12-22, for the pins of `.claude/agents/`. Haiku 5.5 has a second rate
# card, five times the first, for a prompt over 100,000 tokens, and a turn's
# prompt is its input, its cache read and its cache write together.
# Fable 5.2 was added on 2026-12-23 from the same reference, for the two days
# the build-order agents run one model up.
# A dated model id (`claude-haiku-4-5-20251001`) is read without its date. A
# turn whose model is not here and that carried tokens is unpriced rather
# than priced at zero, and every line that prices says so.
rates='
    def rate: (.model // "" | sub("-[0-9]{8}$"; "")) as $m
      | (if $m == "claude-haiku-5-5" and (.in + .cr + .cw) > 100000 then "claude-haiku-5-5 long" else $m end) as $m
      | {"claude-fable-5-2":  [8,  0.20, 10.00, 16, 40],
         "claude-fable-5-1":  [10, 0.25, 12.50, 20, 50],
         "claude-fable-5":    [10, 1.00, 12.50, 20, 50],
         "claude-opus-5-6":   [4,  0.20, 5.00,  8,  20],
         "claude-opus-5-5":   [4,  0.20, 5.00,  8,  20],
         "claude-opus-5":     [5,  0.50, 6.25,  10, 25],
         "claude-opus-4-8":   [5,  0.50, 6.25,  10, 25],
         "claude-opus-4-7":   [5,  0.50, 6.25,  10, 25],
         "claude-opus-4-6":   [5,  0.50, 6.25,  10, 25],
         "claude-sonnet-5-6": [2,  0.10, 2.50,  4,  10],
         "claude-sonnet-5-5": [2,  0.10, 2.50,  4,  10],
         "claude-sonnet-5":   [2,  0.20, 2.50,  4,  10],
         "claude-sonnet-4-6": [3,  0.30, 3.75,  6,  15],
         "claude-haiku-5-5":      [0.10, 0.01, 0.125, 0.20, 0.50],
         "claude-haiku-5-5 long": [0.50, 0.05, 0.625, 1.00, 2.50],
         "claude-haiku-4-5":  [1,  0.10, 1.25,  2,  5]}[$m];
    def priced: (.in + .cr + .cw + .out) == 0 or rate != null;
    def cost: rate as $r
      | if (.in + .cr + .cw + .out) == 0 then 0
        elif $r == null then null
        else (.in * $r[0] + .cr * $r[1] + (.cw - .cw1h) * $r[2] + .cw1h * $r[3] + .out * $r[4]) / 1000000 end;
'

total_turns=$(printf '%s' "$turns" | jq 'length')
total_cr=$(printf '%s' "$turns" | jq 'map(.cr) | add // 0')
total_calls=$(printf '%s' "$turns" | jq 'map(.tools | length) | add // 0')

printf 'turns %s  tool calls %s  cache reads %s\n' "$total_turns" "$total_calls" "$total_cr"

# A table over a key function: calls, distinct turns, cache reads of those
# turns, and the share. `$key` maps one tool call to its group, to an array of
# groups, or to null to leave it out.
table() {
    title=$1 key=$2
    printf '\n%s\n' "$title"
    printf '%-32s %8s %8s %14s %7s\n' group calls turns cache_reads share
    printf '%s' "$turns" | jq -r --argjson total "$total_cr" "
        def key: $key;
        [ .[] as \$t
          | \$t.tools[]
          | (key) as \$ks
          | (\$ks | if type == \"array\" then . else [.] end)[] as \$k
          | select(\$k != null)
          | {k: \$k, id: \$t.id, cr: \$t.cr} ]
        | group_by(.k)
        | map({group: .[0].k,
               calls: length,
               turns: (map(.id) | unique | length),
               cr: ([group_by(.id)[] | .[0].cr] | add // 0)})
        | sort_by(-.cr)
        | .[:$top][]
        | [.group, .calls, .turns, .cr,
           (if \$total > 0 then (.cr * 1000 / \$total | round / 10) else 0 end)]
        | @tsv
    " | awk -F'\t' '{ printf "%-32s %8s %8s %14s %6s%%\n", $1, $2, $3, $4, $5 }'
}

table 'by tool' '.name'

# The leading verb of a Bash command. A compound command is split on `&&`,
# `||`, `;`, `|` and a newline, and the verb is the first segment's that is
# not setup: the run this was measured on wrote nearly every call as
# `cd <dir> && <verb> …` or `set -e; <verb> …`, and a census by first word
# reported `cd` and `set` and hid the poll it exists to find. Within a
# segment, `VAR=value` prefixes go, a path becomes its basename, and the
# second word is kept for the five families whose first word says nothing.
table 'Bash, by leading verb' '
    def verb_of: split(" ") | map(select(. != ""))
       | (if length == 0 then [""] else . end)
       | . as $w
       | ([range(0; length)] | map(select($w[.] | test("^[A-Za-z_][A-Za-z0-9_]*=$|^[A-Za-z_][A-Za-z0-9_]*=") | not)) | .[0] // 0) as $i
       | $w[$i:]
       | (.[0] // "" | split("/") | last) as $v
       | if ($v | IN("gh", "git", "cargo", "sh", "headwater")) and (.[1] != null)
         then $v + " " + (.[1] | split("/") | last)
         else $v end;
    if .name != "Bash" then null else
      (.cmd
       | gsub("&&|\\|\\||;|\\||\n"; "\u0001")
       | split("\u0001")
       | map(gsub("^ +| +$"; "") | select(. != ""))
       | map(verb_of)
       | (map(select(IN("cd", "set", "export", "unset", "trap", "true", ":", "(", "{") | not)) | .[0]) // (.[0] // ""))
    end'

# What a Bash command mentions, anywhere in its text. The families are the
# ones the evaluation prices: the polls, the builds, the engine verbs, and the
# two loop keywords that hide a poll from the table above.
table 'Bash, by what the command mentions (a call can be in several rows)' '
    if .name != "Bash" then null else
      (.cmd as $c
       | ["gh pr", "gh pr view", "gh pr list", "gh issue", "gh api", "gh run", "cargo test", "cargo build",
          "headwater check", "headwater generate", "git fetch", "git log",
          "git merge", "git rebase", "until ", "while ", "for ", "sleep "]
       | map(select(. as $p | $c | test("(^|[^A-Za-z0-9_/.-])" + $p))))
    end'

# Past the cache lifetime the harness discards its copy of a turn's context,
# and the turn that ends up reading the notification pays to write the whole
# thing back rather than to read it. The lifetime is not one number. A
# subagent writes to the five-minute cache and the parent to the one-hour one,
# which HW-PD-0007 measured on 2026-09-21, and each usage record says which
# in `cache_creation`. A turn that wrote to the one-hour cache is held to
# 3600 seconds, and every other turn to 300, which is also the reading of a
# transcript that predates the split. A turn is in this class when its cache
# write outweighs its cache read and the gap since the previous turn passed
# its own lifetime. The write is priced at the turn's own model from the rate
# table above: on Sonnet 5 that is $2.50 a million for a five-minute write and
# $4.00 for a one-hour one. A turn of a model with no rate is counted and left
# out of the cost, and the line says how many were.
expiry=$(printf '%s' "$turns" | jq -c "$rates"'
    def ts: sub("\\.[0-9]+Z$"; "Z") | fromdateiso8601;
    [.[] | select(.ts != null)] as $timed
    | [range(1; $timed | length) as $i
       | $timed[$i] as $cur | $timed[$i - 1] as $prev
       | (($cur.ts | ts) - ($prev.ts | ts)) as $gap
       | (if $cur.cw1h > 0 then 3600 else 300 end) as $lifetime
       | select($gap > $lifetime and $cur.cw > $cur.cr)
       | ($cur | rate) as $r
       | {tokens: $cur.cw,
          cost: (if $r == null then null
                 else ((($cur.cw - $cur.cw1h) * $r[2] + $cur.cw1h * $r[3]) / 1000000) end)}]
    | {n: length, tokens: (map(.tokens) | add // 0),
       cost: (map(.cost // 0) | add // 0), unpriced: (map(select(.cost == null)) | length)}
')
expiry_n=$(printf '%s' "$expiry" | jq '.n')
expiry_tokens=$(printf '%s' "$expiry" | jq '.tokens')
expiry_cost=$(printf '%s' "$expiry" | jq -r '.cost' | awk '{ printf "%.2f", $1 }')
expiry_unpriced=$(printf '%s' "$expiry" | jq -r 'if .unpriced > 0 then "  (\(.unpriced) unpriced)" else "" end')
printf '\nexpiry-class wake-ups %s  tokens rewritten %s  cost $%s%s\n' "$expiry_n" "$expiry_tokens" "$expiry_cost" "$expiry_unpriced"

# Growth: whether a transcript's late turns cost more than its early ones, and
# by how much. Every turn re-reads the whole context, so a long agent pays for
# its own length again on each turn, and #984 measured a builder whose last
# quarter cost four times its first. The context of a turn is its input, its
# cache read and its cache write together. The line gives the turn count, the
# context at the turn at 10% and at 90% of the turns, and the cost of the
# first quarter of the turns (floor of a quarter of the count) against the
# last quarter, at each turn's own model's rates. Under four turns there are
# no quarters, and a transcript with an unpriced turn gives its context and
# names the model instead of a cost.
growth=$(printf '%s' "$turns" | jq -r "$rates"'
    def ctx: .in + .cr + .cw;
    length as $n
    | if $n == 0 then "growth  turns 0  too few turns for quarters" else
      "growth  turns \($n)  context at 10% \(.[$n * 0.1 | floor] | ctx)  at 90% \(.[$n * 0.9 | floor] | ctx)"
      + (if $n < 4 then "  too few turns for quarters"
         elif any(.[]; priced | not) then
           "  unpriced model " + ([.[] | select(priced | not) | .model // "(none)"] | unique | join(", "))
         else
           (($n / 4) | floor) as $q
           | (.[:$q] | map(cost) | add) as $first
           | (.[$n - $q:] | map(cost) | add) as $last
           | "\t\($first)\t\($last)\t" + (if $first > 0 then ($last / $first | tostring) else "" end)
         end)
      end
')
printf '%s\n' "$growth" | awk -F'\t' '
    NF == 1 { print; next }
    { printf "%s  first quarter $%.2f  last quarter $%.2f  %s\n", $1, $2, $3, ($4 == "" ? "no first-quarter cost" : sprintf("%.1fx", $4)) }'
sidechain=keep context_line "$file"

# The fleet: what the agents this session dispatched were doing while its
# turns were spent. The harness writes each agent's own transcript beside the
# session's, as `<session>/subagents/agent-<id>.jsonl` with a `.meta.json`
# naming its type, its depth and the `Agent` call that dispatched it, and the
# first and last timestamps of that file are the interval the agent was in
# flight. The parent's transcript is not enough for this: a completion notice
# that lands while the parent is mid-turn is written as an attachment and
# not as a message, so a count of notices misses a fifth of the fleet. A
# sweep over the depth-one intervals gives the share of the span with no
# agent in flight and the mean number in flight, which are the two figures
# the evaluation's baseline row took by hand. Each compaction is listed with
# the gap from the parent's last turn before it and the gap to its first
# dispatch after it. Turns per dispatch is this session's turns over the
# agents of that type, so the row for the integrator is the parent's turns
# per merge.
#
# The wakes come first, and they are read from the session file. A wake is a
# top-level user turn that carries a `<task-notification>`, which is the
# method of the build-order evaluation (#1483). The harness writes one
# notification in up to three shapes, and one of them is a wake. A `user` line
# whose `origin.kind` is `task-notification` is the wake, and a transcript
# from before `origin` existed has a `user` line whose text opens with the
# tag. A `queue-operation` line is the delivery to the queue, which every
# notification has, so it is no wake. An `attachment` of type `queued_command`
# is a notice that landed while the parent was mid-turn, so it woke nothing
# and is counted apart. A turn of the parent is a line with a null
# `parent_tool_use_id` that is not `isSidechain: true`, as `context_line`
# reads it. A file whose every turn is sidechain is an agent's own transcript,
# and its turns are then the subject. The `<task-id>` of a notification is the
# id of the agent that sent it, so a wake takes its type and its depth from
# that agent's `.meta.json`. A wake from an agent below depth one is the wake
# that an agent's own child sent to the session, which is the wake HW-OBL-0251
# records. Whether the agent between them was still in flight is not read. A
# task with no `.meta.json` is a background command, and no agent.
#
# The metas and the spans reach `jq` as files and never as arguments. A
# session with some 1,500 agents made one argument longer than the kernel
# takes, and the section ended at `Argument list too long` with status 126.
printf '\nfleet\n'
subdir="${file%.jsonl}/subagents"
fleet_tmp=$(mktemp -d) || exit 1
trap 'rm -rf "$fleet_tmp"' EXIT HUP INT TERM
if ls "$subdir"/agent-*.meta.json >/dev/null 2>&1; then
    have_fleet=1
    jq -c '
        {id: (input_filename | split("/") | last | sub("\\.meta\\.json$"; "")),
         type: (.agentType // "default"), depth: (.spawnDepth // 1)}
    ' "$subdir"/agent-*.meta.json | jq -s . > "$fleet_tmp/metas"
else
    have_fleet=0
    echo '[]' > "$fleet_tmp/metas"
fi
jq -R -r -n --slurpfile metas "$fleet_tmp/metas" '
    def tag: "<task-notification>";
    def task: (capture("<task-id>(?<id>[^<]+)</task-id>") | .id) // "";
    def text: if type == "string" then .
              elif type == "array" then (map(select(.type == "text") | .text) | first // "")
              else "" end;
    [inputs | try fromjson catch null | select(type == "object")] as $all
    | ($all | map(select(.type == "user" or .type == "assistant")) | length > 0 and all(.isSidechain == true)) as $agentfile
    | [ $all[] | select(.parent_tool_use_id == null and ($agentfile or .isSidechain != true)) ] as $own
    | [ $own[] | select(.type == "user") | (.message.content | text) as $t
        | select(if .origin.kind != null then .origin.kind == "task-notification"
                 else ($t | ltrimstr("\n") | startswith(tag)) end)
        | ($t | task) ] as $wakes
    | [ $own[] | select(.type == "attachment" and .attachment.type == "queued_command")
        | select(if .attachment.commandMode != null then .attachment.commandMode == "task-notification"
                 else ((.attachment.prompt | text) | startswith(tag)) end) ] as $midturn
    | ($metas[0] | map({key: .id, value: .}) | from_entries) as $by
    | [ $wakes[] | $by["agent-" + .] // {type: null, depth: 0} ] as $from
    | "wakes \($wakes | length) by task notification, \($from | map(select(.depth > 1)) | length) of them from an agent below depth one, and \($midturn | length) notices landed mid-turn and woke nothing",
      ($from | map(select(.type != null)) | group_by([.depth, .type]) | sort_by(.[0].depth, -length)[]
        | "  woken by \(.[0].type) at depth \(.[0].depth): \(length)"),
      ($from | map(select(.type == null)) | length | select(. > 0)
        | "  woken by a task that is no agent: \(.)")
' "$file"
if [ "$have_fleet" = 0 ]; then
    echo "no agent transcripts beside the session file, so no fleet"
    exit 0
fi
jq -R -c -n '
    reduce (inputs | try fromjson catch null) as $l ({};
        if ($l | type) != "object" or $l.timestamp == null then . else
          (input_filename | split("/") | last | sub("\\.jsonl$"; "")) as $k
          | .[$k] |= {min: ([.min, $l.timestamp] | map(select(. != null)) | min),
                      max: ([.max, $l.timestamp] | map(select(. != null)) | max)}
        end)
' "$subdir"/agent-*.jsonl > "$fleet_tmp/spans"
jq -R -r -n --argjson turns "$total_turns" --slurpfile spans "$fleet_tmp/spans" --slurpfile metas "$fleet_tmp/metas" '
    def ts: sub("\\.[0-9]+Z$"; "Z") | fromdateiso8601;
    def mins: . / 6 | round / 10;
    def hours: . / 360 | round / 10;
    def pct: . * 1000 | round / 10;
    def pad($w): tostring | " " * ($w - length) + .;
    [inputs | try fromjson catch null | select(type == "object")] as $all
    | ($all | map(select(.type == "assistant" and .timestamp != null) | .timestamp | ts)) as $tt
    | [ $all[] | select(.type == "assistant" and .timestamp != null) | (.timestamp | ts) as $t
        | .message.content[]? | select(.type == "tool_use" and .name == "Agent") | $t ] as $disp
    | $spans[0] as $spans
    | [ $metas[0][] | select($spans[.id] != null)
        | . + {t: ($spans[.id].min | ts), end: ($spans[.id].max | ts)} ] as $every
    | ($every | map(select(.depth == 1))) as $agents
    | "dispatched \($disp | length) by Agent calls, \($agents | length) agents at depth one, \($every | length - ($agents | length)) deeper",
      (if ($agents | length) == 0 then "no agent at depth one, so no span" else
        (($agents | map({t: .t, d: 1})) + ($agents | map({t: .end, d: -1})) | sort_by(.t, .d)) as $ev
        | (reduce $ev[] as $e ({n: 0, t: null, busy: 0, area: 0, gap: 0};
              (if .t == null then 0 else ($e.t - .t) end) as $dt
              | {n: (.n + $e.d), t: $e.t,
                 busy: (.busy + (if .n > 0 then $dt else 0 end)),
                 area: (.area + .n * $dt),
                 gap: (if .n == 0 and .t != null and $dt > .gap then $dt else .gap end)})) as $sw
        | (($agents | map(.end) | max) - ($agents | map(.t) | min)) as $span
        | "span \($span | hours) h from the first agent'"'"'s start to the last agent'"'"'s end",
          "idle \(if $span > 0 then ((1 - $sw.busy / $span) | pct) else 0 end)% of the span with no agent in flight, \(($span - $sw.busy) | hours) h, largest window \($sw.gap | mins) min",
          "mean concurrency \(if $span > 0 then ($sw.area / $span * 100 | round / 100) else 0 end) agents in flight"
       end),
      ($all | map(select(.isCompactSummary == true) | .timestamp | ts)) as $comp
      | "compactions \($comp | length)",
        ($comp[] | . as $c
          | "  \($c | todate)  \(($c - ([$tt[] | select(. < $c)] | max // $c)) | mins) min since the parent'"'"'s last turn, \((([$disp[] | select(. > $c)] | min // $c) - $c) | mins) min to its next dispatch"),
      (if ($agents | length) > 0 then
        "by agent type                    agents   mean_min   turns_per_agent",
        ($agents | group_by(.type) | sort_by(-length)[]
          | "\(.[0].type | . + " " * (32 - length))\(length | pad(6))\((map(.end - .t) | add) / length | mins | pad(11))\($turns / length * 10 | round / 10 | pad(18))")
       else empty end)
' "$file"
