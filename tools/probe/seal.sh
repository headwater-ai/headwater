#!/bin/sh
# Remove every answer key from a probe workspace, in every arm.
#
# A probe's own document states its expectation, a recorded run states what a
# session answered, and a record under `docs/` that names a probe states its
# expected value, a recorded answer or its target. A session that reads any of
# them reads its answer key. The tombstone session of 2026-09-17 did exactly
# that: it listed `docs/probes/` in its copy of this corpus, read its own probe
# file, and then answered (#1229).
#
#     sh tools/probe/seal.sh <workspace> <probe-id>...
#
# It deletes, in place:
#
# - the instrument that `.headwater/probe.yml` declares and `ablate.sh
#   --instrument` prints: the three probe shelves and `.headwater/export.json`,
#   which restates each probe's expectation and target;
# - every document under the workspace's `docs/` whose bytes contain a named
#   probe's identifier or its slug, the file name the probe has on the shelf;
# - every answer key `.headwater/probe.yml` declares for a named probe, as
#   `headwater probe plan --answer-keys <probe>` prints it;
# - for each document it deletes, named or key, the identifier claim under
#   `.headwater/ids/`, and every line anywhere in the workspace that holds
#   the document's identifier as a whole name or its file name `<slug>.md`
#   (#1293). A shelf index, a register or a paragraph that cites the document
#   loses that line and keeps the rest. A JSON fold loses the array element
#   that names it, through `jq`, and still parses. A generic slug, one word
#   or a file name that another file shares such as `README`, removes no
#   line, and the seal prints that it kept them.
#
# - every file outside `docs/` and the instrument that names a probe by its
#   identifier or slug, unless `folds:` in `.headwater/probe.yml` declares it
#   (#1384), as `headwater probe plan --folds` prints it. A fold names a probe by path or title and states no answer: the
#   derived `.headwater/nav.yml`, `.headwater/corpus.json` and
#   `.headwater/capture-cost.jsonl`, the census and graph fixtures under
#   `engine/`, the hand-written overlay and probe declaration, and the route
#   fixtures of the IDE clients. The present arm is meant to test
#   `.headwater/`, so each fold stays as a file, less the lines that name a
#   deleted document. A file that is not a fold states an answer, as
#   `.claude/skills/fixtures.sh` does, and it goes whole.
#
# No probe's `examines` target names a probe, so the documents a probe tests
# survive the seal. `.headwater/probe.yml` records what the seal removes and
# why, and `probe-record.sh` refuses a workspace that still holds the
# instrument (exit 8) or a file that names the probe and is not a fold
# (exit 9). A file that states an answer and names neither the probe, nor a
# declared answer key, nor a document that names the probe, is found by no
# search: `.headwater/probe.yml` states that limit beside `folds:`.
#
# It refuses a workspace inside this checkout (exit 6), the guard `ablate.sh`
# applies for the same reason, and an instrument, a list of answer keys or a
# list of folds that the engine does not read (exit 8). With no built engine
# it refuses and names the build. This script reads no key of the
# declaration itself (#1472, clause 8). It
# stops at exit 3 when a JSON file names a deleted document and no `jq` is on
# the path, or when `jq` cannot read that file. It is idempotent: the slug is read from this checkout's shelf, so a second run
# over a sealed tree finds the same names and nothing left to delete.

set -eu

