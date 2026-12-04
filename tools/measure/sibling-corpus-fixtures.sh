#!/bin/sh
# Hold `sibling-corpus.sh` to its refusals.
#
#     sh tools/measure/sibling-corpus-fixtures.sh
#
# `sibling-corpus.sh` is worth its figures only if it does not print a fast
# failure as a fast result (HW-DR-0127). Its batch loop discards each exit
# status, so the script states the status of one run of each engine command
# and exits 1 when one is not 0. This script runs it twelve ways, each with one
# sample of one run, and fails when any one ends with the wrong exit status:
#
#   - over the engine of this checkout, and it must print every figure and
#     exit 0;
#   - over a path that holds no engine, and it must exit 2;
#   - over a stand-in that fails every command, and it must exit 1;
#   - over nine stand-ins, one for each engine command that the script
#     measures. Each fails that one command and runs the engine for every
#     other, and the script must exit 1 each time. A command is a verb and the
#     root it reads, because the script runs `route` over two roots, and
#     `export` and `explain` over three each. These cases are the ones that separate a gate on
#     every command from a gate on some of them.
#
# The run over the engine must also carry a number in every figure line and in
# every count of the corpus, export and search lines, so a parse that finds
# nothing fails a case.
#
# It needs the `dev-release` engine, and it names the build command when the
# engine is absent. No hook and no CI job runs it, because it runs the engine
# over this repository about ninety times.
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
chmod +x "$scratch/fails-all"

# A stand-in that fails one verb over one root and runs the engine otherwise.
# Every command of the script ends with `--root <path>`, so the last argument
# is the root, and the pattern is a `case` pattern over `<verb>:<root>`.
fails_one() {
    cat > "$scratch/$1" <<EOF
#!/bin/sh
for last; do :; done
case "\${1:-}:\$last" in
    $2) exit 1 ;;
esac
exec '$engine' "\$@"
EOF
    chmod +x "$scratch/$1"
}

expect engine 0 "$engine"
expect absent 2 "$scratch/no-engine-here"
expect fails-all 1 "$scratch/fails-all"
for case in "route:$repo" "check:$repo" "explain:$repo" "export:$repo" 'export:*/answered-export' 'route:*/bare' 'export:*/bare' 'explain:*/alone/services/b' 'explain:*/pointed/services/b'; do
    name=fails-$(printf '%s' "$case" | sed -e "s|$repo|repository|" -e 's|\*/||' -e 's|:|-|' -e 's|/|-|g')
    fails_one "$name" "$case"
    expect "$name" 1 "$scratch/$name"
    if ! grep -q 'a measured command exited' "$scratch/$name.err"; then
        printf 'FAIL  %s: the refusal does not say that a measured command failed\n' "$name"
        failed=1
    fi
done

# The run over the real engine prints every figure, and a figure line with no
# number is a parse that found nothing.
figures=$(grep -c -E '^(route|check --strict|explain bounded|export json|find corpora) +[0-9.]+ ms' "$scratch/engine.out" || true)
if [ "$figures" = 15 ]; then
    printf 'ok    figures: 15 lines carry a number\n'
else
    printf 'FAIL  figures: %s lines carry a number, and the case expects 15\n' "$figures"
    failed=1
fi

# Every count that a line states is a number. A parse that reads the wrong
# word prints an empty field, and the pattern for that line then finds nothing.
denominator() {
    if grep -q -E "$2" "$scratch/engine.out"; then
        printf 'ok    denominators, %s\n' "$1"
    else
        printf 'FAIL  denominators, %s: a count is empty\n' "$1"
        failed=1
    fi
}
denominator 'the corpus line' '^corpus +this repository: [0-9]+ files under the corpus root, [0-9]+ typed documents, [0-9]+ bytes of Markdown under docs/, [0-9]+ of them under'
denominator 'the proxy export' 'proxy for one sibling of this size: [0-9]+ nodes, [0-9]+ edges, [0-9]+ bytes\)'
denominator 'the floor export' 'of a fixture corpus, [0-9]+ nodes, [0-9]+ bytes\)'
denominator 'route without the transcripts' 'without docs/probe-runs/: [0-9]+ typed documents, [0-9]+ bytes of Markdown'
denominator 'the export without the transcripts' 'without docs/probe-runs/: [0-9]+ nodes, [0-9]+ edges, [0-9]+ bytes\)'
denominator 'explain with no sibling that points' 'at services/b, [0-9]+ typed documents, with [0-9]+ corpora in its work tree and no live entry that names it: 0 siblings listed, 0 unread\)'
denominator 'explain with a sibling that points' 'so that copy is loaded: [0-9]+ siblings listed, 0 unread\)'
denominator 'the search of this repository' 'this repository: [0-9]+ tracked files, [0-9]+ locks\)'

rm -rf "$scratch"
exit "$failed"
