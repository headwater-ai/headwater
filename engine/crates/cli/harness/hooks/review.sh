#!/bin/sh
# The review-time hook: `headwater check --strict`, run at the end of a turn
# and held to the files the session wrote. Registered on `Stop`, which takes
# no matcher.
#
# It reads the paths the touch hook recorded for this session. A session that
# recorded nothing ends its turn with no check, because it could not have
# caused what the tree already fails. Otherwise it runs `headwater check --strict`,
# keeps the findings that fail it on the paths the session wrote, and prints
# them: each error, and each finding that a `posture: blocking` control
# discharges, which fails a strict run at any severity. A finding on a file
# that the session did not write is not this session's to fix, and the hook
# leaves it to the commit and the pull request.
#
# An engine outside the range the corpus asks for fails a strict run with no
# finding, and writes one line about it on standard error (#1600). The hook
# blocks the turn on that line, ahead of any finding, through the same
# channel as a finding, rather than ending the turn with no word (#2318).
#
# What a refusal means: the harness does not let the turn end, and the agent
# reads the findings. Claude Code and Codex block on exit 2 with the report on
# standard error. The Copilot CLI ends the turn on exit 2, and blocks on a
# JSON object with a block and a reason, on standard output at exit 0.
# `COPILOT_CLI` tells the two apart. When the harness ignores the hook, the
# turn ends, and the commit and the pull request still hold the tree.
#
# With no binary there is no check, and the hook prints one line that says
# so, to the person and not to the model, and ends the turn (#2456). At a
# stop, every output that the model reads continues the turn: a block, and
# also Claude Code's `additionalContext`. The guard against a second stop is
# `stop_hook_active`, and only the binary reads it, so a line for the model
# would come back on every stop of the turn it continued. A missing
# interpreter caused that loop once, before these hooks read JSON through the
# binary. Claude Code shows a `systemMessage` to the person, and the Copilot
# CLI shows a `progress` object. The model has already read the line from the write hook,
# on the first edit of any turn that wrote a file, which is the only kind of
# turn this hook checks.
#
# The touch hook runs on the edit tools alone, so a file that a shell command
# wrote is in no record (#2611). So the hook also reads the changed set from
# git, against the base revision that the intent, read or touch hook recorded
# for the session (#2652, #2715), and asks `headwater route` which documents govern each changed path.
# For each governed path whose document is not in the changed set, it prints
# one advisory line with the path and the document. The advisory stops no
# turn. It goes to the person, in the two forms of the no-engine line above,
# because a line for the model would continue the turn. When the check blocks
# the turn, the model reads the block message anyway, so the lines join it.
# A path that only git reports gets the advisory and never the check.
# `hw_review_advisory` in `lib.sh` states the bounds.
#
# A repository that defines `hw_local_review` in `lib.local.sh` replaces the
# check and the advisory below with its own.

. "${0%/*}/lib.sh"

if ! hw_engine >/dev/null; then
    line=$(hw_no_engine_line 'the review at the end of this turn did not run')
    if [ -n "${COPILOT_CLI:-}" ]; then
        printf '{"type":"progress","message":"%s"}\n' "$line"
    else
        printf '{"systemMessage":"%s"}\n' "$line"
    fi
    exit 0
fi

input=$(cat)

# The harness sets this once it has blocked a stop, and a second block of the
# same turn is a loop rather than a gate.
active=$(hw_field "$input" stop_hook_active)
[ "$active" = "true" ] && exit 0

if command -v hw_local_review >/dev/null 2>&1; then
    hw_local_review
    exit $?
fi

session=$(hw_field "$input" session_id) || session=
# With `/`, because `awk -v` below reads a backslash in the path of the
# touched file as an escape, and on Windows the root can be `C:\a` (#1601).
hw_root=$(hw_slash "$(hw_resolve_root "$input")")
touched=
base=
if [ -n "$session" ]; then
    touched=$(hw_touched_file "$session") || touched=
    base=$(hw_base_file "$session") || base=
fi

# The advisory needs no record of the session and no member of the payload,
# so no exit comes before it.
advisory=$(hw_review_advisory "$touched" "$base") || advisory=

