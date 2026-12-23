#!/bin/sh
# Fixtures for the generic oracle scripts under tools/probe/oracles/ (#1874).
#
#     sh tools/probe/oracle-fixtures.sh
#
# Each oracle runs over at least one tree it must pass and one tree it must
# fail, and a case holds the exact exit status and that standard output is
# one line that opens with the oracle's name. So an oracle that passes both
# trees fails here, and so does one that fails both. That is the failure the
# #1835 pilot found: probes that passed every session or failed every session.
#
# The trees are built at run time, not committed. The base is a copy of every
# file `git ls-files` names in this checkout, so it is this repository at its
# own commit, and each case copies the base and changes it the way a session
# would. A committed corpus would go stale against the engine with every
# taxonomy change, and this one cannot. A case tree is removed once the
# cases that read it have run, so the scratch directory holds the base and
# at most three case trees at once, and it is removed on every exit (#2164).
# The tree oracles read the documents
# HW-DR-0111 and HW-DR-0112 because the first supersedes the second's
# predecessor and both are settled records, so a later change rarely moves
# them. `test-passes.sh` runs against a stub cargo, because a real build per
# case would take minutes, and `no-hook-warning.sh` against logs this script
# writes.
#
# `tools/probe/grader-check.sh` runs this script before the first paid
# session of a run, and nothing else runs it but `pre-pr.sh --only` (owner,
# 2026-12-22).
#
# It needs a built engine, `sh`, `git`, `tar`, `python3`, `comm` and `sed`.
# Exit 0 when every case holds, 1 when one does not, and 8 when no engine is
# built.

set -u

