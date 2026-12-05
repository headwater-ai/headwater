# SPDX-License-Identifier: Apache-2.0
#
# `headwater probe plan`, run once for each set of inputs it reads, for the
# fixture suites alone (#2249). `campaign-dry-run.sh`, `additive-dry-run.sh`,
# `campaign.sh`, `probe-record.sh`, `seal.sh` and `ablate.sh` source this file.
# It is not run on its own.
#
#     plan_memo <engine> probe plan --root <dir> <argument>...
#     plan_memo_at <dir> <command> <argument>...
#
# `plan_memo_at` keeps a command that reads the work tree at <dir> and names
# no `--root`, which is `seal.sh --named` (below). Everything said here of
# `plan_memo` holds for it, with <dir> as the root and <command> as the
# engine, and its key also reads the index of <dir>, because that command
# asks `git ls-files` which files are tracked.
#
# Without `HW_PROBE_PLAN_MEMO`, `plan_memo` runs its arguments as a command
# and does nothing else. That is what every batch and every dry run a person
# starts does.
#
# `HW_PROBE_PLAN_MEMO` names a directory, and `tools/probe/campaign-fixtures.sh`
# and `tools/probe/probe-record-fixtures.sh` set it under their own scratch
# directory, which their `trap` removes. Their dry runs and batches asked the
# engine for the same plan, with the same arguments over the same tree, 593
# and 312 times, at 0.13 to 0.28 s each, and that was a sixth of the time of
# each suite (measured 2026-12-05, #2249).
#
# The key is the sha256 of every input the plan reads:
#
# - each argument, with its length, so no two argument lists give one key;
# - the current directory and the `--root` directory, each with `pwd -P`;
# - the content of the whole work tree that holds the root: the tracked files
#   as they are on disk and every untracked file that `.gitignore` does not
#   pass over, as the tree `git write-tree` names for them. The engine walks
#   the whole corpus and reads `.headwater/` (the taxonomy lock, the consumer
#   manifest and `probe.yml`), so the key reads all of it and not `HEAD`;
# - the engine: the sha256 of its content when it is below 1 MiB, which is
#   every stub and wrapper a fixture writes, and otherwise its device, inode,
#   size and the nanosecond times of its last change, so a rebuilt engine
#   misses without hashing 60 MB on every call.
#
# The engine reads no environment variable and no clock for a plan. A root
# outside a git work tree, or with no `--root`, has no key, and the command
# runs as if the memo were unset. The tree is written to an object directory
# under `HW_PROBE_PLAN_MEMO`, so the checkout's own object store gets nothing.
#
# A hit prints the standard output and the standard error the first run
# printed, each on its own stream, and returns its status. A run that printed
# to both streams is not kept and runs again each time, because the order in
# which a caller that joins the two read them is not known. Each run of the
# engine appends one line to `$HW_PROBE_PLAN_MEMO/calls`, which the fixtures
# count.
#
# `probe-record.sh` asks `seal.sh --named` for the names of each probe on
# every recording, 310 times in its fixtures at about 0.1 s each, and the
# answer reads this checkout's `docs/`, `.headwater/probe.yml`, `seal.sh`,
# `ablate.sh` and index alone.

plan_memo_at() {
    pm_at=$1
    shift
    plan_memo "$@"
    pm_status=$?
    pm_at=
    return "$pm_status"
}

plan_memo() {
    if [ -z "${HW_PROBE_PLAN_MEMO:-}" ]; then
        "$@"
        return
    fi
    pm_key=$(plan_memo_key "$@") || pm_key=
    if [ -z "$pm_key" ]; then
        "$@"
        return
    fi
    pm_dir=$HW_PROBE_PLAN_MEMO/$pm_key
    if [ -f "$pm_dir/status" ]; then
        cat "$pm_dir/out"
        cat "$pm_dir/err" >&2
        return "$(cat "$pm_dir/status")"
    fi
    pm_new=$(mktemp -d "$HW_PROBE_PLAN_MEMO/.new.XXXXXX") || {
        "$@"
        return
    }
    printf '%s\n' "$pm_key" >> "$HW_PROBE_PLAN_MEMO/calls"
    pm_status=0
    "$@" > "$pm_new/out" 2> "$pm_new/err" || pm_status=$?
    if [ -s "$pm_new/out" ] && [ -s "$pm_new/err" ]; then
        rm -rf "$pm_new"
        printf '%s\n' "$pm_key" >> "$HW_PROBE_PLAN_MEMO/calls"
        "$@"
        return
    fi
    cat "$pm_new/out"
    cat "$pm_new/err" >&2
    printf '%s\n' "$pm_status" > "$pm_new/status"
    if [ -e "$pm_dir" ] || ! mv "$pm_new" "$pm_dir" 2> /dev/null; then
        rm -rf "$pm_new"
    fi
    return "$pm_status"
}

