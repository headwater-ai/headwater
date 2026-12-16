#!/bin/sh
# SPDX-License-Identifier: Apache-2.0
#
# What holds `tools/ci/probe-gate.sh`, the gate that skips the three probe
# suites of the `headwater` job on a branch push that changes no probe path.
#
#     sh tools/ci/probe-gate-fixtures.sh
#
# The gate takes work away, so what has to be held is mostly when it must not.
# The decisive case is a branch whose first commit changes a probe path and
# whose head commit does not: a gate that diffs against the previous push, or
# against `HEAD~1`, skips the suites there, and the change that the suites
# exist to catch merges with them unrun. So the gate diffs from the merge base
# with `origin/main`. Each event that must always run, a push to `main` and each
# error the gate can see, is provoked below, and so is the skip, because a gate
# that always said run would be a comment.
#
# It needs `git` and nothing else. It builds its own repository under a
# temporary directory and writes nothing under this checkout.

set -u

root=$(cd "$(dirname "$0")/../.." && pwd)
tool="$root/tools/ci/probe-gate.sh"

[ -f "$tool" ] || {
  printf 'no gate at %s, so no case below can run.\n' "$tool" >&2
  exit 1
}

scratch=$(mktemp -d) || exit 1
trap 'rm -rf "$scratch"' EXIT HUP INT TERM

passed=0
failed=0

same() {
  if [ "$2" = "$3" ]; then
    passed=$((passed + 1))
    printf '  ok   %s\n' "$1"
  else
    failed=$((failed + 1))
    printf '  FAIL %s\n       expected `%s`, got `%s`\n' "$1" "$2" "$3"
  fi
}

# Run the gate in the repository at $1 with EVENT=$2 and GITHUB_REF=$3, and
# set `got` to the value it wrote, `log` to what it printed, `summary` to what
# it wrote to the step summary and `status` to its exit status.
gate() {
  out="$scratch/output" sum="$scratch/summary"
  : >"$out"
  : >"$sum"
  log=$(cd "$1" && EVENT=$2 GITHUB_REF=$3 GITHUB_OUTPUT="$out" GITHUB_STEP_SUMMARY="$sum" sh "$tool" 2>&1)
  status=$?
  got=$(sed -n 's/^run=//p' "$out")
  summary=$(cat "$sum")
}

commit() {
  mkdir -p "$(dirname "$1")"
  echo "$2" >>"$1"
  git add "$1"
  git commit --quiet -m "change $1"
}

# --- a repository whose `origin/main` is the base of every branch below -------

repo="$scratch/repo"
git init --quiet --initial-branch=main "$repo"
cd "$repo" || exit 1
git config user.email fixture@example.invalid
git config user.name 'Probe Gate Fixture'
git config commit.gpgsign false
commit engine/y.rs base
commit tools/probe/x.sh base
git update-ref refs/remotes/origin/main HEAD

# The decisive shape: the probe path changed in the first commit of the branch,
# and the head commit, which is all a later push adds, changes only the engine.
git checkout --quiet -b probe-then-engine
commit tools/probe/x.sh 'first commit'
commit engine/y.rs 'head commit'

git checkout --quiet -b engine-only origin/main
commit engine/y.rs 'one'
commit engine/y.rs 'two'

git checkout --quiet -b manifest-only origin/main
commit .headwater/probe.yml 'a probe'

git checkout --quiet -b workflow-only origin/main
commit .github/workflows/ci.yml 'a step'

# Paths that only look like a probe path. Each pattern is anchored at both
# ends where the path is one file, and at the start where it is a directory,
# so none of these runs the suites.
for path in docs/tools/probe/x.md .headwater/probe.yml.bak x.headwater/probe.yml .github/workflows/other.yml .github/workflows/ci.yml.bak; do
  git checkout --quiet -b "lookalike-$(echo "$path" | tr '/.' '--')" origin/main
  commit "$path" 'a look-alike'
done

# A rename out of a probe path. Git's rename detection prints only the new
# path, so a gate that reads it sees `docs/x.sh` and nothing under
# `tools/probe/`.
git checkout --quiet -b rename-out origin/main
mkdir -p docs
git mv tools/probe/x.sh docs/x.sh
git commit --quiet -m 'move a probe script out'

