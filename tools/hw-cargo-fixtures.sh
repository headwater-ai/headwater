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
# The cases after those hold #2638. A reserved slot takes its target, its
# `.root` and its lock from `HW_CARGO_POOL_RESERVED` when that names a
# directory, a numbered slot stays on the pool, and a name that is no
# directory is never created. The prune, `--trim`, `--status` and `--prune`
# read both roots, each against its own volume. `HW_CARGO_RESERVED_SLOTS`
# caps the reserved slots that build at once: a caller over the cap waits and
# says so once, a numbered slot is not counted, and neither a daemon nor a
# caller queued on its own slot keeps a token. And the tool exports
# `CARGO_PROFILE_TEST_DEBUG=false`, which the fake `cargo` writes to the file
# in `FAKE_CARGO_ENV`, unless the caller set a value of its own.
#
# The cases after those hold the memory cap of a test binary (#2722). The fake
# `cargo` runs the program in `FAKE_CARGO_TEST` through the runner it was
# handed, as the real one runs a test executable, and one program allocates
# without bound. That case needs a systemd user session that enforces
# `MemoryMax`, which the suite decides with a probe of its own, and it prints
# `skip` where there is none. The other cases put a stub `systemd-run` on
# `PATH`, so the arguments are held on every host. That the real `cargo` reads
# the variable is held by `tools/hw-cargo-link-fixtures.sh`.
#
# Every worktree is a real `git init` under `mktemp -d`, and nothing inside
# this checkout is written.

set -u

# A host that turns the second root on exports `HW_CARGO_POOL_RESERVED` in the
# environment that starts a run, and may raise `HW_CARGO_RESERVED_SLOTS`
# (#2638). A suite that inherited either would build, prune and clean in that
# real root and read the host's cap as the default, so both are dropped here.
unset HW_CARGO_POOL_RESERVED HW_CARGO_RESERVED_SLOTS
# A cap raised for the call that runs this suite, and a runner of the fake
# triple below, decide no case either (#2722).
unset HW_CARGO_TEST_MEMORY CARGO_TARGET_FAKE_V1_5_LINUX_GNU_RUNNER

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
if [ -n "${FAKE_CARGO_ENV:-}" ]; then
    {
        echo "debug=${CARGO_PROFILE_TEST_DEBUG-unset}"
        echo "split=${CARGO_PROFILE_TEST_SPLIT_DEBUGINFO-unset}"
        echo "runner=${CARGO_TARGET_FAKE_V1_5_LINUX_GNU_RUNNER-unset}"
    } >"$FAKE_CARGO_ENV"
fi
if [ -n "${FAKE_CARGO_TEST:-}" ]; then
    # shellcheck disable=SC2086
    ${CARGO_TARGET_FAKE_V1_5_LINUX_GNU_RUNNER:-} "$FAKE_CARGO_TEST" ${FAKE_CARGO_ARG:+"$FAKE_CARGO_ARG"}
    exit $?
fi
if [ -n "${FAKE_CARGO_SLEEP:-}" ]; then sleep "$FAKE_CARGO_SLEEP"; fi
EOF
chmod +x "$fakebin/cargo"
# The tool reads the host triple from `rustc -vV`. This one carries a `.`,
# which cargo turns into `_` in the name of the runner variable.
cat >"$fakebin/rustc" <<'EOF'
#!/bin/sh
echo "rustc 1.0.0 (fake)"
echo "host: fake-v1.5-linux-gnu"
EOF
chmod +x "$fakebin/rustc"

# The prune reads the pool's free space with `df -P -k`. This fake prints 10G
# free while the path in FAKE_DF_GONE exists and FAKE_DF_K KiB otherwise, so a
# case can make one removal the one that lifts the volume over the threshold.
# It answers by path for a second volume: asked about the directory in
# FAKE_DF_ROOT2, it reads FAKE_DF_K2 and FAKE_DF_GONE2 in place of those two,
# so one root can read under the threshold while the other reads over it.
dfbin="$scratch/dfbin"
mkdir -p "$dfbin"
cat >"$dfbin/df" <<'EOF'
#!/bin/sh
avail=${FAKE_DF_K:-104857600}
if [ -n "${FAKE_DF_GONE:-}" ] && [ -e "$FAKE_DF_GONE" ]; then avail=10485760; fi
for asked in "$@"; do :; done
if [ -n "${FAKE_DF_ROOT2:-}" ] && [ "$asked" = "$FAKE_DF_ROOT2" ]; then
    avail=${FAKE_DF_K2:-104857600}
    if [ -n "${FAKE_DF_GONE2:-}" ] && [ -e "$FAKE_DF_GONE2" ]; then avail=10485760; fi
fi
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

pool2="$scratch/pool2"

# reserved_build SLOT [VAR=value...]: one build in worktree b on the reserved
# slot SLOT, with the prune off unless a VAR says otherwise.
reserved_build() {
    reserved_slot=$1
    shift
    (
        cd "$worktree_b" || exit 1
        env PATH="$dfbin:$fakebin:$PATH" HW_CARGO_POOL="$pool" HW_CARGO_SLOT="$reserved_slot" "$@" \
            sh "$tool" build --profile dev-release -p headwater-cli --locked
    ) >"$scratch/out" 2>"$scratch/err"
}
# none_of ROOT NAME: ROOT holds no target, no .root and no lock of slot NAME.
none_of() { [ ! -e "$1/target-$2" ] && [ ! -e "$1/target-$2.root" ] && [ ! -e "$1/slot.$2.lock" ]; }
all_of() { [ -x "$1/target-$2/dev-release/headwater" ] && [ -e "$1/target-$2.root" ] && [ -e "$1/slot.$2.lock" ]; }

