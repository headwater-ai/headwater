#!/bin/sh
# SPDX-License-Identifier: Apache-2.0
#
# What holds `tools/ci/merge-gate.sh` (#2630), and what holds each place of
# `.github/workflows/ci.yml` that reads one of its two outputs. The gate
# moves four suites of the `headwater` job from every branch push to the push
# run on `main`, and it skips fourteen script suites on a change that names no
# path of the tools run set.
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
# The decisive case of the path output is a branch whose first commit changes
# `tools/run/x.sh` and whose head commit changes only `docs/a.md`. A push to
# that branch must write `tools=true`. A gate that reads the last push, or
# `HEAD^`, and not the merge base with `origin/main`, writes `false` there,
# and a change to a script merges with its suite unrun. The cases beside it
# hold that a push to `main` reads no path, that each path of the run set runs
# the suites, that a look-alike path does not, and that each error runs them.
#
# The last table reads the workflow with PyYAML, because a branch never
# takes the path of `main` in its own CI: the tree passes, and a copy with one
# edit is refused. The edits are the ways the workflow can stop honoring the
# gate. A moved step with no condition runs on every push again. A condition
# of `== 'true'` skips the step when the gate wrote nothing. A start of
# `color-fixtures` that the gate skips, beside a wait that it does not, fails
# the job, because a wait on a name that nothing started fails
# (`tools/ci/beside.sh`). A sixth step with the condition takes away a check
# that nobody ruled on. For the path output the edits are a `tools` condition
# on a step that this suite does not declare, and a step of the `engine` job
# that reads the gate.
#
# No step of the `engine` job reads the gate. An `engine` output that skipped
# the engine steps by path was built and removed on 2026-12-24, and the header
# of `tools/ci/merge-gate.sh` says why. So `Format`, `Lint` and `Test` carry
# no condition, as the four steps of the `headwater` job on the required path
# do, and this suite refuses a gate step or an `engine` output in that job.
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
# gate writes `true` for the path output when it can read no history.
gate() { gate_in "$scratch/empty" "$1" "$2"; }

