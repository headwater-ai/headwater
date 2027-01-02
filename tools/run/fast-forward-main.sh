#!/bin/sh
# Bring the main checkout to origin/main, by a fast-forward and nothing else,
# and then rebuild its engine when that is older than the sources. The one copy
# of the move that a build-order run makes (#1997).
#
#     sh tools/run/fast-forward-main.sh <dir>
#
# <dir> is any directory of a repository: a main checkout or one of its
# worktrees. The main checkout is the directory whose `.git` is <dir>'s
# common dir, as in `tools/run/stale-main.sh`, and its working tree is where
# the harness reads the agent definitions a run dispatches. Its absolute
# `core.hooksPath` also points there, so a stale one runs stale hooks under
# every worktree.
#
# It prints one line for the move on standard output, and its exit status names
# the state, so that a caller can say what to do without parsing the line:
#
#     0  FAST-FORWARD: main at <short>
#     3  FAST-FORWARD: skipped, <dir> is not a worktree of a main checkout, nor a main checkout
#     4  FAST-FORWARD: skipped, <main> is on `<branch>`, not main      (or `a detached HEAD`)
#     5  FAST-FORWARD: skipped, <main> is not clean
#     6  FAST-FORWARD: skipped, fetch from origin failed      (or `stopped after <n> s with no answer`)
#     7  FAST-FORWARD: skipped, <main> does not fast-forward to origin/main
#
# It moves the checkout only when it is on `main` and clean and the fetch
# succeeds, and only by `merge --ff-only origin/main`. It never rebases,
# resets or stashes, so a checkout it refuses is where it was. The fetch is
# bounded, because SSH to github.com can hang with no error (#2443), and a host
# with no `timeout` fetches with no bound. `HW_FETCH_TIMEOUT` is the bound in
# seconds, 120 by default, as in `tools/run/pre-pr.sh`.
#
# At exit 0 it prints a second line when the engine of the main checkout was
# older than the sources, and the status stays 0 because the checkout moved:
#
#     ENGINE: rebuilt at <version>
#     ENGINE: not rebuilt, <reason>. Run: <command>
#
# The hooks count an engine older than the workspace version as no engine, so a
# release left every session with no check until a person ran the build. The
# stop hook of #2889 has the model run it, and that hook exempts the parent of a
# run, which is the session that moves the checkout (owner, 2027-01-02).
# `hw_engine` of `.claude/hooks/lib.local.sh` is the one test of an old engine.
# It also runs when the checkout was level already, so the next call repairs a
# build that failed. A checkout with no built engine gets none. The build runs
# `tools/hw-cargo` of the main checkout, and `HW_ENGINE_BUILD_TIMEOUT` bounds it
# in seconds, 420 by default, so that with the fetch it ends inside the ten
# minutes of one tool call. `HW_FF_ENGINE=0` turns the rebuild off.
#
# `tools/run/supervise.sh` calls it before each session, and prints its lines
# whatever the status. `tools/run/run-dir.sh start` calls it when stale-main.sh
# says the checkout is behind, prints the lines on a move, and turns every
# other status into one `STALE:` line that names the state and the command
# the owner runs. The parent of a run calls it after a merge, under the limits
# that the `hw-run-parent` skill states. `tools/run/supervise-fixtures.sh` and
# `tools/run/run-dir-fixtures.sh` hold it.

set -u

# Rebuild the engine of $main when it is older than the sources there.
rebuild_engine() {
    [ "${HW_FF_ENGINE:-1}" != 0 ] || return 0
    hw_hooks=$(cd "$(dirname "$0")/../../.claude/hooks" 2>/dev/null && pwd) || return 0
    [ -r "$hw_hooks/lib.local.sh" ] || return 0
    hw_root=$main
    hw_engine_pin=
    . "$hw_hooks/lib.local.sh"
    # In this shell and not in `$(...)`, because the call sets `hw_stale_engine`.
    hw_engine >/dev/null 2>&1
    [ -n "${hw_stale_engine:-}" ] || return 0
    limit=${HW_ENGINE_BUILD_TIMEOUT:-420}
    set -- sh "$main/tools/hw-cargo" build --profile dev-release -p headwater-cli --manifest-path "$main/engine/Cargo.toml" --locked
    again=$*
    command -v timeout > /dev/null 2>&1 && set -- timeout "$limit" "$@"
    # The output of cargo goes to standard error, so that the two lines are the
    # whole of standard output.
    "$@" >&2
    case $? in
        0) ;;
        124) echo "ENGINE: not rebuilt, the build stopped after $limit s. Run: $again"; return 0 ;;
        *) echo "ENGINE: not rebuilt, the build failed. Run: $again"; return 0 ;;
    esac
    # Read the binary again: a build that exits 0 can leave the old one there.
    if hw_engine >/dev/null 2>&1; then
        echo "ENGINE: rebuilt at $("$engine" --version 2>/dev/null | awk 'NR == 1 { print $NF }')"
    else
        echo "ENGINE: not rebuilt, the build passed and the old engine is still there. Run: $again"
    fi
}

[ $# -eq 1 ] || { echo "usage: sh tools/run/fast-forward-main.sh <dir>" >&2; exit 2; }

common=$(git -C "$1" rev-parse --path-format=absolute --git-common-dir 2>/dev/null)
main=${common%/.git}
if [ -z "$common" ] || [ "$main" = "$common" ] || [ ! -d "$main" ]; then
    echo "FAST-FORWARD: skipped, $1 is not a worktree of a main checkout, nor a main checkout"
    exit 3
fi
branch=$(git -C "$main" symbolic-ref --short -q HEAD)
if [ "$branch" != main ]; then
    echo "FAST-FORWARD: skipped, $main is on \`${branch:-a detached HEAD}\`, not main"
    exit 4
fi
if [ -n "$(git -C "$main" status --porcelain 2>/dev/null)" ]; then
    echo "FAST-FORWARD: skipped, $main is not clean"
    exit 5
fi
bound=${HW_FETCH_TIMEOUT:-120}
set -- git -C "$main" fetch -q origin
command -v timeout > /dev/null 2>&1 && set -- timeout "$bound" "$@"
"$@" 2>/dev/null
case $? in
    0) ;;
    124) echo "FAST-FORWARD: skipped, fetch from origin stopped after $bound s with no answer"; exit 6 ;;
    *) echo "FAST-FORWARD: skipped, fetch from origin failed"; exit 6 ;;
esac
if git -C "$main" merge -q --ff-only origin/main >/dev/null 2>&1; then
    echo "FAST-FORWARD: main at $(git -C "$main" rev-parse --short HEAD)"
    rebuild_engine
    exit 0
fi
echo "FAST-FORWARD: skipped, $main does not fast-forward to origin/main"
exit 7