# The key of one call, or a failure when the call has none.
plan_memo_key() {
    pm_root=${pm_at:-}
    pm_previous=
    if [ -z "$pm_root" ]; then
        for pm_argument in "$@"; do
            [ "$pm_previous" = --root ] && pm_root=$pm_argument
            pm_previous=$pm_argument
        done
    fi
    [ -n "$pm_root" ] || return 1
    pm_root=$(cd "$pm_root" 2> /dev/null && pwd -P) || return 1
    pm_tree=$(plan_memo_tree "$pm_root") || return 1
    [ -n "$pm_tree" ] || return 1
    pm_engine=$1
    case $pm_engine in
        */*) ;;
        *) pm_engine=$(command -v "$pm_engine") || return 1 ;;
    esac
    [ -f "$pm_engine" ] || return 1
    pm_identity=$(stat -L -c '%s %d %i %y %z' "$pm_engine") || return 1
    if [ "${pm_identity%% *}" -lt 1048576 ]; then
        pm_identity=$(sha256sum < "$pm_engine") || return 1
    fi
    pm_here=$(pwd -P) || return 1
    pm_key=$({
        printf 'cwd %s\nroot %s\ntree %s\nengine %s %s\n' "$pm_here" "$pm_root" "$pm_tree" "$pm_engine" "$pm_identity"
        for pm_argument in "$@"; do
            printf '%s:%s\n' "${#pm_argument}" "$pm_argument"
        done
    } | sha256sum) || return 1
    printf '%s\n' "${pm_key%% *}"
}

# The tree `git write-tree` names for the whole work tree that holds <dir>,
# untracked files included, through a copy of its index, so neither the index
# nor the object store of the checkout is written. For `plan_memo_at` it
# prints the tree of the index first, on a line of its own.
plan_memo_tree() {
    pm_paths=$(git -C "$1" rev-parse --path-format=absolute --git-path index --git-path objects 2> /dev/null) || return 1
    pm_index=${pm_paths%%
*}
    pm_objects=${pm_paths#*
}
    [ -n "$pm_index" ] && [ -n "$pm_objects" ] && [ "$pm_index" != "$pm_paths" ] || return 1
    [ -d "$HW_PROBE_PLAN_MEMO/.objects" ] || mkdir -p "$HW_PROBE_PLAN_MEMO/.objects" || return 1
    pm_copy=$(mktemp "$HW_PROBE_PLAN_MEMO/.index.XXXXXX") || return 1
    rm -f "$pm_copy"
    if [ -f "$pm_index" ] && ! cp "$pm_index" "$pm_copy"; then
        rm -f "$pm_copy"
        return 1
    fi
    pm_written=
    pm_index_tree=
    if [ -n "${pm_at:-}" ]; then
        pm_index_tree=$(GIT_INDEX_FILE=$pm_copy GIT_OBJECT_DIRECTORY=$HW_PROBE_PLAN_MEMO/.objects \
            GIT_ALTERNATE_OBJECT_DIRECTORIES=$pm_objects git -C "$1" write-tree 2> /dev/null) || pm_index_tree=
        if [ -z "$pm_index_tree" ]; then
            rm -f "$pm_copy"
            return 1
        fi
    fi
    if GIT_INDEX_FILE=$pm_copy GIT_OBJECT_DIRECTORY=$HW_PROBE_PLAN_MEMO/.objects GIT_ALTERNATE_OBJECT_DIRECTORIES=$pm_objects \
        git -C "$1" add -A > /dev/null 2>&1; then
        pm_written=$(GIT_INDEX_FILE=$pm_copy GIT_OBJECT_DIRECTORY=$HW_PROBE_PLAN_MEMO/.objects \
            GIT_ALTERNATE_OBJECT_DIRECTORIES=$pm_objects git -C "$1" write-tree 2> /dev/null) || pm_written=
    fi
    rm -f "$pm_copy"
    [ -n "$pm_written" ] || return 1
    printf '%s\n' ${pm_index_tree:+"$pm_index_tree"} "$pm_written"
}
