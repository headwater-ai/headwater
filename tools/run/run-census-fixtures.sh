#!/bin/sh
# What holds `tools/run/run-census.sh`.
#
# The tool's whole value is that it counts the way the evaluation counts: one
# usage record per `message.id`, a call grouped by what it is for rather than
# by its text. Both are held here against a transcript written by hand whose
# right answer is known: five lines, four turns, because one response is
# written as two lines that carry one usage record, and two `gh pr view` calls
# in one turn that cost one turn and not two. A second transcript of eight
# turns on one model holds the growth line: the context at 10% and at 90% of
# the turns, and the cost of the first quarter against the last, priced by
# token class, with a one-hour cache write and a turn split over two lines
# whose output count grows between them.
#
# Run it from anywhere:
#     sh tools/run/run-census-fixtures.sh
#
# It needs `jq`, exits 3 without it so CI can skip with a warning, and writes
# only under a temporary directory.

set -u

root=$(cd "$(dirname "$0")/../.." && pwd)
tool="$root/tools/run/run-census.sh"

if ! command -v jq >/dev/null 2>&1; then
    echo "no \`jq\` on the path, and the tool under test reads JSON with it." >&2
    exit 3
fi

scratch=$(mktemp -d) || exit 1
trap 'rm -rf "$scratch"' EXIT HUP INT TERM

passed=0
failed=0
pass() { printf 'ok   %s\n' "$1"; passed=$((passed + 1)); }
fail() { printf 'FAIL %s\n  %s\n' "$1" "$2"; failed=$((failed + 1)); }
same() {
    if [ "$2" = "$3" ]; then pass "$1"; else fail "$1" "expected \`$2\`, got \`$3\`"; fi
}

# Turn 1: two lines, one usage record (1000), a Read and a Bash `gh pr view`.
# Turn 2: one line (2000), a second `gh pr view` and a `cargo test`.
# Turn 3: one line (4000), `HEADWATER_BLESS=1 cargo test` behind an assignment.
# Turn 4: one line (8000), the engine by path, and a user line to ignore.
# Turn 5: `cd … && gh pr view`, the compound shape the measured run wrote.
# Turn 6: `set -e; cargo test … | tail`, the other one.
# Turn 7: a `gh pr view` inside an `until` loop, which the verb table files
# under `until` and the mentions table counts as the poll it is.
cat > "$scratch/session.jsonl" <<'EOF'
{"type":"assistant","message":{"id":"m1","usage":{"cache_read_input_tokens":1000},"content":[{"type":"tool_use","name":"Read","input":{"file_path":"x"}}]}}
{"type":"assistant","message":{"id":"m1","usage":{"cache_read_input_tokens":1000},"content":[{"type":"tool_use","name":"Bash","input":{"command":"gh pr view 1 --json mergeable"}}]}}
{"type":"assistant","message":{"id":"m2","usage":{"cache_read_input_tokens":2000},"content":[{"type":"tool_use","name":"Bash","input":{"command":"gh pr view 2"}},{"type":"tool_use","name":"Bash","input":{"command":"cargo test --workspace"}}]}}
{"type":"user","message":{"content":"ignored"}}
{"type":"assistant","message":{"id":"m3","usage":{"cache_read_input_tokens":4000},"content":[{"type":"tool_use","name":"Bash","input":{"command":"HEADWATER_BLESS=1 cargo test -p x > out 2>&1"}}]}}
{"type":"assistant","message":{"id":"m4","usage":{"cache_read_input_tokens":8000},"content":[{"type":"tool_use","name":"Bash","input":{"command":"engine/target/dev-release/headwater check --strict"}},{"type":"text","text":"done"}]}}
{"type":"assistant","message":{"id":"m5","usage":{"cache_read_input_tokens":16000},"content":[{"type":"tool_use","name":"Bash","input":{"command":"cd /home/x/repo && gh pr view 3 --json mergeable -q .mergeable"}}]}}
{"type":"assistant","message":{"id":"m6","usage":{"cache_read_input_tokens":32000},"content":[{"type":"tool_use","name":"Bash","input":{"command":"set -e; cargo test --workspace 2>&1 | tail -3"}}]}}
{"type":"assistant","message":{"id":"m7","usage":{"cache_read_input_tokens":64000},"content":[{"type":"tool_use","name":"Bash","input":{"command":"until [ \"$(gh pr view 4 --json mergeable -q .mergeable)\" != \"UNKNOWN\" ]; do sleep 30; done"}}]}}
EOF

out=$(sh "$tool" "$scratch/session.jsonl" 2>&1); status=$?
same 'the census exits 0' 0 "$status"
same 'turns are counted per message id, not per line' 'turns 7  tool calls 9  cache reads 127000' "$(printf '%s\n' "$out" | head -1)"

# A row of the first table that names the group, or of a named table.
row() { printf '%s\n' "$out" | awk -v g="$1" '/^Bash, by what/ { exit } $1 == g && ($2 == "" || $2 !~ /^[a-z]/) { print; exit } $1" "$2 == g { print; exit }' | tr -s ' '; }
mrow() { printf '%s\n' "$out" | awk -v g="$1" 'on && ($1 == g || $1" "$2 == g) { print; exit } /^Bash, by what/ { on = 1 }' | tr -s ' '; }

same 'gh pr view is found behind a cd, and counted per turn' 'gh pr 3 3 19000 15%' "$(row 'gh pr')"
same 'cargo test behind an assignment, and behind set -e, groups with the bare one' 'cargo test 3 3 38000 29.9%' "$(row 'cargo test')"
same 'the engine named by path groups as headwater' 'headwater check 1 1 8000 6.3%' "$(row 'headwater check')"
same 'a poll inside a loop is filed under the loop by the verb table' 'until 1 1 64000 50.4%' "$(row 'until')"
same 'the by-tool table counts Bash calls' 'Bash 8 7 127000 100%' "$(row 'Bash')"
same '  and the Read' 'Read 1 1 1000 0.8%' "$(row 'Read')"
same 'the mentions table counts the poll inside the loop as a poll' 'gh pr 4 4 83000 65.4%' "$(mrow 'gh pr')"
same '  and the loop as a loop' 'until 1 1 64000 50.4%' "$(mrow 'until')"
same 'no call is grouped under cd or set' 0 "$(printf '%s\n' "$out" | awk '$1 == "cd" || $1 == "set"' | wc -l | tr -d ' ')"
same 'a session with no agent transcripts beside it has no fleet' 'no agent transcripts beside the session file, so no fleet' "$(printf '%s\n' "$out" | tail -1)"