echo "with a second root named, a reserved slot builds there and a numbered slot stays on the pool"
# The decisive case of #2638: a reserved slot's writes leave the pool's disk
# when a second disk is named, and nothing else moves.
if command -v flock >/dev/null 2>&1; then
    rm -rf "$pool" "$pool2" "$worktree_b/engine/target"
    mkdir -p "$pool2"
    reserved_build verify-7 HW_CARGO_POOL_RESERVED="$pool2"
    status=$?
    expect "exit 0, and the built binary is copied back from the second root" \
        test "$status" -eq 0 -a -x "$worktree_b/engine/target/dev-release/headwater"
    expect "the reserved target, its .root and its lock are under the second root" all_of "$pool2" verify-7
    expect "and none of the three is under the pool" none_of "$pool" verify-7
    (
        cd "$worktree_b" || exit 1
        PATH="$fakebin:$PATH" HW_CARGO_POOL="$pool" HW_CARGO_POOL_RESERVED="$pool2" \
            sh "$tool" build --profile dev-release -p headwater-cli --locked
    ) >"$scratch/out" 2>"$scratch/err"
    expect "a numbered slot stays on the pool" all_of "$pool" 1
    expect "and leaves nothing under the second root" none_of "$pool2" 1
    rm -rf "$pool" "$pool2"
    mkdir -p "$pool2"
    reserved_build verify-7
    expect "with no second root named, the reserved target is under the pool, as before" all_of "$pool" verify-7
    expect "and the unnamed directory is left empty" test -z "$(ls -A "$pool2")"
    rm -rf "$pool"
    reserved_build verify-7 HW_CARGO_POOL_RESERVED="$pool"
    expect "a second root that is the pool changes no path" all_of "$pool" verify-7
    expect "and prints no line about a second root" sh -c '! grep -q -i "reserved" "$1"' sh "$scratch/err"
    PATH="$fakebin:$PATH" HW_CARGO_POOL="$pool" HW_CARGO_POOL_RESERVED="$pool/." \
        sh "$tool" --status >"$scratch/out" 2>"$scratch/err"
    expect "the pool under another spelling is still no second root" \
        sh -c '! grep -q "reserved pool" "$1"' sh "$scratch/err"
    rm -rf "$pool" "$pool2"
    mkdir -p "$pool2"
    reserved_build 1 HW_CARGO_POOL_RESERVED="$pool2" HW_CARGO_SLOTS=3
    expect "HW_CARGO_SLOT=1 is the numbered slot 1, on the pool" all_of "$pool" 1
    expect "and leaves nothing under the second root" none_of "$pool2" 1
    rm -rf "$pool" "$pool2"
    mkdir -p "$pool2"
    reserved_build 9 HW_CARGO_POOL_RESERVED="$pool2" HW_CARGO_SLOTS=3 HW_CARGO_RESERVED_SLOTS=1
    expect "HW_CARGO_SLOT=9 with 3 slots is a reserved slot, on the second root" all_of "$pool2" 9
    expect "and leaves nothing under the pool" none_of "$pool" 9
    expect "and it takes a token, as a numbered slot does not" test -e "$pool/reserved.1.token"
else
    failed=$((failed + 1))
    echo "  FAIL  no flock on this host; unrun"
fi

echo "a second root that is not a directory is never created, and the reserved slot stays on the pool"
# `mkdir -p` of a root on a disk that is not mounted makes the directory on
# the volume under the mount point, which is the volume the root was named to
# spare. So the tool creates no second root: the directory exists on its
# mounted volume, or the slot stays on the pool and one line says so.
rm -rf "$pool" "$pool2"
reserved_build verify-7 HW_CARGO_POOL_RESERVED="$pool2"
status=$?
expect "exit 0" test "$status" -eq 0
expect "the second root is not created" absent "$pool2"
expect "the reserved target is under the pool" all_of "$pool" verify-7
expect "one line names the root and says where the slot went" \
    test "$(grep -c "HW_CARGO_POOL_RESERVED names $pool2, which is not a directory" "$scratch/err")" -eq 1
: >"$pool2"
rm -rf "$pool"
reserved_build verify-7 HW_CARGO_POOL_RESERVED="$pool2"
expect "a file at the second root's path is not a root either" \
    test -f "$pool2" -a -x "$pool/target-verify-7/dev-release/headwater"
rm -f "$pool2"
mkdir -p "$pool2"
chmod 555 "$pool2"
if [ -w "$pool2" ]; then
    echo "  note  this user writes to a 0555 directory, so the unwritable root is unrun"
else
    rm -rf "$pool"
    reserved_build verify-7 HW_CARGO_POOL_RESERVED="$pool2"
    expect "a directory this user cannot write is not a root either, and the build still exits 0" \
        test "$?" -eq 0 -a -x "$pool/target-verify-7/dev-release/headwater"
fi
chmod 755 "$pool2"

echo "each root is pruned against the free space of its own volume"
# The second root's volume reads 10G until its idle reserved target is gone,
# and the pool's volume reads 100G throughout. So the second root is pruned
# and the pool is not, although the pool holds what a prune would take.
if command -v flock >/dev/null 2>&1; then
    rm -rf "$pool" "$pool2" "$worktree_b/engine/target"
    mkdir -p "$pool2/target-verify-77/debug/deps" "$pool/target-2/debug/incremental" "$pool/target-verify-66/debug"
    : >"$pool2/target-verify-77/debug/deps/y"
    : >"$pool2/target-verify-77.root"
    : >"$pool2/slot.verify-77.lock"
    : >"$pool2/slot.verify-99.lock"
    : >"$pool/target-2/debug/incremental/x"
    : >"$pool/target-verify-66/debug/y"
    touch -d '3 hours ago' "$pool2/target-verify-77" "$pool2/target-verify-77/debug" \
        "$pool2/target-verify-77/debug/deps" "$pool2/target-verify-77/debug/deps/y" \
        "$pool/target-verify-66" "$pool/target-verify-66/debug" "$pool/target-verify-66/debug/y"
    reserved_build verify-5 HW_CARGO_POOL_RESERVED="$pool2" HW_CARGO_SLOTS=3 HW_CARGO_PRUNE_BELOW=60 \
        FAKE_DF_ROOT2="$pool2" FAKE_DF_GONE2="$pool2/target-verify-77"
    status=$?
    expect "exit 0" test "$status" -eq 0
    expect "the idle reserved target on the second root is gone, with its .root and its lock" none_of "$pool2" verify-77
    expect "a stale lock on the second root is gone" absent "$pool2/slot.verify-99.lock"
    expect "the caller's own slot on the second root stays" all_of "$pool2" verify-5
    expect "the pool, over its own threshold, keeps its incremental and its idle reserved target" \
        test -e "$pool/target-2/debug/incremental/x" -a -e "$pool/target-verify-66/debug/y"
    expect "the line about the second root's volume names that root" \
        grep -q "the reserved pool's volume ($pool2) has 10G free" "$scratch/err"
    expect "and no line says the pool's volume was under the threshold" \
        sh -c '! grep -q "the pool.s volume has" "$1"' sh "$scratch/err"
