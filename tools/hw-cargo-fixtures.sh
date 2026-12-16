#!/bin/sh
# What holds `tools/hw-cargo`'s copy-back root.
#
# The script picks one worktree to copy the built binary into. #856 is what
# happens when it picks by asking `git rev-parse --show-toplevel` about the
# caller's ambient cwd: a session pinned to, or drifted into, a worktree other
# than the one its own `--manifest-path` names gets the binary copied into the
# wrong one, silently overwriting whatever sat there. The fix reads the root
# from `--manifest-path` itself, the same project cargo already builds
# regardless of cwd, and falls back to cwd only when no manifest path is
# given.
#
# Run it from anywhere:
#     sh tools/hw-cargo-fixtures.sh
#
# It needs no toolchain: `cargo` on `PATH` is a fake for the length of this
# suite, a shell script that plants an empty executable at
# `$CARGO_TARGET_DIR/<profile>/headwater` and does nothing else. The cases
# below hold where the tool copies that file, which slot and lock it takes,
# and that a process the build leaves behind does not keep the lock. What
# building produces is `tools/hw-cargo-link-fixtures.sh`'s, which compiles.
#
# The last cases hold the prune (#2430): under `HW_CARGO_PRUNE_BELOW` G free
# the tool removes stale lock files, orphan `.root` files and the build
# products of idle slots, each under that slot's lock, before it builds; above
# the threshold it removes nothing; `--trim` sweeps without building; and a
# reserved lock file unlinked while a caller waits on it leaves the caller
# holding a lock on the file at the path, not on the unlinked one. `df` is a
# fake there too, so no case reads the real volume. Every other case sets
# `HW_CARGO_PRUNE_BELOW=0`, which turns the prune off.
#
# Every worktree is a real `git init` under `mktemp -d`, and nothing inside
# this checkout is written.

set -u

root=$(cd "$(dirname "$0")/.." && pwd)
tool="$root/tools/hw-cargo"

if [ ! -f "$tool" ]; then
    echo "no script at \`tools/hw-cargo\`." >&2
    exit 1
fi

scratch=$(mktemp -d) || exit 1
trap 'rm -rf "$scratch"' EXIT HUP INT TERM

fakebin="$scratch/fakebin"
mkdir -p "$fakebin"
cat >"$fakebin/cargo" <<'EOF'
#!/bin/sh
profile=debug
prev=
for arg in "$@"; do
    case "$prev" in --profile) profile=$arg ;; esac
    case "$arg" in --release) profile=release ;; esac
    prev=$arg
done
case "$profile" in dev | test) profile=debug ;; esac
mkdir -p "$CARGO_TARGET_DIR/$profile"
: >"$CARGO_TARGET_DIR/$profile/headwater"
chmod +x "$CARGO_TARGET_DIR/$profile/headwater"
if [ -n "${FAKE_CARGO_MARK:-}" ]; then : >"$FAKE_CARGO_MARK"; fi
if [ -n "${FAKE_CARGO_SLEEP:-}" ]; then sleep "$FAKE_CARGO_SLEEP"; fi
EOF
chmod +x "$fakebin/cargo"

# The prune reads the pool's free space with `df -P -k`. This fake prints 10G
# free while the path in FAKE_DF_GONE exists and FAKE_DF_K KiB otherwise, so a
# case can make one removal the one that lifts the volume over the threshold.
dfbin="$scratch/dfbin"
mkdir -p "$dfbin"
cat >"$dfbin/df" <<'EOF'
#!/bin/sh
avail=${FAKE_DF_K:-104857600}
if [ -n "${FAKE_DF_GONE:-}" ] && [ -e "$FAKE_DF_GONE" ]; then avail=10485760; fi
echo "Filesystem     1024-blocks      Used Available Capacity Mounted on"
echo "/dev/fake      300000000  1000 $avail 50% /mnt/fake"
EOF
chmod +x "$dfbin/df"

# The prune is off for every case that is not about it.
HW_CARGO_PRUNE_BELOW=0
export HW_CARGO_PRUNE_BELOW

pool="$scratch/pool"