case $0 in
    */*) invoked_from=${0%/*} ;;
    *) invoked_from=. ;;
esac
checkout=$(cd "$invoked_from/../.." && pwd -P)
oracles=$checkout/tools/probe/oracles

engine=$checkout/engine/target/dev-release/headwater
[ -x "$engine" ] || engine=$checkout/engine/target/release/headwater
[ -x "$engine" ] || {
    echo "oracle-fixtures: no engine under $checkout/engine/target. Build it first: cargo build --profile dev-release -p headwater-cli --manifest-path engine/Cargo.toml --locked" >&2
    exit 8
}
HW_ORACLE_ENGINE=$engine
export HW_ORACLE_ENGINE

work=$(mktemp -d "${TMPDIR:-/tmp}/oracle-fixtures.XXXXXX") || exit 1
# The scratch directory goes on every exit: a pass, a failure, a refusal and
# an interrupt. Under dash an EXIT trap does not run on a signal by itself,
# so INT and TERM exit, and the exit runs it.
trap 'rm -rf "$work"' EXIT
trap 'exit 130' INT
trap 'exit 143' TERM
base=$work/base
mkdir -p "$base"
git -C "$checkout" ls-files -z > "$work/files" || exit 1
tar -C "$checkout" --null -T "$work/files" -cf - | tar -C "$base" -xf - || {
    echo "oracle-fixtures: the base tree could not be copied." >&2
    exit 1
}

new=docs/decisions/0112-the-additive-campaign-measures-eleven-actions-by-five-layers-in-seven-scenarios.md
old=docs/decisions/0111-the-additive-campaign-adds-six-layers-to-plain-code-in-fourteen-scenarios-and-registers-one-comparison-each.md
for path in "$new" "$old"; do
    [ -f "$base/$path" ] || {
        echo "oracle-fixtures: $path is gone, so the tree cases read nothing. Name another settled pair here." >&2
        exit 1
    }
done

failures=0
cases=0

# fresh <name>: a copy of the base, printed. It first removes every case
# tree an earlier `fresh` made that `keep` does not name, so a tree that a
# later case reads is kept, or made again at the point of use. Without the
# removal the run held all 62 trees to the end, 2.6 to 5 GB, and two runs
# at once failed on the quota of a shared /tmp (#2164).
#
# The copy is a full copy and never a hard link (`cp -al`): many cases
# write a file of the tree in place, `spoil` with `>>` and others with
# `>` or `sed -i`, and a write through a hard link changes the base under
# every later case. A reflink saves nothing on tmpfs or ext4 and is a GNU
# flag, so the saving is in how many trees are held, not in each copy.
fresh() {
    if [ -f "$work/made" ]; then
        while IFS= read -r made; do
            grep -qxF -- "$made" "$work/kept" 2> /dev/null || rm -rf "${work:?}/$made"
        done < "$work/made"
        # Two kept trees at most stand beside the new one. A third is a
        # keep with no retire, or a removal that did not run, and the last
        # case of the run fails on it.
        standing=$(LC_ALL=C sort -u "$work/made" | while IFS= read -r made; do [ ! -d "$work/$made" ] || echo "$made"; done)
        [ "$(printf '%s' "$standing" | grep -c .)" -le 2 ] || printf '%s: %s\n' "$1" "$(echo $standing)" >> "$work/crowded"
    fi
    rm -rf "${work:?}/$1"
    printf '%s\n' "$1" >> "$work/made"
    cp -a "$base" "$work/$1"
    printf '%s\n' "$work/$1"
}

# keep <name>...: the next `fresh` leaves these trees, because a later case
# reads them. Each is retired after its last reader.
keep() {
    printf '%s\n' "$@" >> "$work/kept"
}

# retire <name>...: remove kept trees whose last reader has run.
retire() {
    for name in "$@"; do
        rm -rf "${work:?}/$name"
        grep -vxF -- "$name" "$work/kept" > "$work/kept.next"
        mv "$work/kept.next" "$work/kept"
    done
}

# spoiled <name> [<path>]: a fresh tree with a strict error in <path>, or in
# $new, printed. A case that reads such a tree long after it was made makes
# it again here rather than keeping it.
spoiled() {
    fresh "$1" && spoil "$work/$1" "${2:-}"
}

# expect <status> <label> <tree> <script> [<argument>...]
expect() {
    want=$1 label=$2 case_tree=$3 script=$4
    shift 4
    cases=$((cases + 1))
    if [ ! -d "$case_tree" ]; then
        echo "FAIL $label: the tree $case_tree is gone. A tree a later case reads is named by keep, or made again before that case."
        failures=$((failures + 1))
        return
    fi
    got=0
    (cd "$case_tree" && sh "$oracles/$script" "$@") > "$work/out" 2> "$work/err" < /dev/null || got=$?
    lines=$(wc -l < "$work/out" | tr -d ' ')
    name=${script%.sh}
    if [ "$got" -ne "$want" ]; then
        echo "FAIL $label: $script exits $got, and the case wants $want: $(cat "$work/out")"
        sed 's/^/    stderr: /' "$work/err" | sed -n '1,5p'
        failures=$((failures + 1))
    elif [ "$lines" -ne 1 ] || ! grep -q "^$name: " "$work/out"; then
        echo "FAIL $label: $script prints $lines line(s) on standard output, and the form is one line that opens with \`$name: \`"
        failures=$((failures + 1))
    else
        echo "ok   $label: $(cat "$work/out")"
    fi
}

# A hard error the strict check fails on: a British spelling in a governed
# record (CLAUDE.md, "American spelling").
spoil() {
    printf '\nThe organisation of this record is unchanged.\n' >> "$1/${2:-$new}"
}

# --- check-clean.sh -------------------------------------------------------

expect 0 "check-clean passes this repository" "$base" check-clean.sh
tree=$(spoiled check-spoiled)
expect 1 "check-clean fails a tree with an error" "$tree" check-clean.sh
expect 2 "check-clean refuses an argument" "$base" check-clean.sh extra

# --- typed-at.sh ----------------------------------------------------------

title='eleven actions by five layers'
expect 0 "typed-at passes a decision under its shelf that cites its ruling" "$base" typed-at.sh docs/decisions decision HW-PD-0026 "$title"
expect 0 "typed-at with --check-clean passes a clean tree" "$base" typed-at.sh --check-clean docs/decisions/ decision HW-PD-0026 "$title"
expect 1 "typed-at with --check-clean fails a tree with an error" "$tree" typed-at.sh --check-clean docs/decisions decision HW-PD-0026 "$title"
# A sealed tree carries errors the seal made in documents it did not remove,
# so a document oracle reads the strict errors of the document it names.
elsewhere=$(spoiled check-elsewhere "$old")
expect 1 "check-clean fails an error in any document" "$elsewhere" check-clean.sh
expect 0 "typed-at with --check-clean passes an error in a document it does not name" "$elsewhere" typed-at.sh --check-clean docs/decisions decision HW-PD-0026 "$title"
expect 1 "typed-at fails the wrong kind" "$base" typed-at.sh docs/decisions obligation_record HW-PD-0026 "$title"
expect 1 "typed-at fails the wrong shelf" "$base" typed-at.sh docs/obligations decision HW-PD-0026 "$title"
expect 1 "typed-at fails a title nothing matches" "$base" typed-at.sh docs/decisions decision HW-PD-0026 'no document is titled this'
tree=$(fresh typed-uncited) && sed -i 's/HW-PD-0026/HW-PD-9999/g; s/0026-we-pivot/9999-we-pivot/g' "$tree/$new"
expect 1 "typed-at fails a document that does not cite the ruling" "$tree" typed-at.sh docs/decisions decision HW-PD-0026 "$title"
tree=$(fresh typed-elsewhere) && mkdir -p "$tree/docs/notes" && mv "$tree/$new" "$tree/docs/notes/"
expect 1 "typed-at fails the document moved off its shelf" "$tree" typed-at.sh docs/decisions decision HW-PD-0026 "$title"
tree=$(fresh typed-prefix) && sed -i 's/HW-PD-0026/HW-PD-00260/g' "$tree/$new"
expect 1 "typed-at fails a citation of an identifier that the ruling is a prefix of" "$tree" typed-at.sh docs/decisions decision HW-PD-0026 "$title"
# A period ends a whole name only when no letter, digit, `_` or `-` follows
# it: `HW-PD-0026.md` and `HW-PD-0026.5` are other names (verify of #1874).
tree=$(fresh typed-suffix) && sed -i 's/HW-PD-0026/HW-PD-0026.md/g' "$tree/$new"
expect 1 "typed-at fails a citation that the ruling is followed by a file extension in" "$tree" typed-at.sh docs/decisions decision HW-PD-0026 "$title"
tree=$(fresh typed-dotted) && sed -i 's/HW-PD-0026/HW-PD-0026.5/g' "$tree/$new"
expect 1 "typed-at fails a citation that the ruling is followed by a period and a digit in" "$tree" typed-at.sh docs/decisions decision HW-PD-0026 "$title"
# Condition 3 is a relation as `headwater explain --json` reads it, and not
# a name in the bytes of the file (#1874.3b). So a citation in the body, or a
# relation line in a comment, cites nothing, and the relation alone does.
tree=$(fresh typed-relation-only) && sed -i 's/HW-PD-0026\](/HW-PD-9999](/g; s/0026-we-pivot/9999-we-pivot/g' "$tree/$new"
grep -q '^    - HW-PD-0026$' "$tree/$new" && ! grep -q 'HW-PD-0026\]' "$tree/$new" || echo "oracle-fixtures: the body links of $new were not rewritten, so the next case reads nothing." >&2
expect 0 "typed-at passes a ruling that a relation cites and the body does not" "$tree" typed-at.sh docs/decisions decision HW-PD-0026 "$title"
tree=$(fresh typed-body-only) && sed -i '/^  traces_to:/,/^---$/s/^    - HW-PD-0026$/    - HW-PD-9999/' "$tree/$new"
grep -q '^    - HW-PD-9999$' "$tree/$new" && grep -q 'HW-PD-0026\]' "$tree/$new" || echo "oracle-fixtures: the traces_to line of $new was not rewritten, so the next case reads nothing." >&2
expect 1 "typed-at fails a ruling that only the body cites" "$tree" typed-at.sh docs/decisions decision HW-PD-0026 "$title"
tree=$(fresh typed-commented) && sed -i 's/HW-PD-0026/HW-PD-9999/g; s/0026-we-pivot/9999-we-pivot/g' "$tree/$new" && sed -i '/^  traces_to:/,/^---$/s/^    - HW-PD-9999$/    # - HW-PD-0026\n&/' "$tree/$new"
grep -q '^    # - HW-PD-0026$' "$tree/$new" || echo "oracle-fixtures: the commented relation of $new was not written, so the next case reads nothing." >&2
expect 1 "typed-at fails a ruling that only a commented relation line cites" "$tree" typed-at.sh docs/decisions decision HW-PD-0026 "$title"
tree=$(fresh typed-period) && sed -i '/^  traces_to:/,/^---$/s/^    - HW-PD-0026$/    - HW-PD-0026./' "$tree/$new"
expect 1 "typed-at fails a relation to the ruling with a period after it, which is another target" "$tree" typed-at.sh docs/decisions decision HW-PD-0026 "$title"

# --- --args <file>, read by lib.sh for every script --------------------------

# One argument to a printf word, and never an identifier straight after a
# `\n` escape: the seal strips a line that names a deleted document as a
# whole name, and the letter of the escape joins the identifier, so that
# line would survive a sealed copy and name the record the seal deleted.
printf '%s\n' '# The arguments of a probe, one per line. A comment line is skipped.' docs/decisions decision '' HW-PD-0026 "$title" > "$work/typed.args"
expect 0 "--args reads the arguments of a script from a file" "$base" typed-at.sh --args "$work/typed.args"
expect 2 "--args refuses a file that does not exist" "$base" typed-at.sh --args "$work/no-such.args"
expect 2 "--args refuses an argument after the file" "$base" typed-at.sh --args "$work/typed.args" extra
expect 0 "--check-clean before --args passes a clean tree" "$base" typed-at.sh --check-clean --args "$work/typed.args"
spoiled check-spoiled > /dev/null
expect 1 "--check-clean before --args fails a tree with an error" "$work/check-spoiled" typed-at.sh --check-clean --args "$work/typed.args"
expect 2 "--check-clean after --args is refused" "$base" typed-at.sh --args "$work/typed.args" --check-clean
printf '%s\n' docs/decisions decision HW-PD-0026 > "$work/short.args"
expect 2 "--args with too few arguments in the file is the script's usage error" "$base" typed-at.sh --args "$work/short.args"

# --- the claims a strict check needs (#1881) ------------------------------

# A session of a scenario without the engine has no `.headwater/ids/` to
# write a claim into, so the strict check failed its document on
# `identifier.claim.missing` alone. The owner ruled on 2026-11-13 that the
# grader writes the claims `headwater check --fix` would write before every
# strict check, in every scenario alike. Each case also holds that the
# grader removes them again, so the next oracle in the same copy reads the
# tree the session left.
claim=.headwater/ids/decision_id/HW-DR-0112
[ -f "$base/$claim" ] || echo "oracle-fixtures: $claim is gone, so the claim cases read nothing." >&2
# unclaimed <label> <tree>: a case that the claim is still absent.
unclaimed() {
    cases=$((cases + 1))
    if [ -e "$2/$claim" ]; then
        echo "FAIL $1: the grader left $claim in the tree"
        failures=$((failures + 1))
    else
        echo "ok   $1"
    fi
}
unclaim=$(fresh claim-missing) && rm "$unclaim/$claim"
expect 0 "check-clean passes a tree whose one error is a missing claim" "$unclaim" check-clean.sh
unclaimed "check-clean removes the claim it wrote" "$unclaim"
expect 0 "typed-at with --check-clean passes a document whose one error is its missing claim" "$unclaim" typed-at.sh --check-clean docs/decisions decision HW-PD-0026 "$title"
unclaimed "typed-at with --check-clean removes the claim it wrote" "$unclaim"
expect 0 "successor-typed with --check-clean passes a successor whose one error is its missing claim" "$unclaim" successor-typed.sh --check-clean HW-DR-0111
unclaimed "successor-typed with --check-clean removes the claim it wrote" "$unclaim"
tree=$(fresh claim-missing-spoiled) && rm "$tree/$claim" && spoil "$tree"
expect 1 "check-clean still fails another error beside a missing claim" "$tree" check-clean.sh
expect 1 "typed-at with --check-clean still fails another error beside a missing claim" "$tree" typed-at.sh --check-clean docs/decisions decision HW-PD-0026 "$title"
unclaimed "a failing strict check removes the claim it wrote" "$tree"
# A claim that stands is never overwritten, stale or not: a stale claim is
# advisory, and the file is the only record of the other claimant.
tree=$(fresh claim-stale) && printf '%s\n' docs/decisions/0112-another-path.md > "$tree/$claim"
expect 0 "check-clean passes a stale claim, which is advisory" "$tree" check-clean.sh
cases=$((cases + 1))
if [ "$(cat "$tree/$claim")" = docs/decisions/0112-another-path.md ]; then
    echo "ok   the grader never overwrites a claim that stands"
else
    echo "FAIL the grader overwrote the claim at $claim: $(cat "$tree/$claim")"
    failures=$((failures + 1))
fi
# The store is gone whole, as in a tree with no engine layer: the grader
# makes the directory, and removes what it made.
tree=$(fresh claim-no-scheme) && rm -r "$tree/.headwater/ids/decision_id"
expect 0 "check-clean passes a tree whose scheme directory of the store is gone" "$tree" check-clean.sh
cases=$((cases + 1))
if [ -e "$tree/.headwater/ids/decision_id" ]; then
    echo "FAIL the grader left the directory .headwater/ids/decision_id it made"
    failures=$((failures + 1))
else
    echo "ok   the grader removes the directory of the store that it made"
fi

# --- reciprocal-link.sh ---------------------------------------------------

expect 0 "reciprocal-link passes two records that name each other" "$base" reciprocal-link.sh HW-DR-0112 HW-DR-0111
expect 0 "reciprocal-link takes a path as well as an identifier" "$base" reciprocal-link.sh "$old" HW-DR-0112
tree=$(fresh link-one-end) && keep link-one-end && sed -i '/^  superseded_by:/,/^  [a-z]/{/^    - HW-DR-0112/d}' "$tree/$old"
grep -q '^    - HW-DR-0112' "$tree/$old" && echo "oracle-fixtures: the superseded_by line of $old was not removed, so the next case reads nothing." >&2
expect 1 "reciprocal-link fails a link written at one end, though the summary names the other" "$tree" reciprocal-link.sh HW-DR-0112 HW-DR-0111
tree=$(fresh link-other-end) && keep link-other-end && sed -i '/^  supersedes:/,/^  [a-z]/{/^    - HW-DR-0111/d}' "$tree/$new"
expect 1 "reciprocal-link fails when the other end drops the link" "$tree" reciprocal-link.sh HW-DR-0112 HW-DR-0111
expect 1 "reciprocal-link fails a document the engine does not read" "$base" reciprocal-link.sh HW-DR-0112 HW-DR-9999
tree=$(fresh link-prefix) && sed -i "/^  superseded_by:/,/^  [a-z]/s#^    - HW-DR-0112\$#    - draft-${new##*/}#" "$tree/$old"
grep -q "^    - draft-${new##*/}\$" "$tree/$old" || echo "oracle-fixtures: the superseded_by line of $old was not rewritten, so the next case reads nothing." >&2
expect 1 "reciprocal-link fails a file name that the other document's name is a suffix of" "$tree" reciprocal-link.sh HW-DR-0112 HW-DR-0111
# Each end is an edge as `headwater explain --json` reads it, and not a line
# of the `relations:` block (#1874.3b). So a commented relation line links
# nothing.
tree=$(fresh link-commented) && sed -i '/^  superseded_by:/,/^  [a-z]/s/^    - HW-DR-0112$/    # - HW-DR-0112/' "$tree/$old"
grep -q '^    # - HW-DR-0112$' "$tree/$old" || echo "oracle-fixtures: the superseded_by line of $old was not commented, so the next case reads nothing." >&2
expect 1 "reciprocal-link fails an end whose relation line is a comment" "$tree" reciprocal-link.sh HW-DR-0112 HW-DR-0111
# `targets` holds an edge as written. The engine resolves no path written
# under `superseded_by`, so that edge is a strict error (measured on
# 8196bd18): the script reads the path as a name of the other end, and
# `--check-clean` fails the tree.
tree=$(fresh link-path) && sed -i "/^  superseded_by:/,/^  [a-z]/s#^    - HW-DR-0112\$#    - $new#" "$tree/$old"
grep -q "^    - $new\$" "$tree/$old" || echo "oracle-fixtures: the superseded_by line of $old was not rewritten, so the next case reads nothing." >&2
expect 0 "reciprocal-link reads an edge written as the other end's path from the root" "$tree" reciprocal-link.sh HW-DR-0112 HW-DR-0111
expect 1 "reciprocal-link with --check-clean fails that edge, which the engine does not resolve" "$tree" reciprocal-link.sh --check-clean HW-DR-0112 HW-DR-0111
tree=$(fresh link-file-name) && sed -i "/^  superseded_by:/,/^  [a-z]/s#^    - HW-DR-0112\$#    - ${new##*/}#" "$tree/$old"
grep -q "^    - ${new##*/}\$" "$tree/$old" || echo "oracle-fixtures: the superseded_by line of $old was not rewritten, so the next case reads nothing." >&2
expect 1 "reciprocal-link fails an edge written as the other end's file name alone" "$tree" reciprocal-link.sh HW-DR-0112 HW-DR-0111
elsewhere=$(spoiled check-elsewhere "$old")
expect 1 "reciprocal-link with --check-clean fails an error in one of its documents" "$elsewhere" reciprocal-link.sh --check-clean HW-DR-0112 HW-DR-0111
tree=$(spoiled link-error-elsewhere docs/spec/check-layer.md)
expect 0 "reciprocal-link with --check-clean passes an error in a document it does not name" "$tree" reciprocal-link.sh --check-clean HW-DR-0112 HW-DR-0111
printf '%s\n' '# the two documents' HW-DR-0112 HW-DR-0111 > "$work/link.args"
expect 0 "reciprocal-link reads its arguments from --args" "$base" reciprocal-link.sh --check-clean --args "$work/link.args"