else
    failed=$((failed + 1))
    echo "  FAIL  no flock on this host; unrun"
fi

echo "the pool is pruned while the second root, over its own threshold, is left alone"
# The reverse: the pool's volume reads 10G until the reserved target that a
# run left there before the second root was named is gone.
if command -v flock >/dev/null 2>&1; then
    rm -rf "$pool" "$pool2" "$worktree_b/engine/target"
    mkdir -p "$pool2/target-verify-77/debug/incremental" "$pool/target-verify-66/debug"
    : >"$pool2/target-verify-77/debug/incremental/x"
    : >"$pool/target-verify-66/debug/y"
    touch -d '3 hours ago' "$pool2/target-verify-77" "$pool2/target-verify-77/debug" \
        "$pool2/target-verify-77/debug/incremental" "$pool2/target-verify-77/debug/incremental/x" \
        "$pool/target-verify-66" "$pool/target-verify-66/debug" "$pool/target-verify-66/debug/y"
    reserved_build verify-5 HW_CARGO_POOL_RESERVED="$pool2" HW_CARGO_SLOTS=3 HW_CARGO_PRUNE_BELOW=60 \
        FAKE_DF_ROOT2="$pool2" FAKE_DF_GONE="$pool/target-verify-66"
    status=$?
    expect "exit 0" test "$status" -eq 0
    expect "a reserved target left on the pool is still pruned there" absent "$pool/target-verify-66"
    expect "the second root keeps its idle reserved target" test -e "$pool2/target-verify-77/debug/incremental/x"
else
    failed=$((failed + 1))
    echo "  FAIL  no flock on this host; unrun"
fi

echo "with a second root named, the pool under its threshold still gives up a numbered slot's debug products"
# Step 4 is for the pool alone, and it must still run for the pool. The pool's
# volume reads 10G until slot 2's debug is gone, and nothing else is there to
# take first.
if command -v flock >/dev/null 2>&1; then
    rm -rf "$pool" "$pool2" "$worktree_b/engine/target"
    mkdir -p "$pool2" "$pool/target-2/debug/deps" "$pool/target-2/dev-release"
    : >"$pool/target-2/debug/deps/y"
    : >"$pool/target-2/dev-release/z"
    reserved_build verify-5 HW_CARGO_POOL_RESERVED="$pool2" HW_CARGO_SLOTS=3 HW_CARGO_PRUNE_BELOW=60 \
        FAKE_DF_ROOT2="$pool2" FAKE_DF_GONE="$pool/target-2/debug"
    status=$?
    expect "exit 0" test "$status" -eq 0
    expect "the numbered slot's debug on the pool is gone" absent "$pool/target-2/debug"
    expect "and its dev-release stays" test -e "$pool/target-2/dev-release/z"
else
    failed=$((failed + 1))
    echo "  FAIL  no flock on this host; unrun"
fi

echo "the numbered slots' debug products are never removed for the second root's volume"
# The second root's volume stays at 10G whatever is removed, so its prune
# runs every step. The step that takes the debug of the numbered slots reads
# the pool, and the pool's volume is over its threshold.
if command -v flock >/dev/null 2>&1; then
    rm -rf "$pool" "$pool2" "$worktree_b/engine/target"
    mkdir -p "$pool2/target-verify-78/debug/incremental" "$pool/target-2/debug/deps"
    : >"$pool2/target-verify-78/debug/incremental/x"
    : >"$pool/target-2/debug/deps/y"
    reserved_build verify-5 HW_CARGO_POOL_RESERVED="$pool2" HW_CARGO_SLOTS=3 HW_CARGO_PRUNE_BELOW=60 \
        FAKE_DF_ROOT2="$pool2" FAKE_DF_K2=10485760
    status=$?
    expect "exit 0" test "$status" -eq 0
    expect "incremental under a slot of the second root is gone" absent "$pool2/target-verify-78/debug/incremental"
    expect "the numbered slot's debug on the pool stays" test -e "$pool/target-2/debug/deps/y"
else
    failed=$((failed + 1))
    echo "  FAIL  no flock on this host; unrun"
fi

echo "--trim, --status and --prune read both roots"
if command -v flock >/dev/null 2>&1; then
    rm -rf "$pool" "$pool2"
    mkdir -p "$pool/target-1/debug" "$pool2/target-verify-7/debug"
    : >"$pool/slot.verify-99.lock"
    : >"$pool2/slot.verify-98.lock"
    : >"$pool2/target-verify-7.root"
    : >"$pool2/slot.verify-7.lock"
    : >"$pool2/unrelated"
    : >"$pool2/target-verify-97.root"
    PATH="$dfbin:$fakebin:$PATH" HW_CARGO_POOL="$pool" HW_CARGO_POOL_RESERVED="$pool2" HW_CARGO_PRUNE_BELOW=60 \
        sh "$tool" --trim >"$scratch/out" 2>"$scratch/err"
    expect "--trim removes a stale lock on each root" \
        test ! -e "$pool/slot.verify-99.lock" -a ! -e "$pool2/slot.verify-98.lock"
    expect "--trim keeps the lock of a slot that has a target" test -e "$pool2/slot.verify-7.lock"
    expect "--trim removes a .root with no target and no lock from the second root" absent "$pool2/target-verify-97.root"
    PATH="$dfbin:$fakebin:$PATH" HW_CARGO_POOL="$pool" HW_CARGO_POOL_RESERVED="$pool2" HW_CARGO_RESERVED_SLOTS=4 \
        sh "$tool" --status >"$scratch/out" 2>"$scratch/err"
    expect "--status names the pool and the second root" \
        sh -c 'grep -q "hw-cargo: pool $2," "$1" && grep -q "hw-cargo: reserved pool $3" "$1"' sh "$scratch/err" "$pool" "$pool2"
    expect "--status lists a target of each root" \
        sh -c 'grep -q "$2/target-1\$" "$1" && grep -q "$3/target-verify-7\$" "$1"' sh "$scratch/err" "$pool" "$pool2"
    expect "--status states the cap" grep -q 'at most 4 reserved slots build at once' "$scratch/err"
    PATH="$dfbin:$fakebin:$PATH" HW_CARGO_POOL="$pool" sh "$tool" --status >"$scratch/out" 2>"$scratch/err"
    expect "with no cap named, the cap is 2" grep -q 'at most 2 reserved slots build at once' "$scratch/err"
    PATH="$dfbin:$fakebin:$PATH" HW_CARGO_POOL="$pool" HW_CARGO_RESERVED_SLOTS=many \
        sh "$tool" --status >"$scratch/out" 2>"$scratch/err"
    expect "a cap that is not a number is the default" grep -q 'at most 2 reserved slots build at once' "$scratch/err"
    PATH="$dfbin:$fakebin:$PATH" HW_CARGO_POOL="$pool" HW_CARGO_POOL_RESERVED="$pool2" \
        sh "$tool" --prune >"$scratch/out" 2>"$scratch/err"
    expect "--prune removes the pool" absent "$pool"
    expect "--prune removes every slot of the second root" none_of "$pool2" verify-7
    expect "--prune keeps the second root's own directory, and a file in it that is no slot's" \
        test -d "$pool2" -a -e "$pool2/unrelated"
