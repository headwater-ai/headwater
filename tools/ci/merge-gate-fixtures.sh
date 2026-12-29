#!/bin/sh
# SPDX-License-Identifier: Apache-2.0
#
# What holds `tools/ci/merge-gate.sh` (#2630), and what holds each place of
# `.github/workflows/ci.yml` that reads one of its three outputs. The gate
# moves four suites of the `headwater` job from every branch push to the push
# run on `main`. It skips fourteen script suites on a change that names no
# path of the tools run set, and the JDK and the JetBrains suite on a change
# that names no path of the JetBrains run set (#2714).
#
#     sh tools/ci/merge-gate-fixtures.sh
#
# The decisive case of `after_merge` is a `push` to `refs/heads/main`, which
# must write `after_merge=true`. A gate that writes `false` there skips the
# four suites on every run of every commit. Both required checks stay green,
# and `tools/ci/release-gate.sh` passes a commit on which the suites never
# ran, because it reads the conclusion of a run and not its steps
# (HW-PD-0036).
#
# The decisive case of the path outputs is a branch whose first commit changes
# `tools/run/x.sh` and whose head commit changes only `docs/a.md`. A push to
# that branch must write `tools=true`. A gate that reads the last push, or
# `HEAD^`, and not the merge base with `origin/main`, writes `false` there,
# and a change to a script merges with its suite unrun. The cases beside it
# hold that a push to `main` reads no path, that each path of the run set runs
# the suites, that a look-alike path does not, and that each error runs them.
#
# The decisive case of `jetbrains` is one commit that names one document. A
# push of it to `main` must write `jetbrains=true`, and a push of it to a
# branch must write `jetbrains=false`. A skipped step leaves the check green,
# so a gate that writes `false` on `main` takes the suite away in silence.
#
# The last table reads the workflow with PyYAML, because a branch never
# takes the path of `main` in its own CI: the tree passes, and a copy with one
# edit is refused. The edits are the ways the workflow can stop honoring the
# gate. A moved step with no condition runs on every push again. A condition
# of `== 'true'` skips the step when the gate wrote nothing. A start of
# `color-fixtures` that the gate skips, beside a wait that it does not, fails
# the job, because a wait on a name that nothing started fails
# (`tools/ci/beside.sh`). A sixth step with the condition takes away a check
# that nobody ruled on. For the path outputs the edits are a `tools` condition
# on a step that this suite does not declare, and a step of the `engine` job
# that reads the gate. For `jetbrains` they are also a JDK step and a suite
# step that disagree: with no JDK step, the suite runs on whatever Java the
# runner has.
#
# No step of the `engine` job reads the gate. An `engine` output that skipped
# the engine steps by path was built and removed on 2026-12-24, and the header
# of `tools/ci/merge-gate.sh` says why. So `Format`, `Lint` and `Test` carry
# no condition, as `Build the engine` of the `build` job and the three steps
# of the `headwater` job on the required path do, and this suite refuses a
# gate step or an `engine` output in the `engine` job.
#
# The same table holds the cut of the check `headwater check (advisory)` into
# jobs (#2680, HW-PD-0037). The `verdict` job carries the required name, and
# `build`, `headwater` and `site` hold the steps. The decisive case is a copy
# of the workflow whose `verdict` job does not wait for `site`: a site step
# can then fail under a green required check. The table refuses it, and it
# refuses every job with steps that the verdict step does not name, by a
# rule and not by a list, so a job that somebody adds later is held too. The
# verdict job has no `needs:`, because a job that waits there has no check
# run until its jobs end, and the table refuses one that does. The other
# cases beside it are a verdict job that can skip, a second job with the
# required name, a job of the check on the pool, a job that can fail and
# report `success`, and a check of the site block that no step of `site`
# runs, and a checkout of `headwater` or of `site` with no history.
# `tools/ci/verdict-fixtures.sh` holds the two scripts that the job runs.
#
# It needs `python3` with PyYAML for the last table, `git` for the path cases,
# and `awk` and `sed`. It writes only under a temporary directory.

set -u

root=$(cd "$(dirname "$0")/../.." && pwd)
tool="$root/tools/ci/merge-gate.sh"
workflow="$root/.github/workflows/ci.yml"

[ -f "$tool" ] || {
  printf 'no gate at %s, so no case below can run.\n' "$tool" >&2
  exit 1
}

. "$root/tools/repo/scratch.sh"
scratch=$(mktemp -d) || exit 1
scratch_root "$scratch" || exit 1
trap 'scratch_rm "$scratch"' EXIT HUP INT TERM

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

# The four suites the gate decides. The gate names each one in its summary
# line, and the workflow conditions the step that runs each one.
suites='.githooks/fixtures.sh tools/engine/color-fixtures.sh .claude/hooks/fixtures.sh tools/site/figures-fixtures.sh'

# The checks of the `site` job, one line of a `run:` each (#2680). The site
# block ran in the `headwater` job until the check was cut into jobs, and a
# check that no step of the `site` job runs is a check that left the required
# path with no ruling. A step is found by what it runs, so a renamed step
# passes. Three of the lines are the first line of an inline check.
site_checks='sh tools/site/export-site-src.sh
python3 -m mkdocs build --strict
moved=$(git status --porcelain -- site/)
cp .headwater/corpus.json .headwater/site-build/corpus.json
python3 tools/site/check-site-canonical.py .headwater/site-build
python3 tools/site/check-site-canonical.py site
sh tools/site/site-canonical-fixtures.sh
sh tools/site/refresh-crawler-files.sh --check
sh tools/site/refresh-site-tokens.sh --check
sh tools/site/refresh-figures.sh --check
python3 tools/site/render-tutorial.py --check
sh tools/site/render-tutorial-fixtures.sh
sh tools/site/assemble-site.sh --check
sh tools/site/refresh-figures.sh --into .headwater/site-deploy
sh tools/site/check-site-figures.sh .headwater/site-deploy
sh tools/ci/beside.sh start site-console python3 tools/site/check-site-console.py
sh tools/site/check-site-footer.sh "$footer_site"
sh tools/site/site-footer-fixtures.sh
sh tools/site/check-site-asset-size.sh .headwater/site-deploy
sh tools/site/site-asset-size-fixtures.sh
python3 tools/site/check-site-noindex.py .headwater/site-deploy
sh tools/site/site-noindex-fixtures.sh
sh tools/site/site-indexnow-fixtures.sh
python3 tools/site/check-site-links.py .headwater/site-deploy
sh tools/site/site-links-fixtures.sh
python3 tools/site/check-site-redirects.py .headwater/site-deploy --base "$(git merge-base origin/main HEAD)"
sh tools/site/site-redirects-fixtures.sh
for entry in sorted(os.listdir("site")):
python3 tools/site/check-site-fragments.py
sh tools/site/site-fragments-fixtures.sh
sh tools/ci/beside.sh wait site-console || status=$?
sh tools/site/site-console-fixtures.sh || status=$?
python3 tools/site/check-site-analytics.py site || status=$?
sh tools/site/site-analytics-fixtures.sh || status=$?
python3 tools/site/review-site.py site || status=$?
sh tools/site/site-review-fixtures.sh || status=$?
sh tools/site/site-figures-fixtures.sh'

# The script suites that the `tools` output decides. Each one passes in a copy
# of this tree that holds `tools/`, `.githooks/`, `.claude/` and `.github/`
# and nothing else, where the copy is a git repository with one commit,
# because `tools/run/shadow-mine-fixtures.sh` needs one. So each runs no built
# engine and needs no file outside the tools run set. Run a suite in such a
# copy before you add it here.
tools_suites='tools/run/run-dir-fixtures.sh tools/run/supervise-fixtures.sh tools/repo/retire-worktree-fixtures.sh tools/probe/campaign-drive-fixtures.sh tools/probe/grader-check-fixtures.sh tools/ci/beside-fixtures.sh tools/ci/route-fixtures.sh tools/run/run-census-fixtures.sh tools/run/shadow-capture-fixtures.sh tools/run/shadow-mine-fixtures.sh tools/run/relevance-grade-fixtures.sh tools/run/rerank-experiment-fixtures.sh tools/site/fetch-apt-fixtures.sh tools/site/site-live-fixtures.sh'

# --- the gate ----------------------------------------------------------------

out="$scratch/output"
sum="$scratch/summary"
mkdir "$scratch/empty"

# Run the gate in the directory $1 with EVENT=$2 and GITHUB_REF=$3, where
# `unset` leaves the variable out of the environment. Sets `status`, `got`
# (every line the gate wrote to the output file, joined by spaces), `log` and
# `summary`. The three `GIT_` variables go, because a hook that runs this suite
# sets them, and the gate would then read the repository of the hook.
gate_in() {
  : >"$out"
  : >"$sum"
  (
    unset EVENT GITHUB_REF GIT_DIR GIT_WORK_TREE GIT_INDEX_FILE
    [ "$2" = unset ] || { EVENT=$2; export EVENT; }
    [ "$3" = unset ] || { GITHUB_REF=$3; export GITHUB_REF; }
    cd "$1" && GITHUB_OUTPUT="$out" GITHUB_STEP_SUMMARY="$sum" sh "$tool"
  ) >"$scratch/log" 2>&1
  status=$?
  got=$(tr '\n' ' ' <"$out" | sed 's/ $//')
  log=$(cat "$scratch/log")
  summary=$(cat "$sum")
}

# `gate <event> <ref>`: the gate in a directory that is no git repository.
# Every case of the first table runs there, so each one also holds that the
# gate writes `true` for each path output when it can read no history.
gate() { gate_in "$scratch/empty" "$1" "$2"; }