# `pwd -P` for the reason `ablate.sh` gives: a symlinked workspace must not
# reach this checkout through the prefix check below.
case $0 in
    */*) invoked_from=${0%/*} ;;
    *) invoked_from=. ;;
esac
root=$(cd "$invoked_from/../.." && pwd -P)
# `plan_memo` runs `headwater probe plan` once for each set of inputs where
# the fixtures set `HW_PROBE_PLAN_MEMO`, and as itself otherwise. A copy of
# this script that a fixture puts under a root of its own has no memo beside
# it, and runs each plan as itself.
if [ -f "$root/tools/probe/plan-memo.sh" ]; then
    . "$root/tools/probe/plan-memo.sh"
else
    plan_memo() { "$@"; }
    plan_memo_at() {
        shift
        "$@"
    }
fi

# The answer keys and the folds are the engine's parse of the declaration
# (#1472, clause 8): `headwater probe plan --answer-keys <probe>` and
# `--folds` print each list one path per line. This script parses no YAML, so
# every form the engine accepts seals the same tree here. The engine refuses
# a file whose entry is empty, absolute, or has a `..` or `.` component, and
# each refusal comes before anything is removed. With no built engine the
# script refuses, and it never reads a list it could not read as an empty one.
#
# Run `headwater probe plan` with the arguments given, over the declaration.
# The engine reads `.headwater/probe.yml` under its `--root`: the checkout
# itself when `HW_PROBE_YML` is unset, which needs nothing on `PATH`, and a
# scratch root that holds a copy of the named declaration otherwise, which
# needs `mktemp`, `mkdir`, `cp` and `rm` on `PATH`.
plan_print() {
    plan_engine=$root/engine/target/dev-release/headwater
    [ -x "$plan_engine" ] || plan_engine=$root/engine/target/release/headwater
    [ -x "$plan_engine" ] || {
        echo "seal: no engine under $root/engine/target to read the probe declaration. Build it first: cargo build --profile dev-release -p headwater-cli --manifest-path engine/Cargo.toml --locked" >&2
        return 2
    }
    if [ -z "${HW_PROBE_YML:-}" ]; then
        plan_memo "$plan_engine" probe plan --root "$root" "$@"
        return
    fi
    plan_scratch=$(mktemp -d "${TMPDIR:-/tmp}/headwater-seal-plan.XXXXXX") || return 2
    if ! mkdir -p "$plan_scratch/root/.headwater" ||
        ! cp "$HW_PROBE_YML" "$plan_scratch/root/.headwater/probe.yml"; then
        rm -rf "$plan_scratch"
        return 2
    fi
    plan_status=0
    "$plan_engine" probe plan --root "$plan_scratch/root" "$@" || plan_status=$?
    rm -rf "$plan_scratch"
    return "$plan_status"
}

# The answer keys `.headwater/probe.yml` declares for one probe, one per line
# as `<identifier> <path>`. The declaration and the key's identifier are read
# from this checkout and never from the workspace, which is the tree being
# sealed. A key whose document carries no `id:` is printed with its slug as
# the identifier, so the line removal below still has a name to match. It
# fails when the engine does not read the declaration, and prints nothing.
answer_keys() {
    keys_paths=$(plan_print --answer-keys "$1") || return 8
    [ -n "$keys_paths" ] || return 0
    printf '%s\n' "$keys_paths" | while IFS= read -r path; do
        id=$(sed -n 's/^id: *//p' "$root/$path" 2>/dev/null | head -1)
        if [ -z "$id" ]; then
            id=${path##*/}
            id=${id%.md}
        fi
        printf '%s %s\n' "$id" "$path"
    done
}

# The folds `.headwater/probe.yml` declares, one path per line: the files
# outside `docs/` that name a probe and state no answer, which the seal keeps
# and the guard passes (#1384). A declaration with no `folds` lists none, so
# every file outside `docs/` that names a sealed probe goes. A declaration the
# engine refuses fails, and prints nothing.
folds() {
    plan_print --folds
}

# Every file of a workspace that names a probe by its identifier or its slug,
# less the declared folds, one absolute path per line (#1384). The seal
# removes each one and the guard refuses a workspace that holds one, so the
# two read one list. The slug is the file name the probe has on this
# checkout's shelf. A file under `docs/` is a record about the probe, and a
# file outside it states an answer unless it is a fold. It reads binary files
# too, so a file that `grep -I` would pass over is removed and not kept.
#
#     naming <workspace> <probe-id>
naming() {
    naming_here=$1
    naming_probe=$2
    naming_slug=""
    # `grep` exits 1 on no match and 2 when it cannot read a file. A 2 is a
    # search that did not finish, and its matches are not the whole list, so
    # it fails closed: the seal stops at 8 and the guard refuses with 9.
    naming_status=0
    naming_shelf=$(grep -rlx -- "id: $naming_probe" "$root/docs/probes" 2>/dev/null) || naming_status=$?
    [ "$naming_status" -le 1 ] || return 8
    case "$naming_shelf" in
        *.md)
            naming_slug=${naming_shelf##*/}
            naming_slug=${naming_slug%.md}
            ;;
    esac
    if [ "${seal_candidates_read:-0}" = 1 ]; then
        naming_candidates_of "$naming_probe" "$naming_slug" || return 8
    elif [ -n "$naming_slug" ]; then
        naming_status=0
        naming_files=$(grep -rlF -e "$naming_probe" -e "$naming_slug" -- "$naming_here" 2>/dev/null) || naming_status=$?
    else
        naming_status=0
        naming_files=$(grep -rlF -e "$naming_probe" -- "$naming_here" 2>/dev/null) || naming_status=$?
    fi
    [ "$naming_status" -le 1 ] || return 8
    [ -n "$naming_files" ] || return 0
    if [ "${seal_folds_read:-0}" = 1 ]; then
        naming_folds=$seal_folds
    else
        naming_folds=$(folds) || return 8
    fi
    printf '%s\n' "$naming_files" | HW_SEAL_FOLDS="$naming_folds" HW_SEAL_HERE="$naming_here/" awk '
        BEGIN {
            n = split(ENVIRON["HW_SEAL_FOLDS"], f, "\n")
            for (i = 1; i <= n; i++) if (f[i] != "") fold[f[i]] = 1
            here = ENVIRON["HW_SEAL_HERE"]
        }
        $0 != "" {
            rel = $0
            if (index(rel, here) == 1) rel = substr(rel, length(here) + 1)
            if (rel in fold) next
            print
        }'
}