# A heredoc body is data a command writes, not a command it runs. Turn h1
# appends a ledger entry that quotes `for`, `cargo test` and a `gh pr view`
# call inside its body; none of those are mentions the parent made. Turn h2
# runs a real `gh pr view`, so the table still counts what is actually run.
cat > "$scratch/heredoc.jsonl" <<'EOF'
{"type":"assistant","message":{"id":"h1","usage":{"cache_read_input_tokens":1000},"content":[{"type":"tool_use","name":"Bash","input":{"command":"cat >> file.md << 'EOF2'\nfor this cargo test gh pr view is quoted, not run\nEOF2"}}]}}
{"type":"assistant","message":{"id":"h2","usage":{"cache_read_input_tokens":1000},"content":[{"type":"tool_use","name":"Bash","input":{"command":"gh pr view 9"}}]}}
EOF

hout=$(sh "$tool" "$scratch/heredoc.jsonl" 2>&1); status=$?
hrow() { printf '%s\n' "$hout" | awk -v g="$1" '/^Bash, by what/ { exit } $1 == g && ($2 == "" || $2 !~ /^[a-z]/) { print; exit } $1" "$2 == g { print; exit }' | tr -s ' '; }
hmrow() { printf '%s\n' "$hout" | awk -v g="$1" 'on && ($1 == g || $1" "$2 == g) { print; exit } /^Bash, by what/ { on = 1 }' | tr -s ' '; }
same 'the heredoc census exits 0' 0 "$status"
same 'a heredoc body is stripped, so its cat call is the whole verb' 'cat 1 1 1000 50%' "$(hrow cat)"
same 'the real call outside the heredoc still files as its own verb' 'gh pr 1 1 1000 50%' "$(hrow 'gh pr')"
same 'the mentions table does not count a poll word quoted inside the body' 'gh pr 1 1 1000 50%' "$(hmrow 'gh pr')"
same '  the by-tool table counts both calls' 'Bash 2 2 2000 100%' "$(hrow Bash)"

same 'a transcript with no timestamps reports no expiry class, not an error' \
    'expiry-class wake-ups 0  tokens rewritten 0  cost $0.00' \
    "$(printf '%s\n' "$out" | grep '^expiry-class')"
same '  the same holds for a transcript with no cache-creation field at all' \
    'expiry-class wake-ups 0  tokens rewritten 0  cost $0.00' \
    "$(printf '%s\n' "$hout" | grep '^expiry-class')"

# The expiry class. Five turns forty seconds to seven minutes apart. e1 opens
# the cache; e2 rereads it thirty seconds later, well inside the five-minute
# lifetime, so it is not this class even though nothing else about it is
# unusual. e3 arrives six minutes and thirty seconds after e2, past the
# lifetime, and its cache write of 500000 outweighs its cache read of 1000:
# the harness discarded the copy e2 left, and e3 paid to write it again. e4
# rereads it ten seconds later, inside the lifetime once more. e5 arrives
# seven minutes and fifty seconds after e4, past the lifetime again, with the
# same 500000-token rewrite. The two expired turns total 1,000,000 tokens,
# which at $2.50 a million is $2.50.
cat > "$scratch/expiry.jsonl" <<'EOF'
{"type":"assistant","timestamp":"2026-01-01T00:00:00.000Z","message":{"id":"e1","model":"claude-sonnet-5","usage":{"cache_read_input_tokens":0,"cache_creation_input_tokens":50000},"content":[{"type":"tool_use","name":"Bash","input":{"command":"echo start"}}]}}
{"type":"assistant","timestamp":"2026-01-01T00:00:30.000Z","message":{"id":"e2","model":"claude-sonnet-5","usage":{"cache_read_input_tokens":50000,"cache_creation_input_tokens":0},"content":[{"type":"tool_use","name":"Bash","input":{"command":"echo warm"}}]}}
{"type":"assistant","timestamp":"2026-01-01T00:07:00.000Z","message":{"id":"e3","model":"claude-sonnet-5","usage":{"cache_read_input_tokens":1000,"cache_creation_input_tokens":500000},"content":[{"type":"tool_use","name":"Bash","input":{"command":"echo woke"}}]}}
{"type":"assistant","timestamp":"2026-01-01T00:07:10.000Z","message":{"id":"e4","model":"claude-sonnet-5","usage":{"cache_read_input_tokens":501000,"cache_creation_input_tokens":0},"content":[{"type":"tool_use","name":"Bash","input":{"command":"echo warm again"}}]}}
{"type":"assistant","timestamp":"2026-01-01T00:15:00.000Z","message":{"id":"e5","model":"claude-sonnet-5","usage":{"cache_read_input_tokens":2000,"cache_creation_input_tokens":500000},"content":[{"type":"tool_use","name":"Bash","input":{"command":"echo woke again"}}]}}
EOF

eout=$(sh "$tool" "$scratch/expiry.jsonl" 2>&1); status=$?
same 'the expiry census exits 0' 0 "$status"
same 'a rewrite past the cache lifetime is counted, a reread inside it is not' \
    'expiry-class wake-ups 2  tokens rewritten 1000000  cost $2.50' \
    "$(printf '%s\n' "$eout" | grep '^expiry-class')"

