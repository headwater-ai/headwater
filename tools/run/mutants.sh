#!/bin/sh
# The mutants of a change that its own tests leave alive, read before the
# pull request opens.
#
#     sh tools/run/mutants.sh <issue|none> [<base>]     in the builder's own worktree, on its branch
#
# A verifier regresses a change by hand, and a regression that leaves the
# suite green went back to the builder as a `FAIL`. Of the FAIL verdicts read
# on 2026-12-22, about half were that finding with no behavior defect beside
# it, and each cost a rework round: a resumed builder, a fresh verifier and a
# wait on CI. `.claude/agents/hw-build.md` already told a builder to break
# each fix itself, in prose, and the finding kept arriving. The part of it
# that a tool can do is done here, so the builder reads the survivors before
# it reports, and the verifier spends its attacks on behavior.
#
# It runs `cargo mutants --in-diff` over the engine source that the branch
# changed against <base>, which is `origin/main` when it is not given. The
# tool mutates only the lines of the diff, and for each mutant it runs the
# tests of the crate that holds it. The run goes through `tools/hw-cargo` in a
# slot of its own, `mutants-<issue>`, because a mutant must never be built
# into a target directory that another build reads. The slot's target is
# removed when the run ends.
#
# The tool writes each mutant into this worktree, with `--in-place`, and not
# into a copy. Its copy holds `engine/` alone, and tests of this workspace
# read the repository above it: on 2026-12-23 the unmutated baseline failed
# in the copy on `headwater-api`, so no mutant was tried. So two things hold
# the tree. The run is refused while `engine/` has an uncommitted change,
# because it could not tell that change from a mutant afterward. And when the
# run ends with `engine/` changed, by a kill or by the cap, the script puts
# `engine/` back at `HEAD` and says so on a `RESTORED:` line. Edit nothing
# under `engine/` while it runs.
#
# It prints a block whose first line is one of:
#
#     MUTANTS: <k> survived of <n> tried
#     MUTANTS: none survived of <n> tried
#     MUTANTS: none, the change touches no engine source
#     MUTANTS: not run, <reason>
#     MUTANTS: stopped at the cap of <s> s, <k> survived of <n> tried so far
#
# then one line for each survivor, as the tool names it: the file, the line
# and the replacement. A `LOGS:` line names the directory the run wrote.
#
# It always exits 0 on a reading, a survivor included. A survivor is not a
# failed gate: the builder holds it with a case, or lists it in `build.md`
# with the reason no case can hold it. `not run` is never a pass, and the
# reasons are a host with no `cargo-mutants`, an uncommitted change under
# `engine/`, a baseline whose tests fail
# before any mutant is tried, a diff that does not match the tree, and an exit
# the tool gives no meaning to. Only a refused argument is exit 2.
#
# A survivor is a line to judge and not a proven gap. The tool runs the tests
# of the crate that holds a mutant and of no other crate, and a test in
# another crate holds much of this workspace. On 2026-12-23 it tried the 103
# mutants of one merged change of about 500 lines in 1,494 s, 586 of them the
# build and tests of the unchanged tree: 43 caught, 22 that did not compile,
# and 38 survivors, which is an upper bound for that reason.
#
# It reads Rust under `engine/crates/*/src` alone. A shell script and a
# definition under `.claude/` have no mutation tool, so the builder still
# breaks those by hand, as `hw-build.md` says.
#
# `HW_MUTANTS` names the tool, for a fixture and for a host that keeps it off
# `PATH`. Without it the script takes `cargo-mutants` from `PATH`, then
# `~/.cache/headwater/tools/bin/cargo-mutants`, which is where
# `cargo install cargo-mutants --locked --root ~/.cache/headwater/tools` puts
# it. `HW_MUTANTS_CAP` is the cap on the whole run in seconds, 1500 by
# default: the first build in a new slot is cold. `HW_MUTANTS_DIFF` names a
# diff file to read in place of `git diff`, `HW_MUTANTS_CARGO` names the
# cargo wrapper, and `HW_MUTANTS_TREE` names the worktree that is guarded and
# mutated, each for a fixture.

set -u

root=$(cd "$(dirname "$0")/../.." && pwd)
cap=${HW_MUTANTS_CAP:-1500}
wrapper=${HW_MUTANTS_CARGO:-$root/tools/hw-cargo}
tree=${HW_MUTANTS_TREE:-$root}
pool=${HW_CARGO_POOL:-${XDG_CACHE_HOME:-$HOME/.cache}/headwater/cargo-pool}
# The second root, where the wrapper builds a reserved slot when
# `HW_CARGO_POOL_RESERVED` names a directory (#2638). The slot is removed
# from both, because the wrapper falls back to the pool when the directory is
# not there.
pool2=${HW_CARGO_POOL_RESERVED:-}
pool2=${pool2%/}

usage() {
    sed -n '/^#     sh tools\/run\/mutants.sh/p' "$0" | sed 's/^# *//' >&2
    exit 2
}