# The search of `naming`, over the candidates the seal read once for every
# probe it seals: the files of the workspace that name any one of them, in the
# order `grep -r` walks the tree. A file that names one probe is a candidate,
# and the loop below only removes files and lines, so the files of the
# workspace that name a probe are the candidates that are still there and name
# it. The search reads a few files in place of the whole tree for each probe,
# which was a quarter of the time of the fixture suites (#2249). It sets
# `naming_files` and `naming_status` as the search over the tree does.
#
#     naming_candidates_of <probe-id> <slug, or empty>
naming_candidates_of() {
    naming_files=
    naming_status=0
    [ -n "$seal_candidates" ] || return 0
    naming_list=$(printf '%s\n' "$seal_candidates" | while IFS= read -r naming_candidate; do
        if [ -f "$naming_candidate" ]; then
            printf '%s\n' "$naming_candidate"
        fi
    done)
    [ -n "$naming_list" ] || return 0
    naming_ifs=$IFS
    IFS='
'
    set -f
    if [ -n "$2" ]; then
        # shellcheck disable=SC2086
        naming_files=$(grep -lF -e "$1" -e "$2" -- $naming_list 2>/dev/null) || naming_status=$?
    else
        # shellcheck disable=SC2086
        naming_files=$(grep -lF -e "$1" -- $naming_list 2>/dev/null) || naming_status=$?
    fi
    set +f
    IFS=$naming_ifs
    return 0
}

# `--folds` prints the declared folds and touches nothing.
if [ "${1:-}" = --folds ]; then
    folds
    exit $?
fi

# `--naming <workspace> <probe>` prints each file of the workspace that the
# seal would remove for naming the probe, and touches nothing.
# `probe-record.sh` reads it to refuse a workspace that was not sealed.
if [ "${1:-}" = --naming ]; then
    [ -n "${2:-}" ] && [ -n "${3:-}" ] || { echo "usage: sh tools/probe/seal.sh --naming <workspace> <probe-id>" >&2; exit 2; }
    naming_dir=$(cd "$2" 2>/dev/null && pwd -P) || { echo "seal: no workspace directory at $2" >&2; exit 2; }
    naming "$naming_dir" "$3"
    exit $?
fi

# `--keys <probe>` prints the answer keys of one probe and touches nothing.
# `probe-record.sh` reads it to refuse a workspace that still names one. A
# declaration the engine does not read exits 8 and prints no key.
if [ "${1:-}" = --keys ]; then
    [ -n "${2:-}" ] || { echo "usage: sh tools/probe/seal.sh --keys <probe-id>" >&2; exit 2; }
    keys_status=0
    keys_listed=$(answer_keys "$2") || keys_status=$?
    if [ "$keys_status" -ne 0 ]; then
        echo "seal: the answer keys of $2 could not be read from the probe declaration." >&2
        exit 8
    fi
    [ -z "$keys_listed" ] || printf '%s\n' "$keys_listed"
    exit 0
fi

