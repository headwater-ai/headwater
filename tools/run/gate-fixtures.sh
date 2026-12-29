#!/bin/sh
# What holds `tools/run/gate.sh`: one run reads `pre-pr.sh`, `clippy.sh` and
# `mutants.sh`, and one file says what each of them answered. The header of the
# script states the format of that file and the rules, and each case here names
# the rule that it holds.
#
# Run it from anywhere:
#     sh tools/run/gate-fixtures.sh
#
# It needs `git`, `awk`, `sed`, `pgrep`, `pkill`, `ps` and `setsid`. It builds nothing, it starts no
# container, and it writes only under one directory that it makes with `mktemp`
# and removes. Most cases name a stub for each step, with `HW_GATE_PRE_PR`,
# `HW_GATE_CLIPPY` and `HW_GATE_MUTANTS`. A stub alone cannot see a change in
# the lines that a real script prints, so three groups of cases run the real
# scripts over a scratch repository: `pre-pr.sh` and `mutants.sh` with the
# stubs that their own suites use, `clippy.sh` with a `PATH` that has no
# `docker`, and `mutants.sh` under a gate that a signal stops.

set -u

# A host or a harness that exports one of these would change what a case reads.
unset CLAUDE_JOB_DIR HEADWATER_SCRATCH HEADWATER_ENGINE HW_CARGO HW_CARGO_POOL HW_CARGO_POOL_RESERVED \
    HW_CARGO_RESERVED_SLOTS HW_CARGO_SLOT HW_SITE_REVIEW HW_PRE_PR_FIXTURES HW_PRE_PR_JOBS HW_FETCH_TIMEOUT \
    HW_MUTANTS HW_MUTANTS_CAP HW_MUTANTS_CARGO HW_MUTANTS_DIFF HW_MUTANTS_TREE \
    HW_GATE_PRE_PR HW_GATE_CLIPPY HW_GATE_MUTANTS
export GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_NOSYSTEM=1
export GIT_AUTHOR_NAME=t GIT_AUTHOR_EMAIL=t@t GIT_COMMITTER_NAME=t GIT_COMMITTER_EMAIL=t@t

root=$(cd "$(dirname "$0")/../.." && pwd -P)
tool="$root/tools/run/gate.sh"

base=$(cd "${TMPDIR:-/tmp}" && pwd -P) || exit 1
scratch=$(mktemp -d "$base/gate-fixtures.XXXXXX") || exit 1
# The one recursive delete of this suite. It reads the path first: not empty, a
# directory and not a link, directly under the directory that `mktemp` was
# given, and with the prefix of this suite.
cleanup() {
    end_session
    [ -n "$scratch" ] && [ -d "$scratch" ] && [ ! -L "$scratch" ] || return 0
    [ "$(dirname "$scratch")" = "$base" ] || return 0
    case ${scratch##*/} in gate-fixtures.?*) rm -rf -- "$scratch" ;; esac
}
# The session of the gate that a case started with `start`, until the case has
# read what the gate left. `alive` names each process of it that runs, one
# `<pid> <name>` to a line. A process that ended and that nobody has waited for
# is no longer running. `end_session` ends each of them by its pid, so a case
# that fails leaves nothing on the host.
session=''
alive() { ps -s "$session" -o pid=,stat=,comm= | awk '$2 !~ /^Z/ { print $1, $3 }'; }
end_session() {
    [ -n "$session" ] || return 0
    tries=0
    while [ -n "$(alive)" ] && [ "$tries" -lt 50 ]; do
        for left in $(alive | cut -d' ' -f1); do kill -KILL "$left" 2>/dev/null; done
        sleep 0.1
        tries=$((tries + 1))
    done
    session=''
}
trap cleanup EXIT
trap 'exit 129' HUP
trap 'exit 130' INT
trap 'exit 143' TERM

tab=$(printf '\t')
passed=0
failed=0
pass() { printf 'ok   %s\n' "$1"; passed=$((passed + 1)); }
fail() { printf 'FAIL %s\n  %s\n' "$1" "$2"; failed=$((failed + 1)); }
same() {
    if [ "$2" = "$3" ]; then pass "$1"; else fail "$1" "expected \`$2\`, got \`$3\`"; fi
}
# has NAME TEXT FILE and hasnt NAME TEXT FILE: TEXT is a fixed string.
has() {
    if grep -qF -- "$2" "$3" 2>/dev/null; then pass "$1"; else fail "$1" "\`$2\` is not in $3: $(head -n 40 "$3" 2>&1)"; fi
}
hasnt() {
    if [ -f "$3" ] && ! grep -qF -- "$2" "$3"; then pass "$1"; else fail "$1" "\`$2\` is in $3, or there is no such file"; fi
}
absent() { if [ ! -e "$2" ]; then pass "$1"; else fail "$1" "$2 is there: $(head -n 3 "$2")"; fi; }

# --- the stub steps ------------------------------------------------------------
# Each logs its name, runs what its case asks for in the tree, and prints what
# its case says.
export LOG="$scratch/log"
cat > "$scratch/pre-pr" <<'EOF'
printf 'pre-pr %s\n' "$*" >> "$LOG"
printf '%s\n' "${HEADWATER_SCRATCH:-unset}" > "$LOG.scratch"
eval "${PRE_DO:-}"
case "$*" in *--only*) ok='PRE-PR: partial ok (fmt build check fixtures)' ;; *) ok='PRE-PR: ok, workspace suite not run' ;; esac
printf '%s\n' "${PRE_FIRST:-$ok}"
[ -z "${PRE_BLOCK:-}" ] || printf '%s\n' "$PRE_BLOCK"
printf 'LOGS: %s\n' "$LOG.pre-pr"
exit "${PRE_EXIT:-0}"
EOF
cat > "$scratch/clippy" <<'EOF'
printf 'clippy %s\n' "$*" >> "$LOG"
eval "${CLIPPY_DO:-}"
[ -z "${CLIPPY_ERR:-}" ] || printf '%s\n' "$CLIPPY_ERR" >&2
exit "${CLIPPY_EXIT:-0}"
EOF
cat > "$scratch/mutants" <<'EOF'
printf 'mutants %s\n' "$*" >> "$LOG"
eval "${MUT_DO:-}"
printf '%s\n' "${MUT_OUT:-MUTANTS: none, the change touches no engine source}"
exit "${MUT_EXIT:-0}"
EOF
export HW_GATE_PRE_PR="$scratch/pre-pr" HW_GATE_CLIPPY="$scratch/clippy" HW_GATE_MUTANTS="$scratch/mutants"
none_set() {
    PRE_DO='' PRE_FIRST='' PRE_BLOCK='' PRE_EXIT='' CLIPPY_DO='' CLIPPY_ERR='' CLIPPY_EXIT='' MUT_DO='' MUT_OUT='' MUT_EXIT=''
}
export PRE_DO PRE_FIRST PRE_BLOCK PRE_EXIT CLIPPY_DO CLIPPY_ERR CLIPPY_EXIT MUT_DO MUT_OUT MUT_EXIT
none_set

