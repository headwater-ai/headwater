#!/bin/sh
# SPDX-License-Identifier: Apache-2.0
#
# The merge gate: decides which steps of `.github/workflows/ci.yml` run before
# a merge (#2630). The `headwater` job runs it, and it writes three outputs.
#
#     sh tools/ci/merge-gate.sh
#     sh tools/ci/merge-gate.sh --paths <list-of-paths
#
# It reads `EVENT`, `GITHUB_REF`, `GITHUB_OUTPUT` and `GITHUB_STEP_SUMMARY`
# from the environment. It appends three lines to `$GITHUB_OUTPUT`, one for
# each output, and prints one line for each that says why. It exits 0 always,
# because a gate that fails a job grants nothing, and a gate that says skip on
# a value it cannot read takes away a check that was owed (HW-PD-0015). The
# steps that read an output skip on the literal `false` alone, so a gate that
# wrote nothing runs every step.
#
# `after_merge` decides four suites of the `headwater` job:
# `.githooks/fixtures.sh`, `tools/engine/color-fixtures.sh`,
# `.claude/hooks/fixtures.sh` and `tools/site/figures-fixtures.sh`. Over the 30
# green push runs to 2026-12-23 their steps had medians of 116, 592, 203 and
# 438 seconds on a self-hosted runner (n=27), and of 131, 585, 224 and 559
# seconds on a hosted one (n=3). The gate writes `false` in two cases only:
#
# - a `push` whose `GITHUB_REF` is a ref other than `refs/heads/main`
# - a `pull_request` event
#
# A push to `main`, every other event, an `EVENT` that is unset or empty, and
# a `push` whose `GITHUB_REF` is unset or empty each write `true`.
#
# The `pull_request` arm is a deliberate difference from
# `tools/ci/probe-gate.sh`, which runs its suite on every pull request. A pull
# request from a fork has no `push` run in this repository, so its
# `pull_request` run is the only run it has. Without this arm an outside
# contributor keeps the whole wait that the issue takes away from everybody
# else.
#
# `tools` decides the script suites of the `headwater` job that read no file
# outside the tools run set and run no built engine. Where `after_merge` is
# `true`, `tools` is `true`, and the gate runs no git command. So the push run
# on `main` runs every step whatever the merge changed, and a release is cut
# only from a commit whose run on `main` is green (HW-PD-0036). Where
# `after_merge` is `false`, the gate reads the change from the merge base of
# `origin/main` and `HEAD` to `HEAD`, and not the last push, because a path
# that an earlier commit of the branch changed is still part of what merges.
# `tools` is `false` only when that diff succeeded and names no path of the
# tools run set. No merge base and a diff that fails each write `true`.
#
# The tools run set is `tools/`, `.githooks/`, `.claude/` and `.github/`.
#
# `jetbrains` decides two steps of the `headwater` job (#2714): the one that
# downloads a JDK and the suite of `integrations/jetbrains`, which is all that
# uses it. The download is 232 MB for a suite of 4 seconds, and a download
# that fails turns a required check red. The output follows the rules of
# `tools`: `true` with no git command where `after_merge` is `true`, and
# otherwise `false` only when the same diff succeeded and names no path of the
# JetBrains run set.
#
# The JetBrains run set is `integrations/jetbrains/`,
# `engine/crates/query/src/`, `engine/crates/api/src/` and
# `.github/workflows/ci.yml`. The plugin starts `headwater mcp` and calls
# `route` and `governing_docs_for_path`. The server, the two tools and the
# shape of their answers are in the `query` crate, and the walk that they
# answer from is in the `api` crate. The set is not every crate that `query`
# depends on. On the 150 first-parent commits of `main` to `a601d3025` that
# closure would run the two steps on 102, and this set runs them on 34. So a
# change in another crate, or in a document that governs a path the suite asks
# about, can merge with the suite unrun, and the push run on `main` runs it.
#
# The gate decides no step of the `engine` job. An `engine` output was built
# and then removed on 2026-12-24. The engine suite reads this repository
# widely, by name and by walk: workflow files, hooks, probe specs, the files
# that `headwater init --harness` writes, `mkdocs.yml`, `README.md`, the pages
# under `site/`, and documents under `docs/`. Four lists of those paths each
# missed a read. The rule that failed closed, every path but the documents
# that no engine source names, skipped the engine steps on 1 of the 150
# commits of `main` to `1a96b3922`, and that commit names no path. So a path
# rule saves nothing there while those tests share the job, and a job of
# their own is what #2631 asks for.
#
# With `--paths` the gate reads a list of changed paths on standard input in
# place of the event and the history, prints one line `tools=<value>` and one
# line `jetbrains=<value>`, and writes no output and no summary. A count over many commits uses it.
#
# Each path is read as git wrote it, with two settings. `--no-renames` prints
# both sides of a rename, so a move out of `tools/` names the old path.
# `core.quotepath=off` prints a non-ASCII name as it is. A name git still has
# to quote, one with a quote, a backslash or a control character, opens with
# `"`, and the gate reads it as a path of both run sets, because it cannot
# read it.
#
# `tools/ci/merge-gate-fixtures.sh` holds each sentence above, and it holds
# which steps of the workflow read each output.

