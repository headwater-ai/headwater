#!/bin/sh
# SPDX-License-Identifier: Apache-2.0
#
# The fixtures of `tools/probe/grader-check.sh`, the check that runs the four
# probe suites before a paid session, and of where the two callers ask it.
#
#     sh tools/probe/grader-check-fixtures.sh
#
# No case spends, calls a model or runs a real probe suite. The cases run the
# check in a scratch repository whose four suites, engine, probe, grader,
# recorder, document and `bwrap` are stubs, so they read the committed rules
# and not the seam. The decisive cases are the ones that must refuse: a suite
# that fails, one that exits 0 and says nothing, one that left a confinement
# case out, a missing engine, `jq` or `bwrap`, and a `bwrap` that cannot
# confine. Each content that voids a recorded pass is then changed alone.
#
# The last cases hold the two callers. Each script is read for where it asks,
# and its own lines from the ask to the refusal run with a stub check that
# refuses, and with a stub start of a session after them that must not be
# reached. `tools/probe/probe-record-fixtures.sh` runs both scripts whole,
# with a stub harness that logs each session, but only before a paid run.
#
# Exit status: 0 when every case passes, 1 when one fails, 3 without `jq`,
# `git`, `flock` or `python3`.

set -u

for tool in jq git flock python3; do
    command -v "$tool" >/dev/null 2>&1 || { echo "grader-check-fixtures: $tool is missing, so no case runs." >&2; exit 3; }
done
root=$(cd "$(dirname "$0")/../.." && pwd -P)
scratch=$(mktemp -d /var/tmp/grader-check-fixtures.XXXXXX) || exit 1
trap 'rm -rf "$scratch"' EXIT
trap 'exit 130' INT
trap 'exit 143' TERM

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
says() {
    if printf '%s\n' "$out" | grep -qF -- "$2"; then
        same "$1" yes yes
    else
        same "$1" "$2" "$out"
    fi
}

# --- the check, in a scratch repository --------------------------------------
repo=$scratch/repo
runs=$scratch/runs
RUNS=$runs
export RUNS
mkdir -p "$repo/tools/probe/oracles" "$repo/docs/probes" "$repo/engine/target/dev-release"
cp "$root/tools/probe/grader-check.sh" "$repo/tools/probe/"
mkdir -p "$repo/tools/repo"
cp "$root/tools/repo/resolve-engine.sh" "$repo/tools/repo/"
# A `bwrap` that confines, so the cases do not depend on the host's.
mkdir -p "$scratch/tools"
printf '#!/bin/sh\nexit 0\n' > "$scratch/tools/bwrap"
chmod +x "$scratch/tools/bwrap"
PATH=$scratch/tools:$PATH
export PATH
# A stub suite logs its name, holds itself for `HOLD` seconds, and fails or
# says nothing on request.
suite() {
    case $1 in
        oracle-fixtures | probe-oracle-fixtures) good="$1: all 3 cases hold." none="$1: all 0 cases hold." red="$1: 1 of 3 cases failed." ;;
        *) good='3 passed, 0 failed' none='0 passed, 0 failed' red='2 passed, 1 failed' ;;
    esac
    cat <<STUB
#!/bin/sh
printf '$1\n' >> "\$RUNS"
[ -z "\${HW_PROBE_YML:-}\${CARGO_TARGET_DIR:-}\${CLAUDE_CODE_OAUTH_TOKEN:-}" ] || printf 'leaked\n' >> "\$RUNS"
[ -z "\${HOLD:-}" ] || sleep "\$HOLD"
[ -z "\${MOVE:-}" ] || printf 'moved\n' > "\$MOVE"
case " \${BREAK:-} " in *" $1 "*) echo "FAIL a planted case"; echo "$red"; exit 1 ;; esac
case " \${MUTE:-} " in *" $1 "*) exit 0 ;; esac
case " \${NONE:-} " in *" $1 "*) echo "$none"; exit 0 ;; esac
case " \${LEFT:-} " in *" $1 "*) echo "note no bwrap, so the confinement cases did not run." ;; esac
echo "$good"
STUB
}
all='oracle-fixtures probe-oracle-fixtures probe-record-fixtures campaign-fixtures'
for name in $all; do suite "$name" > "$repo/tools/probe/$name.sh"; done
printf 'exit 0\n' > "$repo/tools/probe/probe-record.sh"
printf 'exit 0\n' > "$repo/tools/probe/probe-transform.sh"
printf 'exit 0\n' > "$repo/tools/probe/oracles/grader.sh"
printf 'a probe\n' > "$repo/docs/probes/one.md"
printf 'a document\n' > "$repo/docs/page.md"
printf 'target\n' > "$repo/engine/.gitignore"
printf '#!/bin/sh\necho one\n' > "$repo/engine/target/dev-release/headwater"
chmod +x "$repo/engine/target/dev-release/headwater"
git init -q "$repo"
commit() { git -C "$repo" add -A && git -C "$repo" -c user.name=t -c user.email=t@t commit -q -m "$1"; }
commit first
check=$repo/tools/probe/grader-check.sh
records=$repo/.git/headwater-grader-check
both='campaign-fixtures oracle-fixtures probe-oracle-fixtures probe-record-fixtures'
# go [args]: run the check, and set `out`, `status` and `ran`.
go() {
    : > "$runs"
    out=$(sh "$check" "$@" 2>&1)
    status=$?
    ran=$(LC_ALL=C sort "$runs" | paste -sd' ' -)
}

