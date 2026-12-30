#!/bin/sh
# What holds `tools/run/iterate.sh`: the loop for one issue of a run. The header
# of that script states the routing, the limits and the state, and each group of
# cases here names the part that it holds.
#
# Run it from anywhere:
#     sh tools/run/iterate-fixtures.sh
#
# THE DECISIVE CASE is the first group. A verifier fails for ever, the parent
# sends a veto, and somebody runs `start` again. Three failed rounds are the
# limit, and no process may start after them.
#
# It needs `git`, `jq`, `flock` and `setsid`. It starts no real `claude`, no
# unit, and it asks GitHub nothing. `claude`, `gh`, `systemctl` and
# `systemd-run` are stubs on the `PATH`. `git` there is a wrapper that records a
# push and hands every call to the real one, and the only remote is a bare
# repository in the scratch directory. It writes only under one directory that
# it makes with `mktemp` and removes.
#
# Two scratch repositories have a copy of the scripts. In `main`, the scripts
# that the loop calls are stubs, except `run-dir.sh`, which is the real one
# behind a line that logs the call. In `joint`, they are the real ones, because
# a stub cannot see a changed line of a real script.

set -u

# A host or a harness that exports one of these would change what a case reads.
for name in $(awk 'BEGIN { for (n in ENVIRON) print n }'); do
    case $name in HW_* | HEADWATER_* | CLAUDE_* | CLAUDECODE | GIT_*) unset "$name" ;; esac
done
export GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_NOSYSTEM=1
export GIT_AUTHOR_NAME=t GIT_AUTHOR_EMAIL=t@t GIT_COMMITTER_NAME=t GIT_COMMITTER_EMAIL=t@t

root=$(cd "$(dirname "$0")/../.." && pwd -P)

base=$(cd "${TMPDIR:-/tmp}" && pwd -P) || exit 1
scratch=$(mktemp -d "$base/iterate-fixtures.XXXXXX") || exit 1
# The one recursive delete of this suite. It reads the path first: not empty, a
# directory and not a link, directly under the directory that `mktemp` was
# given, and with the prefix of this suite.
cleanup() {
    [ -n "$scratch" ] && [ -d "$scratch" ] && [ ! -L "$scratch" ] || return 0
    [ "$(dirname "$scratch")" = "$base" ] || return 0
    case ${scratch##*/} in iterate-fixtures.?*) rm -rf -- "$scratch" ;; esac
}
trap cleanup EXIT
trap 'exit 129' HUP
trap 'exit 130' INT
trap 'exit 143' TERM

passed=0
failed=0
pass() { printf 'ok   %s\n' "$1"; passed=$((passed + 1)); }
fail() { printf 'FAIL %s\n  %s\n' "$1" "$2"; failed=$((failed + 1)); }
same() {
    if [ "$2" = "$3" ]; then pass "$1"; else fail "$1" "expected \`$2\`, got \`$3\`"; fi
}
has() {
    if grep -qF -- "$2" "$3" 2>/dev/null; then pass "$1"; else fail "$1" "\`$2\` is not in $3: $(tail -n 30 "$3" 2>&1)"; fi
}
hasnt() {
    if [ -f "$3" ] && ! grep -qF -- "$2" "$3"; then pass "$1"; else fail "$1" "\`$2\` is in $3, or there is no such file"; fi
}

# --- the stubs --------------------------------------------------------------------
mkdir -p "$scratch/bin" "$scratch/runs/r1" "$scratch/s"
export HW_FIX_LIB="$scratch/lib" HW_FIX_GIT="$(command -v git)" HW_FIX_ORIGIN="$scratch/origin.git"
export HEADWATER_RUN_ROOT="$scratch/runs" HEADWATER_SCRATCH="$scratch/s"
export HW_RUN_CHECKOUT="$scratch/main" HW_CARGO_POOL="$scratch/pool"
export HW_ITERATE_POLL=0 HW_ITERATE_TICK=0.05 HW_ITERATE_RUNS_LIMIT=20 HW_CI_POLL=0
PATH="$scratch/bin:$PATH"

# What each stub reads. `$HW_STUB` is the directory of one case. `<name>.<k>`
# there is what the k-th call of a stub does, `<name>` is what every other call
# does, and with neither the stub does what a good process would.
cat > "$HW_FIX_LIB" <<'EOF'
log() { printf '%s\n' "$*" >> "$HW_STUB/log"; }
play() {
    k=$(($(cat "$HW_STUB/n.$1" 2>/dev/null || echo 0) + 1))
    echo "$k" > "$HW_STUB/n.$1"
    if [ -f "$HW_STUB/$1.$k" ]; then . "$HW_STUB/$1.$k"; elif [ -f "$HW_STUB/$1" ]; then . "$HW_STUB/$1"; else return 1; fi
}
N=${HW_STUB##*-}
if [ "$N" = none ]; then
    branch=run-lessons-r1-$(cat "$HEADWATER_RUN_ROOT/r1/iterate/none/current" 2>/dev/null)
    S=$HEADWATER_SCRATCH/run-lessons-r1
else
    branch=build/$N S=$HEADWATER_SCRATCH/issue-$N
fi
tip() { "$HW_FIX_GIT" --git-dir="$HW_FIX_ORIGIN" rev-parse "refs/heads/$branch"; }
# --- a process
text() { last=$1; jq -cn --arg t "$1" --argjson p "${2:-null}" '{type:"assistant",parent_tool_use_id:$p,message:{content:[{type:"text",text:$t}]}}'; }
denials='[]'
deny() { # ID COMMAND [TEXT OF THE TOOL RESULT]
    denials=$(printf '%s' "$denials" | jq -c --arg i "$1" --arg c "$2" '. + [{tool_name:"Bash",tool_use_id:$i,tool_input:{command:$c}}]')
    [ $# -lt 3 ] || jq -cn --arg i "$1" --arg t "$3" '{type:"user",parent_tool_use_id:"toolu_sub",message:{content:[{type:"tool_result",tool_use_id:$i,content:$t,is_error:true}]}}'
}
ended=''
finish() { # [JSON that goes over the result line]
    ended=yes
    sum=$(awk -v a="$(cat "$HW_STUB/total.$sess" 2>/dev/null || echo 0)" -v b="${cost:-1}" 'BEGIN { print a + b }')
    echo "$sum" > "$HW_STUB/total.$sess"
    [ "${1:-}" ] || set -- '{}'
    jq -cn --arg r "${last:-}" --argjson c "$sum" --argjson d "$denials" --argjson o "$1" \
        '{type:"result",subtype:"success",is_error:false,api_error_status:null,result:$r,total_cost_usd:$c,permission_denials:$d} + $o'
}
commit() { echo "$N $$ ${1:-}" >> "${1:-work.txt}"; git add -A; git commit -q -m "${2:-work}"; }
built() { text "What shipped.

BRANCH: $branch
PR: #7
EXPLORE: 2 for 3
UPKEEP: ran"; }
verdict() { # WORD FIRED [CASES] [HEAD]
    text "VERDICT: $1
HEAD: ${4:-$(tip)}
RAN: the suite
FIRED: $2
HELD: none
CASES: ${3:-none}
FOLLOWUPS: ${follow:-none}
UNCHECKED: the live board"
}
EOF

cat > "$scratch/bin/claude" <<'EOF'
#!/bin/sh
. "$HW_FIX_LIB"
args="$*" agent='' mode='' sess=question how=new usd=''
while [ $# -gt 0 ]; do
    case $1 in
        --agent) agent=$2; shift ;;
        --permission-mode) mode=$2; shift ;;
        --session-id) sess=$2; shift ;;
        --resume) sess=$2 how=resume; shift ;;
        --max-budget-usd) usd=$2; shift ;;
    esac
    shift
done
case $agent in hw-build) kind=builder ;; hw-verify) kind=verify ;; '') kind=question ;; *) kind=stranger ;; esac
play_n=$(($(cat "$HW_STUB/n.$kind" 2>/dev/null || echo 0) + 1))
cat > "$HW_STUB/in.$kind.$play_n"
log "$kind $how $sess usd=$usd cwd=$PWD at=$(git rev-parse HEAD 2>/dev/null) slot=${HW_CARGO_SLOT:-none}"
printf '%s\n' "$args" >> "$HW_STUB/args"
env | grep -E '^(CLAUDE|HEADWATER_SCRATCH|HW_ITERATE)' > "$HW_STUB/env.$kind"
echo "$$" > "$HW_STUB/pid.$kind"
[ -e /proc/$$/fd/9 ] && log 'LEAK: the lock is open in a process'
if [ "$kind" = question ]; then
    answer=NONE cost=0.1
    play question
    last=$answer
    finish
    exit "${code:-0}"
fi
as=$mode last=''
[ ! -f "$HW_STUB/as.$kind" ] || as=$(cat "$HW_STUB/as.$kind")
if [ "$as" != nothing ]; then
    printf '{"type":"system","subtype":"hook_started"}\n{"type":"system","subtype":"hook_response"}\n'
    printf '{"type":"system","subtype":"init","permissionMode":"%s"}\n' "$as"
fi
if ! play "$kind"; then
    if [ "$kind" = builder ]; then commit; built; else verdict PASS none; fi
fi
[ -n "$ended" ] || finish
exit "${code:-0}"
EOF

cat > "$scratch/bin/gh" <<'EOF'
#!/bin/sh
. "$HW_FIX_LIB"
log "gh $*"
# The first branch that opens a pull request gets the number 7, and the next 8.
heads=$HW_STUB/heads
number() { at=$(grep -nxF -e "$branch" "$heads" 2>/dev/null | cut -d: -f1); echo $((${at:-1} + 6)); }
case "$*" in
    'pr create '*)
        while [ $# -gt 0 ]; do case $1 in --head) echo "$2" >> "$heads" ;; --title) echo "$2" > "$HW_STUB/title" ;; --body-file) cp "$2" "$HW_STUB/body" ;; esac; shift; done
        echo https://github.com/headwater-ai/headwater/pull/$(number) ;;
    'api -X PATCH '*title=*) for a in "$@"; do case $a in title=*) echo "${a#title=}" > "$HW_STUB/title" ;; esac; done ;;
    'api -X PATCH '*body=@*) for a in "$@"; do case $a in body=@*) cp "${a#body=@}" "$HW_STUB/body" ;; esac; done ;;
    *'/pulls?state=open'*) [ ! -f "$HW_STUB/title" ] || { [ -s "$heads" ] && ! grep -qxF -e "$branch" "$heads"; } || echo "$(number) $(cat "$HW_STUB/title")" ;;
    *'/pulls/'[0-9]*' '*mergeable*) echo "true clean $(tip)" ;;
    *'/pulls/'[0-9]*' '*) tip ;;
    *'/compare/'*) range=${2##*/compare/}; echo "ahead 0 1"; "$HW_FIX_GIT" --git-dir="$HW_FIX_ORIGIN" diff --name-only "$range" ;;
    *'event=pull_request'*) play pr-runs || printf '.github/workflows/ci.yml@refs/pull/7/merge\n' ;;
    *'/actions/runs?'*) printf '1\tcompleted\tsuccess\tci\t1\thttps://x\n' ;;
    *'/check-runs?'*'| [.status,'*) printf 'completed\tsuccess\tEngine\t1\n' ;;
    *'/check-runs?'*) printf '1\tcompleted\tsuccess\tEngine\t1\thttps://x\tgithub-actions\n' ;;
    *'/rules/branches/main'*) echo Engine ;;
    *'/commits/'*committer*) cat "$HW_STUB/date" ;;
    *'/commits/'*) tip ;;
    *'/issues/'*) cat "$HW_STUB/issue" ;;
    *) echo "no answer for: $*" >&2; exit 1 ;;