# `output <name> <true|false>`: one line of `$GITHUB_OUTPUT`.
output() {
  if [ -n "${GITHUB_OUTPUT:-}" ]; then
    echo "$1=$2" >> "$GITHUB_OUTPUT"
  fi
}

# `summary <line>`: one line of the step summary.
summary() {
  if [ -n "${GITHUB_STEP_SUMMARY:-}" ]; then
    echo "$1" >> "$GITHUB_STEP_SUMMARY"
  fi
}

# `say <reason> <true|false>`: the `after_merge` output.
say() {
  echo "merge-gate: $1"
  output after_merge "$2"
  if [ "$2" = false ]; then
    summary "Four suites did not run, because $1: \`.githooks/fixtures.sh\`, \`tools/engine/color-fixtures.sh\`, \`.claude/hooks/fixtures.sh\` and \`tools/site/figures-fixtures.sh\`. The push run on \`main\` runs them after the merge."
  fi
  after_merge=$2
}

# `run <reason>`: each path output is `true`, and the gate ends.
run() {
  echo "merge-gate: the script suites run, because $1"
  output tools true
  echo "merge-gate: the JDK and the JetBrains suite run, because $1"
  output jetbrains true
  exit 0
}

# `hit <pattern>...`: the first changed path that matches one pattern, or
# nothing. A name that opens with `"` matches every set. The match is on bytes,
# with `LC_ALL=C`: in a UTF-8 locale GNU grep takes a name that is not valid
# UTF-8 for binary data, prints no path and stops, and the gate would write
# `false` for a tools path.
hit() {
  printf '%s\n' "$changed" | LC_ALL=C grep -m 1 -e '^"' "$@"
}

# `tools_path`: sets `path` to the first changed path of the tools run set.
tools_path() {
  path=$(hit -e '^tools/' -e '^\.githooks/' -e '^\.claude/' -e '^\.github/')
}

# `jetbrains_path`: sets `path` to the first changed path of the JetBrains run
# set.
jetbrains_path() {
  path=$(hit -e '^integrations/jetbrains/' -e '^engine/crates/query/src/' -e '^engine/crates/api/src/' -e '^\.github/workflows/ci\.yml$')
}

if [ "${1:-}" = --paths ]; then
  changed=$(cat)
  tools_path
  tools=false
  [ -z "$path" ] || tools=true
  echo "tools=$tools"
  jetbrains_path
  jetbrains=false
  [ -z "$path" ] || jetbrains=true
  echo "jetbrains=$jetbrains"
  exit 0
fi

case "${EVENT:-}" in
  pull_request)
    say "a pull request runs the four suites after its merge" false
    ;;
  push)
    if [ -z "${GITHUB_REF:-}" ]; then
      say "a push that names no ref runs the four suites" true
    elif [ "$GITHUB_REF" = refs/heads/main ]; then
      say "a push to main runs the four suites" true
    else
      say "a push to $GITHUB_REF, which is not main, runs the four suites after its merge" false
    fi
    ;;
  *)
    say "a ${EVENT:-unnamed} run runs the four suites" true
    ;;
esac

if [ "$after_merge" != false ]; then
  run "only a branch push and a pull request skip a step by path"
fi
base=$(git merge-base origin/main HEAD 2>/dev/null) || run "there is no merge base with origin/main"
changed=$(git -c core.quotepath=off diff --no-renames --name-only "$base" HEAD 2>/dev/null) || run "git diff from $base failed"

tools_path
if [ -n "$path" ]; then
  echo "merge-gate: the script suites run, because this change names $path since its merge base with origin/main"
  output tools true
else
  echo "merge-gate: the script suites do not run, because this change names no path of the tools run set since its merge base with origin/main"
  output tools false
  summary "The script suites of \`headwater check (advisory)\` that read only \`tools/\`, \`.githooks/\`, \`.claude/\` and \`.github/\` did not run, because this change names no path of the tools run set since its merge base with \`origin/main\`. The push run on \`main\` runs them after the merge."
fi

jetbrains_path
if [ -n "$path" ]; then
  echo "merge-gate: the JDK and the JetBrains suite run, because this change names $path since its merge base with origin/main"
  output jetbrains true
else
  echo "merge-gate: the JDK and the JetBrains suite do not run, because this change names no path of the JetBrains run set since its merge base with origin/main"
  output jetbrains false
  summary "The JDK download and the JetBrains suite, \`integrations/jetbrains/test/RunTests.java\`, did not run, because this change names no path of the JetBrains run set since its merge base with \`origin/main\`: \`integrations/jetbrains/\`, \`engine/crates/query/src/\`, \`engine/crates/api/src/\` and \`.github/workflows/ci.yml\`. The push run on \`main\` runs them after the merge."
fi
exit 0