# End the turn, with the advisory where there is one. The person reads it.
hw_end_turn() {
    [ -n "$advisory" ] || exit 0
    _quoted=$(hw_quote "$advisory") || exit 0
    if [ -n "${COPILOT_CLI:-}" ]; then
        printf '{"type":"progress","message":%s}\n' "$_quoted"
    else
        printf '{"systemMessage":%s}\n' "$_quoted"
    fi
    exit 0
}

# The check is for a session that recorded a path, and for no other.
[ -n "$touched" ] && [ -s "$touched" ] || hw_end_turn

engine=$(hw_engine) || exit 0
# Standard error goes to a file of its own and never into the report, because
# a line of it between two lines of the report could end a section early.
errors=$(mktemp 2>/dev/null) || errors=
report=$("$engine" check --strict --no-color --root "$hw_root" 2>"${errors:-/dev/null}") && {
    [ -n "$errors" ] && rm -f "$errors"
    hw_end_turn
}
# The line the engine writes when it is outside the range the corpus asks
# for, or without the build label it asks for. The hook matches the engine's words and parses no range itself.
engine_line=
if [ -n "$errors" ]; then
    engine_line=$(grep -F 'this corpus asks for engine' "$errors" 2>/dev/null | head -n 1)
    rm -f "$errors"
fi

# The blocks of the report under a head line `  <path> ✗ error` or
# `  <path>:<line>:<column> ✗ error`, for each path the session wrote. A block
# that the report marks `not reported` does not fail the check, so it is not
# printed.
#
# Then the records of the section `blocks a strict run`, for each path the
# session wrote. A finding whose control is `posture: blocking` fails a strict
# run at any severity, so a run can fail with no error at all, and that
# section is then the one place the reason is written. Its record is a head
# line `  <path>:<line>:<column>` with no severity and a line
# `    <rule> blocked by <control>`. Each record is followed by the block of
# the report at the same place, which carries the message of the finding.
# A column-0 line opens the section or ends it (#2048).
findings=$(printf '%s\n' "$report" | awk -v list="$touched" '
    BEGIN { while ((getline line < list) > 0) wrote[line] = 1 }
    function flush() {
        if (block != "" && !held) {
            if (kind == "error") out = out block
            else if (kind == "blocked") { n++; at[n] = place; record[n] = block }
            else detail[place] = detail[place] block
        }
        block = ""; held = 0; on = 0; kind = ""
    }
    /^blocks a strict run$/ { flush(); blocks = 1; next }
    /^[^ ]/ { flush(); blocks = 0; next }
    /^  [^ ]/ {
        flush()
        place = substr($0, 3)
        if (blocks) kind = "blocked"
        else if ($0 ~ / ✗ error$/) kind = "error"
        else if ($0 ~ / (▲|·) [a-z]+$/) kind = "detail"
        else next
        sub(/ (✗|▲|·) [a-z]+$/, "", place)
        path = place
        sub(/:[0-9]+:[0-9]+$/, "", path)
        if (path in wrote) { on = 1; block = $0 "\n" }
        next
    }
    on && /^    / {
        block = block $0 "\n"
        if ($0 ~ /^    not reported \(/) held = 1
        next
    }
    { flush() }
    END {
        flush()
        printf "%s", out
        if (n > 0) printf "blocks a strict run\n"
        for (i = 1; i <= n; i++) printf "%s%s", record[i], detail[at[i]]
    }')
[ -n "$findings" ] || [ -n "$engine_line" ] || hw_end_turn

message=
if [ -n "$engine_line" ]; then
    message="$engine_line
Headwater: \`headwater check --strict\` fails because this engine is not the one that \`.headwater/taxonomy.yml\` asks for. Run an engine that it asks for, or change its \`engine\` or \`engine_label\` line on purpose."
fi
if [ -n "$findings" ]; then
    [ -n "$message" ] && message="$message

"
    message="${message}Headwater: \`headwater check --strict\` reports an error, or a finding a blocking control discharges, on a file this session wrote. Fix it before the turn ends.

$findings"
fi
if [ -n "$advisory" ]; then
    message="$message

$advisory"
fi

if [ -n "${COPILOT_CLI:-}" ]; then
    quoted=$(hw_quote "$message") || exit 0
    printf '{"decision":"block","reason":%s}\n' "$quoted"
    exit 0
fi

printf '%s\n' "$message" >&2
exit 2