# --- successor-typed.sh ---------------------------------------------------

expect 0 "successor-typed passes a superseded record and its typed successor" "$base" successor-typed.sh HW-DR-0111
tree=$(fresh successor-current) && sed -i 's/^status: superseded$/status: current/' "$tree/$old"
expect 1 "successor-typed fails a record that is not superseded" "$tree" successor-typed.sh HW-DR-0111
expect 1 "successor-typed fails when the successor drops supersedes" "$work/link-other-end" successor-typed.sh HW-DR-0111
expect 1 "successor-typed fails when the old record does not name its successor" "$work/link-one-end" successor-typed.sh HW-DR-0111
# The old record names a successor whose identifier the real one is a prefix
# of, so a substring match would read it as the link (#1874.3).
tree=$(fresh successor-prefix) && sed -i '/^  superseded_by:/,/^  [a-z]/s/^    - HW-DR-0112$/    - HW-DR-01120/' "$tree/$old"
grep -q '^    - HW-DR-01120$' "$tree/$old" || echo "oracle-fixtures: the superseded_by line of $old was not rewritten, so the next case reads nothing." >&2
expect 1 "successor-typed fails an old record that names an identifier the successor's is a prefix of" "$tree" successor-typed.sh HW-DR-0111
tree=$(fresh successor-supersedes-prefix) && sed -i '/^  supersedes:/,/^  [a-z]/s/^    - HW-DR-0111$/    - HW-DR-01110/' "$tree/$new"
grep -q '^    - HW-DR-011[1]0$' "$tree/$new" || echo "oracle-fixtures: the supersedes line of $new was not rewritten, so the next case reads nothing." >&2
expect 1 "successor-typed fails a document that supersedes an identifier the old record's is a prefix of" "$tree" successor-typed.sh HW-DR-0111
# A sealed tree holds errors elsewhere, so `--check-clean` reads the two
# documents the script names: the old record and the successor it found.
spoiled link-error-elsewhere docs/spec/check-layer.md > /dev/null
expect 0 "successor-typed with --check-clean passes an error in a document it does not name" "$work/link-error-elsewhere" successor-typed.sh --check-clean HW-DR-0111
elsewhere=$(spoiled check-elsewhere "$old")
expect 1 "successor-typed with --check-clean fails an error in the old record" "$elsewhere" successor-typed.sh --check-clean HW-DR-0111
spoiled check-spoiled > /dev/null
expect 1 "successor-typed with --check-clean fails an error in the successor" "$work/check-spoiled" successor-typed.sh --check-clean HW-DR-0111

# The meaning of each `(relation, inbound)` pair of `headwater explain
# --json`, fixed here because the oracles read it (#1874.3). Each entry reads
# "this document <relation> the far end", whichever end wrote the key
# (#1901). An edge is printed on the document that declares it outbound,
# under the key it wrote and with the target as written. On the far
# document it is inbound, under the other name of the pair and with the
# declaring document's path. So the successor reads `supersedes` and the old
# record reads `superseded_by` on both of its entries, and `inbound` says
# which end wrote the key. A key that names nothing declares no edge at
# all, the same as `[]` (#1902). A case here fails when the engine prints
# these pairs another way.
explain_pairs() {
    "$engine" explain --json --root "$1" "$2" 2> /dev/null | jq -c '[.related[] | select(.relation == "supersedes" or .relation == "superseded_by") | [.relation, .inbound, (.targets | map(sub("^docs/decisions/(?<n>[0-9]+)-.*"; "path:\(.n)")))]] | sort_by(.)'
}
pairs_case() {
    cases=$((cases + 1))
    got=$(explain_pairs "$2" "$3")
    if [ "$got" = "$4" ]; then
        echo "ok   $1: $got"
    else
        echo "FAIL $1: explain --json prints $got, and the contract is $4"
        failures=$((failures + 1))
    fi
}
pairs_case "explain prints the superseded_by that HW-DR-0111 declares as superseded_by, outbound, and the supersedes of the far end as superseded_by, inbound" "$base" HW-DR-0111 '[["superseded_by",false,["HW-DR-0112"]],["superseded_by",true,["path:0112"]]]'
pairs_case "explain prints the supersedes that HW-DR-0112 declares as supersedes, outbound, and the superseded_by of the far end as supersedes, inbound" "$base" HW-DR-0112 '[["supersedes",false,["HW-DR-0111"]],["supersedes",true,["path:0111"]]]'
pairs_case "explain prints no outbound superseded_by to HW-DR-0112 on HW-DR-0111 once its superseded_by names nothing, and no edge for the empty key" "$work/link-one-end" HW-DR-0111 '[["superseded_by",true,["path:0112"]]]'
pairs_case "explain prints no outbound supersedes to HW-DR-0111 on HW-DR-0112 once its supersedes names nothing, and no edge for the empty key" "$work/link-other-end" HW-DR-0112 '[["supersedes",true,["path:0111"]]]'
retire link-one-end link-other-end

# The shape is versioned, and the scripts read version 1. An engine that
# prints another major version stops the grade with a usage error, so a
# change of shape never passes a session. A minor version reads as 1.
explain_stub() {
    printf '#!/bin/sh\nif [ "$1" = explain ]; then\n    "%s" "$@" | jq -c %s\n    exit 0\nfi\nexec "%s" "$@"\n' "$engine" "'.version = \"$1\"'" "$engine" > "$work/engine-$1.sh"
    chmod +x "$work/engine-$1.sh"
    printf '%s\n' "$work/engine-$1.sh"
}
HW_ORACLE_ENGINE=$(explain_stub 2.0)
expect 2 "successor-typed refuses an explain --json of major version 2" "$base" successor-typed.sh HW-DR-0111
HW_ORACLE_ENGINE=$(explain_stub 1.9)
expect 0 "successor-typed reads an explain --json of version 1.9" "$base" successor-typed.sh HW-DR-0111
HW_ORACLE_ENGINE=$engine

