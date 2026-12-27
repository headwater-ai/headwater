#!/bin/sh
# What holds `tools/run/mutants.sh`: each first line it can print, the
# survivors under it, a reading that is never a failed gate, and a slot whose
# target is gone when the run ends.
#
# Run it from anywhere:
#     sh tools/run/mutants-fixtures.sh
#
# It runs no cargo and no mutation tool. `HW_MUTANTS_CARGO` names a fake
# wrapper that writes the files `cargo mutants` writes under its `--output`
# directory, from `MISSED`, `CAUGHT`, `UNVIABLE` and `TIMEOUT`, and exits with
# `FAKE_STATUS`. `HW_MUTANTS_DIFF` names the diff, and `HW_MUTANTS_TREE` names
# a scratch repository with one file under `engine/`, so this checkout is
# never read and never written.

set -u

# A host that turns the second root on exports `HW_CARGO_POOL_RESERVED` in the
# environment that starts a run, and may raise `HW_CARGO_RESERVED_SLOTS`
# (#2638). A suite that inherited either would build, prune and clean in that
# real root and read the host's cap as the default, so both are dropped here.
unset HW_CARGO_POOL_RESERVED HW_CARGO_RESERVED_SLOTS HEADWATER_SCRATCH

root=$(cd "$(dirname "$0")/../.." && pwd)
tool="$root/tools/run/mutants.sh"

scratch=$(mktemp -d) || exit 1
trap 'rm -rf "$scratch"' EXIT HUP INT TERM

passed=0
failed=0
pass() { printf 'ok   %s\n' "$1"; passed=$((passed + 1)); }
fail() { printf 'FAIL %s\n  %s\n' "$1" "$2"; failed=$((failed + 1)); }
same() {
    if [ "$2" = "$3" ]; then pass "$1"; else fail "$1" "expected \`$2\`, got \`$3\`"; fi
}

cat > "$scratch/wrapper" <<'FAKE'
#!/bin/sh
printf '%s|%s\n' "${HW_CARGO_SLOT:-}" "$*" >> "$LOG"
out=
while [ $# -gt 0 ]; do
    case $1 in --output) out=$2; shift ;; esac
    shift
done
at=${HW_CARGO_POOL_RESERVED:-$HW_CARGO_POOL}
[ -d "$at" ] && [ -w "$at" ] || at=$HW_CARGO_POOL
[ -d "$at/target-$HW_CARGO_SLOT" ] && [ -z "$(ls -A "$at/target-$HW_CARGO_SLOT")" ] && echo fresh >> "$LOG"
mkdir -p "$out/mutants.out" "$at/target-$HW_CARGO_SLOT/debug"
: > "$at/target-$HW_CARGO_SLOT.root"
: > "$at/slot.$HW_CARGO_SLOT.lock"
lines() { i=0; while [ "$i" -lt "$1" ]; do i=$((i + 1)); printf 'engine/crates/check/src/scope.rs:%s:9: replace == with != in holds\n' "$i"; done; }
lines "${MISSED:-0}" > "$out/mutants.out/missed.txt"
lines "${CAUGHT:-0}" > "$out/mutants.out/caught.txt"
lines "${UNVIABLE:-0}" > "$out/mutants.out/unviable.txt"
lines "${TIMEOUT:-0}" > "$out/mutants.out/timeout.txt"
[ "${LEAVE:-0}" = 1 ] && echo mutant >> "$HW_MUTANTS_TREE/engine/crates/check/src/scope.rs"
# A target swapped for a link in the run: the script made a directory there.
if [ -n "${SWAP:-}" ]; then
    mv "$at/target-$HW_CARGO_SLOT" "$at/moved" && ln -s "$SWAP" "$at/target-$HW_CARGO_SLOT"
fi
[ "${FAKE_SLEEP:-0}" -gt 0 ] && sleep "$FAKE_SLEEP"
exit "${FAKE_STATUS:-0}"
FAKE
printf '#!/bin/sh\nexit 0\n' > "$scratch/cargo-mutants"
chmod +x "$scratch/wrapper" "$scratch/cargo-mutants"
printf 'diff --git a/engine/crates/check/src/scope.rs b/engine/crates/check/src/scope.rs\n+x\n' > "$scratch/change.diff"
: > "$scratch/empty.diff"
export LOG="$scratch/log" HW_CARGO_POOL="$scratch/pool" CLAUDE_JOB_DIR="$scratch/job"
export HW_MUTANTS_TREE="$scratch/tree"
mkdir -p "$HW_CARGO_POOL" "$HW_MUTANTS_TREE/engine/crates/check/src"
echo 'fn holds() {}' > "$HW_MUTANTS_TREE/engine/crates/check/src/scope.rs"
git -C "$HW_MUTANTS_TREE" init -q
git -C "$HW_MUTANTS_TREE" -c user.name=fixture -c user.email=fixture@example.invalid add -A
git -C "$HW_MUTANTS_TREE" -c user.name=fixture -c user.email=fixture@example.invalid commit -q -m tree