worktree_a="$scratch/a"
worktree_b="$scratch/b"
mkdir -p "$worktree_a/engine" "$worktree_b/engine"
git init -q "$worktree_a"
git init -q "$worktree_b"
: >"$worktree_a/engine/Cargo.toml"
: >"$worktree_b/engine/Cargo.toml"

passed=0
failed=0

# report NAME PATH-THAT-SHOULD-EXIST PATH-THAT-SHOULD-NOT
report() {
    name=$1
    want=$2
    unwant=$3
    if [ -x "$want" ] && [ ! -e "$unwant" ]; then
        passed=$((passed + 1))
        echo "  ok    $name"
    else
        failed=$((failed + 1))
        echo "  FAIL  $name"
    fi
}

echo "no --manifest-path: falls back to the ambient cwd"
rm -rf "$worktree_a/engine/target" "$worktree_b/engine/target"
(
    cd "$worktree_b" || exit 1
    PATH="$fakebin:$PATH" HW_CARGO_POOL="$pool" sh "$tool" build --profile dev-release -p headwater-cli --locked
) >"$scratch/out" 2>"$scratch/err"
report "cwd b, no manifest path, lands in b" \
    "$worktree_b/engine/target/dev-release/headwater" \
    "$worktree_a/engine/target/dev-release/headwater"

echo "--manifest-path names worktree a while cwd is worktree b"
rm -rf "$worktree_a/engine/target" "$worktree_b/engine/target"
(
    cd "$worktree_b" || exit 1
    PATH="$fakebin:$PATH" HW_CARGO_POOL="$pool" sh "$tool" build --profile dev-release -p headwater-cli \
        --manifest-path "$worktree_a/engine/Cargo.toml" --locked
) >"$scratch/out" 2>"$scratch/err"
report "cwd b, manifest path a, lands only in a" \
    "$worktree_a/engine/target/dev-release/headwater" \
    "$worktree_b/engine/target/dev-release/headwater"

echo "HW_CARGO_SLOT reserves a target dir outside the numbered pool"
rm -rf "$worktree_b/engine/target" "$pool"
(
    cd "$worktree_b" || exit 1
    PATH="$fakebin:$PATH" HW_CARGO_POOL="$pool" HW_CARGO_SLOT=integrate sh "$tool" build --profile dev-release -p headwater-cli --locked
) >"$scratch/out" 2>"$scratch/err"
report "a reserved slot writes its own named target dir" \
    "$pool/target-integrate/dev-release/headwater" \
    "$pool/target-1/dev-release/headwater"

echo "a reserved slot never takes a numbered slot's lock"
if [ -e "$pool/slot.1.lock" ]; then
    failed=$((failed + 1))
    echo "  FAIL  a reserved-slot build left slot.1.lock behind"
else
    passed=$((passed + 1))
    echo "  ok    no numbered slot lock was touched"
fi

echo "a slot another worktree built in last makes this tree's workspace crates rebuild"
# Cargo gives a workspace crate one metadata hash in every checkout, so a
# unit a second worktree compiled more recently reads as fresh in the first.
# The tool marks the building tree's crate sources newer than anything in a
# slot it did not build in last; here the fake cargo builds nothing, so the
# source's modification time is what is held.
rm -rf "$pool"
mkdir -p "$worktree_a/engine/crates/verbs/src" "$worktree_b/engine/crates/verbs/src"
: >"$worktree_a/engine/crates/verbs/src/lib.rs"
: >"$worktree_b/engine/crates/verbs/src/lib.rs"
build_in() {
    PATH="$fakebin:$PATH" HW_CARGO_POOL="$pool" HW_CARGO_SLOT=shared sh "$tool" build --profile dev-release -p headwater-cli \
        --manifest-path "$1/engine/Cargo.toml" --locked >"$scratch/out" 2>"$scratch/err"
}
is_old() { [ "$(find "$1" -newer "$scratch/stamp" | wc -l)" -eq 0 ]; }
touch -t 202001010000 "$scratch/stamp"
build_in "$worktree_a"
touch -t 202001010000 "$worktree_b/engine/crates/verbs/src/lib.rs"
build_in "$worktree_b"
if ! is_old "$worktree_b/engine/crates/verbs/src/lib.rs" && grep -q 'every workspace crate rebuilds from this tree' "$scratch/err"; then
    passed=$((passed + 1))
    echo "  ok    b, after a, has its crate sources marked newer, and says so"