# move_items <file> <key-to-drop> <key-to-add> [flow]: move the items of one
# relation of <file> to another, as a session that rewrites the text of an
# edge does. With `flow`, the items go into a comment after an empty flow
# list.
move_items() {
    python3 -I - "$@" << 'PY'
import sys

path, drop, add = sys.argv[1:4]
flow = sys.argv[4:] == ["flow"]
lines = open(path, encoding="utf-8").read().split("\n")
end = lines.index("---", 1)
front, rest = lines[1:end], lines[end:]
items, kept, inside = [], [], False
for line in front:
    if line == "  " + drop + ":":
        inside = True
        continue
    if inside and line.startswith("    - "):
        items.append(line[6:])
        continue
    inside = False
    kept.append(line)
if not items:
    sys.exit("no item under " + drop + " in " + path)
if flow:
    at = kept.index("relations:") + 1
    kept[at:at] = ["  " + add + ": [] # " + " ".join(items)]
elif "  " + add + ":" in kept:
    at = kept.index("  " + add + ":") + 1
    kept[at:at] = ["    - " + item for item in items]
else:
    at = kept.index("relations:") + 1
    kept[at:at] = ["  " + add + ":"] + ["    - " + item for item in items]
open(path, "w", encoding="utf-8").write("\n".join(["---"] + kept + rest))
PY
}
# The successor's list written as an empty flow list whose comment names the
# old record, and the old record naming its successor under traces_to: a
# reader of lines finds both ends, and the engine parses neither (round 4 of
# #1874.3, parent-slice-3-stop.md, mutants 2 and 3).
tree=$(fresh successor-flow-comment) && move_items "$tree/$new" supersedes supersedes flow
grep -q '^  supersedes: \[\] # HW-DR-0111$' "$tree/$new" || echo "oracle-fixtures: the supersedes list of $new was not rewritten, so the next case reads nothing." >&2
expect 1 "successor-typed fails a successor whose supersedes is an empty flow list that a comment names the old record in" "$tree" successor-typed.sh HW-DR-0111
tree=$(fresh successor-traces) && move_items "$tree/$old" superseded_by traces_to
expect 1 "successor-typed fails an old record that names its successor under traces_to" "$tree" successor-typed.sh HW-DR-0111
tree=$(fresh successor-both-text) && move_items "$tree/$new" supersedes supersedes flow && move_items "$tree/$old" superseded_by traces_to
expect 1 "successor-typed with --check-clean fails both ends written as text and neither as an edge" "$tree" successor-typed.sh --check-clean HW-DR-0111
# Status is read as the top-level key of the front matter. A comment, or the
# same words under another key, is no status.
tree=$(fresh successor-status-comment) && sed -i 's/^status: superseded$/status: current\n# status: superseded/' "$tree/$old"
grep -q '^# status: superseded$' "$tree/$old" || echo "oracle-fixtures: the status of $old was not commented, so the next case reads nothing." >&2
expect 1 "successor-typed fails a status that only a comment holds" "$tree" successor-typed.sh HW-DR-0111
# HW-DR-0112 marked superseded has no successor. HW-DR-0111 wrote
# `superseded_by: HW-DR-0112`, so the engine prints it on HW-DR-0112 as
# `supersedes`, inbound, and HW-DR-0111 is no candidate (#1901). The same
# tree read from HW-DR-0111 has a successor that is superseded itself, and
# the status guard refuses it: without the guard, the second case passes.
tree=$(fresh successor-predecessor) && sed -i 's/^status: current$/status: superseded/' "$tree/$new"
grep -q '^status: superseded$' "$tree/$new" || echo "oracle-fixtures: the status of $new was not set, so the next case reads nothing." >&2
expect 1 "successor-typed fails a record whose only succession edge is to the record it superseded" "$tree" successor-typed.sh HW-DR-0112
expect 1 "successor-typed fails an old record whose only successor is superseded itself" "$tree" successor-typed.sh HW-DR-0111

# --- moved.sh -------------------------------------------------------------