else
    failed=$((failed + 1))
    echo "  FAIL  no flock on this host; unrun"
fi

echo "a reserved slot over the cap waits, says so once, and builds when a token frees"
# One token, and a holder has it. The caller takes its own slot's lock, finds
# no token, prints one line and waits; cargo has not run. When the holder
# ends, the caller takes the token and builds.
if command -v flock >/dev/null 2>&1 && command -v timeout >/dev/null 2>&1; then
    rm -rf "$pool" "$scratch/cargo-ran"
    mkdir -p "$pool"
    flock -o "$pool/reserved.1.token" sleep 60 &
    holder_t=$!
    sleep 1
    (
        cd "$worktree_b" || exit 1
        PATH="$fakebin:$PATH" HW_CARGO_POOL="$pool" HW_CARGO_SLOT=verify-7 HW_CARGO_RESERVED_SLOTS=1 \
            FAKE_CARGO_MARK="$scratch/cargo-ran" \
            timeout 20 sh "$tool" build --profile dev-release -p headwater-cli --locked
    ) >"$scratch/out" 2>"$scratch/err" &
    waiter=$!
    sleep 3
    expect "over the cap, cargo has not run" absent "$scratch/cargo-ran"
    expect "the waiting caller holds its own slot's lock" sh -c '! flock -n "$1" true' sh "$pool/slot.verify-7.lock"
    kill "$holder_t" 2>/dev/null
    wait "$waiter"
    status=$?
    expect "when the token frees, the caller builds and exits 0" test "$status" -eq 0 -a -e "$scratch/cargo-ran"
    expect "the wait is said once, and names the cap and the slot" \
        test "$(grep -c 'hw-cargo: 1 reserved slots are building, which is the cap (HW_CARGO_RESERVED_SLOTS); slot verify-7 waits' "$scratch/err")" -eq 1
    wait 2>/dev/null

    echo "a numbered slot is not counted against the cap, and a second token is taken without a wait"
    rm -rf "$pool"
    mkdir -p "$pool"
    flock -o "$pool/reserved.1.token" sleep 60 &
    holder_t=$!
    sleep 1
    (
        cd "$worktree_b" || exit 1
        PATH="$fakebin:$PATH" HW_CARGO_POOL="$pool" HW_CARGO_RESERVED_SLOTS=1 \
            timeout 5 sh "$tool" build --profile dev-release -p headwater-cli --locked
    ) >"$scratch/out" 2>"$scratch/err"
    status=$?
    expect "a numbered build returns while the only token is held" \
        sh -c '[ "$1" -eq 0 ] && grep -q "hw-cargo: slot 1," "$2" && ! grep -q "reserved slots are building" "$2"' sh "$status" "$scratch/err"
    (
        cd "$worktree_b" || exit 1
        PATH="$fakebin:$PATH" HW_CARGO_POOL="$pool" HW_CARGO_SLOT=2 HW_CARGO_SLOTS=3 HW_CARGO_RESERVED_SLOTS=1 \
            timeout 5 sh "$tool" build --profile dev-release -p headwater-cli --locked
    ) >"$scratch/out" 2>"$scratch/err"
    status=$?
    expect "and so does a numbered slot that HW_CARGO_SLOT names" \
        sh -c '[ "$1" -eq 0 ] && grep -q "hw-cargo: slot 2," "$2" && ! grep -q "reserved slots are building" "$2"' sh "$status" "$scratch/err"
    (
        cd "$worktree_b" || exit 1
        PATH="$fakebin:$PATH" HW_CARGO_POOL="$pool" HW_CARGO_SLOT=verify-7 HW_CARGO_RESERVED_SLOTS=2 \
            timeout 5 sh "$tool" build --profile dev-release -p headwater-cli --locked
    ) >"$scratch/out" 2>"$scratch/err"
    status=$?
    expect "with a cap of 2 and one token held, a reserved build takes the second and does not wait" \
        sh -c '[ "$1" -eq 0 ] && [ -e "$3/reserved.2.token" ] && ! grep -q "reserved slots are building" "$2"' sh "$status" "$scratch/err" "$pool"
    rm -f "$pool/reserved.2.token"
    (
        cd "$worktree_b" || exit 1
        PATH="$fakebin:$PATH" HW_CARGO_POOL="$pool" HW_CARGO_SLOT=verify-7 HW_CARGO_RESERVED_SLOTS=0 \
            timeout 5 sh "$tool" build --profile dev-release -p headwater-cli --locked
    ) >"$scratch/out" 2>"$scratch/err"
    status=$?
    expect "a cap of 0 is no cap: a reserved build takes no token and does not wait" \
        sh -c '[ "$1" -eq 0 ] && [ ! -e "$3/reserved.2.token" ] && ! grep -q "reserved slots are building" "$2"' sh "$status" "$scratch/err" "$pool"
    kill "$holder_t" 2>/dev/null
    wait 2>/dev/null

    echo "a caller queued on its own slot holds no token while it waits"
    # The slot's lock is taken first and the token second. A caller behind
    # another caller of its slot would otherwise keep a token idle.
    rm -rf "$pool" "$scratch/cargo-ran"
    mkdir -p "$pool"
    flock -o "$pool/slot.verify-7.lock" sleep 60 &
    holder_s=$!
    sleep 1
    (
        cd "$worktree_b" || exit 1
        PATH="$fakebin:$PATH" HW_CARGO_POOL="$pool" HW_CARGO_SLOT=verify-7 HW_CARGO_RESERVED_SLOTS=1 \
            FAKE_CARGO_MARK="$scratch/cargo-ran" \
            timeout 20 sh "$tool" build --profile dev-release -p headwater-cli --locked
    ) >"$scratch/out" 2>"$scratch/err" &
    waiter=$!
    sleep 2
    expect "the caller is still queued on its slot" absent "$scratch/cargo-ran"
    expect "and the only token is free" sh -c '[ ! -e "$1" ] || flock -n "$1" true' sh "$pool/reserved.1.token"
    kill "$holder_s" 2>/dev/null
    wait "$waiter"
    expect "it builds once its slot frees" test "$?" -eq 0 -a -e "$scratch/cargo-ran"
    wait 2>/dev/null

    echo "a daemon a reserved build starts keeps neither the slot nor the token"
    rm -rf "$pool" "$scratch/daemon.pid"
    (
        cd "$worktree_b" || exit 1
        PATH="$daemonbin:$PATH" HW_CARGO_POOL="$pool" HW_CARGO_SLOT=verify-7 HW_CARGO_RESERVED_SLOTS=1 \
            sh "$tool" build --profile dev-release -p headwater-cli --locked
    ) >"$scratch/out" 2>"$scratch/err"
    daemon=$(cat "$scratch/daemon.pid" 2>/dev/null || true)
    if [ ! -e "$pool/reserved.1.token" ] || [ ! -e "$pool/slot.verify-7.lock" ]; then
        failed=$((failed + 1))
        echo "  FAIL  the tool never opened the token or the slot's lock, so the probe below would prove nothing"
    elif [ -z "$daemon" ] || ! kill -0 "$daemon" 2>/dev/null; then
        failed=$((failed + 1))
        echo "  FAIL  the fake cargo's daemon is not running, so the tool never ran cargo or the daemon died"
    else
        expect "the token is free once the tool returns, with its daemon still running" \
            flock -n "$pool/reserved.1.token" true
        expect "and so is the reserved slot's lock" flock -n "$pool/slot.verify-7.lock" true
    fi
    [ -n "$daemon" ] && kill "$daemon" 2>/dev/null

    echo "the tokens are on the pool whichever root holds the slot"
    # One host has one count. A token under the second root would be a second
    # count, and a slot there would build while the pool's only token is held.
    rm -rf "$pool" "$pool2" "$scratch/cargo-ran"
    mkdir -p "$pool" "$pool2"
    flock -o "$pool/reserved.1.token" sleep 60 &
    holder_t=$!
    sleep 1
    (
        cd "$worktree_b" || exit 1
        PATH="$fakebin:$PATH" HW_CARGO_POOL="$pool" HW_CARGO_POOL_RESERVED="$pool2" HW_CARGO_SLOT=verify-7 \
            HW_CARGO_RESERVED_SLOTS=1 FAKE_CARGO_MARK="$scratch/cargo-ran" \
            timeout 20 sh "$tool" build --profile dev-release -p headwater-cli --locked
    ) >"$scratch/out" 2>"$scratch/err" &
    waiter=$!
    sleep 3
    expect "with the pool's only token held, a slot of the second root waits" absent "$scratch/cargo-ran"
    expect "and no token file is under the second root" \
        sh -c '! ls "$1"/reserved.*.token >/dev/null 2>&1' sh "$pool2"
    kill "$holder_t" 2>/dev/null
    wait "$waiter"
    expect "it builds on the second root when the token frees" \
        test "$?" -eq 0 -a -e "$scratch/cargo-ran" -a -x "$pool2/target-verify-7/dev-release/headwater"
    wait 2>/dev/null

    echo "a waiter probes every token for as long as it takes, and takes whichever frees"
    # Both tokens are held for twelve seconds, which is past ten probes, and
    # then the second alone is freed. The caller must still be waiting then,
    # and must build while the first token is still held.
    rm -rf "$pool" "$scratch/cargo-ran"
    mkdir -p "$pool"
    flock -o "$pool/reserved.1.token" sleep 60 &
    holder_1=$!
    flock -o "$pool/reserved.2.token" sleep 60 &
    holder_2=$!
    sleep 1
    (
        cd "$worktree_b" || exit 1
        PATH="$fakebin:$PATH" HW_CARGO_POOL="$pool" HW_CARGO_SLOT=verify-7 HW_CARGO_RESERVED_SLOTS=2 \
            FAKE_CARGO_MARK="$scratch/cargo-ran" \
            timeout 40 sh "$tool" build --profile dev-release -p headwater-cli --locked
    ) >"$scratch/out" 2>"$scratch/err" &
    waiter=$!
    sleep 12
    expect "after twelve seconds over the cap, the caller is still waiting and cargo has not run" \
        sh -c 'kill -0 "$1" 2>/dev/null && [ ! -e "$2" ]' sh "$waiter" "$scratch/cargo-ran"
    kill "$holder_2" 2>/dev/null
    wait "$waiter"
    expect "it builds when the second token frees" test "$?" -eq 0 -a -e "$scratch/cargo-ran"
    expect "while the first token is still held" sh -c '! flock -n "$1" true' sh "$pool/reserved.1.token"
    kill "$holder_1" 2>/dev/null
    wait 2>/dev/null

    echo "a reserved build keeps its token until it ends"
    # Two callers of the tool itself, with one token. The first is inside
    # cargo for four seconds, and the second must not reach cargo before then.
    rm -rf "$pool" "$scratch/cargo-ran"
    (
        cd "$worktree_b" || exit 1
        PATH="$fakebin:$PATH" HW_CARGO_POOL="$pool" HW_CARGO_SLOT=verify-7 HW_CARGO_RESERVED_SLOTS=1 \
            FAKE_CARGO_SLEEP=4 sh "$tool" build --profile dev-release -p headwater-cli --locked
    ) >"$scratch/out1" 2>"$scratch/err1" &
    first=$!
    sleep 1
    (
        cd "$worktree_b" || exit 1
        PATH="$fakebin:$PATH" HW_CARGO_POOL="$pool" HW_CARGO_SLOT=verify-8 HW_CARGO_RESERVED_SLOTS=1 \
            FAKE_CARGO_MARK="$scratch/cargo-ran" \
            timeout 20 sh "$tool" build --profile dev-release -p headwater-cli --locked
    ) >"$scratch/out" 2>"$scratch/err" &
    second=$!
    sleep 2
    expect "while the first reserved build is inside cargo, the second has not run cargo" \
        sh -c 'kill -0 "$1" 2>/dev/null && [ ! -e "$2" ]' sh "$first" "$scratch/cargo-ran"
    wait "$first"
    wait "$second"
    expect "the second builds once the first ends" test "$?" -eq 0 -a -e "$scratch/cargo-ran"

    echo "the prune leaves the tokens alone"
    rm -rf "$pool"
    reserved_build verify-7 HW_CARGO_RESERVED_SLOTS=1
    PATH="$dfbin:$fakebin:$PATH" HW_CARGO_POOL="$pool" HW_CARGO_PRUNE_BELOW=60 FAKE_DF_K=10485760 \
        sh "$tool" --trim >"$scratch/out" 2>"$scratch/err"
    expect "a token file is there after a prune under the threshold" test -e "$pool/reserved.1.token"