# A probe path git must quote. With the default `core.quotepath`, the name
# prints as `"tools/probe/\303\251 b.sh"`, quotes included, so a pattern
# anchored at `tools/probe/` misses it.
git checkout --quiet -b quoted-path origin/main
commit "tools/probe/$(printf '\303\251') b.sh" 'a probe script with a non-ASCII name'

# A name git quotes whatever `core.quotepath` says, because it holds a double
# quote. The gate cannot read it, so it runs the suites. And a non-ASCII name
# outside every probe path, which the gate can read, so it skips.
git checkout --quiet -b always-quoted origin/main
commit 'docs/a"b.md' 'a name git always quotes'
git checkout --quiet -b plain-non-ascii origin/main
commit "docs/$(printf '\303\251').md" 'a non-ASCII name outside the probe paths'

# A branch that merged a newer `origin/main` which changed a probe path. The
# probe change is `main`'s, already graded there, and the branch's own change
# is the engine alone.
git checkout --quiet -b merged-main origin/main
commit engine/y.rs 'branch work'
git checkout --quiet --detach origin/main
commit tools/probe/x.sh 'a later main'
git update-ref refs/remotes/origin/main HEAD
git checkout --quiet merged-main
git merge --quiet --no-edit origin/main >/dev/null

printf '# the decisive case\n'
git checkout --quiet probe-then-engine
gate "$repo" push refs/heads/probe-then-engine
same 'a probe path in an earlier commit of the branch runs the suites' true "$got"

printf '# the skip\n'
git checkout --quiet engine-only
gate "$repo" push refs/heads/engine-only
same 'an engine-only branch on push skips the suites' false "$got"
same 'the skip exits 0' 0 "$status"
case $log in *'no probe path'*) said=yes ;; *) said=no ;; esac
same 'the skip prints why' yes "$said"
case $summary in *'no probe path'*) said=yes ;; *) said=no ;; esac
same 'the skip writes its reason to the step summary' yes "$said"

git checkout --quiet merged-main
gate "$repo" push refs/heads/merged-main
same 'a probe change that came in with a merge of main skips the suites' false "$got"

printf '# each probe path\n'
git checkout --quiet probe-then-engine
gate "$repo" push refs/heads/probe-then-engine
case $log in *tools/probe/x.sh*) said=yes ;; *) said=no ;; esac
same 'a run names the probe path that made it' yes "$said"
same 'a run writes nothing to the step summary' '' "$summary"
git checkout --quiet manifest-only
gate "$repo" push refs/heads/manifest-only
same 'a change to .headwater/probe.yml runs the suites' true "$got"
git checkout --quiet workflow-only
gate "$repo" push refs/heads/workflow-only
same 'a change to the workflow runs the suites' true "$got"
for path in docs/tools/probe/x.md .headwater/probe.yml.bak x.headwater/probe.yml .github/workflows/other.yml .github/workflows/ci.yml.bak; do
  git checkout --quiet "lookalike-$(echo "$path" | tr '/.' '--')"
  gate "$repo" push refs/heads/lookalike
  same "a change to $path alone skips the suites" false "$got"
done
git checkout --quiet rename-out
gate "$repo" push refs/heads/rename-out
same 'a rename out of tools/probe/ runs the suites' true "$got"
git checkout --quiet quoted-path
gate "$repo" push refs/heads/quoted-path
same 'a probe path with a non-ASCII name runs the suites' true "$got"
git checkout --quiet always-quoted
gate "$repo" push refs/heads/always-quoted
same 'a name git must quote runs the suites' true "$got"
git checkout --quiet plain-non-ascii
gate "$repo" push refs/heads/plain-non-ascii
same 'a non-ASCII name outside the probe paths skips the suites' false "$got"

printf '# the events that always run\n'
git checkout --quiet engine-only
gate "$repo" merge_group refs/heads/gh-readonly-queue/main/pr-1
same 'the engine-only branch in a merge group runs the suites' true "$got"
gate "$repo" pull_request refs/pull/1/merge
same 'the engine-only branch on a pull request runs the suites' true "$got"
gate "$repo" '' refs/heads/engine-only
same 'an unset event runs the suites' true "$got"
gate "$repo" push refs/heads/main
same 'a push to main runs the suites' true "$got"

printf '# each error runs the suites\n'
bare="$scratch/no-origin"
git init --quiet --initial-branch=main "$bare"
cd "$bare" || exit 1
git config user.email fixture@example.invalid
git config user.name 'Probe Gate Fixture'
git config commit.gpgsign false
commit engine/y.rs base
gate "$bare" push refs/heads/feature
same 'a repository with no origin/main runs the suites' true "$got"
same 'the error exits 0' 0 "$status"

