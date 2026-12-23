#!/bin/sh
# SPDX-License-Identifier: Apache-2.0
#
# The merge gate: decides which steps of `.github/workflows/ci.yml` run before
# a merge (#2630). Both required jobs run it, and it writes three outputs.
#
#     sh tools/ci/merge-gate.sh
#     sh tools/ci/merge-gate.sh --paths <list-of-paths
#
# Run it from the root of the repository, because it reads the engine sources
# under `engine/crates`. It reads `EVENT`, `GITHUB_REF`, `GITHUB_OUTPUT` and `GITHUB_STEP_SUMMARY`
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
# `engine` decides every step of the `engine` job after its gate step, and
# `tools` decides the script suites of the `headwater` job that read no file
# outside the tools run set and run no built engine. Where `after_merge` is
# `true`, both are `true`, and the gate runs no git command. So the push run
# on `main` runs every step whatever the merge changed, and a release is cut
# only from a commit whose run on `main` is green (HW-PD-0036). Where
# `after_merge` is `false`, the gate reads the change from the merge base of
# `origin/main` and `HEAD` to `HEAD`, and not the last push, because a path
# that an earlier commit of the branch changed is still part of what merges.
# An output is `false` only when that diff succeeded and names no path of its
# run set. No merge base and a diff that fails each write `true` for both.
#
# The engine run set is every path but three kinds: a document under `docs/`
# that no engine source names, a path under `.headwater/ids/`, and
# `.headwater/capture-cost.jsonl`. Those are what a change to documents alone
# names, because `headwater new` writes a claim and a capture-cost reading
# beside each new document. So `engine` is `false` only on a change to corpus
# content that no engine source names, and on a change that names no path.
#
# The set is the rest of the tree, and not a list of paths, because the engine
# suite reads this repository widely and by name. A list was tried first, and
# four searches of the tests each found a read that the search before it had
# missed. Some of the reads, each with a row in the fixture suite:
#
# - `.github/workflows/publish-crates.yml` and `tools/repo/crates-index-wait.sh`
#   (`engine/crates/cli/tests/publish_order.rs`)
# - `.githooks/merge-regenerate` and `.gitattributes`
#   (`engine/crates/census/tests/merge_driver.rs`)
# - `tools/probe/layer-campaign.spec`, `tools/probe/additive-campaign.spec` and
#   `.headwater/probe.yml` (`engine/crates/probe/tests/corpus.rs`)
# - `taxonomy-source/` (`engine/crates/cli/tests/first_run.rs`)
# - `.claude/`, `.agents/`, `.codex/` and `AGENTS.md`, which `headwater init
#   --harness` writes (`engine/crates/cli/tests/init_harness_for.rs`)
# - `tools/probe/arms/` (`engine/crates/cli/tests/init_hooks.rs`)
# - `mkdocs.yml` (`engine/crates/check/src/fragment.rs`), `README.md`
#   (`engine/crates/cli/tests/engine_architecture_inbound_links.rs`) and the
#   pages under `site/` (`engine/crates/census/tests/fixtures.rs`)
#
# One run of the workspace suite under `strace -f -e trace=%file` opened 1505
# paths of this repository outside `engine/`, `docs/` and every name that
# opens `.git`, which the filter of that trace left out. They lie under
# `.agents/`, `.claude/`, `.codex/`, `.headwater/`, `integrations/`, `mkdocs/`,
# `site/`, `taxonomy-source/` and `tools/`, and ten are files at the root. The
# trace says nothing about `.githooks/`, `.github/` and `.gitattributes`,
# which the tests above read by name, and it cannot tell a read by name from
# a walk.
#
# The engine suite reads documents by name too:
# `engine/crates/ref/tests/fixtures.rs` reads
# `docs/taxonomies/design-spec/bundle.yml`, and a change to that file alone
# turned one of its tests red. So the gate reads the engine sources. A
# document is in the engine run set when a string literal of a Rust source
# under `engine/crates` names it, or names a directory above it. A literal
# counts when it opens with `docs/` after any `./`, `../` and `/` before it.
# The gate cuts a literal at a `#` and at a `:`, and it cuts one that holds a
# pattern character back to the directory before that character. It drops a
# literal with a `.` or `..` part after `docs`, and it drops `docs` itself.
# Most of these literals name a document of a scratch tree that a test
# builds, and the gate cannot tell those from a read of this repository, so it
# counts each one. When `engine/crates` is absent or the search fails, every
# document is in the run set.
#
# Leaving `docs` itself out is a risk this gate accepts: an engine test that
# walks the whole corpus of this repository can fail on a change to a document
# that no source names, and its first run is then the push run on `main`.
# With `docs/` in the run set no change skips at all. `DEVELOPING.md` names
# those tests and states the measurement.
#
# With `--paths` the gate reads a list of changed paths on standard input in
# place of the event and the history, prints one line `engine=<value>
# tools=<value>`, and writes no output and no summary. A count over many
# commits uses it, and so does the fixture suite.
#
# The tools run set is `tools/`, `.githooks/`, `.claude/` and `.github/`.
#
# Each path is read as git wrote it, with two settings. `--no-renames` prints
# both sides of a rename, so a move out of `engine/` names the old path.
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