# The same five turns on Opus 5.5 price the rewrite at that model's own
# five-minute write rate, $5.00 a million and not Sonnet 5's $2.50, so the
# two expired turns cost $5.00.
sed 's/"claude-sonnet-5"/"claude-opus-5-5"/' "$scratch/expiry.jsonl" > "$scratch/opus-expiry.jsonl"
oout=$(sh "$tool" "$scratch/opus-expiry.jsonl" 2>&1); status=$?
same 'the Opus 5.5 expiry census exits 0' 0 "$status"
same '  and prices the rewrite at the Opus 5.5 write rate' \
    'expiry-class wake-ups 2  tokens rewritten 1000000  cost $5.00' \
    "$(printf '%s\n' "$oout" | grep '^expiry-class')"

# The one-hour lifetime. A parent writes to the one-hour cache, and a gap
# that would expire a subagent's copy leaves its copy warm. p1 opens the
# cache. p2 arrives twenty minutes later and writes 300000 tokens against a
# read of 1000, which is a large new tool result and not an expiry, because
# twenty minutes is inside the parent's lifetime. p3 arrives seventy minutes
# after p2, past the hour, and rewrites 500000 tokens. So one turn is in the
# class, and at the one-hour rate of $4.00 a million it cost $2.00.
cat > "$scratch/hour.jsonl" <<'EOF'
{"type":"assistant","timestamp":"2026-01-01T00:00:00.000Z","message":{"id":"p1","model":"claude-sonnet-5","usage":{"cache_read_input_tokens":0,"cache_creation_input_tokens":50000,"cache_creation":{"ephemeral_5m_input_tokens":0,"ephemeral_1h_input_tokens":50000}},"content":[{"type":"tool_use","name":"Agent","input":{}}]}}
{"type":"assistant","timestamp":"2026-01-01T00:20:00.000Z","message":{"id":"p2","model":"claude-sonnet-5","usage":{"cache_read_input_tokens":1000,"cache_creation_input_tokens":300000,"cache_creation":{"ephemeral_5m_input_tokens":0,"ephemeral_1h_input_tokens":300000}},"content":[{"type":"tool_use","name":"Agent","input":{}}]}}
{"type":"assistant","timestamp":"2026-01-01T01:30:00.000Z","message":{"id":"p3","model":"claude-sonnet-5","usage":{"cache_read_input_tokens":2000,"cache_creation_input_tokens":500000,"cache_creation":{"ephemeral_5m_input_tokens":0,"ephemeral_1h_input_tokens":500000}},"content":[{"type":"tool_use","name":"Agent","input":{}}]}}
EOF

pout=$(sh "$tool" "$scratch/hour.jsonl" 2>&1); status=$?
same 'the one-hour census exits 0' 0 "$status"
same 'a one-hour turn expires past the hour, not past five minutes, at the one-hour rate' \
    'expiry-class wake-ups 1  tokens rewritten 500000  cost $2.00' \
    "$(printf '%s\n' "$pout" | grep '^expiry-class')"