else
    failed=$((failed + 1))
    echo "  FAIL  b, after a, was not made to rebuild its workspace crates"
fi
touch -t 202001010000 "$worktree_b/engine/crates/verbs/src/lib.rs"
build_in "$worktree_b"
if is_old "$worktree_b/engine/crates/verbs/src/lib.rs"; then
    passed=$((passed + 1))
    echo "  ok    b, building in the slot it built in last, is left incremental"
else
    failed=$((failed + 1))
    echo "  FAIL  b rebuilding in its own slot had its sources touched again"
fi

echo "a daemon the build starts does not keep the slot"
# A rustc wrapper such as sccache starts a server from inside the build, and
# the server inherits every open descriptor and outlives the build. The slot's
# lock is descriptor 9 of the tool's shell, so the tool runs cargo with that
# descriptor closed. The fake cargo here stands in for the wrapper: it starts
# a background `sleep` that inherits whatever cargo was handed, and exits.
if command -v flock >/dev/null 2>&1; then
    daemonbin="$scratch/daemonbin"
    mkdir -p "$daemonbin"
    cat >"$daemonbin/cargo" <<EOF
#!/bin/sh
sleep 30 &
echo \$! >"$scratch/daemon.pid"
EOF
    chmod +x "$daemonbin/cargo"
    rm -rf "$pool" "$scratch/daemon.pid"
    (
        cd "$worktree_b" || exit 1
        PATH="$daemonbin:$PATH" HW_CARGO_POOL="$pool" HW_CARGO_SLOTS=1 sh "$tool" build --profile dev-release -p headwater-cli --locked
    ) >"$scratch/out" 2>"$scratch/err"
    # A free lock proves nothing unless the tool took it and the daemon it
    # would have leaked to is still alive when the lock is probed.
    daemon=$(cat "$scratch/daemon.pid" 2>/dev/null || true)
    if [ ! -e "$pool/slot.1.lock" ]; then
        failed=$((failed + 1))
        echo "  FAIL  the tool never opened slot 1's lock, so the probe below would prove nothing"
    elif [ -z "$daemon" ] || ! kill -0 "$daemon" 2>/dev/null; then
        failed=$((failed + 1))
        echo "  FAIL  the fake cargo's daemon is not running, so the tool never ran cargo or the daemon died"
    elif (flock -n 9) 9>>"$pool/slot.1.lock"; then
        passed=$((passed + 1))
        echo "  ok    slot 1 is free once the tool returns, with its daemon still running"
    else
        failed=$((failed + 1))
        echo "  FAIL  a process the build started still holds slot 1's lock"
    fi
    [ -n "$daemon" ] && kill "$daemon" 2>/dev/null
else
    failed=$((failed + 1))
    echo "  FAIL  no flock on this host, so the lock this case holds is never taken; unrun"
fi

echo "with every slot busy, the tool takes whichever slot frees first"
# A caller that found no free slot used to queue on slot 1 alone, so a free
# slot 2 or 3 sat idle while it waited (HW-OBL-0211). Three holders take the
# three slots, and the one on slot 2 is stopped first. Each holder is `flock -o`
# so the lock dies with the holder and not with its `sleep`. The tool must
# report slot 2 and return while slots 1 and 3 are still held.
if command -v flock >/dev/null 2>&1 && command -v timeout >/dev/null 2>&1; then
    rm -rf "$pool"
    mkdir -p "$pool"
    holders=
    for n in 1 2 3; do
        flock -o "$pool/slot.$n.lock" sleep 60 &
        eval "holder_$n=\$!"
        holders="$holders $!"
    done
    sleep 1
    (
        cd "$worktree_b" || exit 1
        PATH="$fakebin:$PATH" HW_CARGO_POOL="$pool" HW_CARGO_SLOTS=3 timeout 20 sh "$tool" build --profile dev-release -p headwater-cli --locked
    ) >"$scratch/out" 2>"$scratch/err" &
    waiter=$!
    sleep 2
    # shellcheck disable=SC2154 # set by the eval above
    kill "$holder_2" 2>/dev/null
    wait "$waiter"
    status=$?
    if [ "$status" -eq 0 ] && grep -q 'hw-cargo: slot 2,' "$scratch/err"; then
        passed=$((passed + 1))
        echo "  ok    slot 2 freed first, and the tool took slot 2 while 1 and 3 were held"
    else
        failed=$((failed + 1))
        echo "  FAIL  the tool did not take slot 2 when it freed first (exit $status): $(tr '\n' ' ' <"$scratch/err")"
    fi
    for pid in $holders; do kill "$pid" 2>/dev/null; done
    wait 2>/dev/null