# `row <case> <event> <ref> <true|false>`: the gate exits 0, writes the three
# output lines, prints three lines, and writes the summary line of the four
# suites only on `false`. It writes no summary line for a path output,
# because each is `true` where there is no history.
row() {
  gate "$2" "$3"
  same "$1: exit 0" 0 "$status"
  same "$1: writes after_merge=$4, each path output true, and no other line" "after_merge=$4 tools=true jetbrains=true" "$got"
  same "$1: prints one line for each output" 3 "$(printf '%s\n' "$log" | grep -c .)"
  if [ "$4" = true ]; then
    same "$1: writes no summary line" '' "$summary"
  else
    same "$1: writes one summary line" 1 "$(printf '%s\n' "$summary" | grep -c .)"
    for s in $suites; do
      same "$1: the summary names $s" 1 "$(printf '%s\n' "$summary" | grep -c -F "\`$s\`")"
    done
    same "$1: the summary says where the suites run" 1 "$(printf '%s\n' "$summary" | grep -c -F 'The push run on `main` runs them')"
  fi
}

printf '# the decisive case of after_merge: a push to main runs the four suites\n'
row 'a push to refs/heads/main' push refs/heads/main true

printf '# before a merge the four suites do not run\n'
row 'a push to a branch' push refs/heads/build/2630-slice-b false
row 'a push to a branch whose name ends in main' push refs/heads/not/main false
row 'a push to a branch named refs/heads/main-2' push refs/heads/main-2 false
row 'a push of a tag named main' push refs/tags/main false
row 'a pull request of this repository' pull_request refs/pull/7/merge false
row 'a pull request of a fork, which has no push run here' pull_request refs/pull/8/merge false
row 'a pull request event that names main as its ref' pull_request refs/heads/main false

printf '# every other event, and every value the gate cannot read, runs them\n'
row 'a merge_group run' merge_group refs/heads/gh-readonly-queue/main/pr-1 true
row 'a workflow_dispatch run on a branch' workflow_dispatch refs/heads/some-branch true
row 'a schedule run' schedule refs/heads/main true
row 'a pull_request_target run' pull_request_target refs/heads/main true
row 'an event named PUSH, which is not the event push' PUSH refs/heads/some-branch true
row 'an unset EVENT' unset refs/heads/some-branch true
row 'an empty EVENT' '' refs/heads/some-branch true
row 'a push with an unset GITHUB_REF' push unset true
row 'a push with an empty GITHUB_REF' push '' true

printf '# the gate appends, and it does not need the two files\n'
gate push refs/heads/some-branch
printf 'other=1\n' >"$out"
(cd "$scratch/empty" && EVENT=push GITHUB_REF=refs/heads/some-branch GITHUB_OUTPUT="$out" GITHUB_STEP_SUMMARY="$sum" sh "$tool") >/dev/null 2>&1
same 'a line another writer put in the output file stays' 'other=1 after_merge=false tools=true jetbrains=true' "$(tr '\n' ' ' <"$out" | sed 's/ $//')"
log=$(cd "$scratch/empty" && EVENT=push GITHUB_REF=refs/heads/some-branch GITHUB_OUTPUT= GITHUB_STEP_SUMMARY= sh "$tool" 2>&1)
same 'with no GITHUB_OUTPUT and no GITHUB_STEP_SUMMARY the gate still exits 0' 0 "$?"
same '  and it prints its three lines and no error' 3 "$(printf '%s\n' "$log" | grep -c .)"
same 'the gate leaves no file in the directory it runs in' '' "$(ls -A "$scratch/empty")"

# --- the paths of a change ---------------------------------------------------

# Every repository below is a scratch one. `origin/main` is a ref that the
# suite writes by hand, so no case reaches a remote.
unset GIT_DIR GIT_WORK_TREE GIT_INDEX_FILE

commit() {
  mkdir -p "$(dirname "$1")"
  echo "$2" >>"$1"
  git add "$1"
  git commit --quiet -m "change $1"
}

# `fresh <directory>`: a new repository there, and the suite moves into it.
fresh() {
  git init --quiet --initial-branch=main "$1"
  cd "$1" || exit 1
  git config user.email fixture@example.invalid
  git config user.name 'Merge Gate Fixture'
  git config commit.gpgsign false
}

# `change <branch> <path>`: a branch off `origin/main` whose one commit
# changes <path>.
change() {
  git checkout --quiet -b "$1" origin/main
  commit "$2" 'a change'
}

repo="$scratch/repo"
fresh "$repo"
commit tools/run/x.sh base
commit engine/crates/x/src/lib.rs base
commit docs/a.md base
git update-ref refs/remotes/origin/main HEAD

# `paths <case> <branch> <event> <ref> <after_merge> <tools> <jetbrains>`: the
# gate on <branch> of the repository above exits 0 and writes the three lines.
paths() {
  git checkout --quiet "$2" || {
    failed=$((failed + 1))
    printf '  FAIL %s: no branch %s\n' "$1" "$2"
    return
  }
  gate_in "$repo" "$3" "$4"
  same "$1: exit 0" 0 "$status"
  same "$1" "after_merge=$5 tools=$6 jetbrains=$7" "$got"
}

# The decisive shape: a tools path changed in the first commit of the branch,
# and the head commit, which is all a later push adds, changes one document.
git checkout --quiet -b tools-then-docs origin/main
commit tools/run/x.sh 'first commit'
commit docs/a.md 'head commit'

change docs-only docs/a.md
git checkout --quiet -b at-main origin/main

# A rename out of `tools/`. Git's rename detection prints only the new path,
# so a gate that reads it sees `docs/x.sh` and nothing under `tools/`.
git checkout --quiet -b rename-out origin/main
git mv tools/run/x.sh docs/x.sh
git commit --quiet -m 'move a script out'

git checkout --quiet -b delete-tools origin/main
git rm --quiet tools/run/x.sh
git commit --quiet -m 'delete a script'

printf '# the decisive case of the paths: a tools path in an earlier commit of the branch\n'
paths 'a tools path in the first commit and a document in the head commit, on a push' tools-then-docs push refs/heads/tools-then-docs false true false
same '  the line of the tools output names the path' 1 "$(printf '%s\n' "$log" | grep -c -F ' tools/run/x.sh ')"
same '  no summary line says that the script suites did not run' 0 "$(printf '%s\n' "$summary" | grep -c -F 'script suites')"
paths 'the same branch on a pull request event' tools-then-docs pull_request refs/pull/7/merge false true false

printf '# a push to main reads no path, whatever the change is\n'
paths 'a push to refs/heads/main whose change names one document' docs-only push refs/heads/main true true true
paths 'a push to refs/heads/main whose change names no path' at-main push refs/heads/main true true true
paths 'a workflow_dispatch run on a branch that changes one document' docs-only workflow_dispatch refs/heads/docs-only true true true
mkdir "$scratch/bin"
real_git=$(command -v git)
cat >"$scratch/bin/git" <<WRAPPER
#!/bin/sh
echo "\$*" >>"$scratch/git-calls"
exec "$real_git" "\$@"
WRAPPER
chmod +x "$scratch/bin/git"
: >"$scratch/git-calls"
(PATH="$scratch/bin:$PATH" EVENT=push GITHUB_REF=refs/heads/main GITHUB_OUTPUT="$out" sh "$tool") >/dev/null 2>&1
same 'a push to main runs no git command' 0 "$(grep -c . "$scratch/git-calls")"
(PATH="$scratch/bin:$PATH" EVENT=push GITHUB_REF=refs/heads/docs-only GITHUB_OUTPUT="$out" sh "$tool") >/dev/null 2>&1
same 'a push to a branch runs git twice, so the case above can see a call' 2 "$(grep -c . "$scratch/git-calls")"

printf '# a change that names no path of a run set skips the steps of that set\n'
paths 'a branch that changes one document' docs-only push refs/heads/docs-only false false false
same '  it prints one line for each output' 3 "$(printf '%s\n' "$log" | grep -c .)"
same '  it writes one summary line for each output' 3 "$(printf '%s\n' "$summary" | grep -c .)"
same '  one summary line names the script suites' 1 "$(printf '%s\n' "$summary" | grep -c -F 'script suites')"
same '  no summary line names the required check Engine tests' 0 "$(printf '%s\n' "$summary" | grep -c -F 'Engine tests')"
same '  one summary line names the JetBrains suite' 1 "$(printf '%s\n' "$summary" | grep -c -F 'JetBrains')"
same '  each of the three says where the steps run' 3 "$(printf '%s\n' "$summary" | grep -c -F 'The push run on `main` runs them')"
paths 'the same branch on a pull request event' docs-only pull_request refs/pull/7/merge false false false
paths 'a branch with no commit of its own' at-main push refs/heads/at-main false false false
paths 'a rename of a file out of tools/' rename-out push refs/heads/rename-out false true false
paths 'a file deleted under tools/' delete-tools push refs/heads/delete-tools false true false

# The gate reads commits, from the merge base to `HEAD`. A file that is
# changed in the work tree and not committed is no part of what merges.
git checkout --quiet docs-only
echo 'not committed' >>tools/run/x.sh
gate_in "$repo" push refs/heads/docs-only
same 'a tools path changed in the work tree and not committed, on a branch that changes one document' 'after_merge=false tools=false jetbrains=false' "$got"
git checkout --quiet -- tools/run/x.sh

printf '# each path of the tools run set runs the script suites, and no other path does\n'
n=0
while read -r path tools jetbrains; do
  n=$((n + 1))
  change "p-$n" "$path"
  paths "a change to $path" "p-$n" push "refs/heads/p-$n" false "$tools" "$jetbrains"
  [ "$tools" = false ] || same "  the line of the tools output names $path" 1 "$(printf '%s\n' "$log" | grep -c -F "the script suites run, because this change names $path ")"
done <<'ROWS'
tools/ci/toolchain.sh true false
tools/hw-cargo true false
tools/run/run-dir.sh true false
tools/X.sh true false
tools/.x true false
tools/probe/arms/hooks/.claude/settings.json true false
.githooks/merge-regenerate true false
.claude/agents/hw-build.md true false
.claude/settings.json true false
.github/workflows/ci.yml true true
.github/ISSUE_TEMPLATE/issue.md true false
engine/Cargo.toml false false
engine/crates/x/src/lib.rs false false
docs/spec/check-layer.md false false
docs/tools/ci/x.md false false
.headwater/ids/pd/HW-PD-0001 false false
.headwater/taxonomy.lock false false
.gitattributes false false
.agents/skills/a/SKILL.md false false
.codex/hooks.json false false
AGENTS.md false false
README.md false false
mkdocs.yml false false
site/index.html false false
taxonomy-source/a/bundle.yml false false
integrations/vscode/package.json false false
ROWS
git checkout --quiet -b docs-then-tools origin/main
commit docs/a.md 'a document'
commit docs/z.md 'another'
commit tools/run/x.sh 'a script'
commit tools/run/y.sh 'another script'
paths 'two documents and two scripts' docs-then-tools push refs/heads/docs-then-tools false true false
same '  the line of the tools output names the first script, as git orders them' 1 "$(printf '%s\n' "$log" | grep -c -F ' tools/run/x.sh ')"

printf '# a path that only looks like a path of the tools run set skips the script suites\n'
n=0
while read -r path; do
  n=$((n + 1))
  change "l-$n" "$path"
  paths "a change to $path" "l-$n" push "refs/heads/l-$n" false false false
done <<'ROWS'
xtools/a
TOOLS/a
tools.md
site/tools/x.sh
.githooksx/a
.githooks.md
x.githooks/a
.claudex/a
.claude.json
x/.claude/a
.githubx/a
.GITHUB/a
x.github/a
xgithub/a
xclaude/a
xgithooks/a
ROWS

printf '# the JetBrains run set: the plugin, the server that it asks, and the workflow file\n'
# The decisive case: one commit that names one document, on `main` and on a
# branch. A skipped step leaves the check green, so nothing else shows it.
paths 'a document pushed to main runs the JDK and the JetBrains suite' docs-only push refs/heads/main true true true
paths 'the same commit pushed to a branch skips both' docs-only push refs/heads/docs-only false false false
n=0
while read -r path tools jetbrains; do
  n=$((n + 1))
  change "j-$n" "$path"
  paths "a change to $path" "j-$n" push "refs/heads/j-$n" false "$tools" "$jetbrains"
  same "  the line of the jetbrains output says so for $path" 1 "$(printf '%s\n' "$log" | if [ "$jetbrains" = true ]; then grep -c -F "the JDK and the JetBrains suite run, because this change names $path "; else grep -c -F 'the JDK and the JetBrains suite do not run'; fi)"
  same "  a summary line names the JetBrains suite only when it skips, for $path" "$([ "$jetbrains" = true ] && echo 0 || echo 1)" "$(printf '%s\n' "$summary" | grep -c -F 'JetBrains')"
done <<'ROWS'
integrations/jetbrains/test/ClientTest.java false true
integrations/jetbrains/README.md false true
integrations/jetbrains/.x false true
engine/crates/query/src/mcp.rs false true
engine/crates/query/src/a/b.rs false true
engine/crates/api/src/lib.rs false true
engine/crates/api/src/live.rs false true
integrations/jetbrainsx/a false false
integrations/jetbrains.md false false
integrations/JetBrains/a false false
xintegrations/jetbrains/a false false
docs/integrations/jetbrains/a false false
engine/crates/query/Cargo.toml false false
engine/crates/query/fixtures/x false false
engine/crates/query/tests/mcp.rs false false
engine/crates/queryx/src/a.rs false false
engine/crates/query/srcx/a.rs false false
engine/crates/api/fixtures/x false false
engine/crates/apix/src/a.rs false false
engine/crates/api/srcx/a.rs false false
engine/crates/cli/src/main.rs false false
docs/engine/crates/query/src/x.rs false false
docs/engine/crates/api/src/x.rs false false
.github/workflows/integrations-jetbrains.yml true false
.github/workflows/ci.yml.bak true false
.github/workflows/ci-yml true false
xgithub/workflows/ci.yml false false
docs/.github/workflows/ci.yml false false
ROWS
git checkout --quiet -b plugin-then-docs origin/main
commit integrations/jetbrains/a 'first commit'
commit docs/a.md 'head commit'
paths 'a plugin path in the first commit and a document in the head commit, on a push' plugin-then-docs push refs/heads/plugin-then-docs false false true
paths 'the same branch on a pull request event' plugin-then-docs pull_request refs/pull/7/merge false false true
git checkout --quiet -b plugin-and-tools origin/main
commit integrations/jetbrains/a 'a plugin file'
commit tools/run/x.sh 'a script'
paths 'a plugin path and a tools path' plugin-and-tools push refs/heads/plugin-and-tools false true true

# A move and a delete need the file on `origin/main`, so these two branches
# leave from a base of their own.
git checkout --quiet -b plugin-base origin/main
commit integrations/jetbrains/a base
main_was=$(git rev-parse refs/remotes/origin/main)
git update-ref refs/remotes/origin/main HEAD
git checkout --quiet -b plugin-rename origin/main
git mv integrations/jetbrains/a docs/plugin.md
git commit --quiet -m 'move a file out of the plugin'
paths 'a rename of a file out of integrations/jetbrains/' plugin-rename push refs/heads/plugin-rename false false true
git checkout --quiet -b plugin-delete origin/main
git rm --quiet integrations/jetbrains/a
git commit --quiet -m 'delete a file of the plugin'
paths 'a file deleted under integrations/jetbrains/' plugin-delete push refs/heads/plugin-delete false false true
git update-ref refs/remotes/origin/main "$main_was"

printf '# a name git quotes is read as a path of the set, and a non-ASCII name is read as it is\n'
change always-quoted 'docs/a"b.md'
paths 'a name with a double quote, which the gate cannot read' always-quoted push refs/heads/always-quoted false true true
change plain-non-ascii "docs/$(printf '\303\251').md"
paths 'a non-ASCII name under docs/' plain-non-ascii push refs/heads/plain-non-ascii false false false
change tools-non-ascii "tools/$(printf '\303\251').sh"
paths 'a non-ASCII name under tools/' tools-non-ascii push refs/heads/tools-non-ascii false true false

printf '# a name that is not valid UTF-8 is read as its bytes, in a UTF-8 locale too\n'
# In a UTF-8 locale GNU grep takes a line that is not valid UTF-8 for binary
# data, prints no path, and stops at it. So the gate matches bytes.
change tools-not-utf8 "tools/$(printf 'x\377').sh"
git checkout --quiet -b tools-not-utf8-and-plain tools-not-utf8
commit tools/zz.sh 'an ordinary path, which git orders after the other'
change docs-not-utf8 "docs/$(printf 'x\377').md"
had_locale=${LC_ALL-unset}
LC_ALL=C.UTF-8
export LC_ALL
same 'this host has the locale C.UTF-8, so the three cases below can fail' UTF-8 "$(locale charmap 2>/dev/null)"
paths 'a name under tools/ that is not valid UTF-8, in a UTF-8 locale' tools-not-utf8 push refs/heads/tools-not-utf8 false true false
paths 'that name and an ordinary tools path after it, in a UTF-8 locale' tools-not-utf8-and-plain push refs/heads/tools-not-utf8-and-plain false true false
paths 'a name under docs/ that is not valid UTF-8, in a UTF-8 locale' docs-not-utf8 push refs/heads/docs-not-utf8 false false false
if [ "$had_locale" = unset ]; then unset LC_ALL; else LC_ALL=$had_locale; fi

printf '# the gate decides the same from a list of paths on standard input, and writes no output file\n'
# `sh tools/ci/merge-gate.sh --paths` is how a count over many commits is
# made. It reads no event and no history.
listed() { (cd "$scratch/empty" && printf '%s\n' "$@" | GITHUB_OUTPUT="$out" GITHUB_STEP_SUMMARY="$sum" sh "$tool" --paths 2>&1 | tr '\n' ' ' | sed 's/ $//'); }
: >"$out"
: >"$sum"
same 'one document' 'tools=false jetbrains=false' "$(listed docs/a.md)"
same 'a document and a tools path' 'tools=true jetbrains=false' "$(listed docs/a.md tools/run/run-dir.sh)"
same 'an engine source' 'tools=false jetbrains=false' "$(listed engine/crates/x/src/lib.rs)"
same 'a document and a plugin path' 'tools=false jetbrains=true' "$(listed docs/a.md integrations/jetbrains/a)"
same 'a name that git quoted, which the gate cannot read' 'tools=true jetbrains=true' "$(listed '"docs/a\"b.md"')"
same 'no path at all' 'tools=false jetbrains=false' "$(cd "$scratch/empty" && sh "$tool" --paths </dev/null 2>&1 | tr '\n' ' ' | sed 's/ $//')"
same 'the list mode wrote no line to the output file or the summary' '' "$(cat "$out" "$sum")"

# A `git diff` that fails. The wrapper passes every other call to git, so the
# merge base is found and the diff alone fails.
printf '# each error runs the steps of both path outputs\n'
cat >"$scratch/bin/git" <<WRAPPER
#!/bin/sh
for a in "\$@"; do
  [ "\$a" = diff ] && exit 129
done
exec "$real_git" "\$@"
WRAPPER
git checkout --quiet docs-only
: >"$out"
(PATH="$scratch/bin:$PATH" EVENT=push GITHUB_REF=refs/heads/docs-only GITHUB_OUTPUT="$out" sh "$tool") >/dev/null 2>&1
same 'a git diff that fails runs them' 'after_merge=false tools=true jetbrains=true' "$(tr '\n' ' ' <"$out" | sed 's/ $//')"

bare="$scratch/no-origin"
fresh "$bare"
commit docs/a.md base
git checkout --quiet -b feature
commit docs/a.md 'a change'
gate_in "$bare" push refs/heads/feature
same 'a repository with no origin/main runs them' 'after_merge=false tools=true jetbrains=true' "$got"
same '  and the gate exits 0' 0 "$status"
same '  and it writes no summary line for a path output' 1 "$(printf '%s\n' "$summary" | grep -c .)"

unrelated="$scratch/unrelated"
fresh "$unrelated"
commit docs/a.md base
git update-ref refs/remotes/origin/main HEAD
git checkout --quiet --orphan stranger
git rm --quiet -r --cached . >/dev/null
commit docs/z.md 'no shared history'
gate_in "$unrelated" push refs/heads/stranger
same 'a branch with no merge base runs them' 'after_merge=false tools=true jetbrains=true' "$got"
cd "$root" || exit 1

# --- the workflow ------------------------------------------------------------

# `wiring <file>` prints one line for each way the workflow at <file> does not
# honor the gate, and nothing when it does.
wiring_py='
import shlex
import sys
try:
    import yaml
except ImportError:
    print("PyYAML is not installed, so the workflow cannot be read")
    sys.exit(0)
COND = "steps.merge_gate.outputs.after_merge != \x27false\x27"
JOB_IF = "${{ !cancelled() && (github.event_name == \x27push\x27 || github.event_name == \x27merge_group\x27 || github.event.pull_request.head.repo.full_name != github.repository) }}"
NAMES = (("engine", "Engine tests"), ("verdict", "headwater check (advisory)"))
EVENT_TERM = "(github.event_name == \x27push\x27 || github.event_name == \x27merge_group\x27 || github.event.pull_request.head.repo.full_name != github.repository)"
DOWN_IF = "${{ !cancelled() && needs.build.result == \x27success\x27 && " + EVENT_TERM + " }}"
NO_STEP_OF_THE_CHECK = ("route", "engine", "verdict")
# The path that `cargo build --release` writes in CI, in two parts: this suite
# runs no engine, and `tools/repo/engine-resolver-fixtures.sh` reads the whole
# literal as a script that runs one profile and skips the other.
BINARY = "engine/target/" + "release/headwater"
SITE = sys.argv[3].split("\n")
MOVED = ("sh .githooks/fixtures.sh", "sh tools/ci/beside.sh wait color-fixtures", "sh .claude/hooks/fixtures.sh", "sh tools/site/figures-fixtures.sh")
START = "sh tools/ci/beside.sh start color-fixtures sh tools/engine/color-fixtures.sh"
GUARD = "if [ \"$AFTER_MERGE\" != false ]; then"
COND_T = "steps.merge_gate.outputs.tools != \x27false\x27"
TOOLS = sys.argv[2].split()
COND_J = "steps.merge_gate.outputs.jetbrains != \x27false\x27"
JAVA = "java integrations/jetbrains/test/RunTests.java"
REQUIRED = (("engine", "Format"), ("engine", "Lint"), ("engine", "Test"), ("build", "Build the engine"), ("headwater", "The committed lock is what the sources resolve to"), ("headwater", "Every projection is what this corpus produces"), ("headwater", "Check this corpus"))
try:
    with open(sys.argv[1]) as f:
        doc = yaml.safe_load(f)
except Exception as e:
    print("ci.yml cannot be read: " + str(e).splitlines()[0])
    sys.exit(0)
jobs = doc.get("jobs") if isinstance(doc, dict) else None
if not isinstance(jobs, dict):
    print("ci.yml has no jobs")
    sys.exit(0)
on = doc.get(True, doc.get("on"))
push = on.get("push") if isinstance(on, dict) else None
if not isinstance(push, dict) or push.get("branches") != ["**"] or len(push) != 1:
    print("the push trigger of ci.yml is not every branch and nothing else, so a push to `main` can start no run of the four suites")
def steps_of(job):
    j = jobs.get(job)
    s = j.get("steps") if isinstance(j, dict) else None
    return [st for st in s if isinstance(st, dict)] if isinstance(s, list) else []
def run_of(st):
    return str(st.get("run", "")).strip()
for job, name in NAMES:
    j = jobs.get(job)
    if not isinstance(j, dict):
        print("ci.yml has no job `" + job + "`")
        continue
    if j.get("name") != name:
        print("the job `" + job + "` is named `" + str(j.get("name")) + "` and not `" + name + "`, which is the required check the ruleset names")
    if "continue-on-error" in j:
        print("the job `" + job + "` carries `continue-on-error`, so a suite can fail on `main` and the run stays green")
    if j.get("if") != JOB_IF:
        print("the job-level condition of `" + job + "` changed, and a required job that skips is not a success (HW-PD-0030)")
    if len([k for k in jobs if isinstance(jobs[k], dict) and jobs[k].get("name") == name]) > 1:
        print("more than one job of ci.yml is named `" + name + "`, and the ruleset reads one check of that name")
# The jobs that hold a step of the check `headwater check (advisory)`: every
# job with steps but the router, the engine tests and the verdict itself
# (HW-PD-0037).
def as_list(v):
    return [str(x) for x in v] if isinstance(v, list) else ([] if v is None else [str(v)])
holders = [str(k) for k in jobs if isinstance(jobs[k], dict) and steps_of(k) and k not in NO_STEP_OF_THE_CHECK]
for job in jobs:
    if isinstance(jobs[job], dict) and "continue-on-error" in jobs[job] and job not in dict(NAMES):
        print("the job `" + str(job) + "` carries `continue-on-error`, so a step of it can fail and its result still reads `success`")
if "build" not in holders:
    print("ci.yml has no job `build` with steps, and that job builds the one engine binary of a run")
for job in holders:
    j = jobs[job]
    if not isinstance(j.get("name"), str) or "${{" in j["name"]:
        print("the name of the job `" + job + "` is not a literal (HW-PD-0015)")
    if "strategy" in j:
        print("the job `" + job + "` carries `strategy`, so the jobs of the run that it makes are not named `" + str(j.get("name")) + "`, and the wait never finds that name")
    if job == "build":
        if j.get("if") != JOB_IF:
            print("the job-level condition of `build` changed, and a job that skips runs no step")
        continue
    if j.get("if") != DOWN_IF:
        print("the job-level condition of `" + job + "` is not `" + DOWN_IF + "`, so it can run with no engine binary or skip on a failed router")
    if "build" not in as_list(j.get("needs")):
        print("the job `" + job + "` does not need `build`, so it can start before the engine binary exists")
    if j.get("runs-on") != "ubuntu-latest":
        print("the job `" + job + "` does not run on the literal `ubuntu-latest`, and a push run asks the self-hosted pool for one slot (HW-PD-0029, HW-PD-0037)")
    js = steps_of(job)
    down = [i for i, st in enumerate(js) if str(st.get("uses", "")).startswith("actions/download-artifact@")]
    if len(down) != 1 or "if" in js[down[0]] or "continue-on-error" in js[down[0]]:
        print("the job `" + job + "` does not download the engine binary in one step with no condition")
    else:
        w = js[down[0]].get("with") or {}
        if w.get("name") != "engine-binary" or w.get("path") != "engine/target/release":
            print("the download step of the job `" + job + "` does not put the artifact `engine-binary` in `engine/target/release`")
        after = js[down[0] + 1] if down[0] + 1 < len(js) else {}
        if ("chmod +x " + BINARY) not in [l.strip() for l in str(after.get("run", "")).splitlines()] or "if" in after:
            print("the step after the download of the job `" + job + "` does not run `chmod +x " + BINARY + "`, and an artifact keeps no mode")
        first = [i for i, st in enumerate(js) if BINARY in str(st.get("run", "")) or "resolve-engine" in str(st.get("run", ""))]
        if first and first[0] < down[0]:
            print("a step of the job `" + job + "` runs the engine binary before the download step")
bj = steps_of("build")
built = [i for i, st in enumerate(bj) if st.get("name") == "Build the engine"]
up = [i for i, st in enumerate(bj) if str(st.get("uses", "")).startswith("actions/upload-artifact@")]
if len(up) != 1 or "if" in bj[up[0]] or "continue-on-error" in bj[up[0]]:
    print("the job `build` does not upload the engine binary in one step with no condition")
else:
    w = bj[up[0]].get("with") or {}
    if w.get("name") != "engine-binary" or w.get("path") != BINARY or w.get("if-no-files-found") != "error":
        print("the upload step of the job `build` does not upload `" + BINARY + "` as `engine-binary`, or it passes when the file is absent")
    if built and up[0] < built[0]:
        print("the upload step of the job `build` comes before `Build the engine`")
v = jobs.get("verdict") if isinstance(jobs.get("verdict"), dict) else {}
if "needs" in v:
    print("the job `verdict` carries `needs`, so it has no check run until those jobs end, and until then a merge reads the skipped check of the pull_request run")
if v.get("runs-on") != "ubuntu-latest":
    print("the job `verdict` does not run on the literal `ubuntu-latest`")
# A `shell` or a variable that the verdict step does not carry itself reaches
# it from the job and from the workflow, so neither level sets one.
if "defaults" in doc:
    print("ci.yml carries `defaults` at the level of the workflow, so a default `shell` can discard the status of the verdict step")
if "defaults" in v:
    print("the job `verdict` carries `defaults`, so a default `shell` can discard the status of its step")
if "env" in v:
    print("the job `verdict` carries `env`, so its step reads a variable that the `env` of the step does not show")
top_env = doc.get("env") if isinstance(doc.get("env"), dict) else {}
for key in top_env:
    if str(key).startswith("VERDICT_"):
        print("the `env` of the workflow sets `" + str(key) + "`, which the wait reads, so the verdict step reads the jobs from another place or with other bounds")
perms = v.get("permissions")
if not isinstance(perms, dict) or perms.get("actions") != "read":
    print("the job `verdict` does not have the permission `actions: read`, so its step cannot read the jobs of the run")
vs = steps_of("verdict")
for st in vs:
    sparse = (st.get("with") or {}).get("sparse-checkout") if str(st.get("uses", "")).startswith("actions/checkout@") else None
    if sparse is not None:
        for path in ("tools/ci/verdict-wait.sh", "tools/ci/verdict.sh"):
            if path not in str(sparse).split():
                print("the checkout of the job `verdict` does not fetch `" + path + "`, which its step runs")
vruns = [st for st in vs if "run" in st]
try:
    words = shlex.split(run_of(vruns[0])) if len(vruns) == 1 else []
except ValueError:
    words = []
if len(vruns) != 1 or words[:2] != ["sh", "tools/ci/verdict-wait.sh"] or len(run_of(vruns[0]).splitlines()) != 1:
    print("the job `verdict` does not run `sh tools/ci/verdict-wait.sh` in its one `run:` step and nothing else")
else:
    named = {}
    for word in words[2:]:
        key, eq, name = word.partition("=")
        if not key or not eq or not name:
            print("the verdict step has the argument `" + word + "`, which is not `<key>=<job name>`")
        else:
            named[key] = name
    for job in holders:
        if job not in named:
            print("the verdict step does not name `" + job + "`, which holds steps of the check, so a red step of `" + job + "` leaves the required check green")
        elif named[job] != str(jobs[job].get("name")):
            print("the verdict step names `" + job + "` as `" + named[job] + "`, and the job is named `" + str(jobs[job].get("name")) + "`, so the wait never finds it")
    for job in named:
        if job not in holders:
            print("the verdict step names `" + job + "`, which holds no step of the check, so its result decides a check it has no step of")
    if vruns[0].get("env") != {"GH_TOKEN": "${{ github.token }}"}:
        print("the `env` of the verdict step is not `GH_TOKEN: ${{ github.token }}` alone, so the wait cannot read the jobs of this run, or it reads them from another place")
for job in ("headwater", "site"):
    outs = [st for st in steps_of(job) if str(st.get("uses", "")).startswith("actions/checkout@")]
    if len(outs) != 1 or (outs[0].get("with") or {}).get("fetch-depth") != 0:
        print("the job `" + job + "` does not check out with `fetch-depth: 0` in one step, so a step that reads `git merge-base origin/main HEAD` gets no base and passes on no change")
for st in vs:
    for key in ("if", "continue-on-error", "shell"):
        if key in st:
            print("a step of the job `verdict` carries `" + key + "`, so the verdict can skip or its status can be discarded")
ss = steps_of("site")
for line in SITE:
    at = [i for i, st in enumerate(ss) if line in [l.strip() for l in str(st.get("run", "")).splitlines()]]
    if len(at) != 1:
        print(str(len(at)) + " steps of the `site` job run `" + line + "`; one step runs each site check")
    elif "if" in ss[at[0]] or "continue-on-error" in ss[at[0]] or "shell" in ss[at[0]]:
        print("the step of the `site` job that runs `" + line + "` carries a condition, `continue-on-error` or `shell`")
def gate_of(job, the_step):
    js = steps_of(job)
    gates = [i for i, st in enumerate(js) if st.get("id") == "merge_gate"]
    if len(gates) != 1:
        print("the `" + job + "` job has " + str(len(gates)) + " steps with `id: merge_gate`, and each condition reads the output of exactly one")
        return None
    g = js[gates[0]]
    if run_of(g) != "sh tools/ci/merge-gate.sh":
        print(the_step + " does not run `sh tools/ci/merge-gate.sh` and nothing else")
    env = g.get("env") or {}
    if not isinstance(env, dict) or env.get("EVENT") != "${{ github.event_name }}":
        print(the_step + " does not set EVENT to `${{ github.event_name }}`, so the gate reads no event and never says skip")
    if "if" in g:
        print(the_step + " carries a condition, so it can skip and write nothing")
    return gates[0]
steps = steps_of("headwater")
gate_at = gate_of("headwater", "the `merge_gate` step")
checkouts = [st for st in steps[:gate_at or 0] if str(st.get("uses", "")).startswith("actions/checkout@")]
if not [st for st in checkouts if isinstance(st.get("with"), dict) and str(st["with"].get("fetch-depth")) == "0"]:
    print("no checkout with `fetch-depth: 0` comes before the `merge_gate` step, so the gate finds no `origin/main` and the script suites never skip")
if [st for st in steps_of("engine") if st.get("id") == "merge_gate"]:
    print("the `engine` job has a step with `id: merge_gate`, and no step of that job reads the gate: a path rule skipped the engine steps on no real change (tools/ci/merge-gate.sh)")
allowed_tools = []
for run in TOOLS:
    at = [i for i, st in enumerate(steps) if ("sh " + run) in [l.strip() for l in str(st.get("run", "")).splitlines()] or ("sh " + run + " || status=$?") in [l.strip() for l in str(st.get("run", "")).splitlines()]]
    if len(at) != 1:
        print(str(len(at)) + " steps of the `headwater` job run `sh " + run + "`; one step runs each script suite that the `tools` output decides")
        continue
    st = steps[at[0]]
    allowed_tools.append(id(st))
    if "if" not in st:
        print("the step that runs `sh " + run + "` carries no condition, so the suite runs on a change that names no tools path")
    elif st.get("if") != COND_T:
        print("the step that runs `sh " + run + "` skips on `" + str(st.get("if")) + "` and not on `" + COND_T + "`")
    if "continue-on-error" in st:
        print("the step that runs `sh " + run + "` carries `continue-on-error`, so the suite can fail on `main` and the run stays green")
    if "shell" in st:
        print("the step that runs `sh " + run + "` carries `shell`, and a shell of its own can discard the status of the suite")
    lines = [l.strip() for l in str(st.get("run", "")).splitlines() if l.strip()]
    kept = "sh " + run + " || status=$?"
    if kept in lines and ([l for l in lines[lines.index(kept) + 1:] if l.startswith("status=")] or lines[-1] != "exit \"$status\""):
        print("the step that runs `sh " + run + "` sets `status` again after the suite or does not end on `exit \"$status\"`, so the status of the suite is discarded")
    if gate_at is not None and at[0] < gate_at:
        print("the step that runs `sh " + run + "` comes before the `merge_gate` step, so it reads an output that nothing wrote yet")
