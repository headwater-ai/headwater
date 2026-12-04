#!/bin/sh
# Measure what a live read of a sibling corpus would add to each verb.
#
#     sh tools/measure/sibling-corpus.sh [runs]
#
# #2219 lets a `harvests` entry name a corpus in the same repository and read
# it live, and it compares the identifier schemes of every corpus under the
# repository root. HW-DR-0127 owes a measurement of both costs against the
# performance targets of the engine architecture
# (docs/spec/engine-architecture.md). This script is the recorded command. It
# prints one line per figure, and HW-DR-0127 and HW-OBL-0006 quote them.
#
# The live read does not exist when this script is written, so two of its
# groups are proxies, and each line says so:
#
#   - The base figures: `headwater route`, `headwater check --strict` and the
#     edit hook's `headwater explain --json --paths-at-most 20`, each over this
#     repository. These are the rows a live read would add to. The corpus
#     line states the Markdown bytes under `docs/` beside the document count.
#   - The same corpus without its probe transcripts: `route` and the export
#     over a scratch copy of `.headwater/` and `docs/` that has no
#     `docs/probe-runs/`. The transcripts are most of the bytes and a small
#     part of the documents, so the pair of figures shows which of the two the
#     cost of a load follows. One engine reads both corpora.
#   - Deriving a sibling's export: `headwater export --format json` over this
#     repository, as if it were the sibling. It is an upper bound on a
#     derivation inside one process, because it also starts a process and
#     writes the artifact. It is the same walk, resolve and projection. The
#     same verb over a fixture corpus of two documents gives the floor. That
#     fixture declares two export profiles, so the run names one, as a live
#     entry names one.
#   - Finding every corpus: a search for `.headwater/taxonomy.lock`, three
#     ways. `git ls-files` over the index and the untracked files honors what
#     git ignores. `find` with no prune is the walk that enters an ignored
#     build directory. The script runs both over this repository and over a
#     scratch git tree of 5,000 and of 50,000 files, half of them under an
#     ignored `target/`. `HW_MEASURE_TARGET` names a real cargo target
#     directory, and the script then prices one `find` over it.
#   - The backlinks of a sibling (#2220), which is no proxy: the edit hook's
#     `explain` over a corpus B in a scratch git tree that holds two copies
#     of this corpus, at `services/b` and at `services/a`. In the tree
#     `alone`, the copy at `services/a` declares no entry, so `explain` in B
#     finds the corpora and reads one declaration for each. In the tree
#     `pointed`, the copy at `services/a` declares a live entry that names
#     `services/b`, so `explain` in B also loads it. The line states how many
#     siblings the answer lists and how many of them it could not read,
#     because an unread sibling is a load that stopped early.
#
# Each figure is user plus system CPU time, as `time -p` reports it for the
# process and every child it waited for, for the reason
# `tools/measure/large-governs.sh` states. One sample is the mean of a batch
# of runs, 10 by default and `HW_MEASURE_BATCH` otherwise. A figure is the
# median of `runs` samples, 10 by default. The script warms each command once
# before it measures. A figure under 1 ms prints with one decimal place. One
# run of each of the nine engine commands outside the batch states its exit
# status, and the script exits 1 when one of them is not 0, because a command that fails fast
# reads as a fast result. `tools/measure/sibling-corpus-fixtures.sh` holds that
# refusal and the refusal of an absent engine.
#
# The engine is the `dev-release` build of this checkout, and never `--release`
# (DEVELOPING.md says why). `HW_MEASURE_ENGINE` names another binary. The
# script deletes its scratch trees when it ends, unless `HW_MEASURE_KEEP` is
# set, and then it prints the path.
set -eu

repo=$(cd "$(dirname "$0")/../.." && pwd)
runs=${1:-10}
engine=${HW_MEASURE_ENGINE:-$repo/engine/target/dev-release/headwater}
if [ ! -x "$engine" ]; then
    printf 'sibling-corpus: no engine at %s. Build it with:\n  sh tools/hw-cargo build --profile dev-release -p headwater-cli --manifest-path engine/Cargo.toml --locked\n' "$engine" >&2
    exit 2
fi
fixture=$repo/engine/crates/cli/fixtures/answered-export
task='read a sibling corpus through a harvests entry'
document=docs/decisions/0009-multi-repository-corpora.md
profile=control

scratch=$(mktemp -d "${TMPDIR:-/tmp}/hw-sibling-corpus.XXXXXX")