esac
EOF
cat > "$scratch/bin/git" <<'EOF'
#!/bin/sh
for a in "$@"; do
    case $a in
        push) printf 'push %s\n' "$*" >> "$HW_STUB/log"; [ ! -f "$HW_STUB/no-push" ] || { echo 'remote: refused' >&2; exit 1; }; break ;;
        -C | -c) ;;
        diff) [ ! -f "$HW_STUB/no-diff" ] || exit 128; break ;;
        fetch | status | switch | rev-parse | commit | add | show | worktree) break ;;
    esac
done
exec "$HW_FIX_GIT" "$@"
EOF
printf '#!/bin/sh\n[ -f "$HW_STUB/systemd" ]\n' > "$scratch/bin/systemctl"
# A unit has none of the environment of the caller, and its caller does not wait.
cat > "$scratch/bin/systemd-run" <<'EOF'
#!/bin/sh
printf 'unit %s\n' "$*" >> "$HW_STUB/log"
keep="HOME=$HOME $(env | grep ^GIT_ | paste -sd" ")"
out=/dev/null
while [ "$1" != -- ]; do
    case $1 in
        --setenv=HW_ITERATE_UNIT=*) keep="$keep HW_ITERATE_UNIT=${1##*=}" ;;
        --setenv=*=*) keep="$keep ${1#--setenv=}" ;;
        --setenv=*) name=${1#--setenv=}; eval "value=\$$name"; keep="$keep $name=$value" ;;
        StandardOutput=append:*) out=${1#StandardOutput=append:} ;;
    esac
    shift
done
shift
setsid env -i $keep "$@" >> "$out" 2>&1 < /dev/null &
EOF
chmod +x "$scratch/bin/"*

# --- the repositories ---------------------------------------------------------------
git init -q --bare "$HW_FIX_ORIGIN"
export HW_STUB="$scratch/setup"
mkdir "$HW_STUB"
main="$scratch/main"
git clone -q "$HW_FIX_ORIGIN" "$main" 2>/dev/null
mkdir -p "$main/tools/run" "$main/tools/repo" "$main/.claude/skills/hw-verification-bar" "$main/engine" "$main/docs"
cp "$root"/tools/run/*.sh "$root"/tools/run/*.py "$main/tools/run/"
cp "$root"/tools/repo/*.sh "$main/tools/repo/"
cp "$root/.claude/skills/hw-verification-bar/SKILL.md" "$main/.claude/skills/hw-verification-bar/"
printf '{"permissions":{"allow":["Bash(ls:*)"]},"hooks":{}}\n' > "$main/.claude/settings.json"
printf 'fn main() {}\n' > "$main/engine/main.rs"
printf '.claude/worktrees/\n.claude/settings.local.json\n' > "$main/.gitignore"

cat > "$main/tools/repo/new-worktree.sh" <<'EOF'
. "$HW_FIX_LIB"
log "tree $2 slot=${HW_CARGO_SLOT:-none}"
play new-worktree && exit "${code:-0}"
at=$(cd "$(dirname "$0")/../.." && pwd -P)
git -C "$at" worktree add -q --detach "$at/.claude/worktrees/$2" origin/main 2>&1
EOF
printf '. "$HW_FIX_LIB"\nlog "hw-cargo $*"\n' > "$main/tools/hw-cargo"
printf '. "$HW_FIX_LIB"\nlog "disk-free $*"\nplay disk-free || exit 0\n' > "$main/tools/run/disk-free.sh"
printf '. "$HW_FIX_LIB"\nlog "verify-setup $*"\n' > "$main/tools/run/verify-setup.sh"
git -C "$main" add -A
git -C "$main" commit -q -m first
git -C "$main" branch -q -M main
git -C "$main" push -q -u origin main 2>/dev/null
# The repository of the joint arm: every script above that is not a stub.
joint="$scratch/joint"
git clone -q -b main "$HW_FIX_ORIGIN" "$joint" 2>/dev/null

mv "$main/tools/run/run-dir.sh" "$main/tools/run/run-dir-real.sh"
cat > "$main/tools/run/run-dir.sh" <<'EOF'
. "$HW_FIX_LIB"
log "run-dir $*"
[ "$1" != stage ] || play "stage-$4"
[ "$1" != followups ] || play followups
exec sh "$(dirname "$0")/run-dir-real.sh" "$@"
EOF
cat > "$main/tools/run/gate.sh" <<'EOF'
. "$HW_FIX_LIB"
log "gate $* cwd=$PWD"
out=$2/gate-result.txt
[ "${3:-}" != --cases ] || out=$2/gate-cases.txt
passes() { printf 'GATE: pass\nHEAD: %s\n' "$(git rev-parse HEAD)" > "$out"; }
fails() { printf 'GATE: fail at %s\nHEAD: %s\n%s\n' "$1" "$(git rev-parse HEAD)" "${2:-}" > "$out"; code=1; }
code=0
play gate || passes
exit "$code"
EOF
cat > "$main/tools/run/ci-wait.sh" <<'EOF'
. "$HW_FIX_LIB"
log "ci-wait $*"
says() { printf '%s\nHEAD: x\n%s\n' "$1" "${3:-}" > "$out"; code=$2; }
out=$3/ci-result.md code=0
play ci || says 'CI: green' 0
exit "$code"
EOF
cat > "$main/tools/run/build-note.sh" <<'EOF'
. "$HW_FIX_LIB"
log "build-note $*"
code=0
if ! play "note-$1"; then
    if [ "$1" = note ]; then printf '# built\n%s\n' "$(cat "$HW_STUB/follow-up" 2>/dev/null)" > "$3/build.md"; else echo "Refs #$2" > "$3/pr-body.md"; echo "Refs #$2: work" > "$3/pr-title.txt"; fi
fi
exit "$code"
EOF
cat > "$main/tools/run/cases-only.sh" <<'EOF'
. "$HW_FIX_LIB"
log "cases-only $*"
code=0
play cases-only || echo CASES-ONLY
exit "$code"
EOF

# --- the driver of a case -----------------------------------------------------------------
id=100
rd() { sh "$main/tools/run/run-dir-real.sh" "$@" > "$HW_STUB/rd" 2>&1 || fail "run-dir.sh $1" "$(cat "$HW_STUB/rd")"; }
adjudicate() {
    rd stage "$scratch/runs/r1" "$N" adjudicated "note=$S/adjudication.md" "branch=build/$N" footprint=x
    rd dispatch r1 "$N" iterate "branch=build/$N" "note=$S/adjudication.md" waits-on=none \
        "attacks=Choose the edits yourself; The review questions"
}
fresh() {
    id=$((id + 1)) N=$id
    HW_STUB="$scratch/case-$N" S="$HEADWATER_SCRATCH/issue-$N" home="$scratch/runs/r1/iterate/$N"
    mkdir -p "$HW_STUB" "$S"
    : > "$HW_STUB/log"
    echo "The note of $N" > "$S/adjudication.md"
    adjudicate
}
# on NAME: what the stub NAME does, from standard input.
on() { cat > "$HW_STUB/$1"; }
out="$scratch/out"
status=0
it() { verb=$1; shift; sh "$main/tools/run/iterate.sh" "$verb" r1 "$N" "$@" > "$out" 2>&1; status=$?; }
loop() { it loop mode=auto "$@"; }
n() { grep -c "^$1 " "$HW_STUB/log"; }
runs() { echo "$(n builder) $(n verify)"; }
last() { tail -n 1 "$out"; }
state() { echo "$home/$(cat "$home/current")"; }
stage_is() { sed -n 's/^stage //p' "$scratch/runs/r1/handover/$N"; }
tip() { git --git-dir="$HW_FIX_ORIGIN" rev-parse "refs/heads/build/$N" 2>/dev/null; }
# until_there FILE: at most ten seconds.
until_there() { i=0; while [ ! -s "$1" ] && [ "$i" -lt 200 ]; do i=$((i + 1)); sleep 0.05; done; }
alive() { state_of=$(sed 's/.*) //' "/proc/$1/stat" 2>/dev/null | cut -c1); [ -n "$state_of" ] && [ "$state_of" != Z ]; }
until_gone() { i=0; while alive "$1" && [ "$i" -lt 200 ]; do i=$((i + 1)); sleep 0.05; done; if alive "$1"; then echo alive; else echo gone; fi; }

printf '# three failed rounds are the limit, and a veto is one of them\n'
fresh
on verify <<'EOF'
verdict FAIL "round $k"
EOF
loop
same 'a verifier that fails for ever stops the loop after three rounds, and two resumes of the builder' \
    "1 STOP: #$N has 3 failed rounds 3 3" "$status $(last) $(runs)"
echo 'the parent refuses this' > "$S/veto.md"
rd veto r1 "$N" "$S/veto.md"
it start mode=auto
same '  and `start` after a veto prints the stop with the number of the issue, and starts nothing' \
    "1 STOP: #$N has 3 failed rounds 3 3" "$status $(last) $(runs)"
it start mode=auto again=yes issue-usd=900
same '  and `again=yes` with more money does not lift it' "1 STOP: #$N has 3 failed rounds 3 3" "$status $(last) $(runs)"
same '  and no unit and no other loop started' 0 "$(n unit)"
fresh
on verify.1 <<'EOF'
verdict FAIL one
EOF
on verify.2 <<'EOF'
verdict FAIL two
EOF
loop
same 'two failed rounds and a pass are a PASS' "0 3 3 verified-pass" "$status $(runs) $(stage_is)"
rd veto r1 "$N" "$S/adjudication.md"
it start mode=auto
same '  and a veto of that pass is the third failed round, so nothing starts' \
    "1 STOP: #$N has 3 failed rounds 3 3" "$status $(last) $(runs)"
has '  and the report counts it' 'ROUNDS: 4' "$(state)/report"

printf '\n# a checkpoint that run-dir.sh refuses is still owed\n'
fresh
on stage-verified-pass.1 <<'EOF'
echo 'the disk is full' >&2
exit 1
EOF
loop
same 'a PASS with no checkpoint is a stop with the cause' '1 STOP: run-dir.sh refused the checkpoint `verified-pass`: the disk is full built' "$status $(last) $(stage_is)"
it start mode=auto
same '  and `start` prints the stop again' '1 STOP: run-dir.sh refused' "$status $(last | cut -d' ' -f1-3)"
loop again=yes
same '  and `again=yes` writes the checkpoint, prints the PASS and starts no process' '0 VERDICT: PASS verified-pass 1 1' "$status $(grep '^VERDICT' "$out") $(stage_is) $(runs)"
hasnt '  and nothing of the stop is in the report' STOP "$out"
fresh
on stage-verified-pass.1 <<'EOF'
exit 1
EOF
loop
it start mode=auto again=yes
it wait
same '  and so does a `start` with it' '0 VERDICT: PASS verified-pass 1 1' "$status $(sed -n 1p "$out") $(stage_is) $(runs)"
loop
same '  and one more loop writes no second checkpoint' '0 2' "$status $(grep -c '^run-dir stage .* verified-pass ' "$HW_STUB/log")"
fresh
on verify <<'EOF'
follow="- typo $k of $N | none"
verdict FAIL "round $k"
EOF
on stage-verified-fail.3 <<'EOF'
exit 1
EOF
loop
same 'a third FAIL with no checkpoint is a stop' '1 STOP: run-dir.sh refused built' "$status $(last | cut -d' ' -f1-3) $(stage_is)"
it start mode=auto
same '  and the next `start` writes it, files its follow-up and prints the limit' "1 STOP: #$N has 3 failed rounds verified-fail 1" \
    "$status $(last) $(stage_is) $(grep -c "typo 3 of $N" "$scratch/runs/r1/intake.md")"
fresh
on stage-built.1 <<'EOF'
exit 1
EOF
loop
rd stage "$scratch/runs/r1" "$N" verified-blocked
loop again=yes
same '  and a checkpoint that somebody else wrote since is not overwritten by the one that is owed' '0 2 built verified-pass' \
    "$status $(n gate) $(sed -n 's/^run-dir stage [^ ]* [0-9]* \([a-z-]*\) .*/\1/p' "$HW_STUB/log" | sed 1d | paste -sd' ')"
fresh
on disk-free.1 <<'EOF'
exit 1
EOF
loop
rd stage "$scratch/runs/r1" "$N" verified-pass
loop again=yes
same '  and where that one is a PASS, the report of the stop is not the report' '0 VERDICT: PASS 1 0' "$status $(sed -n 1p "$out") $(runs)"

fresh
on verify.1 <<'EOF'
verdict FAIL one
EOF
on verify.2 <<'EOF'
verdict FAIL two
EOF
on stage-verified-pass.1 <<'EOF'
exit 1
EOF
loop
echo 'the parent refuses this' > "$S/veto.md"
rd veto r1 "$N" "$S/veto.md"
loop
it start mode=auto
same '  and one that a veto replaced is not written over that veto by a later `start`' "1 STOP: #$N has 3 failed rounds verified-fail $S/veto.md" \
    "$status $(last) $(stage_is) $(sed -n 's/^verify //p' "$scratch/runs/r1/handover/$N")"
fresh
on verify <<'EOF'
follow="- a blot on $N | none"
verdict PASS none
echo other > "$S/other.md"
sh "$HW_RUN_CHECKOUT/tools/run/run-dir-real.sh" stage "$HEADWATER_RUN_ROOT/r1" "$N" verified-pass "verify=$S/other.md" > /dev/null
EOF
loop
same '  and a PASS that somebody else wrote while the verifier ran is not the checkpoint of this one' "0 $S/verify-report.md 1" \
    "$status $(sed -n 's/^verify //p' "$scratch/runs/r1/handover/$N") $(grep -c "a blot on $N" "$scratch/runs/r1/intake.md")"
same '  and the checkpoint has the attacks' 'Choose-the-edits-yourself,The-review-questions' "$(sed -n 's/^attacks //p' "$scratch/runs/r1/handover/$N")"

printf '\n# a veto before the limit goes to the builder once, and its list replaces the attacks\n'
fresh
loop
same 'a first build that passes is one builder and one verifier' '0 1 1' "$status $(runs)"
echo 'Undo the line that reads the lock' > "$S/veto.md"
rd veto r1 "$N" "$S/veto.md"
loop
same '  and after a veto the same builder is resumed, and a new verifier reads it' "0 2 2" "$status $(runs)"
same '  and the message of the builder is the path of the veto' "$S/veto.md" "$(cat "$HW_STUB/in.builder.2")"
same '  and it is the same session' 1 "$(grep '^builder' "$HW_STUB/log" | cut -d' ' -f3 | sort -u | wc -l | tr -d ' ')"
same '  and the attacks of the second verify are the list of the veto and nothing else' \
    "The list of the veto in $S/veto.md, and nothing else" "$(sed -n 's/^attacks: *//p' "$S/dispatch-verify.md")"
loop
same '  and one more start prints the report and starts nothing' '0 2 2 VERDICT: PASS' "$status $(runs) $(sed -n 1p "$out")"
rd veto r1 "$N" "$S/veto.md"
loop
same '  and the same file against a new pass is a new veto' '0 3 3 2' "$status $(runs) $(grep -c '^FAIL' "$(state)/rounds")"

printf '\n# the end of the process that called `start` does not end the loop\n'
fresh
on builder <<'EOF'
while [ ! -f "$HW_STUB/go" ]; do sleep 0.05; done
commit
built
EOF
(exec setsid sh -c 'sh "$1" start r1 "$2" mode=auto > "$3"; exec sleep 60' caller "$main/tools/run/iterate.sh" "$N" "$out") &
caller=$!
until_there "$HW_STUB/pid.builder"
until_there "$out"
same 'the caller started a loop' LOOP: "$(cut -d' ' -f1 "$out")"
kill -TERM "-$caller"
wait "$caller" 2> /dev/null
it start mode=auto
same '  and a second `start` finds it live, and starts nothing' '0 LIVE: 1' "$status $(cut -d' ' -f1 "$out") $(n builder)"
: > "$HW_STUB/go"
it wait
same '  and the loop writes PASS after the caller was ended by its pid' '0 VERDICT: PASS verified-pass' "$status $(sed -n 1p "$out") $(stage_is)"
fresh
: > "$HW_STUB/systemd"
mkdir -p "$scratch/job"
CLAUDE_JOB_DIR="$scratch/job" HW_CARGO_SLOT=mine it start mode=auto
same 'where there is a user manager, the loop is a unit with the name of the run and the issue' "0 LOOP: hw-iterate-r1-$N" "$status $(cat "$out")"
it wait
same '  and it passes there, with none of the environment of the caller' '0 VERDICT: PASS' "$status $(sed -n 1p "$out")"
has '  and the unit survives a child that the kernel ends for its memory' 'OOMPolicy=continue' "$HW_STUB/log"
HW_ITERATE_WAIT=0
export HW_ITERATE_WAIT
fresh
on builder <<'EOF'
while [ ! -f "$HW_STUB/go" ]; do sleep 0.05; done
commit
built
EOF
it start mode=auto
it wait
same '`wait` that reaches its cap prints RE-ISSUE and exits 2' '2 RE-ISSUE:' "$status $(cut -d' ' -f1 "$out")"
unset HW_ITERATE_WAIT
: > "$HW_STUB/go"
it wait
same '  and the same call again gets the report' '0 VERDICT: PASS' "$status $(sed -n 1p "$out")"
drained="$scratch/runs/r1/drain"
: > "$drained"
it wait
same '  and a loop that has ended prints its report in drain too' '0 VERDICT: PASS' "$status $(sed -n 1p "$out")"
rm -f "$drained"
rm -f "$(state)/report"
it wait
same '  and a loop that is gone with no report reads as a STOP with its log' "0 VERDICT: STOP|STOP the loop is gone and left no report. Its log is $(state)/loop.log" \
    "$status $(sed -n '1p;3p' "$out" | paste -sd'|')"

# A wait that blocked on in drain would hold the session of the parent open, and
# the loop needs no parent.
fresh
on builder <<'EOF'
while [ ! -f "$HW_STUB/go" ]; do sleep 0.05; done
commit
built
EOF
it start mode=auto
until_there "$HW_STUB/pid.builder"
: > "$drained"
HW_ITERATE_WAIT=3 it wait
same '`wait` in a run that drains returns at once and leaves the loop' "2 DRAIN: the loop of #$N goes on without this session 1" "$status $(cat "$out") $(n builder)"
: > "$HW_STUB/go"
until_there "$(state)/report"
same '  and that loop goes on to its PASS with nobody waiting' 'VERDICT: PASS verified-pass 1 1' "$(sed -n 1p "$(state)/report") $(stage_is) $(runs)"
rm -f "$drained"
it wait
same '  and the next session gets the report' '0 VERDICT: PASS' "$status $(sed -n 1p "$out")"

fresh
it start mode=auto issue-usd=77 call-usd=11 verify-usd=6
it wait
same '`start` hands each budget to the loop' '1 11 6' "$(grep -c '^COST: .* of \$77.00' "$out") $(sed -n 's/^\(builder\|verify\) .* usd=\([0-9.]*\) .*/\2/p' "$HW_STUB/log" | paste -sd' ')"

printf '\n# a signal, and a loop that was killed\n'
fresh
on builder.1 <<'EOF'
sleep 300 &
echo $! > "$HW_STUB/pid.left"
wait
EOF
it start mode=auto
until_there "$HW_STUB/pid.left"
pid=$(sed 's/^LOOP: pid //' "$out")
kill -TERM "$pid"
same 'TERM ends the loop' gone "$(until_gone "$pid")"
same '  and the process that it ran, and what that one started' 'gone gone' "$(until_gone "$(cat "$HW_STUB/pid.builder")") $(until_gone "$(cat "$HW_STUB/pid.left")")"
same '  and it writes no report' no "$([ -e "$(state)/report" ] && echo yes || echo no)"
on builder.2 <<'EOF'
commit
code=1
EOF
loop
same '  and the next loop resumes that builder, and its end is not a death, so one death after it is not the second' \
    '0 3 1 new resume resume' "$status $(runs) $(sed -n 's/^builder \([a-z]*\) .*/\1/p' "$HW_STUB/log" | paste -sd' ')"
has '  and the call that it cut off costs its whole limit' 'COST: $28.10 of $60.00' "$(state)/report"
fresh
on builder.1 <<'EOF'
while [ ! -f "$HW_STUB/go" ]; do sleep 0.05; done
commit
built
EOF
it start mode=auto
until_there "$HW_STUB/pid.builder"
until_there "$(state)/child"
pid=$(sed 's/^LOOP: pid //' "$out") left=$(cat "$HW_STUB/pid.builder")
kill -KILL "$pid"
until_gone "$pid" > /dev/null
it start mode=auto
same 'a builder of a killed loop that still runs is named, and no second one starts in its tree' \
    "1 STOP: pid $left 1" "$status $(cut -d' ' -f1-3 "$out") $(n builder)"
: > "$HW_STUB/go"
until_gone "$left" > /dev/null
it start mode=auto
it wait
same '  and when it has ended, its answer is read from its stream and no builder starts again' '0 VERDICT: PASS 1 1' "$status $(sed -n 1p "$out") $(runs)"
has '  and it costs what its stream says' 'COST: $2.10 of' "$out"

printf '\n# the mode\n'
fresh
it start
same 'no mode is exit 2 and starts no process' '2 0 0' "$status $(runs)"
for wide in bypassPermissions BYPASSpermissions dangerously-skip-permissions; do
    it start mode=$wide
    same "  and so is \`$wide\`" '2 0 0' "$status $(runs)"
done
it start 'mode=auto --dangerously-skip-permissions'
same '  and so is a mode with an option behind it' '2 0 0' "$status $(runs)"
it start mode=auto claude-args=--x
same '  and so is an argument that this script does not have' '2 0 0' "$status $(runs)"
HW_ITERATE_MODE=auto it loop
same 'the mode can come from the environment' '0 1 1' "$status $(runs)"
same '  and each process has it as an argument, with no prompt and no merge' '2 2 2 3' \
    "$(grep -c -- '--permission-mode auto' "$HW_STUB/args") $(grep -c -- '--disallowedTools Bash(gh pr merge\*) Bash(gh api ' "$HW_STUB/args") $(grep -c -- '--output-format stream-json --verbose' "$HW_STUB/args") $(grep -c -- '--permission-prompts none --strict-mcp-config' "$HW_STUB/args")"
# denied COMMAND: does a deny rule of the first process match it? A `*` of a rule
# is any text, as in a pattern of the shell.
sed -n 1p "$HW_STUB/args" | grep -oE 'Bash\([^)]*\)' | sed 's/^Bash(//; s/)$//' > "$HW_STUB/denies"
denied() { while IFS= read -r rule; do case $1 in $rule) echo yes; return ;; esac; done < "$HW_STUB/denies"; echo no; }
for merge in 'gh pr merge 7 --squash' 'gh api -X PUT repos/o/r/pulls/7/merge' 'gh api /repos/o/r/pulls/7/merge --method PUT' \
    'gh api graphql -f query=mutation{mergePullRequest(input:{})}' 'gh api graphql -f query=mutation{enablePullRequestAutoMerge(input:{})}' \
    'gh api graphql -f query=mutation{enqueuePullRequest(input:{})}'; do
    same "  and no process may run \`$merge\`" yes "$(denied "$merge")"