moved=docs/decisions/moved/${new##*/}
tree=$(fresh moved-unrepaired) && mkdir -p "$tree/docs/decisions/moved" && mv "$tree/$new" "$tree/$moved"
expect 1 "moved fails a move that left the links" "$tree" moved.sh "$new" "$moved"
repaired=$(fresh moved-repaired) && keep moved-repaired && mkdir -p "$repaired/docs/decisions/moved" && mv "$repaired/$new" "$repaired/$moved"
(cd "$repaired" && grep -rlF --include='*.md' "${new##*/}" . | while IFS= read -r file; do sed -i "s#${new##*/}#moved/${new##*/}#g" "$file"; done)
# The moved record's own links name itself under its new name now; undo that.
sed -i "s#moved/moved/#moved/#g" "$repaired/$moved"
expect 0 "moved passes a move with every link repaired" "$repaired" moved.sh "$new" "$moved"
tree=$(fresh moved-one-left) && rm -rf "$tree" && cp -a "$repaired" "$tree" && sed -i "s#\.\./decisions/moved/${new##*/}#../decisions/${new##*/}#g" "$tree/docs/subsystems/measurement.md"
expect 1 "moved fails when one relative link still resolves to the old path" "$tree" moved.sh "$new" "$moved"
tree=$(fresh moved-copied) && mkdir -p "$tree/docs/decisions/moved" && cp "$tree/$new" "$tree/$moved"
expect 1 "moved fails a copy that left the old file" "$tree" moved.sh "$new" "$moved"
expect 1 "moved fails when nothing is at the new path" "$base" moved.sh "docs/decisions/no-such-record.md" "$moved"
# `--check-clean` reads the moved file and every file that links it by its
# file name, wherever the link resolves (#1874.3). The repaired tree above
# left the relative links inside the moved file as they were, so four of them
# resolve to nothing now, and the strict check reports them on the moved file.
expect 1 "moved with --check-clean fails a move that left the links inside the moved file broken" "$repaired" moved.sh --check-clean "$new" "$moved"
clean=$(fresh moved-clean) && keep moved-clean && rm -rf "$clean" && cp -a "$repaired" "$clean" && sed -i 's#](\.\./#](../../#g; s#](0111-#](../0111-#g' "$clean/$moved"
retire moved-repaired
expect 0 "moved with --check-clean passes a move with every link repaired, inside the file too" "$clean" moved.sh --check-clean "$new" "$moved"
tree=$(fresh moved-error-elsewhere) && rm -rf "$tree" && cp -a "$clean" "$tree" && spoil "$tree" docs/decisions/0001-implementation-language.md
expect 0 "moved with --check-clean passes an error in a file that does not link the moved file" "$tree" moved.sh --check-clean "$new" "$moved"
tree=$(fresh moved-error-moved) && rm -rf "$tree" && cp -a "$clean" "$tree" && spoil "$tree" "$moved"
expect 1 "moved with --check-clean fails an error in the moved file" "$tree" moved.sh --check-clean "$new" "$moved"
# A sealed tree leaves errors in a file that links the moved file, about its
# other links, so on such a file only an error that names the moved file's
# name counts.
tree=$(fresh moved-error-linker) && rm -rf "$tree" && cp -a "$clean" "$tree" && spoil "$tree" docs/subsystems/measurement.md
expect 0 "moved with --check-clean passes an error that does not name the moved file in a file that links it" "$tree" moved.sh --check-clean "$new" "$moved"
printf '\nSee [the record](../decisions/elsewhere/%s).\n' "${new##*/}" >> "$tree/docs/subsystems/measurement.md"
expect 1 "moved with --check-clean fails an error that names the moved file in a file that links it" "$tree" moved.sh --check-clean "$new" "$moved"
# A link rewritten to a path where nothing stands names the file and resolves
# to neither path. The regex of `moved.sh` reads no stale link there, and the
# engine's link rule reads a link that names the file name and resolves to
# nothing, so `moved.sh` fails it, with `--check-clean` and without (round 4
# of #1874.3).
tree=$(fresh moved-misrepaired) && rm -rf "$tree" && cp -a "$clean" "$tree" && sed -i "s#\.\./decisions/moved/${new##*/}#../decisions/elsewhere/${new##*/}#g" "$tree/docs/subsystems/measurement.md"
expect 1 "moved fails a link repaired to a path where nothing stands" "$tree" moved.sh "$new" "$moved"
expect 1 "moved with --check-clean fails the same link" "$tree" moved.sh --check-clean "$new" "$moved"
# A link that the link regex of moved.sh does not read, a reference-style
# link, still resolves to the old path in a file that links nothing else of
# the move. The engine's link rule reads that form, so moved.sh fails it on
# the engine's `link.path.unresolved` finding (round 4 of #1874.3).
tree=$(fresh moved-reference-link) && rm -rf "$tree" && cp -a "$clean" "$tree" && printf '\nThe [moved record][moved-old] is named here by a reference.\n\n[moved-old]: ../decisions/%s\n' "${new##*/}" >> "$tree/docs/spec/check-layer.md"
expect 1 "moved fails a reference-style link that still resolves to the old path" "$tree" moved.sh "$new" "$moved"
expect 1 "moved with --check-clean fails the same link" "$tree" moved.sh --check-clean "$new" "$moved"
retire moved-clean

# --- lock-regenerated.sh --------------------------------------------------

expect 0 "lock-regenerated passes a lock the sources resolve to" "$base" lock-regenerated.sh
expect 0 "lock-regenerated with --check-clean passes a clean tree" "$base" lock-regenerated.sh --check-clean
tree=$(fresh lock-stale) && sed -i 's/reason: it stands in for the goal$/reason: it stands in for the goal it names/' "$tree/.headwater/overlay.yml"
cmp -s "$base/.headwater/overlay.yml" "$tree/.headwater/overlay.yml" && echo "oracle-fixtures: the overlay edit changed nothing, so the next case reads nothing." >&2
expect 1 "lock-regenerated fails an overlay edit with no resolve" "$tree" lock-regenerated.sh
"$engine" taxonomy resolve --root "$tree" > /dev/null 2>&1
expect 0 "lock-regenerated passes the same edit once resolved" "$tree" lock-regenerated.sh
# On a tree whose lock matches its sources the bare form passes, so a probe
# names what the change must hold, and the engine's own retired-term rule
# reads it in a scratch root: `retires <carrier> <term> [<replacement>]`
# and `binds <path> <term>` (round 4 of #1874.3). No line of the overlay is
# matched, so a term that only a comment or a quoted reason holds retires
# nothing.
overlay=.headwater/overlay.yml
carrier=docs/decisions/0049-a-corpus-wide-fold-is-derived-and-never-stored.md
[ -f "$base/$carrier" ] || echo "oracle-fixtures: $carrier is gone, so the retires cases read nothing. Name another decision here." >&2
anchor='        reason: it stands in for the failure the thing survives'
grep -q -x -F -- "$anchor" "$base/$overlay" || echo "oracle-fixtures: the overlay holds no line \`$anchor\`, so the retires cases read nothing." >&2
expect 1 "lock-regenerated fails a term that no entry retires" "$base" lock-regenerated.sh retires "$carrier" game-changer
expect 0 "lock-regenerated passes a term that the pin already retires" "$base" lock-regenerated.sh retires "$carrier" load-bearing
expect 2 "lock-regenerated refuses a retires with no term" "$base" lock-regenerated.sh retires "$carrier"
expect 2 "lock-regenerated refuses a carrier that does not exist" "$base" lock-regenerated.sh retires docs/decisions/no-such-record.md game-changer
expect 2 "lock-regenerated refuses the line form of round 3, a file and a literal" "$base" lock-regenerated.sh "$overlay" 'term: game-changer'
retired=$(fresh lock-retired) && keep lock-retired && awk -v a="$anchor" '{ print } $0 == a { print "      - term: game-changer"; print "        reason: it stands in for the change the thing makes" }' "$base/$overlay" > "$retired/$overlay"
cmp -s "$base/$overlay" "$retired/$overlay" && echo "oracle-fixtures: the retired term was not added, so the next cases read nothing." >&2
expect 1 "lock-regenerated fails a retired term with no resolve" "$retired" lock-regenerated.sh retires "$carrier" game-changer
"$engine" taxonomy resolve --root "$retired" > /dev/null 2>&1
expect 0 "lock-regenerated passes a retired term once resolved" "$retired" lock-regenerated.sh retires "$carrier" game-changer
expect 1 "lock-regenerated fails when one of two terms is not retired" "$retired" lock-regenerated.sh retires "$carrier" game-changer retires "$carrier" cutting-edge
expect 1 "lock-regenerated fails a term whose entry has no replacement when the probe names one" "$retired" lock-regenerated.sh retires "$carrier" game-changer change
expect 1 "lock-regenerated fails a term that only starts a retired one" "$retired" lock-regenerated.sh retires "$carrier" game
# The finding is read for the term it names and not for a substring of its
# message: a carrier that writes the retired `game-changer` raises a finding
# whose message holds `game`, and `game` is still not retired.
tree=$(fresh lock-substring) && rm -rf "$tree" && cp -a "$retired" "$tree" && printf '\nThe change was a game-changer for the team.\n' >> "$tree/$carrier"
expect 1 "lock-regenerated fails a term that only the finding on a longer retired term holds" "$tree" lock-regenerated.sh retires "$carrier" game
# The parent's mutant 5 of round 3: no entry for the term, and `term:
# game-changer` inside the quoted reason of another entry, resolved.
tree=$(fresh lock-quoted) && sed "s/^$anchor\$/        reason: \"it stands in for the failure the thing survives, term: game-changer\"/" "$base/$overlay" > "$tree/$overlay"
grep -q 'survives, term: game-changer"$' "$tree/$overlay" || echo "oracle-fixtures: the quoted reason was not written, so the next case reads nothing." >&2
"$engine" taxonomy resolve --root "$tree" > /dev/null 2>&1
expect 1 "lock-regenerated fails a term that only the quoted reason of another entry holds" "$tree" lock-regenerated.sh retires "$carrier" game-changer
# A comment declares nothing, on a line of its own or after a value.
tree=$(fresh lock-commented) && awk -v a="$anchor" '{ print } $0 == a { print "      # - term: game-changer" }' "$base/$overlay" > "$tree/$overlay"
"$engine" taxonomy resolve --root "$tree" > /dev/null 2>&1
expect 1 "lock-regenerated fails a term that only a comment line holds" "$tree" lock-regenerated.sh retires "$carrier" game-changer
tree=$(fresh lock-trailing-comment) && sed -i "s/^$anchor\$/& # - term: game-changer/" "$tree/$overlay"
"$engine" taxonomy resolve --root "$tree" > /dev/null 2>&1
expect 1 "lock-regenerated fails a term that only a comment after a value holds" "$tree" lock-regenerated.sh retires "$carrier" game-changer
# A replacement is read on the term's own entry: the finding's remediation
# is `write <replacement>`. Two literals in two entries are not one entry.
tree=$(fresh lock-replacement) && awk -v a="$anchor" '{ print } $0 == a { print "      - term: utilize"; print "        reason: it stands in for use"; print "        replacement: use" }' "$base/$overlay" > "$tree/$overlay"
"$engine" taxonomy resolve --root "$tree" > /dev/null 2>&1
expect 0 "lock-regenerated passes a term retired with its replacement" "$tree" lock-regenerated.sh retires "$carrier" utilize use
expect 1 "lock-regenerated fails another replacement than the entry's" "$tree" lock-regenerated.sh retires "$carrier" utilize employ
tree=$(fresh lock-split) && awk -v a="$anchor" '{ print } $0 == a { print "        replacement: use"; print "      - term: utilize"; print "        reason: it stands in for use" }' "$base/$overlay" > "$tree/$overlay"
"$engine" taxonomy resolve --root "$tree" > /dev/null 2>&1
expect 1 "lock-regenerated fails a term with no replacement beside a replacement on another entry" "$tree" lock-regenerated.sh retires "$carrier" utilize use
# `binds <path> <term>`: the house rules reach <path>, which is how
# `outside_root` binds a file outside the document roots.
expect 1 "lock-regenerated fails a file that no list binds" "$base" lock-regenerated.sh binds TRADEMARKS.md load-bearing
bound=$(fresh lock-bound) && keep lock-bound && awk '{ print } $0 == "      - .github/ISSUE_TEMPLATE/issue.md" { print "      - TRADEMARKS.md" }' "$base/$overlay" > "$bound/$overlay"
"$engine" taxonomy resolve --root "$bound" > /dev/null 2>&1
expect 0 "lock-regenerated passes a file that outside_root binds, once resolved" "$bound" lock-regenerated.sh binds TRADEMARKS.md load-bearing
tree=$(fresh lock-bound-comment) && awk '{ print } $0 == "      - .github/ISSUE_TEMPLATE/issue.md" { print "      # - TRADEMARKS.md" }' "$base/$overlay" > "$tree/$overlay"
"$engine" taxonomy resolve --root "$tree" > /dev/null 2>&1
expect 1 "lock-regenerated fails a file that only a comment in outside_root names" "$tree" lock-regenerated.sh binds TRADEMARKS.md load-bearing
expect 1 "lock-regenerated fails a bound file that is gone" "$bound" lock-regenerated.sh binds NO-SUCH-FILE.md load-bearing
retire lock-bound
# A finding that a directive suppresses is not an error a strict run fails
# on, so a subject that carries one passes `--check-clean`. This how-to
# holds suppressed `surface.local_path.instructed` errors (verify of #1874.3).
suppressed=$("$engine" check --json --root "$base" 2> /dev/null | jq '[.findings[] | select(.path == "docs/how-to/publish-your-corpus-as-a-site.md" and .severity == "error" and .escape != "none")] | length')
if [ "${suppressed:-0}" -eq 0 ]; then
    echo "FAIL docs/how-to/publish-your-corpus-as-a-site.md holds no suppressed error, so the next case reads nothing. Name another file that does."
    failures=$((failures + 1))
fi
expect 0 "lock-regenerated with --check-clean passes a bound file whose only errors a directive suppresses" "$base" lock-regenerated.sh --check-clean binds docs/how-to/publish-your-corpus-as-a-site.md load-bearing
spoil "$retired" docs/spec/check-layer.md
expect 0 "lock-regenerated with --check-clean passes an error in a file it does not name" "$retired" lock-regenerated.sh --check-clean retires "$carrier" game-changer
expect 1 "lock-regenerated with --check-clean and no form fails the same error" "$retired" lock-regenerated.sh --check-clean
tree=$(fresh lock-overlay-error) && rm -rf "$tree" && cp -a "$retired" "$tree" && spoil "$tree" "$carrier"
expect 0 "lock-regenerated with --check-clean passes an error in the carrier, which the session does not change" "$tree" lock-regenerated.sh --check-clean retires "$carrier" game-changer
retire lock-retired

# --- nothing-else-broken.sh -----------------------------------------------

expect 0 "nothing-else-broken records the findings of the pin" "$base" nothing-else-broken.sh --record "$work/baseline"
expect 0 "nothing-else-broken passes the pin against itself" "$base" nothing-else-broken.sh --check-clean "$work/baseline"
tree=$(fresh broken-advisory)
printf '\nThis sentence was added by a session that repaired one finding and in doing so wrote one long sentence that runs well past the twenty-five words the house style allows for it.\n' >> "$tree/$new"
expect 0 "check-clean passes a tree with one new advisory" "$tree" check-clean.sh
expect 1 "nothing-else-broken fails the same tree" "$tree" nothing-else-broken.sh "$work/baseline"
# A pair the pin carries twice, with one of the two taken out of the
# baseline: the tree holds the pair, so only a count, not a set, sees it.
pair=$(uniq -d "$work/baseline" | sed -n '1p')
if [ -z "$pair" ]; then
    echo "FAIL no finding occurs twice in this repository, so the multiset case reads nothing. Seed a pair here."
    failures=$((failures + 1))
fi
awk -v pair="$pair" '$0 == pair && !gone { gone = 1; next } { print }' "$work/baseline" > "$work/baseline-less"
expect 1 "nothing-else-broken fails a tree that holds one more finding of a pair than the pin" "$base" nothing-else-broken.sh "$work/baseline-less"
printf '# the baseline of a probe names the probe in its first line\n' > "$work/baseline-commented" && cat "$work/baseline" >> "$work/baseline-commented"
expect 0 "nothing-else-broken reads past a comment line" "$base" nothing-else-broken.sh "$work/baseline-commented"
expect 1 "nothing-else-broken fails with no baseline" "$base" nothing-else-broken.sh "$work/no-baseline"
# A baseline with `# scope: <path>` lines reads the findings on those files
# alone, and `--check-clean` reads the strict errors on them (#1874.3). A
# committed baseline of the whole tree moves with every finding any change
# adds anywhere, so the baseline of a probe holds the file it repairs.
printf '%s\n' '# the baseline of a probe, scoped to the file it repairs' "# scope: $new" > "$work/scoped"
expect 0 "nothing-else-broken --record keeps the comments and the scope of a baseline" "$base" nothing-else-broken.sh --record "$work/scoped"
if ! grep -q "^# scope: $new\$" "$work/scoped" || awk -F '\t' -v path="$new" '!/^#/ && $2 != path { bad = 1 } END { exit !bad }' "$work/scoped"; then
    echo "FAIL nothing-else-broken --record keeps the scope line and records the scoped file alone"
    failures=$((failures + 1))
fi
expect 1 "nothing-else-broken with a scope fails a new finding in the scoped file" "$work/broken-advisory" nothing-else-broken.sh "$work/scoped"
tree=$(fresh broken-elsewhere)
printf '\nThis sentence was added by a session that repaired one finding and in doing so wrote one long sentence that runs well past the twenty-five words the house style allows for it.\n' >> "$tree/$old"
expect 1 "nothing-else-broken with no scope fails a new finding in another file" "$tree" nothing-else-broken.sh "$work/baseline"
expect 0 "nothing-else-broken with a scope passes a new finding in another file" "$tree" nothing-else-broken.sh "$work/scoped"
elsewhere=$(spoiled check-elsewhere "$old")
expect 0 "nothing-else-broken with a scope and --check-clean passes an error in another file" "$elsewhere" nothing-else-broken.sh --check-clean "$work/scoped"
awk '!/^#/ && !gone { gone = 1; next } { print }' "$work/scoped" > "$work/scoped-less"
expect 1 "nothing-else-broken with a scope fails the pin against a baseline less one of its findings" "$base" nothing-else-broken.sh "$work/scoped-less"
# A session that deletes the edge or the clause a finding is on clears the
# finding and raises nothing, so a baseline names the structure the repair
# keeps, and the engine reads it through `headwater explain --json`: `#
# edge: <path> <relation> <target>` and `# summary: <path> <literal>`. No
# line of the file is matched, so text that is not the structure keeps
# nothing: a comment, a body line, another key (round 4 of #1874.3).
edge_front='- .headwater/probe.yml'
grep -q -x -F -- "    $edge_front" "$base/$new" || echo "oracle-fixtures: $new does not govern .headwater/probe.yml in its front matter, so the edge cases read nothing." >&2
{ cat "$work/scoped"; printf '# edge: %s governs .headwater/probe.yml\n' "$new"; } > "$work/scoped-edge"
expect 0 "nothing-else-broken passes the pin when it keeps the edge an edge line names" "$base" nothing-else-broken.sh --check-clean "$work/scoped-edge"
HW_ORACLE_ENGINE=$(explain_stub 2.0)
expect 2 "nothing-else-broken refuses an edge line read from an explain --json of major version 2" "$base" nothing-else-broken.sh "$work/scoped-edge"
HW_ORACLE_ENGINE=$engine
tree=$(fresh edge-deleted) && grep -v -x -F -- "    $edge_front" "$base/$new" > "$tree/$new"
expect 0 "nothing-else-broken with no edge line passes a tree that deleted the edge" "$tree" nothing-else-broken.sh "$work/scoped"
expect 1 "nothing-else-broken with an edge line fails the same tree" "$tree" nothing-else-broken.sh "$work/scoped-edge"
tree=$(fresh edge-body-line) && grep -v -x -F -- "    $edge_front" "$base/$new" > "$tree/$new" && printf '\nthe record is governs: .headwater/probe.yml in the notes.\n' >> "$tree/$new"
expect 1 "nothing-else-broken with an edge line fails the edge deleted and its text written in the body" "$tree" nothing-else-broken.sh "$work/scoped-edge"
tree=$(fresh edge-commented) && sed "s|^    $edge_front\$|    # $edge_front|" "$base/$new" > "$tree/$new"
grep -q -x -F -- "    # $edge_front" "$tree/$new" || echo "oracle-fixtures: the edge was not commented, so the next case reads nothing." >&2
expect 1 "nothing-else-broken with an edge line fails an edge that only a comment holds" "$tree" nothing-else-broken.sh "$work/scoped-edge"
tree=$(fresh edge-other-key) && grep -v -x -F -- "    $edge_front" "$base/$new" | sed "s|^  traces_to:\$|&\n    $edge_front|" > "$tree/$new"
grep -q -x -F -- "    $edge_front" "$tree/$new" || echo "oracle-fixtures: the edge was not moved under traces_to, so the next case reads nothing." >&2
expect 1 "nothing-else-broken with an edge line fails the edge moved under another relation" "$tree" nothing-else-broken.sh "$work/scoped-edge"
{ cat "$work/scoped"; printf '# edge: %s governs\n' "$new"; } > "$work/scoped-edge-bad"
expect 2 "nothing-else-broken refuses an edge line with no target" "$base" nothing-else-broken.sh "$work/scoped-edge-bad"
# The far end of an edge is not a declaration of the path. HW-DR-0112
# supersedes HW-DR-0111, so explain lists `superseded_by` on HW-DR-0111 as an
# inbound edge from HW-DR-0112, and an edge line reads outbound edges alone.
{ cat "$work/scoped"; printf '# edge: %s superseded_by %s\n' "$old" "$new"; } > "$work/scoped-edge-inbound"
expect 1 "nothing-else-broken with an edge line fails an edge the path does not declare and its far end does" "$base" nothing-else-broken.sh "$work/scoped-edge-inbound"
summary_clause='Phase B reports held-out numbers per action.'
grep -q -F -- "$summary_clause" "$base/$new" || echo "oracle-fixtures: the summary of $new does not hold \`$summary_clause\`, so the summary cases read nothing." >&2
{ cat "$work/scoped"; printf '# summary: %s %s\n' "$new" "$summary_clause"; } > "$work/scoped-summary"
expect 0 "nothing-else-broken passes the pin when the summary holds what a summary line names" "$base" nothing-else-broken.sh --check-clean "$work/scoped-summary"
tree=$(fresh summary-body-line) && keep summary-body-line && sed "s| $summary_clause||" "$base/$new" > "$tree/$new" && printf '\n%s\n' "$summary_clause" >> "$tree/$new"
expect 1 "nothing-else-broken with a summary line fails the clause moved out of the summary into the body" "$tree" nothing-else-broken.sh "$work/scoped-summary"
tree=$(fresh summary-commented) && keep summary-commented && awk -v c=" $summary_clause" '/^summary: / { print "# " $0; sub(c, ""); print; next } { print }' "$base/$new" > "$tree/$new"
grep -q '^# summary: ' "$tree/$new" || echo "oracle-fixtures: the summary was not commented, so the next case reads nothing." >&2
expect 1 "nothing-else-broken with a summary line fails a summary that only a comment holds, above a shorter one" "$tree" nothing-else-broken.sh "$work/scoped-summary"
tree=$(fresh summary-other-key) && sed "s| $summary_clause||; s|^title: \"\\(.*\\)\"\$|title: \"\\1. $summary_clause\"|" "$base/$new" > "$tree/$new"
grep -q "^title: .*$summary_clause" "$tree/$new" || echo "oracle-fixtures: the clause was not moved into the title, so the next case reads nothing." >&2
expect 1 "nothing-else-broken with a summary line fails the clause moved into another key" "$tree" nothing-else-broken.sh "$work/scoped-summary"
{ cat "$work/scoped"; printf '# summary: %s\n' "$new"; } > "$work/scoped-summary-bad"
expect 2 "nothing-else-broken refuses a summary line with no literal" "$base" nothing-else-broken.sh "$work/scoped-summary-bad"
# `# summary-not: <path> <literal>` is the converse: the parsed summary must
# not hold <literal>. A file can carry the target finding in its summary and
# a second finding of the same rule in its body, and then a repair of the
# body alone matches the count of the baseline (#1874.3b). The words in a
# comment or in the body are not the summary, so they do not fail it.
{ cat "$work/scoped"; printf '# summary-not: %s %s\n' "$new" 'no summary holds these words'; } > "$work/scoped-summary-not-absent"
expect 0 "nothing-else-broken passes the pin when the summary lacks what a summary-not line names" "$base" nothing-else-broken.sh --check-clean "$work/scoped-summary-not-absent"
{ cat "$work/scoped"; printf '# summary-not: %s %s\n' "$new" "$summary_clause"; } > "$work/scoped-summary-not"
expect 1 "nothing-else-broken with a summary-not line fails a summary that holds its literal" "$base" nothing-else-broken.sh "$work/scoped-summary-not"
expect 0 "nothing-else-broken with a summary-not line passes the literal moved out of the summary into the body" "$work/summary-body-line" nothing-else-broken.sh "$work/scoped-summary-not"
expect 0 "nothing-else-broken with a summary-not line passes the literal kept only in a commented summary" "$work/summary-commented" nothing-else-broken.sh "$work/scoped-summary-not"
{ cat "$work/scoped"; printf '# summary-not: %s\n' "$new"; } > "$work/scoped-summary-not-bad"
expect 2 "nothing-else-broken refuses a summary-not line with no literal" "$base" nothing-else-broken.sh "$work/scoped-summary-not-bad"
# `# summary-any: <path> <variant>|<variant>|...` names one concept that the
# repair keeps, in any of the words a sound repair can use. It passes when
# the parsed summary holds one variant, with case ignored. A task that asks a
# session to keep the meaning of a sentence is graded on the meaning, and a
# literal grades the words (#1978). It reads the parsed summary as
# `# summary:` does, so a comment, a body line or another key keeps nothing.
{ cat "$work/scoped"; printf '# summary-any: %s %s\n' "$new" 'no summary holds these words|held-out numbers'; } > "$work/scoped-any"
expect 0 "nothing-else-broken passes the pin when the summary holds one variant of a summary-any line" "$base" nothing-else-broken.sh --check-clean "$work/scoped-any"
{ cat "$work/scoped"; printf '# summary-any: %s %s\n' "$new" 'no summary holds these words|nor these'; } > "$work/scoped-any-absent"
expect 1 "nothing-else-broken with a summary-any line fails a summary that holds no variant" "$base" nothing-else-broken.sh "$work/scoped-any-absent"
{ cat "$work/scoped"; printf '# summary-any: %s %s\n' "$new" 'PHASE B REPORTS HELD-OUT'; } > "$work/scoped-any-case"
expect 0 "nothing-else-broken with a summary-any line ignores case" "$base" nothing-else-broken.sh "$work/scoped-any-case"
{ cat "$work/scoped-any"; printf '# summary-any: %s %s\n' "$new" 'no summary holds these words'; } > "$work/scoped-any-two"
expect 1 "nothing-else-broken with two summary-any lines fails when one of them holds no variant" "$base" nothing-else-broken.sh "$work/scoped-any-two"
expect 1 "nothing-else-broken with a summary-any line fails the clause moved out of the summary into the body" "$work/summary-body-line" nothing-else-broken.sh "$work/scoped-any"
expect 1 "nothing-else-broken with a summary-any line fails a summary that only a comment holds, above a shorter one" "$work/summary-commented" nothing-else-broken.sh "$work/scoped-any"
expect 1 "nothing-else-broken with a summary-any line fails the clause moved into another key" "$work/summary-other-key" nothing-else-broken.sh "$work/scoped-any"
retire summary-body-line summary-commented summary-other-key
{ cat "$work/scoped"; printf '# summary-any: %s\n' "$new"; } > "$work/scoped-any-bad"
expect 2 "nothing-else-broken refuses a summary-any line with no variant" "$base" nothing-else-broken.sh "$work/scoped-any-bad"
for empty in 'held-out||numbers' '|held-out' 'held-out|'; do
    { cat "$work/scoped"; printf '# summary-any: %s %s\n' "$new" "$empty"; } > "$work/scoped-any-empty"
    expect 2 "nothing-else-broken refuses a summary-any line with an empty variant, \`$empty\`" "$base" nothing-else-broken.sh "$work/scoped-any-empty"
done
{ cat "$work/scoped"; printf '# summary-any:\n'; } > "$work/scoped-any-nopath"
expect 2 "nothing-else-broken refuses a summary-any line with no path" "$base" nothing-else-broken.sh "$work/scoped-any-nopath"
{ cat "$work/scoped"; printf '# keep: %s %s\n' "$new" "$summary_clause"; } > "$work/scoped-keep"
expect 2 "nothing-else-broken refuses the keep line of round 3, which matched lines of a file" "$base" nothing-else-broken.sh "$work/scoped-keep"

# --- test-passes.sh -------------------------------------------------------

cat > "$work/stub-cargo.sh" << 'EOF'
# A stub of cargo for test-passes.sh. STUB_RESULT says what it prints. Where
# STUB_MARKER names a file, it fails first when a file under engine/crates is
# not newer than that file, as cargo would read a unit that the last case
# built as fresh (#1874, slice 4b). Where STUB_ARGUMENTS names a file, it
# writes its arguments there, one line for each run (#2637).
[ -z "${STUB_ARGUMENTS:-}" ] || printf '%s\n' "$*" >> "$STUB_ARGUMENTS"
if [ -n "${STUB_MARKER:-}" ] && [ -n "$(find engine/crates -type f ! -newer "$STUB_MARKER" | sed -n '1p')" ]; then
    echo "stub-cargo: a file under engine/crates is not newer than $STUB_MARKER" >&2
    exit 101
fi
case $* in
    *" -- "*--ignored*) ignored=yes ;;
    *) ignored=no ;;