run() {
    : > "$LOG"
    HW_MUTANTS="${HW_MUTANTS-$scratch/cargo-mutants}" HW_MUTANTS_CARGO="$scratch/wrapper" \
        HW_MUTANTS_DIFF="${DIFF:-$scratch/change.diff}" MISSED="${MISSED:-0}" CAUGHT="${CAUGHT:-0}" \
        UNVIABLE="${UNVIABLE:-0}" TIMEOUT="${TIMEOUT:-0}" FAKE_STATUS="${FAKE_STATUS:-0}" \
        FAKE_SLEEP="${FAKE_SLEEP:-0}" LEAVE="${LEAVE:-0}" sh "$tool" "$@"
}
first() { printf '%s\n' "$1" | sed -n 1p; }
# The directory a run names on its last line, and the same with the part that
# `mktemp` chose replaced by X.
logs_of() { printf '%s\n' "$1" | tail -n 1 | sed 's/^LOGS: //'; }
masked() { printf '%s\n' "$1" | sed 's/[A-Za-z0-9]\{6\}$/X/'; }

printf '# survivors are counted against everything tried, named, and never a failed gate\n'
out=$(MISSED=2 CAUGHT=5 UNVIABLE=1 FAKE_STATUS=2 run 77 2>&1); status=$?
same 'two missed of eight: exit 0' 0 "$status"
same '  and the first line counts them' 'MUTANTS: 2 survived of 8 tried' "$(first "$out")"
same '  and each survivor is a line under it' 2 "$(printf '%s\n' "$out" | grep -c '^  engine/crates/check/src/scope.rs:[12]:9: replace')"
same '  and the last line names the logs of the issue' "$scratch/job/tmp/issue-77/mutants-X" "$(masked "$(logs_of "$out")")"
logs77=$(logs_of "$out")
same '  and the run took the slot of the issue, in place, and read the diff' 1 "$(grep -cE "^mutants-77-[A-Za-z0-9]{6}\|mutants --manifest-path $scratch/tree/engine/Cargo.toml --in-place --in-diff $logs77/change.diff" "$LOG")"
same '  and the target was a new and empty directory' 1 "$(grep -c '^fresh$' "$LOG")"
same '  and the slot'"'"'s target, root file and lock are gone' '' "$(ls "$HW_CARGO_POOL")"
out=$(CAUGHT=6 run 77 2>&1)
same 'none missed: the line says none survived' 'MUTANTS: none survived of 6 tried' "$(first "$out")"
same '  and a second run of the issue has a directory of its own, and leaves the logs of the first' '2 different' \
    "$(grep -c . "$logs77/mutants.out/missed.txt") $([ "$(logs_of "$out")" = "$logs77" ] && echo same || echo different)"
out=$(MISSED=1 CAUGHT=1 TIMEOUT=1 FAKE_STATUS=3 run none 2>&1)
same 'a timed-out mutant is tried and is not a survivor, and `none` is the run-lessons build' \
    "MUTANTS: 1 survived of 3 tried|$scratch/job/tmp/run-lessons/mutants-X" "$(first "$out")|$(masked "$(logs_of "$out")")"
# A session that supervise.sh starts has HEADWATER_SCRATCH and no job directory.
out=$(CAUGHT=1 HEADWATER_SCRATCH="$scratch/set" run 77 2>&1)
same 'HEADWATER_SCRATCH names the root of the logs, ahead of the job directory' "$scratch/set/issue-77/mutants-X" "$(masked "$(logs_of "$out")")"
out=$(CAUGHT=1 CLAUDE_JOB_DIR= HEADWATER_SCRATCH="$scratch/set" run none 2>&1)
same '  and with no job directory at all' "$scratch/set/run-lessons/mutants-X" "$(masked "$(logs_of "$out")")"
out=$(CAUGHT=1 HEADWATER_SCRATCH="$scratch/change.diff" run 77 2>&1); status=$?
same '  and a root that cannot hold a directory is refused, with no run' "2|mutants: cannot make a log directory at $scratch/change.diff/issue-77/mutants-XXXXXX.|0" \
    "$status|$(printf '%s\n' "$out" | grep '^mutants:')|$(grep -c . "$LOG")"
