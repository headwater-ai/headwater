#!/bin/sh
# Hold `route-depth.sh` to its refusals.
#
#     sh tools/measure/route-depth-fixtures.sh
#
# `route-depth.sh` is worth its figures only if it does not print a fast
# failure as a fast result (#2225). Its batch loop discards each exit status,
# so the script states the status of one run of each engine command and exits
# 1 when one is not 0. This script runs it six ways, each with one sample of
# one run, and fails when any one ends with the wrong exit status:
#
#   - over the engine of this checkout, and it must exit 0 and print a number
#     in every figure line;
#   - over a path that holds no engine, and it must exit 2;
#   - with `HW_MEASURE_BEFORE` naming a path that holds no engine, and it must
#     exit 2;
#   - over a stand-in that fails every command, and it must exit 1;
#   - over two stand-ins, one that fails `route` over this repository alone
#     and one that fails it over the scratch copy alone, and it must exit 1
#     each time. These two separate a gate on every command from a gate on
#     some of them.
#
# It needs the `dev-release` engine, and it names the build command when the
# engine is absent. No hook and no CI job runs it, because each case copies
# `docs/` and appends 50 MB to one file of the copy.
set -eu

repo=$(cd "$(dirname "$0")/../.." && pwd)
engine=${HW_MEASURE_ENGINE:-$repo/engine/target/dev-release/headwater}
if [ ! -x "$engine" ]; then
    printf 'route-depth-fixtures: no engine at %s. Build it with:\n  sh tools/hw-cargo build --profile dev-release -p headwater-cli --manifest-path engine/Cargo.toml --locked\n' "$engine" >&2
    exit 2
fi

scratch=$(mktemp -d "${TMPDIR:-/tmp}/hw-route-depth-fixtures.XXXXXX")
failed=0

# Run the script once and compare its exit status with the one the case
# expects. The arguments after the third are the environment of the run.
expect() {
    name=$1
    want=$2
    stand_in=$3
    shift 3
    got=0
    env HW_MEASURE_ENGINE="$stand_in" HW_MEASURE_BATCH=1 "$@" sh "$repo/tools/measure/route-depth.sh" 1 > "$scratch/$name.out" 2> "$scratch/$name.err" || got=$?
    if [ "$got" = "$want" ]; then
        printf 'ok    %s: exit %s\n' "$name" "$got"
    else
        printf 'FAIL  %s: exit %s, and the case expects %s\n' "$name" "$got" "$want"
        failed=1
    fi
}

printf '#!/bin/sh\nexit 1\n' > "$scratch/fails-all"
chmod +x "$scratch/fails-all"

# A stand-in that fails `route` over one root and runs the engine otherwise.
# Every command of the script ends with `--root <path>`, so the last argument
# is the root, and the pattern is a `case` pattern over `<verb>:<root>`.
fails_one() {
    printf '#!/bin/sh\nfor last; do :; done\ncase "${1:-}:$last" in\n    %s) exit 1 ;;\nesac\nexec %s "$@"\n' "$2" "'$engine'" > "$scratch/$1"
    chmod +x "$scratch/$1"
}
fails_one fails-repo "route:$repo"
fails_one fails-copy "route:*/copy"

expect engine 0 "$engine"
expect absent 2 "$scratch/no-engine-here"
expect before-absent 2 "$engine" HW_MEASURE_BEFORE="$scratch/no-engine-here"
expect fails-all 1 "$scratch/fails-all"
expect fails-repo 1 "$scratch/fails-repo"
expect fails-copy 1 "$scratch/fails-copy"

# Every figure line of the run over the engine carries a number, so a parse
# that finds nothing fails a case.
for line in 'route  ' 'route copy' 'route grown' 'body growth' 'target'; do
    if ! grep -E "^  $line.* [-+]?[0-9]+\.[0-9]" "$scratch/engine.out" > /dev/null; then
        printf 'FAIL  engine: no figure on the line "%s"\n' "$line"
        failed=1
    fi
done
if ! grep -E '^corpus .* [0-9]+ typed documents, [0-9]+ bytes' "$scratch/engine.out" > /dev/null; then
    printf 'FAIL  engine: the corpus line carries no count\n'
    failed=1
fi

rm -rf "$scratch"
exit "$failed"