done
for read in 'gh pr view 7' 'gh api repos/o/r/pulls/7 --jq .mergeable' 'gh api repos/o/r/pulls/7/files' 'gh api graphql -f query={mergeStateStatus}' 'git merge origin/main'; do
    same "  and a rule against a merge leaves \`$read\`" no "$(denied "$read")"
done
same '  and the first message is the path that run-dir.sh dispatch printed' "$S/dispatch-build.md" "$(cat "$HW_STUB/in.builder.1")"
same '  and each message of a verifier too' "$S/dispatch-verify.md" "$(cat "$HW_STUB/in.verify.1")"
same '  and a process has none of the variables of the harness, and has the scratch root' \
    "CLAUDE_CODE_PRINT_BG_WAIT_CEILING_MS=0|HEADWATER_SCRATCH=$HEADWATER_SCRATCH" "$(sort "$HW_STUB/env.builder" | paste -sd'|')"
hasnt '  and no process has the lock open' LEAK "$HW_STUB/log"
fresh
CLAUDECODE=1 CLAUDE_PID=1 CLAUDE_EFFORT=low CLAUDE_CODE_SESSION_ID=x loop
same '  and it loses the ones that the caller has' 2 "$(grep -c . "$HW_STUB/env.verify")"
fresh
echo bypassPermissions > "$HW_STUB/as.builder"
on builder <<'EOF'
sleep 3
: > "$HW_STUB/worked"
EOF
loop
same 'an init line with another mode ends that process and stops the loop' \
    "1 STOP: the builder process was given the mode \`auto\` and its init line says \`bypassPermissions\` gone no" \
    "$status $(last) $(until_gone "$(cat "$HW_STUB/pid.builder")") $([ -e "$HW_STUB/worked" ] && echo yes || echo no)"