# The JDK and the suite that runs on it skip together. Each is found by what
# it does, so a renamed step passes.
allowed_jetbrains = []
jdk = [i for i, st in enumerate(steps) if str(st.get("uses", "")).startswith("actions/setup-java@")]
java = [i for i, st in enumerate(steps) if run_of(st) == JAVA]
for at, what in ((jdk, "the JDK step"), (java, "the JetBrains suite step")):
    if len(at) != 1:
        print(str(len(at)) + " steps of the `headwater` job are " + what + "; one step sets up a JDK, and one runs `" + JAVA + "` and nothing else")
        continue
    st = steps[at[0]]
    allowed_jetbrains.append(id(st))
    if "if" not in st:
        print(what + " carries no condition, so it runs on a change that names no path of the JetBrains run set")
    elif st.get("if") != COND_J:
        print(what + " skips on `" + str(st.get("if")) + "` and not on `" + COND_J + "`, so it can skip on `main` or run without the other")
    if "continue-on-error" in st:
        print(what + " carries `continue-on-error`, so it can fail on `main` and the run stays green")
    if "shell" in st:
        print(what + " carries `shell`, and a shell of its own can discard its status")
    if gate_at is not None and at[0] < gate_at:
        print(what + " comes before the `merge_gate` step, so it reads an output that nothing wrote yet")
