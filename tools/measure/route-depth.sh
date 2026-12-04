#!/bin/sh
# Time `headwater route` on this repository, against its 100 ms target.
#
#     sh tools/measure/route-depth.sh [runs]
#
# #2225 made `route` read each Markdown file only to the end of its front
# matter. The route row of the performance targets in
# docs/spec/engine-architecture.md and the `headwater route` paragraph of
# docs/spec/ai-integration.md quote what this script prints. It prints three
# groups of figures:
#
#   - `route` over this repository, which is the figure the two pages quote.
#   - `route` over a scratch copy of `.headwater/` and `docs/`, before and
#     after 50 MB of body text is appended to one document of the copy. A
#     route that reads no body moves by noise, and the line states the move
#     against the 10 ms bar that #2225 set. A route that read every body
#     moved by about 8 ms for each MB.
#   - With `HW_MEASURE_BEFORE` naming another engine, such as a build of the
#     commit before the change, the same figures for that engine, so that a
#     before and an after come from one session on one host.
#
# Each figure comes in two measures. CPU is user plus system time, as
# `time -p` reports it, which is the measure the performance targets state.
# Wall is elapsed time, which is the measure the issue first quoted. One
# sample is the mean of a batch of runs, 10 by default and `HW_MEASURE_BATCH`
# otherwise. A figure is the median of `runs` samples, 10 by default. The
# script warms each command once before it measures. The shape is the one
# `tools/measure/sibling-corpus.sh` uses.
#
# One run of each engine command outside the batch states its exit status,
# and the script exits 1 when one of them is not 0, because a command that
# fails fast reads as a fast result. It exits 2 when the engine is absent.
# `tools/measure/route-depth-fixtures.sh` holds both refusals.
#
# The engine is the `dev-release` build of this checkout, and never
# `--release` (DEVELOPING.md says why). `HW_MEASURE_ENGINE` names another
# binary. The script deletes its scratch tree when it ends, unless
# `HW_MEASURE_KEEP` is set, and then it prints the path.
set -eu

repo=$(cd "$(dirname "$0")/../.." && pwd)
runs=${1:-10}
engine=${HW_MEASURE_ENGINE:-$repo/engine/target/dev-release/headwater}
before=${HW_MEASURE_BEFORE:-}
for binary in "$engine" ${before:+"$before"}; do
    if [ ! -x "$binary" ]; then
        printf 'route-depth: no engine at %s. Build it with:\n  sh tools/hw-cargo build --profile dev-release -p headwater-cli --manifest-path engine/Cargo.toml --locked\n' "$binary" >&2
        exit 2
    fi
done
task='rename docs/spec/check-layer.md'
grown=docs/spec/check-layer.md
growth=52428800
batch=${HW_MEASURE_BATCH:-10}

scratch=$(mktemp -d "${TMPDIR:-/tmp}/hw-route-depth.XXXXXX")
finish() {
    if [ -n "${HW_MEASURE_KEEP:-}" ]; then
        printf 'scratch           %s\n' "$scratch"
    else
        rm -rf "$scratch"
    fi
}

# The CPU and wall seconds of one batch of runs, divided by the batch, as two
# fields.
sample() {
    /usr/bin/time -p sh -c 'k=$1; shift; i=0; while [ "$i" -lt "$k" ]; do "$@" > /dev/null 2>&1 || true; i=$((i + 1)); done' batch "$batch" "$@" 2> "$scratch/time" || true
    awk -v k="$batch" '$1 == "real" { r = $2 } $1 == "user" { u = $2 } $1 == "sys" { s = $2 } END { printf "%.5f %.5f\n", (u + s) / k, r / k }' "$scratch/time"
}

# The median of `runs` samples, in milliseconds, as `<cpu> <wall>`.
median() {
    "$@" > /dev/null 2>&1 || true
    : > "$scratch/samples"
    i=0
    while [ "$i" -lt "$runs" ]; do
        sample "$@" >> "$scratch/samples"
        i=$((i + 1))
    done
    for field in 1 2; do
        cut -d ' ' -f "$field" "$scratch/samples" | sort -n | awk '{ v[NR] = $1 } END {
            m = (NR % 2) ? v[(NR + 1) / 2] : (v[NR / 2] + v[NR / 2 + 1]) / 2
            printf "%.1f\n", m * 1000
        }'
    done | paste -s -d ' ' -
}

# The batch loop discards each exit status, so one run outside it states it.
# It runs in a command substitution, so the caller sets `failed` from it.
failed=0
status() {
    "$@" > /dev/null 2>&1 && printf '0' || printf '%s' "$?"
}

# The copy holds the declaration and the documents, which is all `route`
# reads of a corpus.
copy=$scratch/copy
mkdir "$copy"
cp -R "$repo/.headwater" "$repo/docs" "$copy/"

typed=$("$engine" check --root "$repo" 2> /dev/null | awk '$2 == "typed" && NF == 2 { print $1; exit }' || true)
markdown=$(find "$repo/docs" -type f -name '*.md' -exec cat {} + | wc -c | tr -d ' ')
commit=$(git -C "$repo" rev-parse --short HEAD 2> /dev/null || printf 'unknown')

# One engine: this repository, then the copy before and after the growth.
measure() {
    label=$1
    binary=$2
    cp "$repo/$grown" "$copy/$grown"
    s_repo=$(status "$binary" route "$task" --root "$repo")
    m_repo=$(median "$binary" route "$task" --root "$repo")
    s_copy=$(status "$binary" route "$task" --root "$copy")
    m_copy=$(median "$binary" route "$task" --root "$copy")
    yes 'A sentence of body text that a route never reads, appended to measure it.' | head -c "$growth" >> "$copy/$grown"
    s_grown=$(status "$binary" route "$task" --root "$copy")
    m_grown=$(median "$binary" route "$task" --root "$copy")
    cp "$repo/$grown" "$copy/$grown"
    for code in "$s_repo" "$s_copy" "$s_grown"; do
        [ "$code" = 0 ] || failed=1
    done
    printf '%-17s %s\n' "$label" "$binary"
    printf '  route           %s ms CPU, %s ms wall, exit %s (this repository; target 100 ms CPU)\n' "${m_repo% *}" "${m_repo#* }" "$s_repo"
    printf '  route copy      %s ms CPU, %s ms wall, exit %s (.headwater/ and docs/ copied)\n' "${m_copy% *}" "${m_copy#* }" "$s_copy"
    printf '  route grown     %s ms CPU, %s ms wall, exit %s (the copy with %s bytes appended to %s)\n' "${m_grown% *}" "${m_grown#* }" "$s_grown" "$growth" "$grown"
    awk -v a="${m_copy% *}" -v b="${m_grown% *}" -v t="${m_repo% *}" 'BEGIN {
        d = b - a
        printf "  body growth     %+.1f ms CPU for 50 MB (bar: under 10 ms)\n", d
        printf "  target          %s\n", (t <= 100) ? sprintf("met: %.1f ms CPU against 100 ms", t) : sprintf("missed by %.1f ms CPU (%.1f ms against 100 ms)", t - 100, t)
    }'
}

printf 'commit            %s\n' "$commit"
printf 'corpus            this repository: %s typed documents, %s bytes of Markdown under docs/\n' "$typed" "$markdown"
printf 'runs              median of %s warm samples, each the mean of %s runs; task "%s"\n' "$runs" "$batch" "$task"
measure after "$engine"
if [ -n "$before" ]; then
    measure before "$before"
fi
finish
exit "$failed"