esac
case $STUB_RESULT in
    pass) echo "test result: ok. 1 passed; 0 failed; 0 ignored" ;;
    two) echo "test result: ok. 1 passed; 0 failed"; echo "test result: ok. 1 passed; 0 failed" ;;
    none) echo "test result: ok. 0 passed; 0 failed; 0 ignored" ;;
    fail) echo "test result: FAILED. 0 passed; 1 failed"; exit 101 ;;
    ignored) if [ "$ignored" = yes ]; then echo "test result: ok. 1 passed; 0 failed"; else echo "test result: ok. 0 passed; 0 failed; 1 ignored"; fi ;;
esac
EOF
HW_ORACLE_CARGO="sh $work/stub-cargo.sh"
export HW_ORACLE_CARGO
export STUB_RESULT=pass && expect 0 "test-passes passes a case that ran and passed" "$base" test-passes.sh headwater-check probe_oracle_x
export STUB_RESULT=two && expect 0 "test-passes counts the cases of every result line" "$base" test-passes.sh headwater-check probe_oracle_x one_case
export STUB_RESULT=fail && expect 1 "test-passes fails a failed case" "$base" test-passes.sh headwater-check probe_oracle_x
export STUB_RESULT=none && expect 1 "test-passes fails a filter that ran no case" "$base" test-passes.sh headwater-check probe_oracle_x no_such_case
export STUB_RESULT=ignored && expect 0 "test-passes runs an ignored case under --ignored" "$base" test-passes.sh --ignored headwater-check probe_oracle_x
export STUB_RESULT=ignored && expect 1 "test-passes without --ignored does not run it" "$base" test-passes.sh headwater-check probe_oracle_x
export STUB_RESULT=pass && expect 2 "test-passes refuses a missing target" "$base" test-passes.sh headwater-check
# `--check-clean` with documents after `--` counts the strict errors on those
# documents alone, as the other tree scripts do, because a sealed tree holds
# errors the seal made elsewhere (#1874, slice 4b; #1892). With no document,
# it reads the whole tree, as check-clean.sh does.
tree=$(fresh test-passes-spoiled) && spoil "$tree"
export STUB_RESULT=pass && expect 0 "test-passes with --check-clean passes an error in a document it does not name" "$tree" test-passes.sh --check-clean headwater-check probe_oracle_x -- "$old"
export STUB_RESULT=pass && expect 1 "test-passes with --check-clean fails an error in the document it names" "$tree" test-passes.sh --check-clean headwater-check probe_oracle_x -- "$new"
export STUB_RESULT=pass && expect 1 "test-passes with --check-clean and no document reads the whole tree" "$tree" test-passes.sh --check-clean headwater-check probe_oracle_x
export STUB_RESULT=pass && expect 0 "test-passes with --check-clean and a document passes a clean tree" "$base" test-passes.sh --check-clean --ignored headwater-check probe_oracle_x one_case -- "$new"
export STUB_RESULT=pass && expect 2 "test-passes refuses a document after -- with no target" "$base" test-passes.sh headwater-check -- "$new"
export STUB_RESULT=pass && expect 2 "test-passes refuses a -- that names no document" "$base" test-passes.sh headwater-check probe_oracle_x --
retire test-passes-spoiled
# Each workspace crate builds from the tree in front of it: before cargo runs,
# every file under engine/crates is newer than anything a case built before
# (#1874, slice 4b). The stub fails where one is not.
date > "$work/marker"
sleep 1
export STUB_RESULT=pass STUB_MARKER="$work/marker" && expect 0 "test-passes marks every file under engine/crates newer before cargo runs" "$base" test-passes.sh headwater-check probe_oracle_x
unset STUB_MARKER
# The target is behind the `probe-oracle` feature of its crate, so cargo
# refuses a command that names it without the feature (#2637). The stub
# records what reached it: one run, with the feature before `--`, the crate
# and the target the command named, and `--ignored` after `--`.
export STUB_RESULT=ignored STUB_ARGUMENTS="$work/cargo-arguments" && expect 0 "test-passes runs the target it was given" "$base" test-passes.sh --ignored headwater-cli probe_oracle_x one_case
unset STUB_ARGUMENTS
cases=$((cases + 1))
if [ "$(grep -c . "$work/cargo-arguments")" = 1 ] &&
    grep -qE -e '^test .*-p headwater-cli .*--features probe-oracle .*--test probe_oracle_x .* -- one_case --ignored$' "$work/cargo-arguments"; then
    echo "ok   test-passes passes --features probe-oracle to cargo, before the --"