else
    failed=$((failed + 1))
    echo "  FAIL  no flock or timeout on this host, so the slot wait is never exercised; unrun"
fi

# expect NAME COMMAND...: one assertion, passed when COMMAND exits 0.
expect() {
    name=$1
    shift
    if "$@"; then
        passed=$((passed + 1))
        echo "  ok    $name"
    else
        failed=$((failed + 1))
        echo "  FAIL  $name"
    fi
}
absent() { [ ! -e "$1" ]; }

echo "under the prune threshold, the tool prunes an idle slot under its lock, keeps a held one, and then builds"
# The pool holds a busy numbered slot 1, an idle numbered slot 2 whose debug
# products are what bring the volume back over the threshold, a stale lock
# with no target, a held lock with no target, and a .root with no target. The
# caller takes a reserved slot, so it holds none of the numbered ones.
if command -v flock >/dev/null 2>&1; then
    rm -rf "$pool" "$worktree_b/engine/target"
    mkdir -p "$pool/target-1/debug/incremental" "$pool/target-1/debug/deps" \
        "$pool/target-2/debug/incremental" "$pool/target-2/debug/deps" "$pool/target-2/dev-release"
    : >"$pool/target-1/debug/incremental/x"
    : >"$pool/target-1/debug/deps/y"
    : >"$pool/target-2/debug/incremental/x"
    : >"$pool/target-2/debug/deps/y"
    : >"$pool/target-2/dev-release/z"
    : >"$pool/slot.2.lock"
    : >"$pool/slot.3.lock"
    : >"$pool/slot.verify-99.lock"
    : >"$pool/target-release.root"
    : >"$pool/target-3.root"
    flock -o "$pool/slot.1.lock" sleep 60 &
    holder_1=$!
    flock -o "$pool/slot.verify-98.lock" sleep 60 &
    holder_98=$!
    sleep 1
    (
        cd "$worktree_b" || exit 1
        PATH="$dfbin:$fakebin:$PATH" HW_CARGO_POOL="$pool" HW_CARGO_SLOTS=3 HW_CARGO_SLOT=verify-5 \
            HW_CARGO_PRUNE_BELOW=60 FAKE_DF_GONE="$pool/target-2/debug" \
            sh "$tool" build --profile dev-release -p headwater-cli --locked
    ) >"$scratch/out" 2>"$scratch/err"
    status=$?
    expect "exit 0, and the built binary is copied back" \
        test "$status" -eq 0 -a -x "$worktree_b/engine/target/dev-release/headwater"
    expect "the idle slot's debug products are gone" absent "$pool/target-2/debug"
    expect "the idle slot's dev-release products stay" test -e "$pool/target-2/dev-release/z"
    expect "the held slot's products stay" \
        test -e "$pool/target-1/debug/incremental/x" -a -e "$pool/target-1/debug/deps/y"
    expect "a lock file with no target is removed" absent "$pool/slot.verify-99.lock"
    expect "a .root with no target is removed" absent "$pool/target-release.root"
    expect "a numbered slot's .root with no target is removed" absent "$pool/target-3.root"
    expect "a held lock file stays" test -e "$pool/slot.verify-98.lock"
    expect "the numbered lock files stay" \
        test -e "$pool/slot.1.lock" -a -e "$pool/slot.2.lock" -a -e "$pool/slot.3.lock"
    if [ "$failed" -gt 0 ]; then sed 's/^/        /' "$scratch/err"; fi
    kill "$holder_1" "$holder_98" 2>/dev/null
    wait 2>/dev/null