if len(jdk) == 1 and len(java) == 1 and java[0] < jdk[0]:
    print("the JetBrains suite step comes before the JDK step, so the suite runs on the Java of the runner")
allowed = []
for run in MOVED:
    at = [i for i, st in enumerate(steps) if run_of(st) == run]
    if len(at) != 1:
        print(str(len(at)) + " steps of the `headwater` job run `" + run + "` and nothing else; one step runs each moved suite")
        continue
    st = steps[at[0]]
    allowed.append(id(st))
    if "if" not in st:
        print("the step that runs `" + run + "` carries no condition, so the suite runs on every branch push")
    elif st.get("if") != COND:
        print("the step that runs `" + run + "` skips on `" + str(st.get("if")) + "` and not on `" + COND + "`")
    if "continue-on-error" in st:
        print("the step that runs `" + run + "` carries `continue-on-error`, so the suite can fail on `main` and the run stays green")
    if "shell" in st:
        print("the step that runs `" + run + "` carries `shell`, and a shell of its own can discard the status of the suite")
    if gate_at is not None and at[0] < gate_at:
        print("the step that runs `" + run + "` comes before the `merge_gate` step, so it reads an output that nothing wrote yet")
starts = [i for i, st in enumerate(steps) if START in [l.strip() for l in str(st.get("run", "")).splitlines()]]
if len(starts) != 1:
    print(str(len(starts)) + " steps of the `headwater` job start `color-fixtures`; one step starts it")
