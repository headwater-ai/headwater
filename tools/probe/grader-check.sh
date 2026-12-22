#!/bin/sh
# SPDX-License-Identifier: Apache-2.0
#
# The check that the graders grade and the recorder confines, before a paid
# session starts.
#
#     sh tools/probe/grader-check.sh [--engine <binary>]
#     sh tools/probe/grader-check.sh --notice
#
# The owner ruled on 2026-12-22 that the grader tests are useful only when
# the grader runs, so they are tied to a paid run and run nowhere else, and
# on the same day extended the ruling to the other two long probe suites.
# The four, which this file calls the probe suites, are:
#
# - `tools/probe/oracle-fixtures.sh`, which holds each oracle script to a
#   tree it must pass and a tree it must fail.
# - `tools/probe/probe-oracle-fixtures.sh`, which holds the oracle of each
#   probe the same way.
# - `tools/probe/probe-record-fixtures.sh`, which holds what a recorder keeps
#   and that it confines every session.
# - `tools/probe/campaign-fixtures.sh`, which holds the trees, the leak check
#   and the dry runs of a campaign.
#
# CI runs none of them, and `tools/run/pre-pr.sh` runs one only by name.
#
# **The risk this accepts.** The suites read a copy of the whole checkout
# with the built engine, so a change to `engine/`, `docs/` or `tools/probe/`
# can break a grader, the recorder or its confinement, and nothing shows it
# until the next paid run. That run then stops here, before it spends.
#
# Two scripts call it, and every paid session passes both or the second:
#
# - `tools/probe/campaign.sh`, once for an invocation, before its first job.
#   `campaign-drive.sh` and `try.sh` start sessions through it alone.
# - `tools/probe/probe-record.sh`, before each session, so a session that a
#   person starts by hand has the check too.
#
# Each refuses with its own exit 15 when this script exits with anything but
# 0. A dry run spends nothing, so it does not run the suites, and `--notice`
# prints the sentence with which it says that the paid run will.
#
# ## A recorded pass
#
# A pass is recorded in `headwater-grader-check/` under the git directory
# that the worktrees of this repository share, and an exact match is reused,
# so a resumed run and each session of a batch do not wait again. The key is:
#
# - the commit, which holds the graders, the probes, the recorder, the
#   transform, the confinement and every document
# - every untracked file that git does not ignore
# - the digest of the engine binary
# - the versions of the tools the suites call, the digest of `bwrap`, the
#   kernel, and its setting for unprivileged user namespaces
#
# The harness is in no key, because every session of the suites runs a stub.
# A path is in no key either, so a pass in one worktree serves another that
# holds the same content. Any doubt means that the suites run: a record that
# does not match its key byte for byte is no pass. A run whose key moved
# while the suites ran records nothing and refuses.
#
# The four suites run at the same time, and one caller at a time runs them. A
# caller that waited for a run that failed on its own key refuses with it, so
# a batch of parallel sessions does not repeat a failure.
#
# ## When it refuses
#
# - A suite exits nonzero, or it exits 0 and its last line is not its verdict
#   over at least one case.
# - A recorder suite prints a line that says a case did not run. Those cases
#   hold the confinement, and a case that is skipped holds nothing.
# - A tool or the engine is missing, or `bwrap` cannot make a namespace with
#   no network. It asks `bwrap` on every call, a recorded pass included.
# - A tracked file has an uncommitted change, or git was told not to compare
#   one. The batch cases of the recorder suites need a clean checkout.
# - `--engine` names a binary whose content is not that of the engine the
#   suites run, or the two profiles under `engine/target` differ, because the
#   suites do not all choose between them the same way.
#
# ## The seam for the fixtures
#
# `HW_GRADER_STUB=<dir>` runs the four suites from `<dir>` in place of the
# real ones, keeps the records in `<dir>/records`, and accepts an uncommitted
# change and any engine. It is refused unless the `claude` on the path is a
# script that opens with `#!/bin/sh`, as each stub harness of the fixtures
# does and no installed harness does, so it opens no paid session.
# `tools/probe/grader-check-fixtures.sh` holds each sentence above.
#
# Exit 0 when the four suites passed on this exact checkout, engine and host,
# now or on record. Exit 2 on a usage error, and 15 on every refusal.

set -u

suites='oracle-fixtures probe-oracle-fixtures probe-record-fixtures campaign-fixtures'

if [ "${1:-}" = --notice ]; then
    echo "grader-check: this run spends nothing, so it does not run the four probe suites. The paid run runs oracle-fixtures.sh, probe-oracle-fixtures.sh, probe-record-fixtures.sh and campaign-fixtures.sh of tools/probe before its first session, or reuses their recorded pass on the same checkout, engine and host, and starts no session when one fails or cannot run."
    exit 0
fi
paid_engine=
while [ $# -gt 0 ]; do
    case $1 in
        --engine)
            [ $# -ge 2 ] || { echo "usage: grader-check.sh [--engine <binary>] | --notice" >&2; exit 2; }
            paid_engine=$2
            shift 2
            ;;
        *) echo "usage: grader-check.sh [--engine <binary>] | --notice" >&2; exit 2 ;;
    esac