else
    failed=$((failed + 1))
    echo "  FAIL  no flock on this host, so the prune never runs; unrun"
fi

echo "an idle reserved target goes whole, a recent one stays, and the prune stops once the volume is back"
# target-verify-77 has not changed in three hours, so it is idle; its removal
# lifts the volume over the threshold. target-verify-78 changed a moment ago,
# as a verifier between two calls leaves it, and slot 2's debug products are
# never reached, because the prune stops after the step that was enough.
if command -v flock >/dev/null 2>&1; then
    rm -rf "$pool" "$worktree_b/engine/target"
    mkdir -p "$pool/target-verify-77/debug/deps" "$pool/target-verify-78/debug/deps" "$pool/target-2/debug/deps"
    : >"$pool/target-verify-77/debug/deps/y"
    : >"$pool/target-verify-77.root"
    : >"$pool/slot.verify-77.lock"
    : >"$pool/target-verify-78/debug/deps/y"
    : >"$pool/target-2/debug/deps/y"
    touch -d '3 hours ago' "$pool/target-verify-77" "$pool/target-verify-77/debug" \
        "$pool/target-verify-77/debug/deps" "$pool/target-verify-77/debug/deps/y"
    (
        cd "$worktree_b" || exit 1
        PATH="$dfbin:$fakebin:$PATH" HW_CARGO_POOL="$pool" HW_CARGO_SLOTS=3 HW_CARGO_SLOT=verify-5 \
            HW_CARGO_PRUNE_BELOW=60 FAKE_DF_GONE="$pool/target-verify-77" \
            sh "$tool" build --profile dev-release -p headwater-cli --locked
    ) >"$scratch/out" 2>"$scratch/err"
    status=$?
    expect "exit 0" test "$status" -eq 0
    expect "the idle reserved target, its .root and its lock are gone" \
        sh -c '[ ! -e "$1/target-verify-77" ] && [ ! -e "$1/target-verify-77.root" ] && [ ! -e "$1/slot.verify-77.lock" ]' sh "$pool"
    expect "the recent reserved target stays" test -e "$pool/target-verify-78/debug/deps/y"
    expect "the prune stopped before the numbered slot's debug" test -e "$pool/target-2/debug/deps/y"
else
    failed=$((failed + 1))
    echo "  FAIL  no flock on this host; unrun"
fi

echo "a reserved target that changed a moment ago stays, even when the volume stays under the threshold"
# A verifier is free between two of its tools/hw-cargo calls, so its lock
# alone does not say that it is done. Its target is the only candidate here,
# and the volume stays at 10G while it exists, so only the age test keeps it.
if command -v flock >/dev/null 2>&1; then
    rm -rf "$pool" "$worktree_b/engine/target"
    mkdir -p "$pool/target-verify-78/debug/deps"
    : >"$pool/target-verify-78/debug/deps/y"
    (
        cd "$worktree_b" || exit 1
        PATH="$dfbin:$fakebin:$PATH" HW_CARGO_POOL="$pool" HW_CARGO_SLOTS=3 HW_CARGO_SLOT=verify-5 \
            HW_CARGO_PRUNE_BELOW=60 FAKE_DF_GONE="$pool/target-verify-78" \
            sh "$tool" build --profile dev-release -p headwater-cli --locked
    ) >"$scratch/out" 2>"$scratch/err"
    status=$?
    expect "exit 0, though the volume is still under the threshold" test "$status" -eq 0
    expect "the recent reserved target stays" test -e "$pool/target-verify-78/debug/deps/y"
else
    failed=$((failed + 1))
    echo "  FAIL  no flock on this host; unrun"
fi

