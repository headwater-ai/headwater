#!/bin/sh
# What holds `tools/run/verify-setup.sh`: it detaches the worktree at the
# branch's remote tip, names the head and the slot, refuses to build under
# the disk floor, refuses the main checkout, and `--clean` drops the slot.
# It trims the pool before it reads the floor, and `--clean` drops the
# slot's lock file too, but never a slot another process holds (#2430).
#
# Run it from anywhere:
#     sh tools/run/verify-setup-fixtures.sh
#
# It needs `git` and nothing else. A bare origin, a main checkout and a
# worktree of it live under a temporary directory, and a stub disk reader
# on `HW_DISK_FREE` answers whatever free space a case names. A stub trim on
# `HW_CARGO_TRIM` logs its call, so no case prunes a real pool.

set -u

# A host that turns the second root on exports `HW_CARGO_POOL_RESERVED` in the
# environment that starts a run, and may raise `HW_CARGO_RESERVED_SLOTS`
# (#2638). A suite that inherited either would build, prune and clean in that
# real root and read the host's cap as the default, so both are dropped here.
unset HW_CARGO_POOL_RESERVED HW_CARGO_RESERVED_SLOTS

root=$(cd "$(dirname "$0")/../.." && pwd)
tool="$root/tools/run/verify-setup.sh"

scratch=$(mktemp -d) || exit 1
trap 'rm -rf "$scratch"' EXIT HUP INT TERM

passed=0
failed=0
pass() { printf 'ok   %s\n' "$1"; passed=$((passed + 1)); }
fail() { printf 'FAIL %s\n  %s\n' "$1" "$2"; failed=$((failed + 1)); }
same() {
    if [ "$2" = "$3" ]; then pass "$1"; else fail "$1" "expected \`$2\`, got \`$3\`"; fi
}

# The stub disk reader prints the two lines the real one prints, with the
# free space FAKE_FREE names, and refuses under the floor as the real one does.
cat > "$scratch/disk-free.sh" <<'EOF'
#!/bin/sh
echo disk >> "$CALLS_LOG"
floor=''
[ "${1:-}" = --floor ] && floor=$2
echo "pool       /p  mount=/mnt/build  free=${FAKE_FREE}G"
echo "worktrees  /w  mount=/home  free=500G"
if [ -n "$floor" ] && [ "$FAKE_FREE" -lt "$floor" ]; then
    echo "disk-free: the pool's volume has ${FAKE_FREE}G free, under the floor of ${floor}G." >&2
    exit 1
fi
EOF
export HW_DISK_FREE="$scratch/disk-free.sh"
cat > "$scratch/trim.sh" <<'EOF'
#!/bin/sh
echo "trim $*" >> "$CALLS_LOG"
EOF
export HW_CARGO_TRIM="$scratch/trim.sh"
export CALLS_LOG="$scratch/calls.log"
export HW_CARGO_POOL="$scratch/pool"

git init -q --bare "$scratch/origin.git"
git -C "$scratch" clone -q "$scratch/origin.git" main 2>/dev/null
main="$scratch/main"
git -C "$main" -c user.name=t -c user.email=t@t commit -q --allow-empty -m first
git -C "$main" branch -q -M main
git -C "$main" push -q -u origin main 2>/dev/null
git -C "$main" worktree add -q "$scratch/wt" -b wt 2>/dev/null
wt="$scratch/wt"
# The branch under verify, pushed from another clone, so the worktree only
# has it after the fetch the tool makes.
git -C "$scratch" clone -q -b main "$scratch/origin.git" builder 2>/dev/null
git -C "$scratch/builder" switch -q -c issue-5
git -C "$scratch/builder" -c user.name=t -c user.email=t@t commit -q --allow-empty -m 'the build'
git -C "$scratch/builder" push -q origin issue-5 2>/dev/null
tip=$(git -C "$scratch/builder" rev-parse HEAD)