[ $# -ge 1 ] && [ $# -le 2 ] || usage
issue=$1 base=${2:-origin/main}
case $issue in
    none) ;;
    '' | *[!0-9]*) echo "mutants: \`$issue\` is not an issue number or \`none\`." >&2; exit 2 ;;
esac
case $cap in '' | *[!0-9]*) echo "mutants: HW_MUTANTS_CAP \`$cap\` is not a number of seconds." >&2; exit 2 ;; esac

tool=${HW_MUTANTS:-}
if [ -z "$tool" ]; then
    tool=$(command -v cargo-mutants 2>/dev/null) || tool=
    [ -n "$tool" ] || tool=${XDG_CACHE_HOME:-$HOME/.cache}/headwater/tools/bin/cargo-mutants
fi
if [ ! -x "$tool" ]; then
    echo 'MUTANTS: not run, cargo-mutants is not installed (cargo install cargo-mutants --locked --root ~/.cache/headwater/tools)'
    exit 0
fi

logs=${CLAUDE_JOB_DIR:-${TMPDIR:-/tmp}}/tmp/issue-$issue/mutants
[ "$issue" = none ] && logs=${CLAUDE_JOB_DIR:-${TMPDIR:-/tmp}}/tmp/run-lessons/mutants
rm -rf "$logs"
mkdir -p "$logs" || { echo "mutants: cannot make $logs." >&2; exit 2; }

diff=$logs/change.diff
if [ -n "${HW_MUTANTS_DIFF:-}" ]; then
    cp "$HW_MUTANTS_DIFF" "$diff" || exit 2
else
    # The tool reads the paths of a diff against the workspace it mutates,
    # which is `engine/`, so the diff is taken there and written relative to
    # it. A diff with `engine/` in front of each path matches no mutant, and
    # the tool then reports that as nothing to mutate.
    git -C "$tree/engine" diff --relative "$base...HEAD" -- 'crates/*/src/*' > "$diff" 2> "$logs/diff.err" || {
        echo "MUTANTS: not run, git could not diff against $base ($logs/diff.err)"
        exit 0
    }
fi
if [ ! -s "$diff" ]; then
    echo 'MUTANTS: none, the change touches no engine source'
    exit 0
fi

if [ -n "$(git -C "$tree" status --porcelain -- engine 2>/dev/null)" ]; then
    echo 'MUTANTS: not run, engine/ has an uncommitted change, and the run writes each mutant into this tree (commit first)'
    exit 0
fi

slot=mutants-$issue
status=0
# The tool is a cargo subcommand, so its directory goes on PATH and the
# wrapper runs it as `cargo mutants`, with the slot's target and job count.
PATH="$(dirname "$tool"):$PATH" HW_CARGO_SLOT=$slot timeout "$cap" sh "$wrapper" mutants \
    --manifest-path "$tree/engine/Cargo.toml" --in-place --in-diff "$diff" --output "$logs" --no-shuffle \
    > "$logs/run.out" 2> "$logs/run.err" || status=$?

rm -rf "$pool/target-$slot" "$pool/target-$slot.root" "$pool/slot.$slot.lock"
if [ -n "$pool2" ] && [ -d "$pool2" ]; then
    rm -rf "$pool2/target-$slot" "$pool2/target-$slot.root" "$pool2/slot.$slot.lock"
fi

restored=
if [ -n "$(git -C "$tree" status --porcelain -- engine 2>/dev/null)" ]; then
    git -C "$tree" checkout -- engine 2> "$logs/restore.err" && restored=yes || restored=failed
fi

out=$logs/mutants.out
count() { if [ -f "$out/$1" ]; then grep -c . "$out/$1"; else echo 0; fi; }
missed=$(count missed.txt)
tried=$(( missed + $(count caught.txt) + $(count timeout.txt) + $(count unviable.txt) ))

case $status in
    0 | 2 | 3)
        if [ "$tried" -eq 0 ]; then
            echo 'MUTANTS: none, the changed lines hold nothing the tool mutates'
        elif [ "$missed" -eq 0 ]; then
            echo "MUTANTS: none survived of $tried tried"
        else
            echo "MUTANTS: $missed survived of $tried tried"
        fi ;;
    124) echo "MUTANTS: stopped at the cap of $cap s, $missed survived of $tried tried so far" ;;
    4) echo "MUTANTS: not run, the tests fail before any mutant is tried ($logs/run.err)" ;;
    5) echo "MUTANTS: not run, the diff does not match this tree ($logs/run.err)" ;;
    *) echo "MUTANTS: not run, cargo-mutants exited $status ($logs/run.err)" ;;
esac
[ "$missed" -gt 0 ] && sed 's/^/  /' "$out/missed.txt"
case $restored in
    yes) echo 'RESTORED: the run left a mutant in the tree, and engine/ is back at HEAD' ;;
    failed) echo "RESTORED: failed, engine/ still holds a mutant: run \`git checkout -- engine\` ($logs/restore.err)" ;;
esac
echo "LOGS: $logs"
exit 0
