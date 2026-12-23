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
unset HW_CARGO_POOL_RESERVED HW_CARGO_RESERVED_SLOTS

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
mkdir -p "$out/mutants.out" "$at/target-$HW_CARGO_SLOT"
: > "$at/target-$HW_CARGO_SLOT.root"
: > "$at/slot.$HW_CARGO_SLOT.lock"
lines() { i=0; while [ "$i" -lt "$1" ]; do i=$((i + 1)); printf 'engine/crates/check/src/scope.rs:%s:9: replace == with != in holds\n' "$i"; done; }
lines "${MISSED:-0}" > "$out/mutants.out/missed.txt"
lines "${CAUGHT:-0}" > "$out/mutants.out/caught.txt"
lines "${UNVIABLE:-0}" > "$out/mutants.out/unviable.txt"
lines "${TIMEOUT:-0}" > "$out/mutants.out/timeout.txt"
[ "${LEAVE:-0}" = 1 ] && echo mutant >> "$HW_MUTANTS_TREE/engine/crates/check/src/scope.rs"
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

printf '# survivors are counted against everything tried, named, and never a failed gate\n'
out=$(MISSED=2 CAUGHT=5 UNVIABLE=1 FAKE_STATUS=2 run 77 2>&1); status=$?
same 'two missed of eight: exit 0' 0 "$status"
same '  and the first line counts them' 'MUTANTS: 2 survived of 8 tried' "$(first "$out")"
same '  and each survivor is a line under it' 2 "$(printf '%s\n' "$out" | grep -c '^  engine/crates/check/src/scope.rs:[12]:9: replace')"
same '  and the last line names the logs of the issue' "LOGS: $scratch/job/tmp/issue-77/mutants" "$(printf '%s\n' "$out" | tail -n 1)"
same '  and the run took the slot of the issue, in place, and read the diff' 1 "$(grep -c "^mutants-77|mutants --manifest-path $scratch/tree/engine/Cargo.toml --in-place --in-diff $scratch/job/tmp/issue-77/mutants/change.diff" "$LOG")"
same '  and the slot'"'"'s target, root file and lock are gone' '' "$(ls "$HW_CARGO_POOL")"
out=$(CAUGHT=6 run 77 2>&1)
same 'none missed: the line says none survived' 'MUTANTS: none survived of 6 tried' "$(first "$out")"
out=$(MISSED=1 CAUGHT=1 TIMEOUT=1 FAKE_STATUS=3 run none 2>&1)
same 'a timed-out mutant is tried and is not a survivor, and `none` is the run-lessons build' \
    "MUTANTS: 1 survived of 3 tried|LOGS: $scratch/job/tmp/run-lessons/mutants" "$(first "$out")|$(printf '%s\n' "$out" | tail -n 1)"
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
# (#2638), and a run before the variable was set left its slot on the pool.
mkdir -p "$scratch/pool2/target-mutants-78" "$HW_CARGO_POOL/target-mutants-77"
: > "$HW_CARGO_POOL/target-mutants-77.root"
out=$(CAUGHT=6 HW_CARGO_POOL_RESERVED="$scratch/pool2" run 77 2>&1)
same 'with a second root named: the run is read as before' 'MUTANTS: none survived of 6 tried' "$(first "$out")"
same '  and the slot is gone from the second root, and another slot there stays' 'target-mutants-78' "$(ls "$scratch/pool2")"
same '  and what an earlier run left on the pool is gone' '' "$(ls "$HW_CARGO_POOL")"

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