# The CPU seconds of one run of the command, as user plus system time. The
# shape, and the reason for the batch, are those of `large-governs.sh`.
batch=${HW_MEASURE_BATCH:-10}
cpu() {
    /usr/bin/time -p sh -c 'k=$1; shift; i=0; while [ "$i" -lt "$k" ]; do "$@" > /dev/null 2>&1 || true; i=$((i + 1)); done' batch "$batch" "$@" 2> "$scratch/time" || true
    awk -v k="$batch" '$1 == "user" { u = $2 } $1 == "sys" { s = $2 } END { printf "%.5f\n", (u + s) / k }' "$scratch/time"
}

# The median of `runs` samples of the command, in milliseconds.
median() {
    "$@" > /dev/null 2>&1 || true
    : > "$scratch/samples"
    i=0
    while [ "$i" -lt "$runs" ]; do
        cpu "$@" >> "$scratch/samples"
        i=$((i + 1))
    done
    sort -n "$scratch/samples" | awk '{ v[NR] = $1 } END {
        m = (NR % 2) ? v[(NR + 1) / 2] : (v[NR / 2] + v[NR / 2 + 1]) / 2
        if (m * 1000 < 1) printf "%.1f\n", m * 1000
        else printf "%.0f\n", m * 1000
    }'
}

# The batch loop discards each exit status, so one run outside it states the
# status beside the figure.
status() {
    "$@" > /dev/null 2>&1 && printf '0' || printf '%s' "$?"
}

# The two searches, as scripts, so that `median` times a whole pipeline.
cat > "$scratch/find-git.sh" <<'EOF'
git -C "$1" ls-files --cached --others --exclude-standard | grep -c -E '(^|/)\.headwater/taxonomy\.lock$'
EOF
cat > "$scratch/find-walk.sh" <<'EOF'
find "$1" -type f -name taxonomy.lock -path '*/.headwater/taxonomy.lock' | wc -l
EOF

# A scratch git tree of `n` files: half tracked under `src/`, half under an
# ignored `target/`, and three corpora, one of them inside `target/`. So the
# search that honors the ignore file finds two, and the walk finds three.
grow() {
    tree=$scratch/tree-$1
    mkdir -p "$tree"
    awk -v n="$1" -v dir="$tree" 'BEGIN {
        half = int(n / 2)
        for (i = 0; i < n; i++) {
            top = (i < half) ? "src" : "target"
            sub_dir = sprintf("%s/%s/d%03d", dir, top, i % 100)
            if (!(sub_dir in made)) { system("mkdir -p " sub_dir); made[sub_dir] = 1 }
            path = sprintf("%s/f%05d.rs", sub_dir, i)
            printf "// file %d\n", i > path
            close(path)
        }
    }'
    for corpus in services/a services/b target/vendored; do
        mkdir -p "$tree/$corpus/.headwater"
        cp "$repo/.headwater/taxonomy.lock" "$tree/$corpus/.headwater/taxonomy.lock"
    done
    printf 'target/\n' > "$tree/.gitignore"
    git -C "$tree" init -q
    git -C "$tree" add -A
    printf '%s\n' "$tree"
}

"$engine" check --strict --root "$repo" > "$scratch/check.out" 2> "$scratch/check.err" || true
"$engine" export --format json --root "$repo" > "$scratch/export.json" 2> "$scratch/export.err" || true
"$engine" export --format json --profile "$profile" --root "$fixture" > "$scratch/fixture.json" 2> "$scratch/fixture.err" || true

# The corpus without its transcripts. The copy holds the declaration and the
# documents, which is all that `route` and `export` read.
bare=$scratch/bare
mkdir "$bare"
cp -R "$repo/.headwater" "$repo/docs" "$bare/"
rm -rf "$bare/docs/probe-runs"
"$engine" check --strict --root "$bare" > "$scratch/bare-check.out" 2> /dev/null || true
"$engine" export --format json --root "$bare" > "$scratch/bare.json" 2> "$scratch/bare.err" || true

# Two copies of this corpus as siblings in one git work tree, twice. The copy
# at `services/a` of the tree `pointed` declares a live entry that names
# `services/b`. It declares no anchor kind for the entry, so no edge of it
# binds there, and the cost is the load, which is what a sibling with edges
# pays too.
for pair in alone pointed; do
    for corpus in a b; do
        mkdir -p "$scratch/$pair/services/$corpus"
        cp -R "$repo/.headwater" "$repo/docs" "$scratch/$pair/services/$corpus/"
    done
    git init -q "$scratch/$pair"