echo "when removing incremental brings the volume to exactly the threshold, the debug products stay"
if command -v flock >/dev/null 2>&1; then
    rm -rf "$pool" "$worktree_b/engine/target"
    mkdir -p "$pool/target-2/debug/incremental" "$pool/target-2/debug/deps"
    : >"$pool/target-2/debug/incremental/x"
    : >"$pool/target-2/debug/deps/y"
    (
        cd "$worktree_b" || exit 1
        PATH="$dfbin:$fakebin:$PATH" HW_CARGO_POOL="$pool" HW_CARGO_SLOTS=3 HW_CARGO_SLOT=verify-5 \
            HW_CARGO_PRUNE_BELOW=60 FAKE_DF_K=62914560 FAKE_DF_GONE="$pool/target-2/debug/incremental" \
            sh "$tool" build --profile dev-release -p headwater-cli --locked
    ) >"$scratch/out" 2>"$scratch/err"
    status=$?
    expect "exit 0" test "$status" -eq 0
    expect "the idle slot's incremental is gone" absent "$pool/target-2/debug/incremental"
    expect "and its deps stay" test -e "$pool/target-2/debug/deps/y"
else
    failed=$((failed + 1))
    echo "  FAIL  no flock on this host; unrun"
fi

echo "at exactly the prune threshold, the tool removes nothing and still builds"
if command -v flock >/dev/null 2>&1; then
    rm -rf "$pool" "$worktree_b/engine/target"
    mkdir -p "$pool/target-2/debug/incremental"
    : >"$pool/target-2/debug/incremental/x"
    : >"$pool/slot.verify-99.lock"
    : >"$pool/target-release.root"
    (
        cd "$worktree_b" || exit 1
        PATH="$dfbin:$fakebin:$PATH" HW_CARGO_POOL="$pool" HW_CARGO_SLOT=verify-5 \
            HW_CARGO_PRUNE_BELOW=60 FAKE_DF_K=62914560 \
            sh "$tool" build --profile dev-release -p headwater-cli --locked
    ) >"$scratch/out" 2>"$scratch/err"
    status=$?
    expect "exit 0, and the built binary is copied back" \
        test "$status" -eq 0 -a -x "$worktree_b/engine/target/dev-release/headwater"
    expect "nothing is removed" test -e "$pool/target-2/debug/incremental/x" \
        -a -e "$pool/slot.verify-99.lock" -a -e "$pool/target-release.root"
else
    failed=$((failed + 1))
    echo "  FAIL  no flock on this host; unrun"
fi

echo "the numbered slots' debug products go largest first"
# Slot 3's debug is the larger, and its removal is what lifts the volume, so
# slot 2's smaller debug is never reached. Smallest first would take both.
if command -v flock >/dev/null 2>&1; then
    rm -rf "$pool" "$worktree_b/engine/target"
    mkdir -p "$pool/target-2/debug/deps" "$pool/target-3/debug/deps"
    : >"$pool/target-2/debug/deps/y"
    dd if=/dev/zero of="$pool/target-3/debug/deps/big" bs=1024 count=512 2>/dev/null
    (
        cd "$worktree_b" || exit 1
        PATH="$dfbin:$fakebin:$PATH" HW_CARGO_POOL="$pool" HW_CARGO_SLOTS=3 HW_CARGO_SLOT=verify-5 \
            HW_CARGO_PRUNE_BELOW=60 FAKE_DF_GONE="$pool/target-3/debug" \
            sh "$tool" build --profile dev-release -p headwater-cli --locked
    ) >"$scratch/out" 2>"$scratch/err"
    status=$?
    expect "exit 0" test "$status" -eq 0
    expect "the larger debug is gone" absent "$pool/target-3/debug"
    expect "and the smaller one stays" test -e "$pool/target-2/debug/deps/y"
else
    failed=$((failed + 1))
    echo "  FAIL  no flock on this host; unrun"
fi