# --- the repository --------------------------------------------------------------
git init -q --bare "$scratch/origin.git"
git clone -q "$scratch/origin.git" "$scratch/main" 2>/dev/null
main="$scratch/main"
mkdir -p "$main/docs/taxonomies" "$main/docs/evaluations" "$main/engine/crates/check/src" "$main/tools/run" "$main/tools/engine"
printf 'stale\n' > "$main/docs/derived.md"
printf 'gone soon\n' > "$main/docs/old.md"
printf 'figure 1\n' > "$main/docs/taxonomies/n8n.md"
printf 'figure 1\n' > "$main/docs/evaluations/n8n-worked-example.md"
printf 'fn holds() {}\n' > "$main/engine/crates/check/src/scope.rs"
printf '1\n' > "$main/engine/recorded.json"
# The steps of the scratch tree itself, which log the tree they stand in.
for step in run/pre-pr engine/clippy run/mutants; do
    printf 'printf "%%s from %%s\\n" %s "$(cd "$(dirname "$0")/../.." && pwd -P)" >> "$LOG"\n. "%s"\n' \
        "${step##*/}" "$scratch/${step##*/}" > "$main/tools/$step.sh"
done
git -C "$main" add -A
git -C "$main" commit -q -m first
git -C "$main" branch -q -M main
git -C "$main" push -q -u origin main 2>/dev/null

# fresh: a new worktree on a branch of its own, and a new scratch directory of
# the issue, so no case reads what the case before it left.
n=0
fresh() {
    n=$((n + 1))
    wt="$scratch/wt$n"
    git -C "$main" worktree add -q "$wt" -b "issue-7-$n" main 2>/dev/null
    job="$scratch/job$n/issue-7"
    mkdir -p "$job"
    result="$job/gate-result.txt"
}
# gate [args]: the script, from inside the tree. It leaves the exit in `$status`
# and the two streams in `$out` and `$err`, and it clears what the case set.
out="$scratch/out" err="$scratch/err"
gate() {
    : > "$LOG"
    (cd "$wt" && sh "$tool" "$@") > "$out" 2> "$err"
    status=$?
    none_set
}
line() { sed -n "$1p" "$2" 2>/dev/null; }
# steps_ran: the steps that ran, in order, on one line.
steps_ran() { cut -d' ' -f1 "$LOG" | tr '\n' ' ' | sed 's/ $//'; }
# run_line STEP [FILE]: the exit that the `RUN:` line of a step records.
run_exit() { sed -n "s/^RUN: $1$tab\\([^$tab]*\\)$tab.*/\\1/p" "${2:-$result}"; }
run_log() { sed -n "s/^RUN: $1$tab[^$tab]*$tab\\([^$tab]*\\)$tab.*/\\1/p" "${2:-$result}"; }
head_of() { git -C "$wt" rev-parse HEAD; }

s1='crates/check/src/scope.rs:3:9: replace == with != in holds'
s2='crates/check/src/scope.rs:8:9: replace == with != in holds'
s3='crates/check/src/scope.rs:9:1: delete ! in holds'
k1='crates/check/src/scope.rs: replace == with != in holds'
k3='crates/check/src/scope.rs: delete ! in holds'
lint='error: unused variable: `x`
 --> crates/check/src/scope.rs:3:9

warning: something else

error: could not compile `headwater-check`'

printf '# one run where clippy fails and a survivor has no answer names both\n'
fresh
CLIPPY_ERR=$lint CLIPPY_EXIT=101 MUT_OUT="MUTANTS: 1 survived of 4 tried
  $s1
LOGS: $scratch/none" gate 7 "$job"
same 'two failures in one run: exit 1' 1 "$status"
same '  and line 1 names both steps' 'GATE: fail at clippy, mutants' "$(line 1 "$result")"
has '  and the body has the lint' '  error: unused variable: `x`' "$result"
has '  and the line under it' '   --> crates/check/src/scope.rs:3:9' "$result"
hasnt '  and not what is no error' 'something else' "$result"
has '  and the survivor' "  $s1" "$result"
has '  and where its answer goes' "$job/survivors.tsv" "$result"
same '  and all three steps ran, in order' 'pre-pr clippy mutants' "$(steps_ran)"
same '  and the lint is cited in the standard error of clippy' "FAILED: clippy$tab$(run_log clippy | sed 's/out$/err/')" "$(grep '^FAILED: clippy' "$result")"

printf '# a pass, and the format that a reader of the file rests on\n'
fresh
gate 7 "$job"
same 'a pass: exit 0' 0 "$status"
same '  and line 1 says so' 'GATE: pass' "$(line 1 "$result")"
same '  and line 2 is the head' "HEAD: $(head_of)" "$(line 2 "$result")"
same '  and three RUN lines follow, in order' "RUN: pre-pr RUN: clippy RUN: mutants" "$(sed -n '3,5p' "$result" | cut -f1 | tr '\n' ' ' | sed 's/ $//')"
same '  and each has its exit' '0 0 0' "$(run_exit pre-pr) $(run_exit clippy) $(run_exit mutants)"
same '  and the command as typed' "sh $scratch/pre-pr 7" "$(sed -n 's/^RUN: pre-pr.*'"$tab"'//p' "$result")"
same '  and the log of pre-pr is its standard output' 'PRE-PR: ok, workspace suite not run' "$(line 1 "$(run_log pre-pr)")"
same '  and the log of mutants is its standard output' 'MUTANTS: none, the change touches no engine source' "$(line 1 "$(run_log mutants)")"
same '  and SAID repeats the first line of pre-pr' "SAID: pre-pr${tab}PRE-PR: ok, workspace suite not run" "$(line 6 "$result")"
same '  and of mutants' "SAID: mutants${tab}MUTANTS: none, the change touches no engine source" "$(line 7 "$result")"
same '  and nothing else' 7 "$(wc -l < "$result" | tr -d ' ')"
same '  and the script prints the path and line 1' "$result GATE: pass" "$(tr '\n' ' ' < "$out" | sed 's/ $//')"