# `row <case> <event> <ref> <true|false>`: the gate exits 0, writes the two
# output lines, prints two lines, and writes the summary line of the four
# suites only on `false`. It writes no summary line for the path output,
# because it is `true` where there is no history.
row() {
  gate "$2" "$3"
  same "$1: exit 0" 0 "$status"
  same "$1: writes after_merge=$4, the path output true, and no other line" "after_merge=$4 tools=true" "$got"
  same "$1: prints one line for each output" 2 "$(printf '%s\n' "$log" | grep -c .)"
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
same 'a line another writer put in the output file stays' 'other=1 after_merge=false tools=true' "$(tr '\n' ' ' <"$out" | sed 's/ $//')"
log=$(cd "$scratch/empty" && EVENT=push GITHUB_REF=refs/heads/some-branch GITHUB_OUTPUT= GITHUB_STEP_SUMMARY= sh "$tool" 2>&1)
same 'with no GITHUB_OUTPUT and no GITHUB_STEP_SUMMARY the gate still exits 0' 0 "$?"
same '  and it prints its two lines and no error' 2 "$(printf '%s\n' "$log" | grep -c .)"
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

# `paths <case> <branch> <event> <ref> <after_merge> <tools>`: the gate on
# <branch> of the repository above exits 0 and writes the two lines.
paths() {
  git checkout --quiet "$2" || {
    failed=$((failed + 1))
    printf '  FAIL %s: no branch %s\n' "$1" "$2"
    return
  }
  gate_in "$repo" "$3" "$4"
  same "$1: exit 0" 0 "$status"
  same "$1" "after_merge=$5 tools=$6" "$got"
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
paths 'a tools path in the first commit and a document in the head commit, on a push' tools-then-docs push refs/heads/tools-then-docs false true
same '  the line of the tools output names the path' 1 "$(printf '%s\n' "$log" | grep -c -F ' tools/run/x.sh ')"
same '  no summary line says that the script suites did not run' 0 "$(printf '%s\n' "$summary" | grep -c -F 'script suites')"
paths 'the same branch on a pull request event' tools-then-docs pull_request refs/pull/7/merge false true

printf '# a push to main reads no path, whatever the change is\n'
paths 'a push to refs/heads/main whose change names one document' docs-only push refs/heads/main true true
paths 'a push to refs/heads/main whose change names no path' at-main push refs/heads/main true true
paths 'a workflow_dispatch run on a branch that changes one document' docs-only workflow_dispatch refs/heads/docs-only true true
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

printf '# a change that names no path of the tools run set skips the script suites\n'
paths 'a branch that changes one document' docs-only push refs/heads/docs-only false false
same '  it prints one line for each output' 2 "$(printf '%s\n' "$log" | grep -c .)"
same '  it writes one summary line for each output' 2 "$(printf '%s\n' "$summary" | grep -c .)"
same '  one summary line names the script suites' 1 "$(printf '%s\n' "$summary" | grep -c -F 'script suites')"
same '  no summary line names the required check Engine tests' 0 "$(printf '%s\n' "$summary" | grep -c -F 'Engine tests')"
same '  each of the two says where the steps run' 2 "$(printf '%s\n' "$summary" | grep -c -F 'The push run on `main` runs them')"
paths 'the same branch on a pull request event' docs-only pull_request refs/pull/7/merge false false
paths 'a branch with no commit of its own' at-main push refs/heads/at-main false false
paths 'a rename of a file out of tools/' rename-out push refs/heads/rename-out false true
paths 'a file deleted under tools/' delete-tools push refs/heads/delete-tools false true

# The gate reads commits, from the merge base to `HEAD`. A file that is
# changed in the work tree and not committed is no part of what merges.
git checkout --quiet docs-only
echo 'not committed' >>tools/run/x.sh
gate_in "$repo" push refs/heads/docs-only
same 'a tools path changed in the work tree and not committed, on a branch that changes one document' 'after_merge=false tools=false' "$got"
git checkout --quiet -- tools/run/x.sh

printf '# each path of the tools run set runs the script suites, and no other path does\n'
n=0
while read -r path tools; do
  n=$((n + 1))
  change "p-$n" "$path"
  paths "a change to $path" "p-$n" push "refs/heads/p-$n" false "$tools"
  [ "$tools" = false ] || same "  the line of the tools output names $path" 1 "$(printf '%s\n' "$log" | grep -c -F " $path ")"
done <<'ROWS'
tools/ci/toolchain.sh true
tools/hw-cargo true
tools/run/run-dir.sh true
tools/X.sh true
tools/.x true
tools/probe/arms/hooks/.claude/settings.json true
.githooks/merge-regenerate true
.claude/agents/hw-build.md true
.claude/settings.json true
.github/workflows/ci.yml true
.github/ISSUE_TEMPLATE/issue.md true
engine/Cargo.toml false
engine/crates/x/src/lib.rs false
docs/spec/check-layer.md false
docs/tools/ci/x.md false
.headwater/ids/pd/HW-PD-0001 false
.headwater/taxonomy.lock false
.gitattributes false
.agents/skills/a/SKILL.md false
.codex/hooks.json false
AGENTS.md false
README.md false
mkdocs.yml false
site/index.html false
taxonomy-source/a/bundle.yml false
integrations/vscode/package.json false
ROWS
git checkout --quiet -b docs-then-tools origin/main
commit docs/a.md 'a document'
commit docs/z.md 'another'
commit tools/run/x.sh 'a script'
commit tools/run/y.sh 'another script'
paths 'two documents and two scripts' docs-then-tools push refs/heads/docs-then-tools false true
same '  the line of the tools output names the first script, as git orders them' 1 "$(printf '%s\n' "$log" | grep -c -F ' tools/run/x.sh ')"

printf '# a path that only looks like a path of the tools run set skips the script suites\n'
n=0
while read -r path; do
  n=$((n + 1))
  change "l-$n" "$path"
  paths "a change to $path" "l-$n" push "refs/heads/l-$n" false false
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

printf '# a name git quotes is read as a path of the set, and a non-ASCII name is read as it is\n'
change always-quoted 'docs/a"b.md'
paths 'a name with a double quote, which the gate cannot read' always-quoted push refs/heads/always-quoted false true
change plain-non-ascii "docs/$(printf '\303\251').md"
paths 'a non-ASCII name under docs/' plain-non-ascii push refs/heads/plain-non-ascii false false
change tools-non-ascii "tools/$(printf '\303\251').sh"
paths 'a non-ASCII name under tools/' tools-non-ascii push refs/heads/tools-non-ascii false true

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
paths 'a name under tools/ that is not valid UTF-8, in a UTF-8 locale' tools-not-utf8 push refs/heads/tools-not-utf8 false true
paths 'that name and an ordinary tools path after it, in a UTF-8 locale' tools-not-utf8-and-plain push refs/heads/tools-not-utf8-and-plain false true
paths 'a name under docs/ that is not valid UTF-8, in a UTF-8 locale' docs-not-utf8 push refs/heads/docs-not-utf8 false false
if [ "$had_locale" = unset ]; then unset LC_ALL; else LC_ALL=$had_locale; fi

printf '# the gate decides the same from a list of paths on standard input, and writes no output file\n'
# `sh tools/ci/merge-gate.sh --paths` is how a count over many commits is
# made. It reads no event and no history.
listed() { (cd "$scratch/empty" && printf '%s\n' "$@" | GITHUB_OUTPUT="$out" GITHUB_STEP_SUMMARY="$sum" sh "$tool" --paths 2>&1); }
: >"$out"
: >"$sum"
same 'one document' 'tools=false' "$(listed docs/a.md)"
same 'a document and a tools path' 'tools=true' "$(listed docs/a.md tools/run/run-dir.sh)"
same 'an engine source' 'tools=false' "$(listed engine/crates/x/src/lib.rs)"
same 'a name that git quoted, which the gate cannot read' 'tools=true' "$(listed '"docs/a\"b.md"')"
same 'no path at all' 'tools=false' "$(cd "$scratch/empty" && sh "$tool" --paths </dev/null 2>&1)"
same 'the list mode wrote no line to the output file or the summary' '' "$(cat "$out" "$sum")"

# A `git diff` that fails. The wrapper passes every other call to git, so the
# merge base is found and the diff alone fails.
printf '# each error runs the script suites\n'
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
same 'a git diff that fails runs them' 'after_merge=false tools=true' "$(tr '\n' ' ' <"$out" | sed 's/ $//')"

bare="$scratch/no-origin"
fresh "$bare"
commit docs/a.md base
git checkout --quiet -b feature
commit docs/a.md 'a change'
gate_in "$bare" push refs/heads/feature
same 'a repository with no origin/main runs them' 'after_merge=false tools=true' "$got"
same '  and the gate exits 0' 0 "$status"
same '  and it writes no summary line for the path output' 1 "$(printf '%s\n' "$summary" | grep -c .)"

unrelated="$scratch/unrelated"
fresh "$unrelated"
commit docs/a.md base
git update-ref refs/remotes/origin/main HEAD
git checkout --quiet --orphan stranger
git rm --quiet -r --cached . >/dev/null
commit docs/z.md 'no shared history'
gate_in "$unrelated" push refs/heads/stranger
same 'a branch with no merge base runs them' 'after_merge=false tools=true' "$got"
cd "$root" || exit 1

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
COND_T = "steps.merge_gate.outputs.tools != \x27false\x27"
TOOLS = sys.argv[2].split()
REQUIRED = (("engine", "Format"), ("engine", "Lint"), ("engine", "Test"), ("headwater", "Build the engine"), ("headwater", "The committed lock is what the sources resolve to"), ("headwater", "Every projection is what this corpus produces"), ("headwater", "Check this corpus"))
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
        if not said and "merge_gate" in text and id(st) not in allowed and id(st) not in allowed_tools:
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
tools_count=$(printf '%s\n' $tools_suites | grep -c .)
same 'no line of ci.yml reads an engine output of the gate' 0 "$(grep -c -F 'outputs.engine' "$workflow")"
same 'one step of ci.yml has the id merge_gate' 1 "$(grep -c -E '^        id: merge_gate$' "$workflow")"
same 'one step of ci.yml for each declared script suite carries the tools condition as text' "$tools_count" "$(grep -c -E "$cond_t_re" "$workflow")"
same 'two jobs of ci.yml carry the job-level condition as text' 2 "$(grep -c -E "$job_if_re" "$workflow")"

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
