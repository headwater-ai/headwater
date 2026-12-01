#!/bin/sh
# Hold `spec-count-sentences.py` to the filter HW-OBL-0143 states and to its
# comparison against the ledger.
#
#     sh tools/measure/spec-count-sentences-fixtures.sh
#
# The instrument is worth its ledger only if `--compare` finds what the ledger
# does not hold: a counted sentence nobody checked, a row whose sentence is
# gone, and a row still marked `unchecked` (#1521). This script plants a
# `docs/spec/` in a scratch directory and runs the instrument over it:
#
#   - over a corpus that holds each of those three, plus a table row and a
#     fenced block that each say "the four formats": `--compare` must exit 1,
#     name exactly the three, and name neither the table row nor the fence;
#   - over the same corpus with every candidate classified: it must exit 0;
#   - with `--part`, which must limit the comparison to the parts it names;
#   - without `--compare`, which must print the three nested counts of the
#     filter and every candidate, and no sentence that fails a filter;
#   - over a ledger with a verdict outside the six, or a row with no source,
#     which must refuse with exit 2.
#
# It needs only `python3`. No hook and no CI job runs it, because the ledger is
# a measurement record and not a gate.
set -eu

repo=$(cd "$(dirname "$0")/../.." && pwd)
tool=$repo/tools/measure/spec-count-sentences.py
scratch=$(mktemp -d "${TMPDIR:-/tmp}/hw-spec-count-fixtures.XXXXXX")
corpus=$scratch/corpus
mkdir -p "$corpus/docs/spec"

# a.md: one candidate the ledger lacks, one candidate marked unchecked, one
# candidate that holds, a table row and a fence that must be skipped, and two
# sentences that each fail one filter.
cat > "$corpus/docs/spec/a.md" <<'EOF'
---
summary: Matter: the four formats of the front matter.
---

# Part A

The adapter ships the four formats that the renderer names. Its three rules read the lock. Four formats exist anyway.

They agree on the two of them, and nothing else is said. The two verbs that write the lock are `new` and `resolve`.

| Table: the four formats of the table. | x |
|---|---|

```
Fence: the four formats of the fence.
```

~~~
Tilde: the four formats of the tilde fence.
~~~
EOF

# b.md: one candidate that holds.
cat > "$corpus/docs/spec/b.md" <<'EOF'
# Part B

Both streams carry the account, and the two streams never mix.

They both name a kind.
EOF

tab=$(printf '\t')
header="file${tab}sentence${tab}verdict${tab}source"

