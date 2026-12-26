#!/bin/sh
# Whether the commits a builder pushed after a verify changed test cases and
# fixtures alone.
#
#     sh tools/run/cases-only.sh <verified-sha> <new-sha>
#
# A verifier that finds a surviving mutant and no behavior defect returns
# `PASS` with the missing case named on its `CASES:` line
# (`.claude/agents/hw-verify.md`). The builder adds the case and pushes. This
# script is what lets `hw-iterate` report that `PASS` on the new head with no
# second verify: it reads the names of the files that differ between the
# commit the verifier attacked and the new head, and it passes only when each
# one is a test or a fixture. A new case cannot change what the engine does,
# and CI on the new head is still required before a merge
# (`tools/run/integrate.sh ready`), so the case is run before it lands.
#
# It prints one line:
#
#     CASES-ONLY: <n> files, <verified-sha>..<new-sha>          exit 0
#     NOT-CASES-ONLY: <path>[, <path>...]                       exit 1
#     NOT-CASES-ONLY: <reason>                                  exit 1
#
# Exit 1 sends the branch to a full verify, so every doubt is exit 1. The
# reasons are a new head that is not ahead of the verified commit (a rebase,
# or the same commit), a new head that is also behind it, no changed file, and
# a comparison of 300 files or more, which is where the API stops listing
# them. A branch that merged `origin/main` after the verify changes files that
# are not cases, so it takes a full verify as well, and that is the intent:
# the verifier attacked a tree that no longer exists.
#
# What counts as a case, and nothing else does:
#
#     engine/crates/<crate>/tests/...       an integration test of a crate
#     engine/crates/<crate>/fixtures/...    a recorded fixture of a crate
#     .../fixtures/...                      a fixture tree anywhere
#     ...-fixtures.sh, .../fixtures.sh      a shell fixture suite
#
# A `#[cfg(test)]` module inside a source file is not on the list, because
# nothing here can tell a new test in that file from a change to the code
# beside it. A builder that holds a mutant there gets a full verify.
#
# The read is the compare endpoint of the API, never `git diff`: the agent
# that runs this holds no checkout of the branch, and a stage does not read a
# build branch with git (`.claude/agents/hw-iterate.md`). Exit 2 on a refused
# argument and on an answer that could not be read.

set -u

repo=headwater-ai/headwater

usage() {
    sed -n '/^#     sh tools\/run\/cases-only.sh/p' "$0" | sed 's/^# *//' >&2
    exit 2
}

[ $# -eq 2 ] || usage
for sha in "$1" "$2"; do
    case $sha in
        '' | *[!0-9a-f]*) echo "cases-only: \`$sha\` is not a commit: seven to forty lower-case hex digits." >&2; exit 2 ;;
    esac
    [ ${#sha} -ge 7 ] && [ ${#sha} -le 40 ] || { echo "cases-only: \`$sha\` is not a commit: seven to forty lower-case hex digits." >&2; exit 2; }
done
verified=$1 new=$2

answer=$(gh api "repos/$repo/compare/$verified...$new" \
    --jq '"\(.status) \(.behind_by) \(.files | length)", (.files[].filename)' 2>/dev/null) || answer=
if [ -z "$answer" ]; then
    echo "cases-only: GitHub answered nothing for $verified...$new, which is an error and not a verdict." >&2
    exit 2
fi
head=$(printf '%s\n' "$answer" | sed -n 1p)
# shellcheck disable=SC2086
set -- $head
if [ $# -ne 3 ]; then
    echo "cases-only: the comparison of $verified...$new could not be read: \`$head\`." >&2
    exit 2
fi
status=$1 behind=$2 count=$3

if [ "$status" != ahead ] || [ "$behind" != 0 ]; then
    echo "NOT-CASES-ONLY: $new is not ahead of $verified alone (status $status, behind by $behind)"
    exit 1
fi
if [ "$count" -eq 0 ]; then
    echo "NOT-CASES-ONLY: no file differs between $verified and $new"
    exit 1
fi
if [ "$count" -ge 300 ]; then
    echo "NOT-CASES-ONLY: $count files differ, and the comparison lists no more than 300"
    exit 1
fi

# A pattern of `case` lets `*` cross a `/`, so `engine/crates/*/tests/*` would
# pass `engine/crates/check/src/tests/helper.rs`. The match is a regular
# expression that holds the crate to one path segment.
other=$(printf '%s\n' "$answer" | sed 1d | grep -v -E \
    -e '^engine/crates/[^/]+/(tests|fixtures)/' \
    -e '(^|/)fixtures/' \
    -e '(-fixtures\.sh|(^|/)fixtures\.sh)$')
if [ -n "$other" ]; then
    printf 'NOT-CASES-ONLY: %s\n' "$(printf '%s\n' "$other" | paste -sd, - | sed 's/,/, /g')"
    exit 1
fi
printf 'CASES-ONLY: %s files, %s..%s\n' "$count" "$verified" "$new"