done
printf '\nharvests:\n  b:\n    corpus: services/b\n    export: partner\n    resolver: live-b\n' >> "$scratch/pointed/services/a/.headwater/taxonomy.yml"
"$engine" explain --json --paths-at-most 20 "$document" --root "$scratch/alone/services/b" > "$scratch/alone.json" 2> /dev/null || true
"$engine" explain --json --paths-at-most 20 "$document" --root "$scratch/pointed/services/b" > "$scratch/pointed.json" 2> /dev/null || true
alone_listed=$(grep -c '"corpus":' "$scratch/alone.json" || true)
alone_unread=$(grep -c '"unread":' "$scratch/alone.json" || true)
pointed_listed=$(grep -c '"corpus":' "$scratch/pointed.json" || true)
pointed_unread=$(grep -c '"unread":' "$scratch/pointed.json" || true)
pair_corpora=$(sh "$scratch/find-git.sh" "$scratch/alone" || true)

files=$(awk '$2 == "files" && $3 == "under" { print $1; exit }' "$scratch/check.out")
typed=$(awk '$2 == "typed" && NF == 2 { print $1; exit }' "$scratch/check.out")
nodes=$(awk '$2 == "nodes:" { print $1; exit }' "$scratch/export.err")
edges=$(awk '$2 == "edges:" { print $1; exit }' "$scratch/export.err")
bytes=$(wc -c < "$scratch/export.json" | tr -d ' ')
fixture_nodes=$(awk '$2 == "nodes:" { print $1; exit }' "$scratch/fixture.err")
fixture_bytes=$(wc -c < "$scratch/fixture.json" | tr -d ' ')
tracked=$(git -C "$repo" ls-files | wc -l | tr -d ' ')
markdown=$(find "$repo/docs" -type f -name '*.md' -exec cat {} + | wc -c | tr -d ' ')
transcripts=$(find "$repo/docs/probe-runs" -type f -name '*.md' -exec cat {} + | wc -c | tr -d ' ')
bare_typed=$(awk '$2 == "typed" && NF == 2 { print $1; exit }' "$scratch/bare-check.out")
bare_markdown=$(find "$bare/docs" -type f -name '*.md' -exec cat {} + | wc -c | tr -d ' ')
bare_nodes=$(awk '$2 == "nodes:" { print $1; exit }' "$scratch/bare.err")
bare_edges=$(awk '$2 == "edges:" { print $1; exit }' "$scratch/bare.err")
bare_bytes=$(wc -c < "$scratch/bare.json" | tr -d ' ')
locks=$(sh "$scratch/find-git.sh" "$repo" || true)

route_status=$(status "$engine" route "$task" --root "$repo")
check_status=$(status "$engine" check --strict --root "$repo")
explain_status=$(status "$engine" explain --json --paths-at-most 20 "$document" --root "$repo")
export_status=$(status "$engine" export --format json --root "$repo")
fixture_status=$(status "$engine" export --format json --profile "$profile" --root "$fixture")
bare_route_status=$(status "$engine" route "$task" --root "$bare")
bare_export_status=$(status "$engine" export --format json --root "$bare")
alone_status=$(status "$engine" explain --json --paths-at-most 20 "$document" --root "$scratch/alone/services/b")
pointed_status=$(status "$engine" explain --json --paths-at-most 20 "$document" --root "$scratch/pointed/services/b")

route_ms=$(median "$engine" route "$task" --root "$repo")
check_ms=$(median "$engine" check --strict --root "$repo")
explain_ms=$(median "$engine" explain --json --paths-at-most 20 "$document" --root "$repo")
export_ms=$(median "$engine" export --format json --root "$repo")
fixture_ms=$(median "$engine" export --format json --profile "$profile" --root "$fixture")
bare_route_ms=$(median "$engine" route "$task" --root "$bare")
bare_export_ms=$(median "$engine" export --format json --root "$bare")
alone_ms=$(median "$engine" explain --json --paths-at-most 20 "$document" --root "$scratch/alone/services/b")
pointed_ms=$(median "$engine" explain --json --paths-at-most 20 "$document" --root "$scratch/pointed/services/b")
git_ms=$(median sh "$scratch/find-git.sh" "$repo")
walk_ms=$(median sh "$scratch/find-walk.sh" "$repo")
walk_files=$(find "$repo" -type f | wc -l | tr -d ' ')
walk_locks=$(sh "$scratch/find-walk.sh" "$repo" | tr -d ' ')