unrelated="$scratch/unrelated"
git init --quiet --initial-branch=main "$unrelated"
cd "$unrelated" || exit 1
git config user.email fixture@example.invalid
git config user.name 'Probe Gate Fixture'
git config commit.gpgsign false
commit engine/y.rs base
git update-ref refs/remotes/origin/main HEAD
git checkout --quiet --orphan stranger
git rm --quiet -r --cached . >/dev/null
commit engine/z.rs 'no shared history'
gate "$unrelated" push refs/heads/stranger
same 'a branch with no merge base runs the suites' true "$got"

mkdir "$scratch/not-a-repo"
GIT_CEILING_DIRECTORIES=$scratch
export GIT_CEILING_DIRECTORIES
gate "$scratch/not-a-repo" push refs/heads/feature
same 'a directory that is no repository runs the suites' true "$got"
unset GIT_CEILING_DIRECTORIES

# A `git` that finds the merge base and then fails the diff, which no real
# repository here can be made to do on demand.
real_git=$(command -v git)
mkdir "$scratch/bin"
printf '#!/bin/sh\nfor a in "$@"; do [ "$a" = diff ] && exit 1; done\nexec "%s" "$@"\n' "$real_git" >"$scratch/bin/git"
chmod +x "$scratch/bin/git"
cd "$repo" || exit 1
git checkout --quiet engine-only
PATH="$scratch/bin:$PATH" gate "$repo" push refs/heads/engine-only
same 'a diff that fails runs the suites' true "$got"

printf '# no output file\n'
cd "$repo" || exit 1
git checkout --quiet engine-only
log=$(EVENT=push GITHUB_REF=refs/heads/engine-only GITHUB_OUTPUT= GITHUB_STEP_SUMMARY= sh "$tool" 2>&1)
same 'with no GITHUB_OUTPUT the gate still exits 0' 0 "$?"
same 'with no GITHUB_OUTPUT the gate prints its one line and no error' 1 "$(printf '%s\n' "$log" | wc -l | tr -d ' ')"

printf '# the workflow reads the gate where it skips\n'
# A skip the workflow did not honor fails in the other direction: a wait on a
# name that nothing started fails the job (`tools/ci/beside.sh`), and a start
# with no gate runs the suites the gate said to skip. A branch that changes the
# workflow always runs the suites, so CI on that branch never takes the skip
# path, and these lines read the workflow instead.
workflow="$root/.github/workflows/ci.yml"
gate_line=$(grep -n 'run: sh tools/ci/probe-gate.sh$' "$workflow" | cut -d: -f1)
id_line=$(grep -n '^        id: probe_gate$' "$workflow" | cut -d: -f1)
guard_line=$(grep -n '^          if \[ "\$PROBE_RUN" != false \]; then$' "$workflow" | cut -d: -f1)
same 'one step runs the gate, under the id the steps below read' yes "$([ -n "$gate_line" ] && [ -n "$id_line" ] && [ "$id_line" -lt "$gate_line" ] && echo yes)"
same 'the start step reads the gate output' 1 "$(grep -c 'PROBE_RUN: \${{ steps.probe_gate.outputs.run }}' "$workflow")"
for name in try-fixtures oracle-fixtures probe-oracle-fixtures; do
  start_line=$(grep -n "^            sh tools/ci/beside.sh start $name " "$workflow" | cut -d: -f1)
  same "the start of $name sits inside the gate" yes "$([ -n "$guard_line" ] && [ -n "$start_line" ] && [ "$guard_line" -lt "$start_line" ] && [ "$gate_line" -lt "$guard_line" ] && echo yes)"
  wait_if=$(grep -B1 "^        run: sh tools/ci/beside.sh wait $name\$" "$workflow" | head -1)
  same "the wait of $name skips on the same output" "        if: steps.probe_gate.outputs.run != 'false'" "$wait_if"
done
start_color=$(grep -n '^ *sh tools/ci/beside.sh start color-fixtures ' "$workflow" | cut -d: -f1)
same 'color-fixtures starts outside the gate' yes "$([ -n "$start_color" ] && [ "$start_color" -lt "$guard_line" ] && echo yes)"

printf '\n%s passed, %s failed\n' "$passed" "$failed"
[ "$failed" -eq 0 ]