mkdir -p "$scratch/tmpdir"
out=$(CAUGHT=1 CLAUDE_JOB_DIR= TMPDIR="$scratch/tmpdir" run 77 2>&1)
same '  and with neither, the logs go to a directory of their own under TMPDIR' "$scratch/tmpdir/headwater-mutants-77-X" "$(masked "$(logs_of "$out")")"
out=$(run 77 2>&1)
same 'a diff the tool finds nothing to mutate in says so' 'MUTANTS: none, the changed lines hold nothing the tool mutates' "$(first "$out")"

printf '\n# a run that read nothing never reads as a pass\n'
out=$(DIFF="$scratch/empty.diff" run 77 2>&1); status=$?
same 'no engine source in the change: said, exit 0, and no tool run' "0|MUTANTS: none, the change touches no engine source|0" "$status|$out|$(grep -c . "$LOG")"
out=$(HW_MUTANTS="$scratch/absent" run 77 2>&1); status=$?
same 'no cargo-mutants on the host: not run, exit 0' 0 "$status"
same '  and the line names the install' 1 "$(printf '%s\n' "$out" | grep -c '^MUTANTS: not run, cargo-mutants is not installed (cargo install cargo-mutants')"
out=$(FAKE_STATUS=4 run 77 2>&1)
same 'a baseline that fails: not run, with the log' 1 "$(first "$out" | grep -c '^MUTANTS: not run, the tests fail before any mutant is tried (.*run.err)$')"
out=$(FAKE_STATUS=5 run 77 2>&1)
same 'a diff that does not match the tree: not run, with the log' 1 "$(first "$out" | grep -c '^MUTANTS: not run, the diff does not match this tree (.*run.err)$')"
out=$(FAKE_STATUS=101 run 77 2>&1)
same 'an exit with no meaning: not run, with the status' 1 "$(first "$out" | grep -c '^MUTANTS: not run, cargo-mutants exited 101 ')"
out=$(MISSED=1 CAUGHT=2 FAKE_SLEEP=3 HW_MUTANTS_CAP=1 run 77 2>&1)
same 'a run past the cap: stopped, with what it had' 'MUTANTS: stopped at the cap of 1 s, 1 survived of 3 tried so far' "$(first "$out")"
same '  and the slot is still removed' '' "$(ls "$HW_CARGO_POOL")"
# The wrapper builds a reserved slot on the second root when one is named
# (#2638). A target that an earlier run left is not one this run made, so it
# stays, and the prune of `tools/hw-cargo` takes it when it is idle.
mkdir -p "$scratch/pool2/target-mutants-78" "$HW_CARGO_POOL/target-mutants-77"
out=$(CAUGHT=6 HW_CARGO_POOL_RESERVED="$scratch/pool2" run 77 2>&1)
same 'with a second root named: the run is read as before' 'MUTANTS: none survived of 6 tried' "$(first "$out")"
same '  and the slot is gone from the second root, and another slot there stays' 'target-mutants-78' "$(ls "$scratch/pool2")"
same '  and it was built on the second root' 1 "$(grep -c '^fresh$' "$LOG")"
same '  and what an earlier run left on the pool stays' 'target-mutants-77' "$(ls "$HW_CARGO_POOL")"
rmdir "$HW_CARGO_POOL/target-mutants-77"
out=$(CAUGHT=6 HW_CARGO_POOL_RESERVED="$scratch/no-such-root" run 77 2>&1)
same 'a second root that is not a directory is not created, and the slot is built on the pool and removed there' 'absent|1|' \
    "$([ -e "$scratch/no-such-root" ] && echo present || echo absent)|$(grep -c '^fresh$' "$LOG")|$(ls "$HW_CARGO_POOL")"