else
    failed=$((failed + 1))
    echo "  FAIL  no flock or timeout on this host, so the cap is never exercised; unrun"
fi

echo "a test build through the tool carries no debug information, and a caller's own setting wins"
# The fake cargo writes the two profile variables it was handed. `env -u`
# clears them first, so a host that sets one does not decide the case.
test_build() {
    rm -f "$scratch/cargo-env"
    (
        cd "$worktree_b" || exit 1
        env -u CARGO_PROFILE_TEST_DEBUG -u CARGO_PROFILE_TEST_SPLIT_DEBUGINFO "$@" \
            PATH="$fakebin:$PATH" HW_CARGO_POOL="$pool" FAKE_CARGO_ENV="$scratch/cargo-env" \
            sh "$tool" test -p headwater-cli --locked
    ) >"$scratch/out" 2>"$scratch/err"
}
rm -rf "$pool"
test_build
expect "cargo is handed CARGO_PROFILE_TEST_DEBUG=false" grep -qx 'debug=false' "$scratch/cargo-env"
expect "and no split-debuginfo setting" grep -qx 'split=unset' "$scratch/cargo-env"
test_build CARGO_PROFILE_TEST_DEBUG=line-tables-only CARGO_PROFILE_TEST_SPLIT_DEBUGINFO=unpacked
expect "a caller's own debug setting passes through unchanged" grep -qx 'debug=line-tables-only' "$scratch/cargo-env"
expect "and so does its split-debuginfo setting" grep -qx 'split=unpacked' "$scratch/cargo-env"
test_build CARGO_PROFILE_TEST_DEBUG=
expect "an empty setting is no setting, and the tool's own is used" grep -qx 'debug=false' "$scratch/cargo-env"
# `cargo mutants` runs `cargo test` itself, so the export is for every
# subcommand and not for `test` alone.
rm -f "$scratch/cargo-env"
(
    cd "$worktree_b" || exit 1
    env -u CARGO_PROFILE_TEST_DEBUG PATH="$fakebin:$PATH" HW_CARGO_POOL="$pool" FAKE_CARGO_ENV="$scratch/cargo-env" \
        sh "$tool" mutants --in-place
) >"$scratch/out" 2>"$scratch/err"
expect "a subcommand that is not test is handed the setting too" grep -qx 'debug=false' "$scratch/cargo-env"
test_build HW_CARGO_SLOT=verify-7
expect "a reserved slot is handed the setting too" grep -qx 'debug=false' "$scratch/cargo-env"