else:
    st = steps[starts[0]]
    allowed.append(id(st))
    lines = [l.strip() for l in str(st.get("run", "")).splitlines() if l.strip()]
    k = lines.index(START)
    if k == 0 or lines[k - 1] != GUARD or k + 1 >= len(lines) or lines[k + 1] != "fi":
        print("the start of `color-fixtures` is outside the guard `" + GUARD + "`, and its wait skips on the gate, so a start and a wait can disagree")
    depth = sum(1 for l in lines[:k] if l.startswith("if ") and l.endswith("then")) - sum(1 for l in lines[:k] if l == "fi")
    if depth != 1:
        print("the guard of the `color-fixtures` start is inside another `if`, so another gate can skip the start while the wait runs")
    if "shell" in st:
        print("the step that starts `color-fixtures` carries `shell`")
    env = st.get("env") or {}
    if not isinstance(env, dict) or env.get("AFTER_MERGE") != "${{ steps.merge_gate.outputs.after_merge }}":
        print("the step that starts `color-fixtures` does not read AFTER_MERGE from `steps.merge_gate.outputs.after_merge`")
    if "if" in st:
        print("the step that starts `color-fixtures` carries a step condition, and it also starts the tuning suite")
    if gate_at is not None and starts[0] < gate_at:
        print("the step that starts `color-fixtures` comes before the `merge_gate` step, so it reads an output that nothing wrote yet")
for job in jobs:
    j = jobs[job]
    if not isinstance(j, dict):
        continue
    rest = str(dict((k, v) for k, v in j.items() if k not in ("steps", "name")))
    if "merge_gate" in rest or "after_merge" in rest:
        print("the job `" + str(job) + "` reads the merge gate outside its steps")
    for st in steps_of(job):
        text = str(dict((k, v) for k, v in st.items() if k not in ("name", "id")))
        where = "the step `" + str(st.get("name")) + "` of the job `" + str(job) + "` reads "
        said = False
        if id(st) not in allowed and ("after_merge" in text or "AFTER_MERGE" in text):
            said = True
            print(where + "the merge gate, and it is not one of the five places that read `after_merge`")
        if "outputs.engine" in text:
            said = True
            print(where + "an `engine` output of the merge gate, and the gate writes none")
        if id(st) not in allowed_tools and "outputs.tools" in text:
            said = True
            print(where + "the `tools` output of the merge gate, and it runs no script suite that tools/ci/merge-gate-fixtures.sh declares for that output")
        if id(st) not in allowed_jetbrains and "outputs.jetbrains" in text:
            said = True
            print(where + "the `jetbrains` output of the merge gate, and it is not the JDK step or the JetBrains suite step")
        if not said and "merge_gate" in text and id(st) not in allowed + allowed_tools + allowed_jetbrains:
            print(where + "the merge gate, and it is not one of the places that do")
for job, name in REQUIRED:
    at = [st for st in steps_of(job) if st.get("name") == name]
    if len(at) != 1:
        print(str(len(at)) + " steps of the job `" + job + "` are named `" + name + "`; it is on the required path of a pull request, so name its new title in tools/ci/merge-gate-fixtures.sh")
    elif "if" in at[0]:
        print("the step `" + name + "` carries a condition, and it is on the required path of a pull request")
suite = [st for job in jobs for st in steps_of(job) if run_of(st) == "sh tools/ci/merge-gate-fixtures.sh"]
if len(suite) != 1 or "if" in suite[0]:
    print("ci.yml does not run `sh tools/ci/merge-gate-fixtures.sh` in one step with no condition")
'
wiring() { python3 -c "$wiring_py" "$1" "$tools_suites" "$site_checks" 2>&1; }

# The filters below each read the workflow on standard input and write the
# copy with one edit.

# `nth <n> <ERE> [<line>]`: the <n>th line that matches <ERE> becomes <line>,
# or goes when there is no <line>.
nth() {
  NTH_RE=$2 NTH_LINE=${3-} awk -v n="$1" -v keep="$#" '
    $0 ~ ENVIRON["NTH_RE"] { c++; if (c == n) { if (keep == 3) print ENVIRON["NTH_LINE"]; next } }
    { print }'
}
cond_re='^        if: steps\.merge_gate\.outputs\.after_merge != .false.$'
cond_t_re='^        if: steps\.merge_gate\.outputs\.tools != .false.$'
cond_j_re='^        if: steps\.merge_gate\.outputs\.jetbrains != .false.$'
job_if_re='^    if: \$\{\{ !cancelled\(\) && \(github\.event_name == .push. \|\| github\.event_name == .merge_group. '
q="'"

# `early <1|2>`: the JDK step or the JetBrains suite step moves to the front
# of the `headwater` job. `swap_py`: the two steps change places. Each step is
# cut at the next line that opens a step.
move_py='
import sys
s = sys.stdin.read()
def cut(s, mark):
    a = s.rindex("\n      - ", 0, s.index(mark)) + 1
    b = s.index("\n      - ", a) + 1
    return a, b
JDK = "        uses: actions/setup-java@v4\n"
SUITE = "        run: java integrations/jetbrains/test/RunTests.java\n"
'
early() {
  python3 -c "$move_py"'
a, b = cut(s, (JDK, SUITE)[int(sys.argv[1]) - 1])
step, s = s[a:b], s[:a] + s[b:]
at = s.index("    steps:\n", s.index("\n  headwater:\n")) + len("    steps:\n")
sys.stdout.write(s[:at] + step + s[at:])' "$1"
}
swap_py="$move_py"'
a, b = cut(s, JDK)
c, d = cut(s, SUITE)
sys.stdout.write(s[:a] + s[c:d] + s[a:b] + s[d:])'

# `broken <case> <pattern> <filter...>`: the copy that <filter> writes is
# refused, and a line of the refusal matches <pattern>.
broken() {
  case_name=$1 pattern=$2
  shift 2
  "$@" <"$workflow" >"$scratch/ci.yml"
  if cmp -s "$scratch/ci.yml" "$workflow"; then
    failed=$((failed + 1))
    printf '  FAIL %s: the edit changed nothing, so this case proves nothing\n' "$case_name"
    return
  fi
  refusal=$(wiring "$scratch/ci.yml")
  if printf '%s\n' "$refusal" | grep -q -F -e "$pattern"; then
    passed=$((passed + 1))
    printf '  ok   %s\n' "$case_name"
  else
    failed=$((failed + 1))
    printf '  FAIL %s\n       got: %s\n' "$case_name" "$refusal"
  fi
}

# `passes <case> <filter...>`: the copy that <filter> writes differs from the
# tree and is not refused.
passes() {
  case_name=$1
  shift
  "$@" <"$workflow" >"$scratch/ci.yml"
  if cmp -s "$scratch/ci.yml" "$workflow"; then
    failed=$((failed + 1))
    printf '  FAIL %s: the edit changed nothing, so this case proves nothing\n' "$case_name"
    return
  fi
  same "$case_name" '' "$(wiring "$scratch/ci.yml")"
}

printf '# the workflow of this tree honors the gate\n'
same 'ci.yml of this tree is not refused' '' "$(wiring "$workflow")"
same 'four steps of ci.yml carry the condition as text' 4 "$(grep -c -E "$cond_re" "$workflow")"
tools_count=$(printf '%s\n' $tools_suites | grep -c .)
same 'no line of ci.yml reads an engine output of the gate' 0 "$(grep -c -F 'outputs.engine' "$workflow")"
same 'one step of ci.yml has the id merge_gate' 1 "$(grep -c -E '^        id: merge_gate$' "$workflow")"
same 'one step of ci.yml for each declared script suite carries the tools condition as text' "$tools_count" "$(grep -c -E "$cond_t_re" "$workflow")"
same 'two steps of ci.yml carry the jetbrains condition as text' 2 "$(grep -c -E "$cond_j_re" "$workflow")"
same 'three jobs of ci.yml carry the job-level condition as text' 3 "$(grep -c -E "$job_if_re" "$workflow")"
same 'one job of ci.yml carries the name of the advisory check as text' 1 "$(grep -c -x -F '    name: headwater check (advisory)' "$workflow")"
same 'the declared site checks are 37' 37 "$(printf '%s\n' "$site_checks" | grep -c .)"