out=$(CAUGHT=6 HW_CARGO_POOL_RESERVED="$scratch/change.diff" run 77 2>&1)
same '  and one that is a file is not used' 'MUTANTS: none survived of 6 tried|1|' "$(first "$out")|$(grep -c '^fresh$' "$LOG")|$(ls "$HW_CARGO_POOL")"
# `mktemp` can hand back its path with a doubled or a last slash dropped, and
# the directory the run just made then read as one it did not make (PR #2826).
for spelling in "$scratch/pool/" "$scratch/pool//" "$scratch//pool" "$scratch/./pool"; do
    out=$(CAUGHT=1 HW_CARGO_POOL="$spelling" run 77 2>&1); status=$?
    same "a pool written \`${spelling#"$scratch"}\` is read as the pool, and is empty after the run" '0|MUTANTS: none survived of 1 tried|1|' \
        "$status|$(first "$out")|$(grep -c '^fresh$' "$LOG")|$(ls "$HW_CARGO_POOL")"
    case $spelling in */)
        out=$(CAUGHT=1 HW_CARGO_POOL_RESERVED="$scratch/pool2${spelling#"$scratch/pool"}" run 77 2>&1); status=$?
        same '  and so is a second root written so' '0|MUTANTS: none survived of 1 tried|1|target-mutants-78' \
        "$status|$(first "$out")|$(grep -c '^fresh$' "$LOG")|$(ls "$scratch/pool2")" ;; esac
done
out=$(cd "$scratch" && CAUGHT=1 HW_CARGO_POOL=pool run 77 2>&1); status=$?
same 'and so is a pool named by a relative path' '0|MUTANTS: none survived of 1 tried|1|' "$status|$(first "$out")|$(grep -c '^fresh$' "$LOG")|$(ls "$HW_CARGO_POOL")"
out=$(CAUGHT=1 HW_CARGO_POOL="$scratch/change.diff/pool" run 77 2>&1); status=$?
same 'a pool that cannot be made is refused, with no run' "2|mutants: cannot make the pool at $scratch/change.diff/pool.|0" "$status|$(printf '%s\n' "$out" | grep '^mutants:')|$(grep -c . "$LOG")"
mkdir -p "$scratch/read-only"
chmod 555 "$scratch/read-only"
if [ -w "$scratch/read-only" ]; then
    echo 'skip a second root that this user cannot write: this user is root'
else
    out=$(CAUGHT=6 HW_CARGO_POOL_RESERVED="$scratch/read-only" run 77 2>&1)
    same '  and one that this user cannot write is not used' 'MUTANTS: none survived of 6 tried|1|' "$(first "$out")|$(grep -c '^fresh$' "$LOG")|$(ls "$HW_CARGO_POOL")"
fi

printf '\n# it removes only the target directory it made itself, and refuses every other path before it builds\n'
# In each case below `mktemp` hands back a path that this suite chose, and
# `rm` is a stub that writes down its arguments and removes nothing. The tool
# runs as a copy in a scratch repository, so no path here is a real checkout
# or a real home.
mkdir -p "$scratch/bin" "$scratch/repo/tools/run" "$scratch/home" "$scratch/other" "$scratch/relative" \
    "$HW_CARGO_POOL/target-mutants-77-abcdef" "$HW_CARGO_POOL/target-mutants-77-" "$HW_CARGO_POOL/target-verify-77"
