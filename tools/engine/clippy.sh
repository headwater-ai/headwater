#!/bin/sh
# Run the clippy step of CI, on the toolchain CI uses, in a container.
#
#     sh tools/engine/clippy.sh
#
# The `Lint` step of `.github/workflows/ci.yml` runs
# `cargo clippy --all-targets --locked -- -D warnings` on the version that
# `tools/ci/rust-version` pins. A host clippy answers for the host's version, and
# one has reported zero warnings on a tree CI rejected with two errors
# (DEVELOPING.md). This script runs the same command on the same version, so
# its exit status is evidence about CI and a host `cargo clippy` is not. Seven of
# the 40 failed CI runs read on 2026-10-03 were this step; each cost a push and a
# wait on the pool this host also builds on.
#
# What it shares and what it costs. It compiles the whole workspace under the
# pinned toolchain, once. The target directory and the cargo home persist under
# `~/.cache/headwater/clippy/<version>/`, and every worktree on the host shares
# them, so third-party crates are compiled once for all of them. A lock allows
# one run at a time on the host, because three runner slots and the build pool
# already share the cores; a second caller waits for the first rather than
# adding to the load. It runs `nice`d. Run it once before the first push of a
# branch and again only after a change that could move a lint, never in a loop.
#
# Why one shared cache cannot report a stale pass. The container mounts every
# tree at `/w`, so cargo gives a workspace crate the same fingerprint in every
# worktree, and reads it as fresh when its sources are older than the last
# check. Without a rule, a tree that linted last would answer for the next one.
# #1492, #1491, #1573 and #1970 each met this as a false red, an item reported
# missing that the tree had, and the same mechanism passes a lint it never read.
# So `target.root` in the cache records the tree that ran last, and the check
# runs under the lock. When it names another tree, the script removes the
# fingerprints of every crate this tree's `engine/crates/*/Cargo.toml` declares,
# and cargo checks each of them from this tree, in seconds. It touches no file in
# the tree, because a moved mtime would rebuild the tree's own `hw-cargo` slot.
# `tools/engine/clippy-fixtures.sh` holds the rule. A lint in tree B is reported
# after tree A linted last with B's files older, a second run from the same tree
# takes its crates as fresh and checks only what changed, and a run from a
# different tree than the last re-checks every workspace crate. A retired
# worktree leaves nothing to remove, because no cache belongs to one tree.
#
# The cache is not keyed by worktree or by `HW_CARGO_SLOT`. On 2026-12-01 the
# shared target held 8.4 GB, and a key adds that again for each key. A slot
# serves many worktrees over time, so a slot key would still need the owner rule.
# The contention a key would remove measured at zero: none of 122 clippy logs
# read on 2026-12-01 printed the lock wait, and 68 timed runs had a median of
# 3.5 s. Key the cache when more than 1 run in 10 waits on the lock, or the
# median run passes 60 s.
#
# The image is `rust:<version>-slim` plus `clippy` and `rustfmt`, built once and
# tagged `headwater-clippy:<version>`. The container runs as the caller, so the
# caches are owned by the caller, and the worktree is mounted read-only.
#
# This is not the floor recipe of `engine/README.md`. That one runs the lowest
# version the crates declare, so it carries no `-D warnings` and answers a
# different question. This one runs CI's version and carries it.
set -eu

here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/../.." && pwd)
version=$(tr -d '[:space:]' < "$root/tools/ci/rust-version")
image="headwater-clippy:$version"
cache="${HEADWATER_CLIPPY_CACHE:-$HOME/.cache/headwater/clippy}/$version"

if ! command -v docker >/dev/null 2>&1; then
  echo "clippy.sh: no docker here, so clippy cannot run on CI's version. Push and read CI." >&2
  exit 2
fi

if ! docker image inspect "$image" >/dev/null 2>&1; then
  echo "clippy.sh: building $image once" >&2
  printf 'FROM rust:%s-slim\nRUN rustup component add clippy rustfmt\n' "$version" |
    docker build -q -t "$image" - >/dev/null
fi

mkdir -p "$cache/target" "$cache/cargo"

exec 9>"$cache/lock"
if ! flock -n 9; then
  echo "clippy.sh: another clippy run holds the lock, waiting" >&2
  flock 9
fi

# The owner rule, under the lock. When another tree linted last, drop the
# fingerprints of every crate this tree's workspace declares, so cargo checks
# each one from this tree. The names come from this tree's manifests.
owner_file="$cache/target.root"
last=$(cat "$owner_file" 2>/dev/null || true)
if [ "$last" != "$root" ]; then
  for manifest in "$root"/engine/crates/*/Cargo.toml; do
    [ -f "$manifest" ] || continue
    name=$(awk '
      /^\[/ { inpkg = ($0 == "[package]") ; next }
      inpkg && /^name[ \t]*=/ { sub(/^name[ \t]*=[ \t]*"/, ""); sub(/".*$/, ""); print; exit }
    ' "$manifest")
    [ -n "$name" ] || continue
    rm -rf "$cache/target/debug/.fingerprint/$name"-*
  done
  printf '%s\n' "$root" > "$owner_file"
  echo "clippy.sh: the cache was last used by ${last:-no recorded tree}; every workspace crate is checked from this tree" >&2
fi

nice -n 10 docker run --rm \
  --user "$(id -u):$(id -g)" \
  -v "$root":/w:ro -w /w/engine \
  -v "$cache/target":/target -v "$cache/cargo":/cargo \
  -e CARGO_HOME=/cargo -e CARGO_TARGET_DIR=/target -e HOME=/tmp \
  "$image" cargo clippy --all-targets --locked -- -D warnings