done

refuse() {
    echo "grader-check: $1 No session may start." >&2
    exit 15
}

for tool in git jq tar awk sed comm cut sort python3 sha256sum flock date uname bwrap; do
    command -v "$tool" >/dev/null 2>&1 || refuse "\`$tool\` is not on the path, so the probe suites cannot run."
done
python3 -c 'import yaml' 2>/dev/null || refuse "\`python3\` has no PyYAML, so the probe suites cannot run."
bwrap --unshare-user --unshare-net --ro-bind / / true 2>/dev/null ||
    refuse "\`bwrap\` cannot make a namespace with no network on this host, so no case can hold the confinement of a session."
root=$(cd "$(dirname "$0")/../.." && pwd -P) || refuse "the checkout cannot be read."

at=$root/tools/probe
if [ -n "${HW_GRADER_STUB:-}" ]; then
    first=
    harness=$(command -v claude 2>/dev/null) && IFS= read -r first < "$harness" 2>/dev/null
    [ "$first" = '#!/bin/sh' ] || refuse "HW_GRADER_STUB is set, and the \`claude\` on the path is no stub of a fixture."
    at=$HW_GRADER_STUB
    store=$HW_GRADER_STUB/records
else
    common=$(git -C "$root" rev-parse --path-format=absolute --git-common-dir 2>/dev/null) && [ -d "$common" ] ||
        refuse "$root is no git checkout, so the suites have no tree to copy."
    # An entry marked assume-unchanged or skip-worktree hides a change.
    entries=$(git -C "$root" ls-files -v 2>/dev/null) || refuse "git cannot list the files of $root."
    ! printf '%s\n' "$entries" | grep -q '^[a-zS] ' ||
        refuse "git was told not to compare a file of $root (\`git ls-files -v\`), so a change to it would not show."
    changed=$(git -C "$root" status --porcelain --untracked-files=no 2>/dev/null) || refuse "git cannot compare the files of $root."
    [ -z "$changed" ] || refuse "a tracked file of $root has an uncommitted change, and the batch cases need a clean checkout. Commit it first."
    store=$common/headwater-grader-check
fi
for suite in $suites; do
    [ -f "$at/$suite.sh" ] || refuse "there is no $at/$suite.sh."
done

# The engine the suites run, by the rule that both suites state.
engine=$root/engine/target/dev-release/headwater
[ -x "$engine" ] || engine=$root/engine/target/release/headwater
[ -x "$engine" ] || refuse "no engine is built under $root/engine/target, and the probe suites run it."
engine_digest=$(sha256sum < "$engine") || refuse "$engine cannot be read."
if [ -z "${HW_GRADER_STUB:-}" ]; then
    # The recorder suites run the newer of the two profiles.
    . "$root/tools/repo/resolve-engine.sh" || refuse "$root/tools/repo/resolve-engine.sh cannot be read."
    newer=$(hw_resolve_engine_bin "$root") && newer_digest=$(sha256sum < "$newer") || refuse "$root/engine/target cannot be read."
    [ "$newer_digest" = "$engine_digest" ] ||
        refuse "$newer is newer than $engine and another binary, so the suites would not all run one engine. Remove the one you do not use."
fi
if [ -n "$paid_engine" ] && [ -z "${HW_GRADER_STUB:-}" ]; then
    paid_digest=$(sha256sum < "$paid_engine") || refuse "$paid_engine cannot be read."
    [ "$paid_digest" = "$engine_digest" ] ||
        refuse "the paid run uses $paid_engine, and the probe suites run $engine, which is another binary."
fi

mkdir -p "$store/passed" "$store/failed" "$store/last" || refuse "no record can be kept in $store."
scratch=$(mktemp -d "${TMPDIR:-/tmp}/grader-check.XXXXXX") || refuse "no scratch directory can be made."
pids=
trap '[ -z "$pids" ] || kill $pids 2>/dev/null; rm -rf "$scratch"' EXIT
trap 'exit 130' INT
trap 'exit 143' TERM HUP

# key <file>: what the suites read, one line for each part. It fails when a
# part cannot be read, and the caller then has no key.
key() {
    key_commit=$(git -C "$root" rev-parse --verify HEAD 2>/dev/null) || return 1
    git -C "$root" diff --binary --no-ext-diff --no-textconv HEAD > "$scratch/changes" 2>/dev/null || return 1
    git -C "$root" ls-files -o --exclude-standard -z > "$scratch/untracked" 2>/dev/null || return 1
    if [ -s "$scratch/untracked" ]; then
        (cd "$root" && xargs -0 sha256sum -- < "$scratch/untracked") >> "$scratch/changes" 2>/dev/null || return 1
    fi
    key_changes=$(sha256sum < "$scratch/changes") || return 1
    key_engine=$(sha256sum < "$engine") || return 1
    key_bwrap=$(sha256sum < "$(command -v bwrap)") || return 1
    {
        echo "grader-check 2"
        echo "commit ${key_commit}"
        echo "changes ${key_changes%% *}"
        echo "engine ${key_engine%% *}"
        for suite in $suites; do
            key_suite=$(sha256sum < "$at/$suite.sh") || return 1
            echo "suite $suite ${key_suite%% *}"
        done
        echo "tools $(git --version), $(jq --version), $(python3 --version 2>&1), PyYAML $(python3 -c 'import yaml; print(yaml.__version__)')"
        echo "confinement ${key_bwrap%% *}, kernel $(uname -sr), userns $(cat /proc/sys/user/max_user_namespaces /proc/sys/kernel/apparmor_restrict_unprivileged_userns 2>/dev/null | tr '\n' ' ')"
    } > "$1"
}