cp "$tool" "$scratch/repo/tools/run/mutants.sh"
echo kept > "$HW_CARGO_POOL/target-mutants-77-abcdef/kept"
ln -s "$scratch/home" "$scratch/link"
printf '#!/bin/sh\nprintf "%%s\\n" "$*" >> "%s"\n' "$scratch/rm.log" > "$scratch/bin/rm"
# The name is in a variable, because `scratch-cleanup-fixtures.sh` reads a
# bare one as a call that makes scratch.
real='mktemp'
printf '#!/bin/sh\ncase "$*" in *target-*) printf "%%s\\n" "$PLANT" ;; *) exec %s "$@" ;; esac\n' "$(command -v "$real")" > "$scratch/bin/$real"
chmod +x "$scratch/bin/rm" "$scratch/bin/mktemp"
refused() {
    name=$1 want=$2
    : > "$scratch/rm.log"
    out=$(cd "$scratch" && PLANT="$3" PATH="$scratch/bin:$PATH" HOME="$scratch/home" tool="$scratch/repo/tools/run/mutants.sh" && export PLANT PATH HOME &&
        CAUGHT=1 run 77 2>&1); status=$?
    same "$name is refused, nothing is built and nothing is removed" \
        "2|mutants: refused \`$3\` as a target directory: it is $want.|0|" \
        "$status|$(printf '%s\n' "$out" | grep '^mutants:')|$(grep -c . "$LOG")|$(cat "$scratch/rm.log")"
}
refused 'an empty path' 'an empty path' ''
refused 'the root of the file system' 'the root of the file system' /
refused '  and by another spelling' 'the root of the file system' /..
refused 'the home directory' 'the home directory' "$scratch/home"
refused '  and through a link' 'the home directory' "$scratch/link"
refused 'the root of the repository' 'the root of the repository' "$scratch/repo"
refused 'the root of the tree it mutates' 'the root of the repository' "$HW_MUTANTS_TREE"
refused 'a directory beside the pool' 'a path that this script did not make' "$scratch/other"
refused 'the pool itself' 'a path that this script did not make' "$HW_CARGO_POOL"
refused 'the target of another slot' 'a path that this script did not make' "$HW_CARGO_POOL/target-verify-77"
refused 'a target of the issue with no name of its own' 'a path that this script did not make' "$HW_CARGO_POOL/target-mutants-77-"
refused 'a relative path' 'a path that this script did not make' relative
refused 'a path that climbs out of a target' 'a path that this script did not make' "$HW_CARGO_POOL/target-mutants-77-abcdef/../../other"
refused 'a target of the issue that already holds files' 'a path that this script did not make' "$HW_CARGO_POOL/target-mutants-77-abcdef"
refused 'a target that does not exist' 'a path that this script did not make' "$HW_CARGO_POOL/target-mutants-77-absent"
same '  and the files in it are still there' kept "$(cat "$HW_CARGO_POOL/target-mutants-77-abcdef/kept")"
# The path is read again before the delete, because a build ran in between.
mkdir -p "$scratch/pool3"
echo kept > "$scratch/other/kept"
: > "$scratch/rm.log"
mkdir -p "$scratch/bin-rm"
cp "$scratch/bin/rm" "$scratch/bin-rm/rm"
out=$(PATH="$scratch/bin-rm:$PATH"; export PATH; CAUGHT=1 SWAP="$scratch/other" HW_CARGO_POOL="$scratch/pool3" run 77 2>&1); status=$?
same 'a target that became a link in the run is left, and the block says so' \
    "0|MUTANTS: none survived of 1 tried|LEFT: $scratch/pool3/target-mutants-77-X, a path that this script did not make|" \
    "$status|$(first "$out")|$(printf '%s\n' "$out" | grep '^LEFT:' | sed 's/[A-Za-z0-9]\{6\},/X,/')|$(cat "$scratch/rm.log")"
same '  and what it points at is still there' kept "$(cat "$scratch/other/kept")"

printf '\n# the tree is held: no run over an uncommitted change, and a mutant left behind is removed\n'
out=$(MISSED=1 CAUGHT=1 FAKE_STATUS=2 LEAVE=1 run 77 2>&1)
same 'a run that left a mutant in the tree says it restored engine/' 1 "$(printf '%s\n' "$out" | grep -c '^RESTORED: the run left a mutant in the tree, and engine/ is back at HEAD$')"
same '  and the tree is clean again' '' "$(git -C "$HW_MUTANTS_TREE" status --porcelain)"
same '  and the count still stands on the first line' 'MUTANTS: 1 survived of 2 tried' "$(first "$out")"
out=$(CAUGHT=3 run 77 2>&1)
same 'a run that left the tree clean prints no RESTORED line' 0 "$(printf '%s\n' "$out" | grep -c '^RESTORED')"
echo 'my own edit' >> "$HW_MUTANTS_TREE/engine/crates/check/src/scope.rs"
out=$(CAUGHT=3 run 77 2>&1); status=$?
same 'an uncommitted change under engine/: not run, exit 0, and no tool run' "0|0" "$status|$(grep -c . "$LOG")"
same '  and the line says to commit first' 1 "$(first "$out" | grep -c '^MUTANTS: not run, engine/ has an uncommitted change')"
same '  and the change is still there' 1 "$(grep -c 'my own edit' "$HW_MUTANTS_TREE/engine/crates/check/src/scope.rs")"
git -C "$HW_MUTANTS_TREE" checkout -q -- engine

printf '\n# refusals, each with exit 2\n'
run >/dev/null 2>&1; same 'no argument is a usage error' 2 "$?"
run seventy >/dev/null 2>&1; same 'an issue that is not a number is refused' 2 "$?"
HW_MUTANTS_CAP=soon run 77 >/dev/null 2>&1; same 'a cap that is not a number is refused' 2 "$?"

printf '\n%s passed, %s failed\n' "$passed" "$failed"
[ "$failed" -eq 0 ]