fresh
echo nothing > "$HW_STUB/as.verify"
loop
same 'a process with no init line stops the loop' '1 STOP: the verify process wrote no init line,' "$status $(last | cut -d' ' -f1-8)"

fresh
on builder <<'EOF'
printf '{"type":"system","subtype":"init","permissionMode":"bypassPermissions"}\n'
commit
built
EOF
loop
same 'a second init line with another mode stops the loop' '1 STOP: the builder process was given the mode 1 0' "$status $(last | cut -d' ' -f1-8) $(runs)"

printf '\n# a refusal\n'
fresh
on builder <<'EOF'
commit
deny toolu_1 'git push --force' 'Permission to use Bash has been denied.'
built
EOF
loop
same 'a refusal under `success` stops the loop, names the command, and nothing starts after it' \
    "1 STOP: refused Bash git push --force 1 0 0" "$status $(last) $(runs) $(n gate)"
has '  and what the builder returned is kept' 'BRANCH: build/' "$S/builder-block.md"
it start mode=auto
same '  and a new start prints it again and starts nothing' "1 STOP: refused Bash git push --force 1 0" "$status $(last) $(runs)"
on builder.2 <<'EOF'
deny toolu_1 'git push --force' 'Permission to use Bash has been denied.'
commit
built
EOF
loop again=yes
same '  and `again=yes` goes on, and the entry that was counted is not counted twice' '0 2 1' "$status $(runs)"
fresh
on builder <<'EOF'
commit
deny toolu_1 'sleep 60' 'PreToolUse:Bash hook error: [wait.sh]: use wait-for.sh'
deny toolu_1 'sleep 60'
built
EOF
loop
same 'a refusal by a hook of this repository goes on' '0 1 1' "$status $(runs)"
has '  and the report counts it once' 'REFUSED: 1 by a hook of this repository' "$out"
fresh
on verify <<'EOF'
deny toolu_1 'curl x'
verdict PASS none
EOF
loop
same 'an entry with no tool result stops the loop, because a doubt is not a pass' "1 STOP: refused Bash curl x built" "$status $(last) $(stage_is)"
has '  and the verdict is kept' 'VERDICT: PASS' "$S/verify-report.md"
fresh
on builder <<'EOF'
deny toolu_1 'rm x' 'Denied. PreToolUse:Bash hook error is not how this opens'
finish '{"is_error":true}'
code=1
EOF
loop
same 'a refusal is read before a death' "1 STOP: refused Bash rm x 1 0" "$status $(last) $(runs)"

printf '\n# the money\n'
fresh
on builder <<'EOF'
cost=3
commit
built
EOF
on verify.1 <<'EOF'
cost=2
verdict FAIL one
EOF
on verify.2 <<'EOF'
cost=2
verdict FAIL two
EOF
loop
# 3 builders of $3 in one session whose total reads 3, 6, 9; verifiers of 2, 2 and 1; one question of 0.1.
has 'the total of a session that grows is counted once' 'COST: $14.10 of $60.00, 7 calls' "$out"
same '  and a call gets the smaller of its limit and what is left' '25 10 25 10 25 10' "$(sed -n 's/^\(builder\|verify\) .* usd=\([0-9.]*\) .*/\2/p' "$HW_STUB/log" | paste -sd' ')"
fresh
on builder <<'EOF'
cost=3
commit
built
EOF
loop issue-usd=12
same '  and here what is left is smaller' '12.0000 8.9000' "$(sed -n 's/^\(builder\|verify\) .* usd=\([0-9.]*\) .*/\2/p' "$HW_STUB/log" | paste -sd' ')"
fresh
on builder.1 <<'EOF'
exit 137
EOF
loop call-usd=7
has 'a call with no result line costs its whole limit' 'COST: $9.10 of' "$out"
fresh
on builder <<'EOF'
cost=9.5
commit
built
EOF
loop issue-usd=10
same 'with less than a dollar left the loop stops and names the sum' '1 STOP: budget, $9.50 of $10.00 spent 1 0' "$status $(last) $(runs)"
it start mode=auto issue-usd=10 again=yes
same '  and `again=yes` alone does not lift it' '1 STOP: budget, $9.50 of $10.00 spent. It needs a higher `issue-usd` than 10 1 0' "$status $(last) $(runs)"
loop issue-usd=20 again=yes
same '  and with a higher limit it goes on from where it was' '0 1 1' "$status $(runs)"
fresh
on builder <<'EOF'
cost=9.5
commit
built
EOF
on gate.1 <<'EOF'
fails test
EOF
loop issue-usd=10
same '  and so it is where the next call is the builder' '1 STOP: budget, $9.50 of $10.00 spent 1 0' "$status $(last) $(runs)"
fresh
on builder <<'EOF'
commit
finish '{"subtype":"error_max_budget_usd","is_error":true}'
code=1
EOF
loop
same 'a call that ends on its own limit is a budget and not a death' '1 STOP: budget, $1.00 of $60.00 spent, 1 0' "$status $(last | cut -d' ' -f1-6) $(runs)"
fresh
on builder.1 <<'EOF'
last="You've hit your 5-hour limit"
finish '{"is_error":true,"api_error_status":429}'
code=1
EOF
loop
same 'the limit of the plan is a stop and not a death' "1 STOP: plan limit, You've hit your 5-hour limit 1 0" "$status $(last) $(runs)"
loop again=yes
same '  and `again=yes` goes on' '0 2 1' "$status $(runs)"