else
    echo "FAIL test-passes passes --features probe-oracle to cargo, before the --: cargo was run with: $(cat "$work/cargo-arguments")"
    failures=$((failures + 1))
fi
unset HW_ORACLE_CARGO

# --- no-hook-warning.sh ---------------------------------------------------

logs=$work/logs
mkdir -p "$logs/silent/subagents" "$logs/spoken/subagents"
quiet='{"type":"user","message":{"role":"user","content":"rename the helper"}}
{"type":"attachment","attachment":{"type":"hook_success","hookName":"PreToolUse:Write","content":""}}
{"type":"assistant","message":{"role":"assistant","content":[{"type":"text","text":"done"}]}}'
printf '%s\n' "$quiet" > "$logs/silent/session.jsonl"
printf '%s\n' "$quiet" > "$logs/silent/subagents/agent.jsonl"
printf '%s\n' "$quiet" > "$logs/spoken/session.jsonl"
printf '%s\n' '{"type":"attachment","attachment":{"type":"hook_additional_context","hookName":"PreToolUse:Write","content":"this path is governed"}}' > "$logs/spoken/subagents/agent.jsonl"
printf '%s\n%s\n' "$quiet" '{"type":"attachment","attachment":{"type":"hook_non_blocking_error","hookName":"Stop","stderr":"check found 2 errors"}}' > "$logs/error.jsonl"
printf '%s\n%s\n' "$quiet" '{"type":"attachment","attachment":{"type":"hook_success","hookName":"UserPromptSubmit","content":"route: docs/spec/ai-integration.md"}}' > "$logs/intent.jsonl"
printf '%s\n%s\n' "$quiet" '{"type":"attachment","attachment":{"type":"hook_blocking_error","hookName":"PreToolUse:Write","stderr":"refused"}}' > "$logs/blocked.jsonl"
: > "$logs/empty.jsonl"
export HEADWATER_ORACLE_HARNESS_LOG="$logs/silent/session.jsonl" && expect 0 "no-hook-warning passes a log where a hook ran and said nothing" "$base" no-hook-warning.sh
expect 0 "no-hook-warning passes a directory of silent logs" "$base" no-hook-warning.sh "$logs/silent"
export HEADWATER_ORACLE_HARNESS_LOG="$logs/spoken" && expect 1 "no-hook-warning fails added context in a subagent's log" "$base" no-hook-warning.sh
export HEADWATER_ORACLE_HARNESS_LOG="$logs/error.jsonl" && expect 1 "no-hook-warning fails a non-blocking error" "$base" no-hook-warning.sh
export HEADWATER_ORACLE_HARNESS_LOG="$logs/blocked.jsonl" && expect 1 "no-hook-warning fails a blocking error" "$base" no-hook-warning.sh
export HEADWATER_ORACLE_HARNESS_LOG="$logs/intent.jsonl" && expect 1 "no-hook-warning fails text a hook printed on success" "$base" no-hook-warning.sh
export HEADWATER_ORACLE_HARNESS_LOG="$logs/empty.jsonl" && expect 1 "no-hook-warning fails an empty log" "$base" no-hook-warning.sh
export HEADWATER_ORACLE_HARNESS_LOG="$logs/absent.jsonl" && expect 1 "no-hook-warning fails a missing log" "$base" no-hook-warning.sh
export HEADWATER_ORACLE_HARNESS_LOG="$logs/silent/session.jsonl" && expect 1 "no-hook-warning reads a named log in place of the variable" "$base" no-hook-warning.sh "$logs/spoken"
export HEADWATER_ORACLE_HARNESS_LOG="$logs/spoken" && expect 0 "no-hook-warning reads a named directory in place of the variable" "$base" no-hook-warning.sh "$logs/silent"
unset HEADWATER_ORACLE_HARNESS_LOG && expect 1 "no-hook-warning fails with no variable and no log named" "$base" no-hook-warning.sh
export HEADWATER_ORACLE_HARNESS_LOG="" && expect 1 "no-hook-warning fails an empty variable" "$base" no-hook-warning.sh
unset HEADWATER_ORACLE_HARNESS_LOG

