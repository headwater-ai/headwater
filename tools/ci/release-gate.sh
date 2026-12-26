#!/bin/sh
# SPDX-License-Identifier: Apache-2.0
#
# The release gate: whether the full suite is green on the commit a release
# tags (#2630).
#
#     sh tools/ci/release-gate.sh <sha or tag>
#
# A pull request does not wait on every suite. A step of
# `.github/workflows/ci.yml` that a gate script skips on a branch runs on the
# push to `main` after the merge, and the Windows tests of
# `.github/workflows/engine-windows.yml` are no required check, so
# `integrate.sh ready` does not wait for them. The push run on `main` is also
# the first test of the merged tree (HW-PD-0030). So a commit of `main` can
# be merged and not yet tested in full, and
# a tag on it would ship what no step ran. Each workflow that a tag starts
# runs this script on the commit of its tag, in a `gate` job that the job
# that publishes needs: `release.yml`, `publish-crates.yml` and
# `release-taxonomy.yml` (HW-PD-0036, #2640). The release guide names it as
# the way to choose a commit.
#
# Exit 0: the commit has both of these, and each is printed with its run id.
#
# - A completed `push` run of `.github/workflows/ci.yml` whose head branch is
#   `main` and whose conclusion is `success`. A green run of the same commit
#   on another branch does not count, because a step that skips on a branch
#   runs on `main` alone, and the branch run did not test the merged tree. A
#   `pull_request` run does not count either.
# - A completed run of `.github/workflows/engine-windows.yml` whose conclusion
#   is `success`, whatever started it, so that a person can start one on the
#   commit when a run was cancelled.
#
# A workflow is known by the path of its file and never by its name, because
# any workflow file can state the name `CI`.
#
# Exit 1: refused, with `release-gate: <sha> refused` and one line for each
# requirement that is missing, on standard error. The line says what was
# found in its place: no run, a run in progress, or a run and its conclusion.
# A commit `gh` cannot resolve, an API error, an empty answer, and a run that
# is in progress, cancelled or skipped each refuse. Nothing reads as green by
# default.
#
# Exit 2: no commit named.
#
# It reads the repository from `GITHUB_REPOSITORY`, which a workflow sets,
# and `headwater-ai/headwater` without it. It needs `gh` with a token that
# reads Actions. `tools/ci/release-gate-fixtures.sh` holds each sentence above.

set -u

repo=${GITHUB_REPOSITORY:-headwater-ai/headwater}

ref=${1:-}
if [ -z "$ref" ]; then
    echo "release-gate: needs a commit or a tag." >&2
    echo "  sh tools/ci/release-gate.sh <sha or tag>" >&2
    exit 2
fi

# `head_sha` on the runs endpoint matches only a full sha, so a tag or a
# short sha would read as a commit with no run at all.
sha=$(gh api "repos/$repo/commits/$ref" --jq .sha 2>/dev/null) || sha=
case $sha in
    '' | *[!0-9a-f]*)
        echo "release-gate: refused: cannot resolve \`$ref\` to a commit of $repo." >&2
        exit 1 ;;
esac
short=$(printf '%.8s' "$sha")

runs=$(gh api "repos/$repo/actions/runs?head_sha=$sha&per_page=100" \
    --jq '.workflow_runs[] | [.id, (.path // "-"), (.event // "-"), (.head_branch // "-"), (.status // "-"), (.conclusion // "-")] | @tsv' 2>/dev/null) || {
    echo "release-gate: $short refused: the workflow runs of $short could not be read." >&2
    exit 1
}

tab=$(printf '\t')

# `verdict <label> <rows>` prints `ok<TAB>run <id> success` when one row is
# completed and concluded success, and otherwise `no<TAB><what was found>`,
# from the first row that is not. No row at all prints `no` with nothing
# after it, and the caller says what is absent.
verdict() {
    printf '%s\n' "$1" | awk -F"$tab" '
        NF && $5 == "completed" && $6 == "success" && !green { green = "run " $1 " success" }
        NF && !found {
            if ($5 != "completed") found = "run " $1 " is " $5
            else if ($6 != "success") found = "run " $1 " concluded " $6
        }
        END { if (green) print "ok\t" green; else print "no\t" found }'
}

ci_rows=$(printf '%s\n' "$runs" | awk -F"$tab" '$2 == ".github/workflows/ci.yml" && $3 == "push" && $4 == "main"')
win_rows=$(printf '%s\n' "$runs" | awk -F"$tab" '$2 == ".github/workflows/engine-windows.yml"')

ci=$(verdict "$ci_rows")
win=$(verdict "$win_rows")

missing=
case $ci in
    ok*) ;;
    *)
        found=${ci#no"$tab"}
        if [ -z "$found" ]; then
            # Name a run of the workflow on another branch, so that the reader
            # sees why a green check on the pull request is not the answer.
            other=$(printf '%s\n' "$runs" | awk -F"$tab" '$2 == ".github/workflows/ci.yml" { print "run " $1 " on " $4 " (" $3 ": " ($5 == "completed" ? $6 : $5) ")" }' | paste -sd, - | sed 's/,/, /g')
            found="no push run of CI on main${other:+, only $other}"
        fi
        missing="release-gate: CI on main: $found" ;;
esac
case $win in
    ok*) ;;
    *)
        found=${win#no"$tab"}
        [ -n "$found" ] || found="no run on this commit"
        missing="${missing:+$missing
}release-gate: Engine tests (Windows): $found" ;;
esac

if [ -n "$missing" ]; then
    echo "release-gate: $short refused. A release needs the full suite green on the commit it tags:" >&2
    printf '%s\n' "$missing" >&2
    exit 1
fi

echo "release-gate: CI on main: ${ci#ok"$tab"}"
echo "release-gate: Engine tests (Windows): ${win#ok"$tab"}"
echo "release-gate: $short passes"
exit 0