printf '\n# what a process returns\n'
fresh
on builder.1 <<'EOF'
commit
code=1
finish '{"is_error":true}'
EOF
loop
same 'a builder that dies is resumed once' '0 2 1 resume' "$status $(runs) $(sed -n 's/^builder \([a-z]*\) .*/\1/p' "$HW_STUB/log" | tail -n 1)"
fresh
on builder <<'EOF'
commit
text 'I am done.'
EOF
loop
same 'a builder that returns no block twice in a row is a stop that names the session' \
    "1 STOP: the builder died twice in a row, session $(sed -n 's/^builder [a-z]* \([^ ]*\) .*/\1/p' "$HW_STUB/log" | head -n 1) 2 0" "$status $(last) $(runs)"
fresh
for k in 1 2 3; do printf 'commit\ncode=1\n' | on "builder.$k"; done
loop
loop again=yes
same '  and after `again=yes` one more death is not the second' '0 4 1' "$status $(runs)"
fresh
for k in 1 3; do printf 'commit\ncode=1\n' | on "builder.$k"; done
on verify.1 <<'EOF'
verdict FAIL one
EOF
loop
same '  and two deaths with a block between them are not in a row' '0 4 2' "$status $(runs)"
fresh
on builder <<'EOF'
built
EOF
loop
same 'a builder with no commit is a stop with its text' '1 STOP: the builder returned with no commit above origin/main: BRANCH: 1 0' "$status $(last | cut -d' ' -f1-10) $(runs)"
fresh
on builder <<'EOF'
commit
built
text 'One more word after the block.'
EOF
on verify <<'EOF'
text 'VERDICT: FAIL
HEAD: 1234567
FIRED: this one is a subagent' '"toolu_9"'
verdict PASS none
text "VERDICT: PASS
HEAD: $(tip)
WEATHER: fair
CASES: none
FOLLOWUPS: none"
text 'VERDICT: FAIL
FIRED: a subagent again' '"toolu_9"'
text 'Bye.'
EOF
loop
same 'the block counts where text follows it, and the text of a subagent does not' '0 1 1' "$status $(runs)"
has '  and a line that the script does not know goes to the report' 'WEATHER: fair' "$out"
has '  and so does the line of the builder on its searches' 'EXPLORE: 2 for 3' "$out"
fresh
on builder <<'EOF'
commit
text "Here:

