#!/bin/sh
# Hold `sibling-corpus.sh` to its refusals.
#
#     sh tools/measure/sibling-corpus-fixtures.sh
#
# `sibling-corpus.sh` is worth its figures only if it does not print a fast
# failure as a fast result (HW-DR-0127). Its batch loop discards each exit
# status, so the script states the status of one run of each engine command
# and exits 1 when one is not 0. This script runs it four ways, each with one
# sample of one run, and fails when any one ends with the wrong exit status:
#
#   - over the engine of this checkout, and it must print every figure and
#     exit 0;
#   - over a path that holds no engine, and it must exit 2;
#   - over a stand-in that fails every command, and it must exit 1;
#   - over a stand-in that fails `export` alone and runs the engine for every
#     other verb, and it must exit 1. This case is the one that separates a
#     gate on every command from a gate on the first.
#
# It needs the `dev-release` engine, and it names the build command when the
# engine is absent. No hook and no CI job runs it, because it times the engine
# over this repository five times.
set -eu

repo=$(cd "$(dirname "$0")/../.." && pwd)
engine=${HW_MEASURE_ENGINE:-$repo/engine/target/dev-release/headwater}
if [ ! -x "$engine" ]; then
    printf 'sibling-corpus-fixtures: no engine at %s. Build it with:\n  sh tools/hw-cargo build --profile dev-release -p headwater-cli --manifest-path engine/Cargo.toml --locked\n' "$engine" >&2
    exit 2
fi

scratch=$(mktemp -d "${TMPDIR:-/tmp}/hw-sibling-corpus-fixtures.XXXXXX")
failed=0

# Run the script over one engine and compare its exit status with the one the
# case expects.
expect() {
    name=$1
    want=$2
    stand_in=$3
    got=0
    HW_MEASURE_ENGINE=$stand_in HW_MEASURE_BATCH=1 sh "$repo/tools/measure/sibling-corpus.sh" 1 > "$scratch/$name.out" 2> "$scratch/$name.err" || got=$?
    if [ "$got" = "$want" ]; then
        printf 'ok    %s: exit %s\n' "$name" "$got"
    else
        printf 'FAIL  %s: exit %s, and the case expects %s\n' "$name" "$got" "$want"
        failed=1
    fi
}

cat > "$scratch/fails-all" <<'EOF'
#!/bin/sh
exit 1
EOF
cat > "$scratch/fails-export" <<EOF
#!/bin/sh
if [ "\${1:-}" = export ]; then
    exit 1
fi
exec '$engine' "\$@"
EOF
chmod +x "$scratch/fails-all" "$scratch/fails-export"

expect engine 0 "$engine"
expect absent 2 "$scratch/no-engine-here"
expect fails-all 1 "$scratch/fails-all"
expect fails-export 1 "$scratch/fails-export"

# The run over the real engine prints every figure, and a figure line with no
# number is a parse that found nothing.
figures=$(grep -c -E '^(route|check --strict|explain bounded|export json|find corpora) +[0-9.]+ ms' "$scratch/engine.out" || true)
if [ "$figures" = 11 ]; then
    printf 'ok    figures: 11 lines carry a number\n'
else
    printf 'FAIL  figures: %s lines carry a number, and the case expects 11\n' "$figures"
    failed=1
fi
if grep -q -E 'typed documents, [0-9]+ bytes of Markdown under docs/, [0-9]+ of them' "$scratch/engine.out" && grep -q -E '[0-9]+ nodes, [0-9]+ edges, [0-9]+ bytes' "$scratch/engine.out"; then
    printf 'ok    denominators: the corpus line and the export line carry their counts\n'
else
    printf 'FAIL  denominators: a count is empty in the corpus line or the export line\n'
    failed=1
fi

rm -rf "$scratch"
exit "$failed"
