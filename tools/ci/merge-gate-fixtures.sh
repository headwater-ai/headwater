#!/bin/sh
# SPDX-License-Identifier: Apache-2.0
#
# What holds `tools/ci/merge-gate.sh` (#2630), and what holds each place of
# `.github/workflows/ci.yml` that reads one of its three outputs. The gate
# moves four suites of the `headwater` job from every branch push to the push
# run on `main`, and it skips the engine steps and fourteen script suites on a
# change that names no path of their run set.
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
# `engine/crates/x/src/lib.rs` and whose head commit changes only `docs/a.md`.
# A push to that branch must write `engine=true`. A gate that reads the last
# push, or `HEAD^`, and not the merge base with `origin/main`, writes `false`
# there. Both required checks then go green, and a change to the engine merges
# with no engine test run before it. The cases beside it hold that a push to
# `main` reads no path, that each path of a run set runs its steps, that a
# look-alike path does not, and that each error runs every step.
#
# The last table reads the workflow with PyYAML, because a branch never
# takes the path of `main` in its own CI: the tree passes, and a copy with one
# edit is refused. The edits are the ways the workflow can stop honoring the
# gate. A moved step with no condition runs on every push again. A condition
# of `== 'true'` skips the step when the gate wrote nothing. A start of
# `color-fixtures` that the gate skips, beside a wait that it does not, fails
# the job, because a wait on a name that nothing started fails
# (`tools/ci/beside.sh`). A sixth step with the condition takes away a check
# that nobody ruled on. For the path outputs the edits are a step of the
# `engine` job that lost its condition, a checkout of that job that holds no
# `origin/main`, a gate step that is late, and a `tools` condition on a step
# that this suite does not declare.
#
# Before 2026-12-23 this suite held that `Format`, `Lint` and `Test` of the
# `engine` job carry no condition. It now holds that each carries the `engine`
# condition and no other, and the four steps of the `headwater` job on the
# required path still carry none.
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

# The four suites the gate decides. The gate names each one in its summary
# line, and the workflow conditions the step that runs each one.
suites='.githooks/fixtures.sh tools/engine/color-fixtures.sh .claude/hooks/fixtures.sh tools/site/figures-fixtures.sh'

# The script suites that the `tools` output decides. Each one passes in a copy
# of this tree that holds `tools/`, `.githooks/`, `.claude/` and `.github/`
# and nothing else, so it runs no built engine and needs no file outside the
# tools run set. Run a suite in such a copy before you add it here.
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
# gate writes `true` for both path outputs when it can read no history.
gate() { gate_in "$scratch/empty" "$1" "$2"; }