printf '# the setup detaches at the branch, names the head and the slot, and reads the disk\n'
out=$(cd "$wt" && FAKE_FREE=120 sh "$tool" 5 issue-5 2>&1); status=$?
same 'exit 0 with the pool above the floor' 0 "$status"
same '  and HEAD is the remote tip of the branch' "HEAD: $tip" "$(printf '%s\n' "$out" | grep '^HEAD:')"
same '  and the worktree is detached there' "$tip" "$(git -C "$wt" rev-parse HEAD)"
same '  and detached, not on a branch' '' "$(git -C "$wt" symbolic-ref --short -q HEAD)"
same '  and the slot is the issue'"'"'s' 'SLOT: HW_CARGO_SLOT=verify-5' "$(printf '%s\n' "$out" | grep '^SLOT:')"
same '  and the disk lines follow' 'pool       /p  mount=/mnt/build  free=120G' "$(printf '%s\n' "$out" | grep '^pool')"
same '  and no disk: line' 0 "$(printf '%s\n' "$out" | grep -c '^disk:')"

printf '\n# the setup trims the pool before it reads the floor\n'
: > "$CALLS_LOG"
out=$(cd "$wt" && FAKE_FREE=120 sh "$tool" 5 issue-5 2>&1); status=$?
same 'exit 0' 0 "$status"
same '  and the trim ran, then the disk reader' 'trim --trim disk' "$(tr '\n' ' ' < "$CALLS_LOG" | sed 's/ $//')"

printf '\n# under the floor: exit 1, and disk: is the first line\n'
out=$(cd "$wt" && FAKE_FREE=12 sh "$tool" 5 issue-5 2>&1); status=$?
same 'exit 1' 1 "$status"
same '  and the first line is the reading, for the FAIL block' "disk: the pool's volume has 12G free, under the floor of 40G." "$(printf '%s\n' "$out" | head -n 1)"
same '  and the head is still named, for the report' "HEAD: $tip" "$(printf '%s\n' "$out" | grep '^HEAD:')"
out=$(cd "$wt" && FAKE_FREE=12 HW_VERIFY_FLOOR=10 sh "$tool" 5 issue-5 2>&1); status=$?
same 'HW_VERIFY_FLOOR lowers the floor' 0 "$status"

printf '\n# the run-lessons verify has no issue, and its own slot\n'
out=$(cd "$wt" && FAKE_FREE=120 sh "$tool" none issue-5 2>&1); status=$?
same 'none is accepted' 0 "$status"
same '  and the slot is the lessons slot' 'SLOT: HW_CARGO_SLOT=verify-lessons' "$(printf '%s\n' "$out" | grep '^SLOT:')"

printf '\n# refusals, each with exit 2\n'
(cd "$main" && FAKE_FREE=120 sh "$tool" 5 issue-5) >/dev/null 2>"$scratch/err"; status=$?
same 'the main checkout is refused' 2 "$status"
same '  and says why' 1 "$(grep -c 'main checkout' "$scratch/err")"
same '  and the main checkout is still on main' main "$(git -C "$main" symbolic-ref --short -q HEAD)"
(cd "$wt" && FAKE_FREE=120 sh "$tool" 5 no-such-branch) >/dev/null 2>"$scratch/err"; status=$?
same 'a branch origin does not have is refused' 2 "$status"
same '  and says which' 1 "$(grep -c 'no `origin/no-such-branch`' "$scratch/err")"
(cd "$wt" && FAKE_FREE=120 sh "$tool" five issue-5) >/dev/null 2>&1; status=$?
same 'an issue that is not a number is refused' 2 "$status"
(cd "$wt" && FAKE_FREE=120 sh "$tool" 5 -- 2>/dev/null) >/dev/null 2>&1; status=$?
same 'a branch that opens with a dash is refused' 2 "$status"
(cd "$wt" && sh "$tool" 5) >/dev/null 2>&1; status=$?
same 'one argument is a usage error' 2 "$status"
(cd "$scratch" && FAKE_FREE=120 sh "$tool" 5 issue-5) >/dev/null 2>&1; status=$?
same 'outside a git tree is refused' 2 "$status"
# SSH to github.com can hang with no error, and the verifier then waits with
# no line that says so (#2443).
mkdir -p "$scratch/slow" "$scratch/bound"
printf '#!/bin/sh\n[ "$1" != fetch ] || exec sleep 20\nexec %s "$@"\n' "$(command -v git)" > "$scratch/slow/git"
printf '#!/bin/sh\nprintf "%%s\\n" "$1" > "%s"\nshift\nexec "$@"\n' "$scratch/bound/seen" > "$scratch/bound/timeout"
chmod +x "$scratch/slow/git" "$scratch/bound/timeout"
(cd "$wt" && PATH="$scratch/slow:$PATH" HW_FETCH_TIMEOUT=1 FAKE_FREE=120 sh "$tool" 5 issue-5) >/dev/null 2>"$scratch/err"; status=$?
same 'a fetch that hangs is stopped at its bound, and the line says so' \
    '2|verify-setup: git fetch origin stopped after 1 s with no answer.' "$status|$(cat "$scratch/err")"
