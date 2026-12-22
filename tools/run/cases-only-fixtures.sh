#!/bin/sh
# What holds `tools/run/cases-only.sh`: it passes a push that changed cases
# and fixtures alone, and every other reading sends the branch to a verify.
#
# Run it from anywhere:
#     sh tools/run/cases-only-fixtures.sh
#
# It needs no network and no token: `gh` on `PATH` is a fake that answers the
# compare endpoint from `STATUS`, `BEHIND` and `FILES`.

set -u

root=$(cd "$(dirname "$0")/../.." && pwd)
tool="$root/tools/run/cases-only.sh"

scratch=$(mktemp -d) || exit 1
trap 'rm -rf "$scratch"' EXIT HUP INT TERM

passed=0
failed=0
pass() { printf 'ok   %s\n' "$1"; passed=$((passed + 1)); }
fail() { printf 'FAIL %s\n  %s\n' "$1" "$2"; failed=$((failed + 1)); }
same() {
    if [ "$2" = "$3" ]; then pass "$1"; else fail "$1" "expected \`$2\`, got \`$3\`"; fi
}

mkdir -p "$scratch/bin"
cat > "$scratch/bin/gh" <<'FAKE'
#!/bin/sh
printf '%s\n' "$*" >> "$LOG"
case "$*" in
    *"repos/headwater-ai/headwater/compare/"*)
        [ "${GH_EMPTY:-}" = 1 ] && exit 1
        if [ -n "${COUNT:-}" ]; then n=$COUNT; else n=$(printf '%s\n' "$FILES" | grep -c .); fi
        printf '%s %s %s\n' "$STATUS" "$BEHIND" "$n"
        [ -n "$FILES" ] && printf '%s\n' "$FILES"
        exit 0 ;;
    *) exit 1 ;;
esac
FAKE
chmod +x "$scratch/bin/gh"
export LOG="$scratch/log"
a=0123456789abcdef0123456789abcdef01234567
b=89abcdef0123456789abcdef0123456789abcdef

run() {
    : > "$LOG"
    PATH="$scratch/bin:$PATH" STATUS="${STATUS:-ahead}" BEHIND="${BEHIND:-0}" FILES="${FILES:-}" \
        COUNT="${COUNT:-}" GH_EMPTY="${GH_EMPTY:-}" sh "$tool" "$@"
}
nl='
'

printf '# a push of cases and fixtures alone passes\n'
out=$(FILES="engine/crates/check/tests/scope.rs${nl}engine/crates/check/fixtures/scope/a.md${nl}tools/run/ci-done-fixtures.sh${nl}.claude/agents/fixtures.sh${nl}docs/taxonomies/design-spec/fixtures/n8n/x.yml" run $a $b 2>&1); status=$?
same 'an integration test, a crate fixture, two shell suites and a fixture tree: exit 0' 0 "$status"
same '  and the line counts them and names both commits' "CASES-ONLY: 5 files, $a..$b" "$out"
same '  and the comparison asked is verified...new' 1 "$(grep -c "compare/$a\.\.\.$b" "$LOG")"

printf '\n# one file that is not a case sends the branch to a verify\n'
out=$(FILES="engine/crates/check/tests/scope.rs${nl}engine/crates/check/src/scope.rs" run $a $b 2>&1); status=$?
same 'a source file beside a test: exit 1' 1 "$status"
same '  and the line names the source file alone' 'NOT-CASES-ONLY: engine/crates/check/src/scope.rs' "$out"
out=$(FILES="tools/run/ci-done.sh${nl}docs/spec/check-layer.md" run $a $b 2>&1); status=$?
same 'a script and a document: both are named' 'NOT-CASES-ONLY: tools/run/ci-done.sh, docs/spec/check-layer.md' "$out"
out=$(FILES="engine/crates/check/src/tests/helper.rs" run $a $b 2>&1); status=$?
same 'a tests directory under src is not a crate'"'"'s tests directory' 1 "$status"
out=$(FILES="tools/run/fixtures-of-nothing.sh" run $a $b 2>&1); status=$?
same 'a script whose name only starts with fixtures is not a suite' 1 "$status"

printf '\n# every doubt is exit 1\n'
out=$(STATUS=diverged BEHIND=3 FILES="engine/crates/check/tests/scope.rs" run $a $b 2>&1); status=$?
same 'a new head that is behind the verified commit: exit 1' 1 "$status"
same '  and the line says why' 1 "$(printf '%s\n' "$out" | grep -c 'is not ahead of .* alone (status diverged, behind by 3)')"
out=$(STATUS=identical run $a $a 2>&1); status=$?
same 'the same commit: exit 1' 1 "$status"
out=$(STATUS=ahead FILES='' run $a $b 2>&1); status=$?
same 'ahead with no changed file: exit 1' "1|NOT-CASES-ONLY: no file differs between $a and $b" "$status|$out"
out=$(COUNT=300 FILES="engine/crates/check/tests/scope.rs" run $a $b 2>&1); status=$?
same 'a comparison at the 300-file limit: exit 1' 1 "$status"
same '  and the line says the list stops there' 1 "$(printf '%s\n' "$out" | grep -c 'lists no more than 300')"

printf '\n# an answer that cannot be read, and a refused argument, are exit 2\n'
out=$(GH_EMPTY=1 run $a $b 2>&1); status=$?
same 'an empty answer from GitHub: exit 2' 2 "$status"
same '  and the line says it is an error and not a verdict' 1 "$(printf '%s\n' "$out" | grep -c 'an error and not a verdict')"
: > "$LOG"
PATH="$scratch/bin:$PATH" sh "$tool" $a >/dev/null 2>&1; status=$?
same 'one argument is a usage error' 2 "$status"
PATH="$scratch/bin:$PATH" sh "$tool" $a HEAD >/dev/null 2>&1; status=$?
same 'a sha that is not hex is refused' 2 "$status"
PATH="$scratch/bin:$PATH" sh "$tool" abc $b >/dev/null 2>&1; status=$?
same 'a sha under seven digits is refused' 2 "$status"
same '  and gh was never called' 0 "$(grep -c . "$LOG")"

printf '\n%s passed, %s failed\n' "$passed" "$failed"
[ "$failed" -eq 0 ]