# `row <case> <event> <ref> <true|false>`: the gate exits 0, writes the three
# output lines, prints three lines, and writes the summary line of the four
# suites only on `false`. It writes no summary line for a path output, because
# both are `true` where there is no history.
row() {
  gate "$2" "$3"
  same "$1: exit 0" 0 "$status"
  same "$1: writes after_merge=$4, both path outputs true, and no other line" "after_merge=$4 engine=true tools=true" "$got"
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
same 'a line another writer put in the output file stays' 'other=1 after_merge=false engine=true tools=true' "$(tr '\n' ' ' <"$out" | sed 's/ $//')"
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
commit engine/crates/x/src/lib.rs base
commit docs/a.md base
# Engine sources of the scratch repository that name documents. The gate
# reads a document as an engine path when a Rust source under `engine/crates`
# names it, or a directory above it, in a string literal. A source that names
# `docs` itself does not make every document one, because the tests that walk
# the whole corpus are the risk the gate accepts. A file that is not a Rust
# source names nothing. A literal can open with `../`, end in a fragment, or
# hold a pattern, and then the directory before the pattern is what it names.
# `$entries` is the shelf of the taxonomy entries, written in two parts.
# `tools/repo/library-index-fixtures.sh` takes a script whose code names that
# shelf, a fixtures directory and a README for a reader of the fixture pages
# of the entries, and this suite reads none. The bundle of the design-spec
# entry is the document whose change showed that the gate skipped a read by
# name, so the cases name it as it is.
entries=docs/taxo
entries=${entries}nomies
commit engine/crates/t/tests/reads.rs "const BUNDLE: &str = \"$entries/design-spec/bundle.yml\";"
commit engine/crates/t/tests/reads.rs 'const PROBES: &str = "docs/probes";'
commit engine/crates/t/tests/reads.rs 'let spec = root.join("docs/spec/");'
commit engine/crates/t/tests/reads.rs 'let all = root.join("docs");'
commit engine/crates/t/tests/reads.rs 'let all = root.join("docs/");'
commit engine/crates/t/src/lib.rs 'const PAGE: &str = include_str!("../../../docs/rel/d.md");'
commit engine/crates/t/src/lib.rs 'let link = "docs/frag/c.md#here";'
commit engine/crates/t/src/lib.rs 'let glob = "docs/glob/sub/*.md";'
commit engine/crates/t/src/lib.rs 'let made = format!("docs/made/{name}.md");'
commit engine/crates/t/README.md 'This page names "docs/notes/b.md" and is no Rust source.'
git update-ref refs/remotes/origin/main HEAD

# `paths <case> <branch> <event> <ref> <after_merge> <engine> <tools>`: the
# gate on <branch> of the repository above exits 0 and writes the three lines.
paths() {
  git checkout --quiet "$2" || {
    failed=$((failed + 1))
    printf '  FAIL %s: no branch %s\n' "$1" "$2"
    return
  }
  gate_in "$repo" "$3" "$4"
  same "$1: exit 0" 0 "$status"
  same "$1" "after_merge=$5 engine=$6 tools=$7" "$got"
}

# The decisive shape: an engine path changed in the first commit of the
# branch, and the head commit, which is all a later push adds, changes one
# document.
git checkout --quiet -b engine-then-docs origin/main
commit engine/crates/x/src/lib.rs 'first commit'
commit docs/a.md 'head commit'

change docs-only docs/a.md
git checkout --quiet -b at-main origin/main

# A rename out of `engine/`. Git's rename detection prints only the new path,
# so a gate that reads it sees `docs/lib.rs` and nothing under `engine/`.
git checkout --quiet -b rename-out origin/main
git mv engine/crates/x/src/lib.rs docs/lib.rs
git commit --quiet -m 'move an engine source out'

git checkout --quiet -b delete-engine origin/main
git rm --quiet engine/crates/x/src/lib.rs
git commit --quiet -m 'delete an engine source'

printf '# the decisive case of the paths: an engine path in an earlier commit of the branch\n'
paths 'an engine path in the first commit and a document in the head commit, on a push' engine-then-docs push refs/heads/engine-then-docs false true false
same '  the line of the engine output names the path' 1 "$(printf '%s\n' "$log" | grep -c -F ' engine/crates/x/src/lib.rs ')"
same '  no summary line says that the engine steps did not run' 0 "$(printf '%s\n' "$summary" | grep -c -F 'Engine tests')"
paths 'the same branch on a pull request event' engine-then-docs pull_request refs/pull/7/merge false true false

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
same '  one summary line names the required check Engine tests' 1 "$(printf '%s\n' "$summary" | grep -c -F '`Engine tests`')"
same '  that line says the check is green with no engine test run' 1 "$(printf '%s\n' "$summary" | grep -F '`Engine tests`' | grep -c -F 'no engine test ran')"
same '  one summary line names the script suites' 1 "$(printf '%s\n' "$summary" | grep -c -F 'script suites')"
same '  each of the three says where the steps run' 3 "$(printf '%s\n' "$summary" | grep -c -F 'The push run on `main` runs them')"
paths 'the same branch on a pull request event' docs-only pull_request refs/pull/7/merge false false false
paths 'a branch with no commit of its own' at-main push refs/heads/at-main false false false
paths 'a rename of a file out of engine/' rename-out push refs/heads/rename-out false true false
paths 'a file deleted under engine/' delete-engine push refs/heads/delete-engine false true false

printf '# every path outside the three corpus paths runs the engine steps\n'
# The first rows are paths that an engine test or a step of the `engine` job
# is known to read by name, with the test beside the path in the header of the
# gate. The rows after `LICENSE` are paths that nobody traced to a test. They
# run the engine steps too, because the run set is every path but three, so a
# read that no search found cannot skip the suite. The second column is the
# `tools` output.
n=0
while read -r path tools; do
  n=$((n + 1))
  change "e-$n" "$path"
  paths "a change to $path" "e-$n" push "refs/heads/e-$n" false true "$tools"
  same "  the line of the engine output names $path" 1 "$(printf '%s\n' "$log" | grep -F 'engine steps' | grep -c -F " $path ")"
done <<'ROWS'
engine/Cargo.toml false
engine/crates/check/tests/fixtures/a/docs/b.md false
.github/workflows/ci.yml true
.github/workflows/engine-windows.yml true
.githooks/merge-regenerate true
.gitattributes false
tools/ci/toolchain.sh true
tools/hw-cargo true
tools/hw-cargo-link-fixtures.sh true
tools/repo/crates-index-wait.sh true
tools/probe/layer-campaign.spec true
tools/probe/additive-campaign.spec true
tools/probe/arms/hooks/.claude/settings.json true
taxonomy-source/headwater-standard/taxonomy.yml false
.claude/agents/hw-build.md true
.claude/settings.json true
.agents/skills/headwater-orient/SKILL.md false
.codex/hooks.json false
AGENTS.md false
.mcp.json false
mkdocs.yml false
README.md false
site/index.html false
site/changelog/index.html false
.headwater/packages/headwater-standard/taxonomy.yml false
.headwater/taxonomy.lock false
.headwater/taxonomy.yml false
.headwater/overlay.yml false
.headwater/probe.yml false
LICENSE false
integrations/vscode/package.json false
site/style.css false
mkdocs/overrides/main.html false
.headwater/corpora.yml false
.headwater/embedding.yml false
tools/run/run-dir.sh true
tools/site/site-links.sh true
.github/ISSUE_TEMPLATE/issue.md true
ROWS

printf '# a change to corpus content alone skips the engine steps\n'
n=0
while read -r path; do
  n=$((n + 1))
  change "c-$n" "$path"
  paths "a change to $path" "c-$n" push "refs/heads/c-$n" false false false
done <<'ROWS'
docs/a.md
docs/how-to/check-layer.md
docs/engine/x.md
docs/tools/ci/x.md
docs/README.md
docs/site/index.html
docs/mkdocs.yml
.headwater/ids/pd/HW-PD-0001
.headwater/capture-cost.jsonl
ROWS
git checkout --quiet -b corpus-three origin/main
commit docs/a.md 'a document'
commit .headwater/ids/pd/HW-PD-0002 'its claim'
commit .headwater/capture-cost.jsonl 'its reading'
paths 'a new document with its claim and its capture-cost reading' corpus-three push refs/heads/corpus-three false false false
git checkout --quiet -b corpus-and-one origin/main
commit docs/a.md 'a document'
commit .headwater/ids/pd/HW-PD-0003 'its claim'
commit LICENSE 'one more file'
commit zz.txt 'and a second one'
commit docs/a.md 'a document again'
paths 'the same with two files outside the three in middle commits' corpus-and-one push refs/heads/corpus-and-one false true false
same '  the line of the engine output names the first of the two, as git orders them' 1 "$(printf '%s\n' "$log" | grep -F 'engine steps' | grep -c -F ' LICENSE ')"

printf '# a document that an engine source names, or one under a directory it names, runs the engine steps\n'
n=0
while read -r path; do
  n=$((n + 1))
  change "d-$n" "$path"
  paths "a change to $path" "d-$n" push "refs/heads/d-$n" false true false
  same "  the line of the engine output names $path" 1 "$(printf '%s\n' "$log" | grep -F 'engine steps' | grep -c -F " $path ")"
done <<ROWS
$entries/design-spec/bundle.yml
docs/probes/a.md
docs/probes/sub/b.md
docs/spec/check-layer.md
docs/rel/d.md
docs/frag/c.md
docs/glob/sub/a.md
docs/made/a.md
ROWS
git checkout --quiet -b named-last origin/main
commit docs/a.md 'a document no source names'
commit docs/z.md 'another'
commit docs/probes/a.md 'one under a directory a source names'
commit docs/spec/x.md 'one under another directory a source names'
paths 'two documents no source names and two a source names' named-last push refs/heads/named-last false true false
same '  the line of the engine output names the first of the two, and the literal that names it' 'merge-gate: the engine steps run, because this change names docs/probes/a.md since its merge base with origin/main, and an engine source names docs/probes' "$(printf '%s\n' "$log" | grep -F 'engine steps')"

printf '# a document beside a named one, and one that only a file that is no Rust source names, skips the engine steps\n'
n=0
while read -r path; do
  n=$((n + 1))
  change "n-$n" "$path"
  paths "a change to $path" "n-$n" push "refs/heads/n-$n" false false false
done <<ROWS
$entries/design-spec/doctrine.md
$entries/design-spec/bundle.yml.bak
$entries/a.md
docs/probesx/a.md
docs/probes.md
docs/specx/a.md
docs/notes/b.md
docs/rel/e.md
docs/glob/a.md
docs/frag/c.md.bak
ROWS

printf '# the gate decides the same from a list of paths on standard input, and writes no output file\n'
# `sh tools/ci/merge-gate.sh --paths` is how a count over many commits is
# made, and how the last table of this suite reads the engine sources of this
# tree. It reads no event and no history.
listed() { (cd "$repo" && printf '%s\n' "$@" | GITHUB_OUTPUT="$out" GITHUB_STEP_SUMMARY="$sum" sh "$tool" --paths 2>&1); }
: >"$out"
: >"$sum"
same 'one document no source names' 'engine=false tools=false' "$(listed docs/a.md)"
same 'a document a source names' 'engine=true tools=false' "$(listed docs/a.md $entries/design-spec/bundle.yml)"
same 'a document under a directory a source names' 'engine=true tools=false' "$(listed docs/probes/x/y.md)"
same 'a tools path' 'engine=true tools=true' "$(listed tools/run/run-dir.sh)"
same 'a new document with its claim and its reading' 'engine=false tools=false' "$(listed docs/a.md .headwater/ids/pd/HW-PD-0009 .headwater/capture-cost.jsonl)"
same 'no path at all' 'engine=false tools=false' "$(cd "$repo" && sh "$tool" --paths </dev/null 2>&1)"
same 'the list mode wrote no line to the output file or the summary' '' "$(cat "$out" "$sum")"

# Paths that only look like one of the three corpus paths, or like a prefix of
# the tools run set. Each pattern is anchored at both ends where the path is
# one file, and at the start where it is a directory. So each of these runs
# the engine steps, and none is a tools path.
printf '# a path that only looks like corpus content runs the engine steps, and a look-alike of a tools prefix skips the script suites\n'
n=0
while read -r path; do
  n=$((n + 1))
  change "l-$n" "$path"
  paths "a change to $path" "l-$n" push "refs/heads/l-$n" false true false
done <<'ROWS'
docsx/a.md
DOCS/a.md
xdocs/a.md
docs.md
x/docs/a.md
.headwater/idsx/a
.headwater/ids.md
x.headwater/ids/a
.headwater/capture-cost.jsonl.bak
.headwater/capture-cost.json
x.headwater/capture-cost.jsonl
.headwater/notes/a.md
xtools/a
site/tools/x.sh
.githooksx/a
.claudex/a
.githubx/a
ROWS

printf '# a name git quotes is read as a path of both sets, and a non-ASCII name is read as it is\n'
change always-quoted 'docs/a"b.md'
paths 'a name with a double quote, which the gate cannot read' always-quoted push refs/heads/always-quoted false true true
change plain-non-ascii "docs/$(printf '\303\251').md"
paths 'a non-ASCII name under docs/' plain-non-ascii push refs/heads/plain-non-ascii false false false
change engine-non-ascii "engine/$(printf '\303\251').rs"
paths 'a non-ASCII name under engine/, which is no tools path' engine-non-ascii push refs/heads/engine-non-ascii false true false

# A `git diff` that fails. The wrapper passes every other call to git, so the
# merge base is found and the diff alone fails.
printf '# each error runs every step\n'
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
same 'a git diff that fails runs both' 'after_merge=false engine=true tools=true' "$(tr '\n' ' ' <"$out" | sed 's/ $//')"

bare="$scratch/no-origin"
fresh "$bare"
commit docs/a.md base
git checkout --quiet -b feature
commit docs/a.md 'a change'
gate_in "$bare" push refs/heads/feature
same 'a repository with no origin/main runs both' 'after_merge=false engine=true tools=true' "$got"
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
same 'a branch with no merge base runs both' 'after_merge=false engine=true tools=true' "$got"

# With no `engine/crates` the gate cannot say which documents the engine
# sources name, so a change to a document runs the engine steps.
noengine="$scratch/no-engine"
fresh "$noengine"
commit docs/a.md base
git update-ref refs/remotes/origin/main HEAD
git checkout --quiet -b feature
commit docs/a.md 'a change'
gate_in "$noengine" push refs/heads/feature
same 'a change to a document in a repository with no engine sources runs the engine steps' 'after_merge=false engine=true tools=false' "$got"
cd "$root" || exit 1

# --- the documents that the engine sources of this tree name ----------------

# The cases above plant their own engine sources. These read the ones of this
# tree, with a command that is not the gate: each string literal of a Rust
# source under `engine/crates` that opens `docs/` and names a file or a
# directory of this tree. A change to each such file, or to a file under each
# such directory, must write `engine=true`. `docs` itself is left out, because
# the tests that walk the whole corpus are the risk the gate accepts. So a test that starts to read a
# document by name puts that document in the engine run set with no edit to
# the gate, and this table shows it for every one.
printf '# each document that an engine source of this tree names runs the engine steps\n'
if [ -d "$root/engine/crates" ]; then
  grep -r -o -h --include='*.rs' -E '"docs/[^"\\ ]*"' "$root/engine/crates" | tr -d '"' | sed 's|/*$||' | grep -v -x -e docs -e '.*/\.' -e '.*/\.\.' -e '.*/\.\./.*' | sort -u >"$scratch/named"
  shown=0
  missed=''
  while IFS= read -r path; do
    if [ -d "$root/$path" ]; then
      probe="$path/zz-merge-gate.md"
    elif [ -e "$root/$path" ]; then
      probe=$path
    else
      continue
    fi
    shown=$((shown + 1))
    answer=$(cd "$root" && printf '%s\n' "$probe" | sh "$tool" --paths 2>&1)
    [ "$answer" = 'engine=true tools=false' ] || missed="$missed $probe"
  done <"$scratch/named"
  same "no document that an engine source names skips the engine steps ($shown shown)" '' "$missed"
  same 'the derivation finds documents, so the case above is no pass over nothing' yes "$([ "$shown" -ge 20 ] && echo yes || echo "only $shown")"
  # The bundle of the design-spec entry is the document whose change showed
  # the hole, and `engine/crates/ref/tests/fixtures.rs` reads it.
  for path in "$entries/design-spec/bundle.yml" docs/spec/decisions.md docs/interfaces/headwater-check.md; do
    same "the derivation lists $path" 1 "$(grep -c -x -F "$path" "$scratch/named")"
    same "  and a change to it writes engine=true" 'engine=true tools=false' "$(cd "$root" && printf '%s\n' "$path" | sh "$tool" --paths 2>&1)"
  done
  same 'a document of this tree that no engine source names skips' 'engine=false tools=false' "$(cd "$root" && printf '%s\n' docs/zz-no-source-names-this/a.md | sh "$tool" --paths 2>&1)"
else
  failed=$((failed + 1))
  printf '  FAIL no engine sources at %s, so the derived set cannot be shown\n' "$root/engine/crates"
fi

# --- the workflow ------------------------------------------------------------

# `wiring <file>` prints one line for each way the workflow at <file> does not
# honor the gate, and nothing when it does.
wiring_py='
import sys
try:
    import yaml
except ImportError:
    print("PyYAML is not installed, so the workflow cannot be read")
    sys.exit(0)
COND = "steps.merge_gate.outputs.after_merge != \x27false\x27"
JOB_IF = "${{ !cancelled() && (github.event_name == \x27push\x27 || github.event_name == \x27merge_group\x27 || github.event.pull_request.head.repo.full_name != github.repository) }}"
NAMES = (("engine", "Engine tests"), ("headwater", "headwater check (advisory)"))
MOVED = ("sh .githooks/fixtures.sh", "sh tools/ci/beside.sh wait color-fixtures", "sh .claude/hooks/fixtures.sh", "sh tools/site/figures-fixtures.sh")
START = "sh tools/ci/beside.sh start color-fixtures sh tools/engine/color-fixtures.sh"
GUARD = "if [ \"$AFTER_MERGE\" != false ]; then"
COND_E = "steps.merge_gate.outputs.engine != \x27false\x27"
COND_E_HOSTED = COND_E + " && runner.environment == \x27github-hosted\x27"
COND_T = "steps.merge_gate.outputs.tools != \x27false\x27"
UNMOUNT = "sudo umount \"$RUNNER_TEMP/mount-point\" 2>/dev/null || true"
UNMOUNT_IF = "always() && runner.environment == \x27github-hosted\x27"
TOOLS = sys.argv[2].split()
REQUIRED = (("engine", "Format", COND_E), ("engine", "Lint", COND_E), ("engine", "Test", COND_E), ("headwater", "Build the engine", None), ("headwater", "The committed lock is what the sources resolve to", None), ("headwater", "Every projection is what this corpus produces", None), ("headwater", "Check this corpus", None))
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
esteps = steps_of("engine")
first = esteps[0] if esteps else {}
depth = first.get("with") if isinstance(first.get("with"), dict) else {}
if not str(first.get("uses", "")).startswith("actions/checkout@") or str(depth.get("fetch-depth")) != "0":
    print("the first step of the `engine` job is not a checkout with `fetch-depth: 0`, so its gate finds no `origin/main` and no step of the job ever skips")
egate_at = gate_of("engine", "the `merge_gate` step of the `engine` job")
if egate_at is not None and egate_at != 1:
    print("the `merge_gate` step of the `engine` job is not directly after the checkout, so a step before it reads an output that nothing wrote yet")
allowed_engine = []
for i, st in enumerate(esteps):
    if egate_at is None or i <= egate_at:
        continue
    if run_of(st) == UNMOUNT:
        if st.get("if") != UNMOUNT_IF:
            print("the unmount step of the `engine` job runs on `" + str(st.get("if")) + "` and not on `" + UNMOUNT_IF + "`; it reads no gate, because its command passes when nothing is mounted")
        continue
    allowed_engine.append(id(st))
    name = str(st.get("name"))
    if "if" not in st:
        print("the step `" + name + "` of the `engine` job carries no condition, so it runs on a change that names no engine path, after the gate skipped the toolchain step")
    elif st.get("if") not in (COND_E, COND_E_HOSTED):
        print("the step `" + name + "` of the `engine` job skips on `" + str(st.get("if")) + "` and not on `" + COND_E + "`, alone or before `&& runner.environment == \x27github-hosted\x27`")
    if "continue-on-error" in st:
        print("the step `" + name + "` of the `engine` job carries `continue-on-error`, so it can fail and the required check stays green")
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
    if gate_at is not None and at[0] < gate_at:
        print("the step that runs `sh " + run + "` comes before the `merge_gate` step, so it reads an output that nothing wrote yet")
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
        if id(st) not in allowed_engine and "outputs.engine" in text:
            said = True
            print(where + "the `engine` output of the merge gate, and only a step of the `engine` job after its gate may")
        if id(st) not in allowed_tools and "outputs.tools" in text:
            said = True
            print(where + "the `tools` output of the merge gate, and it runs no script suite that tools/ci/merge-gate-fixtures.sh declares for that output")
        if not said and "merge_gate" in text and id(st) not in allowed and id(st) not in allowed_engine and id(st) not in allowed_tools:
            print(where + "the merge gate, and it is not one of the places that do")
for job, name, cond in REQUIRED:
    at = [st for st in steps_of(job) if st.get("name") == name]
    if len(at) != 1:
        print(str(len(at)) + " steps of the job `" + job + "` are named `" + name + "`; it is on the required path of a pull request, so name its new title in tools/ci/merge-gate-fixtures.sh")
    elif cond is None and "if" in at[0]:
        print("the step `" + name + "` carries a condition, and it is on the required path of a pull request")
    elif cond is not None and at[0].get("if") != cond:
        print("the step `" + name + "` of the required job `" + job + "` does not skip on `" + cond + "` and on nothing else")
suite = [st for job in jobs for st in steps_of(job) if run_of(st) == "sh tools/ci/merge-gate-fixtures.sh"]
if len(suite) != 1 or "if" in suite[0]:
    print("ci.yml does not run `sh tools/ci/merge-gate-fixtures.sh` in one step with no condition")
'
wiring() { python3 -c "$wiring_py" "$1" "$tools_suites" 2>&1; }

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
cond_e_re='^        if: steps\.merge_gate\.outputs\.engine != .false.$'
cond_eh_re='^        if: steps\.merge_gate\.outputs\.engine != .false. && runner\.environment == .github-hosted.$'
cond_t_re='^        if: steps\.merge_gate\.outputs\.tools != .false.$'
job_if_re='^    if: \$\{\{ !cancelled\(\) && \(github\.event_name == .push. \|\| github\.event_name == .merge_group. '
q="'"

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
engine_plain=$(grep -c -E "$cond_e_re" "$workflow")
engine_hosted=$(grep -c -E "$cond_eh_re" "$workflow")
tools_count=$(printf '%s\n' $tools_suites | grep -c .)
same 'every step of the engine job after its gate, but the unmount, carries the engine condition as text' \
  "$(python3 -c 'import sys, yaml; print(len(yaml.safe_load(open(sys.argv[1]))["jobs"]["engine"]["steps"]) - 3)' "$workflow" 2>&1)" "$((engine_plain + engine_hosted))"
same 'three steps of the engine job join the engine condition with the hosted runner' 3 "$engine_hosted"
same 'one step of ci.yml for each declared script suite carries the tools condition as text' "$tools_count" "$(grep -c -E "$cond_t_re" "$workflow")"
same 'two checkouts of ci.yml fetch the whole history' 2 "$(grep -c -E '^          fetch-depth: 0$' "$workflow")"
same 'two jobs of ci.yml carry the job-level condition as text' 2 "$(grep -c -E "$job_if_re" "$workflow")"

printf '# an edit that is not about the gate passes\n'
passes 'another step renamed' sed 's/^      - name: The skills say what this engine does$/      - name: The skills say something else/'
passes 'a moved step renamed, because the step is found by what it runs' sed 's/^      - name: The commit gate refuses what it claims to refuse$/      - name: The commit gate, renamed/'
passes 'a step added to the headwater job that reads no gate' sed 's/^      - name: The commit gate refuses what it claims to refuse$/      - name: A new step\n        run: true\n&/'
passes 'a step added to the engine job that carries the engine condition' sed "s/^      - name: Lint\$/      - name: A new step\n        if: steps.merge_gate.outputs.engine != ${q}false${q}\n        run: true\n&/"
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
broken 'a step of the headwater job on the engine output' 'of the job `headwater` reads the `engine` output of the merge gate' \
  sed "s/^        run: sh tools\\/ci\\/probe-gate-fixtures\\.sh\$/        if: steps.merge_gate.outputs.engine != ${q}false${q}\\n&/"
broken 'a step that reads an output the gate does not write' 'of the job `headwater` reads the merge gate, and it is not one of the places that do' \
  sed "s/^        run: sh tools\\/ci\\/probe-gate-fixtures\\.sh\$/        if: steps.merge_gate.outputs.docs != ${q}false${q}\\n&/"

printf '# every step of the engine job after its gate skips on the literal false of the engine output\n'
n=0
while [ "$n" -lt "$engine_plain" ]; do
  n=$((n + 1))
  broken "engine step $n with no condition" 'of the `engine` job carries no condition' nth "$n" "$cond_e_re"
done
n=0
while [ "$n" -lt "$engine_hosted" ]; do
  n=$((n + 1))
  broken "hosted engine step $n without the engine clause" "of the \`engine\` job skips on \`runner.environment == 'github-hosted'\`" \
    nth "$n" "$cond_eh_re" "        if: runner.environment == 'github-hosted'"
done
broken 'Test with no condition' 'the step `Test` of the `engine` job carries no condition' \
  sed '/^      - name: Test$/{n;d;}'
broken 'Test with no condition is also refused as a required step' 'the step `Test` of the required job `engine` does not skip on' \
  sed '/^      - name: Test$/{n;d;}'
broken "Test on == 'true', which skips when the gate wrote nothing" "the step \`Test\` of the \`engine\` job skips on \`steps.merge_gate.outputs.engine == 'true'\`" \
  sed "/^      - name: Test\$/{n;s/!= ${q}false${q}/== ${q}true${q}/;}"
broken 'Test on the boolean false, which no output is' 'the step `Test` of the `engine` job skips on' \
  sed "/^      - name: Test\$/{n;s/!= ${q}false${q}/!= false/;}"
broken 'Test on the engine output or the hosted runner, which grants a run' 'the step `Test` of the `engine` job skips on' \
  sed "/^      - name: Test\$/{n;s/\$/ || runner.environment == ${q}github-hosted${q}/;}"
broken 'Test on the gate of another step id' 'the step `Test` of the `engine` job skips on' \
  sed "/^      - name: Test\$/{n;s/merge_gate/probe_gate/;}"
broken 'Test renamed, so that nothing holds the step by its name' '0 steps of the job `engine` are named `Test`' \
  sed 's/^      - name: Test$/      - name: The suite/'
broken 'a step of the engine job on the tools output' 'of the job `engine` reads the `tools` output of the merge gate' \
  nth 3 "$cond_e_re" "        if: steps.merge_gate.outputs.tools != 'false'"
broken 'a step of the engine job on after_merge' 'of the job `engine` reads the merge gate, and it is not one of the five places that read `after_merge`' \
  nth 3 "$cond_e_re" "        if: steps.merge_gate.outputs.after_merge != 'false'"
broken 'a step added to the engine job with no condition' 'the step `A new step` of the `engine` job carries no condition' \
  sed 's/^      - name: Lint$/      - name: A new step\n        run: true\n&/'
broken 'an engine step that can fail and pass' 'the step `Test` of the `engine` job carries `continue-on-error`' \
  sed 's/^      - name: Test$/&\n        continue-on-error: true/'
broken 'the unmount step on the engine output' 'the unmount step of the `engine` job runs on' \
  sed "s/^        if: always() && runner\\.environment == ${q}github-hosted${q}\$/        if: always() \\&\\& steps.merge_gate.outputs.engine != ${q}false${q} \\&\\& runner.environment == ${q}github-hosted${q}/"
broken 'the unmount step without always()' 'the unmount step of the `engine` job runs on' \
  sed "s/^        if: always() && runner\\.environment == ${q}github-hosted${q}\$/        if: runner.environment == ${q}github-hosted${q}/"

printf '# the gate step of the engine job runs directly after a checkout of the whole history\n'
broken 'the engine checkout without fetch-depth' 'the first step of the `engine` job is not a checkout with `fetch-depth: 0`' \
  nth 1 '^          fetch-depth: 0$'
broken 'the engine checkout at a depth of 1' 'the first step of the `engine` job is not a checkout with `fetch-depth: 0`' \
  nth 1 '^          fetch-depth: 0$' '          fetch-depth: 1'
broken 'no step with id: merge_gate in the engine job' 'the `engine` job has 0 steps with `id: merge_gate`' \
  nth 1 '^        id: merge_gate$'
broken 'the merge_gate step of the engine job after Format' 'the `merge_gate` step of the `engine` job is not directly after the checkout' \
  sed -e '0,/^        id: merge_gate$/{/^        id: merge_gate$/d;}' -e 's/^      - name: Lint$/      - name: A late gate\n        id: merge_gate\n        env:\n          EVENT: ${{ github.event_name }}\n        run: sh tools\/ci\/merge-gate.sh\n&/'
broken 'the merge_gate step of the engine job without EVENT' 'the `merge_gate` step of the `engine` job does not set EVENT' \
  sed '0,/^        id: merge_gate$/{/^        id: merge_gate$/{n;N;d;}}'
broken 'the merge_gate step of the engine job with a condition' 'the `merge_gate` step of the `engine` job carries a condition' \
  sed "0,/^        id: merge_gate\$/s/^        id: merge_gate\$/&\\n        if: github.event_name == ${q}push${q}/"
broken 'a merge_gate step of the engine job that runs something after the gate' 'the `merge_gate` step of the `engine` job does not run `sh tools/ci/merge-gate.sh` and nothing else' \
  sed '0,/^        run: sh tools\/ci\/merge-gate\.sh$/s/^        run: sh tools\/ci\/merge-gate\.sh$/& \&\& echo engine=false >> "$GITHUB_OUTPUT"/'

printf '# each declared script suite skips on the literal false of the tools output\n'
n=0
for suite in $tools_suites; do
  n=$((n + 1))
  broken "\`sh $suite\` with no condition" "the step that runs \`sh $suite\` carries no condition" nth "$n" "$cond_t_re"
  broken "\`sh $suite\` on == 'true', which skips when the gate wrote nothing" "the step that runs \`sh $suite\` skips on \`steps.merge_gate.outputs.tools == 'true'\`" \
    nth "$n" "$cond_t_re" "        if: steps.merge_gate.outputs.tools == 'true'"
done
broken 'a script suite on the engine output' "the step that runs \`sh tools/run/run-dir-fixtures.sh\` skips on \`steps.merge_gate.outputs.engine != 'false'\`" \
  nth 1 "$cond_t_re" "        if: steps.merge_gate.outputs.engine != 'false'"
broken 'a script suite on after_merge' 'reads the merge gate, and it is not one of the five places that read `after_merge`' \
  nth 1 "$cond_t_re" "        if: steps.merge_gate.outputs.after_merge != 'false'"
broken 'a script suite that can fail and pass' 'the step that runs `sh tools/ci/beside-fixtures.sh` carries `continue-on-error`' \
  sed 's/^        run: sh tools\/ci\/beside-fixtures\.sh$/        continue-on-error: true\n&/'
broken 'a script suite whose shell discards its failure' 'the step that runs `sh tools/ci/beside-fixtures.sh` carries `shell`' \
  sed 's/^        run: sh tools\/ci\/beside-fixtures\.sh$/        shell: bash -c "{0} || true"\n&/'
broken 'a declared script suite that no step runs' '0 steps of the `headwater` job run `sh tools/ci/beside-fixtures.sh`' \
  sed 's/^        run: sh tools\/ci\/beside-fixtures\.sh$/        run: true/'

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
broken 'the headwater job renamed' 'the job `headwater` is named `headwater check`' \
  sed 's/^    name: headwater check (advisory)$/    name: headwater check/'
broken 'the job-level condition of engine changed' 'the job-level condition of `engine` changed' \
  nth 1 "$job_if_re" "    if: github.event_name != 'pull_request'"
broken 'the job-level condition of headwater changed' 'the job-level condition of `headwater` changed' \
  nth 2 "$job_if_re" "    if: github.ref == 'refs/heads/main'"
broken 'the job-level condition of headwater removed' 'the job-level condition of `headwater` changed' \
  nth 2 "$job_if_re"
broken 'a job-level condition that reads the engine output' 'the job `engine` reads the merge gate outside its steps' \
  nth 1 "$job_if_re" "    if: steps.merge_gate.outputs.engine != 'false'"
broken 'a job-level condition that reads the tools output' 'the job `headwater` reads the merge gate outside its steps' \
  nth 2 "$job_if_re" "    if: steps.merge_gate.outputs.tools != 'false'"
broken 'a push trigger that leaves main out, so nothing runs the four suites' 'the push trigger of ci.yml is not every branch and nothing else' \
  sed "s/^    branches: \\[${q}\\*\\*${q}\\]\$/    branches: [${q}**${q}, ${q}!main${q}]/"
broken 'the headwater job with continue-on-error, so a red suite on main leaves the run green' 'the job `headwater` carries `continue-on-error`' \
  sed 's/^    name: headwater check (advisory)$/&\n    continue-on-error: true/'
broken 'a moved step whose shell discards its failure' 'the step that runs `sh tools/site/figures-fixtures.sh` carries `shell`' \
  sed 's/^        run: sh tools\/site\/figures-fixtures\.sh$/        shell: bash -c "{0} || true"\n&/'
broken 'the color-fixtures guard nested inside the guard of the probe gate' 'the guard of the `color-fixtures` start is inside another `if`' \
  sed -e '/^          if \[ "\$AFTER_MERGE" != false \]; then$/,/^          fi$/d' -e 's/^          if \[ "\$PROBE_RUN" != false \]; then$/&\n            if [ "$AFTER_MERGE" != false ]; then\n              sh tools\/ci\/beside.sh start color-fixtures sh tools\/engine\/color-fixtures.sh\n            fi/'
broken 'the suite that holds this table taken out of ci.yml' 'ci.yml does not run `sh tools/ci/merge-gate-fixtures.sh`' \
  sed 's/^        run: sh tools\/ci\/merge-gate-fixtures\.sh$/        run: true/'

printf '\n%s passed, %s failed\n' "$passed" "$failed"
[ "$failed" -eq 0 ]