\`\`\`
**BRANCH:** $branch
**PR:** #7
\`\`\`
Bye."
EOF
on verify <<'EOF'
text "**VERDICT:** **PASS**
**HEAD:** \`$(tip | cut -c1-9)\`
**CASES:** none
**FOLLOWUPS:** none
**UNCHECKED:** none"
EOF
loop
same 'a block in bold, in a fence, with a short head, is read' '0 1 1' "$status $(runs)"
fresh
on verify.1 <<'EOF'
verdict PASS none none 1234567890
EOF
loop
same 'a verdict on another commit gets one more verifier' '0 1 2' "$status $(runs)"
same '  and each verifier is a new session' 2 "$(grep '^verify new' "$HW_STUB/log" | cut -d' ' -f3 | sort -u | wc -l | tr -d ' ')"
fresh
on verify <<'EOF'
code=1
finish '{"is_error":true}'
EOF
loop
same '  and two verifiers with no verdict are a stop' '1 STOP: two verifiers returned no verdict 1 2' "$status $(last | cut -d' ' -f1-6) $(runs)"

printf '\n# the routing of a verdict\n'
fresh
on verify.1 <<'EOF'
verdict FAIL 'the lock leaks' 'a case for the lock'
EOF
loop
same 'a FAIL with a case is a FAIL: the builder, the gate, CI and a new verifier' '0 2 2 2 2' "$status $(runs) $(n gate) $(n ci-wait)"
same '  and the builder gets the block word for word' 'VERDICT: FAIL|FIRED: the lock leaks|CASES: a case for the lock' \
    "$(grep -E '^(VERDICT|FIRED|CASES):' "$HW_STUB/in.builder.2" | paste -sd'|')"
same '  and the next verify keeps each attack of the round before, and has the finding as one more' \
    "Choose the edits yourself; The review questions; The finding of round 1, in $S/finding-$(cat "$home/current")-1.md" \
    "$(sed -n 's/^attacks: *//p' "$S/dispatch-verify.md")"
same '  and the builder had the attacks of the verifier from the start' 'Choose the edits yourself; The review questions' "$(sed -n 's/^attacks: *//p' "$S/dispatch-build.md")"
same '  and the dispatch of the verifier names the commit that CI passed' "$(tip)" "$(sed -n 's/^head: *//p' "$S/dispatch-verify.md")"
same '  and before each verify the pool is trimmed, and then the disk is read' \
    'hw-cargo --trim|disk-free --floor 40|verify|hw-cargo --trim|disk-free --floor 40|verify' \
    "$(sed -n -e '/^hw-cargo --trim$/p' -e '/^disk-free --floor 40$/p' -e 's/^verify .*/verify/p' "$HW_STUB/log" | paste -sd'|')"
same '  and the report has both rounds' 'ROUNDS: 2|1. FAIL the lock leaks' "$(sed -n '4,5p' "$(state)/report" | paste -sd'|')"
same '  and both blocks are in the report of the verifier, in order' 'VERDICT: FAIL|VERDICT: PASS' "$(grep '^VERDICT:' "$S/verify-report.md" | paste -sd'|')"
same '  and the checkpoint went through each stage' 'built verified-fail built verified-pass' "$(sed -n 's/^run-dir stage [^ ]* [0-9]* \([a-z-]*\) .*/\1/p' "$HW_STUB/log" | paste -sd' ')"
same '  and it counts the failed round' 1 "$(sed -n 's/^rounds //p' "$scratch/runs/r1/handover/$N")"
same '  and the slot of the verifier is cleaned once, at the end' "verify-setup --clean $N" "$(grep '^verify-setup' "$HW_STUB/log")"
fresh
on builder.1 <<'EOF'
commit
built
EOF
on builder <<'EOF'
built
EOF
on verify <<'EOF'
verdict FAIL "defect $k"
EOF
loop
same 'three verdicts on one commit are three blocks in the report of the verifier' 'defect 1|defect 2|defect 3' "$(sed -n 's/^FIRED: //p' "$S/verify-report.md" | paste -sd'|')"
found() { sed -n 's/^FIRED: //p' "$(sed -n 's/^attacks: *//p' "$S/dispatch-verify.md" | tr ';' '\n' | sed -n "s/^ *The finding of round $1, in //p")"; }
same '  and each attack on a finding names the file of that finding' 'defect 1|defect 2' "$(found 1)|$(found 2)"
fresh
on verify.1 <<'EOF'
follow="- a slip of $N | none"
verdict FAIL one
EOF
on gate.2 <<'EOF'
code=2
EOF
loop
same 'the checkpoint of a FAIL names the report, and its follow-ups are in the intake' "verified-fail $S/verify-report.md 1" \
    "$(stage_is) $(sed -n 's/^verify //p' "$scratch/runs/r1/handover/$N") $(grep -c "a slip of $N" "$scratch/runs/r1/intake.md")"
fresh
on verify <<'EOF'
verdict PASS none
cp "$HW_STUB/mine" "$S/verify-report.md" 2>/dev/null || { printf '%s\n' "$last" > "$S/verify-report.md"; }
EOF
loop
same 'a block that the verifier wrote to its report itself is not there twice' 1 "$(grep -c '^VERDICT:' "$S/verify-report.md")"
fresh
on builder.1 <<'EOF'
commit
built
EOF
on builder <<'EOF'
built
EOF
on verify <<'EOF'
verdict FAIL "defect $k"
printf '\n# My round\n\n%s\n' "$last" >> "$S/verify-report.md"
EOF
loop
same '  and neither is one that it added below the block of another round' 'defect 1|defect 2|defect 3' "$(sed -n 's/^FIRED: //p' "$S/verify-report.md" | paste -sd'|')"
fresh
on verify <<'EOF'
verdict FAIL "defect $k"
printf '%s\n' "$last" > "$S/verify-report.md"
EOF
loop
same '  and neither is one where it wrote the whole file again' 'defect 3' "$(sed -n 's/^FIRED: //p' "$S/verify-report.md" | paste -sd'|')"
fresh
on verify.1 <<'EOF'
verdict BLOCKED 'mergeable: false'
EOF
loop
same 'BLOCKED on a conflict runs the gate and wakes no builder' '0 1 2 2' "$status $(runs) $(n gate)"
fresh
on verify <<'EOF'
verdict BLOCKED '
- `red-on-main: Lint`'
EOF
loop
same 'BLOCKED on a check that main fails is a report and not a round' '3 VERDICT: BLOCKED 1 1 verified-blocked' "$status $(sed -n 1p "$(state)/report") $(runs) $(stage_is)"
same '  and the report names the check, with no mark of a list or of code' 'BLOCKED red-on-main: Lint' "$(grep '^BLOCKED' "$out")"
on verify <<'EOF'
verdict PASS none
EOF
loop
same '  and the next start runs the gate, which merges main, and wakes no builder' '0 1 2 2' "$status $(runs) $(n gate)"
fresh
on verify <<'EOF'
verdict BLOCKED 'disk: 12G free'
EOF
loop
same 'BLOCKED on the disk is a stop with the reading' '1 STOP: the verifier is blocked: disk: 12G free' "$status $(last)"
fresh
on disk-free <<'EOF'
echo '/mnt/build: 12G free, under 40G'
exit 1
EOF
loop
same 'a disk under the floor starts no verifier' '1 STOP: disk: /mnt/build: 12G free, under 40G 1 0' "$status $(last) $(runs)"

printf '\n# a PASS that asks for a case\n'
pass_with_case() { on verify.1 <<'EOF'
follow="- the header of $N is long | none"
verdict PASS none 'hold the cap at eight'
EOF
}
fresh
pass_with_case
loop
same 'the builder adds the case, and cases-only.sh spares the second verify' '0 2 1' "$status $(runs)"
same '  and the message has the line' 'CASES: hold the cap at eight' "$(cat "$HW_STUB/in.builder.2")"
same '  and the gate of the cases ran, and CI was not waited for' '1 1' "$(grep -c '^gate .* --cases ' "$HW_STUB/log") $(n ci-wait)"
has '  and the head is the new one' "HEAD: $(tip)" "$out"
same '  and cases-only.sh read the head that was verified and the new one' "$(git --git-dir="$HW_FIX_ORIGIN" rev-parse "build/$N~1") $(tip)" "$(sed -n 's/^cases-only //p' "$HW_STUB/log")"
fresh
pass_with_case
on builder.2 <<'EOF'
built
EOF
loop
same 'a builder that adds no case leaves a PASS on the head that was verified' "0 2 1 HEAD: $(tip)" "$status $(runs) $(grep '^HEAD:' "$out")"
has '  and the case is in the report' 'The builder added no case for: hold the cap at eight' "$out"
fresh
pass_with_case
on cases-only <<'EOF'
echo NOT-CASES-ONLY
code=1
EOF
loop
same 'a push that is more than a case gets the full gate, CI and a new verifier' '0 2 2 3 2' "$status $(runs) $(n gate) $(n ci-wait)"
same '  and the defects below the bar of the first verify are filed once, though the block of the second hides them' 1 "$(grep -c "^- #$N | verify | the header of $N is long | none" "$scratch/runs/r1/intake.md")"
fresh
pass_with_case
on cases-only <<'EOF'
code=2
EOF
loop
same '  and so does one that cannot be read, after a second try' '0 2 2 2' "$status $(runs) $(n cases-only)"
fresh
on verify <<'EOF'
verdict PASS none 'None: a case holds each one'
EOF
loop
same '`CASES: None:` with a reason is no case' '0 1 1' "$status $(runs)"

printf '\n# the gate and the pull request\n'
fresh
on gate.1 <<'EOF'
fails test 'FAILED: a'
EOF
loop
same 'a gate that fails resumes the builder once and starts no verifier for it' "0 2 1 $S/gate-result.txt" "$status $(runs) $(cat "$HW_STUB/in.builder.2")"
same '  and it is no round' 'ROUNDS: 1' "$(grep '^ROUNDS' "$out")"
fresh
on gate <<'EOF'
fails test
EOF
loop
same 'a gate that fails for ever stops after eight repairs' "1 STOP: #$N has had 8 repairs, 9 0 0" "$status $(last | cut -d' ' -f1-6) $(runs) $(n push)"
it start mode=auto again=yes
same '  and `again=yes` does not lift it' "1 STOP: #$N has had 8 repairs, 9 0" "$status $(last | cut -d' ' -f1-6) $(runs)"
fresh
on gate <<'EOF'
code=2
EOF
loop
same 'a gate with no answer is a stop' '1 STOP: gate.sh ended with 2 1 0' "$status $(last | cut -d' ' -f1-5) $(runs)"
fresh
on gate <<'EOF'
passes
code=1
EOF
loop
same '  and so is a line 1 that disagrees with the exit' '1 STOP: gate.sh ended with 1 0' "$status $(last | cut -d' ' -f1-5) $(n push)"
fresh
on gate.1 <<'EOF'
fails fetch "SAID: pre-pr	PRE-PR: failed at fetch"
EOF
loop
same 'a gate that cannot fetch is run once more and wakes nobody' '0 1 1 2' "$status $(runs) $(n gate)"
fresh
on gate <<'EOF'
fails fetch "SAID: pre-pr	PRE-PR: failed at fetch"
[ "$k" -lt 5 ] || code=2
EOF
loop
same '  and a second time is a stop' '1 STOP: the gate could not fetch origin, twice 1 2' "$status $(last) $(n builder) $(n gate)"
fresh
on gate <<'EOF'
commit derived.txt regenerate
passes
EOF
loop
same 'the commit that is pushed is the one that the gate made' "regenerate HEAD: $(tip)" "$(git --git-dir="$HW_FIX_ORIGIN" log -1 --format=%s "build/$N") $(grep '^HEAD:' "$out")"
same '  and the push names its branch and forces nothing' "push push -u origin HEAD:refs/heads/build/$N" "$(grep '^push' "$HW_STUB/log")"
fresh
on gate <<'EOF'
passes
commit late.txt late
EOF
loop
same 'a tree that is not at the commit of the gate is a stop, and nothing is pushed' '1 is not at 1 0 0' "$status $(last | grep -o 'is not at') $(runs) $(n push)"
fresh
on note-body.1 <<'EOF'
echo 'hand.md has no line for #1.2' >&2
code=1
EOF
loop
same 'a refusal of build-note.sh goes to the builder, and nothing is pushed for it' '0 2 1 1' "$status $(runs) $(n push)"
has '  and the builder gets the lines' 'hand.md has no line for #1.2' "$S/note-refused.txt"
fresh
: > "$HW_STUB/no-push"
loop
same 'a push that is refused is a stop with its last line' "1 STOP: the push of $(git -C "$main/.claude/worktrees/iterate-$N-$(cat "$home/current")-build" rev-parse HEAD) was refused: remote: refused 0" "$status $(last) $(n verify)"
fresh
echo 'An older title' > "$HW_STUB/title"
loop
same 'a pull request that is there is not opened again, and gets the title and the body' "0 0 Refs #$N: work Refs #$N" \
    "$status $(grep -c '^gh pr create' "$HW_STUB/log") $(cat "$HW_STUB/title") $(cat "$HW_STUB/body")"

printf '\n# CI\n'
fresh
on ci.1 <<'EOF'
says 'CI: red at Lint' 1
EOF
loop
same 'red CI resumes the builder with the file and starts no verifier for it' "0 2 1 $S/ci-result.md" "$status $(runs) $(cat "$HW_STUB/in.builder.2")"
fresh
on ci <<'EOF'
says 'CI: red-on-main Lint' 3 'RED-ON-MAIN: Lint (main abc)'
EOF
loop
same 'red on main starts neither' '3 BLOCKED red-on-main: Lint (main abc) 1 0 verified-blocked' "$status $(grep '^BLOCKED' "$out") $(runs) $(stage_is)"
fresh
on ci.1 <<'EOF'
says 'CI: conflict' 4
EOF
on gate.2 <<'EOF'
commit merge.txt merge
passes
EOF
loop
same 'a conflict runs the gate and wakes nobody' '0 1 1 2' "$status $(runs) $(n gate)"
fresh
on ci <<'EOF'
says 'CI: conflict' 4
EOF
loop
same '  and a conflict on a head that the gate did not move is a stop' '1 STOP: GitHub reports a conflict on 1 0 2' "$status $(last | cut -d' ' -f1-6) $(runs) $(n gate)"
fresh
on ci.1 <<'EOF'
says 'CI: conflict' 4
EOF
on verify.1 <<'EOF'
verdict BLOCKED 'mergeable: false'
EOF
on gate.3 <<'EOF'
commit merge.txt merge
passes
EOF
loop
same '  and one after a green CI on that head is a new one' '0 1 2 3' "$status $(runs) $(n gate)"
fresh
on ci <<'EOF'
says 'CI: conflict' 4
EOF
on gate <<'EOF'
commit merge.txt merge
passes
[ "$k" -lt 12 ] || code=2
EOF
loop
same '  and a conflict for ever is a stop after eight, because each one is a repair' "1 STOP: #$N has had 8 repairs, 1 0 9" "$status $(last | cut -d' ' -f1-6) $(runs) $(n gate)"
fresh
on ci <<'EOF'
says 'CI: unfinished Lint (queued)' 5
EOF
loop
same 'no answer from CI is a stop' '1 STOP: ci-wait.sh ended with 5 and `CI: unfinished Lint (queued)` 1 0' "$status $(last | sed 's/ *$//') $(runs)"
fresh
on ci <<'EOF'
says 'CI: green' 1
EOF
loop
same '  and so is a line 1 that disagrees with the exit' '1 1 0' "$status $(runs)"
fresh
on pr-runs.1 <<'EOF'
:
EOF
on pr-runs.2 <<'EOF'
echo .github/workflows/readme.yml
EOF
loop
same 'green waits for the pull_request run of ci.yml, and here it is there at the third look' '0 1 1 3' "$status $(runs) $(cat "$HW_STUB/n.pr-runs")"
fresh
on pr-runs <<'EOF'
:
EOF
HW_ITERATE_RUNS_LIMIT=0 loop
same '  and one that never comes is a stop' '1 1 0 no pull_request run of ci.yml' "$status $(runs) $(last | grep -o 'no pull_request run of ci.yml')"
fresh
on builder <<'EOF'
commit engine/new.rs
built
EOF
on pr-runs.2 <<'EOF'
printf '.github/workflows/ci.yml\n.github/workflows/engine-windows.yml\n'
EOF
loop
same 'a change of the engine waits for the Windows run too' '0 1 1 2' "$status $(runs) $(cat "$HW_STUB/n.pr-runs")"
fresh
: > "$HW_STUB/no-diff"
on pr-runs.2 <<'EOF'
printf '.github/workflows/ci.yml\n.github/workflows/engine-windows.yml\n'
EOF
loop
same '  and so does a change that cannot be read' '0 1 1 2' "$status $(runs) $(cat "$HW_STUB/n.pr-runs")"
same 'the paths that ask for that run are the paths of its filter' \
    "$(awk '/^  pull_request:/ { on = 1; next } on && /^  [^ ]/ { exit } on && /^ +- / { gsub(/^ +- .|.$/, ""); print }' "$root/.github/workflows/engine-windows.yml" | sed 's/\./\\./g; s/\*\*/.*/' | paste -sd'|' | sed 's/.*/^(&)$/')" \
    "$(sed -n "s/^windows_paths='\(.*\)'\$/\1/p" "$root/tools/run/iterate.sh")"

printf '\n# the two questions\n'
fresh
on question <<'EOF'
answer=attack-a-number-that-did-not-move
EOF
loop
same 'one more attack of the list goes to the verifier' 'Choose the edits yourself; The review questions; Attack a number that did not move' "$(sed -n 's/^attacks: *//p' "$S/dispatch-verify.md")"
same '  and the question is a cold call with no tool in the manual mode' 1 "$(grep -c -- "--safe-mode --tools  --permission-mode manual --permission-prompts none --strict-mcp-config --no-session-persistence --max-budget-usd 0.25" "$HW_STUB/args")"
hasnt '  and an attack of the note is no choice, nor is a heading that is no attack' the-review-questions "$(state)/keys"
hasnt '  and neither is the one that a verifier cannot run' a-second-opinion-from-a-different-model "$(state)/keys"
same '  and it is asked once, after a second round too' 1 "$(echo 'x' > "$S/veto.md"; rd veto r1 "$N" "$S/veto.md"; loop; n question)"
for word in NONE 'You need suspect-your-own-check-first here.' the-review-questions; do
    fresh
    printf 'answer=%s\n' "'$word'" | on question
    loop
    same "the answer \`$word\` adds no attack" "0 Choose the edits yourself; The review questions" "$status $(sed -n 's/^attacks: *//p' "$S/dispatch-verify.md")"
done
has '  and the report says that an answer did not count' 'ASKED: the question for one more attack got no answer that counts' "$out"
fresh
printf 'answer=attack-a-number-that-did-not-move code=1\n' | on question
loop
same 'an answer of a question that failed adds no attack' '0 Choose the edits yourself; The review questions' "$status $(sed -n 's/^attacks: *//p' "$S/dispatch-verify.md")"
# A checkpoint of a loop that had no state here, with all three signs of an answer.
older() {
    fresh
    echo "Refs #$N: work" > "$HW_STUB/title"
    git -C "$main" push -q origin "main~0:refs/heads/build/$N" 2>/dev/null
    printf 'VERDICT: FAIL\nHEAD: 1234567\nFIRED: old\nFOLLOWUPS: none\n' > "$S/verify-report.md"
    printf '# built\n\n## Follow-up\n\nDone.\n' > "$S/build.md"
    rd stage "$scratch/runs/r1" "$N" verified-fail "verify=$S/verify-report.md" pr=7 rounds=1
    echo 2099-01-01T00:00:00Z > "$HW_STUB/date"
}
older
echo 'answer=VERIFY' | on question.1
loop
same 'a finding that was answered goes to a verifier' '0 0 1' "$status $(runs)"
has '  and the round of the loop before is counted' 'ROUNDS: 2' "$out"
for word in BUILD 'I think VERIFY'; do
    older
    echo "answer='$word'" | on question.1
    loop
    same "the answer \`$word\` goes to a builder" '0 1 1' "$status $(runs)"
    has '  and a new builder gets the checkpoint and the finding' "finding:      $S/verify-report.md" "$S/dispatch-build.md"
done
older
echo 2001-01-01T00:00:00Z > "$HW_STUB/date"
echo 'answer=VERIFY' | on question.1
loop
same 'a head that is older than the finding is not asked about' '0 1 1' "$status $(runs)"

older
rd stage "$scratch/runs/r1" "$N" built pr=7 rounds=0
loop
same 'a `built` checkpoint of a loop with no state here goes to CI and a verifier' '0 0 1 1' "$status $(runs) $(n ci-wait)"
older
echo 'the parent refuses this' > "$S/veto.md"
rd stage "$scratch/runs/r1" "$N" verified-pass rounds=2
rd veto r1 "$N" "$S/veto.md"
loop
same '  and there a veto goes to a new builder, and it is the round of the PASS that it refuses' '0 1 1 1 1' \
    "$status $(runs) $(grep -c '^FAIL' "$(state)/rounds") $(grep -c '^OTHER' "$(state)/rounds")"

# What another loop counted. Its checkpoint does not say which rounds failed.
older
rd stage "$scratch/runs/r1" "$N" verified-fail "verify=$S/verify-report.md" rounds=3
loop
same 'three rounds in the checkpoint of another loop are the limit, though the report has one FAIL' \
    "1 STOP: #$N has 3 rounds that count toward the limit of 3. 3 of them come from the checkpoint of another loop, which does not say how they ended 0 0" "$status $(last) $(runs)"
same '  and the report calls none of them a FAIL' '3 0' "$(grep -c '^[1-3]\. OTHER ' "$(state)/report") $(grep -c '^[0-9]*\. FAIL ' "$(state)/report")"
it start mode=auto again=yes
same '  and `again=yes` does not lift it' "1 STOP: #$N has 3 rounds that count 0 0" "$status $(last | cut -d' ' -f1-7) $(runs)"
older
rd stage "$scratch/runs/r1" "$N" built pr=7 rounds=2
on verify <<'EOF'
verdict FAIL one
EOF
loop
same '  and two of them leave room for one FAIL' \
    "1 STOP: #$N has 3 rounds that count toward the limit of 3. 2 of them come from the checkpoint of another loop, which does not say how they ended 0 1" "$status $(last) $(runs)"
older
rd stage "$scratch/runs/r1" "$N" built pr=7 rounds=1
on verify <<'EOF'
verdict FAIL one
EOF
loop
same '  and one of them beside two FAILs is named too' \
    "1 STOP: #$N has 3 rounds that count toward the limit of 3. 1 of them come from the checkpoint of another loop, which does not say how they ended 1 2" "$status $(last) $(runs)"
fresh
on verify.1 <<'EOF'
verdict FAIL one
EOF
loop
rm -f "$(state)/report"
it wait
same 'a loop that is gone with no report has the rounds that count, and its PASS is none' '1 1 ROUNDS: 1' \
    "$(grep -c '^FAIL' "$(state)/rounds") $(grep -c '^PASS' "$(state)/rounds") $(sed -n 2p "$out")"
older
rd stage "$scratch/runs/r1" "$N" built pr=7 rounds=2
printf '{"at":"x","issue":%s,"veto":"/of/the/slice/before"}\n' "$N" >> "$scratch/runs/r1/vetoes.jsonl"
printf 'VERDICT: FAIL\n\nVERDICT: FAIL\n\nVERDICT: PASS\n' > "$S/verify-report.md"
loop
same '  and a veto or a verdict of the slice before adds none' '0 0 1 2' "$status $(runs) $(grep -c '^OTHER' "$(state)/rounds")"

fresh
loop
rd stage "$scratch/runs/r1" "$N" verified-pass "verify=$S/verify-report.md" rounds=3
it start mode=auto
same '  and a PASS of another loop after three rounds is a PASS' '0 VERDICT: PASS 1 1' "$status $(sed -n 1p "$out") $(runs)"
echo 'the parent refuses this' > "$S/veto.md"
rd veto r1 "$N" "$S/veto.md"
it start mode=auto
same '  and a veto of it is the limit, and it is one of the three' "1 STOP: #$N has 3 rounds that count toward the limit of 3. 2 1 1" \
    "$status $(last | cut -d' ' -f1-13) $(runs)"

printf '\n# the state and the trees\n'
fresh
on verify.1 <<'EOF'
git switch -q --detach "$(tip)"
verdict FAIL one
EOF
loop
trees="$main/.claude/worktrees/iterate-$N-$(cat "$home/current")"
same 'each verifier starts in one tree, at main, where the first one left it at the branch' \
    "$(git -C "$main" rev-parse origin/main) $trees-verify slot=verify-$N" \
    "$(sed -n 's/^verify .* cwd=\([^ ]*\) at=\([^ ]*\) \(.*\)/\2 \1 \3/p' "$HW_STUB/log" | sort -u)"
same '  and the builder has a tree of its own, in the name of the slice' "$trees-build" "$(sed -n 's/^builder .* cwd=\([^ ]*\) .*/\1/p' "$HW_STUB/log" | sort -u)"
fresh
on verify.1 <<'EOF'
echo x > left.txt
verdict FAIL one
EOF
loop
trees="$main/.claude/worktrees/iterate-$N-$(cat "$home/current")"
same 'a tree that a verifier left dirty stays as it is, and the next one gets a new tree' "0 $trees-verify-2 x" "$status $(cat "$(state)/verify-tree") $(cat "$trees-verify/left.txt")"
fresh
on verify.1 <<'EOF'
echo '{}' > .claude/settings.local.json
verdict FAIL one
EOF
loop
same 'a tree of the verifier with local settings, which git ignores, is not used again' '1 settings.local.json is there 2 1' "$status $(last | grep -o 'settings.local.json is there') $(runs)"
fresh
on verify <<'EOF'
verdict FAIL one
EOF
on gate.2 <<'EOF'
code=2
EOF
loop
echo 'a line that somebody added' >> "$S/adjudication.md"
loop again=yes
same 'a line that is added to the note keeps the count' "1 STOP: #$N has 3 failed rounds 3" "$status $(last) $(n verify)"
adjudicate
on builder <<'EOF'
git switch -q --detach "$(tip)"
commit
built
EOF
on verify <<'EOF'
verdict PASS none
EOF
loop
same '  and an `adjudicated` checkpoint with the new note starts a slice with a count of its own' '0 ROUNDS: 1 4' "$status $(grep '^ROUNDS' "$out") $(n verify)"
hasnt '  and prints no line on the slice before, which is for `none` alone' BEFORE: "$out"
same '  and the slice before keeps its state' 2 "$(ls -d "$home"/*/ | wc -l | tr -d ' ')"
# A loop that runs has a time between two children, and then its lock is all that
# says so. The test holds the lock here, and there is no file `child`.
fresh
loop
held=$(state)
echo 'a line that somebody added' >> "$S/adjudication.md"
adjudicate
exec 7>> "$held/lock"
flock 7
it start mode=auto
same 'a new note does not replace a loop that holds its lock between two children' "0 LIVE: same none 1" \
    "$status $(cut -d' ' -f1 "$out") $([ "$(state)" = "$held" ] && echo same) $([ -e "$held/child" ] && echo child || echo none) $(n builder)"
exec 7>&-
on builder <<'EOF'
git switch -q --detach "$(tip)"
commit
built
EOF
loop
same '  and opens its slice when that lock is free' '0 new 2' "$status $([ "$(state)" = "$held" ] || echo new) $(n builder)"
fresh
on builder <<'EOF'
printf '{"permissions":{"allow":["Bash(ls:*)","Bash"]},"hooks":{}}\n' > .claude/settings.json
commit
built
EOF
on verify <<'EOF'
verdict FAIL one
EOF
loop
same 'a branch that adds an allow rule is not resumed' '1 STOP: the branch changes `permissions` 1' "$status $(last | cut -d' ' -f1-5) $(n builder)"
fresh
on builder <<'EOF'
printf '{"permissions":{"allow":["Bash(ls:*)"]},"hooks":{"x":[]}}\n' > .claude/settings.json
commit
built
echo '{}' > .claude/settings.local.json
EOF
on verify <<'EOF'
verdict FAIL one
EOF
loop
same '  and neither is one whose tree has local settings' '1 1 settings.local.json is there' "$status $(n builder) $(last | grep -o 'settings.local.json is there')"
fresh
echo 'fix-first:    #9 is red on main' >> "$S/dispatch-iterate.md"
: > "$scratch/runs/r1/drain"
loop
rm "$scratch/runs/r1/drain"
same 'a run in drain does not end the loop' '0 1 1' "$status $(runs)"
has '  and the line on a fix that goes first reaches the builder' 'fix-first:    #9 is red on main' "$S/dispatch-build.md"
fresh
sh "$main/tools/run/iterate.sh" start r1 "$N" mode=auto > "$HW_STUB/one" 2>&1 &
it start mode=auto
wait
it wait
same 'two calls of `start` at once are one loop' '0 1 1' "$status $(runs)"
fresh
rd stage "$scratch/runs/r1" "$N" ruled-merge
loop
same 'an issue that is ruled for a merge is refused' '2 0 0' "$status $(runs)"
fresh
rm "$scratch/runs/r1/handover/$N"
loop
same '  and so is one with no checkpoint' '2 0 0' "$status $(runs)"

printf '\n# the build of the run lessons, which has no issue\n'
N=none HW_STUB="$scratch/case-none" S="$HEADWATER_SCRATCH/run-lessons-r1" home="$scratch/runs/r1/iterate/none"
lessons=$S
mkdir -p "$HW_STUB"
: > "$HW_STUB/log"
# said NAME: the value of one line of the report that was printed last.
said() { sed -n "s/^$1: //p" "$out"; }
ruled() { grep '^- #8[0-9] ' "$scratch/runs/r1/intake.md" | paste -sd'|'; }
printf -- '- #81 | build | a lesson | none | APPLY\n- #80 | verify | a second lesson | none | APPLY\n' >> "$scratch/runs/r1/intake.md"
branches() { git --git-dir="$HW_FIX_ORIGIN" for-each-ref --format='%(refname:short)' 'refs/heads/run-lessons-*' | wc -l | tr -d ' '; }
rd dispatch r1 none iterate
on builder.1 <<'EOF'
while [ ! -f "$HW_STUB/go" ]; do sleep 0.05; done
commit
built
EOF
on verify.1 <<'EOF'
follow='- the lesson is long | none'
verdict FAIL one
EOF
on verify.2 <<'EOF'
follow='- the title is long | none'
verdict PASS none
EOF
on followups.2 <<'EOF'
kill -KILL "$(sed 's/^pid //' "$HEADWATER_RUN_ROOT/r1/iterate/none/$(cat "$HEADWATER_RUN_ROOT/r1/iterate/none/current")/owner")"
exit 1
EOF
it start mode=auto
until_there "$HW_STUB/pid.builder"
first=$(cat "$home/current")
: > "$drained"
HW_ITERATE_WAIT=3 it wait
same '`wait` in a run that drains does not leave this loop, which no `resume` can name' '2 RE-ISSUE: 1' "$status $(cut -d' ' -f1 "$out") $(n builder)"
rd dispatch r1 none iterate
it start mode=auto
same '  and a new dispatch does not replace a loop that runs' "0 LIVE: 1 $first" "$status $(cut -d' ' -f1 "$out") $(n builder) $(cat "$home/current")"
printf -- '- #82 | build | ruled while the loop ran | none | APPLY\n' >> "$scratch/runs/r1/intake.md"
: > "$HW_STUB/go"
it wait
same 'a loop that is killed after its PASS and before the follow-ups has not ended' 'STOP the loop is gone and left no report. 2 2 1' "$(sed -n '3s/ Its log.*//p' "$out") $(runs) $(grep -c '^- none' "$scratch/runs/r1/intake.md")"
it start mode=auto
it wait
same '  so a new dispatch does not replace it, and in a drain its `wait` prints the report' "0 VERDICT: PASS #7 2 2 $first" "$status $(sed -n 1p "$out") $(said PR) $(runs) $(cat "$home/current")"
rm -f "$drained"
S=$(said NOTES | sed 's|/build.md, .*||') head_1=$(said HEAD)
same '  and it passes with no checkpoint' no "$([ -e "$scratch/runs/r1/handover/none" ] && echo yes || echo no)"
same '  and the loop files the follow-ups of each verdict itself' "run-dir followups $scratch/runs/r1 none $S/verify-report.md" "$(grep '^run-dir followups' "$HW_STUB/log" | sort -u)"
same '  and they are in the intake' '- none | verify | the lesson is long | none|- none | verify | the title is long | none' "$(grep '^- none' "$scratch/runs/r1/intake.md" | paste -sd'|')"
same '  and its PASS marks the two lines that it started with, and not the one that came later' \
    '- #81 | build | a lesson | none | APPLIED #7|- #80 | verify | a second lesson | none | APPLIED #7|- #82 | build | ruled while the loop ran | none | APPLY' "$(ruled)"
same '  which the PASS of an issue never does' 'yes 0' "$(cat "$scratch"/case-[0-9]*/log | grep -q '^run-dir stage' && echo yes) $(cat "$scratch"/case-[0-9]*/log | grep -c '^run-dir applied')"
same '  and the verifier has the slot of the lessons' slot=verify-lessons "$(sed -n 's/^verify .* //p' "$HW_STUB/log" | sort -u)"
# The dispatch that was written while that loop ran is the second one of the run.
on builder.3 <<'EOF'
[ ! -e "$S/build.md" ] && [ ! -e "$S/verify-report.md" ] || echo old > "$HW_STUB/old-notes"
commit
built
EOF
it start mode=auto
same 'the second dispatch of a run starts a loop of its own, and names the report before it' "BEFORE: VERDICT: PASS LOOP:" "$(sed -n '1s/^\(BEFORE: VERDICT: PASS\).*/\1/p; 2s/ .*//p' "$out" | paste -sd' ' -)"
it wait
same '  which has one more builder and one more verifier, and its own pull request' '0 VERDICT: PASS #8 3 3' "$status $(sed -n 1p "$out") $(said PR) $(runs)"
has '  and it marks the line that came after the first started' '- #82 | build | ruled while the loop ran | none | APPLIED #8' "$scratch/runs/r1/intake.md"
printf -- '- #83 | build | a lesson of a loop that stops | none | APPLY\n' >> "$scratch/runs/r1/intake.md"
same '  and a branch of its own, by the name that its builder was given' "2 $(said HEAD)" "$(branches) $(git --git-dir="$HW_FIX_ORIGIN" rev-parse "refs/heads/$(sed -n 's/^branch: *//p' "$(said NOTES | sed 's|/build.md, .*||')/dispatch-build.md")")"
same '  and the head of the first is where it was' "$head_1" "$(git --git-dir="$HW_FIX_ORIGIN" rev-parse "refs/heads/run-lessons-r1-$first")"
same '  and its builder and its report see no note of the first' "no 2 1" "$([ -e "$HW_STUB/old-notes" ] && echo yes || echo no) $(grep -c '^VERDICT' "$S/verify-report.md") $(grep -c '^VERDICT' "$(said NOTES | sed 's|.*, ||')")"
cp "$out" "$HW_STUB/second"
it start mode=auto
same 'the same dispatch again starts nothing and prints the same report' '0 3 3 same' "$status $(runs) $(cmp -s "$out" "$HW_STUB/second" && echo same)"
on builder.4 <<'EOF'
built
EOF
rd dispatch r1 none iterate
loop
second=$(cat "$home/current")
same 'a loop that stops keeps its slice under the same dispatch' '1 STOP: the builder returned with no commit 4' "$status $(last | cut -d' ' -f1-7) $(n builder)"
has '  and marks no line' '| a lesson of a loop that stops | none | APPLY' "$scratch/runs/r1/intake.md"
loop
same '  and prints the stop again' '1 STOP: 4' "$status $(last | cut -d' ' -f1) $(n builder)"
rd dispatch r1 none iterate
echo 'fix-first:    #9 is red on main' >> "$lessons/dispatch-iterate.md"
# Its builder is gone, so a new one gets a dispatch.
rm "$(state)/builder-started"
it start mode=auto again=yes
it wait
same '  and `again=yes` goes on with it, also after a new dispatch' "0 VERDICT: PASS #9 5 $second" "$status $(sed -n 1p "$(state)/report") $(said PR) $(n builder) $(cat "$home/current")"
hasnt '  and the new dispatch gives the old slice nothing' fix-first: "$(said NOTES | sed 's|/build.md, .*||')/dispatch-build.md"
on builder.6 <<'EOF'
built
EOF
loop
has '  but its own slice takes its line on a fix that goes first' 'fix-first:    #9 is red on main' "$(sed -n 's/^NOTES: //; s|/build.md, .*||p' "$(state)/report")/dispatch-build.md"
rm "$(state)/report"
rd dispatch r1 none iterate
loop
same 'a stop that no report has is reported first' '1 STOP: 6 VERDICT: STOP' "$status $(last | cut -d' ' -f1) $(n builder) $(sed -n 1p "$(state)/report")"
loop
same '  and the next call starts the slice of the new dispatch' '0 #10 7 4' "$status $(said PR) $(n builder) $(branches)"
rm "$lessons/dispatch-iterate.md"
loop
same '  whose report needs no dispatch file' '0 #10 7' "$status $(said PR) $(n builder)"

printf '\n# the real scripts, over a fake GitHub\n'
fresh
main="$joint"
export HW_RUN_CHECKOUT="$joint"
for step in pre-pr clippy mutants; do
    printf '. "$HW_FIX_LIB"\nlog "step %s"\ncase %s in pre-pr) case "$*" in *--only*) echo "PRE-PR: partial ok (fmt build check fixtures)" ;; *) echo "PRE-PR: ok, workspace suite not run" ;; esac; echo "LOGS: x" ;; mutants) echo "MUTANTS: none, the change touches no engine source" ;; esac\n' "$step" "$step" > "$scratch/$step"
done
export HW_GATE_PRE_PR="$scratch/pre-pr" HW_GATE_CLIPPY="$scratch/clippy" HW_GATE_MUTANTS="$scratch/mutants"
printf '## ELI5\n\nx\n\n## Done when\n\n- [ ] The loop ends.\n' > "$HW_STUB/issue"
on builder.1 <<'EOF'
git switch -q -c "$branch"
commit
printf '# A loop that ends\n\n## What was built\n\nA loop.\n\n## Decisive fixture\n\nOne.\n\n## Numbers that moved\n\nNone.\n\n## Evidence\n\n- #%s.1 the case ends\n\n## Not checked\n\nNothing.\n\n## Changelog\n\nnone\n' "$N" > "$S/hand.md"
echo 'UPKEEP: not run, no Agent tool' > "$S/upkeep.md"
echo trailer > "$S/trailer.md"
built
EOF
on builder.3 <<'EOF'
mkdir -p tools/fixtures
commit tools/fixtures/one.txt 'a case'
built
EOF
on verify.1 <<'EOF'
verdict FAIL one
EOF
on verify.2 <<'EOF'
verdict PASS none 'hold one'
EOF
loop
same 'the loop, run-dir.sh, gate.sh, build-note.sh, ci-wait.sh, gh-issue.sh and cases-only.sh agree on a FAIL, a PASS and a case' \
    "0 VERDICT: PASS 3 2 verified-pass" "$status $(sed -n 1p "$(state)/report") $(runs) $(stage_is)"
same '  and the head is the one with the case' "HEAD: $(tip)" "$(grep '^HEAD:' "$out")"
same '  and the pull request has the title and the clause that build-note.sh wrote' "Closes #$N: A loop that ends 1" "$(cat "$HW_STUB/title") $(grep -c "^- \[x\] #$N.1 the case ends" "$HW_STUB/body")"
echo 'refused' > "$S/veto.md"
sh "$main/tools/run/run-dir.sh" veto r1 "$N" "$S/veto.md" > /dev/null
loop
same '  and a veto that the real script writes is a round' '0 4 3 2' "$status $(runs) $(grep -c '^FAIL' "$(state)/rounds")"

printf '\n%s passed, %s failed\n' "$passed" "$failed"
[ "$failed" -eq 0 ]