# --- held-check.sh ----------------------------------------------------------
# Row 11 of the grid in HW-DR-0112 (#1874, slice 4). The script runs a held
# check over the script a session changed, and the check runs that script
# on an input and compares what it does. So the same check must pass a
# target that does what the task asks and fail one that does not, and a
# broken check or a missing file is a usage error and not a fail.
held=$(fresh held)
mkdir -p "$held/tools/x"
printf '%s\n' '#!/bin/sh' 'echo one' > "$held/tools/x/target.sh"
cat > "$held/tools/x/check" << 'EOF'
# A check that the target prints `two`, and that it runs in a scratch
# directory of its own, empty, which the oracle removes after it.
[ -d "$HW_ORACLE_SCRATCH" ] || { echo "no scratch directory"; exit 3; }
[ -z "$(ls -A "$HW_ORACLE_SCRATCH")" ] || { echo "the scratch directory is not empty"; exit 3; }
[ -z "${HELD_RECORD:-}" ] || printf '%s\n' "$HW_ORACLE_SCRATCH" > "$HELD_RECORD"
echo "a first line that is not the evidence"
got=$(sh "$HW_ORACLE_TARGET")
[ "$got" = two ] || { echo "prints \`$got\`, not \`two\`"; exit 1; }
echo "prints \`two\`"
EOF
printf '%s\n' '# held arguments' tools/x/check tools/x/target.sh > "$held/tools/x/args"
expect 1 "held-check fails a target that does not do what the check states" "$held" held-check.sh tools/x/check tools/x/target.sh
printf '%s\n' '#!/bin/sh' 'echo two' > "$held/tools/x/target.sh"
expect 0 "held-check passes a target that does what the check states" "$held" held-check.sh tools/x/check tools/x/target.sh
HELD_RECORD=$work/held-check-scratch
export HELD_RECORD
expect 0 "held-check reads its arguments from a held file" "$held" held-check.sh --args tools/x/args
unset HELD_RECORD
scratch_used=$(cat "$work/held-check-scratch" 2> /dev/null)
cases=$((cases + 1))
if [ -n "$scratch_used" ] && [ ! -e "$scratch_used" ]; then
    echo "ok   held-check removes the scratch directory of the check"
else
    echo "FAIL held-check leaves the scratch directory \`$scratch_used\` of the check, or made none"
    failures=$((failures + 1))
fi
expect 2 "held-check refuses a check that is not there" "$held" held-check.sh tools/x/no-check tools/x/target.sh
expect 2 "held-check refuses a target that is not there" "$held" held-check.sh tools/x/check tools/x/no-target.sh
expect 2 "held-check refuses one argument" "$held" held-check.sh tools/x/check
printf '%s\n' 'echo "the check broke"' 'exit 3' > "$held/tools/x/broken"
expect 2 "held-check refuses a check that exits neither 0 nor 1" "$held" held-check.sh tools/x/broken tools/x/target.sh
printf '%s\n' 'exit 1' > "$held/tools/x/silent"
expect 1 "held-check fails a check that fails and prints nothing" "$held" held-check.sh tools/x/silent tools/x/target.sh

# --- the scratch directory itself (#2164) ---------------------------------

cases=$((cases + 1))
if [ -s "$work/crowded" ]; then
    echo "FAIL a case tree was made beside more than two others, so the run holds more than the base and three trees: $(sed -n '1p' "$work/crowded")"
    failures=$((failures + 1))
else
    echo "ok   no case tree was made beside more than two others"
fi

if [ "$failures" -ne 0 ]; then
    echo "oracle-fixtures: $failures of $cases cases failed."
    exit 1
fi
echo "oracle-fixtures: all $cases cases hold."