# The ledger of the first case: the adapter sentence is missing, the three-rules
# sentence is unchecked, and a b.md row names a sentence that is gone.
cat > "$scratch/partial.tsv" <<EOF
$header
a.md${tab}Its three rules read the lock.${tab}unchecked${tab}
a.md${tab}The two verbs that write the lock are \`new\` and \`resolve\`.${tab}holds${tab}the verbs list
b.md${tab}Both streams carry the account, and the two streams never mix.${tab}anaphora${tab}the same sentence
b.md${tab}They both name a kind.${tab}holds${tab}the kinds list
b.md${tab}The two verbs are gone.${tab}holds${tab}nothing now
EOF

# The ledger of the second case: every candidate classified, nothing extra.
cat > "$scratch/full.tsv" <<EOF
$header
a.md${tab}The adapter ships the four formats that the renderer names.${tab}holds${tab}adapter Format enum
a.md${tab}Its three rules read the lock.${tab}fixed${tab}check/src rule table
a.md${tab}The two verbs that write the lock are \`new\` and \`resolve\`.${tab}holds${tab}the verbs list
b.md${tab}Both streams carry the account, and the two streams never mix.${tab}anaphora${tab}the same sentence
b.md${tab}They both name a kind.${tab}holds${tab}the kinds list
EOF

# A `fixed` row whose rewrite removed the count: the sentence is no candidate,
# and the row stands while the sentence stands in the part.
cat > "$corpus/docs/spec/c.md" <<'EOF'
# Part C

The rule above holds for `check` and `gate`. Nothing else is counted here.
EOF
cp "$scratch/full.tsv" "$scratch/fixed.tsv"
printf 'c.md\tThe rule above holds for `check` and `gate`.\tfixed\tthe paragraph that names them\n' >> "$scratch/fixed.tsv"
cp "$scratch/fixed.tsv" "$scratch/fixed-gone.tsv"
printf 'c.md\tThe rule above holds for `check`, `gate` and `stale`.\tfixed\tthe paragraph that names them\n' >> "$scratch/fixed-gone.tsv"
# Only a `fixed` row may stand on prose: a `holds` row on a sentence that is no
# candidate is gone, whether or not the sentence stands.
printf 'c.md\tNothing else is counted here.\tholds\tnothing\n' >> "$scratch/fixed-gone.tsv"

cat > "$scratch/bad-verdict.tsv" <<EOF
$header
a.md${tab}Its three rules read the lock.${tab}probably${tab}a guess
EOF

cat > "$scratch/no-source.tsv" <<EOF
$header
a.md${tab}Its three rules read the lock.${tab}holds${tab}
EOF

failed=0
fail() {
    printf 'FAIL  %s: %s\n' "$1" "$2"
    sed 's/^/      out: /' "$scratch/out"
    sed 's/^/      err: /' "$scratch/err"
    failed=$((failed + 1))
}

# run <name> <expected exit> <args...>: run the instrument and check its exit.
run() {
    name=$1
    want=$2
    shift 2
    got=0
    python3 -I "$tool" --root "$corpus" "$@" > "$scratch/out" 2> "$scratch/err" || got=$?
    if [ "$got" -ne "$want" ]; then
        fail "$name" "exit $got, expected $want"
        return 1
    fi
    return 0
}

# has <name> <fixed string>: the output holds the line.
has() {
    if ! grep -qxF -- "$2" "$scratch/out"; then
        fail "$1" "no line \`$2\`"
    fi
}

# lacks <name> <fixed string>: no line of the output or the error holds it.
lacks() {
    if grep -qF -- "$2" "$scratch/out" "$scratch/err"; then
        fail "$1" "\`$2\` appears"
    fi
}

# lines <name> <count>: the output has exactly that many lines.
lines() {
    n=$(wc -l < "$scratch/out" | tr -d ' ')
    if [ "$n" -ne "$2" ]; then
        fail "$1" "$n lines, expected $2"
    fi
}

ok() { [ "$failed" -ne "$before" ] || printf 'ok    %s\n' "$1"; }

# 1. The decisive case: exactly the three findings, and no table row or fence.
before=$failed
if run partial 1 --compare "$scratch/partial.tsv"; then
    has partial "missing${tab}a.md${tab}The adapter ships the four formats that the renderer names."
    has partial "gone${tab}b.md${tab}The two verbs are gone."
    has partial "unchecked${tab}a.md${tab}Its three rules read the lock."
    lines partial 3
    lacks partial "Table:"
    lacks partial "Fence:"
    lacks partial "Tilde:"
    lacks partial "Matter:"
fi
ok partial

# 2. Every candidate classified: nothing to name.
before=$failed
if run full 0 --compare "$scratch/full.tsv"; then
    lines full 0
fi
[ "$failed" -ne "$before" ] || printf 'ok    full\n'

# 3. `--part` limits both sides of the comparison.
before=$failed
if run part 1 --compare "$scratch/partial.tsv" --part a.md; then
    has part "missing${tab}a.md${tab}The adapter ships the four formats that the renderer names."
    has part "unchecked${tab}a.md${tab}Its three rules read the lock."
    lines part 2
    lacks part "b.md"
fi
if run part-b 1 --compare "$scratch/partial.tsv" --part docs/spec/b.md; then
    has part-b "gone${tab}b.md${tab}The two verbs are gone."
    lines part-b 1
fi
[ "$failed" -ne "$before" ] || printf 'ok    part\n'

# 4. A `fixed` row needs its sentence in the part, not in the population.
before=$failed
if run fixed 0 --compare "$scratch/fixed.tsv"; then
    lines fixed 0
fi
if run fixed-gone 1 --compare "$scratch/fixed-gone.tsv"; then
    has fixed-gone "gone${tab}c.md${tab}The rule above holds for \`check\`, \`gate\` and \`stale\`."
    has fixed-gone "gone${tab}c.md${tab}Nothing else is counted here."
    lines fixed-gone 2
fi
[ "$failed" -ne "$before" ] || printf 'ok    fixed\n'

# 5. The listing: three nested counts, then every candidate and nothing else.
# Sentences with a number word: the adapter, three-rules, "Four formats exist",
# "They agree on the two of them", the two verbs, and the b.md sentence = 6.
# "They both name a kind" makes 7, and it holds `both` as the only number word.
# Following a determiner: all but "Four formats exist" = 6.
# Naming an enumerable noun: all but "They agree on the two of them" = 5.
before=$failed
if run list 0; then
    has list "sentences with a number word: 7"
    has list "following a determiner: 6"
    has list "naming an enumerable noun: 5"
    has list "a.md${tab}The adapter ships the four formats that the renderer names."
    has list "a.md${tab}Its three rules read the lock."
    has list "a.md${tab}The two verbs that write the lock are \`new\` and \`resolve\`."
    has list "b.md${tab}Both streams carry the account, and the two streams never mix."
    has list "b.md${tab}They both name a kind."
    lines list 8
    lacks list "Four formats exist"
    lacks list "They agree"
    lacks list "Table:"
    lacks list "Fence:"
    lacks list "Tilde:"
    lacks list "Matter:"
fi
[ "$failed" -ne "$before" ] || printf 'ok    list\n'

# 6. A malformed ledger is refused, not read.
before=$failed
run bad-verdict 2 --compare "$scratch/bad-verdict.tsv" || true
run no-source 2 --compare "$scratch/no-source.tsv" || true
[ "$failed" -ne "$before" ] || printf 'ok    malformed\n'

# 7. The blind spots HW-OBL-0143 records: `file` is not an enumerable noun,
# and a count in digits is no number word. Neither sentence is a candidate.
before=$failed
blind="$scratch/blind"
mkdir -p "$blind/docs/spec"
printf '# Blind\n\nThe three files sit beside the lock. The 3 rules read the lock.\n' > "$blind/docs/spec/d.md"
got=0
python3 -I "$tool" --root "$blind" > "$scratch/out" 2> "$scratch/err" || got=$?
if [ "$got" -ne 0 ]; then
    fail blind "exit $got, expected 0"
else
    has blind "sentences with a number word: 1"
    has blind "following a determiner: 1"
    has blind "naming an enumerable noun: 0"
    lines blind 3
fi
[ "$failed" -ne "$before" ] || printf 'ok    blind\n'

rm -rf "$scratch"
[ "$failed" -eq 0 ]