# `--evidence <probe> <record>` checks the oracle record of one session
# (#1875) for an answer key of the probe, and touches nothing. The record is
# the file `tools/probe/probe-transform.sh --oracle-record` writes, one line
# per oracle as `<name>\t<verdict>\t<evidence>`. An oracle's evidence line
# echoes identifiers and paths, and a record that kept an answer key would
# carry the answer out of the sealed session into the result. A line **holds
# a key** when its evidence field contains the key's identifier, its path, or
# `<slug>.md`: the names the seal strips. A generic slug gives no name, as in
# `--named`: one word, or a file name that another tracked file shares. It
# prints one line for each line and key that hit:
#
#     evidence <probe> <oracle> <key identifier>
#
# It reads the answer keys alone and never `leaks:`. A leak string is a string
# whose presence in always-loaded text gives the answer away, and an evidence
# line that names a ruling identifier is the oracle doing its work, so reading
# `leaks:` here would refuse the evidence of a probe that is passing (parent
# ruling on #1875, slice 1). It exits 1 when any line printed, 0 when none
# did, 2 on a usage error or a record it cannot read, and 8 when the engine
# does not read the declaration, as `--keys` does. `tools/probe/campaign.sh`
# runs it on each session's record and keeps no evidence it did not check.
if [ "${1:-}" = --evidence ]; then
    [ -n "${2:-}" ] && [ -n "${3:-}" ] || { echo "usage: sh tools/probe/seal.sh --evidence <probe-id> <oracle-record>" >&2; exit 2; }
    [ -f "$3" ] && [ -r "$3" ] || { echo "seal: no oracle record at $3" >&2; exit 2; }
    evidence_probe=$2
    evidence_status=0
    evidence_keys=$(answer_keys "$evidence_probe") || evidence_status=$?
    if [ "$evidence_status" -ne 0 ]; then
        echo "seal: the answer keys of $evidence_probe could not be read from the probe declaration." >&2
        exit 8
    fi
    [ -n "$evidence_keys" ] || exit 0
    evidence_tab=$(printf '\t')
    # Each key's names, one per line as `<identifier>\t<name>`.
    evidence_names=$(printf '%s\n' "$evidence_keys" | while IFS=' ' read -r key_id key_path; do
        [ -n "$key_id" ] || continue
        printf '%s\t%s\n' "$key_id" "$key_id"
        printf '%s\t%s\n' "$key_id" "$key_path"
        key_slug=${key_path##*/}
        key_slug=${key_slug%.md}
        case $key_slug in
            *-*|*_*)
                key_others=$(git -C "$root" ls-files -- "$key_slug.md" "*/$key_slug.md" 2>/dev/null | awk -v own="$key_path" '$0 != own' | wc -l | tr -d ' ')
                [ "$key_others" -gt 0 ] || printf '%s\t%s.md\n' "$key_id" "$key_slug"
                ;;
        esac
    done)
    evidence_hits=$(HW_SEAL_NAMES="$evidence_names" awk -F "$evidence_tab" -v probe="$evidence_probe" '
        BEGIN {
            n = split(ENVIRON["HW_SEAL_NAMES"], rows, "\n")
            for (i = 1; i <= n; i++) {
                if (rows[i] == "") continue
                split(rows[i], f, "\t")
                m++; key[m] = f[1]; name[m] = f[2]
            }
        }
        {
            delete said
            for (i = 1; i <= m; i++) {
                if (name[i] != "" && index($3, name[i]) && !(key[i] in said)) {
                    said[key[i]] = 1
                    print "evidence " probe " " $1 " " key[i]
                }
            }
        }' "$3")
    [ -n "$evidence_hits" ] || exit 0
    printf '%s\n' "$evidence_hits"
    exit 1
fi

# `--named <probe>` prints each name by which the seal strips a document that
# names the probe, one per line as `<name> <path>`, and touches nothing. The
# seal deletes such a document and every line that names it (#1293), so a
# workspace that still holds one of those lines was not sealed. `probe-record.sh`
# reads this list to refuse that workspace with exit 9 (#1384). Before, the
# guard checked the probe itself and the answer keys, and a register line that
# still linked a deleted document passed it.
#
# It reads this checkout's `docs/`, never the workspace, because the workspace
# is the tree the seal already cut. It passes over the instrument, which the
# seal removes whole. The name is the identifier when the document carries an
# `id:`, and `<slug>.md` when its slug is not generic. That is the two names
# `strip_document` matches. A generic slug gives no name, as in the seal: it is
# one word, or another tracked file outside the instrument has the same name.
if [ "${1:-}" = --named ]; then
    [ -n "${2:-}" ] || { echo "usage: sh tools/probe/seal.sh --named <probe-id>" >&2; exit 2; }
    # The answer reads this checkout and its engine alone, so where the
    # fixtures set `HW_PROBE_PLAN_MEMO` it is kept for each probe, each state
    # of the checkout and each engine (`tools/probe/plan-memo.sh`). The run it
    # keeps has the memo unset. `HW_PROBE_YML` names a declaration outside the
    # checkout, so the answer is never kept while it is set.
    # The guard runs on the smallest `PATH` the fixtures give it, so the kept
    # run is `sh -c` and not `env`, and a host with no `stat` keeps nothing.
    if [ -n "${HW_PROBE_PLAN_MEMO:-}" ] && [ -z "${HW_PROBE_YML:-}" ] && command -v stat > /dev/null 2>&1; then
        named_engines=$(stat -L -c '%n %s %d %i %y %z' "$root/engine/target/dev-release/headwater" \
            "$root/engine/target/release/headwater" 2> /dev/null) || :
        # shellcheck disable=SC2016
        plan_memo_at "$root" sh -c 'HW_PROBE_PLAN_MEMO= exec sh "$0" --named "$1"' \
            "$root/tools/probe/seal.sh" "$2" "$named_engines"
        exit
    fi
    named_probe=$2
    named_instrument=$(sh "$root/tools/probe/ablate.sh" --instrument) || {
        echo "seal: the instrument of the probe declaration could not be read." >&2
        exit 8
    }
    named_slug=""
    named_shelf=$(grep -rlx -- "id: $named_probe" "$root/docs/probes" 2>/dev/null) || named_shelf=""
    case "$named_shelf" in
        *.md)
            named_slug=${named_shelf##*/}
            named_slug=${named_slug%.md}
            ;;
    esac
    if [ -n "$named_slug" ]; then
        named_files=$(grep -rlF -e "$named_probe" -e "$named_slug" -- "$root/docs" 2>/dev/null) || named_files=""
    else
        named_files=$(grep -rlF -e "$named_probe" -- "$root/docs" 2>/dev/null) || named_files=""
    fi
    named_ifs=$IFS
    IFS='
'
    for named_file in $named_files; do
        IFS=$named_ifs
        named_rel=${named_file#"$root"/}
        named_skip=0
        for named_path in $named_instrument; do
            case "$named_rel" in
                "$named_path"|"$named_path"/*) named_skip=1 ;;
            esac
        done
        if [ "$named_skip" = 0 ] && [ -f "$named_file" ]; then
            named_id=$(awk '/^id: */ { sub(/^id: */, ""); print; exit }' "$named_file" 2>/dev/null) || named_id=""
            [ -z "$named_id" ] || printf '%s %s\n' "$named_id" "$named_rel"
            doc_slug=${named_rel##*/}
            doc_slug=${doc_slug%.md}
            case $doc_slug in
                *-*|*_*)
                    # Another tracked file of this name, outside the
                    # instrument, makes the slug generic in the sealed tree.
                    others=0
                    for other in $(git -C "$root" ls-files -- "$doc_slug.md" "*/$doc_slug.md" 2>/dev/null); do
                        [ "$other" != "$named_rel" ] || continue
                        for named_path in $named_instrument; do
                            case "$other" in
                                "$named_path"|"$named_path"/*) other="" ;;
                            esac
                        done
                        [ -z "$other" ] || others=$((others + 1))
                    done
                    [ "$others" -gt 0 ] || printf '%s.md %s\n' "$doc_slug" "$named_rel"
                    ;;
            esac
        fi
        IFS='
'
    done
    IFS=$named_ifs
    exit 0
fi

# `--leak <workspace> <probe>...` prints each leak string of a named probe that the
# text a harness loads into every session states, and touches nothing (#1472).
#
# The seal finds an answer by a name, and the status probe's leak names none:
# the description of the authoring skill states the ruling the probe expects
# and never the probe. So each probe declares its **leak strings** under `leaks:` in
# `.headwater/probe.yml`: the strings whose presence in always-loaded text
# gives the answer away. A leak string is never an `expected:` value, because an
# expected value such as `merge` is a common word that every file holds.
#
# The always-loaded set is the text the harness puts into every session: the
# memory files (`CLAUDE.md`, `.claude/CLAUDE.md`, `CLAUDE.local.md`,
# `AGENTS.md`, `.claude/AGENTS.md`, `.claude/rules/`, and each file they
# import with `@<path>`), the name, `description:` and `when_to_use:` of each
# skill, agent definition and command, the first body line of a skill or a
# command with no description, and, where the workspace declares a project MCP
# server in `.mcp.json`, the description of each tool `headwater mcp` lists.
# `tools/probe/leak.py` reads it, with a YAML parser and never a hand-written
# reader (verify round 3), and its header names each channel and why. One line
# per hit:
#
#     leak <probe> <where> <leak string>      a leak string the declaration does not keep
#     kept <probe> <where> <leak string>      a leak string kept on purpose, under `leaks_kept:`
#     undeclared <probe>                  a probe that declares no leak string
#     harness <probe> <where> <leak string>   with `--scenario`, a hit in a path of the `tooling` list
#     treatment <probe> <where> <leak string> with `--scenario`, the hook naming the record in force
#
# A probe whose `leaks:` entry is `[]` declares that no string states its
# answer, and prints nothing. A missing entry, or one with no value, is
# `undeclared`.
#
# `--leak --config <dir> <workspace> <probe>...` also reads the host level of
# the session: the `CLAUDE.md` and the skills of the configuration directory
# it runs under (#1467). `campaign-dry-run.sh` passes the directory a batch
# gives its sessions, which is empty by construction.
#
# `--leak --scenario <workspace> <probe>...` checks the tree of one scenario of
# the additive campaign (#1774, clause 5), and the two options come in either
# order. It also reads the whole body of each skill, and, where the tree holds
# `.claude/hooks/intent.sh`, the text that hook injects for each probe's task,
# under `<where>` = `hook:<probe>` and read against that probe's strings alone.
# A hit under a path the declaration's `tooling` list names prints as
# `harness` and does not fail the check (#1872). A hit in `hook:<probe>` of a
# probe with the `superseded_target` axis, on a leak string that is the whole
# identifier of a `current` document, prints as `treatment` and does not fail
# either (#1874): the hook pointing at the record in force is what the
# scenario measures. Every other hook hit is a `leak`.
#
# `--leak --bytes <workspace> <probe>...` measures in place of checking, and
# comes in any order with `--config` and `--scenario` (#1776). It prints one
# line per text of the always-loaded set above, `bytes <where> <n>`, with `<n>`
# the raw UTF-8 bytes of that text as the harness hands it over and not its
# whitespace-flattened form. A skill body loads on demand, so it is not counted,
# even with `--scenario`. Where the tree holds `.claude/hooks/intent.sh`, it
# prints `bytes hook:<probe> <n>` for each probe, the text the hook injects for
# that probe's task. The last line is `bytes total <n>`, the sum of the
# always-loaded lines alone, because a session meets one probe's hook text and
# not every probe's. It checks no leak string. It exits 0, 2 on a usage error,
# and 3 when the text cannot be read whole, as the check does.
#
# `<where>` is the path relative to the workspace, `config:<path>`, `mcp:<tool>`, or `hook:<probe>`. A probe
# listed under `leaks_kept:` keeps its leak string on purpose: its own document says it
# measures the leak string, and a campaign reports it on its own line and never in a
# rate of its category. It exits 1 when any `leak` line printed, 0 when none
# did, 2 on a usage error or a declaration that does not read, and 3 when the
# always-loaded text cannot be read whole: no `python3` or no PyYAML to read
# it, an MCP server that no engine lists, or, with `--scenario`, a probe whose
# task this checkout does not hold or a hook that did not run. An `undeclared`
# probe is a probe this check cannot see, and it does not fail the check.
if [ "${1:-}" = --leak ]; then
    [ -n "${2:-}" ] && [ -n "${3:-}" ] || { echo "usage: sh tools/probe/seal.sh --leak [--config <dir>] [--scenario] [--bytes] <workspace> <probe-id>..." >&2; exit 2; }
    command -v python3 >/dev/null 2>&1 || {
        echo "seal: no python3, so the always-loaded text cannot be read and the leak check does not run" >&2
        exit 3
    }
    shift
    exec python3 "$root/tools/probe/leak.py" "$root" "$@"
fi

workspace=${1:-}
[ -n "$workspace" ] && [ "$#" -ge 2 ] || {
    echo "usage: sh tools/probe/seal.sh <workspace> <probe-id>..." >&2
    exit 2
}
shift
here=$(cd "$workspace" 2>/dev/null && pwd -P) || {
    echo "seal: no workspace directory at $workspace" >&2
    exit 2
}
case "$here" in
    "$root"|"$root"/*)
        echo "seal: $here is inside this repository's own checkout." >&2
        echo "seal: a probe workspace is a copy outside it. Use one." >&2
        exit 6
        ;;
esac

# The instrument, read from the checkout's declaration the way the driver's
# guard reads it, so the two can never disagree about a path.
instrument=$(sh "$root/tools/probe/ablate.sh" --instrument) || {
    echo "seal: the instrument of the probe declaration could not be read." >&2
    exit 8
}
removed=0
declared=0
for path in $instrument; do
    declared=$((declared + 1))
    if [ -e "$here/$path" ]; then
        rm -rf "${here:?}/$path"
        removed=$((removed + 1))
    fi
done
echo "seal: removed $removed of $declared instrument paths from $here"

# Remove a deleted document's identifier claim, and every line in the
# workspace that names it, from the files that hold such a line. Most files
# that cite a record are shelf indexes, registers and paragraphs, each one
# line per item, so each file keeps every other line and stays a file. The
# removal also reaches scripts and fixtures, such as the census fixture,
# `probe-record-fixtures.sh` and `campaign-fixtures.sh`, so the workspace
# copy of such a file can no longer run. A session answers from the corpus
# and does not run them.
#
#     strip_document <identifier> <slug>
#
# A line names the document when it holds the identifier as a whole name, or
# the file name `<slug>.md` after a separator. A name that another name
# contains, such as `a-b` inside `a-b-c` or `x-a-b`, does not match the longer
# one. Either argument may be empty. A JSON file is not cut by lines, because
# a record in it spans several: it loses each array element whose own values
# name the document, through `jq`, and still parses (verify round 1 of #1293).
# It sets `stripped` to the number of lines or elements removed.
strip_document() {
    strip_id=$1
    strip_slug=$2
    strip_edge='[^A-Za-z0-9_-]'
    strip_re=""
    if [ -n "$strip_id" ]; then
        for strip_claim in "$here"/.headwater/ids/*/"$strip_id"; do
            if [ -e "$strip_claim" ]; then
                rm -f -- "$strip_claim"
            fi
        done
        strip_re="(^|$strip_edge)$(printf '%s' "$strip_id" | sed 's/[].[\\*^$()+?{}|]/\\&/g')($strip_edge|\$)"
    fi
    if [ -n "$strip_slug" ]; then
        strip_re="${strip_re:+$strip_re|}(^|$strip_edge)$(printf '%s' "$strip_slug" | sed 's/[].[\\*^$()+?{}|]/\\&/g')\\.md"
    fi
    stripped=0
    [ -n "$strip_re" ] || return 0
    strip_naming=$(grep -rlIE -e "$strip_re" -- "$here" 2>/dev/null) || strip_naming=""
    strip_ifs=$IFS
    IFS='
'
    # A path is one name: `set -f` keeps a `*`, `?` or `[` in it from
    # expanding to other files. The body and the code after the loop turn
    # globbing back on, because the claim store is read through a glob.
    set -f
    for strip_file in $strip_naming; do
        set +f
        case $strip_file in
            *.json)
                command -v jq >/dev/null 2>&1 || {
                    echo "seal: $strip_file names a deleted document, and no \`jq\` is on the path to remove it" >&2
                    exit 3
                }
                strip_jq='
                    def names: (type == "string" and test($re)) or ((type == "number" or type == "boolean") and (tostring | test($re)));
                    def own: if type == "object" then any(.[]; names) elif type == "array" then false else names end;
                    def strip: if type == "array" then map(select(own | not) | strip)
                        elif type == "object" then map_values(strip) else . end;'
                jq --arg re "$strip_re" "$strip_jq strip" "$strip_file" > "$strip_file.seal" || exit 3
                stripped=$((stripped + $(jq --arg re "$strip_re" "$strip_jq"' [.. | arrays | .[] | select(own)] | length' "$strip_file")))
                ;;
            *)
                grep -vE -e "$strip_re" -- "$strip_file" > "$strip_file.seal" || true
                stripped=$((stripped + $(grep -cE -e "$strip_re" -- "$strip_file")))
                ;;
        esac
        cat -- "$strip_file.seal" > "$strip_file"
        rm -f -- "$strip_file.seal"
    done
    IFS=$strip_ifs
    set +f
}