# The fleet. A parent that dispatches a builder at 00:00 and a verifier at
# 00:10, rules at 00:45 with no tool call, compacts at 00:50, dispatches an
# integrator at 01:00, and at 01:10 dispatches a type the harness refuses. The
# builder runs to 00:30 and spawns a depth-two agent of its own; the verifier
# runs to 00:40; the integrator to 01:20. So the span is 80 minutes, 20 of
# them with no agent in flight, and the agent-minutes are 80 over 80, one in
# flight on average. The builder's transcript carries a truncated line, the
# shape the measured run left in one of its files, and it is skipped. Five
# turns over one agent of each type is five turns per agent.
mkdir -p "$scratch/fleet/subagents"
cat > "$scratch/fleet.jsonl" <<'EOF'
{"type":"assistant","timestamp":"2026-01-01T00:00:00.000Z","message":{"id":"f1","usage":{"cache_read_input_tokens":1000},"content":[{"type":"tool_use","id":"tA","name":"Agent","input":{"subagent_type":"hw-build","prompt":"a"}}]}}
{"type":"assistant","timestamp":"2026-01-01T00:10:00.000Z","message":{"id":"f2","usage":{"cache_read_input_tokens":1000},"content":[{"type":"tool_use","id":"tB","name":"Agent","input":{"subagent_type":"hw-verify","prompt":"b"}}]}}
{"type":"assistant","timestamp":"2026-01-01T00:45:00.000Z","message":{"id":"f3","usage":{"cache_read_input_tokens":1000},"content":[{"type":"text","text":"ruling"}]}}
{"type":"user","timestamp":"2026-01-01T00:50:00.000Z","isCompactSummary":true,"message":{"role":"user","content":"summary"}}
{"type":"assistant","timestamp":"2026-01-01T01:00:00.000Z","message":{"id":"f4","usage":{"cache_read_input_tokens":1000},"content":[{"type":"tool_use","id":"tC","name":"Agent","input":{"subagent_type":"hw-integrate","prompt":"c"}}]}}
{"type":"assistant","timestamp":"2026-01-01T01:10:00.000Z","message":{"id":"f5","usage":{"cache_read_input_tokens":1000},"content":[{"type":"tool_use","id":"tD","name":"Agent","input":{"subagent_type":"hw-build","prompt":"d"}}]}}
{"type":"user","timestamp":"2026-01-01T01:10:01.000Z","message":{"role":"user","content":[{"type":"tool_result","tool_use_id":"tD","is_error":true,"content":"Agent type not found."}]},"toolUseResult":"Error: Agent type not found."}
{"type":"queue-operation","operation":"enqueue","content":"<task-notification>\n<task-id>a1</task-id>\n<status>completed</status>\n</task-notification>"}
{"type":"user","origin":{"kind":"task-notification"},"isSidechain":false,"message":{"role":"user","content":"<task-notification>\n<task-id>a1</task-id>\n<status>completed</status>\n</task-notification>"}}
{"type":"user","origin":{"kind":"task-notification"},"isSidechain":false,"message":{"role":"user","content":"<task-notification>\n<task-id>e1</task-id>\n<status>completed</status>\n</task-notification>"}}
{"type":"attachment","attachment":{"type":"queued_command","commandMode":"task-notification","prompt":"<task-notification>\n<task-id>b1</task-id>\n<status>completed</status>\n</task-notification>"}}
{"type":"attachment","attachment":{"type":"queued_command","commandMode":"prompt","prompt":"<task-notification> is the tag a person pasted while the parent was mid-turn"}}
{"type":"user","origin":{"kind":"task-notification"},"isSidechain":true,"message":{"role":"user","content":"<task-notification>\n<task-id>c1</task-id>\n</task-notification>"}}
{"type":"user","origin":{"kind":"task-notification"},"parent_tool_use_id":"tA","message":{"role":"user","content":"<task-notification>\n<task-id>c1</task-id>\n</task-notification>"}}
EOF
printf '%s\n' '{"agentType":"hw-build","description":"a","toolUseId":"tA","spawnDepth":1}' > "$scratch/fleet/subagents/agent-a1.meta.json"
cat > "$scratch/fleet/subagents/agent-a1.jsonl" <<'EOF'
{"type":"user","timestamp":"2026-01-01T00:00:00.000Z","message":{"role":"user","content":"a"}}
{"type":"assistant","timestamp":"2026-01-01T00:12:00.000Z","message":{"id":"a1m1","content":[{"type":"text","text":"working"}]}}
{"type":"assistant","timestamp":"2026-01-01T00:29:00.000Z","message":{"id":"a1m2","content":[{"type":"text","text":"a line the harness cut sho
{"type":"assistant","timestamp":"2026-01-01T00:30:00.000Z","message":{"id":"a1m3","content":[{"type":"text","text":"BRANCH: x"}]}}
EOF
printf '%s\n' '{"agentType":"hw-verify","description":"b","toolUseId":"tB","spawnDepth":1}' > "$scratch/fleet/subagents/agent-b1.meta.json"
cat > "$scratch/fleet/subagents/agent-b1.jsonl" <<'EOF'
{"type":"user","timestamp":"2026-01-01T00:10:00.000Z","message":{"role":"user","content":"b"}}
{"type":"assistant","timestamp":"2026-01-01T00:40:00.000Z","message":{"id":"b1m1","content":[{"type":"text","text":"VERDICT: PASS"}]}}
EOF
printf '%s\n' '{"agentType":"hw-integrate","description":"c","toolUseId":"tC","spawnDepth":1}' > "$scratch/fleet/subagents/agent-c1.meta.json"
cat > "$scratch/fleet/subagents/agent-c1.jsonl" <<'EOF'
{"type":"user","timestamp":"2026-01-01T01:00:00.000Z","message":{"role":"user","content":"c"}}
{"type":"assistant","timestamp":"2026-01-01T01:20:00.000Z","message":{"id":"c1m1","content":[{"type":"text","text":"MERGED: 1"}]}}
EOF
printf '%s\n' '{"agentType":"general-purpose","description":"e","toolUseId":"tE","spawnDepth":2}' > "$scratch/fleet/subagents/agent-e1.meta.json"
cat > "$scratch/fleet/subagents/agent-e1.jsonl" <<'EOF'
{"type":"user","timestamp":"2026-01-01T00:15:00.000Z","message":{"role":"user","content":"e"}}
{"type":"assistant","timestamp":"2026-01-01T00:20:00.000Z","message":{"id":"e1m1","content":[{"type":"text","text":"found"}]}}
EOF

fout=$(sh "$tool" "$scratch/fleet.jsonl" 2>&1); status=$?
same 'the fleet census exits 0' 0 "$status"
same '  timestamps with no cache-creation field are still no expiry class' \
    'expiry-class wake-ups 0  tokens rewritten 0  cost $0.00' \
    "$(printf '%s\n' "$fout" | grep '^expiry-class')"
fleet() { printf '%s\n' "$fout" | awk -v g="$1" 'on && $1 == g { print; exit } /^fleet$/ { on = 1 }' | tr -s ' '; }
same 'agents are counted from the transcripts, a refused dispatch is not one, and depth two is set aside' 'dispatched 4 by Agent calls, 3 agents at depth one, 1 deeper' "$(fleet dispatched)"
same 'the span runs from the first agent to the last' 'span 1.3 h from the first agent'"'"'s start to the last agent'"'"'s end' "$(fleet span)"
same 'the idle share, and the largest window with nothing in flight' 'idle 25% of the span with no agent in flight, 0.3 h, largest window 20 min' "$(fleet idle)"
same 'the mean concurrency is agent-minutes over the span' 'mean concurrency 1 agents in flight' "$(fleet mean)"
same 'one compaction, with the gap on each side of it' ' 2026-01-01T00:50:00Z 5 min since the parent'"'"'s last turn, 10 min to its next dispatch' "$(fleet 2026-01-01T00:50:00Z)"
same 'a truncated line in an agent transcript is skipped, and the builder still spans 30 minutes' 'hw-build 1 30 5' "$(fleet hw-build)"
same '  the integrator row is the parent'"'"'s turns per merge' 'hw-integrate 1 20 5' "$(fleet hw-integrate)"

# The wakes (#1483). The fleet transcript carries one notification of the
# depth-one builder in two shapes, the delivery to the queue and the user turn
# it became, and one user turn for the depth-two agent, so two wakes and one of
# them from below depth one. The verifier's notice landed mid-turn as an
# attachment, so it is stated apart, and a message the person queued mid-turn
# is an attachment of the same type and no notice. Two more user lines carry a notification
# and belong to a subagent, one marked `isSidechain` and one with a
# `parent_tool_use_id`: neither is a turn of the parent.
wake() { printf '%s\n' "$1" | grep -E "^ *$2" | tr -s ' '; }
same 'two wakes, one from depth two, and the enqueue and the two subagent lines are none' \
    'wakes 2 by task notification, 1 of them from an agent below depth one, and 1 notices landed mid-turn and woke nothing' \
    "$(wake "$fout" 'wakes ')"
same '  the wake of the builder takes its type and depth from the meta file' ' woken by hw-build at depth 1: 1' "$(wake "$fout" 'woken by hw-build')"
same '  the wake of a live child is its own line' ' woken by general-purpose at depth 2: 1' "$(wake "$fout" 'woken by general-purpose')"
same '  the notice that landed mid-turn is no woken-by line, and three lines are the whole account' 3 "$(printf '%s\n' "$fout" | grep -c -E '^(wakes |  woken by )')"
same '  the wakes line is the first line of the fleet section' 'wakes' "$(printf '%s\n' "$fout" | awk 'on { print $1; exit } /^fleet$/ { on = 1 }')"

# A transcript from before `origin` existed, with no agent transcripts beside
# it. A user turn whose text opens with the tag is a wake, as a string or as a
# text block. A turn that quotes the tag after other words is none, a tool
# result that holds the tag is none, and a turn whose `origin` names a human
# is none whatever its text. A queued command with no mode is a notice that
# landed mid-turn where its text opens with the tag, and none where it does not.
cat > "$scratch/oldwake.jsonl" <<'EOF'
{"type":"assistant","timestamp":"2026-01-01T00:00:00.000Z","message":{"id":"o1","usage":{"cache_read_input_tokens":1000},"content":[{"type":"text","text":"waiting"}]}}
{"type":"user","message":{"role":"user","content":"<task-notification>\n<task-id>bq7</task-id>\n<status>completed</status>\n</task-notification>"}}
{"type":"user","message":{"role":"user","content":[{"type":"text","text":"<task-notification>\n<task-id>bq8</task-id>\n</task-notification>"}]}}
{"type":"user","message":{"role":"user","content":"what does <task-notification> mean in a transcript"}}
{"type":"user","message":{"role":"user","content":[{"type":"tool_result","tool_use_id":"x","content":"<task-notification>\n<task-id>bq9</task-id>\n</task-notification>"}]}}
{"type":"user","origin":{"kind":"human"},"message":{"role":"user","content":"<task-notification>\n<task-id>bq9</task-id>\n</task-notification>"}}
{"type":"attachment","attachment":{"type":"queued_command","prompt":"<task-notification>\n<task-id>bq6</task-id>\n</task-notification>"}}
{"type":"attachment","attachment":{"type":"queued_command","prompt":"what does <task-notification> mean"}}
EOF
oout=$(sh "$tool" "$scratch/oldwake.jsonl" 2>&1); status=$?
same 'a census of a transcript with wakes and no agent transcripts exits 0' 0 "$status"
same '  a user turn that opens with the tag is a wake where no origin says what it is' \
    'wakes 2 by task notification, 0 of them from an agent below depth one, and 1 notices landed mid-turn and woke nothing' \
    "$(wake "$oout" 'wakes ')"
same '  a task with no meta file is no agent' ' woken by a task that is no agent: 2' "$(wake "$oout" 'woken by')"
same '  and the section still says there is no fleet' 'no agent transcripts beside the session file, so no fleet' "$(printf '%s\n' "$oout" | tail -n 1)"

# No notification at all is a zero count, and the census still exits 0.
same 'a transcript with no notification prints a zero count' \
    'wakes 0 by task notification, 0 of them from an agent below depth one, and 0 notices landed mid-turn and woke nothing' \
    "$(wake "$pout" 'wakes ')"
same '  and no woken-by line' 0 "$(printf '%s\n' "$pout" | grep -c 'woken by')"

# An agent's own transcript is sidechain lines throughout, and it is the
# subject of its own census, so its wake is counted.
cat > "$scratch/agentwake.jsonl" <<'EOF'
{"type":"assistant","isSidechain":true,"timestamp":"2026-01-01T00:00:00.000Z","message":{"id":"s1","usage":{"cache_read_input_tokens":1000},"content":[{"type":"text","text":"waiting"}]}}
{"type":"user","isSidechain":true,"origin":{"kind":"task-notification"},"message":{"role":"user","content":"<task-notification>\n<task-id>bq7</task-id>\n</task-notification>"}}
EOF
aout=$(sh "$tool" "$scratch/agentwake.jsonl" 2>&1)
same 'the wake of an agent is counted in the census of its own transcript' \
    'wakes 1 by task notification, 0 of them from an agent below depth one, and 0 notices landed mid-turn and woke nothing' \
    "$(wake "$aout" 'wakes ')"

# A session with 2,500 agents. Their metas are longer together than one
# argument may be, and the census passed them to `jq` as one argument until
# #1483, so the fleet section ended at `Argument list too long` with status
# 126. The wake of the last agent is still attributed.
mkdir -p "$scratch/many/subagents"
i=0
while [ "$i" -lt 2500 ]; do
    printf '%s\n' '{"agentType":"hw-explore","description":"a search of the tree for one question","toolUseId":"t'"$i"'","spawnDepth":2}' > "$scratch/many/subagents/agent-m$i.meta.json"
    printf '%s\n' '{"type":"assistant","timestamp":"2026-01-01T00:00:00.000Z","message":{"id":"m","content":[]}}' > "$scratch/many/subagents/agent-m$i.jsonl"
    i=$((i + 1))
done
cat > "$scratch/many.jsonl" <<'EOF'
{"type":"assistant","timestamp":"2026-01-01T00:00:00.000Z","message":{"id":"n1","usage":{"cache_read_input_tokens":1000},"content":[{"type":"text","text":"waiting"}]}}
{"type":"user","origin":{"kind":"task-notification"},"message":{"role":"user","content":"<task-notification>\n<task-id>m2499</task-id>\n</task-notification>"}}
EOF
mout=$(sh "$tool" "$scratch/many.jsonl" 2>&1); status=$?
same 'a census of a session with 2,500 agents exits 0' 0 "$status"
same '  and the wake of its last agent has its type and depth' ' woken by hw-explore at depth 2: 1' "$(wake "$mout" 'woken by')"
same '  and the fleet section counts every agent' 'dispatched 0 by Agent calls, 0 agents at depth one, 2500 deeper' "$(printf '%s\n' "$mout" | grep '^dispatched')"

# Seven more readings of the wakes (#1483, the cases of its verify). One
# agent type, `hw-build`, wakes the parent from depth one and from depth two,
# so it has a row for each depth. A maintainer at depth three is below depth
# one too. The builder's second notification has no `origin` and its text is a
# newline and then the tag, which is still a wake. A queued notice on a
# sidechain line belongs to a subagent, so it is no mid-turn notice of the
# parent. The last line of the session file is cut short, as a live session's
# is, and the wakes still print. The census runs with a temporary directory of its
# own, and leaves nothing in it.
mkdir -p "$scratch/deep/subagents" "$scratch/deeptmp"
for meta in 'd1 hw-build 1' 'd2 hw-build 2' 'd3 headwater-maintainer 3'; do
    set -- $meta
    printf '{"agentType":"%s","description":"d","toolUseId":"t%s","spawnDepth":%s}\n' "$2" "$1" "$3" > "$scratch/deep/subagents/agent-$1.meta.json"
    printf '%s\n' '{"type":"assistant","timestamp":"2026-01-01T00:00:00.000Z","message":{"id":"m","content":[]}}' > "$scratch/deep/subagents/agent-$1.jsonl"
done
cat > "$scratch/deep.jsonl" <<'EOF'
{"type":"assistant","timestamp":"2026-01-01T00:00:00.000Z","message":{"id":"d0","usage":{"cache_read_input_tokens":1000},"content":[{"type":"text","text":"waiting"}]}}
{"type":"user","origin":{"kind":"task-notification"},"message":{"role":"user","content":"<task-notification>\n<task-id>d1</task-id>\n</task-notification>"}}
{"type":"user","origin":{"kind":"task-notification"},"message":{"role":"user","content":"<task-notification>\n<task-id>d2</task-id>\n</task-notification>"}}
{"type":"user","origin":{"kind":"task-notification"},"message":{"role":"user","content":"<task-notification>\n<task-id>d3</task-id>\n</task-notification>"}}
{"type":"user","message":{"role":"user","content":"\n<task-notification>\n<task-id>d1</task-id>\n</task-notification>"}}
{"type":"attachment","isSidechain":true,"attachment":{"type":"queued_command","commandMode":"task-notification","prompt":"<task-notification>\n<task-id>d2</task-id>\n</task-notification>"}}
{"type":"user","origin":{"kind":"task-notification"},"message":{"role":"user","content":"<task-notification>\n<task-id>d3</task-id>\n</task-notifica
EOF
# Until run 20261223-0201 the last `jq` of the fleet section stopped on the cut
# line with status 5, and the census lost the row that counts the fleet.
dout=$(TMPDIR="$scratch/deeptmp" sh "$tool" "$scratch/deep.jsonl" 2>/dev/null); status=$?
same 'a session file whose last line is cut short is read to the end, with exit 0 and the row of the fleet' \
    '0|dispatched 0 by Agent calls, 1 agents at depth one, 2 deeper' "$status|$(printf '%s\n' "$dout" | grep '^dispatched')"
same 'a session file whose last line is cut short still prints its wakes: a wake from depth three is below depth one, a newline before the tag is still a wake, and a sidechain notice is none' \
    'wakes 4 by task notification, 2 of them from an agent below depth one, and 0 notices landed mid-turn and woke nothing' \
    "$(wake "$dout" 'wakes ')"
same '  one agent type at two depths has a row for depth one' ' woken by hw-build at depth 1: 2' "$(wake "$dout" 'woken by hw-build at depth 1')"
same '  and a row for depth two' ' woken by hw-build at depth 2: 1' "$(wake "$dout" 'woken by hw-build at depth 2')"
same '  and the agent at depth three has its own' ' woken by headwater-maintainer at depth 3: 1' "$(wake "$dout" 'woken by headwater-maintainer')"
same '  and the census leaves nothing in its temporary directory' 0 "$(ls -A "$scratch/deeptmp" | wc -l | tr -d ' ')"

# Growth: what the last quarter of a transcript's turns cost against its first.
# Eight turns on Sonnet 5, two a quarter, each with a larger context than the
# one before, so the turn at 10% is g1 and the turn at 90% is g8. Rates per
# million tokens: input $2.00, cache read $0.20, five-minute write $2.50,
# one-hour write $4.00, output $10.00.
#   g1  100 in, 100000 written, 1000 out                      $0.2602
#   g2  two lines, one message: 100 in, 100000 read, 20000 written. The first
#       line says 80 out and the second says 2000, because the harness writes
#       the usage record again as the response streams, so the last line is
#       the turn's. $0.0902, where the first line alone would be $0.0710.
#   g7  100 in, 400000 read, 200000 written, 2000 out         $0.6002
#   g8  100 in, 600000 read, 200000 written of which 100000 to the one-hour
#       cache, 5000 out                                       $0.8202
# So the first quarter is $0.3504, the last is $1.4204, and the ratio is 4.05.
# A count per line reads nine turns; a tool that prices the one-hour write at
# the five-minute rate reads a last quarter of $1.27; one that keeps the
# first line of g2 reads a first quarter of $0.33.
cat > "$scratch/growth.jsonl" <<'EOF'
{"type":"assistant","message":{"id":"g1","model":"claude-sonnet-5","usage":{"input_tokens":100,"cache_read_input_tokens":0,"cache_creation_input_tokens":100000,"output_tokens":1000},"content":[{"type":"text","text":"start"}]}}
{"type":"assistant","message":{"id":"g2","model":"claude-sonnet-5","usage":{"input_tokens":100,"cache_read_input_tokens":100000,"cache_creation_input_tokens":20000,"output_tokens":80},"content":[{"type":"text","text":"reading"}]}}
{"type":"assistant","message":{"id":"g2","model":"claude-sonnet-5","usage":{"input_tokens":100,"cache_read_input_tokens":100000,"cache_creation_input_tokens":20000,"output_tokens":2000},"content":[{"type":"tool_use","name":"Read","input":{"file_path":"x"}}]}}
{"type":"assistant","message":{"id":"g3","model":"claude-sonnet-5","usage":{"input_tokens":100,"cache_read_input_tokens":120000,"cache_creation_input_tokens":30000,"output_tokens":1000},"content":[{"type":"text","text":"3"}]}}
{"type":"assistant","message":{"id":"g4","model":"claude-sonnet-5","usage":{"input_tokens":100,"cache_read_input_tokens":150000,"cache_creation_input_tokens":50000,"output_tokens":1000},"content":[{"type":"text","text":"4"}]}}
{"type":"assistant","message":{"id":"g5","model":"claude-sonnet-5","usage":{"input_tokens":100,"cache_read_input_tokens":200000,"cache_creation_input_tokens":100000,"output_tokens":1000},"content":[{"type":"text","text":"5"}]}}
{"type":"assistant","message":{"id":"g6","model":"claude-sonnet-5","usage":{"input_tokens":100,"cache_read_input_tokens":300000,"cache_creation_input_tokens":100000,"output_tokens":1000},"content":[{"type":"text","text":"6"}]}}
{"type":"assistant","message":{"id":"g7","model":"claude-sonnet-5","usage":{"input_tokens":100,"cache_read_input_tokens":400000,"cache_creation_input_tokens":200000,"output_tokens":2000},"content":[{"type":"text","text":"7"}]}}
{"type":"assistant","message":{"id":"g8","model":"claude-sonnet-5","usage":{"input_tokens":100,"cache_read_input_tokens":600000,"cache_creation_input_tokens":200000,"cache_creation":{"ephemeral_5m_input_tokens":100000,"ephemeral_1h_input_tokens":100000},"output_tokens":5000},"content":[{"type":"text","text":"BRANCH: x"}]}}
EOF
gout=$(sh "$tool" "$scratch/growth.jsonl" 2>&1); status=$?
same 'the growth census exits 0' 0 "$status"
same 'growth counts turns per message id, reads the last line of a split turn, and prices both write lifetimes' \
    'growth  turns 8  context at 10% 100100  at 90% 800100  first quarter $0.35  last quarter $1.42  4.1x' \
    "$(printf '%s\n' "$gout" | grep '^growth')"

# Three turns cannot be cut into quarters, and the line says so rather than
# dividing by zero. Their context figures are still given. The file ends on a
# line cut short, the shape an agent stopped mid-write leaves, and the census
# skips it rather than reporting nothing at all.
head -4 "$scratch/growth.jsonl" > "$scratch/short.jsonl"
printf '%s\n' '{"type":"assistant","message":{"id":"g4","model":"claude-sonnet-5","usage":{"input_tok' >> "$scratch/short.jsonl"
sout=$(sh "$tool" "$scratch/short.jsonl" 2>&1); status=$?
same 'a three-turn census exits 0' 0 "$status"
same '  skips a truncated line, and reports too few turns for quarters' \
    'growth  turns 3  context at 10% 100100  at 90% 150100  too few turns for quarters' \
    "$(printf '%s\n' "$sout" | grep '^growth')"

# The context line (#1275): the calls, the mean context per call and the
# largest, one call per `message.id` within its own file. growth.jsonl holds
# 100100, 120100, 150100, 200100, 300100, 400100, 600100 and 800100, which is
# 2670800 over 8, a mean of 333850; g2's two lines are one call. short.jsonl
# reuses the ids g1 to g3 for 370300 over 3, a mean of 123433. Over both
# files that is 3041100 over 11, a mean of 276464: a tool that keyed a call on
# its id alone would fold the three repeated ids together and read 8 calls.
same 'the census prints the context line after growth' \
    'context  transcripts 1  calls 8  mean 333850  max 800100' \
    "$(printf '%s\n' "$gout" | grep '^context')"
cout=$(sh "$tool" --context "$scratch/growth.jsonl" "$scratch/short.jsonl" 2>&1); status=$?
same '--context over two transcripts exits 0 and prints that line alone' \
    '0 context  transcripts 2  calls 11  mean 276464  max 800100' \
    "$status $cout"
sh "$tool" --context "$scratch/missing.jsonl" >/dev/null 2>&1; status=$?
same '  and a missing transcript is refused with exit 2' 2 "$status"

# `--context` counts the parent's calls alone (#1275). `claude -p` with
# stream-json writes the calls of every subagent into the parent's stream,
# each with the `tool_use` id of its dispatch in `parent_tool_use_id`, and a
# parent's own line carries the key as null. An older transcript marks a
# subagent's line `isSidechain: true` in place of that, and the harness writes
# a `<synthetic>` model on a line that was no call to a model. stream.jsonl
# holds two parent calls, 50000 and 70000, a mean of 60000. It also holds two
# subagent calls in the stream's shape at 200000 and 260000, one sidechain
# line at 300000 and one synthetic line at 0. A counter with no filter reads
# 6 calls at a mean of 146667 and a max of 300000.
cat > "$scratch/stream.jsonl" <<'EOF'
{"type":"assistant","parent_tool_use_id":null,"message":{"id":"p1","model":"claude-opus-5","usage":{"input_tokens":0,"cache_read_input_tokens":50000,"cache_creation_input_tokens":0}}}
{"type":"assistant","parent_tool_use_id":"toolu_a","message":{"id":"s1","model":"claude-sonnet-5","usage":{"input_tokens":0,"cache_read_input_tokens":200000,"cache_creation_input_tokens":0}}}
{"type":"assistant","parent_tool_use_id":"toolu_a","message":{"id":"s2","model":"claude-sonnet-5","usage":{"input_tokens":0,"cache_read_input_tokens":260000,"cache_creation_input_tokens":0}}}
{"type":"assistant","isSidechain":true,"message":{"id":"s3","model":"claude-sonnet-5","usage":{"input_tokens":0,"cache_read_input_tokens":300000,"cache_creation_input_tokens":0}}}
{"type":"assistant","parent_tool_use_id":null,"message":{"id":"x1","model":"<synthetic>","usage":{"input_tokens":0,"cache_read_input_tokens":0,"cache_creation_input_tokens":0}}}
{"type":"assistant","parent_tool_use_id":null,"isSidechain":false,"message":{"id":"p2","model":"claude-opus-5","usage":{"input_tokens":0,"cache_read_input_tokens":70000,"cache_creation_input_tokens":0}}}
EOF
cout=$(sh "$tool" --context "$scratch/stream.jsonl" 2>&1); status=$?
same '--context counts the calls of the parent alone, and no subagent, sidechain or synthetic line' \
    '0 context  transcripts 1  calls 2  mean 60000  max 70000' \
    "$status $cout"
# An agent's own transcript is all sidechain lines, and the census of one file
# reads that file as its subject: 3 calls here, 100000, 120000 and 140000. The
# stream's subagent line among them is still no call of this file's agent.
cat > "$scratch/agent.jsonl" <<'EOF'
{"type":"assistant","isSidechain":true,"message":{"id":"a1","model":"claude-sonnet-5","usage":{"input_tokens":0,"cache_read_input_tokens":100000,"cache_creation_input_tokens":0,"output_tokens":1}}}
{"type":"assistant","isSidechain":true,"message":{"id":"a2","model":"claude-sonnet-5","usage":{"input_tokens":0,"cache_read_input_tokens":120000,"cache_creation_input_tokens":0,"output_tokens":1}}}
{"type":"assistant","isSidechain":true,"parent_tool_use_id":"toolu_b","message":{"id":"a3","model":"claude-sonnet-5","usage":{"input_tokens":0,"cache_read_input_tokens":250000,"cache_creation_input_tokens":0,"output_tokens":1}}}
{"type":"assistant","isSidechain":true,"message":{"id":"a4","model":"claude-sonnet-5","usage":{"input_tokens":0,"cache_read_input_tokens":140000,"cache_creation_input_tokens":0,"output_tokens":1}}}
EOF
aout=$(sh "$tool" "$scratch/agent.jsonl" 2>&1)
same 'the census of an agent transcript keeps its sidechain calls in its own context line' \
    'context  transcripts 1  calls 3  mean 120000  max 140000' \
    "$(printf '%s\n' "$aout" | grep '^context')"
cout=$(sh "$tool" --context "$scratch/agent.jsonl" 2>&1)
same '  and --context over it, which reads a parent, counts none of them' \
    'context  transcripts 1  calls 0  mean 0  max 0' "$cout"

# A dated model id is priced at the rate of the model it dates. The harness
# writes Haiku 4.5 as `claude-haiku-4-5-20251001`. Turns g1 to g4 on that id,
# at $1.00 input, $0.10 read, $1.25 write and $5.00 output a million, give a
# first quarter (g1) of $0.1301 and a last quarter (g4) of $0.0826.
head -5 "$scratch/growth.jsonl" | sed 's/"claude-sonnet-5"/"claude-haiku-4-5-20251001"/' > "$scratch/dated.jsonl"
dout=$(sh "$tool" "$scratch/dated.jsonl" 2>&1); status=$?
same 'a dated-model census exits 0' 0 "$status"
same '  and prices the turns at the undated model'"'"'s rate' \
    'growth  turns 4  context at 10% 100100  at 90% 200100  first quarter $0.13  last quarter $0.08  0.6x' \
    "$(printf '%s\n' "$dout" | grep '^growth')"

# Each model that `.claude/agents/` pins has a rate, so no stage of a run
# reads as unpriced.
for m in $(sed -n 's/^model: //p' "$root"/.claude/agents/*.md | sort -u); do
    head -5 "$scratch/growth.jsonl" | sed "s/\"claude-sonnet-5\"/\"$m\"/" > "$scratch/pin.jsonl"
    same "the pinned model $m has a rate" 0 "$(sh "$tool" "$scratch/pin.jsonl" 2>&1 | grep -c '^growth.*unpriced')"
done

# Haiku 5.5 has a second rate card past a prompt of 100,000 tokens. Turns g1 to
# g4 hold 100100 to 200100, so at $0.50 input, $0.05 read, $0.625 write and
# $2.50 output they give a first quarter (g1) of $0.0651 and a last quarter
# (g4) of $0.0413. The first card would give $0.01 for each. The second
# transcript holds g1 four times with a prompt of 99100, each $0.0129 on the
# first card and $0.0644 on the second.
head -5 "$scratch/growth.jsonl" | sed 's/"claude-sonnet-5"/"claude-haiku-5-5"/' > "$scratch/long.jsonl"
same 'a Haiku 5.5 prompt over 100,000 tokens is priced on the second rate card' \
    'growth  turns 4  context at 10% 100100  at 90% 200100  first quarter $0.07  last quarter $0.04  0.6x' \
    "$(sh "$tool" "$scratch/long.jsonl" 2>&1 | grep '^growth')"
for g in g1 g2 g3 g4; do
    head -1 "$scratch/long.jsonl" | sed "s/\"g1\"/\"$g\"/; s/_input_tokens\":100000/_input_tokens\":99000/"
done > "$scratch/under.jsonl"
same '  and a prompt under it on the first' \
    'growth  turns 4  context at 10% 99100  at 90% 99100  first quarter $0.01  last quarter $0.01  1.0x' \
    "$(sh "$tool" "$scratch/under.jsonl" 2>&1 | grep '^growth')"

# A turn with tokens and no rate for its model is not priced as zero. The
# first transcript above names no model at all, and its line gives the turns
# and the context and says what it could not price.
same 'a model with no rate is reported as unpriced, with its context still given' \
    'growth  turns 7  context at 10% 1000  at 90% 64000  unpriced model (none)' \
    "$(printf '%s\n' "$out" | grep '^growth')"

sh "$tool" "$scratch/missing.jsonl" >/dev/null 2>&1; status=$?
same 'a missing file is refused with usage' 2 "$status"

printf '\n%s passed, %s failed\n' "$passed" "$failed"
[ "$failed" -eq 0 ]