(cd "$wt" && unset HW_FETCH_TIMEOUT && PATH="$scratch/bound:$PATH" FAKE_FREE=120 sh "$tool" 5 issue-5) >/dev/null 2>&1; status=$?
same '  and the bound is 120 seconds where the caller names none' '0 120' "$status $(cat "$scratch/bound/seen" 2>/dev/null)"
printf '#!/bin/sh\n[ "$1" != fetch ] || exit 128\nexec %s "$@"\n' "$(command -v git)" > "$scratch/slow/git"
(cd "$wt" && PATH="$scratch/slow:$PATH" FAKE_FREE=120 sh "$tool" 5 issue-5) >/dev/null 2>"$scratch/err"; status=$?
same '  and a fetch that fails at once is still a failed fetch' '2|verify-setup: git fetch origin failed.' "$status|$(cat "$scratch/err")"

# A host with no `timeout` fetches with no bound, and does not fail.
mkdir -p "$scratch/no-timeout"
for name in git sh dirname sed head; do ln -s "$(command -v "$name")" "$scratch/no-timeout/$name"; done
same 'the PATH of the next case holds no timeout' none "$(PATH="$scratch/no-timeout" command -v timeout || echo none)"
git -C "$scratch/builder" -c user.name=t -c user.email=t@t commit -q --allow-empty -m 'a later push'
git -C "$scratch/builder" push -q origin issue-5 2>/dev/null
tip=$(git -C "$scratch/builder" rev-parse HEAD)
(cd "$wt" && PATH="$scratch/no-timeout" FAKE_FREE=120 sh "$tool" 5 issue-5) >"$scratch/out" 2>/dev/null; status=$?
same '  and there the fetch still brings the later push' "0|HEAD: $tip" "$status|$(grep '^HEAD:' "$scratch/out")"

printf '\n# --clean drops the slot from the pool\n'
mkdir -p "$HW_CARGO_POOL/target-verify-5/dev-release" "$HW_CARGO_POOL/target-verify-7"
: > "$HW_CARGO_POOL/target-verify-5.root"
: > "$HW_CARGO_POOL/slot.verify-5.lock"
out=$(sh "$tool" --clean 5 2>&1); status=$?
same 'exit 0 and the CLEANED line' "0 CLEANED: $HW_CARGO_POOL/target-verify-5, its .root and its lock" "$status $out"
same '  and the slot and its .root are gone' '0' "$(ls -d "$HW_CARGO_POOL"/target-verify-5* 2>/dev/null | grep -c .)"
same '  and another slot is untouched' 1 "$(ls -d "$HW_CARGO_POOL/target-verify-7" 2>/dev/null | grep -c .)"
same '  and its lock file is gone' 0 "$(ls "$HW_CARGO_POOL"/slot.verify-5.lock 2>/dev/null | grep -c .)"
sh "$tool" --clean 5 >/dev/null 2>&1; status=$?
same 'a second clean of a slot that is gone is still exit 0' 0 "$status"
sh "$tool" --clean five >/dev/null 2>&1; status=$?
same 'a non-numeric issue is refused' 2 "$status"

printf '\n# --clean leaves a slot whose lock another process holds\n'
if command -v flock >/dev/null 2>&1; then
    mkdir -p "$HW_CARGO_POOL/target-verify-6/debug"
    : > "$HW_CARGO_POOL/target-verify-6.root"
    flock -o "$HW_CARGO_POOL/slot.verify-6.lock" sleep 30 &
    holder=$!
    sleep 1
    sh "$tool" --clean 6 > "$scratch/out" 2>&1; status=$?
    same 'exit 0' 0 "$status"
    same '  and says the slot is busy' 1 "$(grep -c 'busy' "$scratch/out")"
    same '  and the target, its .root and its lock stay' 3 "$(ls -d "$HW_CARGO_POOL/target-verify-6" "$HW_CARGO_POOL/target-verify-6.root" "$HW_CARGO_POOL/slot.verify-6.lock" 2>/dev/null | grep -c .)"
    kill "$holder" 2>/dev/null
    wait 2>/dev/null