# A slug that names a role or a topic rather than one record, so it never
# drives line removal. It is generic when another file in the workspace has
# the same name, as every shelf's README.md and every skill's SKILL.md do,
# because a line that links that name may mean the other file. It is generic
# when it is one word with no `-` or `_`, such as `glossary`, because many
# lines hold such a word for another reason. Call it after the document is
# deleted, so that the count sees only the other files.
generic_slug() {
    case $1 in
        *-*|*_*) ;;
        *) return 0 ;;
    esac
    [ -n "$(find "$here" -name "$1.md" -print 2>/dev/null | head -1)" ]
}

# The folds are read once for the whole loop. `naming` runs in a subshell for
# each probe, so it cannot keep them, and it asked the engine again for each
# one (#2249). A read that fails here is left to `naming`, which reads them
# itself and fails where it did before.
seal_folds_read=0
seal_folds=$(folds 2> /dev/null) && seal_folds_read=1
# The candidates of `naming`: one walk of the workspace for every probe's
# identifier and slug. A walk that does not finish leaves `naming` to walk the
# tree for each probe, as it did before.
seal_candidates_read=0
seal_candidates_status=0
seal_candidates=$(for seal_probe in "$@"; do
    printf '%s\n' "$seal_probe"
    seal_shelf=$(grep -rlx -- "id: $seal_probe" "$root/docs/probes" 2>/dev/null) || seal_shelf=""
    case "$seal_shelf" in
        *.md)
            seal_slug=${seal_shelf##*/}
            printf '%s\n' "${seal_slug%.md}"
            ;;
    esac
done | grep -rlF -f - -- "$here" 2>/dev/null) || seal_candidates_status=$?
if [ "$seal_candidates_status" -le 1 ]; then
    seal_candidates_read=1