# recorded: 0 when a pass is on record for exactly the key in `$scratch/key`.
recorded() {
    [ -f "$store/passed/$name" ] || return 1
    sed '$d' "$store/passed/$name" | cmp -s - "$scratch/key" || return 1
    when=$(sed -n '$s/^passed //p' "$store/passed/$name")
    [ -n "$when" ] || return 1
    echo "grader-check: the four probe suites passed on this exact checkout, engine and host at $when, so they do not run again." >&2
}

key "$scratch/key" || refuse "what the suites read cannot be stated in full, so no pass could be tied to it."
name=$(sha256sum < "$scratch/key")
name=${name%% *}
recorded && exit 0

: > "$scratch/waiting"
exec 8> "$store/lock" || refuse "no lock can be taken in $store."
flock 8 || refuse "no lock can be taken in $store."
# Another caller may have run them while this one waited.
recorded && exit 0
if [ "$store/failed/$name" -nt "$scratch/waiting" ]; then
    refuse "the probe suites failed on this checkout and engine while this caller waited for them ($store/last/)."
fi

echo "grader-check: running the four probe suites of $at before any session is paid for. This can take half an hour, and their output is under $store/last." >&2
# The suites test this checkout and nothing that a paid run set for its own
# sessions, a credential included.
for variable in $(env | sed -n 's/^\(\(HW\|HEADWATER\|CLAUDE\|ANTHROPIC\)_[A-Za-z0-9_]*\)=.*/\1/p') CARGO_TARGET_DIR; do
    unset "$variable"
done
# verdict_of <suite>: the shape of the last line of a suite that passed.
verdict_of() {
    case $1 in
        oracle-fixtures | probe-oracle-fixtures) echo "$1: all [1-9][0-9]* cases hold\\." ;;
        *) echo '[1-9][0-9]* passed, 0 failed' ;;
    esac
}
started=$(date +%s)
for suite in $suites; do
    rm -f "$store/last/$suite.out"
    sh "$at/$suite.sh" > "$store/last/$suite.out" 2>&1 < /dev/null 8>&- &
    pids="$pids $!"
done
bad=
set -- $pids
for suite in $suites; do
    wait "$1"
    status=$?
    shift
    verdict=$(tail -n 1 "$store/last/$suite.out" 2>/dev/null)
    if [ "$status" != 0 ]; then
        bad="$bad $suite"
        echo "grader-check: $suite exited $status ($store/last/$suite.out):" >&2
        grep -a '^FAIL' "$store/last/$suite.out" 2>/dev/null | head -n 10 >&2
        printf '%s\n' "$verdict" >&2
    elif ! printf '%s\n' "$verdict" | grep -qxE "$(verdict_of "$suite")"; then
        bad="$bad $suite"
        echo "grader-check: $suite exited 0, and its last line states no verdict: \`$verdict\` ($store/last/$suite.out)." >&2
    else
        # A probe with no oracle yet, and one that compiles a crate, are the
        # skips an oracle suite states by design.
        case $suite in
            probe-record-fixtures | campaign-fixtures)
                unrun=$(grep -aE '^(note .*did not run|skip )' "$store/last/$suite.out")
                if [ -n "$unrun" ]; then
                    bad="$bad $suite"
                    echo "grader-check: $suite left cases out on this host, and a case that did not run holds nothing ($store/last/$suite.out):" >&2
                    printf '%s\n' "$unrun" >&2
                fi
                ;;
        esac
    fi
done
pids=
if [ -n "$bad" ]; then
    : > "$store/failed/$name"
    refuse "these suites did not pass:$bad."
fi

key "$scratch/after" && cmp -s "$scratch/key" "$scratch/after" ||
    refuse "the checkout or the engine changed while the suites ran, so what they tested is not what would be graded. Run it again."
{ cat "$scratch/key" && echo "passed $(date -u +%Y-%m-%dT%H:%M:%SZ)"; } > "$scratch/pass" &&
    cp "$scratch/pass" "$store/passed/$name.$$" && mv "$store/passed/$name.$$" "$store/passed/$name" ||
    echo "grader-check: the four suites passed, and the pass could not be recorded, so the next caller runs them again." >&2
rm -f "$store/failed/$name"
echo "grader-check: the four probe suites passed in $(($(date +%s) - started)) s." >&2
