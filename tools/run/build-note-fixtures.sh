#!/bin/sh
# What holds `tools/run/build-note.sh`: each part of `build.md` and of the pull
# request body that it copies, and each input that it refuses.
#
# Run it from anywhere:
#     sh tools/run/build-note-fixtures.sh
#
# It needs no network and no token: `gh` on `PATH` is a fake that serves one
# issue body and one pull request body from files. The real `gh-issue.sh` reads
# them, for the clause list and for `clause-check` over a body the script wrote,
# and the real reader in `tools/repo/release.py` reads the changelog back. The
# git history is a scratch repository. It needs `git` and `python3`.

set -u

root=$(cd "$(dirname "$0")/../.." && pwd)
tool="$root/tools/run/build-note.sh"

base=${TMPDIR:-/tmp}
base=${base%/}
scratch=$(mktemp -d "$base/build-note-fixtures.XXXXXX") || exit 1
# Delete only the directory that the line above made.
cleanup() {
    case $scratch in
        "$base"/build-note-fixtures.*/* | '') return ;;
        "$base"/build-note-fixtures.*) ;;
        *) return ;;
    esac
    if [ -d "$scratch" ] && [ ! -L "$scratch" ]; then rm -rf -- "$scratch"; fi
}
trap cleanup EXIT
trap 'exit 130' INT
trap 'exit 143' TERM

mkdir "$scratch/bin"
cat > "$scratch/bin/gh" <<'EOF'
#!/bin/sh
printf '%s\n' "$*" >> "$LOG"
case "$*" in
    *"api graphql"*) printf '%s\n' "$CLOSES_JSON" ;;
    *"/pulls/"*"--jq .body"*) cat "$PR_BODY" ;;
    *"--jq .body"*)
        [ "${ISSUE_FAIL:-}" != 1 ] || { echo 'HTTP 502' >&2; exit 1; }
        n=${*#*/issues/}
        cat "$ISSUES/${n%% *}" ;;
    *) echo "the fake gh has no answer for: $*" >&2; exit 1 ;;
esac
EOF
chmod +x "$scratch/bin/gh"
export PATH="$scratch/bin:$PATH" LOG="$scratch/gh.log" ISSUES="$scratch/issues" CLOSES_JSON='[]' PR_BODY=/dev/null
: > "$LOG"