# `both <reason>`: both path outputs are `true`, and the gate ends.
both() {
  echo "merge-gate: the engine steps run, because $1"
  echo "merge-gate: the script suites run, because $1"
  output engine true
  output tools true
  exit 0
}

# `hit <pattern>...`: the first changed path that matches one pattern, or
# nothing. A name that opens with `"` matches every set.
hit() {
  printf '%s\n' "$changed" | grep -m 1 -e '^"' "$@"
}

# `named`: the first path of `$changed` under `docs/` that an engine source
# names, then a tab, then the literal that names it. It prints nothing when
# there is none, and the first document with `engine/crates` after the tab
# when it cannot read the sources.
named() {
  documents=$(printf '%s\n' "$changed" | grep '^docs/')
  [ -n "$documents" ] || return 0
  literals=$(grep -r -o -h --include='*.rs' -E '"(\.{0,2}/)*docs/[^"\\ ]*"' engine/crates 2>/dev/null)
  if [ $? -gt 1 ] || [ ! -d engine/crates ]; then
    printf '%s\tengine/crates\n' "$(printf '%s\n' "$documents" | head -n 1)"
    return 0
  fi
  printf '%s\n//\n%s\n' "$literals" "$documents" | awk '
    !documents && $0 == "//" { documents = 1; next }
    !documents {
      s = $0
      gsub(/"/, "", s)
      while (s ~ /^\.?\.?\//) sub(/^\.?\.?\//, "", s)
      sub(/[#:].*$/, "", s)
      if (match(s, /[*?{<$\[]/)) { s = substr(s, 1, RSTART - 1); sub(/[^\/]*$/, "", s) }
      if (s ~ /\/\.\.?(\/|$)/) next
      sub(/\/+$/, "", s)
      if (s ~ /^docs\//) literal[s] = 1
      next
    }
    {
      n = split($0, part, "/")
      p = part[1]
      for (i = 2; i <= n; i++) {
        p = p "/" part[i]
        if (p in literal) { printf "%s\t%s\n", $0, p; exit }
      }
    }'
}

# `engine_path`: sets `path` to the first changed path of the engine run set,
# and `why` to what puts it there. A name that git quotes opens with `"`, so
# it is none of the three kinds of corpus content.
engine_path() {
  why=''
  path=$(printf '%s\n' "$changed" | grep -v -e '^$' -e '^docs/' -e '^\.headwater/ids/' -e '^\.headwater/capture-cost\.jsonl$' | head -n 1)
  [ -z "$path" ] || return 0
  found=$(named)
  [ -n "$found" ] || return 0
  path=$(printf '%s\n' "$found" | cut -f 1)
  why=$(printf '%s\n' "$found" | cut -f 2)
  if [ "$why" = engine/crates ]; then
    why=', and the gate cannot read the engine sources that would say whether one names it'
  else
    why=", and an engine source names $why"
  fi
}

# `tools_path`: sets `path` to the first changed path of the tools run set.
tools_path() {
  path=$(hit -e '^tools/' -e '^\.githooks/' -e '^\.claude/' -e '^\.github/')
}

if [ "${1:-}" = --paths ]; then
  changed=$(cat)
  engine_path
  engine=false
  [ -z "$path" ] || engine=true
  tools_path
  tools=false
  [ -z "$path" ] || tools=true
  echo "engine=$engine tools=$tools"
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
  both "only a branch push and a pull request skip a step by path"
fi
base=$(git merge-base origin/main HEAD 2>/dev/null) || both "there is no merge base with origin/main"
changed=$(git -c core.quotepath=off diff --no-renames --name-only "$base" HEAD 2>/dev/null) || both "git diff from $base failed"

engine_path
if [ -n "$path" ]; then
  echo "merge-gate: the engine steps run, because this change names $path since its merge base with origin/main$why"
  output engine true
else
  echo "merge-gate: the engine steps do not run, because this change names no path of the engine run set since its merge base with origin/main"
  output engine false
  summary "The steps of \`Engine tests\` after its gate did not run, because this change names no path of the engine run set since its merge base with \`origin/main\`. That check is green and no engine test ran. The push run on \`main\` runs them after the merge."
fi

tools_path
if [ -n "$path" ]; then
  echo "merge-gate: the script suites run, because this change names $path since its merge base with origin/main"
  output tools true
else
  echo "merge-gate: the script suites do not run, because this change names no path of the tools run set since its merge base with origin/main"
  output tools false
  summary "The script suites of \`headwater check (advisory)\` that read only \`tools/\`, \`.githooks/\`, \`.claude/\` and \`.github/\` did not run, because this change names no path of the tools run set since its merge base with \`origin/main\`. The push run on \`main\` runs them after the merge."
fi
exit 0