printf '# an edit that is not about the gate passes\n'
passes 'another step renamed' sed 's/^      - name: The skills say what this engine does$/      - name: The skills say something else/'
passes 'a moved step renamed, because the step is found by what it runs' sed 's/^      - name: The commit gate refuses what it claims to refuse$/      - name: The commit gate, renamed/'
passes 'a step added to the headwater job that reads no gate' sed 's/^      - name: The commit gate refuses what it claims to refuse$/      - name: A new step\n        run: true\n&/'
passes 'a step added to the engine job that reads no gate' sed 's/^      - name: Lint$/      - name: A new step\n        run: true\n&/'
passes 'an engine step renamed that is not Format, Lint or Test' sed 's/^      - name: Every intra-doc link in the engine resolves$/      - name: The doc links/'

printf '# a moved step that does not skip on the literal false is refused\n'
n=0
for run in 'sh .githooks/fixtures.sh' 'sh tools/ci/beside.sh wait color-fixtures' 'sh .claude/hooks/fixtures.sh' 'sh tools/site/figures-fixtures.sh'; do
  n=$((n + 1))
  broken "\`$run\` with no condition" "the step that runs \`$run\` carries no condition" nth "$n" "$cond_re"
  broken "\`$run\` on == 'true', which skips when the gate wrote nothing" "the step that runs \`$run\` skips on \`steps.merge_gate.outputs.after_merge == 'true'\`" \
    nth "$n" "$cond_re" "        if: steps.merge_gate.outputs.after_merge == 'true'"
done
broken 'a condition that names another step id' "the step that runs \`sh .githooks/fixtures.sh\` skips on \`steps.probe_gate.outputs.after_merge != 'false'\`" \
  nth 1 "$cond_re" "        if: steps.probe_gate.outputs.after_merge != 'false'"
broken 'a condition that names another output' "the step that runs \`sh tools/site/figures-fixtures.sh\` skips on \`steps.merge_gate.outputs.run != 'false'\`" \
  nth 4 "$cond_re" "        if: steps.merge_gate.outputs.run != 'false'"
broken 'a condition that compares with the boolean false, which no output is' "the step that runs \`sh .claude/hooks/fixtures.sh\` skips on" \
  nth 3 "$cond_re" "        if: steps.merge_gate.outputs.after_merge != false"
broken 'a moved step that can fail and pass' 'carries `continue-on-error`' \
  sed 's/^        run: sh tools\/site\/figures-fixtures\.sh$/        continue-on-error: true\n&/'
broken 'a moved suite that no step runs' '0 steps of the `headwater` job run `sh tools/site/figures-fixtures.sh`' \
  sed 's/^        run: sh tools\/site\/figures-fixtures\.sh$/        run: true/'
broken 'a moved suite whose failure is discarded' '0 steps of the `headwater` job run `sh .githooks/fixtures.sh`' \
  sed 's/^        run: sh \.githooks\/fixtures\.sh$/& || true/'

printf '# a sixth place that reads the gate is refused\n'
broken 'a sixth step with the condition' 'the step `The probe gate skips the tuning suite only on a branch push that changes no probe path` of the job `headwater` reads the merge gate' \
  sed "s/^        run: sh tools\\/ci\\/probe-gate-fixtures\\.sh\$/        if: steps.merge_gate.outputs.after_merge != ${q}false${q}\\n&/"
broken 'a sixth step that reads the output through its environment' 'of the job `headwater` reads the merge gate' \
  sed 's/^        run: sh tools\/ci\/probe-gate-fixtures\.sh$/        env:\n          SKIP: ${{ steps.merge_gate.outputs.after_merge }}\n&/'
broken 'a step on the required path with a condition' 'the step `Check this corpus` carries a condition' \
  sed "s/^      - name: Check this corpus\$/&\\n        if: github.ref == ${q}refs\\/heads\\/main${q}/"
broken 'a required step of the headwater job on the tools output' 'the step `Check this corpus` of the job `headwater` reads the `tools` output of the merge gate' \
  sed "s/^      - name: Check this corpus\$/&\\n        if: steps.merge_gate.outputs.tools != ${q}false${q}/"
broken 'a moved step changed from after_merge to the tools output' "the step that runs \`sh .githooks/fixtures.sh\` skips on \`steps.merge_gate.outputs.tools != 'false'\`" \
  nth 1 "$cond_re" "        if: steps.merge_gate.outputs.tools != 'false'"
broken 'a step outside the declared set on the tools output' 'the step `The probe gate skips the tuning suite only on a branch push that changes no probe path` of the job `headwater` reads the `tools` output of the merge gate' \
  sed "s/^        run: sh tools\\/ci\\/probe-gate-fixtures\\.sh\$/        if: steps.merge_gate.outputs.tools != ${q}false${q}\\n&/"
broken 'a step of the headwater job on an engine output' 'of the job `headwater` reads an `engine` output of the merge gate' \
  sed "s/^        run: sh tools\\/ci\\/probe-gate-fixtures\\.sh\$/        if: steps.merge_gate.outputs.engine != ${q}false${q}\\n&/"
broken 'a step that reads an output the gate does not write' 'of the job `headwater` reads the merge gate, and it is not one of the places that do' \
  sed "s/^        run: sh tools\\/ci\\/probe-gate-fixtures\\.sh\$/        if: steps.merge_gate.outputs.docs != ${q}false${q}\\n&/"

printf '# no step of the engine job reads the gate\n'
for name in Format Lint Test; do
  broken "$name on an engine output" "the step \`$name\` of the job \`engine\` reads an \`engine\` output of the merge gate" \
    sed "s/^      - name: $name\$/&\n        if: steps.merge_gate.outputs.engine != ${q}false${q}/"
  broken "$name on an engine output is also refused as a required step" "the step \`$name\` carries a condition, and it is on the required path" \
    sed "s/^      - name: $name\$/&\n        if: steps.merge_gate.outputs.engine != ${q}false${q}/"
  broken "$name on the tools output" "the step \`$name\` of the job \`engine\` reads the \`tools\` output of the merge gate" \
    sed "s/^      - name: $name\$/&\n        if: steps.merge_gate.outputs.tools != ${q}false${q}/"
  broken "$name on after_merge" "the step \`$name\` of the job \`engine\` reads the merge gate, and it is not one of the five places that read \`after_merge\`" \
    sed "s/^      - name: $name\$/&\n        if: steps.merge_gate.outputs.after_merge != ${q}false${q}/"
done
broken 'Test renamed, so that nothing holds the step by its name' '0 steps of the job `engine` are named `Test`' \
  sed 's/^      - name: Test$/      - name: The suite/'
broken 'another step of the engine job on an engine output' 'of the job `engine` reads an `engine` output of the merge gate' \
  sed "s/^      - name: Every intra-doc link in the engine resolves\$/&\n        if: steps.merge_gate.outputs.engine != ${q}false${q}/"
broken 'a gate step in the engine job' 'the `engine` job has a step with `id: merge_gate`' \
  sed 's/^      - name: Lint$/      - name: A gate\n        id: merge_gate\n        env:\n          EVENT: ${{ github.event_name }}\n        run: sh tools\/ci\/merge-gate.sh\n&/'

printf '# each declared script suite skips on the literal false of the tools output\n'
n=0
for suite in $tools_suites; do
  n=$((n + 1))
  broken "\`sh $suite\` with no condition" "the step that runs \`sh $suite\` carries no condition" nth "$n" "$cond_t_re"
  broken "\`sh $suite\` on == 'true', which skips when the gate wrote nothing" "the step that runs \`sh $suite\` skips on \`steps.merge_gate.outputs.tools == 'true'\`" \
    nth "$n" "$cond_t_re" "        if: steps.merge_gate.outputs.tools == 'true'"
done
broken 'a script suite on an engine output' "the step that runs \`sh tools/run/run-dir-fixtures.sh\` skips on \`steps.merge_gate.outputs.engine != 'false'\`" \
  nth 1 "$cond_t_re" "        if: steps.merge_gate.outputs.engine != 'false'"
broken 'a script suite on after_merge' 'reads the merge gate, and it is not one of the five places that read `after_merge`' \
  nth 1 "$cond_t_re" "        if: steps.merge_gate.outputs.after_merge != 'false'"
broken 'a script suite that can fail and pass' 'the step that runs `sh tools/ci/beside-fixtures.sh` carries `continue-on-error`' \
  sed 's/^        run: sh tools\/ci\/beside-fixtures\.sh$/        continue-on-error: true\n&/'
broken 'a script suite whose shell discards its failure' 'the step that runs `sh tools/ci/beside-fixtures.sh` carries `shell`' \
  sed 's/^        run: sh tools\/ci\/beside-fixtures\.sh$/        shell: bash -c "{0} || true"\n&/'
broken 'a script suite whose status is set to 0 after it ran' 'the step that runs `sh tools/run/supervise-fixtures.sh` sets `status` again after the suite' \
  sed 's/^          sh tools\/run\/supervise-fixtures\.sh || status=\$?$/&\n          status=0/'
broken 'a script suite whose step does not end on its status' 'the step that runs `sh tools/run/supervise-fixtures.sh` sets `status` again after the suite or does not end on' \
  sed '/^          sh tools\/run\/supervise-fixtures\.sh || status=\$?$/,/^          exit "\$status"$/s/^          exit "\$status"$/          exit 0/'
broken 'a declared script suite that no step runs' '0 steps of the `headwater` job run `sh tools/ci/beside-fixtures.sh`' \
  sed 's/^        run: sh tools\/ci\/beside-fixtures\.sh$/        run: true/'

printf '# the JDK step and the JetBrains suite step skip together, on the literal false alone\n'
passes 'the two steps renamed, because each is found by what it does' \
  sed -e "s/^      - name: The JDK the JetBrains client's suite runs on\$/      - name: A JDK/" -e 's/^      - name: The JetBrains client reads .*$/      - name: The plugin/'
