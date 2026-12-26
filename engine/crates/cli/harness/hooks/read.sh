#!/bin/sh
# The read-time hook. A document can declare that it governs a code path, and
# a session that opens that path hears of the document before it reads a
# line of it.
#
#   PreToolUse  Read   route the one path the read names, and add the pointer
#                      lines as context. It writes no permission decision, so
#                      it never blocks a read.
#
# It passes one path to `headwater route` and gets back the pointers. It is
# silent when nothing governs the path, when the path is outside the
# repository, when the payload names no path, and when there is no binary.
#
# It also records the base revision of the session in this work tree, where no
# earlier moment recorded one (#2715). A session can enter a linked work tree
# after its last prompt, and then no intent hook runs there. The record comes
# before the hook decides whether a document governs the path, and it changes
# nothing that the hook prints.
#
# A read through a shell command (`cat`, `sed -n`) reaches no hook. Copilot
# names the path `tool_input.path`, so this reads that field too.

. "${0%/*}/lib.sh"

input=$(cat)
event=$(hw_field "$input" hook_event_name) || exit 0
[ "$event" = PreToolUse ] || exit 0
path=$(hw_field "$input" tool_input file_path) \
    || path=$(hw_field "$input" tool_input path) \
    || exit 0
[ -n "$path" ] || exit 0

hw_root=$(hw_slash "$(hw_resolve_root "$input")")
session=$(hw_field "$input" session_id) || session=
hw_record_base "$session"
path=$(hw_slash "$path")

case $path in
    "$hw_root"/*) rel=${path#"$hw_root"/} ;;
    /* | [A-Za-z]:/*) exit 0 ;;
    *) rel=$path ;;
esac

pointers=$(hw_governing_pointers "$rel") || exit 0

advisory="Headwater: a document in this corpus declares that it governs \`$rel\`, which you are about to read.

$pointers

Read the ones that bear on your task before you change this file. This is context, and it blocks nothing."
quoted=$(hw_quote "$advisory") || exit 0
printf '{"hookSpecificOutput":{"hookEventName":"PreToolUse","additionalContext":%s}}\n' "$quoted"
exit 0