printf '# a failure, a silence and a missing prerequisite each refuse\n'
export BREAK=oracle-fixtures; go; unset BREAK
same 'a failing generic suite refuses' "15|$both" "$status|$ran"
says '  and names the suite and its case' 'FAIL a planted case'
same '  and no pass is on record' '' "$(ls "$records/passed")"
export BREAK=probe-oracle-fixtures; go; unset BREAK
same 'a failing probe suite refuses' "15|$both" "$status|$ran"
for name in probe-record-fixtures campaign-fixtures; do
    export BREAK=$name; go; unset BREAK
    same "a failing $name refuses" "15|$both" "$status|$ran"
    export LEFT=$name; go; unset LEFT
    same "a $name that left a confinement case out refuses" "15|$both" "$status|$ran"
    says '  and prints which' 'so the confinement cases did not run'
    export NONE=$name; go; unset NONE
    same "a $name that held 0 cases refuses" 15 "$status"
done
export MUTE=oracle-fixtures; go; unset MUTE
same 'a suite that exits 0 and states no verdict refuses' 15 "$status"
says '  and says that no verdict was read' 'states no verdict'
export NONE=probe-oracle-fixtures; go; unset NONE
same 'a suite that held 0 cases refuses' 15 "$status"
mv "$repo/engine/target" "$repo/engine/away"; go
same 'no engine refuses, and no suite starts' '15|' "$status|$ran"
mv "$repo/engine/away" "$repo/engine/target"
mv "$repo/tools/probe/oracle-fixtures.sh" "$scratch/held"; go
same 'a missing suite refuses, and the other does not start' '15|' "$status|$ran"
mv "$scratch/held" "$repo/tools/probe/oracle-fixtures.sh"
mkdir "$scratch/nojq"
ln -s /usr/bin/* "$scratch/nojq/" 2>/dev/null
rm -f "$scratch/nojq/jq" "$scratch/nojq/bwrap"
sh_path=$(command -v sh)
: > "$runs"
out=$(PATH=$scratch/nojq "$sh_path" "$check" 2>&1); status=$?
same 'no jq refuses, and no suite starts' '15|' "$status|$(cat "$runs")"
says '  and names it' '`jq` is not on the path'
ln -s "$(command -v jq)" "$scratch/nojq/jq"
: > "$runs"
out=$(PATH=$scratch/nojq "$sh_path" "$check" 2>&1); status=$?
same 'no bwrap refuses, and no suite starts' '15|' "$status|$(cat "$runs")"
says '  and names it' '`bwrap` is not on the path'
printf '#!/bin/sh\nexit 1\n' > "$scratch/tools/bwrap"; go
same 'a bwrap that cannot confine refuses, and no suite starts' '15|' "$status|$ran"
says '  and says so' 'cannot make a namespace'
printf '#!/bin/sh\nexit 0\n' > "$scratch/tools/bwrap"

printf '\n# a pass is recorded and reused on an exact match alone\n'
go
same 'four green suites pass' "0|$both" "$status|$ran"
go
same 'the pass is reused' '0|' "$status|$ran"
says '  and says so' 'passed on this exact checkout, engine and host at '
git -C "$repo" worktree add -q --detach "$scratch/other" HEAD 2>/dev/null
mkdir -p "$scratch/other/engine/target/dev-release"
cp "$repo/engine/target/dev-release/headwater" "$scratch/other/engine/target/dev-release/"
: > "$runs"; sh "$scratch/other/tools/probe/grader-check.sh" 2>/dev/null; status=$?
same 'a worktree with the same content reuses it' '0|' "$status|$(cat "$runs")"
printf '#!/bin/sh\nexit 1\n' > "$scratch/tools/bwrap"; go
same 'a recorded pass is no pass on a host that can no longer confine' '15|' "$status|$ran"
printf '#!/bin/sh\nexit 0\n' > "$scratch/tools/bwrap"
printf '#!/bin/sh\n# another\nexit 0\n' > "$scratch/tools/bwrap"; go
same 'another bwrap voids it' "0|$both" "$status|$ran"
printf '#!/bin/sh\nexit 0\n' > "$scratch/tools/bwrap"
out=$(HW_PROBE_YML=x CARGO_TARGET_DIR=y CLAUDE_CODE_OAUTH_TOKEN=z sh -c 'rm -f "$1"/passed/*; : > "$RUNS"; exec sh "$2"' - "$records" "$check" 2>&1); status=$?
same 'no setting or credential of the paid run reaches a suite' "0|$both" "$status|$(LC_ALL=C sort "$runs" | paste -sd' ' -)"
# voids <what> <path>: a change to one tracked file refuses until it is
# committed, the commit runs the suites, and the first commit finds its pass
# again.
first=$(git -C "$repo" rev-parse HEAD)
voids() {
    printf '# changed\n' >> "$repo/$2"
    go
    same "a changed $1 that is not committed refuses, and no suite starts" '15|' "$status|$ran"
    commit "$1"; go
    same '  and committed, it voids the pass' "0|$both" "$status|$ran"
    git -C "$repo" reset -q --hard "$first"; go
    same '  and the first commit finds its pass again' '0|' "$status|$ran"
}
voids grader tools/probe/oracles/grader.sh
voids probe docs/probes/one.md
voids recorder tools/probe/probe-record.sh
voids transform tools/probe/probe-transform.sh
voids document docs/page.md
voids suite tools/probe/campaign-fixtures.sh
engine=$repo/engine/target/dev-release/headwater
cp -p "$engine" "$scratch/kept"
printf '# changed\n' >> "$engine"; go
same 'a changed engine voids it' "0|$both" "$status|$ran"
cp -p "$scratch/kept" "$engine"; go
same '  and the first engine finds its pass again' '0|' "$status|$ran"
mkdir -p "$repo/engine/target/release"
printf '#!/bin/sh\necho two\n' > "$repo/engine/target/release/headwater"
chmod +x "$repo/engine/target/release/headwater"
touch -d '+1 hour' "$repo/engine/target/release/headwater"; go
same 'two profiles that differ refuse, and no suite starts' '15|' "$status|$ran"
rm -rf "$repo/engine/target/release"
printf 'new\n' > "$repo/docs/new.md"; go
same 'an untracked file voids it' "0|$both" "$status|$ran"
printf 'newer\n' > "$repo/docs/new.md"; go
same '  and so does another content of the same file' "0|$both" "$status|$ran"
commit second; go
same 'a commit voids it' "0|$both" "$status|$ran"
git -C "$repo" update-index --assume-unchanged docs/page.md; go
same 'an entry git was told not to compare refuses, and no suite starts' '15|' "$status|$ran"
git -C "$repo" update-index --no-assume-unchanged docs/page.md
for record in "$records"/passed/*; do printf 'torn\n' > "$record"; done
go
same 'a record that does not match its key byte for byte is no pass' "0|$both" "$status|$ran"
export BREAK=oracle-fixtures; printf 'x\n' > "$repo/docs/third.md"; go; unset BREAK
go
same 'a failure is not reused as a verdict: the next call runs them again' "0|$both" "$status|$ran"
printf 'y\n' >> "$repo/docs/new.md"; commit third
export MOVE="$repo/docs/moved.md"; go; unset MOVE
same 'a checkout that changed while the suites ran refuses' "15|$both" "$status|$ran"
rm -f "$repo/docs/moved.md"

printf '\n# callers at the same time\n'
printf 'z\n' > "$repo/docs/loose.md"
together() {
    : > "$runs"
    HOLD=2; export HOLD
    for n in 1 2 3; do
        (sh "$check" > /dev/null 2>&1; echo $? > "$scratch/rc.$n") &
        [ "$n" = 1 ] && sleep 1
    done
    wait
    unset HOLD
    echo "$(cat "$scratch/rc.1" "$scratch/rc.2" "$scratch/rc.3" | paste -sd' ' -)|$(LC_ALL=C sort "$runs" | paste -sd' ' -)"
}
same 'three callers share one run of the suites' "0 0 0|$both" "$(together)"
printf 'zz\n' >> "$repo/docs/loose.md"
BREAK=oracle-fixtures; export BREAK
same '  and one failure refuses all three' "15 15 15|$both" "$(together)"
unset BREAK

printf '\n# the engine of the paid run, the notice, and the seam\n'
go; go --engine "$repo/engine/target/dev-release/headwater"
same 'the same engine is accepted' '0|' "$status|$ran"
printf 'another\n' > "$scratch/engine"; go --engine "$scratch/engine"
same 'another engine than the suites run refuses' '15|' "$status|$ran"
go --notice
same 'the notice runs nothing' '0|' "$status|$ran"
says '  and says that the paid run will' 'The paid run runs oracle-fixtures.sh'
go --nonsense
same 'an unknown argument is a usage error' '2|' "$status|$ran"
stub=$scratch/stub
mkdir -p "$stub" "$scratch/real" "$scratch/fake"
for name in $all; do suite "$name" > "$stub/$name.sh"; done
printf '#!/usr/bin/env node\n' > "$scratch/real/claude"
printf '#!/bin/sh\nexit 7\n' > "$scratch/fake/claude"
chmod +x "$scratch/real/claude" "$scratch/fake/claude"
: > "$runs"
PATH=$scratch/real:$PATH HW_GRADER_STUB=$stub sh "$check" > /dev/null 2>&1; status=$?
same 'the seam is refused beside a harness that is no stub' '15|' "$status|$(cat "$runs")"
PATH=$scratch/fake:$PATH HW_GRADER_STUB=$stub sh "$check" > /dev/null 2>&1; status=$?
same '  and opens beside a stub' "0|$both" "$status|$(LC_ALL=C sort "$runs" | paste -sd' ' -)"

# --- the two callers -----------------------------------------------------------
printf '\n# no route starts a session past a failing suite\n'
# Every script that runs the harness, read from the tree: `claude` is resolved
# to run a session in one place, and that place asks the check first.
asks=$(grep -n 'tools/probe/grader-check.sh" --engine' "$root/tools/probe/probe-record.sh" | cut -d: -f1)
starts=$(grep -n '^    bwrap "\$@" -- python3 "\$egress_at" forward' "$root/tools/probe/probe-record.sh" | cut -d: -f1)
same 'the recorder asks once, before the one line that starts a session' yes \
    "$([ "$(echo "$asks" | wc -w)" = 1 ] && [ "$(echo "$starts" | wc -w)" = 1 ] && [ "$asks" -lt "$starts" ] && echo yes || echo "asks at ${asks:-none}, starts at ${starts:-none}")"
same '  and no other probe script starts the harness' '' \
    "$(grep -lE '^[^#]*(claude|\$harness[a-z_]*"?) +-p ' "$root"/tools/probe/*.sh | grep -v -e '-fixtures\.sh$' -e '/probe-record\.sh$' | paste -sd' ' -)"
asks=$(grep -n 'tools/probe/grader-check.sh" --engine' "$root/tools/probe/campaign.sh" | cut -d: -f1)
starts=$(grep -n '| *xargs\|^tr .*xargs' "$root/tools/probe/campaign.sh" | grep -- '--job' | cut -d: -f1)
same 'the campaign asks once, before it starts its jobs' yes \
    "$([ "$(echo "$asks" | wc -w)" = 1 ] && [ "$(echo "$starts" | wc -w)" = 1 ] && [ "$asks" -lt "$starts" ] && echo yes || echo "asks at ${asks:-none}, starts at ${starts:-none}")"

# refuses <script> <first line> <variables>: the caller's own lines, from the
# ask to the line that closes it, with a check that refuses. A session after
# them would write the marker.
mkdir -p "$scratch/caller/tools/probe"
printf 'echo "the check said no" >&2\nexit 15\n' > "$scratch/caller/tools/probe/grader-check.sh"
refuses() {
    rm -rf "$scratch/session" "$scratch/caller/raw.egress"
    mkdir "$scratch/caller/raw.egress"
    {
        printf 'set -u\nroot=%s engine=none raw=%s egress=%s\n' "$scratch/caller" "$scratch/caller/raw" "$scratch/caller/raw.egress"
        awk -v from="$2" 'index($0, from) == 1 { on = 1 } on { print } on && /^(fi|})$/ { exit }' "$root/tools/probe/$1"
        printf ': > %s\n' "$scratch/session"
    } > "$scratch/caller/part.sh"
    out=$(sh "$scratch/caller/part.sh" 2>&1); status=$?
    same "$1 exits 15 on a check that refused, and no session starts" '15|no' "$status|$([ -e "$scratch/session" ] && echo yes || echo no)"
    says '  and says that nothing was spent' 'nothing was spent'
}
refuses probe-record.sh 'if ! sh "$root/tools/probe/grader-check.sh"'
same '  and it removed the directory of the egress socket' no "$([ -e "$scratch/caller/raw.egress" ] && echo yes || echo no)"
refuses campaign.sh 'sh "$root/tools/probe/grader-check.sh" --engine'
same 'a campaign dry run says that the paid run will run the suites' 1 \
    "$(grep -c '^    sh "$root/tools/probe/grader-check.sh" --notice >&2$' "$root/tools/probe/campaign.sh")"

printf '\n%d passed, %d failed\n' "$passed" "$failed"
[ "$failed" = 0 ]