echo "a lock file the tool cannot open is skipped, and the build still runs"
# A directory stands where a lock file would be, which no user can open for
# writing, root included. The prune must skip it, not end the build.
if command -v flock >/dev/null 2>&1; then
    rm -rf "$pool" "$worktree_b/engine/target"
    mkdir -p "$pool/slot.zed.lock"
    : >"$pool/slot.verify-99.lock"
    (
        cd "$worktree_b" || exit 1
        PATH="$dfbin:$fakebin:$PATH" HW_CARGO_POOL="$pool" HW_CARGO_SLOT=verify-5 \
            HW_CARGO_PRUNE_BELOW=60 FAKE_DF_K=10485760 \
            sh "$tool" build --profile dev-release -p headwater-cli --locked
    ) >"$scratch/out" 2>"$scratch/err"
    status=$?
    expect "exit 0, and the built binary is copied back" \
        test "$status" -eq 0 -a -x "$worktree_b/engine/target/dev-release/headwater"
    expect "the other stale lock is still removed" absent "$pool/slot.verify-99.lock"
else
    failed=$((failed + 1))
    echo "  FAIL  no flock on this host; unrun"
fi

echo "--trim sweeps the stale locks, keeps the numbered and the held ones, and runs no cargo"
if command -v flock >/dev/null 2>&1; then
    rm -rf "$pool" "$scratch/cargo-ran"
    mkdir -p "$pool/target-2/debug/incremental"
    : >"$pool/target-2/debug/incremental/x"
    : >"$pool/slot.1.lock"
    : >"$pool/slot.2.lock"
    : >"$pool/slot.3.lock"
    : >"$pool/slot.verify-99.lock"
    flock -o "$pool/slot.maintainer.lock" sleep 60 &
    holder_m=$!
    sleep 1
    (
        cd "$worktree_b" || exit 1
        PATH="$dfbin:$fakebin:$PATH" HW_CARGO_POOL="$pool" HW_CARGO_SLOTS=3 \
            HW_CARGO_PRUNE_BELOW=60 FAKE_DF_K=104857600 FAKE_CARGO_MARK="$scratch/cargo-ran" \
            sh "$tool" --trim
    ) >"$scratch/out" 2>"$scratch/err"
    status=$?
    expect "exit 0" test "$status" -eq 0
    expect "the stale lock is removed" absent "$pool/slot.verify-99.lock"
    expect "the numbered locks stay" \
        test -e "$pool/slot.1.lock" -a -e "$pool/slot.2.lock" -a -e "$pool/slot.3.lock"
    expect "the held reserved lock stays" test -e "$pool/slot.maintainer.lock"
    expect "no cargo ran" absent "$scratch/cargo-ran"
    expect "over the threshold, --trim leaves build products alone" test -e "$pool/target-2/debug/incremental/x"
    kill "$holder_m" 2>/dev/null
    wait 2>/dev/null
else
    failed=$((failed + 1))
    echo "  FAIL  no flock on this host; unrun"
fi

echo "a reserved lock file unlinked while a caller waits leaves the caller holding the file at the path"
# A holder keeps the reserved lock, so the caller opens the file and waits.
# The file is then unlinked, as the prune unlinks a stale lock, and the holder
# exits. Without the inode check the caller locks the unlinked file, the path
# is gone, and a second caller would take a lock of its own on a new file.
if command -v flock >/dev/null 2>&1 && [ -d /proc/$$/fd ]; then
    rm -rf "$pool"
    mkdir -p "$pool"
    flock -o "$pool/slot.shared.lock" sleep 60 &
    holder_s=$!
    sleep 1
    (
        cd "$worktree_b" || exit 1
        PATH="$fakebin:$PATH" HW_CARGO_POOL="$pool" HW_CARGO_SLOT=shared FAKE_CARGO_SLEEP=4 \
            sh "$tool" build --profile dev-release -p headwater-cli --locked
    ) >"$scratch/out" 2>"$scratch/err" &
    caller=$!
    sleep 1
    rm -f "$pool/slot.shared.lock"
    kill "$holder_s" 2>/dev/null
    sleep 2
    expect "the lock file is at its path" test -e "$pool/slot.shared.lock"
    expect "and the caller holds it" sh -c '! flock -n "$1" true' sh "$pool/slot.shared.lock"
    wait "$caller"
    expect "the caller exits 0" test "$?" -eq 0
    wait 2>/dev/null
else
    failed=$((failed + 1))
    echo "  FAIL  no flock or no /proc on this host, so the inode check is never exercised; unrun"
fi

echo "$passed passed; $failed failed"
[ "$failed" -eq 0 ]