printf '# pre-pr alone fails\n'
fresh
mkdir -p "$LOG.pre-pr"
printf 'Diff in scope.rs at line 3\n' > "$LOG.pre-pr/fmt.log"
PRE_EXIT=1 PRE_FIRST='PRE-PR: failed at fmt' PRE_BLOCK="MERGED: origin/main at abc, 0 commits brought in
BUILT: not reached
FMT: fail ($LOG.pre-pr/fmt.log)" gate 7 "$job"
same 'pre-pr failed at fmt: exit 1' 1 "$status"
same '  and line 1 names it' 'GATE: fail at pre-pr' "$(line 1 "$result")"
has '  and the line of its block' "  FMT: fail ($LOG.pre-pr/fmt.log)" "$result"
hasnt '  and no line of the block that is good' '  MERGED:' "$result"
has '  and the log that the block names' "FAILED: pre-pr$tab$LOG.pre-pr/fmt.log" "$result"
has '  and its lines' '  Diff in scope.rs at line 3' "$result"
same '  and the other two still ran' 'pre-pr clippy mutants' "$(steps_ran)"
fresh
CLIPPY_ERR='clippy.sh: docker went away' CLIPPY_EXIT=2 gate 7 "$job"
same 'an exit 2 of clippy that is not a host with no docker fails it' '1 GATE: fail at clippy' "$status $(line 1 "$result")"
has '  and a log with no error line shows its end, and says so' '  (no line of this log reads as a failure, so its last lines follow)' "$result"
has '  and the end is there' '  clippy.sh: docker went away' "$result"

printf '# a survivor passes only when a line of survivors.tsv answers it\n'
survived="MUTANTS: 2 survived of 9 tried
  $s1
  $s2
LOGS: $scratch/none"
fresh
printf '%s\t%s\n%s\t%s\n' "$k1" 'equal on every input' "$k1" 'the second is equal too' > "$job/survivors.tsv"
MUT_OUT=$survived gate 7 "$job"
same 'two survivors with one text and two answers pass' '0 GATE: pass' "$status $(line 1 "$result")"
has '  and SAID counts them' "SAID: mutants${tab}MUTANTS: 2 survived of 9 tried" "$result"
fresh
printf '%s\t%s\n' "$k1" 'equal on every input' > "$job/survivors.tsv"
MUT_OUT=$survived gate 7 "$job"
same 'two survivors with one text and one answer fail' '1 GATE: fail at mutants' "$status $(line 1 "$result")"
has '  and the text says how many answers it has' '2 survivors have this text and 1 is answered' "$result"
fresh
printf '%s\t \n%s\n' "$k3" "$k3" > "$job/survivors.tsv"
MUT_OUT="MUTANTS: 1 survived of 9 tried
  $s3
LOGS: $scratch/none" gate 7 "$job"
same 'an answer with no reason answers nothing' '1 GATE: fail at mutants' "$status $(line 1 "$result")"
fresh
printf '%s\t%s\n' "$k3" 'no caller passes it' > "$job/survivors.tsv"
MUT_OUT="MUTANTS: stopped at the cap of 9 s, 2 survived of 5 tried so far
  $s3
  $s1
LOGS: $scratch/none" gate 7 "$job"
same 'a run that stopped at the cap with one unanswered fails' '1 GATE: fail at mutants' "$status $(line 1 "$result")"
has '  and names the unanswered one' "  $s1" "$result"
hasnt '  and not the answered one' "  $s3" "$result"
fresh
i=0; many=''
while [ "$i" -lt 70 ]; do i=$((i + 1)); many="$many
  crates/check/src/scope.rs:$i:9: replace + with - in line_$i"; done
MUT_OUT="MUTANTS: 70 survived of 70 tried$many
LOGS: $scratch/none" gate 7 "$job"
same 'of 70 unanswered survivors the file shows 60' 60 "$(grep -c '^  crates/' "$result")"
has '  and counts the rest beside the path that lists them all' '  10 more lines are in ' "$result"
rest=$(sed -n 's/^  10 more lines are in //p' "$result")
same '  and that path lists them all' 70 "$(grep -c '^crates/' "$rest")"

printf '# each first line of mutants.sh\n'
for said in 'MUTANTS: none survived of 6 tried' 'MUTANTS: none, the changed lines hold nothing the tool mutates' \
    'MUTANTS: stopped at the cap of 9 s, 0 survived of 5 tried so far' \
    'MUTANTS: not run, cargo-mutants is not installed (cargo install cargo-mutants)' \
    'MUTANTS: not run, the diff does not match this tree (/x/run.err)'; do
    fresh
    MUT_OUT=$said gate 7 "$job"
    same "passes: $said" '0 GATE: pass' "$status $(line 1 "$result")"
    has '  and SAID states it' "SAID: mutants$tab$said" "$result"
done
fresh
mkdir -p "$scratch/base/mutants.out/log"
printf 'ERROR cargo test failed in an unmutated tree\n' > "$scratch/base/run.err"
printf 'test a ... ok\ntest scope::holds_it ... FAILED\n\n---- scope::holds_it stdout ----\n\nthread panicked at scope.rs:3\nleft: 1\n\nfailures:\n' > "$scratch/base/mutants.out/log/baseline.log"
MUT_OUT="MUTANTS: not run, the tests fail before any mutant is tried ($scratch/base/run.err)
LOGS: $scratch/base" gate 7 "$job"
same 'a baseline that fails is a failure' '1 GATE: fail at mutants' "$status $(line 1 "$result")"
has '  and names what the tool said' '  ERROR cargo test failed in an unmutated tree' "$result"
has '  and the test' '  test scope::holds_it ... FAILED' "$result"
has '  and its panic' '  thread panicked at scope.rs:3' "$result"
hasnt '  and no test that passed' 'test a ... ok' "$result"
dirty='MUTANTS: not run, engine/ has an uncommitted change, and the run writes each mutant into this tree (commit first)'
fresh
MUT_OUT=$dirty gate 7 "$job"
same 'an uncommitted change after a good pre-pr is exit 2' 2 "$status"
absent '  and leaves no result file' "$result"
fresh
PRE_DO='echo 2 > engine/recorded.json' PRE_EXIT=1 PRE_FIRST='PRE-PR: failed at check' MUT_OUT=$dirty gate 7 "$job"
same '  and after a failed one only pre-pr fails' '1 GATE: fail at pre-pr' "$status $(line 1 "$result")"
has '  and SAID states it' "SAID: mutants$tab$dirty" "$result"
for bad in 'MUTANTS: perhaps' 'nothing' 'MUTANTS: 2 survived of 9 tried'; do
    fresh
    MUT_OUT=$bad gate 7 "$job"
    same "exit 2 on a reading it does not know: $bad" 2 "$status"
    absent '  and no result file' "$result"