n=0
for what in 'the JDK step' 'the JetBrains suite step'; do
  n=$((n + 1))
  broken "$what with no condition" "$what carries no condition" nth "$n" "$cond_j_re"
  broken "$what on == 'true', which skips on main when the gate wrote nothing" "$what skips on \`steps.merge_gate.outputs.jetbrains == 'true'\`" \
    nth "$n" "$cond_j_re" "        if: steps.merge_gate.outputs.jetbrains == 'true'"
  broken "$what on a condition that skips it on main" "$what skips on \`github.ref != 'refs/heads/main'\`" \
    nth "$n" "$cond_j_re" "        if: github.ref != 'refs/heads/main'"
  broken "$what on the gate and a condition that skips it on main" "$what skips on \`steps.merge_gate.outputs.jetbrains != 'false' && github.ref != 'refs/heads/main'\`" \
    nth "$n" "$cond_j_re" "        if: steps.merge_gate.outputs.jetbrains != 'false' && github.ref != 'refs/heads/main'"
  broken "$what on the tools output" "$what skips on \`steps.merge_gate.outputs.tools != 'false'\`" \
    nth "$n" "$cond_j_re" "        if: steps.merge_gate.outputs.tools != 'false'"
  broken "$what with continue-on-error" "$what carries \`continue-on-error\`" \
    nth "$n" "$cond_j_re" "        if: steps.merge_gate.outputs.jetbrains != 'false'
        continue-on-error: true"
  broken "$what with a shell of its own" "$what carries \`shell\`" \
    nth "$n" "$cond_j_re" "        if: steps.merge_gate.outputs.jetbrains != 'false'
        shell: sh {0} || true"
  broken "$what before the gate step" "$what comes before the \`merge_gate\` step" \
    early "$n"
done
broken 'the JetBrains suite ahead of its JDK' 'the JetBrains suite step comes before the JDK step' \
  python3 -c "$swap_py"
broken 'no JDK step' '0 steps of the `headwater` job are the JDK step' \
  sed 's/^        uses: actions\/setup-java@v4$/        uses: actions\/setup-node@v4/'
broken 'a second JDK step, which downloads one on every change' '2 steps of the `headwater` job are the JDK step' \
  sed 's/^      - name: Check this corpus$/      - uses: actions\/setup-java@v4\n&/'
broken 'a JetBrains suite that no step runs' '0 steps of the `headwater` job are the JetBrains suite step' \
  sed 's/^        run: java integrations\/jetbrains\/test\/RunTests\.java$/        run: true/'
broken 'a JetBrains suite whose failure is discarded' '0 steps of the `headwater` job are the JetBrains suite step' \
  sed 's/^        run: java integrations\/jetbrains\/test\/RunTests\.java$/& || true/'
broken 'a third step that reads the jetbrains output' 'of the job `headwater` reads the `jetbrains` output of the merge gate' \
  sed "s/^        run: sh tools\\/ci\\/probe-gate-fixtures\\.sh\$/        if: steps.merge_gate.outputs.jetbrains != ${q}false${q}\\n&/"
broken 'a script suite on the jetbrains output' "the step that runs \`sh tools/run/run-dir-fixtures.sh\` skips on \`steps.merge_gate.outputs.jetbrains != 'false'\`" \
  nth 1 "$cond_t_re" "        if: steps.merge_gate.outputs.jetbrains != 'false'"

printf '# the start and the wait of color-fixtures read one output\n'
broken 'the start outside the guard while the wait is conditioned' 'the start of `color-fixtures` is outside the guard' \
  sed '/^          if \[ "\$AFTER_MERGE" != false \]; then$/{N;N;s/^[^\n]*\n  \([^\n]*\)\n.*$/\1/;}'
broken 'a guard that starts the suite only on the literal true' 'the start of `color-fixtures` is outside the guard' \
  sed 's/^          if \[ "\$AFTER_MERGE" != false \]; then$/          if [ "$AFTER_MERGE" = true ]; then/'
broken 'a guard that reads a variable the step does not set' 'does not read AFTER_MERGE from `steps.merge_gate.outputs.after_merge`' \
  sed '/^          AFTER_MERGE: \${{ steps\.merge_gate\.outputs\.after_merge }}$/d'
broken 'a guard that reads the output of the probe gate' 'does not read AFTER_MERGE from `steps.merge_gate.outputs.after_merge`' \
  sed 's/^          AFTER_MERGE: \${{ steps\.merge_gate\.outputs\.after_merge }}$/          AFTER_MERGE: ${{ steps.probe_gate.outputs.run }}/'

printf '# the gate step runs first, with the event, and always\n'
broken 'the checkout of the headwater job without fetch-depth' 'no checkout with `fetch-depth: 0` comes before the `merge_gate` step' \
  nth 1 '^          fetch-depth: 0$'
broken 'the checkout of the headwater job at a depth of 1' 'no checkout with `fetch-depth: 0` comes before the `merge_gate` step' \
  nth 1 '^          fetch-depth: 0$' '          fetch-depth: 1'
broken 'no step with id: merge_gate' 'the `headwater` job has 0 steps with `id: merge_gate`' \
  sed '/^        id: merge_gate$/d'
broken 'the merge_gate step after the commit gate' 'the step that runs `sh .githooks/fixtures.sh` comes before the `merge_gate` step' \
  sed -e '/^        id: merge_gate$/d' -e 's/^        run: sh tools\/ci\/probe-gate\.sh$/&\n      - name: A late gate\n        id: merge_gate\n        env:\n          EVENT: ${{ github.event_name }}\n        run: sh tools\/ci\/merge-gate.sh/' -e '/^        run: sh tools\/ci\/merge-gate\.sh$/d'
broken 'the merge_gate step without EVENT' 'the `merge_gate` step does not set EVENT' \
  sed '/^        id: merge_gate$/{n;N;d;}'
broken 'the merge_gate step with a condition' 'the `merge_gate` step carries a condition' \
  sed "s/^        id: merge_gate\$/&\\n        if: github.event_name == ${q}push${q}/"
broken 'a merge_gate step that runs something after the gate' 'the `merge_gate` step does not run `sh tools/ci/merge-gate.sh` and nothing else' \
  sed 's/^        run: sh tools\/ci\/merge-gate\.sh$/& \&\& echo after_merge=false >> "$GITHUB_OUTPUT"/'

printf '# the two required jobs keep their names and their conditions\n'
broken 'the engine job renamed' 'the job `engine` is named `Engine tests (fast)`' \
  sed 's/^    name: Engine tests$/    name: Engine tests (fast)/'
broken 'the verdict job renamed' 'the job `verdict` is named `headwater check`' \
  sed 's/^    name: headwater check (advisory)$/    name: headwater check/'
broken 'the job-level condition of engine changed' 'the job-level condition of `engine` changed' \
  nth 1 "$job_if_re" "    if: github.event_name != 'pull_request'"
broken 'the job-level condition of build changed' 'the job-level condition of `build` changed' \
  nth 2 "$job_if_re" "    if: github.ref == 'refs/heads/main'"
broken 'the job-level condition of build removed' 'the job-level condition of `build` changed' \
  nth 2 "$job_if_re"
broken 'a job-level condition that reads the engine output' 'the job `engine` reads the merge gate outside its steps' \
  nth 1 "$job_if_re" "    if: steps.merge_gate.outputs.engine != 'false'"
broken 'a job-level condition that reads the tools output' 'the job `build` reads the merge gate outside its steps' \
  nth 2 "$job_if_re" "    if: steps.merge_gate.outputs.tools != 'false'"
broken 'a push trigger that leaves main out, so nothing runs the four suites' 'the push trigger of ci.yml is not every branch and nothing else' \
  sed "s/^    branches: \\[${q}\\*\\*${q}\\]\$/    branches: [${q}**${q}, ${q}!main${q}]/"
broken 'the verdict job with continue-on-error, so a red suite on main leaves the run green' 'the job `verdict` carries `continue-on-error`' \
  sed 's/^    name: headwater check (advisory)$/&\n    continue-on-error: true/'
broken 'a moved step whose shell discards its failure' 'the step that runs `sh tools/site/figures-fixtures.sh` carries `shell`' \
  sed 's/^        run: sh tools\/site\/figures-fixtures\.sh$/        shell: bash -c "{0} || true"\n&/'
broken 'the color-fixtures guard nested inside the guard of the probe gate' 'the guard of the `color-fixtures` start is inside another `if`' \
  sed -e '/^          if \[ "\$AFTER_MERGE" != false \]; then$/,/^          fi$/d' -e 's/^          if \[ "\$PROBE_RUN" != false \]; then$/&\n            if [ "$AFTER_MERGE" != false ]; then\n              sh tools\/ci\/beside.sh start color-fixtures sh tools\/engine\/color-fixtures.sh\n            fi/'
broken 'the suite that holds this table taken out of ci.yml' 'ci.yml does not run `sh tools/ci/merge-gate-fixtures.sh`' \
  sed 's/^        run: sh tools\/ci\/merge-gate-fixtures\.sh$/        run: true/'

# The check `headwater check (advisory)` is one name over four jobs (#2680,
# HW-PD-0037). The decisive case is the first: a job that holds steps of the
# check and that the verdict job does not wait for can fail under a green
# required check, and no edit to the ruleset shows it.
down_if_re='^    if: \$\{\{ !cancelled\(\) && needs\.build\.result == .success. && '
vrun_re="^        run: sh tools\\/ci\\/verdict-wait\\.sh ${q}build=Engine binary${q} ${q}site=Site${q} ${q}headwater=Corpus and tools${q}\$"
vrun="        run: sh tools\\/ci\\/verdict-wait.sh"
printf '# the verdict job waits for every job that holds a step of the check\n'
same 'two jobs of ci.yml carry the condition of a job that needs the binary' 2 "$(grep -c -E "$down_if_re" "$workflow")"
same 'one step of ci.yml runs the wait with the three jobs' 1 "$(grep -c "$vrun_re" "$workflow")"
broken 'the site job out of the jobs that the verdict job waits for' 'the verdict step does not name `site`, which holds steps of the check' \
  sed "s/$vrun_re/$vrun ${q}build=Engine binary${q} ${q}headwater=Corpus and tools${q}/"
broken 'the headwater job out of the jobs that the verdict job waits for' 'the verdict step does not name `headwater`, which holds steps of the check' \
  sed "s/$vrun_re/$vrun ${q}build=Engine binary${q} ${q}site=Site${q}/"
broken 'the build job out of the jobs that the verdict job waits for' 'the verdict step does not name `build`, which holds steps of the check' \
  sed "s/$vrun_re/$vrun ${q}site=Site${q} ${q}headwater=Corpus and tools${q}/"
broken 'a new job with steps that the verdict job does not wait for' 'the verdict step does not name `extra`, which holds steps of the check' \
  sed 's/^  verdict:$/  extra:\n    name: Extra\n    if: ${{ !cancelled() \&\& needs.build.result == '"$q"'success'"$q"' \&\& (github.event_name == '"$q"'push'"$q"' || github.event_name == '"$q"'merge_group'"$q"' || github.event.pull_request.head.repo.full_name != github.repository) }}\n    needs: build\n    runs-on: ubuntu-latest\n    steps:\n      - uses: actions\/download-artifact@v4\n        with:\n          name: engine-binary\n          path: engine\/target\/release\n      - run: chmod +x engine\/target\/release\/headwater\n\n&/'
broken 'the router among the jobs that the verdict job waits for' 'the verdict step names `route`, which holds no step of the check' \
  sed "s/$vrun_re/& ${q}route=Route${q}/"
broken 'a job that the verdict step names under another name than its own' 'the verdict step names `site` as `Sites`, and the job is named `Site`' \
  sed "s/$vrun_re/$vrun ${q}build=Engine binary${q} ${q}site=Sites${q} ${q}headwater=Corpus and tools${q}/"
