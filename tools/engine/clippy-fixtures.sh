#!/bin/sh
# What holds `tools/engine/clippy.sh`'s one shared cache across worktrees.
#
# Every worktree lints into one target directory, and the container mounts
# each tree at the same path, `/w`. Cargo gives a workspace crate the same
# fingerprint in every tree and reads it as fresh when its sources are older
# than the last check. So without an owner rule, a lint added in worktree B is
# not reported when worktree A was linted last and B's file is older than A's
# check: clippy passes a tree it never read. #1492, #1491, #1573 and #1970 met
# the same mechanism as a false red, a missing item that the tree had.
#
# Run it from anywhere:
#     sh tools/engine/clippy-fixtures.sh
#
# It needs docker and the `headwater-clippy:<version>` image that
# `clippy.sh` builds on its first run. Without either it prints one `SKIP:`
# line and exits 0, and CI does not run it. Each case runs the real
# `clippy.sh`, copied into two scratch trees, against a cache in the scratch
# directory, so the host's shared cache is never written.

set -u

root=$(cd "$(dirname "$0")/../.." && pwd)
script="$root/tools/engine/clippy.sh"
version=$(tr -d '[:space:]' < "$root/tools/ci/rust-version")

if ! command -v docker >/dev/null 2>&1; then
    echo "SKIP: no docker here, so no clippy case can run"
    exit 0
fi
if ! docker image inspect "headwater-clippy:$version" >/dev/null 2>&1; then
    echo "SKIP: no headwater-clippy:$version image; run sh tools/engine/clippy.sh once to build it"
    exit 0
fi

scratch=$(mktemp -d "${TMPDIR:-/tmp}/clippy-fixtures.XXXXXX") || exit 1
trap 'rm -rf "$scratch"' EXIT HUP INT TERM

passed=0
failed=0

same() {
    if [ "$2" = "$3" ]; then
        passed=$((passed + 1))
        echo "  ok    $1"
    else
        failed=$((failed + 1))
        echo "  FAIL  $1: want $2, got $3"
    fi
}

# make_tree <dir> <body of src/lib.rs>
make_tree() {
    mkdir -p "$1/tools/engine" "$1/tools/ci" "$1/engine/crates/x/src"
    cp "$script" "$1/tools/engine/clippy.sh"
    cp "$root/tools/ci/rust-version" "$1/tools/ci/rust-version"
    printf '[workspace]\nmembers = ["crates/x"]\nresolver = "2"\n' > "$1/engine/Cargo.toml"
    printf 'version = 4\n\n[[package]]\nname = "fixture-x"\nversion = "0.1.0"\n' > "$1/engine/Cargo.lock"
    # A `[lib]` table with its own `name` opens the manifest, so a script that
    # reads the first `name =` line, and not the one under `[package]`, removes
    # the wrong fingerprints and case 1 goes red.
    printf '[lib]\nname = "fixture_lib"\npath = "src/lib.rs"\n\n[package]\nname = "fixture-x"\nversion = "0.1.0"\nedition = "2021"\n' > "$1/engine/crates/x/Cargo.toml"
    printf '%s\n' "$2" > "$1/engine/crates/x/src/lib.rs"
}

tree_a="$scratch/a"
tree_b="$scratch/b"
make_tree "$tree_a" 'pub fn clean() -> u32 { 1 }'
make_tree "$tree_b" 'pub fn dirty() -> u32 { let unused = 1; 2 }'

# B's every file predates any check A will make, which is the condition the
# stale pass needs.
find "$tree_b" -exec touch -d 2000-01-01 {} +

export HEADWATER_CLIPPY_CACHE="$scratch/cache"

# lint <tree> <label>: runs the tree's clippy.sh, keeps its output in
# "$scratch/<label>.out" and sets $status.
lint() {
    sh "$1/tools/engine/clippy.sh" >"$scratch/$2.out" 2>&1
    status=$?
}

checks() {
    if grep -q 'Checking fixture-x' "$scratch/$1.out"; then echo checked; else echo fresh; fi
}

echo "case 1: a lint in B is reported when A was linted last and B's files are older"
lint "$tree_a" a1
same "A, clean, exits 0" 0 "$status"
lint "$tree_b" b1
if [ "$status" -ne 0 ]; then b1=nonzero; else b1=0; fi
same "B, with an unused variable, exits non-zero after A" nonzero "$b1"
if grep -q 'unused_variables' "$scratch/b1.out"; then named=named; else named=absent; fi
same "B's output names the lint" named "$named"

echo "case 2: a run from another tree than the last re-checks the workspace crate"
lint "$tree_a" a2
same "A after B exits 0" 0 "$status"
same "A after B checks fixture-x again" checked "$(checks a2)"

echo "case 3: a second run from the same tree checks only what changed"
lint "$tree_a" a3
same "A after A exits 0" 0 "$status"
same "A after A takes fixture-x as fresh" fresh "$(checks a3)"

if [ "$failed" -ne 0 ]; then
    for f in a1 b1 a2 a3; do
        echo "--- $f"
        tail -n 15 "$scratch/$f.out"
    done
fi

echo "$passed passed; $failed failed"
[ "$failed" -eq 0 ]