done
fresh
MUT_OUT='MUTANTS: none survived of 3 tried
RESTORED: the run left a mutant in the tree, and engine/ is back at HEAD' gate 7 "$job"
same 'a tree that mutants.sh put back passes' '0 GATE: pass' "$status $(line 1 "$result")"
fresh
MUT_OUT='MUTANTS: none survived of 3 tried
RESTORED: failed, engine/ still holds a mutant: run `git checkout -- engine`' gate 7 "$job"
same 'a tree that still holds a mutant is exit 2' 2 "$status"
absent '  and no result file' "$result"

printf '# a host with no docker is no failure, read from the real clippy.sh\n'
fresh
mkdir -p "$wt/tools/ci"
cp "$root/tools/engine/clippy.sh" "$wt/tools/engine/clippy.sh"
echo 1.91 > "$wt/tools/ci/rust-version"
git -C "$wt" add -A && git -C "$wt" commit -q -m real
bare="$scratch/bare"
mkdir -p "$bare"
ln -s /usr/bin/* "$bare/"
rm -f -- "$bare/docker"
[ -e "$bare/git" ] || ln -s "$(command -v git)" "$bare/git"
: > "$LOG"
(cd "$wt" && HW_GATE_CLIPPY='' PATH="$bare" sh "$tool" 7 "$job") > "$out" 2> "$err"
same 'no docker: the gate passes' '0 GATE: pass' "$? $(line 1 "$result")"
same '  and clippy has no exit' - "$(run_exit clippy)"
has '  and SAID says why' "SAID: clippy${tab}clippy.sh: no docker here" "$result"

printf '# what pre-pr moved is committed and named, and three things are not\n'
fresh
before=$(head_of)
mkdir -p "$LOG.pre-pr"
printf 'projections\n  shelf_index docs/new shelf/README.md\n    wrote\n' > "$LOG.pre-pr/generate.log"
PRE_DO='echo new > docs/derived.md; echo 2 > engine/recorded.json; mkdir "docs/new shelf"; echo x > "docs/new shelf/README.md"; rm docs/old.md' \
    CLIPPY_DO='git status --porcelain > "$LOG.at-clippy"' gate 7 "$job"
same 'moved files: the gate passes' '0 GATE: pass' "$status $(line 1 "$result")"
same '  and the tree is clean' '' "$(git -C "$wt" status --porcelain)"
same '  and one commit holds them all' '1 4' "$(git -C "$wt" rev-list --count "$before..HEAD") $(git -C "$wt" diff --name-only "$before" HEAD | wc -l | tr -d ' ')"
same '  and HEAD is that commit' "HEAD: $(head_of)" "$(line 2 "$result")"
same '  and it was made before clippy ran' '' "$(cat "$LOG.at-clippy")"
same '  and each file is a MOVED line' 'docs/derived.md docs/new shelf/README.md docs/old.md engine/recorded.json' "$(sed -n 's/^MOVED: //p' "$result" | LC_ALL=C sort | tr '\n' ' ' | sed 's/ $//')"
# git reads a path as a pattern, and one that opens with a colon as magic.
fresh
printf '1\n' > "$wt/:odd.md"; printf '1\n' > "$wt/docs/a*.md"; printf '1\n' > "$wt/docs/ab.md"
git -C "$wt" add -A; git -C "$wt" commit -q -m names
before=$(head_of)
PRE_DO='echo 2 > ./:odd.md; echo 2 > "docs/a*.md"' gate 7 "$job"
same 'names that git could read as patterns: the gate passes' '0 GATE: pass' "$status $(line 1 "$result")"
same '  and the two files that moved are committed, and no other' ':odd.md docs/a*.md' "$(git -C "$wt" diff --name-only "$before" HEAD | tr '\n' ' ' | sed 's/ $//')"
fresh
before=$(head_of)
PRE_DO='echo new > docs/derived.md; echo note > stray.txt' gate 7 "$job"
same 'an untracked file that no step declared fails pre-pr' '1 GATE: fail at pre-pr' "$status $(line 1 "$result")"
same '  and nothing is committed' "$before" "$(head_of)"
has '  and the file is named' '  ?? stray.txt' "$result"
hasnt '  and no MOVED line claims a commit' 'MOVED:' "$result"
same '  and the other two still ran' 'pre-pr clippy mutants' "$(steps_ran)"
for figure in docs/taxonomies/n8n.md docs/evaluations/n8n-worked-example.md; do
    fresh
    before=$(head_of)
    PRE_DO="echo new > docs/derived.md; echo 'figure 2' > $figure" gate 7 "$job"
    same "a moved n8n figure is the builder's to read: $figure" "1 GATE: fail at pre-pr $before" "$status $(line 1 "$result") $(head_of)"
    has '  and it is named' "   M $figure" "$result"
done
fresh
before=$(head_of)
mkdir -p "$scratch/hooks"
printf '#!/bin/sh\necho "the hook refuses this" >&2\nexit 1\n' > "$scratch/hooks/pre-commit"
chmod +x "$scratch/hooks/pre-commit"
git -C "$main" config core.hooksPath "$scratch/hooks"
PRE_DO='echo new > docs/derived.md' gate 7 "$job"
same 'a commit hook that refuses fails pre-pr' "1 GATE: fail at pre-pr $before" "$status $(line 1 "$result") $(head_of)"
has '  and its output is there' '  the hook refuses this' "$result"
fresh
# As `.githooks/pre-commit` prints it, with the finding that failed as the last
# lines of the log.
cat > "$scratch/hooks/pre-commit" << 'EOF'
#!/bin/sh
i=0
while [ "$i" -lt 70 ]; do
    i=$((i + 1))
    printf '  docs/kept.md:%s:1 ✗ error\n    suppressed\n    not reported (suppression): until 2030\n' "$i"
done
printf 'the hook refuses this\n  docs/bad.md:1:1 ✗ error\n    a planted one\n'
exit 1
EOF
PRE_DO='echo new > docs/derived.md' gate 7 "$job"
git -C "$main" config --unset core.hooksPath
has 'a hook that prints 70 suppressed findings first still shows its reason' '  the hook refuses this' "$result"
has '  and the finding that failed' '    docs/bad.md:1:1 ✗ error' "$result"
has '  and its last line' '      a planted one' "$result"
hasnt '  and no suppressed finding' 'kept.md' "$result"

printf '# uncommitted work at the start is a failure that runs nothing\n'
fresh
echo mutant >> "$wt/engine/crates/check/src/scope.rs"
echo 'GATE: pass' > "$result"
gate 7 "$job"
same 'a dirty tree: exit 1 at pre-pr' '1 GATE: fail at pre-pr' "$status $(line 1 "$result")"
same '  and no step ran' '' "$(cat "$LOG")"
same '  and each RUN line says so' '- - -' "$(run_exit pre-pr) $(run_exit clippy) $(run_exit mutants)"
has '  and the file is named' '   M engine/crates/check/src/scope.rs' "$result"
has '  and the reader is sent to the diff before a commit' 'read `git diff` before you commit' "$result"
has '  and nothing was put back' mutant "$wt/engine/crates/check/src/scope.rs"

printf '# each refusal is exit 2 with no result file\n'
refused() {
    same "$1" 2 "$status"
    absent '  and no result file' "$result"
    same '  and no step ran' '' "$(cat "$LOG")"
    case $(line 1 "$err") in
        'gate: '?* | 'sh tools/run/gate.sh '*) pass '  and it says why' ;;
        *) fail '  and it says why' "$(line 1 "$err")" ;;
    esac
}
fresh; gate; refused 'no argument'
gate 7; refused 'no scratch directory named'
gate 7x "$job"; refused 'an issue that is no number'
gate 7 "$job" --fast; refused 'an unknown option'
gate 7 "$job" --cases more; refused 'a fourth argument'
gate 7 "$scratch/nowhere"; refused 'a scratch directory that is not there'
mkdir "$wt/in-tree"; result="$wt/in-tree/gate-result.txt"
gate 7 "$wt/in-tree"; refused 'a scratch directory inside the tree'
fresh; echo 'GATE: pass' > "$result"; git -C "$wt" checkout -q --detach
gate 7 "$job"; refused 'a detached HEAD, over an old pass'
fresh; echo 'GATE: pass' > "$result"; wt=$main; git -C "$main" checkout -q -b elsewhere
gate 7 "$job"; refused 'the main checkout, on a branch of its own'
git -C "$main" checkout -q main
fresh; wt="$scratch/plain"; mkdir "$wt"
GIT_CEILING_DIRECTORIES=$scratch; export GIT_CEILING_DIRECTORIES
gate 7 "$job"; refused 'a directory that is no git tree'
unset GIT_CEILING_DIRECTORIES
fresh; git -C "$main" checkout -q --detach; git -C "$wt" checkout -q main
gate 7 "$job"; refused 'a worktree on main'
git -C "$wt" checkout -q --detach; git -C "$main" checkout -q main

printf '# a step that could not answer is exit 2, and an old pass is gone\n'
two() {
    same "$1" 2 "$status"
    absent '  and the old pass is gone' "$result"
}
fresh; echo 'GATE: pass' > "$result"; PRE_EXIT=2 gate 7 "$job"; two 'pre-pr refused'
has '  and the step is named on standard error' 'pre-pr' "$err"
fresh; echo 'GATE: pass' > "$result"; MUT_EXIT=2 gate 7 "$job"; two 'mutants refused'
fresh; echo 'GATE: pass' > "$result"; PRE_EXIT=1 PRE_FIRST='mkdir: no space' gate 7 "$job"; two 'pre-pr failed with no block'
fresh; echo 'GATE: pass' > "$result"; PRE_FIRST='PRE-PR: partial ok (fmt)' gate 7 "$job"; two 'pre-pr passed a part of the gate'
fresh; echo 'GATE: pass' > "$result"
CLIPPY_DO='git commit -q --allow-empty -m another' gate 7 "$job"; two 'HEAD moved during clippy'
fresh; echo 'GATE: pass' > "$result"
MUT_DO='echo edit >> docs/derived.md' gate 7 "$job"; two 'a file changed during mutants'
fresh; echo 'GATE: pass' > "$result"
PRE_DO='echo one > docs/derived.md' PRE_EXIT=1 PRE_FIRST='PRE-PR: failed at check' \
    CLIPPY_DO='echo two > docs/derived.md' gate 7 "$job"; two 'a file that pre-pr left changed is changed again'

printf '# a pre-pr that failed before the engine was built skips the mutants alone\n'
for at in fetch merge build; do
    fresh
    PRE_EXIT=1 PRE_FIRST="PRE-PR: failed at $at" gate 7 "$job"
    same "failed at $at: clippy runs and mutants does not" '1 GATE: fail at pre-pr pre-pr clippy' "$status $(line 1 "$result") $(steps_ran)"
    same '  and its RUN line has no exit' - "$(run_exit mutants)"
    has '  and SAID says why' "SAID: mutants${tab}not run, pre-pr failed at $at" "$result"
done
fresh
mkdir -p "$LOG.pre-pr"
printf 'Auto-merging a\nerror: the hook refused the merge commit\n' > "$LOG.pre-pr/merge.log"
PRE_EXIT=1 PRE_FIRST='PRE-PR: failed at merge' PRE_BLOCK="MERGED: conflict on see $LOG.pre-pr/merge.log" gate 7 "$job"
has 'a merge that failed with no path shows its log' '  error: the hook refused the merge commit' "$result"

fresh
# As `.githooks/merged-fold-check` prints it: the report of the engine, four
# columns in, with the one stale projection past the bound of the block.
{
    printf 'Auto-merging docs/a.md\nheadwater: this merge produces a tree that a derived artifact does not describe\n\n  headwater generate --check\n'
    printf '    projections, held to regeneration\n'
    i=0; while [ "$i" -lt 200 ]; do i=$((i + 1)); printf '      agent_rules .claude/rules/%s.md\n        unchanged\n' "$i"; done
    printf '      shelf_index docs/how-to/README.md\n        committed, and it is not what this corpus and this lock produce\n'
    printf '      site_nav .headwater/nav.yml\n        built at publish time by `headwater export`\n    \n'
    printf '    what this verb does not write, and why\n'
    i=0; while [ "$i" -lt 70 ]; do i=$((i + 1)); printf '      coverage_report the register\n        a function of the clock\n'; done
    printf '    headwater: a projection is not what this corpus and this lock produce\n  Or abandon it: git merge --abort\n'
} > "$LOG.pre-pr/merge.log"
PRE_EXIT=1 PRE_FIRST='PRE-PR: failed at merge' PRE_BLOCK="MERGED: conflict on see $LOG.pre-pr/merge.log" gate 7 "$job"
has 'a merge that the hook refused names the stale projection, 400 lines down' '        shelf_index docs/how-to/README.md' "$result"
has '  and what is wrong with it' '          committed, and it is not what this corpus' "$result"
has '  and the title of its list' '      projections, held to regeneration' "$result"
has '  and the verdict of the engine' '      headwater: a projection is not what' "$result"
has '  and the last words of the hook' '    Or abandon it: git merge --abort' "$result"
hasnt '  and no projection that is current' '.claude/rules/' "$result"
hasnt '  and no file that git merged' 'Auto-merging' "$result"
hasnt '  and nothing about what is not written' 'the clock' "$result"
hasnt '  and nothing was cut' 'more lines are in' "$result"
fresh
# The words of a suppression can stand in the message of a finding that counts.
printf 'the hook refuses this\n  docs/bad.md:1:1 ✗ error\n    a reading that is\n    not reported by any document\n' > "$LOG.pre-pr/merge.log"
PRE_EXIT=1 PRE_FIRST='PRE-PR: failed at merge' PRE_BLOCK="MERGED: conflict on see $LOG.pre-pr/merge.log" gate 7 "$job"
has 'a finding whose message says "not reported" is shown' '    docs/bad.md:1:1 ✗ error' "$result"
has '  and that line of it' '      not reported by any document' "$result"

printf '# the steps are those of the tree it stands in, not those beside the script\n'
fresh
: > "$LOG"
(cd "$wt/docs" && HW_GATE_PRE_PR='' HW_GATE_CLIPPY='' HW_GATE_MUTANTS='' sh "$tool" 7 "$job") > "$out" 2> "$err"
same 'called by its path from a directory of another tree: pass' '0 GATE: pass' "$? $(line 1 "$result")"
same '  and each step is the one of that tree' "pre-pr from $wt clippy from $wt mutants from $wt" "$(grep ' from ' "$LOG" | tr '\n' ' ' | sed 's/ $//')"

printf '# --cases reads the narrow gate, commits nothing and writes a file of its own\n'
fresh
printf 'GATE: pass\nHEAD: the full gate\n' > "$result"
gate 7 "$job" --cases
cases="$job/gate-cases.txt"
same 'cases: exit 0' '0 GATE: pass' "$status $(line 1 "$cases")"
same '  and gate-result.txt is as it was' 'GATE: pass HEAD: the full gate' "$(tr '\n' ' ' < "$result" | sed 's/ $//')"
same '  and pre-pr ran with no merge, and mutants did not run' 'pre-pr 7 --only fmt,build,check,fixtures clippy' "$(tr '\n' ' ' < "$LOG" | sed 's/ *$//')"
same '  and mutants has no exit' - "$(run_exit mutants "$cases")"
fresh
before=$(head_of)
PRE_DO='echo new > docs/derived.md' gate 7 "$job" --cases
cases="$job/gate-cases.txt"
same 'cases: a file that moved fails it, and is not committed' "1 GATE: fail at pre-pr $before" "$status $(line 1 "$cases") $(head_of)"
has '  and it is named' '   M docs/derived.md' "$cases"

printf '# the failing lines of a check.log of thousands of lines\n'
fresh
mkdir -p "$LOG.pre-pr"
awk 'BEGIN {
    print "taxonomy\n  a table\ncensus\n  4 ✗ error"
    print "checks"
    for (i = 0; i < 4000; i++) print "  docs/a.md:" i ":1 · info\n    advice " i "\n      more"
    print "  docs/bad.md:7:1 ✗ error\n    language.controlled.not_met: this writes a planted\n      error\n    fix: write another"
    print "  docs/a.md:9:1 · info\n    the last advice"
    print "blocks a strict run\n  docs/new.md: nothing governs it"
    print "not reported"
    for (i = 0; i < 150; i++) print "  docs/kept.md:" i ":1 ✗ error\n    suppressed " i
    print "9 served from cache, 0 evaluated"
}' > "$LOG.pre-pr/check.log"
PRE_EXIT=1 PRE_FIRST='PRE-PR: failed at check' PRE_BLOCK="SITE: skipped, no browser on this host, so no page was read ($LOG.pre-pr/site.log)
CHECK: fail, check --strict ($LOG.pre-pr/check.log)" gate 7 "$job"
has 'the planted error is there' '    docs/bad.md:7:1 ✗ error' "$result"
has '  and all of its lines' '      fix: write another' "$result"
has '  and what blocks a strict run' '    docs/new.md: nothing governs it' "$result"
hasnt '  and no advice' 'advice' "$result"
has '  and the block says that no page was read' '  SITE: skipped' "$result"
hasnt '  and the log of that skip is no failure' "FAILED: pre-pr$tab$LOG.pre-pr/site.log" "$result"
hasnt '  and not the count of the errors' '4 ✗ error' "$result"
hasnt '  and no suppressed error' 'kept.md' "$result"
cp "$LOG.pre-pr/check.log" "$LOG.pre-pr/check-change.log"
printf 'headwater: this corpus asks for engine >=9\n' >> "$LOG.pre-pr/check-change.log"
PRE_EXIT=1 PRE_FIRST='PRE-PR: failed at check' PRE_BLOCK="CHECK: fail, check --strict --change ($LOG.pre-pr/check-change.log)" gate 7 "$job"
has 'an engine out of range is a line of its own' '  headwater: this corpus asks for engine >=9' "$result"

printf '# the failing lines of a stale projection and of the fixture suites\n'
fresh
printf 'projections, held to regeneration\n  relation_view docs/a.md\n    committed, and it is not what this corpus and this lock produce\n\n  relation_view docs/d.md\n    not committed, and this run would write it\n  agent_rules docs/b.md\n  shelf_index docs/c.md\n    built at publish time by `headwater export`\nwhat this verb does not write, and why\n  coverage_report the register\n    a function of the clock\nheadwater: a projection is not what this corpus and this lock produce\n' > "$LOG.pre-pr/generate-check.log"
PRE_EXIT=1 PRE_FIRST='PRE-PR: failed at check' PRE_BLOCK="CHECK: fail, generate --check ($LOG.pre-pr/generate-check.log)" gate 7 "$job"
has 'the stale projection is named' '    relation_view docs/a.md' "$result"
has '  and one after a blank line of the list' '    relation_view docs/d.md' "$result"
same '  and no blank line between the two' 0 "$(sed -n '/relation_view docs\/a.md/,/relation_view docs\/d.md/p' "$result" | grep -c '^ *$')"
has '  and the verdict of the engine' '  headwater: a projection is not what' "$result"
hasnt '  and no projection that is current' 'docs/b.md' "$result"
hasnt '  and no projection that the site build writes' 'docs/c.md' "$result"
hasnt '  and nothing about what is not written' 'clock' "$result"
fresh
awk 'BEGIN { print "ok   one\nFAIL two\n  expected a\ngot b\nok   three"; for (i = 0; i < 90; i++) print "FAIL case " i }' > "$LOG.pre-pr/t-bad.sh.log"
printf '  ok    fine\n  FAIL  the count\n          expected 1\n' > "$LOG.pre-pr/.t-dot.sh.log"
PRE_EXIT=1 PRE_FIRST='PRE-PR: failed at fixtures' PRE_BLOCK='FIXTURES: failed: t/bad.sh .t/dot.sh' gate 7 "$job"
has 'each failed suite has its log' "FAILED: pre-pr$tab$LOG.pre-pr/t-bad.sh.log" "$result"
has '  and the second one too' "FAILED: pre-pr$tab$LOG.pre-pr/.t-dot.sh.log" "$result"
has '  and its failure' '    FAIL  the count' "$result"
has '  and all the lines of a failure' '  got b' "$result"
hasnt '  and no case that passed' 'ok   three' "$result"
has '  and past 60 lines a count and the path' "  33 more lines are in $LOG.pre-pr/t-bad.sh.log" "$result"

printf '# the scratch root that the steps are given\n'
fresh
gate 7 "$job"
same 'the parent of issue-7 for issue 7' "$scratch/job$n" "$(cat "$LOG.scratch")"
mkdir -p "$scratch/job$n/other"
gate 7 "$scratch/job$n/other"
same 'the directory itself when it has another name' "$scratch/job$n/other" "$(cat "$LOG.scratch")"
mkdir -p "$scratch/job$n/run-lessons"
gate none "$scratch/job$n/run-lessons"
same 'the parent of run-lessons for none' "$scratch/job$n" "$(cat "$LOG.scratch")"

# --- the real scripts ------------------------------------------------------------
cat > "$scratch/cargo" <<'EOF'
exit 0
EOF
cat > "$scratch/engine" <<'EOF'
#!/bin/sh
case "$1 ${2:-}" in
    'generate --root')
        printf 'regenerated\n' > "$3/docs/derived.md"
        printf '2\n' > "$3/engine/recorded.json"
        printf 'made\n' > "$3/docs/made.md"
        printf 'projections\n  relation_view docs/derived.md\n    wrote\n  shelf_index docs/made.md\n    wrote\n' ;;
    'change '*) printf '%s/manifest\n' "$3" ;;
esac
exit 0
EOF
printf 'import sys\nsys.exit(3)\n' > "$scratch/review.py"
# The wrapper of `mutants.sh`: it writes what the tool writes under `--output`.
# With a file named in `HANG`, it plants a mutant, leaves its pid there and
# sleeps, as a long run does. It then takes a second to end after a signal, so
# a gate that does not wait for it leaves the mutant. `$HANG.term` says that the
# signal came.
cat > "$scratch/wrapper" <<'EOF'
out= manifest=
while [ $# -gt 0 ]; do
    case $1 in --output) out=$2; shift ;; --manifest-path) manifest=$2; shift ;; esac
    shift
done
mkdir -p "$out/mutants.out"
if [ -n "${HANG:-}" ]; then
    echo mutant >> "$(dirname "$manifest")/crates/check/src/scope.rs"
    echo $$ > "$HANG.part" && mv "$HANG.part" "$HANG"
    trap 'echo term > "$HANG.term"; sleep 1; exit 143' TERM
    sleep 300 &
    wait
    exit 143
fi
printf 'crates/check/src/scope.rs:3:9: replace == with != in holds\n' > "$out/mutants.out/missed.txt"
printf 'a\nb\n' > "$out/mutants.out/caught.txt"
exit 2
EOF
printf '#!/bin/sh\nexit 0\n' > "$scratch/cargo-mutants"
chmod +x "$scratch/engine" "$scratch/cargo-mutants"
# real_scripts: the tree holds the two real scripts and a change of its engine.
real_scripts() {
    cp "$root/tools/run/pre-pr.sh" "$root/tools/run/mutants.sh" "$wt/tools/run/"
    mkdir -p "$wt/t"
    echo 'exit 0' > "$wt/t/ok.sh"
    echo 'fn holds() { 1 == 1 }' > "$wt/engine/crates/check/src/scope.rs"
    git -C "$wt" add -A && git -C "$wt" commit -q -m 'the build'
}
mkdir -p "$scratch/pool"
export HW_CARGO="$scratch/cargo" HEADWATER_ENGINE="$scratch/engine" HW_SITE_REVIEW="$scratch/review.py" \
    HW_PRE_PR_FIXTURES=t/ok.sh HW_MUTANTS="$scratch/cargo-mutants" HW_MUTANTS_CARGO="$scratch/wrapper" HW_CARGO_POOL="$scratch/pool"

printf '# the real pre-pr.sh and mutants.sh, over a scratch tree\n'
fresh
real_scripts
before=$(head_of)
: > "$LOG"
(cd "$wt" && HW_GATE_PRE_PR='' HW_GATE_MUTANTS='' sh "$tool" 7 "$job") > "$out" 2> "$err"
same 'the real scripts: an unanswered survivor alone fails' '1 GATE: fail at mutants' "$? $(line 1 "$result")"
has '  and mutants ran, over the engine file that pre-pr moved' "SAID: mutants${tab}MUTANTS: 1 survived of 3 tried" "$result"
has '  and SAID names a site review that did not run' 'site review skipped' "$result"
same '  and what the regenerate moved is one commit' "1 docs/derived.md docs/made.md engine/recorded.json" "$(git -C "$wt" rev-list --count "$before..HEAD") $(git -C "$wt" diff --name-only "$before" HEAD | tr '\n' ' ' | sed 's/ $//')"
same '  and HEAD is that commit' "HEAD: $(head_of)" "$(line 2 "$result")"
same '  and the logs of pre-pr are where a person looks for them' 1 "$(ls "$job/pre-pr/issue-7-$n/check.log" | wc -l | tr -d ' ')"
printf '%s\t%s\n' "$k1" 'equal on every input' > "$job/survivors.tsv"
(cd "$wt" && HW_GATE_PRE_PR='' HW_GATE_MUTANTS='' sh "$tool" 7 "$job") > "$out" 2> "$err"
same '  and with an answer the next gate passes' '0 GATE: pass' "$? $(line 1 "$result")"
printf 'exit 1\n' > "$wt/t/ok.sh"
git -C "$wt" commit -q -a -m 'a suite that fails'
(cd "$wt" && HW_GATE_PRE_PR='' HW_GATE_MUTANTS='' sh "$tool" 7 "$job") > "$out" 2> "$err"
same '  and a suite that fails is read from its log' '1 GATE: fail at pre-pr' "$? $(line 1 "$result")"
has '  which is named' "FAILED: pre-pr$tab$job/pre-pr/issue-7-$n/t-ok.sh.log" "$result"

# --- a signal, and what a gate leaves on the host -------------------------------------
# until_there FILE: wait for a file, for 20 s at most.
until_there() { i=0; while [ ! -s "$1" ] && [ "$i" -lt 200 ]; do sleep 0.1; i=$((i + 1)); done; }
# until_gone PID: 0 when the process has ended, after 30 s at most.
until_gone() { i=0; while kill -0 "$1" 2>/dev/null && [ "$i" -lt 300 ]; do sleep 0.1; i=$((i + 1)); done; ! kill -0 "$1" 2>/dev/null; }
# start [VAR=VALUE...]: the gate over the tree in the background, in a session of
# its own, so that `alive` finds each process it starts, a lost one too. `exec`
# keeps the pid, and `setsid` gives the session that number.
start() {
    (cd "$wt" && exec env "$@" setsid sh "$tool" 7 "$job") > "$out" 2> "$err" &
    pid=$!
    session=$pid
}
# ended NAME EXIT: the gate ends, and with EXIT. One that does not end is no wait
# for the suite.
ended() {
    if until_gone "$pid"; then wait "$pid"; same "$1" "$2" "$?"; else fail "$1" "the gate still runs after 30 s: $(alive | tr '\n' ' ')"; fi
}
# leaves_nothing NAME [TENTHS]: no process of the session runs, now or within
# TENTHS. The rest of them is ended here.
leaves_nothing() {
    i=0
    while [ -n "$(alive)" ] && [ "$i" -lt "${2:-0}" ]; do sleep 0.1; i=$((i + 1)); done
    left_alive=$(alive | tr '\n' ' ')
    if [ -z "$left_alive" ]; then pass "$1"; else fail "$1" "these run: $left_alive"; fi
    end_session
}

for times in once twice; do
    printf '# a TERM %s during mutants leaves no process, no mutant and no result\n' "$times"
    fresh
    real_scripts
    echo 'GATE: pass' > "$result"
    export HANG="$scratch/hang.mutants.$times"
    start HW_GATE_MUTANTS=
    until_there "$HANG"
    has 'the run is in a mutant' mutant "$wt/engine/crates/check/src/scope.rs"
    same '  and the session names the gate and the tool' 2 \
        "$(alive | cut -d' ' -f1 | grep -c -x -e "$pid" -e "$(cat "$HANG" 2>/dev/null)")"
    kill -TERM "$pid"
    if [ "$times" = twice ]; then
        until_there "$HANG.term"
        kill -TERM "$pid"
    fi
    ended '  and the gate ends with 130' 130
    leaves_nothing '  and no process of it runs then'
    same '  and the engine is as it was' '' "$(git -C "$wt" status --porcelain)"
    absent '  and the old pass is gone' "$result"
    unset HANG
done

# The second tool starts after more turns of the loop than a small bound allows.
for late in 1.5 5; do
    printf '# a TERM %s s before mutants starts its tool reaches the tool, and nothing beside it\n' "$late"
    fresh
    export HANG="$scratch/hang.early.$late"
    none_set
    MUT_DO='echo $$ > "$HANG"; sleep '$late' || echo before >> "$HANG.hit"; timeout 300 sleep 300; echo "tool $?" > "$HANG.end"; sleep 1.5 || echo after >> "$HANG.hit"; echo done >> "$HANG.end"'
    start
    until_there "$HANG"
    kill -TERM "$pid"
    ended 'the gate ends with 130' 130
    same '  and the tool was stopped, and the step ran on to its end' 'tool 143 done' "$(tr '\n' ' ' < "$HANG.end" | sed 's/ $//')"
    absent '  and no other child of the step was stopped' "$HANG.hit"
    leaves_nothing '  and no process of it runs then'
    unset HANG
    none_set
done

for at in pre-pr clippy; do
    printf '# a TERM during %s ends that step\n' "$at"
    fresh
    echo 'GATE: pass' > "$result"
    export HANG="$scratch/hang.$at"
    none_set
    hang='sleep 300 & echo $! > "$HANG"; wait; echo on > "$HANG.on"'
    case $at in pre-pr) PRE_DO=$hang ;; clippy) CLIPPY_DO=$hang ;; esac
    start
    until_there "$HANG"
    has 'the session names the child of the step' "$(cat "$HANG" 2>/dev/null) sleep" "$(alive > "$scratch/alive"; echo "$scratch/alive")"
    kill -TERM "$pid"
    ended '  and the gate ends with 130' 130
    absent '  and the step did not run on without its child' "$HANG.on"
    # The signal is sent to the child and not waited for, so it has 10 s.
    leaves_nothing '  and no process of it runs' 100
    absent '  and the old pass is gone' "$result"
    unset HANG
    none_set
done

printf '# a gate that passes, with the real scripts, leaves no process\n'
fresh
real_scripts
printf '%s\t%s\n' "$k1" 'equal on every input' > "$job/survivors.tsv"
start HW_GATE_PRE_PR= HW_GATE_MUTANTS=
ended 'the gate passes' 0
leaves_nothing '  and no process of it runs then'

printf '\n%s passed, %s failed\n' "$passed" "$failed"
[ "$failed" -eq 0 ]