else
    fail 'a held slot survives --clean' 'no flock on this host; unrun'
fi

printf '\n# --clean reaches a slot on the second root, and what an earlier verify left on the pool\n'
pool2="$scratch/pool2"
three() { ls -d "$1/target-$2" "$1/target-$2.root" "$1/slot.$2.lock" 2>/dev/null | grep -c .; }
plant() { mkdir -p "$1/target-$2/debug"; : > "$1/target-$2.root"; : > "$1/slot.$2.lock"; }
plant "$pool2" verify-8
plant "$pool2" verify-9
plant "$HW_CARGO_POOL" verify-8
out=$(HW_CARGO_POOL_RESERVED="$pool2" sh "$tool" --clean 8 2>&1); status=$?
same 'exit 0 and one CLEANED line for each root' \
    "0 CLEANED: $HW_CARGO_POOL/target-verify-8, its .root and its lock CLEANED: $pool2/target-verify-8, its .root and its lock" \
    "$status $(printf '%s' "$out" | tr '\n' ' ')"
same '  and the slot, its .root and its lock are gone from the second root' 0 "$(three "$pool2" verify-8)"
same '  and from the pool' 0 "$(three "$HW_CARGO_POOL" verify-8)"
same '  and another slot of the second root is untouched' 3 "$(three "$pool2" verify-9)"
plant "$pool2" verify-8
out=$(sh "$tool" --clean 8 2>&1); status=$?
same 'with no second root named, --clean prints one line' "0 CLEANED: $HW_CARGO_POOL/target-verify-8, its .root and its lock" "$status $out"
same '  and leaves the directory it was not given alone' 3 "$(three "$pool2" verify-8)"
out=$(HW_CARGO_POOL_RESERVED="$scratch/no-such-root" sh "$tool" --clean 8 2>&1); status=$?
same 'a second root that is not a directory is not read' "0 CLEANED: $HW_CARGO_POOL/target-verify-8, its .root and its lock" "$status $out"
same '  and is not created' 0 "$(ls -d "$scratch/no-such-root" 2>/dev/null | grep -c .)"
out=$(HW_CARGO_POOL_RESERVED="$HW_CARGO_POOL" sh "$tool" --clean 8 2>&1); status=$?
same 'a second root that is the pool is cleaned once' "0 CLEANED: $HW_CARGO_POOL/target-verify-8, its .root and its lock" "$status $out"
if command -v flock >/dev/null 2>&1; then
    plant "$HW_CARGO_POOL" verify-8
    flock -o "$pool2/slot.verify-8.lock" sleep 30 &
    holder=$!
    sleep 1
    HW_CARGO_POOL_RESERVED="$pool2" sh "$tool" --clean 8 > "$scratch/out" 2>&1; status=$?
    same 'a slot held on the second root: exit 0' 0 "$status"
    same '  and the busy line names the lock on the second root' 1 "$(grep -c "busy: another process holds $pool2/slot.verify-8.lock" "$scratch/out")"
    same '  and its three stay there' 3 "$(three "$pool2" verify-8)"
    same '  and the leftover on the pool is still removed' 0 "$(three "$HW_CARGO_POOL" verify-8)"
    kill "$holder" 2>/dev/null
    wait 2>/dev/null
    plant "$HW_CARGO_POOL" verify-8
    flock -o "$HW_CARGO_POOL/slot.verify-8.lock" sleep 30 &
    holder=$!
    sleep 1
    HW_CARGO_POOL_RESERVED="$pool2" sh "$tool" --clean 8 > "$scratch/out" 2>&1; status=$?
    same 'a slot held on the pool: its three stay' "0 3" "$status $(three "$HW_CARGO_POOL" verify-8)"
    same '  and the slot on the second root is still removed' 0 "$(three "$pool2" verify-8)"
    kill "$holder" 2>/dev/null
    wait 2>/dev/null
else
    fail 'a slot held on the second root survives --clean' 'no flock on this host; unrun'
fi

printf '\n%s passed, %s failed\n' "$passed" "$failed"
[ "$failed" -eq 0 ]