broken 'a job of the check renamed, and the verdict step still waits for the old name' 'the verdict step names `site` as `Site`, and the job is named `Site pages`' \
  sed 's/^    name: Site$/    name: Site pages/'
broken 'the verdict job that waits in needs, so its check run is absent until the three jobs end' 'the job `verdict` carries `needs`' \
  sed 's/^    name: headwater check (advisory)$/&\n    needs: [build, headwater, site]/'
broken 'the verdict job with no condition, so the pull_request run of a branch of this repository runs it' 'the job-level condition of `verdict` changed' \
  nth 3 "$job_if_re"
broken 'the verdict job on always(), so a cancelled run cannot cancel its wait' 'the job-level condition of `verdict` changed' \
  nth 3 "$job_if_re" '    if: ${{ always() }}'
broken 'a verdict step with no token' 'the `env` of the verdict step is not `GH_TOKEN: ${{ github.token }}` alone' \
  sed '/^          GH_TOKEN: \${{ github.token }}$/d'
broken 'a verdict step that reads the jobs from a command of its own' 'the `env` of the verdict step is not `GH_TOKEN: ${{ github.token }}` alone' \
  sed 's/^          GH_TOKEN: \${{ github.token }}$/&\n          VERDICT_JOBS_CMD: cat green.json/'
broken 'a verdict job that cannot read the jobs of the run' 'the job `verdict` does not have the permission `actions: read`' \
  sed '/^      actions: read$/d'
broken 'a verdict checkout that does not fetch the verdict' 'the checkout of the job `verdict` does not fetch `tools/ci/verdict.sh`' \
  sed '/^            tools\/ci\/verdict\.sh$/d'
broken 'a verdict checkout that does not fetch the wait' 'the checkout of the job `verdict` does not fetch `tools/ci/verdict-wait.sh`' \
  sed '/^            tools\/ci\/verdict-wait\.sh$/d'
broken 'a verdict step whose failure is discarded' 'the verdict step has the argument `||`, which is not `<key>=<job name>`' \
  sed "s/$vrun_re/& || true/"
broken 'an inline verdict in place of the script' 'the job `verdict` does not run `sh tools/ci/verdict-wait.sh` in its one `run:` step' \
  sed "s/$vrun_re/        run: gh run view/"
broken 'the verdict with no wait, which reads a NEEDS that the job does not have' 'the job `verdict` does not run `sh tools/ci/verdict-wait.sh` in its one `run:` step' \
  sed "s/$vrun_re/        run: sh tools\\/ci\\/verdict.sh build site headwater/"
broken 'a verdict step that can fail and pass' 'a step of the job `verdict` carries `continue-on-error`' \
  sed "s/$vrun_re/        continue-on-error: true\n&/"
broken 'a verdict step with a condition' 'a step of the job `verdict` carries `if`' \
  sed "s/$vrun_re/        if: success()\n&/"
broken 'a workflow whose default shell discards the failure of the verdict step' 'ci.yml carries `defaults` at the level of the workflow' \
  sed 's/^jobs:$/defaults:\n  run:\n    shell: sh {0} || true\n&/'
broken 'a verdict job whose default shell discards the failure of its step' 'the job `verdict` carries `defaults`' \
  sed 's/^    name: headwater check (advisory)$/&\n    defaults:\n      run:\n        shell: sh {0} || true/'
broken 'a workflow whose env gives the wait a command of its own' 'the `env` of the workflow sets `VERDICT_JOBS_CMD`' \
  sed 's/^jobs:$/env:\n  VERDICT_JOBS_CMD: cat green.json\n&/'
broken 'a verdict job whose env gives the wait a command of its own' 'the job `verdict` carries `env`' \
  sed 's/^    name: headwater check (advisory)$/&\n    env:\n      VERDICT_JOBS_CMD: cat green.json/'
broken 'a workflow whose env sets a bound of the wait' 'the `env` of the workflow sets `VERDICT_WAIT_SECONDS`' \
  sed 's/^jobs:$/env:\n  VERDICT_WAIT_SECONDS: 1\n&/'
passes 'a workflow whose env sets a variable that the wait does not read' \
  sed 's/^jobs:$/env:\n  CARGO_TERM_COLOR: always\n&/'
broken 'the site job with a matrix, so the jobs API names it `Site (1)` and the wait never finds `Site`' 'the job `site` carries `strategy`' \
  sed 's/^    name: Site$/&\n    strategy:\n      matrix:\n        shard: [1, 2]/'
broken 'a second job with the name of the check' 'more than one job of ci.yml is named `headwater check (advisory)`' \
  sed 's/^    name: Site$/    name: headwater check (advisory)/'
broken 'the verdict job on the self-hosted pool' 'the job `verdict` does not run on the literal `ubuntu-latest`' \
  sed '/^  verdict:$/,/^  deploy:$/s/^    runs-on: ubuntu-latest$/    runs-on: [self-hosted, headwater]/'

printf '# each job that holds a step of the check runs it, hosted, on the binary of the run\n'
broken 'the site job with a checkout of one commit, so the redirect check reads no rename' 'the job `site` does not check out with `fetch-depth: 0`' \
  sed '/^  site:$/,/^  verdict:$/s/^          fetch-depth: 0$/          fetch-depth: 1/'
broken 'the site job with a checkout that names no depth' 'the job `site` does not check out with `fetch-depth: 0`' \
  sed '/^  site:$/,/^  verdict:$/{/^          fetch-depth: 0$/d;}'
broken 'the headwater job with a checkout of one commit, so the change it checks has no base' 'the job `headwater` does not check out with `fetch-depth: 0`' \
  sed '/^  headwater:$/,/^  site:$/s/^          fetch-depth: 0$/          fetch-depth: 1/'
for job in build headwater site; do
  broken "the $job job with continue-on-error" "the job \`$job\` carries \`continue-on-error\`" \
    sed "s/^  $job:\$/&\n    continue-on-error: true/"
done
broken 'the site job with the condition of the build job, so it runs when the build failed' 'the job-level condition of `site` is not' \
  sed '/^  site:$/,/^  verdict:$/s/ needs\.build\.result == '"$q"'success'"$q"' &&//'
broken 'the headwater job with no !cancelled(), so a failed router skips it' 'the job-level condition of `headwater` is not' \
  sed '/^  headwater:$/,/^  site:$/s/^    if: \${{ !cancelled() && needs/    if: ${{ needs/'
broken 'the site job that does not need the build job' 'the job `site` does not need `build`' \
  sed '/^  site:$/,/^  verdict:$/s/^    needs: \[route, build\]$/    needs: route/'
broken 'the site job on the pool, which takes a second slot' 'the job `site` does not run on the literal `ubuntu-latest`' \
  sed '/^  site:$/,/^  verdict:$/s/^    runs-on: ubuntu-latest$/    runs-on: ${{ fromJSON(vars.CI_RUNNER) }}/'
broken 'the headwater job on the pool, which takes a second slot' 'the job `headwater` does not run on the literal `ubuntu-latest`' \
  sed '/^  headwater:$/,/^  site:$/s/^    runs-on: ubuntu-latest$/    runs-on: [self-hosted, headwater]/'
broken 'a job name that is an expression' 'the name of the job `site` is not a literal' \
  sed 's/^    name: Site$/    name: Site ${{ github.event_name }}/'
broken 'the binary uploaded under another name than the one the jobs download' 'the upload step of the job `build` does not upload' \
  nth 1 '^          name: engine-binary$' '          name: engine'
broken 'an upload that passes with no binary' 'the upload step of the job `build` does not upload' \
  sed 's/^          if-no-files-found: error$/          if-no-files-found: warn/'
broken 'the site job with no download of the binary' 'the job `site` does not download the engine binary' \
  sed '/^  site:$/,/^  verdict:$/s/^        uses: actions\/download-artifact@v4$/        uses: actions\/setup-node@v4/'
broken 'the headwater job with no chmod after the download' 'the step after the download of the job `headwater` does not run `chmod +x' \
  sed '/^  headwater:$/,/^  site:$/s/^          chmod +x engine\/target\/release\/headwater$/          true/'
broken 'the site job downloads the binary to another path than the steps run it from' 'the download step of the job `site` does not put the artifact `engine-binary` in `engine/target/release`' \
  sed '/^  site:$/,/^  verdict:$/s/^          path: engine\/target\/release$/          path: bin/'
broken 'a step of the site job that runs the binary before the download' 'a step of the job `site` runs the engine binary before the download step' \
  sed '/^  site:$/,/^  verdict:$/s/^    steps:$/&\n      - run: .\/engine\/target\/release\/headwater --version/'
broken 'an upload of the binary with a condition, so a run can have no artifact' 'the job `build` does not upload the engine binary in one step with no condition' \
  sed '/^  build:$/,/^  headwater:$/s/^        uses: actions\/upload-artifact@v4$/        if: runner.environment == '"$q"'self-hosted'"$q"'\n&/'
broken 'the upload ahead of the build, so a hosted run uploads the binary that its cache restored' 'the upload step of the job `build` comes before `Build the engine`' \
  python3 -c 'import sys
s = sys.stdin.read()
a = s.index("      - name: Build the engine\n")
b = s.index("      - name: The binary goes to the two jobs that run it\n")
c = s.index("      - name: How long this run took since the route\n")
sys.stdout.write(s[:a] + s[b:c] + s[a:b] + s[c:])'
broken 'the build job under another key, so no job builds the binary that two jobs need' 'ci.yml has no job `build` with steps' \
  sed 's/^  build:$/  builder:/'
broken 'Build the engine moved out of the build job' '0 steps of the job `build` are named `Build the engine`' \
  sed '/^  build:$/,/^  headwater:$/s/^      - name: Build the engine$/      - name: Build/'

printf '# each check of the site block runs in one step of the site job\n'
broken 'a site check that no step runs' '0 steps of the `site` job run `python3 tools/site/check-site-links.py .headwater/site-deploy`' \
  sed 's/^        run: python3 tools\/site\/check-site-links\.py \.headwater\/site-deploy$/        run: true/'
broken 'a site check with a condition' 'the step of the `site` job that runs `sh tools/site/site-links-fixtures.sh` carries a condition' \
  sed "s/^        run: sh tools\\/site\\/site-links-fixtures\\.sh\$/        if: github.ref == ${q}refs\\/heads\\/main${q}\\n&/"
broken 'a site check that can fail and pass' 'the step of the `site` job that runs `sh tools/site/site-figures-fixtures.sh` carries a condition' \
  sed 's/^        run: sh tools\/site\/site-figures-fixtures\.sh$/        continue-on-error: true\n&/'
broken 'the wait of the browser pass moved to another job than its start' '0 steps of the `site` job run `sh tools/ci/beside.sh wait site-console || status=$?`' \
  sed 's/^          sh tools\/ci\/beside\.sh wait site-console || status=\$?$/          true/'
passes 'a site step renamed, because the step is found by what it runs' sed 's/^      - name: No served page links to a path the site does not serve$/      - name: The links/'
passes 'a step added to the site job' sed 's/^      - name: No served page links to a path the site does not serve$/      - name: A new step\n        run: true\n&/'

printf '\n%s passed, %s failed\n' "$passed" "$failed"
[ "$failed" -eq 0 ]