echo "a test binary that allocates without bound is killed alone, and the shell that called the tool goes on"
# The hog bounds its own address space at 1G first. Where the tool hands over
# no cap, it ends there on a failed allocation, with a status that is not 137,
# so a red run of this case does not take the host's memory.
cat >"$scratch/hog" <<'EOF'
#!/bin/sh
ulimit -v 1048576
exec awk 'BEGIN { s = "x"; while (1) s = s s }'
EOF
chmod +x "$scratch/hog"
# The suite's own probe, and never the tool's message: a scope of 64M whose
# own `memory.max` reads 64M.
real=$(systemd-run --user --scope --quiet --collect -p MemoryMax=64M -- \
    sh -c 'cat "/sys/fs/cgroup$(cut -d: -f3 /proc/self/cgroup)/memory.max"' 2>/dev/null) || real=
rm -rf "$pool"
if [ "$real" = 67108864 ]; then
    rm -f "$scratch/went-on"
    (
        test_build HW_CARGO_TEST_MEMORY=64M FAKE_CARGO_TEST="$scratch/hog"
        echo "$?" >"$scratch/went-on"
    )
    expect "the hog is killed by signal 9, the tool returns that, and its caller runs the next statement" \
        grep -qx 137 "$scratch/went-on"
    test_build HW_CARGO_TEST_MEMORY=64M FAKE_CARGO_TEST=/bin/true
    expect "a test binary under the cap passes" test "$?" -eq 0
    cat >"$scratch/parent" <<'EOF'
#!/bin/sh
"$HOG"
echo "child $?" >"$PARENT_SAW"
EOF
    chmod +x "$scratch/parent"
    rm -f "$scratch/parent-saw"
    test_build HW_CARGO_TEST_MEMORY=64M FAKE_CARGO_TEST="$scratch/parent" \
        HOG="$scratch/hog" PARENT_SAW="$scratch/parent-saw"
    expect "a child of the test binary that passes the cap is killed, and the test binary lives to say so" \
        grep -qx 'child 137' "$scratch/parent-saw"
    # `systemd-run` from version 254 on expands variables in the arguments of
    # the command it runs. NOPE is set nowhere.
    for word in 'x${NOPE}y' '${HOME}' '$HOME' 'a$$b' '^end$' '%h'; do
        rm -f "$scratch/said"
        cat >"$scratch/say" <<EOF
#!/bin/sh
printf '%s\\n' "\$1" >"$scratch/said"
EOF
        chmod +x "$scratch/say"
        test_build HW_CARGO_TEST_MEMORY=64M FAKE_CARGO_TEST="$scratch/say" FAKE_CARGO_ARG="$word"
        expect "a program under the cap is handed \`$word\` as it was typed" grep -qxF -e "$word" "$scratch/said"
    done