passed=0
failed=0
ok() {
    passed=$((passed + 1))
    echo "  ok    $1"
}
bad() {
    failed=$((failed + 1))
    echo "  FAIL  $1"
    [ -z "${2:-}" ] || printf '%s\n' "$2" | sed 's/^/        /'
}
# holds NAME FILE TEXT, lacks NAME FILE TEXT: a fixed string on one line.
holds() { if grep -qF -- "$3" "$2"; then ok "$1"; else bad "$1" "wanted: $3
$(cat "$2")"; fi; }
lacks() { if grep -qF -- "$3" "$2"; then bad "$1" "must not hold: $3"; else ok "$1"; fi; }
# line NAME FILE TEXT: a whole line.
line() { if grep -qxF -- "$3" "$2"; then ok "$1"; else bad "$1" "wanted the line: $3
$(cat "$2")"; fi; }
same() { if [ "$2" = "$3" ]; then ok "$1"; else bad "$1" "wanted: $3
got:    $2"; fi; }

# --- the planted world -----------------------------------------------------------

mkdir "$ISSUES"
# Five clauses, two of them in folds, at h3 and at h2.
cat > "$ISSUES/70" <<'EOF'
## Done when

- [ ] The first.
- [ ] The second.
- [ ] The third.

### Folded in: a finding

- [ ] The fourth.

## Folded in: another

- [ ] The fifth.
EOF
printf '## Done when\n\n- [ ] The only one.\n' > "$ISSUES/71"
printf '## Notes\n\nNo bar here.\n' > "$ISSUES/72"

tree=$scratch/tree
mkdir "$tree"
g() { git -C "$tree" -c user.name=fixture -c user.email=fixture@example.invalid -c core.hooksPath=/dev/null "$@"; }
g init -q -b build/70
g commit -q --allow-empty -m 'the build'
gated=$(g rev-parse HEAD)
g branch other
tab=$(printf '\t')

# gate RESULT: the file of the gate script, over the logs of this case.
gate() {
    {
        printf 'GATE: %s\nHEAD: %s\n' "$1" "${HEAD_LINE:-$gated}"
        printf 'RUN: pre-pr\t%s\t%s\tsh tools/run/pre-pr.sh 70\n' "${PRE_PR_EXIT:-0}" "$case/pre-pr.log"
        printf 'RUN: clippy\t2\t%s\tsh tools/engine/clippy.sh\n' "$case/clippy.log"
        printf 'RUN: mutants\t0\t%s\tsh tools/run/mutants.sh 70\n' "$case/mutants.log"
        printf 'SAID: pre-pr\tPRE-PR: ok, workspace suite not run\n'
        printf 'SAID: clippy\tclippy.sh: no docker here\n'
        printf 'FAILED: clippy\t%s\n  RUN: this line is indented\n' "$case/clippy.log"
    } > "$case/gate-result.txt"
}

cases=0
# plant: a new directory with every file that a passing `note` and `body` read.
plant() {
    cases=$((cases + 1))
    case=$scratch/case.$cases
    mkdir -p "$case/m/mutants.out/log"
    cat > "$case/hand.md" <<'EOF'
# a script writes the copies

## What was built

The script, and its suite.

### A heading inside the section

```sh
## a comment in a fence, which is no section
```

## Decisive fixture

Red at abc, green at def.

## Numbers that moved

none

## Evidence

- #70.1 case one of the suite
- #70.2 case two, `a | b`
- #70.3 case three
- #70.4 case four
- #70.5 case five

## Not checked

Nothing ran on a second host.

## Changelog

A reader meets one new line.

- And a list item.
EOF
    printf 'PRE-PR: ok, workspace suite not run\nMERGED: origin/main at abc, 0 commits brought in\nLOGS: /x\n' > "$case/pre-pr.log"
    : > "$case/clippy.log"
    printf 'MUTANTS: 2 survived of 6 tried\n  a survivor\nLOGS: %s\n' "$case/m" > "$case/mutants.log"
    python3 - "$case/m/mutants.out" <<'EOF'
import json, sys
out = sys.argv[1]
def one(name, summary, log):
    return {"scenario": {"Mutant": {"name": name}}, "summary": summary, "log_path": f"log/{log}.log"}
json.dump({"outcomes": [
    {"scenario": "Baseline", "summary": "Success", "log_path": "log/baseline.log"},
    one("crates/a/src/x.rs:9:5: replace && with || in <impl Check for R<'_>>::evaluate", "CaughtMutant", "a"),
    one("crates/a/src/x.rs:11:5: delete ! in f", "CaughtMutant", "b"),
    one("crates/a/src/x.rs:12:5: replace f with ()", "Unviable", "c"),
    one("crates/a/src/x.rs:13:5: replace < with <= in g", "Timeout", "d"),
    one("crates/a/src/x.rs:14:5: replace == with != in g", "MissedMutant", "e"),
    one("crates/a/src/x.rs:20:5: replace == with != in g", "MissedMutant", "f"),
]}, open(f"{out}/outcomes.json", "w"))
open(f"{out}/log/a.log", "w").write("test it::t1 ... ok\n" + "".join(f"test it::t{i} ... FAILED\n" for i in (2, 3, 4, 5, 6, 2)) + "test result: FAILED. 1 passed\n")
open(f"{out}/log/b.log", "w").write("error: the test binary died\n")
EOF
    printf 'crates/a/src/x.rs: replace == with != in g\tequal: the | case cannot reach it\n' > "$case/survivors.tsv"
    printf 'drop the carry\t1\tthe carry case\nreplace a || b\t0\t\n' > "$case/mutations.tsv"
    cat > "$case/upkeep.md" <<'EOF'
The pass ran. Its **Stale** and **Owed** parts are below.

### Touched

The touched part stays out.

### Stale

1. `DEVELOPING.md:1` is false.

## A heading inside the part

### Owed

One record. The work does not complete #1384.

```md
## a fenced heading stays
```

### Unmeasured

The unmeasured part stays out.
EOF
    printf 'Co-Authored-By: A Robot\n' > "$case/trailer.md"
    gate pass
}
run() {
    (cd "$tree" && sh "$tool" "$@") > "$scratch/out" 2> "$scratch/err"
    status=$?
}
# writes NAME VERB [ISSUE]: exit 0.
writes() {
    run "$2" "${3:-70}" "$case"
    if [ "$status" -eq 0 ]; then ok "$1"; else bad "$1" "exit $status: $(cat "$scratch/err")"; fi
}
# refuses NAME VERB TEXT [ISSUE]: exit 1, TEXT in a cause, and no file of the
# verb made or changed, temporary ones included.
refuses() {
    before=$(cd "$case" && ls && cat build.md pr-body.md pr-title.txt 2>/dev/null)
    run "$2" "${4:-70}" "$case"
    after=$(cd "$case" && ls && cat build.md pr-body.md pr-title.txt 2>/dev/null)
    if [ "$status" -ne 1 ]; then
        bad "$1" "wanted exit 1, got $status: $(cat "$scratch/err")"
    elif ! grep -qF -- "$3" "$scratch/err"; then
        bad "$1" "wanted the cause: $3
$(cat "$scratch/err")"
    elif [ "$before" != "$after" ]; then
        bad "$1" 'it changed a file'
    else
        ok "$1"
    fi
}
# swap FILE OLD NEW: a fixed string in a file of the case, which must be there.
swap() {
    python3 - "$case/$1" "$2" "$3" <<'EOF' || bad "the suite cannot edit $1" "no: $2"
import sys
path, old, new = sys.argv[1:]
text = open(path, encoding="utf-8", newline="").read()
assert old in text
open(path, "w", encoding="utf-8", newline="").write(text.replace(old, new, 1))
EOF
}

# --- the decisive fixture ----------------------------------------------------------

echo '# a body that says "does not close" is refused, and the same body reworded passes clause-check'
plant
swap upkeep.md 'does not complete #1384' 'does not close #1384'
writes 'note writes, because build.md closes nothing' note
refuses 'body refuses the negated keyword in the Owed part' body '`close #1384` would close #1384'
if [ -e "$case/pr-body.md" ] || [ -e "$case/pr-title.txt" ]; then bad 'and writes neither file'; else ok 'and writes neither file'; fi
swap upkeep.md 'does not close #1384' 'does not complete #1384'
writes 'body writes the reworded one' body
same 'it prints the two paths' "$(cat "$scratch/out")" "$case/pr-body.md
$case/pr-title.txt"
same 'the title closes the issue' "$(cat "$case/pr-title.txt")" 'Closes #70: a script writes the copies'
same 'and the body opens with the same word' "$(sed -n 1p "$case/pr-body.md")" 'Closes #70'
check=$(CLOSES_JSON='[70]' PR_BODY="$case/pr-body.md" sh "$root/tools/run/gh-issue.sh" clause-check 900 2>&1)
same 'the real clause-check passes on it' "$? $check" '0 clause-check: #70, 5 of 5 clauses marked met.'

echo '# one open clause makes it Refs'
swap hand.md '- #70.5 case five' '- #70.5 open: it needs ten merged issues'
writes 'body writes' body
same 'the title says Refs' "$(cat "$case/pr-title.txt")" 'Refs #70: a script writes the copies'
line 'the body says Refs' "$case/pr-body.md" 'Refs #70'
line 'and the clause is an open box' "$case/pr-body.md" '- [ ] #70.5 open: it needs ten merged issues'
line 'beside the ones that are met' "$case/pr-body.md" '- [x] #70.4 case four'
if grep -qiE '(close|fix|resolve)[a-z]* #' "$case/pr-body.md" "$case/pr-title.txt"; then bad 'neither holds a closing keyword'; else ok 'neither holds a closing keyword'; fi
swap hand.md 'The script, and its suite.' 'This fixes #70 in part.'
writes 'note writes again' note
refuses 'a keyword before the issue it only refers to is refused' body '`fixes #70` would close #70'

# --- build.md ------------------------------------------------------------------------

echo '# note copies the gate'
plant
writes 'note writes' note
same 'it prints the path' "$(cat "$scratch/out")" "$case/build.md"
n=$case/build.md
same 'the title is first' "$(sed -n 1p "$n")" '# a script writes the copies'
holds 'the issue' "$n" 'Issue: #70'
holds 'the branch' "$n" 'Branch: build/70'
holds 'the HEAD' "$n" "HEAD: $gated"
line 'a hand section' "$n" 'Nothing ran on a second host.'
line 'a fenced ## stays in its section' "$n" '## a comment in a fence, which is no section'
lacks 'the evidence is for the body alone' "$n" 'case one of the suite'
lacks 'and so is the changelog' "$n" 'A reader meets'
line 'the GATE line' "$n" 'GATE: pass'
line 'the PRE-PR line as printed' "$n" 'PRE-PR: ok, workspace suite not run'
line 'the row of pre-pr' "$n" '| `sh tools/run/pre-pr.sh 70` | 0 | PRE-PR: ok, workspace suite not run |'
line 'the row of clippy, with what it said' "$n" '| `sh tools/engine/clippy.sh` | 2 | clippy.sh: no docker here |'
line 'the row of mutants, read from its log' "$n" '| `sh tools/run/mutants.sh 70` | 0 | MUTANTS: 2 survived of 6 tried |'
line 'the commit of the gate' "$n" "The gate ran on $gated."

echo '# note copies the mutants'
line 'the MUTANTS line as printed' "$n" 'MUTANTS: 2 survived of 6 tried'
line 'a caught mutant, its pipes escaped, with three tests and a count' "$n" \
    "| \`crates/a/src/x.rs:9:5: replace && with \\|\\| in <impl Check for R<'_>>::evaluate\` | caught | \`it::t2\`, \`it::t3\`, \`it::t4\` and 2 more |"
line 'a caught mutant whose log names no test' "$n" '| `crates/a/src/x.rs:11:5: delete ! in f` | caught | no test named in its log |'
line 'a survivor with its reason' "$n" '| `crates/a/src/x.rs:14:5: replace == with != in g` | survived | equal: the \| case cannot reach it |'
line 'one reason answers one survivor of the same text' "$n" '| `crates/a/src/x.rs:20:5: replace == with != in g` | survived | no reason in survivors.tsv |'
line 'a timeout' "$n" '| `crates/a/src/x.rs:13:5: replace < with <= in g` | timeout | - |'
order=$(grep -oE '\| (survived|timeout|caught) \|' "$n" | tr -d '| \n')
same 'survivors first, then timeouts' "$order" 'survivedsurvivedtimeoutcaughtcaughtsurvived'
line 'unviable mutants are a count' "$n" '1 more did not compile.'
line 'a mutant broken by hand' "$n" '| `drop the carry` | exit 1 | `the carry case` |'
line 'and one that survived' "$n" '| `replace a \|\| b` | survived | - |'
cells=$(awk '/^\|/ { gsub(/\\\|/, ""); if (gsub(/\|/, "|") != 4) print }' "$n")
same 'every table row has three cells' "$cells" ''

echo '# build.md links to the maintainer parts, and the body holds them'
line 'the heading' "$n" '## Upkeep (headwater-maintainer)'
holds 'the link' "$n" '[pr-body.md](pr-body.md)'
lacks 'and no copy' "$n" 'DEVELOPING.md:1'

echo '# two runs in a row give the same bytes, and a follow-up is carried over'
cp "$n" "$scratch/first"
run note 70 "$case"
if cmp -s "$n" "$scratch/first"; then ok 'the same bytes'; else bad 'the same bytes'; fi
printf '\n```\n## Follow-up inside a fence\n```\n\n## Follow-up 2026-12-29\n\nThe answer.\r\n\n## Follow-up, round 2\n\n```\nopen fence' >> "$n"
swap build.md 'Nothing ran on a second host.' 'An edit above the heading.'
printf '## Follow-up 2026-12-29\n\nThe answer.\r\n\n## Follow-up, round 2\n\n```\nopen fence' > "$scratch/tail"
run note 70 "$case"
cat "$scratch/first" > "$scratch/want"
{ echo; cat "$scratch/tail"; } >> "$scratch/want"
if cmp -s "$n" "$scratch/want"; then ok 'from its first heading to the end, byte for byte'; else bad 'from its first heading to the end, byte for byte' "$(diff "$scratch/want" "$n")"; fi
run note 70 "$case"
if cmp -s "$n" "$scratch/want"; then ok 'and again on the next run'; else bad 'and again on the next run'; fi
writes 'and body takes that build.md' body
plant
swap hand.md 'Nothing ran on a second host.' '### Follow-up

Nothing ran on a second host.'
run note 70 "$case"
cp "$case/build.md" "$scratch/first"
run note 70 "$case"
if cmp -s "$case/build.md" "$scratch/first"; then ok 'a ### Follow-up of a hand section is carried by nothing'; else bad 'a ### Follow-up of a hand section is carried by nothing' "$(diff "$scratch/first" "$case/build.md")"; fi
printf 'by hand\n\n```\nnever closed\n\n## Follow-up\n\nkept\n' > "$n"
run note 70 "$case"
line 'a fence left open in an old note hides no follow-up' "$n" 'kept'

echo '# a table keeps its cells, and an answer its reason'
plant
swap gate-result.txt 'clippy.sh: no docker here' 'one | two'
swap gate-result.txt 'sh tools/engine/clippy.sh' 'sh a | b'
run note 70 "$case"
line 'a pipe in a SAID line and in a command stays in its cell' "$case/build.md" '| `sh a \| b` | 2 | one \| two |'
cells=$(awk '/^\|/ { gsub(/\\\|/, ""); if (gsub(/\|/, "|") != 4) print }' "$case/build.md")
same 'and every table row still has three cells' "$cells" ''
plant
swap survivors.tsv 'x.rs: replace' 'x.rs:14:5: replace'
run note 70 "$case"
line 'an answer that keeps the position is shown too' "$case/build.md" '| `crates/a/src/x.rs:14:5: replace == with != in g` | survived | equal: the \| case cannot reach it |'
plant
printf 'a `tick` | pipe\t1\tthe tick case\n`tick` first\t1\tthe pad case\n' >> "$case/mutations.tsv"
printf 'crates/a/src/x.rs: replace == with != in g\tthe first half\tand the second\n' > "$case/survivors.tsv"
rm "$case/m/mutants.out/log/b.log"
writes 'note writes with the log of a caught mutant gone' note
line 'and its row says so' "$case/build.md" '| `crates/a/src/x.rs:11:5: delete ! in f` | caught | its log is gone |'
line 'a mutant with a backtick has a longer code span' "$case/build.md" '| ``a `tick` \| pipe`` | exit 1 | `the tick case` |'
line 'and one that opens with a backtick is padded' "$case/build.md" '| `` `tick` first `` | exit 1 | `the pad case` |'
line 'a reason that holds a tab is whole' "$case/build.md" '| `crates/a/src/x.rs:14:5: replace == with != in g` | survived | the first half and the second |'

echo '# the logs that say less'
plant
printf 'MUTANTS: not run, cargo-mutants is not installed\n' > "$case/mutants.log"
rm "$case/mutations.tsv" "$case/survivors.tsv"
writes 'note writes' note
line 'a MUTANTS: not run line as printed' "$case/build.md" 'MUTANTS: not run, cargo-mutants is not installed'
lacks 'with no table' "$case/build.md" '| mutant |'
writes 'body writes' body
holds 'and the body says it too' "$case/pr-body.md" '`MUTANTS: not run, cargo-mutants is not installed`'
plant
sed -i 's/^MUTANTS: .*/MUTANTS: stopped at the cap of 9 s, 2 survived of 6 tried so far/' "$case/mutants.log"
run note 70 "$case"
line 'a run that the cap stopped is printed' "$case/build.md" 'MUTANTS: stopped at the cap of 9 s, 2 survived of 6 tried so far'
holds 'and its survivors are listed' "$case/build.md" '14:5: replace == with != in g` | survived'
plant
sed -i "s/^RUN: mutants.*/RUN: mutants${tab}-${tab}pre-pr failed at merge${tab}sh tools\/run\/mutants.sh 70/" "$case/gate-result.txt"
writes 'a step that did not run writes a note' note
line 'and its row says why' "$case/build.md" '| `sh tools/run/mutants.sh 70` | - | not run: pre-pr failed at merge |'
line 'and so does the section' "$case/build.md" 'MUTANTS: not run, pre-pr failed at merge'

echo '# the gate, its result and its commit'
plant
printf 'PRE-PR: failed at check\n' > "$case/pre-pr.log"
PRE_PR_EXIT=1 gate 'fail at pre-pr'
writes 'note writes on a gate that failed' note
line 'and says so' "$case/build.md" 'GATE: fail at pre-pr'
refuses 'body refuses it' body 'the gate did not pass: GATE: fail at pre-pr'
holds 'and names the second cause in the same run' "$scratch/err" 'does not open `PRE-PR: ok`: PRE-PR: failed at check'
plant
printf 'PRE-PR: partial ok (fmt)\n' > "$case/pre-pr.log"
run note 70 "$case"
refuses 'body refuses a partial run under GATE: pass' body 'does not open `PRE-PR: ok`: PRE-PR: partial ok (fmt)'
plant
HEAD_LINE=$(g commit-tree -m elsewhere "$gated^{tree}") gate pass
refuses 'note refuses a gate on a commit that is no ancestor' note 'which is not an ancestor of HEAD'
HEAD_LINE=0123456789012345678901234567890123456789 gate pass
refuses 'and one that this repository does not have' note 'which is not an ancestor of HEAD'
plant
g commit -q --allow-empty -m 'the moved | files'
writes 'note writes with a commit after the gate' note
line 'it counts the commit' "$case/build.md" "The gate ran on $gated. 1 commit follows it:"
line 'and names it' "$case/build.md" "- $(g rev-parse --short HEAD) the moved | files"
writes 'body writes' body
holds 'and its gate line names the sha and the count' "$case/pr-body.md" "Gate on $gated (1 later commits): \`PRE-PR: ok, workspace suite not run\`, \`MUTANTS: 2 survived of 6 tried\`"
g commit -q --allow-empty -m 'one more'
refuses 'body refuses a build.md that is older than the tree' body 'build.md is not what `note` writes now'
run note 70 "$case"
line 'it counts two commits' "$case/build.md" "The gate ran on $gated. 2 commits follow it:"
line 'and names the first' "$case/build.md" "- $(g rev-parse --short HEAD~1) the moved | files"
line 'and the second' "$case/build.md" "- $(g rev-parse --short HEAD) one more"
g reset -q --soft "$gated"
plant
refuses 'body refuses with no build.md' body 'run `note` first'

echo '# what note refuses'
plant; rm "$case/gate-result.txt"; refuses 'no gate-result.txt' note 'no gate-result.txt'
plant; sed -i 1d "$case/gate-result.txt"; refuses 'a gate file with no GATE line' note 'line 1 of gate-result.txt'
plant; sed -i '2s/.*/HEAD: abc/' "$case/gate-result.txt"; refuses 'a short sha' note 'line 2 of gate-result.txt'
plant; sed -i '/^RUN: clippy/d' "$case/gate-result.txt"; refuses 'a step with no line' note 'no `RUN:` line for clippy'
plant; printf 'RUN: extra\t0\n' >> "$case/gate-result.txt"; refuses 'a line that lost a field' note 'a malformed line'
plant; sed -i "s/^RUN: clippy${tab}2/RUN: clippy${tab}x/" "$case/gate-result.txt"; refuses 'an exit that is no number' note 'a malformed line: RUN: clippy'
plant; rm "$case/pre-pr.log"; refuses 'a log that is gone' note 'the log of pre-pr cannot be read'
plant; echo '{' > "$case/m/mutants.out/outcomes.json"; refuses 'mutants that cannot be read' note 'the mutants cannot be read'
plant; sed -i '/^LOGS/d' "$case/mutants.log"; refuses 'mutants with no LOGS line' note 'has no `LOGS:` line'
plant; printf 'a mutant\tred\ta test\n' >> "$case/mutations.tsv"; refuses 'a mutation with no exit number' note 'mutations.tsv has a line'
plant; printf 'a mutant\t1\ta test\tmore\n' >> "$case/mutations.tsv"; refuses 'a mutation with a fourth field' note 'mutations.tsv has a line'
plant; rm "$case/hand.md"; refuses 'no hand.md' note 'no hand.md'
plant; run note 70 "$case"; rm "$case/hand.md"; refuses 'and the note before it is as it was' note 'no hand.md'
for section in 'What was built' 'Decisive fixture' 'Numbers that moved' 'Evidence' 'Not checked' 'Changelog'; do
    plant; sed -i "s/^## $section\$/### $section/" "$case/hand.md"
    refuses "no section \`$section\`" note "\`$section\`"
done
plant; swap hand.md '
none
' ''; refuses 'an empty section' note 'an empty section `Numbers that moved`'
plant; printf '\n## Extra\n\ntext\n' >> "$case/hand.md"; refuses 'a section that nothing carries' note 'a section `Extra`'
plant; printf '\n## Changelog\n\ntext\n' >> "$case/hand.md"; refuses 'a section twice' note '`Changelog` twice'
plant; swap hand.md '# a script' 'a script'; refuses 'no title' note 'does not open with its title'
plant; swap hand.md '# a script' '# Closes #70: a script'; refuses 'a title that says Closes' note 'leave that word out'
plant; swap hand.md 'Red at abc' '```
Red at abc'; refuses 'a fence left open' note 'opens a fence that never closes'
plant; swap hand.md 'Red at abc' '~~~
Red at abc'; refuses 'and one of tildes' note 'opens a fence that never closes'
plant; swap hand.md 'Red at abc' '````
```
## x
```
````

Red at abc'; writes 'a shorter fence does not close a longer one, so no section opens in it' note
plant; swap hand.md 'Red at abc' '<!-- Red at abc'; refuses 'a comment left open' note 'opens an HTML comment'
plant; swap hand.md 'Red at abc' 'Red with `<!--` at abc'; writes 'and one in a code span is text' note
plant; swap hand.md 'copies

## What' 'copies

lost

## What'; refuses 'text that no section holds' note 'text before its first section'

# --- the body -------------------------------------------------------------------------

echo '# the body holds each part once, in order'
plant
run note 70 "$case"
writes 'body writes' body
b=$case/pr-body.md
order=$(grep -nE '^(Closes #70|The script, and its suite\.|## Done when|Gate on .*|## Changelog|## Upkeep .*|### Stale|### Owed|Co-Authored-By.*)$' "$b" | sed 's/^[0-9]*://; s/^Gate on .*/Gate/' | tr '\n' ',')
same 'the order' "$order" 'Closes #70,The script, and its suite.,## Done when,Gate,## Changelog,## Upkeep (headwater-maintainer),### Stale,### Owed,Co-Authored-By: A Robot,'
line 'a clause line' "$b" '- [x] #70.2 case two, `a | b`'
line 'the Stale part' "$b" '1. `DEVELOPING.md:1` is false.'
line 'the Owed part' "$b" 'One record. The work does not complete #1384.'
line 'a heading inside a part is lowered' "$b" '#### A heading inside the part'
line 'and a fenced one is not' "$b" '## a fenced heading stays'
lacks 'the Touched part stays out' "$b" 'The touched part'
lacks 'and so does Unmeasured' "$b" 'The unmeasured part'

cat > "$scratch/read-back.py" <<'EOF'
import importlib.util, json, sys
sys.dont_write_bytecode = True
spec = importlib.util.spec_from_file_location("release", sys.argv[1])
release = importlib.util.module_from_spec(spec)
spec.loader.exec_module(release)
body = open(sys.argv[2], encoding="utf-8").read()
release.run = lambda *c, **k: "Closes #70: x (#900)\n" if c[0] == "git" else json.dumps({"body": body})
print(release.changelog_texts("0"))
EOF
read_back() { python3 "$scratch/read-back.py" "$root/tools/repo/release.py" "$case/pr-body.md" | tail -1; }
same 'the release reads the changelog text back' "$(read_back)" "[('900', 'A reader meets one new line.\\n\\n- And a list item.')]"
swap hand.md 'A reader meets one new line.

- And a list item.' none
writes 'a changelog of none' body
same 'and the release reads it as none' "$(read_back)" '[]'
plant
swap hand.md '- And a list item.' '```
## A heading in a fence
```'
run note 70 "$case"
refuses 'a ## inside the changelog, which would end it' body 'would not read the `## Changelog` text back whole'
plant
swap hand.md '- And a list item.' '🤖 is the first character of a line'
run note 70 "$case"
refuses 'a line that the release reads as a signature' body 'would not read the `## Changelog` text back whole'
plant
swap hand.md '## a comment in a fence, which is no section' '## Changelog'
run note 70 "$case"
refuses 'an earlier line that the release would read in its place' body 'would not read the `## Changelog` text back whole'

echo '# the evidence and the clause list'
plant; swap hand.md '- #70.4 case four
' ''; run note 70 "$case"; refuses 'a clause with no line' body '#70.4 has neither evidence'
plant; swap hand.md '- #70.5 case five' '- #70.5 case five
- #70.6 case six'; run note 70 "$case"; refuses 'evidence for a clause that is not there' body '#70.6 is in hand.md, and #70 has 5 clauses'
plant; swap hand.md 'case five' ''; run note 70 "$case"; refuses 'a clause with no text' body '#70.5 has no evidence'
plant; swap hand.md 'case five' 'open:'; run note 70 "$case"; refuses 'open with no reason' body '#70.5 opens `open` and is not `open: <reason>`'
plant; swap hand.md 'case five' 'OPEN: it needs ten issues'; run note 70 "$case"; writes 'open in capitals is open' body
same 'and the title says Refs' "$(cat "$case/pr-title.txt")" 'Refs #70: a script writes the copies'
plant; swap hand.md 'case five' 'open, it needs ten issues'; run note 70 "$case"; refuses 'open with no colon is not evidence' body '#70.5 opens `open`'
plant; swap hand.md '- #70.5' '- [x] #70.5'; run note 70 "$case"; refuses 'a line in another shape' body 'is not `- #<issue>.<k> <evidence>`'
plant; swap hand.md '- #70.5 case five' '- #70.5 case five
- #70.5 open: or not'; run note 70 "$case"; refuses 'one clause twice' body '#70.5 has two lines'
plant; run note 70 "$case"
export ISSUE_FAIL=1
refuses 'a clause list that cannot be read is not an empty one' body 'the clauses of #70 cannot be read'
export ISSUE_FAIL=
refuses 'an issue with no clause' body '#72 has no clause' 72
plant; swap hand.md '- #70.5 case five' '- #70.5 case five
- #71.1 the other issue'; swap hand.md 'The script, and its suite.' 'It fixes #71 and closes headwater-ai/headwater#70.'
run note 70 "$case"; writes 'one pull request closes two issues' body
same 'a line for each' "$(sed -n 1,2p "$case/pr-body.md" | tr '\n' ',')" 'Closes #70,Closes #71,'
check=$(CLOSES_JSON='[70,71]' PR_BODY="$case/pr-body.md" sh "$root/tools/run/gh-issue.sh" clause-check 900 2>&1)
same 'and clause-check reads both' "$? $check" '0 clause-check: #70, 5 of 5 clauses marked met.
clause-check: #71, 1 of 1 clauses marked met.'
swap hand.md '- #71.1 the' '- #71.1 open: the'
swap hand.md 'fixes #71' 'is for #71'
run note 70 "$case"; writes 'with the second one open' body
same 'the words differ' "$(sed -n 1,2p "$case/pr-body.md" | tr '\n' ',')" 'Closes #70,Refs #71,'
same 'and the title takes the word of its own issue' "$(cat "$case/pr-title.txt")" 'Closes #70: a script writes the copies'

echo '# each closing keyword before an issue that the body does not close'
for text in 'close #9' 'Closes #9' 'CLOSED #9' 'fix #9' 'fixes: #9' 'fixed #9' 'resolve #9' 'resolves #9' 'resolved #9' \
    'closes headwater-ai/headwater#9' 'closes other/repo#70' 'fixes https://github.com/headwater-ai/headwater/issues/9' \
    'fixes https://github.com/headwater-ai/headwater/pull/9' 'closes [#9](https://example.org)' 'closes GH-9' \
    '**Closes** #9' '__Closes__ #9' '_Closes #9_'; do
    plant; swap hand.md 'case three' "case three, $text"; run note 70 "$case"
    refuses "\`$text\`" body 'on the merge, and this pull request does not'
done
plant; swap hand.md 'The script, and its suite.' 'This one closes
#9 on the next line.'; run note 70 "$case"
refuses 'one with a line break before the number' body '`closes #9`'
plant; swap hand.md 'case three' 'case three, Closes Headwater-AI/Headwater#70'; run note 70 "$case"
writes 'the name of this repository in another case is this repository' body
plant; swap hand.md '# a script writes' '# a script that fixes #9 writes'; run note 70 "$case"
refuses 'one in the title' body '`fixes #9`'
plant; echo 'Closes #9' > "$case/trailer.md"; run note 70 "$case"
refuses 'one in the trailer' body '`Closes #9`'
plant; swap hand.md 'case three' 'case three, unresolved #9, a fixed point (#9), and closes nothing of #9'; run note 70 "$case"
writes 'and prose that GitHub does not read as one' body

echo '# the maintainer parts, in each spelling that its reports have used'
spelling() {
    plant
    printf '%s\n' "$2" > "$case/upkeep.md"
    run note 70 "$case"
    run body 70 "$case"
    got=$(sed -n '/^### Stale$/,/^Co-Authored/p' "$case/pr-body.md" 2>/dev/null | sed '/^$/d; /^Co-Authored/d' | tr '\n' ',')
    same "$1" "$got" "$3"
}
spelling '### Stale' '### Stale
s
### Owed
o' '### Stale,s,### Owed,o,'
spelling '**Stale**' '**Stale**

s

**Owed**

o

**Unmeasured**

u' '### Stale,s,### Owed,o,'
spelling '## 2. Stale' '## 1. Touched
t
## 2. Stale
s
## 3. Owed
o
## 4. Unmeasured
u' '### Stale,s,### Owed,o,'
spelling '### 2. Stale' '### 2. Stale
s
### 3. Owed
o' '### Stale,s,### Owed,o,'
spelling '**Stale.** and **Owed** with text on the line' '**Stale.** None new.
**Owed** (all paths are relative)
o' '### Stale,None new.,### Owed,(all paths are relative),o,'
spelling 'both on one line' '**Stale: none.** I found no sentence. **Owed: no document.**' '### Stale,none. I found no sentence.,### Owed,no document.,'
spelling 'a name inside a sentence opens no part' '### Stale
The **Owed** part is next.
**Not owed**, but worth it.
- **Owed** in a list.
### Owed
**Owed to a person:** o' '### Stale,The **Owed** part is next.,**Not owed**, but worth it.,- **Owed** in a list.,### Owed,**Owed to a person:** o,'
spelling 'a part that only a bold lead opens' '### Stale
s

**Owed to a person:** read the page.' '### Stale,s,### Owed,**Owed to a person:** read the page.,'
spelling 'a report that is quoted whole' 'The report follows.
> ## 2. Stale
>
> s
> ## 3. Owed
> o' '### Stale,s,### Owed,o,'
spelling 'a part named again, and text after the last one' '### Stale
s
### Owed
o
### Builder
a
### Stale
t' '### Stale,s,t,### Owed,o,#### Builder,a,'
spelling 'CRLF line ends' "$(printf '### Stale\r\ns\r\n### Owed\r\no\r')" '### Stale,s,### Owed,o,'

echo '# the maintainer report is not there, or not whole'
plant; rm "$case/upkeep.md"; writes 'note writes with no upkeep.md' note
holds 'and says that there is none' "$case/build.md" 'There is no upkeep.md'
refuses 'body refuses it' body 'there is no upkeep.md'
plant; sed -i 's/^### Owed/### Other/' "$case/upkeep.md"; run note 70 "$case"; refuses 'no Owed part' body 'no Owed part'
plant; sed -i 's/^### Stale/### Other/' "$case/upkeep.md"; run note 70 "$case"; refuses 'no Stale part' body 'no Stale part'
plant; printf '### Stale\n\n### Owed\n\no\n' > "$case/upkeep.md"; run note 70 "$case"; refuses 'an empty Stale part' body 'an empty Stale part'
plant; printf '### Stale\n\n```\ns\n' > "$case/upkeep.md"; run note 70 "$case"; refuses 'a fence left open in a part' body 'opens a fence that never closes'
plant; echo 'UPKEEP: not run, no Agent tool' > "$case/upkeep.md"
writes 'a builder with no Agent tool writes its one line' note
line 'it is in build.md' "$case/build.md" 'UPKEEP: not run, no Agent tool'
lacks 'with no link' "$case/build.md" 'pr-body.md'
writes 'and body takes it' body
line 'it is in the body' "$case/pr-body.md" 'UPKEEP: not run, no Agent tool'
plant; printf '### Stale\n\ns\n\nUPKEEP: not run, no Agent tool\n' > "$case/upkeep.md"; run note 70 "$case"
refuses 'and it does not excuse a report with half its parts' body 'no Owed part'

echo '# the build with no issue'
plant
swap hand.md '- #70.1 case one of the suite' 'Each line, applied with its commit.'
: > "$LOG"
writes 'note writes' note none
holds 'it says none' "$case/build.md" 'Issue: none'
writes 'body writes' body none
same 'the title has no word' "$(cat "$case/pr-title.txt")" 'a script writes the copies'
line 'the evidence is free text' "$case/pr-body.md" 'Each line, applied with its commit.'
lacks 'and there is no clause list' "$case/pr-body.md" '## Done when'
same 'it reads no issue' "$(cat "$LOG")" ''
swap hand.md 'Each line' 'Closes #70. Each line'; run note none "$case"
refuses 'and it closes none' body '`Closes #70`' none

echo '# the real gate script writes a file that both verbs read'
plant
rm "$case/gate-result.txt"
linked=$scratch/linked
g worktree add -q -b build/gated "$linked" "$gated"
printf '#!/bin/sh\ncat "%s"\n' "$case/pre-pr.log" > "$case/pre-pr.sh"
printf '#!/bin/sh\nexit 0\n' > "$case/clippy.sh"
printf 'MUTANTS: 2 survived of 6 tried\n  crates/a/src/x.rs:14:5: replace == with != in g\n  crates/a/src/x.rs:20:5: replace == with != in g\nLOGS: %s\n' "$case/m" > "$case/mutants.log"
printf '#!/bin/sh\ncat "%s"\n' "$case/mutants.log" > "$case/mutants.sh"
gate_run() {
    (cd "$linked" && HW_GATE_PRE_PR="$case/pre-pr.sh" HW_GATE_CLIPPY="$case/clippy.sh" HW_GATE_MUTANTS="$case/mutants.sh" \
        sh "$root/tools/run/gate.sh" 70 "$case") > "$scratch/gate.out" 2>&1
}
gate_run
same 'the gate fails on the survivor with no answer' "$?" 1
home=$tree
tree=$linked
writes 'note writes over that file' note
line 'and copies its first line' "$case/build.md" 'GATE: fail at mutants'
line 'one survivor has the reason' "$case/build.md" '| `crates/a/src/x.rs:14:5: replace == with != in g` | survived | equal: the \| case cannot reach it |'
line 'and one has none, as the gate counted' "$case/build.md" '| `crates/a/src/x.rs:20:5: replace == with != in g` | survived | no reason in survivors.tsv |'
refuses 'body refuses it' body 'the gate did not pass: GATE: fail at mutants'
printf 'crates/a/src/x.rs: replace == with != in g\tthe second reason\n' >> "$case/survivors.tsv"
gate_run
same 'and passes when each one has an answer' "$?" 0
writes 'note writes over the pass' note
line 'the PRE-PR line is the one the step printed' "$case/build.md" 'PRE-PR: ok, workspace suite not run'
line 'the second survivor has its reason' "$case/build.md" '| `crates/a/src/x.rs:20:5: replace == with != in g` | survived | the second reason |'
line 'the gate ran on the head' "$case/build.md" "The gate ran on $gated."
writes 'and body writes' body
tree=$home

echo '# a bad argument is exit 2, and nothing here writes to the board'
plant
for args in '' 'note' "note 70" "other 70 $case" "note x $case" "note 0 $case" "note 70 $case/none"; do
    # shellcheck disable=SC2086 # each word is an argument
    run $args
    same "\`$(echo "$args" | sed "s|$case|<scratch>|")\`" "$status" 2
done
(cd "$scratch" && GIT_CEILING_DIRECTORIES=$base sh "$tool" note 70 "$case") > /dev/null 2>&1
same 'a directory that is no git tree' "$?" 2
if grep -vE '^api (graphql|repos/[^ ]* --jq \.body$)' "$LOG"; then bad 'every call to gh was a read'; else ok 'every call to gh was a read'; fi

printf '\nbuild-note: %s passed, %s failed.\n' "$passed" "$failed"
[ "$failed" -eq 0 ]
