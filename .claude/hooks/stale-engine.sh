#!/bin/sh
# The stale-engine hook.
#
#   Stop   An engine older than the sources is no engine (`hw_engine` in
#          `lib.local.sh`), so no hook of the session checks anything. The
#          review hook says so in a `systemMessage`, which the person reads and
#          the model does not. This one stops the turn once and hands the model
#          the line, with the build command, so that the model rebuilds.
#
# The review hook tells the person alone because a line for the model at a stop
# continues the turn, and with no engine nothing can read `stop_hook_active`,
# the guard against a second block. A stale engine is still a binary that reads
# JSON. So this hook asks that binary, and it blocks only on a `false` that it
# read. A missing engine, a payload that does not parse and an absent member
# each end the turn.
#
# Two ways past it:
#
# - `HEADWATER_SKIP_STALE_ENGINE` with any value turns it off. Export it in the
#   shell, or set it under `env` in `.claude/settings.local.json`, which git
#   ignores. The line of the review hook to the person stays.
# - A parent session of a build-order run is exempt, as it is from the review
#   gate, because it owns no checkout.
#
# The command names the manifest by its full path. The hooks run the engine of
# the project directory, and a session in a worktree that built from a relative
# path would build the engine of the worktree and leave this one stale.

[ -z "${HEADWATER_SKIP_STALE_ENGINE:-}" ] || exit 0

hw_hooks=$(cd "$(dirname "$0")" 2>/dev/null && pwd) || exit 0
hw_root=${HEADWATER_HOOK_ROOT:-${CLAUDE_PROJECT_DIR:-.}}
[ -r "$hw_hooks/lib.local.sh" ] || exit 0
. "$hw_hooks/lib.local.sh"

# In this shell and not in `$(...)`, because the call sets `hw_stale_engine`.
hw_engine >/dev/null 2>&1
[ -n "${hw_stale_engine:-}" ] || exit 0
stale=$(hw_resolve_engine_bin "$hw_root") || exit 0

input=$(cat)
member() { printf '%s' "$input" | "$stale" json field "$1" 2>/dev/null; }

[ "$(member stop_hook_active)" = false ] || exit 0

session=$(member session_id)
common=$(git -C "$hw_root" rev-parse --path-format=absolute --git-common-dir 2>/dev/null)
if [ -n "$session" ] && [ -n "$common" ]; then
    for marker in "$common"/headwater-run/*/parent.session; do
        [ -f "$marker" ] || continue
        while IFS= read -r prefix || [ -n "$prefix" ]; do
            [ -n "$prefix" ] || continue
            case $session in "$prefix"*) exit 0 ;; esac
        done < "$marker"
    done
fi

line="Headwater: $hw_stale_engine, so the hooks of this session check nothing. Rebuild it, then end the turn: cargo build --profile dev-release -p headwater-cli --manifest-path '$hw_root/engine/Cargo.toml' --locked. If the build fails, report that and stop. A person who does not want this stop sets HEADWATER_SKIP_STALE_ENGINE=1."

# Copilot logs an exit 2 and ends the turn, and its block is an object on
# standard output. A path that JSON would have to escape gets no block there.
if [ -n "${COPILOT_CLI:-}" ]; then
    case $line in *[\"\\]*) exit 0 ;; esac
    printf '{"decision":"block","reason":"%s"}\n' "$line"
    exit 0
fi
printf '%s\n' "$line" >&2
exit 2