else
    echo "  skip  no systemd user session here enforces MemoryMax, so no hog ran under a real cap"
fi

# A stub that writes its arguments down, answers the tool's probe with
# STUB_READBACK, and runs anything else as `systemd-run --scope` does. The
# probe ends in an argument that comes back as the program would read it.
# STUB_AGE=253 refuses `--expand-environment`, which systemd 254 added, and
# expands nothing. STUB_AGE=expands refuses it too, and expands all the same.
stubbin="$scratch/stubbin"
mkdir -p "$stubbin"
cat >"$stubbin/systemd-run" <<'EOF'
#!/bin/sh
echo "$*" >>"$STUB_LOG"
if [ -n "${STUB_AGE:-}" ]; then
    case "$*" in *--expand-environment*) echo "systemd-run: unrecognized option" >&2; exit 1 ;; esac
fi
while [ "$#" -gt 0 ] && [ "$1" != -- ]; do shift; done
shift
if [ "$1" = sh ]; then
    for last; do :; done
    [ "${STUB_AGE:-}" != expands ] || last='$'
    echo "$STUB_READBACK $last"
    exit 0
fi
exec "$@"
EOF
chmod +x "$stubbin/systemd-run"
fakebin_was=$fakebin
capped() {
    : >"$scratch/stub-log"
    fakebin="$stubbin:$fakebin_was"
    test_build STUB_LOG="$scratch/stub-log" "$@"
    capped_status=$?
    fakebin=$fakebin_was
    return "$capped_status"
}
props() {
    echo "systemd-run --user --scope --quiet --collect ${2---expand-environment=no }-p MemoryMax=$1 -p MemorySwapMax=0 -p OOMPolicy=continue --"
}
no_cap_once() {
    [ "$(grep -c 'no memory cap is in force' "$scratch/err")" -eq 1 ] && ! grep -q 'is capped at' "$scratch/err"
}
cap_once() {
    [ "$(grep -c "each test binary is capped at $1 " "$scratch/err")" -eq 1 ] && ! grep -q 'no memory cap' "$scratch/err"
}

echo "the cap is a runner that cargo is handed, with each property the header names"
capped STUB_READBACK=8589934592
expect "the default is 8G, with no swap and a scope that outlives a kill" \
    grep -qxF "runner=$(props 8G)" "$scratch/cargo-env"
expect "the probe asks for the same properties" \
    grep -qF -- "$(props 8G | cut -d' ' -f2-) sh -c" "$scratch/stub-log"
expect "one line states the cap" cap_once 8G
expect "and names the variable that raises it" grep -q 'capped at 8G .*HW_CARGO_TEST_MEMORY' "$scratch/err"
capped STUB_READBACK=17179869184 HW_CARGO_TEST_MEMORY=16G
expect "a raised value reaches the runner" grep -qxF "runner=$(props 16G)" "$scratch/cargo-env"
expect "and the line states it" cap_once 16G
capped STUB_READBACK=1099511627776 HW_CARGO_TEST_MEMORY=1T
expect "a value in T reaches the runner" grep -qxF "runner=$(props 1T)" "$scratch/cargo-env"
capped STUB_READBACK=67108864 HW_CARGO_TEST_MEMORY=64M
expect "a value in M reaches the runner" grep -qxF "runner=$(props 64M)" "$scratch/cargo-env"
capped STUB_READBACK=4096 HW_CARGO_TEST_MEMORY=5K
expect "a value in K that the kernel rounds down to a page is in force" grep -qxF "runner=$(props 5K)" "$scratch/cargo-env"
capped STUB_READBACK=8192 HW_CARGO_TEST_MEMORY=8K
expect "K is 1024 bytes" grep -qxF "runner=$(props 8K)" "$scratch/cargo-env"
for size in 9999999 10000000 16777216 33554432 99999999; do
    capped STUB_READBACK=$((size * 1024)) HW_CARGO_TEST_MEMORY="${size}K"
    expect "a size of ${#size} digits in K, ${size}K, reaches the runner" \
        grep -qxF "runner=$(props "${size}K")" "$scratch/cargo-env"
done
capped STUB_READBACK=9223370937343148032 HW_CARGO_TEST_MEMORY=8388607T
expect "the largest size reaches the runner" grep -qxF "runner=$(props 8388607T)" "$scratch/cargo-env"
capped STUB_READBACK=8589934592 STUB_AGE=253
expect "a systemd-run older than --expand-environment still holds the cap" \
    grep -qxF "runner=$(props 8G '')" "$scratch/cargo-env"
expect "and one line states it" cap_once 8G
capped STUB_READBACK=8589934592 HW_CARGO_TEST_MEMORY=
expect "an empty value is the default" grep -qxF "runner=$(props 8G)" "$scratch/cargo-env"
capped STUB_READBACK=8589934592 CARGO_TARGET_FAKE_V1_5_LINUX_GNU_RUNNER=
expect "an empty runner of the caller is no runner" grep -qxF "runner=$(props 8G)" "$scratch/cargo-env"
rm -f "$scratch/cargo-env"
(
    cd "$worktree_b" || exit 1
    PATH="$stubbin:$fakebin:$PATH" HW_CARGO_POOL="$pool" FAKE_CARGO_ENV="$scratch/cargo-env" \
        STUB_LOG="$scratch/stub-log" STUB_READBACK=8589934592 sh "$tool" mutants --in-place
) >"$scratch/out" 2>"$scratch/err"
expect "cargo mutants, which starts cargo test itself, is handed the runner too" \
    grep -qxF "runner=$(props 8G)" "$scratch/cargo-env"

echo "where no cap can hold, cargo runs as before and one line says so"
capped STUB_READBACK=8589934592 HW_CARGO_TEST_MEMORY=infinity
expect "infinity hands over no runner" grep -qx 'runner=unset' "$scratch/cargo-env"
expect "and one line says no cap is in force" no_cap_once
expect "and nothing was probed" test ! -s "$scratch/stub-log"
capped STUB_READBACK=max
expect "a scope that reads back no limit hands over no runner" grep -qx 'runner=unset' "$scratch/cargo-env"
expect "and one line says no cap is in force" no_cap_once
expect "and the shell compares no word with a number" sh -c '! grep -qi "illegal number\|integer" "$1"' sh "$scratch/err"
capped STUB_READBACK=17179869184
expect "a scope that reads back a limit over the cap hands over no runner" grep -qx 'runner=unset' "$scratch/cargo-env"
capped STUB_READBACK=
expect "a scope that reads back nothing hands over no runner" grep -qx 'runner=unset' "$scratch/cargo-env"
capped STUB_READBACK=8589934592 STUB_AGE=expands
expect "a systemd-run that rewrites an argument, with no way to stop it, is no runner" \
    grep -qx 'runner=unset' "$scratch/cargo-env"