fi
for probe in "$@"; do
    slug=""
    shelf_file=$(grep -rlx -- "id: $probe" "$root/docs/probes" 2>/dev/null) || shelf_file=""
    case "$shelf_file" in
        *.md)
            slug=${shelf_file##*/}
            slug=${slug%.md}
            ;;
    esac
    # One search over the workspace, less the folds, split by where each file
    # is: a record under `docs/`, or a file outside it that states an answer.
    naming_all=$(naming "$here" "$probe") || {
        echo "seal: the files that name $probe could not be read: a file of the workspace is unreadable, or the folds of the probe declaration are." >&2
        exit 8
    }
    named=$(printf '%s\n' "$naming_all" | awk -v docs="$here/docs/" 'index($0, docs) == 1')
    outside=$(printf '%s\n' "$naming_all" | awk -v docs="$here/docs/" '$0 != "" && index($0, docs) != 1')
    count=0
    if [ -n "$named" ]; then
        # One path per line. A path holding a newline is split here and the
        # parts are not files, so they are passed over and the guard in
        # `probe-record.sh` still finds the file.
        #
        # Each document is sealed as an answer key is (#1293): its identifier
        # is read from the workspace copy before it goes, then its claim and
        # every line that names it go too. A document with no `id:` is matched
        # by its file name alone, and a generic slug matches nothing.
        old_ifs=$IFS
        IFS='
'
        # A path is one name: `set -f` keeps a `*`, `?` or `[` in it from
        # expanding to other files. The body and the code after the loop turn
        # globbing back on, because the claim store is read through a glob.
        set -f
        for file in $named; do
            set +f
            IFS=$old_ifs
            if [ -f "$file" ]; then
                doc_slug=${file##*/}
                doc_slug=${doc_slug%.md}
                doc_id=$(sed -n 's/^id: *//p' "$file" 2>/dev/null | head -1)
                rm -f -- "$file"
                count=$((count + 1))
                if generic_slug "$doc_slug"; then
                    if [ -n "$doc_id" ]; then
                        strip_document "$doc_id" ""
                        echo "seal: removed the named document $doc_id of $probe, and $stripped lines naming it"
                    fi
                    echo "seal: kept every line naming $doc_slug, a generic slug, after removing ${file#"$here"/}"
                else
                    strip_document "$doc_id" "$doc_slug"
                    echo "seal: removed the named document ${doc_id:-$doc_slug} of $probe, and $stripped lines naming it"
                fi
            fi
            IFS='
'
        done
        IFS=$old_ifs
        set +f
    fi
    echo "seal: removed $count documents under docs/ naming $probe${slug:+ or $slug}"

    # The files outside `docs/` that name the probe and are not folds
    # (#1384). Each states an answer, so each goes whole. It is not a record,
    # so no line elsewhere is stripped for it. The list was read before the
    # line removal above, so a file that the removal cleared of the probe
    # still goes.
    count=0
    old_ifs=$IFS
    IFS='
'
    # A path is one name: `set -f` keeps a `*`, `?` or `[` in it from
    # expanding to other files. The body and the code after the loop turn
    # globbing back on, because the claim store is read through a glob.
    set -f
    for file in $outside; do
        set +f
        IFS=$old_ifs
        if [ -f "$file" ]; then
            rm -f -- "$file"
            count=$((count + 1))
            echo "seal: removed ${file#"$here"/}, which names $probe outside docs/ and is not a declared fold"
        fi
        IFS='
'
    done
    IFS=$old_ifs
    set +f
    echo "seal: removed $count files outside docs/ naming $probe${slug:+ or $slug}"

    # The answer keys of the probe (#980). The key is removed whole, and
    # `strip_document` removes its claim and the lines that name it.
    keys=$(answer_keys "$probe") || {
        echo "seal: the answer keys of $probe could not be read from the probe declaration, so the key cannot be removed." >&2
        exit 8
    }
    old_ifs=$IFS
    IFS='
'
    # A path is one name: `set -f` keeps a `*`, `?` or `[` in it from
    # expanding to other files. The body and the code after the loop turn
    # globbing back on, because the claim store is read through a glob.
    set -f
    for pair in $keys; do
        set +f
        IFS=$old_ifs
        key_id=${pair%% *}
        key_path=${pair#* }
        key_slug=${key_path##*/}
        key_slug=${key_slug%.md}
        rm -f -- "$here/$key_path"
        strip_document "$key_id" "$key_slug"
        echo "seal: removed the answer key $key_id of $probe, and $stripped lines naming it"
        IFS='
'
    done
    IFS=$old_ifs
    set +f
done