printf 'engine            %s\n' "$engine"
printf 'corpus            this repository: %s files under the corpus root, %s typed documents, %s bytes of Markdown under docs/, %s of them under docs/probe-runs/\n' "$files" "$typed" "$markdown" "$transcripts"
printf 'runs              median of %s warm samples, each the mean of %s runs, user+system CPU\n' "$runs" "$batch"
printf 'route             %s ms, exit %s (budget 100 ms)\n' "$route_ms" "$route_status"
printf 'check --strict    %s ms, exit %s (budget 1000 ms warm, 200 ms as the commit hook)\n' "$check_ms" "$check_status"
printf 'explain bounded   %s ms, exit %s (--paths-at-most 20, budget 200 ms as the edit hook)\n' "$explain_ms" "$explain_status"
printf 'export json       %s ms, exit %s (proxy for one sibling of this size: %s nodes, %s edges, %s bytes)\n' "$export_ms" "$export_status" "$nodes" "$edges" "$bytes"
printf 'export json       %s ms, exit %s (floor: the profile `%s` of a fixture corpus, %s nodes, %s bytes)\n' "$fixture_ms" "$fixture_status" "$profile" "$fixture_nodes" "$fixture_bytes"
printf 'route             %s ms, exit %s (this corpus without docs/probe-runs/: %s typed documents, %s bytes of Markdown under docs/)\n' "$bare_route_ms" "$bare_route_status" "$bare_typed" "$bare_markdown"
printf 'export json       %s ms, exit %s (this corpus without docs/probe-runs/: %s nodes, %s edges, %s bytes)\n' "$bare_export_ms" "$bare_export_status" "$bare_nodes" "$bare_edges" "$bare_bytes"
printf 'explain bounded   %s ms, exit %s (a copy of this corpus at services/b, %s typed documents, with %s corpora in its work tree and no live entry that names it: %s siblings listed, %s unread)\n' "$alone_ms" "$alone_status" "$typed" "$pair_corpora" "$alone_listed" "$alone_unread"
printf 'explain bounded   %s ms, exit %s (the same, and the copy at services/a declares a live entry that names it, so that copy is loaded: %s siblings listed, %s unread)\n' "$pointed_ms" "$pointed_status" "$pointed_listed" "$pointed_unread"
printf 'find corpora      %s ms (git ls-files, this repository: %s tracked files, %s locks)\n' "$git_ms" "$tracked" "$locks"
printf 'find corpora      %s ms (find, no prune, this repository: %s files, %s locks)\n' "$walk_ms" "$walk_files" "$walk_locks"

for n in 5000 50000; do
    tree=$(grow "$n")
    git_n=$(median sh "$scratch/find-git.sh" "$tree")
    walk_n=$(median sh "$scratch/find-walk.sh" "$tree")
    found_git=$(sh "$scratch/find-git.sh" "$tree" || true)
    found_walk=$(sh "$scratch/find-walk.sh" "$tree" | tr -d ' ')
    printf 'find corpora      %s ms (git ls-files, scratch tree of %s files, half ignored: %s locks)\n' "$git_n" "$n" "$found_git"
    printf 'find corpora      %s ms (find, no prune, scratch tree of %s files: %s locks)\n' "$walk_n" "$n" "$found_walk"
done

if [ -n "${HW_MEASURE_TARGET:-}" ]; then
    target_files=$(find "$HW_MEASURE_TARGET" -type f | wc -l | tr -d ' ')
    target_ms=$(median sh "$scratch/find-walk.sh" "$HW_MEASURE_TARGET")
    printf 'find corpora      %s ms (find, a cargo target directory of %s files)\n' "$target_ms" "$target_files"
fi

if [ -n "${HW_MEASURE_KEEP:-}" ]; then
    printf 'scratch           %s\n' "$scratch"
else
    rm -rf "$scratch"
fi

for code in "$route_status" "$check_status" "$explain_status" "$export_status" "$fixture_status" "$bare_route_status" "$bare_export_status" "$alone_status" "$pointed_status"; do
    if [ "$code" != 0 ]; then
        printf 'sibling-corpus: a measured command exited %s, so its figure is not a measurement\n' "$code" >&2
        exit 1
    fi
done