expect "and one line says no cap is in force" no_cap_once
capped STUB_READBACK=8589934592 CARGO_TARGET_FAKE_V1_5_LINUX_GNU_RUNNER='my runner'
expect "a runner the caller set passes through" grep -qx 'runner=my runner' "$scratch/cargo-env"
expect "and one line says no cap of this tool is in force" no_cap_once

test_build -u DBUS_SESSION_BUS_ADDRESS -u XDG_RUNTIME_DIR
expect "with no user session cargo passes" test "$?" -eq 0
expect "and is handed no runner" grep -qx 'runner=unset' "$scratch/cargo-env"
expect "and one line says no cap is in force" no_cap_once
cat >"$scratch/fails-7" <<'EOF'
#!/bin/sh
exit 7
EOF
chmod +x "$scratch/fails-7"
test_build -u DBUS_SESSION_BUS_ADDRESS -u XDG_RUNTIME_DIR FAKE_CARGO_TEST="$scratch/fails-7"
expect "and a failure of cargo keeps its status" test "$?" -eq 7

# Every tool of this host but the one under test, so the tool cannot find it.
bare="$scratch/bare"
mkdir -p "$bare"
for dir in /usr/bin /bin; do
    ln -s "$dir"/* "$bare/" 2>/dev/null
done
rm -f "$bare/systemd-run" "$bare/rustc" "$bare/cargo"
without() {
    rm -f "$scratch/cargo-env"
    (
        cd "$worktree_b" || exit 1
        PATH="$1" HW_CARGO_POOL="$pool" FAKE_CARGO_ENV="$scratch/cargo-env" \
            STUB_LOG="$scratch/stub-log" STUB_READBACK=8589934592 \
            sh "$tool" test -p headwater-cli --locked
    ) >"$scratch/out" 2>"$scratch/err"
}
without "$fakebin:$bare"
expect "with no systemd-run on PATH cargo passes" test "$?" -eq 0
expect "and is handed no runner" grep -qx 'runner=unset' "$scratch/cargo-env"
expect "and one line says no cap is in force" no_cap_once
expect "and the line names what is absent" grep -q 'this host has no systemd-run' "$scratch/err"
mkdir -p "$scratch/norustc"
cp "$fakebin/cargo" "$stubbin/systemd-run" "$scratch/norustc/"
without "$scratch/norustc:$bare"
expect "with no rustc on PATH, whose triple names the variable, cargo passes" test "$?" -eq 0
expect "and is handed no runner" grep -qx 'runner=unset' "$scratch/cargo-env"
expect "and one line says no cap is in force" no_cap_once

echo "a value that is no size is refused before anything is made"
# The last ones pass 2^63 bytes. 18014398509481985K wraps to 1024 bytes in the
# arithmetic of a shell, so a sum that is not checked reads it as a cap.
for bad in banana 8 G 8g -1G 0G 08G 8GB '8 G' 8388608T 9000000T 9007199254740992K 18014398509481985K 99999999999999999999999K; do
    rm -rf "$pool"
    rm -f "$scratch/cargo-ran"
    capped STUB_READBACK=8589934592 HW_CARGO_TEST_MEMORY="$bad" FAKE_CARGO_MARK="$scratch/cargo-ran"
    status=$?
    expect "\`$bad\` exits 2, names the variable, runs no cargo and makes no pool" \
        test "$status" -eq 2 -a "$(grep -c HW_CARGO_TEST_MEMORY "$scratch/err")" -eq 1 \
        -a "$(wc -l <"$scratch/err")" -eq 1 \
        -a ! -e "$scratch/cargo-ran" -a ! -e "$pool"
done

echo "a call that builds nothing starts no scope"
for verb in --trim --status --prune; do
    : >"$scratch/stub-log"
    PATH="$stubbin:$fakebin:$PATH" HW_CARGO_POOL="$pool" STUB_LOG="$scratch/stub-log" STUB_READBACK=8589934592 \
        sh "$tool" "$verb" >"$scratch/out" 2>"$scratch/err"
    expect "$verb starts no scope" test ! -s "$scratch/stub-log"
done

echo "a suite that inherits the second root and a cap from its host uses neither"
# The owner of a host exports both for a run. Each suite drops them, so it
# stays inside its own scratch pool: a target planted in the inherited root
# is there afterwards, and the inherited cap is not read as the default.
outer="$scratch/outer-root"
rm -rf "$outer"
mkdir -p "$outer/target-verify-5/debug" "$outer/target-mutants-77"
: >"$outer/slot.verify-5.lock"
touch -d '3 hours ago' "$outer/target-verify-5" "$outer/target-verify-5/debug" "$outer/target-mutants-77"
for suite in tools/run/verify-setup-fixtures.sh tools/run/mutants-fixtures.sh; do
    HW_CARGO_POOL_RESERVED="$outer" HW_CARGO_RESERVED_SLOTS=0 sh "$root/$suite" >"$scratch/nested.out" 2>&1
    expect "$suite passes with both set in its environment" test "$?" -eq 0
done
expect "and what was in the inherited root is still there" \
    test -d "$outer/target-verify-5/debug" -a -e "$outer/slot.verify-5.lock" -a -d "$outer/target-mutants-77"
expect "and nothing was built there" test "$(ls "$outer" | wc -l)" -eq 3
for suite in tools/hw-cargo-fixtures.sh tools/hw-cargo-link-fixtures.sh; do
    expect "$suite drops both before it runs the tool" \
        grep -qx 'unset HW_CARGO_POOL_RESERVED HW_CARGO_RESERVED_SLOTS' "$root/$suite"
    expect "$suite drops an inherited memory cap" \
        grep -q '^unset HW_CARGO_TEST_MEMORY ' "$root/$suite"
done

echo "$passed passed; $failed failed"
[ "$failed" -eq 0 ]
