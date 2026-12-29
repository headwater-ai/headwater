#!/bin/sh
# What holds the library index: the admission section of `docs/taxonomies/README.md`,
# and the vendored copy of that page inside the published package.
#
# Run it from anywhere:
#     sh tools/repo/library-index-fixtures.sh
#
# # THE TWO DEFECTS THIS SUITE EXISTS FOR
#
# ## An entry the index never names, which an adopter is still made to select
#
# The library carried six bundles and the admission table listed five. The
# missing one, `evidence-and-obligation`, is not decoration: `design-spec` and
# `decision-record` both declare `requires: [evidence-and-obligation]`, and the
# `headwater/starter` recipe selects it. So a composer reading the index to
# choose entries had to select a bundle the index gave no name, no link and no
# reason for. Nothing reported that. The lock names no `README.md`, no rule of
# the engine reads a table, and `taxonomy resolve --check` and
# `headwater check --strict` both exited 0 over the omission.
#
# The count was not the defect. The section also narrated itself in ordinals —
# "the second entry", "the fifth entry" — and an ordinal is a count wearing a
# different hat. A row added to the table would have left every one of them
# standing and wrong. So this suite writes down no number of bundles, no number
# of rows and no number of carried files. It asserts SET EQUALITY between two
# populations it reads out of the tree, in both directions, so a bundle added
# without an index entry reddens and an index entry for a bundle that is gone
# reddens too.
#
# ## Source prose and vendored prose drifting apart with every gate green
#
# `docs/taxonomies/README.md` is the authored page and
# `.headwater/packages/headwater-standard/bundles/README.md` is the vendored copy that a
# consumer of `headwater/standard` actually receives. Measured on 2026-09-07:
# appending one line to the authored page alone left `taxonomy resolve --check`
# at exit 0 and `headwater check --strict` at exit 0 with a byte-identical
# report; appending one line to the vendored copy alone did the same. The lock
# names no `README.md` and no `doctrine.md`, and the release digest is compared
# only at `vendor` time, so nothing in the commit gate or in CI reads either
# copy. The two halves of a published page could disagree indefinitely.
#
# Case group 3 compares them by bytes, in both directions, over the population
# the anatomy table itself declares as carried.
#
# # WHAT EACH JUDGE READS
#
# Nothing below is a list of bundle names, entry names or file names. Every
# population is enumerated:
#
#   THE BUNDLES come from `contents.bundles` in
#   `taxonomy-source/headwater-standard/package.yml` — the scalar
#   `headwater_resolve` itself reads — and are the directories under that path
#   which carry a `bundle.yml`. Not a directory listing, because a directory
#   with no `bundle.yml` is not a bundle.
#
#   THE ACCOUNTED-FOR ENTRIES come from the admission section of the same page:
#   the first cell of each table row, plus every entry link written anywhere
#   else in the section. An entry link is a bare directory link, `alpha/`, or
#   a link to the entry's doctrine page with no fragment, `alpha/doctrine.md`.
#   The index links the second shape since #350 served it on the site, where
#   no page answers a bare entry directory. A bundle the table admits is accounted for by
#   its row. A bundle the table refuses is accounted for by the paragraph that
#   names it and says why. Either one satisfies the section; neither one is
#   assumed.
#
#   THE CARRIED PARTS come from the "What an entry ships" table on the same
#   page. Each row names a part, a path in the draft, and where it lands when
#   the entry is published. A row whose destination begins "nowhere" is not
#   carried, which is how `fixtures/` leaves itself out of case group 3 without
#   this file naming it.
#
# # THE POPULATION GUARDS, WHICH ARE NOT COUNTS
#
# Each group opens with a floor of zero. A judge whose population came back
# empty reports green for the wrong reason, and a page whose table stopped
# parsing would otherwise look like a page with nothing wrong. A floor is not a
# count of anything: no expected number is written down here, and none can go
# stale.
#
# # WHAT IT NEEDS, AND WHAT IT WRITES
#
# `awk`, `sed` and `cmp`. It builds no engine, runs none, and opens no socket,
# which is why it can be a required step. Every scratch tree is made under
# `mktemp -d`, the directory goes on an interrupt, and nothing inside this
# checkout is written.
#
# # WHAT THIS SUITE DOES NOT HOLD
#
# The prose. `docs/taxonomies/README.md` is typed `library_doctrine`, so the
# language rules of this engine have read it since #350 (2026-09-25), and this
# suite reimplements none of them — a second copy of a rule living in a script
# is what this repository refuses everywhere else. Until that date the page
# classified to no kind and no language rule read it.
#
# It also holds no reading of the seven admission criteria. Whether a bundle
# MERITS a row is a judgment a reviewer makes and a ruling settles. This suite
# holds only that the section accounts for every bundle one way or the other.

set -u

root=$(cd "$(dirname "$0")/../.." && pwd)
manifest="$root/taxonomy-source/headwater-standard/package.yml"
index="$root/docs/taxonomies/README.md"
vendored="$root/.headwater/packages/headwater-standard/bundles/README.md"

for required in "$manifest" "$index" "$vendored"; do
    if [ ! -f "$required" ]; then
        echo "no \`${required#$root/}\`, so every case here has nothing to judge." >&2
        echo "  This suite stops rather than reporting a row of passes over a" >&2
        echo "  population it could not read." >&2
        exit 1
    fi
done

. "$root/tools/repo/scratch.sh"
scratch=$(mktemp -d) || exit 1
scratch_root "$scratch" || exit 1
trap 'scratch_rm "$scratch"' EXIT HUP INT TERM

passed=0
failed=0

pass() {
    passed=$((passed + 1))
    echo "  ok    $1"
}

fail() {
    failed=$((failed + 1))
    echo "  FAIL  $1"
    echo "          $2"
}

# same NAME EXPECTED ACTUAL
same() {
    if [ "$2" = "$3" ]; then
        pass "$1"
    else
        fail "$1" "expected \`$2\`, got \`$3\`"
    fi
}

# more_than NAME FLOOR ACTUAL — a population that came back empty is a judge
# that measured nothing. This is a floor and never an expected value: no case
# below asserts how many bundles, rows or files there are.
more_than() {
    if [ "$3" -gt "$2" ] 2>/dev/null; then
        pass "$1 ($3)"
    else
        fail "$1" "expected more than $2, got \`$3\`"
    fi
}

# bundles_root MANIFEST — the `contents.bundles` scalar, resolved against the
# directory the manifest sits in. This is the path `headwater_resolve` reads
# `<bundles>/<name>/bundle.yml` under, and it is deliberately not a hard-coded
# `docs/taxonomies`: a publish rewrites this one scalar, so the vendored copy
# of the same manifest names `bundles` instead.
bundles_root() {
    br_dir=$(dirname "$1")
    br_val=$(awk '
        /^contents:/ { inc = 1; next }
        inc && /^[^ #]/ { inc = 0 }
        inc && /^[ \t]+bundles:[ \t]*/ {
            sub(/^[ \t]+bundles:[ \t]*/, "")
            sub(/[ \t]*#.*$/, "")
            sub(/[ \t]+$/, "")
            print
            exit
        }
    ' "$1")
    [ -n "$br_val" ] || return 1
    (cd "$br_dir/$br_val" 2>/dev/null && pwd)
}

# bundles_of ROOT — one name per line, sorted under `LC_ALL=C`: a directory
# under ROOT that carries a `bundle.yml`. A directory without one is not a
# bundle and is not in the population. Pinned because this population is
# compared with `comm`, which collates bytewise regardless of locale (#828).
bundles_of() {
    for bo_dir in "$1"/*/; do
        [ -f "$bo_dir/bundle.yml" ] || continue
        bo_name=${bo_dir%/}
        echo "${bo_name##*/}"
    done | LC_ALL=C sort
}

# bundle_key FILE — the `bundle:` key a `bundle.yml` declares.
bundle_key() {
    awk '/^bundle:[ \t]*/ {
        sub(/^bundle:[ \t]*/, "")
        sub(/[ \t]*#.*$/, "")
        sub(/[ \t]+$/, "")
        print
        exit
    }' "$1"
}

# section_of FILE HEADING-PREFIX — the body of one `##` section, from the
# heading that starts with the given text to the next heading of the same level
# or the end of the file. Written to stdout.
section_of() {
    awk -v want="$2" '
        /^## / {
            if (index($0, "## " want) == 1) { inside = 1; next }
            if (inside) exit
        }
        inside { print }
    ' "$1"
}

# rows_of SECTION-FILE — one line per table row, as
# `entry<TAB>bundle-cell<TAB>tradition-cell`. A row is a `|` line whose first
# cell carries an entry link (see the header), which excludes the header row and the
# delimiter row without either one being named here. The entry is the link
# target with its trailing slash, or its `/doctrine.md`, removed; the other two cells are stripped of
# backticks and surrounding space.
rows_of() {
    awk -F'|' '
        function trim(s) { sub(/^[ \t]+/, "", s); sub(/[ \t]+$/, "", s); return s }
        function bare(s,   i, j, t) {
            i = index(s, "](")
            if (i == 0) return ""
            t = substr(s, i + 2)
            j = index(t, ")")
            if (j == 0) return ""
            t = substr(t, 1, j - 1)
            if (t !~ /^[A-Za-z0-9][A-Za-z0-9._-]*\/(doctrine\.md)?$/) return ""
            sub(/\/(doctrine\.md)?$/, "", t)
            return t
        }
        /^[ \t]*\|/ && NF >= 4 {
            entry = bare($2)
            if (entry == "") next
            b = trim($3); gsub(/`/, "", b)
            t = trim($4)
            print entry "\t" b "\t" t
        }
    ' "$1"
}

# links_outside_rows SECTION-FILE — every entry link written on a line that is
# not a table row, one name per line, sorted and deduplicated. This is how a
# bundle the table refuses is accounted for: a paragraph names it and links it.
# A link that carries a fragment or any other file name, such as
# `evidence-and-obligation/doctrine.md#findings`, is not an entry link and does
# not account for anything.
links_outside_rows() {
    awk '
        function bare(t) {
            if (t !~ /^[A-Za-z0-9][A-Za-z0-9._-]*\/(doctrine\.md)?$/) return ""
            sub(/\/(doctrine\.md)?$/, "", t)
            return t
        }
        /^[ \t]*\|/ { next }
        {
            rest = $0
            while ((i = index(rest, "](")) > 0) {
                rest = substr(rest, i + 2)
                j = index(rest, ")")
                if (j == 0) break
                n = bare(substr(rest, 1, j - 1))
                if (n != "") print n
                rest = substr(rest, j + 1)
            }
        }
    ' "$1" | LC_ALL=C sort -u
}

# accounted_of SECTION-FILE — the entries the section accounts for: a row's
# first cell, or an entry link in its prose. Sorted under `LC_ALL=C`
# to match `bundles_of`, because `accounted_judge` compares the two with
# `comm`, which collates bytewise (#828).
accounted_of() {
    { rows_of "$1" | cut -f1; links_outside_rows "$1"; } | LC_ALL=C sort -u
}

# accounted_judge BUNDLES-FILE ACCOUNTED-FILE — one line per member of the
# symmetric difference, naming which side it is missing from. Empty output is
# set equality. `LC_ALL=C` on both `comm` calls, matching the `LC_ALL=C sort`
# that built each input: `comm` collates bytewise regardless of locale, and a
# population sorted under the ambient locale can disagree with it silently,
# printing a warning to standard error that nothing here used to read (#828).
accounted_judge() {
    LC_ALL=C comm -23 "$1" "$2" | sed 's/^/a bundle the admission section does not account for: /'
    LC_ALL=C comm -13 "$1" "$2" | sed 's/^/an entry the admission section accounts for that is no bundle: /'
}

# row_judge BUNDLES-ROOT SECTION-FILE — one line per row that does not hold up:
# a link target that carries no `bundle.yml`, a Bundle cell that disagrees with
# either the directory name or the `bundle:` key inside it, or a tradition cell
# with nothing in it. Criterion 1 gives that third column its heading, so a row
# with an empty cell is a row claiming a tradition it does not name.
row_judge() {
    rj_root=$1
    rows_of "$2" | while IFS='	' read -r entry cell tradition; do
        if [ ! -f "$rj_root/$entry/bundle.yml" ]; then
            echo "$entry: a row whose link resolves to no bundle"
            continue
        fi
        rj_key=$(bundle_key "$rj_root/$entry/bundle.yml")
        [ "$cell" = "$entry" ] || echo "$entry: the Bundle cell reads \`$cell\`"
        [ "$cell" = "$rj_key" ] || echo "$entry: the Bundle cell disagrees with \`bundle: $rj_key\`"
        [ -n "$tradition" ] || echo "$entry: a row that names no tradition"
    done
}

# add_keys FILE — the top-level addresses a `bundle.yml` writes under `add:`,
# one per line, sorted. A key is a two-space-indented dotted path followed by a
# colon, so `regimes.voice.narrative: {}` and `kinds.evaluation:` are both one
# address and anything nested under them is not.
add_keys() {
    awk '
        /^add:/ { ina = 1; next }
        ina && /^[^ #]/ { ina = 0 }
        ina && /^  [A-Za-z][A-Za-z0-9_.]*:/ {
            sub(/^  /, "")
            sub(/:.*$/, "")
            print
        }
    ' "$1" | LC_ALL=C sort -u
}

# address_judge BUNDLES-ROOT SECTION-FILE — one line per address that a bundle
# WITHOUT A TABLE ROW declares and the section never writes.
#
# A bundle the table admits has a row, a link and a tradition, and a reader
# follows the link for the rest. A bundle the table refuses has none of that,
# so the paragraph naming it is the only place a composer learns what selecting
# it brings. An address left out of that paragraph is invisible, which is the
# defect this case exists for: the first draft of that paragraph listed four of
# the five addresses `evidence-and-obligation` declares and omitted
# `shelves.evaluations`, and nothing anywhere would have reported it.
#
# Only this direction is judged. The reverse — an address written in the
# section that no bundle declares — would refuse `kinds.decision` and
# `voice.declarative`, which the base declares, and the placeholder
# `kinds.<k>.facets.require`. A required check that reddens on correct prose is
# a check the first person it annoys turns off.
address_judge() {
    aj_root=$1
    aj_section=$2
    rows_of "$aj_section" | cut -f1 | LC_ALL=C sort -u >"$scratch/aj.rows"
    bundles_of "$aj_root" | while read -r aj_b; do
        grep -qx "$aj_b" "$scratch/aj.rows" && continue
        add_keys "$aj_root/$aj_b/bundle.yml" | while read -r aj_k; do
            grep -qF -- "\`$aj_k\`" "$aj_section" ||
                echo "$aj_b: the section never writes \`$aj_k\`"
        done
    done
}

# criteria_of INDEX-FILE — the ordinal of each entry-admission criterion, one
# per line. Read out of the numbered bold items of the "Admission criteria"
# section, up to that section's first subheading, because the assembly ladder
# below the subheading numbers itself from 1 again and binds no entry. No count
# of criteria is written here: an eighth criterion binds every refused bundle
# on the day somebody writes it.
criteria_of() {
    section_of "$1" "Admission criteria" | awk '/^### /{exit} 1' |
        sed -n 's/^\*\*\([1-9][0-9]*\)\. .*/\1/p' | LC_ALL=C sort -un
}

# stated_criteria INDEX-FILE — the count the admission-criteria prose states in
# words, as a number. Prints the word itself when the table below does not know
# it, and nothing when the prose states no count.
stated_criteria() {
    section_of "$1" "Admission criteria" | awk '/^### /{exit} 1' |
        sed -n 's/^\([A-Za-z][a-z]*\) criteria\..*/\1/p' | head -1 |
        tr 'A-Z' 'a-z' |
        awk '
            BEGIN {
                split("one two three four five six seven eight nine ten eleven twelve", w, " ")
                for (i in w) n[w[i]] = i
            }
            NF { print (($0 in n) ? n[$0] : $0) }
        '
}

# count_judge INDEX-FILE CRITERIA-FILE — one line when the count the prose
# states and the count the page numbers disagree, naming both numbers.
#
# `criteria_judge` reads its population off the page it polices, which keeps it
# from going stale and leaves it open the other way: delete the line
# `**7. It resolves, and it declares its dependency closure.**` and criterion 7
# leaves the population, the suite returns green, and the bar on every refused
# bundle silently shrinks. `check --strict` and `taxonomy resolve --check` both
# stay at exit 0 over that deletion. Line 15's "Seven criteria" was held by
# nothing.
#
# That is the defect this whole suite exists for, one level up: a stated count
# and a real population that drift, with every gate green. A bar that a
# deletion can meet is the bar the next reader meets that way. So the two are
# held against each other here, and neither number is written down in this
# file: both are read off the page, and the failure names both.
count_judge() {
    ct_stated=$(stated_criteria "$1")
    ct_numbered=$(wc -l <"$2" | tr -d ' ')
    if [ -z "$ct_stated" ]; then
        echo "the admission-criteria prose states no count, and the page numbers $ct_numbered"
    elif [ "$ct_stated" != "$ct_numbered" ]; then
        echo "the prose states $ct_stated criteria and the page numbers $ct_numbered"
    fi
}

# refusal_block SECTION-FILE BUNDLE — the body of the `###` subsection of the
# admission section whose heading names BUNDLE, or nothing when the section
# carries no such subsection. A bundle the table admits is read through its
# row; a bundle the table refuses has no row, so the subsection headed with its
# name is where a reviewer's reading of the criteria against it lives, and a
# sentence about it stranded in another bundle's paragraph is not that reading.
refusal_block() {
    awk -v want="$2" '
        /^#### / { next }
        /^### /  { inside = (index($0, want) > 0); next }
        /^## /   { inside = 0 }
        inside   { print }
    ' "$1"
}

# criteria_judge BUNDLES-ROOT SECTION-FILE CRITERIA-FILE — one line per
# criterion that the section never reads against a bundle WITHOUT A TABLE ROW.
#
# This is `address_judge` again over a second population. An admitted entry
# asserts all seven criteria by having a row at all, and the reviewer who wrote
# the row read them. A refused entry asserts nothing, so the only record that
# anybody weighed criterion 3 or criterion 7 against it is prose that says so.
# The defect this case exists for: the `evidence-and-obligation` refusal read
# criteria 1, 4 and 5 and left 2, 3, 6 and 7 read against no bundle anywhere,
# so a reviewer could not tell a criterion that was measured and held from one
# that nobody had looked at.
criteria_judge() {
    cr_root=$1
    cr_section=$2
    cr_crit=$3
    rows_of "$cr_section" | cut -f1 | LC_ALL=C sort -u >"$scratch/cr.rows"
    bundles_of "$cr_root" | while read -r cr_b; do
        grep -qx "$cr_b" "$scratch/cr.rows" && continue
        refusal_block "$cr_section" "$cr_b" >"$scratch/cr.block"
        if [ ! -s "$scratch/cr.block" ]; then
            echo "$cr_b: the section heads no subsection that reads the criteria against it"
            continue
        fi
        while read -r cr_n; do
            grep -qiE "criterion $cr_n([^0-9]|\$)" "$scratch/cr.block" ||
                echo "$cr_b: the section never reads criterion $cr_n against it"
        done <"$cr_crit"
    done
}

# carried_parts INDEX-FILE — the parts of an entry that a publish carries, one
# per line, read out of the "What an entry ships" table. Column 2 is the path
# in the draft and column 3 says where it lands; a destination beginning
# "nowhere" is a part the artifact does not hold. A directory part keeps its
# trailing slash.
carried_parts() {
    section_of "$1" "What an entry ships" | awk -F'|' '
        function trim(s) { sub(/^[ \t]+/, "", s); sub(/[ \t]+$/, "", s); return s }
        /^[ \t]*\|/ && NF >= 4 {
            p = trim($3); gsub(/`/, "", p)
            d = trim($4)
            if (p == "" || p ~ /^-+$/ || p == "Path in the draft") next
            if (tolower(d) ~ /^nowhere/) next
            print p
        }
    '
}

# files_under DIR — every regular file under DIR, as a path relative to DIR.
# Feeds `carried_judge`'s `cj_compare`, never a `comm`, but this file also
# runs `comm` elsewhere, and the coarser rule `tools/repo/collation-fixtures.sh`
# holds is that every `sort` in a file that runs `comm` at all is pinned.
files_under() {
    [ -d "$1" ] || return 0
    (cd "$1" && find . -type f | sed 's|^\./||' | LC_ALL=C sort)
}

# carried_judge SRC VEND PARTS-FILE — one line per carried file that is missing
# from one side or differs in bytes between them. Both directions, so a file
# the vendored copy holds and the source does not is reported too. The index
# page itself is compared as well, because that page is the one both defects
# above were found on.
carried_judge() {
    cj_src=$1
    cj_vend=$2
    cj_parts=$3
    cj_compare() {
        if [ ! -f "$cj_src/$1" ]; then
            echo "$1: carried by the artifact and absent from the source"
        elif [ ! -f "$cj_vend/$1" ]; then
            echo "$1: authored in the source and absent from the artifact"
        elif ! cmp -s "$cj_src/$1" "$cj_vend/$1"; then
            echo "$1: the source and the vendored copy differ"
        fi
    }
    cj_compare "README.md"
    for cj_b in $(bundles_of "$cj_src") $(bundles_of "$cj_vend"); do
        echo "$cj_b"
    done | LC_ALL=C sort -u | while read -r cj_b; do
        while read -r cj_part; do
            case $cj_part in
                */)
                    { files_under "$cj_src/$cj_b/${cj_part%/}"
                      files_under "$cj_vend/$cj_b/${cj_part%/}"; } | LC_ALL=C sort -u |
                    while read -r cj_f; do
                        cj_compare "$cj_b/$cj_part$cj_f"
                    done
                    ;;
                *) cj_compare "$cj_b/$cj_part" ;;
            esac
        done <"$cj_parts"
    done
}

# ---------------------------------------------------------------------------

lib=$(bundles_root "$manifest") || lib=
if [ -z "$lib" ] || [ ! -d "$lib" ]; then
    echo "\`contents.bundles\` in the package manifest names no directory that" >&2
    echo "  exists, so the bundle population cannot be read. This suite stops" >&2
    echo "  rather than reporting passes over an empty set." >&2
    exit 1
fi

# From here on, standard error is captured rather than printed: a `sort` or a
# `comm` this suite runs that writes a diagnostic (for instance `comm`'s
# "file … is not in sorted order", the exact warning a collation mismatch
# produces and that nothing used to read, #828) fails the case near the
# bottom of this file instead of leaving a line on the console nobody reads.
# fd 3 holds the real standard error so it can be restored before the summary.
exec 3>&2 2>"$scratch/stderr"

section_of "$index" "Admission, and what is admitted" >"$scratch/section"
bundles_of "$lib" >"$scratch/bundles"
accounted_of "$scratch/section" >"$scratch/accounted"
carried_parts "$index" >"$scratch/parts"
criteria_of "$index" >"$scratch/criteria"

echo "the bundles this library carries, and the entries its index accounts for"

# 1a. Both populations, and the parts population, are non-empty. A judge whose
#     input went empty passes everything below it for the wrong reason.
more_than "the manifest names a bundles directory that holds bundles" 0 \
    "$(wc -l <"$scratch/bundles" | tr -d ' ')"
more_than "the admission section accounts for entries" 0 \
    "$(wc -l <"$scratch/accounted" | tr -d ' ')"
more_than "the anatomy table names parts a publish carries" 0 \
    "$(wc -l <"$scratch/parts" | tr -d ' ')"

# 1b. Set equality, both directions. This is the case #510 was filed for.
same "every bundle is accounted for, and every entry accounted for is a bundle" \
    "" "$(accounted_judge "$scratch/bundles" "$scratch/accounted" | tr '\n' '|')"

# 1c. Each row resolves, agrees with its directory and with the `bundle:` key
#     inside it, and names a tradition.
same "every admitted row resolves and names its bundle and its tradition" \
    "" "$(row_judge "$lib" "$scratch/section" | tr '\n' '|')"

# 1d. Every bundle a `requires:` line names, and every bundle the publisher's
#     own assembly recipes select, is accounted for by the section. This is the
#     half that makes the omission adopter-facing rather than cosmetic: a
#     composer who takes an admitted entry is made to take its closure too.
{
    for req in "$lib"/*/bundle.yml; do
        [ -f "$req" ] || continue
        sed -n 's/^requires:[ \t]*\[\(.*\)\][ \t]*$/\1/p' "$req" |
            tr ',' '\n' | sed 's/[][ "'"'"']//g' | grep -v '^$' || true
    done
    for rec in "$root"/taxonomy-source/headwater-standard/assemblies/*/assembly.yml; do
        [ -f "$rec" ] || continue
        sed -n 's/^[ \t]*bundles:[ \t]*\[\(.*\)\][ \t]*$/\1/p' "$rec" |
            tr ',' '\n' | sed 's/[][ "'"'"']//g' | grep -v '^$' || true
    done
} | LC_ALL=C sort -u >"$scratch/depended"
more_than "some bundle is required by another or selected by a recipe" 0 \
    "$(wc -l <"$scratch/depended" | tr -d ' ')"
# `LC_ALL=C` on both this sort and the comparison below, matching
# `accounted_of`'s own `LC_ALL=C sort`: `comm` collates bytewise and the two
# populations must agree on order or the comparison is silently wrong (#828).
same "every bundle a requires line or a recipe names is accounted for" \
    "" "$(LC_ALL=C comm -23 "$scratch/depended" "$scratch/accounted" |
          sed 's/^/an entry a consumer is made to select and the index never names: /' |
          tr '\n' '|')"

# 1e. A bundle the table refuses has no row to follow, so the paragraph that
#     names it is the whole of what a composer learns about it. Every address
#     it declares is written there, enumerated out of its `bundle.yml`. This
#     case exists because the first draft of that paragraph listed four of five
#     and omitted `shelves.evaluations`.
same "every address a refused bundle declares is written in the section" \
    "" "$(address_judge "$lib" "$scratch/section" | tr '\n' '|')"

# 1f. A bundle the table refuses is the one entry of this library that no
#     reviewer's row stands behind, so the section owes it a reading of every
#     criterion rather than of the ones that refuse it. The criteria population
#     is read off the same page, so the judge cannot go stale against it.
more_than "the admission section numbers the criteria an entry is judged against" 0 \
    "$(wc -l <"$scratch/criteria" | tr -d ' ')"
same "every criterion is read against every bundle the table refuses" \
    "" "$(criteria_judge "$lib" "$scratch/section" "$scratch/criteria" | tr '\n' '|')"

# 1g. The count the prose states and the count the page numbers, against each
#     other. Case 1f reads its bar off the page, so a deleted criterion shrinks
#     the bar rather than breaking it. This is what makes the deletion loud,
#     and it is case 1b's own defect one level up.
same "the criteria the prose counts and the criteria the page numbers agree" \
    "" "$(count_judge "$index" "$scratch/criteria" | tr '\n' '|')"

echo
echo "the judges, provoked over scratch trees"

mkdir -p "$scratch/lib/alpha" "$scratch/lib/beta" "$scratch/lib/loose"
printf 'bundle: alpha\nrequires: []\n\nadd:\n  kinds.one:\n    purpose: rationale\n' \
    >"$scratch/lib/alpha/bundle.yml"
printf 'bundle: beta\nrequires: []\n\nadd:\n  kinds.two:\n    purpose: rationale\n  shelves.two: {}\n' \
    >"$scratch/lib/beta/bundle.yml"
printf 'not a bundle\n' >"$scratch/lib/loose/notes.md"

write_section() {
    ws_out=$1
    shift
    printf '## Admission, and what is admitted\n\n' >"$ws_out"
    printf '%s\n' "$@" >>"$ws_out"
}

# 2a. A directory with no `bundle.yml` is not in the population, so an index
#     that never mentions `loose` is not wrong about it.
write_section "$scratch/arms.a" \
    '| Entry | Bundle | The tradition |' \
    '|---|---|---|' \
    '| [`alpha`](alpha/) | `alpha` | A tradition |' \
    '| [`beta`](beta/) | `beta` | Another tradition |'
accounted_of "$scratch/arms.a" >"$scratch/arms.a.acc"
bundles_of "$scratch/lib" >"$scratch/arms.lib"
same "  a directory carrying no bundle.yml is not a bundle" \
    "" "$(accounted_judge "$scratch/arms.lib" "$scratch/arms.a.acc" | tr '\n' '|')"

# 2b. A bundle with no row and no paragraph link. This is #510 exactly.
write_section "$scratch/arms.b" \
    '| Entry | Bundle | The tradition |' \
    '|---|---|---|' \
    '| [`alpha`](alpha/) | `alpha` | A tradition |'
accounted_of "$scratch/arms.b" >"$scratch/arms.b.acc"
same "  a bundle the section never names is refused" \
    "a bundle the admission section does not account for: beta|" \
    "$(accounted_judge "$scratch/arms.lib" "$scratch/arms.b.acc" | tr '\n' '|')"

# 2c. The same bundle, accounted for by a paragraph rather than by a row. A
#     refusal stated in prose satisfies the section, which is the shape this
#     library uses for a bundle that meets no tradition to put in column three.
write_section "$scratch/arms.c" \
    '| Entry | Bundle | The tradition |' \
    '|---|---|---|' \
    '| [`alpha`](alpha/) | `alpha` | A tradition |' \
    '' \
    'The [`beta`](beta/) bundle is not an admitted entry, and `alpha` requires it.'
accounted_of "$scratch/arms.c" >"$scratch/arms.c.acc"
same "  a paragraph that names and links a bundle accounts for it" \
    "" "$(accounted_judge "$scratch/arms.lib" "$scratch/arms.c.acc" | tr '\n' '|')"

# 2c'. That same paragraph accounts for the bundle and still leaves a composer
#      without one of the two addresses selecting it brings. A row-bearing
#      bundle is exempt: `alpha` declares `kinds.one` and no paragraph writes
#      it, and the judge is silent about that because `alpha` has a row to
#      follow.
same "  a paragraph that names a bundle and omits one of its addresses is refused" \
    "beta: the section never writes \`kinds.two\`|beta: the section never writes \`shelves.two\`|" \
    "$(address_judge "$scratch/lib" "$scratch/arms.c" | tr '\n' '|')"
write_section "$scratch/arms.c2" \
    '| Entry | Bundle | The tradition |' \
    '|---|---|---|' \
    '| [`alpha`](alpha/) | `alpha` | A tradition |' \
    '' \
    'The [`beta`](beta/) bundle is not an admitted entry. It declares `kinds.two` and `shelves.two`.'
same "  and the same paragraph writing both of them is clean" \
    "" "$(address_judge "$scratch/lib" "$scratch/arms.c2" | tr '\n' '|')"

# 2c3. The criteria judge over the same pair of scratch bundles, on a ladder of
#      two criteria rather than of seven. The population comes from a file, so
#      these arms hold whatever the page numbers and nothing here has to be
#      rewritten when the ladder grows.
printf '1\n2\n' >"$scratch/arms.crit"
same "  a refused bundle with no subsection of its own is refused" \
    "beta: the section heads no subsection that reads the criteria against it|" \
    "$(criteria_judge "$scratch/lib" "$scratch/arms.c2" "$scratch/arms.crit" | tr '\n' '|')"

# 2c4. A subsection headed with the bundle's name that reads one criterion of
#      the two. This is the shape the `evidence-and-obligation` refusal was in:
#      a reading of the criteria that refuse an entry, and silence on the rest.
write_section "$scratch/arms.c3" \
    '| Entry | Bundle | The tradition |' \
    '|---|---|---|' \
    '| [`alpha`](alpha/) | `alpha` | A tradition |' \
    '' \
    '### The bundle the table does not admit: beta' \
    '' \
    'The [`beta`](beta/) bundle declares `kinds.two` and `shelves.two`.' \
    '' \
    'Criterion 1 refuses it, because it models no tradition.'
same "  a subsection that reads one criterion of two is refused on the other" \
    "beta: the section never reads criterion 2 against it|" \
    "$(criteria_judge "$scratch/lib" "$scratch/arms.c3" "$scratch/arms.crit" | tr '\n' '|')"

# 2c5. Both criteria read inside the subsection, and the judge is clean. The
#      `alpha` row is exempt throughout: no paragraph anywhere reads a
#      criterion against it and the judge says nothing, because a row is the
#      reviewer's assertion that all of them held.
write_section "$scratch/arms.c4" \
    '| Entry | Bundle | The tradition |' \
    '|---|---|---|' \
    '| [`alpha`](alpha/) | `alpha` | A tradition |' \
    '' \
    '### The bundle the table does not admit: beta' \
    '' \
    'The [`beta`](beta/) bundle declares `kinds.two` and `shelves.two`.' \
    '' \
    'Criterion 1 refuses it, because it models no tradition. Criterion 2 holds: it ships the whole anatomy.'
same "  and a subsection that reads both of them is clean" \
    "" "$(criteria_judge "$scratch/lib" "$scratch/arms.c4" "$scratch/arms.crit" | tr '\n' '|')"

# 2c6. A criterion read against the bundle outside its subsection does not
#      count. A sentence in another entry's paragraph that happens to name this
#      bundle is not a reading of the criterion against it, and the first draft
#      of this judge counted one.
write_section "$scratch/arms.c5" \
    '| Entry | Bundle | The tradition |' \
    '|---|---|---|' \
    '| [`alpha`](alpha/) | `alpha` | A tradition |' \
    '' \
    'Criterion 2 is what cost `alpha`, which declares `requires: [beta]`.' \
    '' \
    '### The bundle the table does not admit: beta' \
    '' \
    'The [`beta`](beta/) bundle declares `kinds.two` and `shelves.two`.' \
    '' \
    'Criterion 1 refuses it, because it models no tradition.'
same "  a criterion read outside the subsection is not read against the bundle" \
    "beta: the section never reads criterion 2 against it|" \
    "$(criteria_judge "$scratch/lib" "$scratch/arms.c5" "$scratch/arms.crit" | tr '\n' '|')"

# 2c7. Two-digit safety. A ladder that reaches criterion 10 is not satisfied by
#      a sentence that reads criterion 1.
printf '1\n10\n' >"$scratch/arms.crit10"
same "  a reading of criterion 1 does not satisfy criterion 10" \
    "beta: the section never reads criterion 10 against it|" \
    "$(criteria_judge "$scratch/lib" "$scratch/arms.c3" "$scratch/arms.crit10" | tr '\n' '|')"

# 2c8. The criteria population itself, read off a page rather than written
#      here. A section whose entry ladder is two long yields two, and the
#      assembly ladder below the first subheading does not add to it.
printf '## Admission criteria\n\n**1. First.** Prose.\n\n**2. Second.** Prose.\n\n### Assembly admission\n\n**1. One.** Prose.\n\n**2. Two.** Prose.\n\n**3. Three.** Prose.\n' \
    >"$scratch/arms.index"
same "  the criteria population stops at the first subheading" \
    "1 2" "$(criteria_of "$scratch/arms.index" | tr '\n' ' ' | sed 's/ $//')"

# 2c9. The stated count against the numbered items, over the same scratch page.
#      A page that states its count in words and numbers that many is clean,
#      and the count word is read rather than assumed: the arm below states
#      "Two" and the assembly ladder under the subheading states "Three".
printf '## Admission criteria\n\nTwo criteria. Prose about them.\n\n**1. First.** Prose.\n\n**2. Second.** Prose.\n\n### Assembly admission\n\nThree criteria.\n\n**1. One.** Prose.\n\n**2. Two.** Prose.\n\n**3. Three.** Prose.\n' \
    >"$scratch/arms.count.ok"
criteria_of "$scratch/arms.count.ok" >"$scratch/arms.count.ok.crit"
same "  a page that states its count and numbers that many is clean" \
    "" "$(count_judge "$scratch/arms.count.ok" "$scratch/arms.count.ok.crit" | tr '\n' '|')"

# 2c10. The deletion this case exists for: the last numbered item removed and
#       the stated count left standing. The population shrinks to two, case 1f
#       would still report green over it, and this judge names both numbers.
printf '## Admission criteria\n\nThree criteria. Prose about them.\n\n**1. First.** Prose.\n\n**2. Second.** Prose.\n' \
    >"$scratch/arms.count.gone"
criteria_of "$scratch/arms.count.gone" >"$scratch/arms.count.gone.crit"
same "  a deleted criterion with the stated count left standing is refused" \
    "the prose states 3 criteria and the page numbers 2|" \
    "$(count_judge "$scratch/arms.count.gone" "$scratch/arms.count.gone.crit" | tr '\n' '|')"

# 2c11. The other direction: an eighth criterion written and the stated count
#       not raised. The bar grew and the sentence above it did not.
printf '## Admission criteria\n\nTwo criteria. Prose about them.\n\n**1. First.** Prose.\n\n**2. Second.** Prose.\n\n**3. Third.** Prose.\n' \
    >"$scratch/arms.count.extra"
criteria_of "$scratch/arms.count.extra" >"$scratch/arms.count.extra.crit"
same "  a criterion added without raising the stated count is refused" \
    "the prose states 2 criteria and the page numbers 3|" \
    "$(count_judge "$scratch/arms.count.extra" "$scratch/arms.count.extra.crit" | tr '\n' '|')"

# 2c12. The sentence deleted instead of the item. A page that numbers items and
#       states no count at all leaves the population held by nothing, which is
#       the same silence by a different route.
printf '## Admission criteria\n\nProse that counts nothing.\n\n**1. First.** Prose.\n\n**2. Second.** Prose.\n' \
    >"$scratch/arms.count.none"
criteria_of "$scratch/arms.count.none" >"$scratch/arms.count.none.crit"
same "  a page that states no count at all is refused" \
    "the admission-criteria prose states no count, and the page numbers 2|" \
    "$(count_judge "$scratch/arms.count.none" "$scratch/arms.count.none.crit" | tr '\n' '|')"

# 2c13. A count word this table does not map is refused rather than read as
#       zero, so renaming "Seven" to something vague does not silence the case.
printf '## Admission criteria\n\nSeveral criteria. Prose about them.\n\n**1. First.** Prose.\n\n**2. Second.** Prose.\n' \
    >"$scratch/arms.count.vague"
criteria_of "$scratch/arms.count.vague" >"$scratch/arms.count.vague.crit"
same "  a count word that names no number is refused" \
    "the prose states several criteria and the page numbers 2|" \
    "$(count_judge "$scratch/arms.count.vague" "$scratch/arms.count.vague.crit" | tr '\n' '|')"

# 2d. A link that carries a file name accounts for nothing, so a doctrine link
#     cannot stand in for the paragraph that owes the reason.
write_section "$scratch/arms.d" \
    '| Entry | Bundle | The tradition |' \
    '|---|---|---|' \
    '| [`alpha`](alpha/) | `alpha` | A tradition |' \
    '' \
    'See the [beta doctrine](beta/doctrine.md#findings) for the rest.'
accounted_of "$scratch/arms.d" >"$scratch/arms.d.acc"
same "  a link to a file inside a bundle does not account for the bundle" \
    "a bundle the admission section does not account for: beta|" \
    "$(accounted_judge "$scratch/arms.lib" "$scratch/arms.d.acc" | tr '\n' '|')"

# 2d'. The entry's doctrine page with no fragment is the entry link the index
#      writes since #350, in a row and in a paragraph alike. Any other file
#      name inside the bundle still accounts for nothing.
write_section "$scratch/arms.d2" \
    '| Entry | Bundle | The tradition |' \
    '|---|---|---|' \
    '| [`alpha`](alpha/doctrine.md) | `alpha` | A tradition |' \
    '' \
    'The [`beta`](beta/doctrine.md) bundle is not an admitted entry.'
accounted_of "$scratch/arms.d2" >"$scratch/arms.d2.acc"
same "  a doctrine link with no fragment accounts for the bundle, in a row and in prose" \
    "" \
    "$(accounted_judge "$scratch/arms.lib" "$scratch/arms.d2.acc" | tr '\n' '|')"
write_section "$scratch/arms.d3" \
    '| Entry | Bundle | The tradition |' \
    '|---|---|---|' \
    '| [`alpha`](alpha/) | `alpha` | A tradition |' \
    '' \
    'The [`beta`](beta/bundle.yml) bundle is not an admitted entry.'
accounted_of "$scratch/arms.d3" >"$scratch/arms.d3.acc"
same "  and a link to another file in the bundle still does not" \
    "a bundle the admission section does not account for: beta|" \
    "$(accounted_judge "$scratch/arms.lib" "$scratch/arms.d3.acc" | tr '\n' '|')"

# 2e. A row for a bundle that is gone.
write_section "$scratch/arms.e" \
    '| Entry | Bundle | The tradition |' \
    '|---|---|---|' \
    '| [`alpha`](alpha/) | `alpha` | A tradition |' \
    '| [`beta`](beta/) | `beta` | Another tradition |' \
    '| [`gamma`](gamma/) | `gamma` | A third tradition |'
accounted_of "$scratch/arms.e" >"$scratch/arms.e.acc"
same "  a row for a bundle that does not exist is refused" \
    "an entry the admission section accounts for that is no bundle: gamma|" \
    "$(accounted_judge "$scratch/arms.lib" "$scratch/arms.e.acc" | tr '\n' '|')"
same "  and the row judge names it too" \
    "gamma: a row whose link resolves to no bundle|" \
    "$(row_judge "$scratch/lib" "$scratch/arms.e" | tr '\n' '|')"

# 2f. A Bundle cell that disagrees with the directory and with the key inside
#     it, and a row with an empty tradition cell.
write_section "$scratch/arms.f" \
    '| Entry | Bundle | The tradition |' \
    '|---|---|---|' \
    '| [`alpha`](alpha/) | `alfa` | A tradition |' \
    '| [`beta`](beta/) | `beta` |  |'
same "  a Bundle cell that names the wrong bundle is refused, twice over" \
    "alpha: the Bundle cell reads \`alfa\`|alpha: the Bundle cell disagrees with \`bundle: alpha\`|beta: a row that names no tradition|" \
    "$(row_judge "$scratch/lib" "$scratch/arms.f" | tr '\n' '|')"

# 2g. A `bundle:` key inside the file that disagrees with its directory, which
#     the row cannot be right about in both places at once.
printf 'bundle: bravo\nrequires: []\n' >"$scratch/lib/beta/bundle.yml"
same "  a bundle.yml whose key disagrees with its directory is refused" \
    "beta: the Bundle cell disagrees with \`bundle: bravo\`|" \
    "$(row_judge "$scratch/lib" "$scratch/arms.a" | tr '\n' '|')"
printf 'bundle: beta\nrequires: []\n' >"$scratch/lib/beta/bundle.yml"

# 2h. The defect this suite exists to catch (#828): `comm` collates bytewise
#     and a locale-aware `sort` does not. `fileA` and `file_a` is a verified
#     pair on this host — `sort -c` accepts the ambient order, `LC_ALL=C
#     sort -c` disagrees with it — so a bundle population holding both and an
#     admission section accounting for only one of them (`file_a` is the
#     truly unaccounted bundle here) is the shape #828 was filed for.
#     Unpinned, `comm` does not just warn: it misreports the ACCOUNTED-FOR
#     `fileA` as unaccounted too, alongside the real defect, because the
#     disorder it detects between the two files derails the merge — a wrong
#     answer at exit 0, since nothing before this issue read `comm`'s
#     standard error. Verified by hand before this case was written: run
#     unpinned against these two exact populations and both `fileA` and
#     `file_a` come back as missing; run `LC_ALL=C` and only the real
#     defect, `file_a`, does. `bundles_of` and `accounted_of` both sort
#     under `LC_ALL=C` now, so `accounted_judge` reports the one bundle
#     that is truly unaccounted and nothing else, and the standard-error
#     case at the end of this file fails the run if `sort` or `comm` write
#     a warning instead of agreeing silently on everything else.
mkdir -p "$scratch/coll/lib/fileA" "$scratch/coll/lib/file_a"
printf 'bundle: fileA\nrequires: []\n' >"$scratch/coll/lib/fileA/bundle.yml"
printf 'bundle: file_a\nrequires: []\n' >"$scratch/coll/lib/file_a/bundle.yml"
write_section "$scratch/coll/section" \
    '| Entry | Bundle | The tradition |' \
    '|---|---|---|' \
    '| [`fileA`](fileA/) | `fileA` | Another tradition |'
bundles_of "$scratch/coll/lib" >"$scratch/coll/bundles"
accounted_of "$scratch/coll/section" >"$scratch/coll/accounted"
same "  the one bundle a collation-adversarial pair truly leaves unaccounted, and only it" \
    "a bundle the admission section does not account for: file_a|" \
    "$(accounted_judge "$scratch/coll/bundles" "$scratch/coll/accounted" | tr '\n' '|')"

echo
echo "the authored page and the copy a consumer receives"

# 3a. The carried population is what the anatomy table declares, and the part
#     it declares as landing nowhere is absent from it. Reading that exclusion
#     off the page is what keeps `fixtures/` out of case 3b without this file
#     naming a directory.
same "the anatomy table keeps the part that lands nowhere out of the carried set" \
    "" "$(grep -c 'fixtures/' "$scratch/parts" | grep -v '^0$' || true)"
more_than "the carried set holds the schema, the doctrine and the templates" 1 \
    "$(wc -l <"$scratch/parts" | tr -d ' ')"

# 3b. Every carried file, in both directions, by bytes. Measured on
#     2026-09-07: one appended line on either side of this pair passes
#     `taxonomy resolve --check` and `headwater check --strict` at exit 0.
same "the source library and the vendored bundles are byte-identical where carried" \
    "" "$(carried_judge "$lib" "$root/.headwater/packages/headwater-standard/bundles" \
            "$scratch/parts" | tr '\n' '|')"

# 3c. The drift judge, provoked in all three shapes it refuses, over a scratch
#     pair. A judge whose failure nobody has seen holds nothing.
mkdir -p "$scratch/src/alpha/templates" "$scratch/vend/alpha/templates"
printf 'index\n' >"$scratch/src/README.md"
printf 'index\n' >"$scratch/vend/README.md"
printf 'bundle: alpha\n' >"$scratch/src/alpha/bundle.yml"
printf 'bundle: alpha\n' >"$scratch/vend/alpha/bundle.yml"
printf 'doctrine\n' >"$scratch/src/alpha/doctrine.md"
printf 'doctrine\n' >"$scratch/vend/alpha/doctrine.md"
printf 'template\n' >"$scratch/src/alpha/templates/one.md"
printf 'template\n' >"$scratch/vend/alpha/templates/one.md"
mkdir -p "$scratch/src/alpha/fixtures"
printf 'a corpus the artifact never carries\n' >"$scratch/src/alpha/fixtures/case.md"
same "  a matched pair, with a source-only fixtures directory, is clean" \
    "" "$(carried_judge "$scratch/src" "$scratch/vend" "$scratch/parts" | tr '\n' '|')"

printf '\nA line that exists only in the authored source.\n' >>"$scratch/src/README.md"
same "  one appended line on the index page is drift" \
    "README.md: the source and the vendored copy differ|" \
    "$(carried_judge "$scratch/src" "$scratch/vend" "$scratch/parts" | tr '\n' '|')"
printf 'index\n' >"$scratch/src/README.md"

printf 'edited\n' >>"$scratch/vend/alpha/doctrine.md"
printf 'extra\n' >"$scratch/vend/alpha/templates/two.md"
rm "$scratch/vend/alpha/bundle.yml"
same "  a doctrine edited in the artifact, a template only it holds, and a schema only the source holds" \
    "alpha/bundle.yml: authored in the source and absent from the artifact|alpha/doctrine.md: the source and the vendored copy differ|alpha/templates/two.md: carried by the artifact and absent from the source|" \
    "$(carried_judge "$scratch/src" "$scratch/vend" "$scratch/parts" | tr '\n' '|')"

# ---------------------------------------------------------------------------
# 4. The `procedure` purpose, held as an exclusive or.
#
# The admission section records that no entry of this library serves the
# `procedure` purpose, and that which tradition should supply one is an open
# ruling. That sentence is a claim about the bundle sources, and nothing read
# it. `taxonomy resolve --check` and `headwater check --strict` both exit 0
# over this page either way. The language rules have read the page since #350
# (2026-09-25), and no rule reads a claim about the bundle sources.
#
# The failure this guards is the quiet one. A later entry admits a procedure
# kind, the ruling closes, and the paragraph goes on telling an adopter to
# write their own overlay because the library has nothing. Nobody rereads a
# gap notice on the day the gap closes.
#
# So the judge is an exclusive or over two populations it reads rather than
# lists: either a source declares the purpose, or the section records that none
# does. Never both, and never neither. Deleting the paragraph reddens this, and
# so does adding the purpose without touching the paragraph.
#
# What it reads for "the section records the gap" is the bare token `procedure`
# in backticks, anywhere in that section, and that proxy has one measured false
# positive. On 2026-09-11 the index gained a paragraph reading criterion 7
# against `diataxis-site`, which named the purpose the entry serves and recorded
# no gap at all. The judge refused it. The prose was reworded rather than the
# proxy loosened, because the arm that fires here has no anchor text to match on
# instead: this library declares the purpose today, so no gap paragraph exists
# to name. A later reader who does write one can tighten this to that sentence.

# procedure_declared FILE... — `yes` when any named source declares the
# `procedure` purpose or a kind that serves it, `no` otherwise. Comments are
# stripped first, because every argument for and against this purpose in this
# repository is written in a comment inside one of these same files, and a
# judge that read those would answer the opposite of the truth.
#
# Three shapes count, because the base package and a bundle write the same
# declaration differently. A `purposes:` block with a `procedure:` member is
# how the base declares one. A `purposes.procedure:` operation is how a bundle
# adds one. A `purpose: procedure` member is a kind that serves it, in block
# style or inside a flow mapping.
procedure_declared() {
    for pdc_f in "$@"; do
        [ -f "$pdc_f" ] || continue
        if awk '
            { sub(/#.*$/, "") }
            /^purposes:[ \t]*$/                          { inp = 1; next }
            /^[^ \t]/                                    { inp = 0 }
            inp && /^[ \t]+procedure[ \t]*:/             { found = 1 }
            /^[ \t]*purposes\.procedure[ \t]*:/          { found = 1 }
            /purpose[ \t]*:[ \t]*procedure([ \t,}]|$)/   { found = 1 }
            END { exit !found }
        ' "$pdc_f"; then
            echo yes
            return
        fi
    done
    echo no
}

# procedure_judge BASE BUNDLES-ROOT INDEX — one line per refusal, nothing when
# the two agree.
procedure_judge() {
    pj_sources="$1"
    for pj_b in "$2"/*/; do
        [ -f "$pj_b/bundle.yml" ] || continue
        pj_sources="$pj_sources $pj_b/bundle.yml"
    done
    # shellcheck disable=SC2086
    pj_declared=$(procedure_declared $pj_sources)
    if section_of "$3" "Admission, and what is admitted" \
        | grep -q '`procedure`'; then
        pj_recorded=yes
    else
        pj_recorded=no
    fi
    if [ "$pj_declared" = yes ] && [ "$pj_recorded" = yes ]; then
        echo "a source declares \`procedure\` and the index still records the gap"
    fi
    if [ "$pj_declared" = no ] && [ "$pj_recorded" = no ]; then
        echo "no source declares \`procedure\` and the index does not say so"
    fi
}

# 4a. This library, now. The paragraph stands and no source declares it.
same "the \`procedure\` gap and the index agree" \
    "" "$(procedure_judge "$root/taxonomy-source/headwater-standard/taxonomy.yml" \
            "$lib" "$index" | tr '\n' '|')"

# 4b. The vendored copy of the page is judged against the vendored sources, so
#     the artifact a consumer receives cannot record a different gap.
same "the vendored copy records the same gap as the vendored sources" \
    "" "$(procedure_judge "$root/.headwater/packages/headwater-standard/taxonomy.yml" \
            "$root/.headwater/packages/headwater-standard/bundles" "$vendored" | tr '\n' '|')"

# 4c. Both refusals, provoked over scratch files. A judge whose failure nobody
#     has seen holds nothing, and each half of an exclusive or fails for its
#     own reason.
mkdir -p "$scratch/pd/beta"
printf 'purposes:\n  rationale:\n    intent: why\n' >"$scratch/pd/base.yml"
printf 'bundle: beta\nadd:\n  kinds.note:\n    purpose: rationale\n' \
    >"$scratch/pd/beta/bundle.yml"
printf '## Admission, and what is admitted\n\nNothing here names the missing purpose.\n' \
    >"$scratch/pd/index.md"
same "  a library with no procedure purpose and an index that does not say so" \
    "no source declares \`procedure\` and the index does not say so|" \
    "$(procedure_judge "$scratch/pd/base.yml" "$scratch/pd/beta/.." \
        "$scratch/pd/index.md" | tr '\n' '|')"

printf '## Admission, and what is admitted\n\nNo entry serves the `procedure` purpose.\n' \
    >"$scratch/pd/index.md"
same "  the same library once the index records the gap" \
    "" "$(procedure_judge "$scratch/pd/base.yml" "$scratch/pd/beta/.." \
        "$scratch/pd/index.md" | tr '\n' '|')"

printf 'bundle: beta\nadd:\n  purposes.procedure:\n    intent: the steps\n' \
    >"$scratch/pd/beta/bundle.yml"
same "  a bundle that adds the purpose, under an index that still records the gap" \
    "a source declares \`procedure\` and the index still records the gap|" \
    "$(procedure_judge "$scratch/pd/base.yml" "$scratch/pd/beta/.." \
        "$scratch/pd/index.md" | tr '\n' '|')"

printf 'bundle: beta\nadd:\n  kinds.playbook: {purpose: procedure, lifecycle: standard}\n' \
    >"$scratch/pd/beta/bundle.yml"
same "  a kind serving the purpose in flow style is found the same way" \
    "a source declares \`procedure\` and the index still records the gap|" \
    "$(procedure_judge "$scratch/pd/base.yml" "$scratch/pd/beta/.." \
        "$scratch/pd/index.md" | tr '\n' '|')"

printf 'purposes:\n  procedure:\n    intent: the steps\n' >"$scratch/pd/base.yml"
printf 'bundle: beta\nadd:\n  kinds.note:\n    purpose: rationale\n' \
    >"$scratch/pd/beta/bundle.yml"
same "  the base declaring it in a nested block is found the same way" \
    "a source declares \`procedure\` and the index still records the gap|" \
    "$(procedure_judge "$scratch/pd/base.yml" "$scratch/pd/beta/.." \
        "$scratch/pd/index.md" | tr '\n' '|')"

# 4d. A comment naming the purpose is not a declaration. Every paragraph of
#     argument about this purpose in this repository sits in a comment, so a
#     judge that counted one would report the gap closed on the day somebody
#     wrote down why it is open.
printf 'purposes:\n  rationale:\n    intent: why\n' >"$scratch/pd/base.yml"
printf '# purposes.procedure: the ruling this entry waits on\n# kinds.playbook: {purpose: procedure}\nbundle: beta\nadd:\n  kinds.note:\n    purpose: rationale\n' \
    >"$scratch/pd/beta/bundle.yml"
same "  a comment naming the purpose declares nothing" \
    "" \
    "$(procedure_judge "$scratch/pd/base.yml" "$scratch/pd/beta/.." \
        "$scratch/pd/index.md" | tr '\n' '|')"

# ---------------------------------------------------------------------------
# 5. A second document that restates the population of this index.
#
# `docs/evaluations/n8n-worked-example.md` told its reader that the
# admitted-entry table "still lists five rows while `docs/taxonomies/` holds
# six directories". Both numbers were true on the day they were written, the
# library moved under them, and on 2026-09-12 the table carried six rows over
# seven directories. Nothing reported the drift: every judge above opens
# `docs/taxonomies/README.md` or the vendored copy of it, and no judge opens
# any other document at all.
#
# This is case group 3's defect over a different pair. There, two copies of one
# page drift while every gate stays green. Here, an authored page and a second
# document that restates its population drift the same way, and the second
# document is adopter-facing evidence for criterion 4 rather than an aside.
#
# The judge writes down no number, which is the rule the whole file keeps. It
# refuses a SHAPE: a sentence that names this index and qualifies its rows, its
# entries, its directories or its bundles with a cardinal or an ordinal. A
# number that is right today is the thing that goes stale, and a relative
# invariant does not. An ordinal counts as a count here for the reason the head
# of this file gives: "the fifth entry" is a count wearing a different hat, and
# it is the form the original defect wore inside the index.
#
# Two shelves are out of the population, each for a stated reason. The
# `docs/taxonomies/` shelf is the index and the entries themselves, which every
# judge above already reads. The `docs/reviews/` shelf holds point-in-time
# records, which `CLAUDE.md` rules stay as written.
#
# One limit, measured rather than assumed. The citation and the count have to
# meet in one sentence. A document that names the table in one sentence and
# counts the library in the next is silent here, and that boundary has its own
# arm below so that a later reader meets it as a decision rather than a
# surprise.

# sentences_of FILE — one sentence per line. Markdown source in this repository
# is never hard-wrapped, so a paragraph arrives as a single line, and a
# sentence boundary is a period, a space, and a character a sentence opens
# with.
sentences_of() {
    awk '{
        so_line = $0
        while (match(so_line, /\. [A-Z`*(]/)) {
            print substr(so_line, 1, RSTART)
            so_line = substr(so_line, RSTART + 2)
        }
        print so_line
    }' "$1"
}

# A sentence names this index when it names the table by either of the two
# names this repository uses for it, or names the page or the shelf by path.
cites_index_re='admitted-entry table|admission table|taxonomies/README\.md|docs/taxonomies/'

# A sentence states a size, for this judge, when one member of a named and
# closed word list qualifies one of the four nouns this index is counted in.
# The list is every string of digits, the cardinals `one` through `twelve`, the
# ordinals `first` through `twelfth`, and four count words that carry no
# numeral: `single`, `no other`, `the only` and `the sole`. The optional word
# between the count and the noun allows "five admitted entries" and "six bundle
# directories" without allowing a number and a noun that are unrelated.
#
# The four wordless counts are here because an attack on the first repair of
# this defect found them. That repair replaced "the one bundle that the
# admission table refuses" with "and it refuses no other". Both sentences
# assert that exactly one bundle is refused, both go false on the day a second
# one is, and only the first reddened. So the way past this judge is to stop
# asserting a size rather than to spell one differently.
#
# "The other bundles" is deliberately not in the list. It asserts no size, and
# it is the shape this judge exists to send an author toward.
#
# # WHAT THIS JUDGE DOES NOT HOLD, WHICH IS SAID HERE RATHER THAN INFERRED
#
# It is a floor over the word list above and not a reading of English. Every
# sentence in this section was planted against the pattern and measured on
# 2026-09-12, rather than reasoned about.
#
#   A count in words above twelve passes. "Thirteen entries" and "twenty rows"
#   are silent, because the cardinal list closes at `twelve` and the ordinal
#   list at `twelfth`. Digits carry no such bound, so "13 entries" is reported
#   and "thirteen entries" is not.
#
#   Every other way English says how many passes. `lone`, `solitary`,
#   `unique`, `both`, `a pair of`, `a dozen`, `the last`, `the final`, `the
#   remaining` and "nothing but" were each planted, and each one was silent.
#   The list is not extended to chase them, and the reason is this judge's own
#   subject: a script that exists to catch prose claiming more than is true
#   must not claim more than is true itself. Each word added buys one phrasing
#   and moves the boundary nowhere.
#
#   An elided noun passes, which is the form the attack above actually used.
#   "It refuses no other" gives the pattern no noun to bind to, and resolving
#   an ellipsis is not something a regular expression does.
#
#   A document that names this index in a form `citing_of` does not recognize
#   is invisible here, whatever it goes on to state. The population filter
#   reads two forms only, the phrase "admitted-entry table" and a link to
#   `taxonomies/README.md` carrying an `#admission` fragment, and it is
#   narrower on purpose than the four forms `cites_index_re` reads inside a
#   sentence. So a document can name the shelf by path, state a size of it,
#   and never reach the sentence test at all. That is measured rather than
#   hypothetical. `docs/obligations/0166-…md` writes "neither does any of the
#   six bundles under `docs/taxonomies/`", the shelf holds seven directories
#   today, the sentence IS reported when it is fed to the pattern on its own,
#   and case 5b is green because the file is outside the population. Widening
#   the filter to every mention of the path pulls in the corpus and makes a
#   different judge. What this one holds is the documents that engage with the
#   admission section.
#
# So a green case 5b means that no document in the citing population states a
# size in one of the named forms. It does not mean that no document states a
# size. A reviewer reading a document that cites this index is the wider check,
# and this judge holds the family that has gone stale here twice.
states_size_re='(^|[^a-z-])([Ss]ingle|[Nn]o other|[Tt]he only|[Tt]he sole|[Oo]ne|[Tt]wo|[Tt]hree|[Ff]our|[Ff]ive|[Ss]ix|[Ss]even|[Ee]ight|[Nn]ine|[Tt]en|[Ee]leven|[Tt]welve|[Ff]irst|[Ss]econd|[Tt]hird|[Ff]ourth|[Ff]ifth|[Ss]ixth|[Ss]eventh|[Ee]ighth|[Nn]inth|[Tt]enth|[Ee]leventh|[Tt]welfth|[0-9]+)[ -]([a-z][a-z-]*[ -])?(rows?|entry|entries|director(y|ies)|bundles?)([^a-z]|$)'

# citing_of ROOT — one path per line, relative to ROOT: every `*.md` under
# `ROOT/docs`, outside the two excluded shelves, that engages with the
# admission part of this index. The population is enumerated out of the tree
# and no document is named here, so the next document to cite the index is
# judged the same way without this file moving.
citing_of() {
    find "$1/docs" -type f -name '*.md' \
        ! -path "$1/docs/taxonomies/*" \
        ! -path "$1/docs/reviews/*" 2>/dev/null |
        LC_ALL=C sort | while read -r co_f; do
        grep -qE 'admitted-entry table|taxonomies/README\.md#admission' \
            "$co_f" || continue
        echo "${co_f#$1/}"
    done
}

# restated_size FILE — one line per size the file states about this index.
# Nothing when it states none.
restated_size() {
    sentences_of "$1" |
        grep -E "$cites_index_re" |
        grep -oE "$states_size_re" |
        sed 's/^[^0-9A-Za-z]*//; s/[^0-9A-Za-z]*$//'
}

# population_judge ROOT — one line per size a document outside the library
# states about the library.
population_judge() {
    citing_of "$1" | while read -r pj_f; do
        restated_size "$1/$pj_f" | while read -r pj_size; do
            echo "$pj_f states a size of this index: \`$pj_size\`"
        done
    done
}

# pop_arm PATH TEXT — a scratch corpus of one document at PATH under a `docs/`
# tree, judged whole. The three shelves exist in every arm, so an arm that
# reports nothing reports nothing because of its own document.
pop_arm() {
    scratch_rm "$scratch/pop"
    mkdir -p "$scratch/pop/docs/evaluations" "$scratch/pop/docs/reviews" \
        "$scratch/pop/docs/taxonomies"
    printf '%s\n' "$2" >"$scratch/pop/$1"
    population_judge "$scratch/pop" | tr '\n' '|'
}

echo
echo "a second document that restates the population of this index"

# 5a. The population is non-empty. A judge whose citing set came back empty
#     reports green over nothing at all, which is this file's standing floor.
citing_of "$root" >"$scratch/citing"
more_than "documents outside the library cite its admission section" 0 \
    "$(wc -l <"$scratch/citing" | tr -d ' ')"

# 5b. This corpus, now.
same "no document outside the library states a size of it" \
    "" "$(population_judge "$root" | tr '\n' '|')"

# 5c. The judge, provoked over scratch corpora. Each arm moves one thing.
same "  a citing document that counts the rows in words" \
    'docs/evaluations/a.md states a size of this index: `five rows`|' \
    "$(pop_arm docs/evaluations/a.md \
        'That entry is not in the admitted-entry table, which still lists five rows.')"

same "  the same count in digits" \
    'docs/evaluations/a.md states a size of this index: `5 rows`|' \
    "$(pop_arm docs/evaluations/a.md \
        'That entry is not in the admitted-entry table, which still lists 5 rows.')"

same "  an ordinal, which is a count wearing a different hat" \
    'docs/evaluations/a.md states a size of this index: `seventh entry`|' \
    "$(pop_arm docs/evaluations/a.md \
        'It would be the seventh entry of the admitted-entry table.')"

same "  a citing document that states no size" \
    "" \
    "$(pop_arm docs/evaluations/a.md \
        'That entry is not in the admitted-entry table, and the paragraph below the table is where a composer finds it.')"

same "  a point-in-time review record, which stays as written" \
    "" \
    "$(pop_arm docs/reviews/a.md \
        'That entry is not in the admitted-entry table, which still lists five rows.')"

same "  the index and the entries, which the judges above already read" \
    "" \
    "$(pop_arm docs/taxonomies/a.md \
        'That entry is not in the admitted-entry table, which still lists five rows.')"

same "  a count word with no numeral in it" \
    'docs/evaluations/a.md states a size of this index: `single bundle`|' \
    "$(pop_arm docs/evaluations/a.md \
        'The admitted-entry table refuses a single bundle.')"

same "  the same size asserted by denying every other member" \
    'docs/evaluations/a.md states a size of this index: `no other bundle`|' \
    "$(pop_arm docs/evaluations/a.md \
        'The admitted-entry table refuses `evidence-and-obligation` and no other bundle.')"

same "  the same size asserted as uniqueness" \
    'docs/evaluations/a.md states a size of this index: `the only entry`|' \
    "$(pop_arm docs/evaluations/a.md \
        'It is the only entry the admitted-entry table refuses.')"

same "  the same size asserted as sole membership" \
    'docs/evaluations/a.md states a size of this index: `the sole entry`|' \
    "$(pop_arm docs/evaluations/a.md \
        'It is the sole entry the admitted-entry table refuses.')"

same "  a relative phrase, which asserts no size and is the way out" \
    "" \
    "$(pop_arm docs/evaluations/a.md \
        'The admitted-entry table gives the other bundles a row each.')"

same "  a size stated by a document that cites nothing" \
    "" \
    "$(pop_arm docs/evaluations/a.md 'This corpus holds five rows and six directories.')"

same "  the citation and the count in different sentences, which is the limit" \
    "" \
    "$(pop_arm docs/evaluations/a.md \
        'The admitted-entry table is the index of this library. This corpus holds five rows.')"
echo
echo "who reads a fixture page, and where the page sends a reader"

# 5. What the index says about the programs that read a fixture page.
#
# The defect this group exists for. The anatomy section said "No runner reads
# these files yet" while `tools/repo/diataxis-fixtures.sh` required one of them
# and parsed its source table for a mode map and a digest, and while
# `tools/taxonomy/drive_n8n.py` read three more and ran the commands out of
# each as a blocking CI step. A hundred lines further down the same page said
# of the same entry that "The runner exists, the denominators are recorded, and
# the row stands", so the page carried both halves of a contradiction. Nothing
# reported it: no rule of any engine reads a claim about a script (#813). The
# language rules have read this page since #350 (2026-09-25), and only its form.
#
# In the same claim, three places named `tools/diataxis-fixtures.sh`, and no
# such file has ever been in this tree. The script is under `tools/repo/`.
#
# THE READERS are enumerated out of the tree. A program under `tools/` is a
# reader when it is shell or Python source whose lines, with whole-line
# comments removed, name `docs/taxonomies`, name a `/fixtures` path segment and
# name a `README`. Three signals anywhere in one file, and not one pattern
# across one line, because the two readers in this tree write their paths in
# different shapes: `tools/taxonomy/drive_n8n.py` globs
# `docs/taxonomies/*/fixtures/n8n/README.md` whole, and
# `tools/repo/diataxis-fixtures.sh` assembles its own out of three variables
# set twenty-one lines apart.
#
# THIS IS A FLOOR AND NOT A PROOF, and the first draft of it was neither.
# That draft matched the tail of an assembled path, which made completeness
# rest on the second reader having named its variable `fixtures`; three reader
# shapes were planted against it and two went green — a two-line assembly
# through a variable named `fx`, and a Python glob whose `*` the pattern's
# character class did not admit. Three loose signals err the other way. They
# will name a program that walks a fixture corpus without opening a page, and
# the remedy for that is a line in the paragraph, which is cheap. They cannot
# find a program that names none of the three, and nothing that reads source
# text can.
#
# The suite excludes ITSELF from the population, by the path it was invoked as
# and not by a name written down here. It carries all three signals — it reads
# `docs/taxonomies/README.md`, and case group 3 and case 5e both build scratch
# trees with a `fixtures` directory in them — and a file cannot be a member of
# the population it enumerates. Case 5a holds both halves of that: the suite is
# absent from the population, and it would be in it without the exclusion.
#
# THE NAMED READERS come from the one paragraph of the anatomy section that
# states what a `fixtures` directory holds. Case 5b asserts SET EQUALITY
# between the two populations, in both directions: a program that starts
# reading a fixture page reddens until that paragraph names it, and a path the
# paragraph names that reads no fixture page reddens too.
#
# No count of readers and no count of fixture pages is written down here, and
# the paragraph is written so that it carries none either. It names WHICH pages
# a runner reads and says the rest are prose. That is a set, and an eighth
# entry added tomorrow moves neither the paragraph nor this group.
#
# Case 5c is the other half of the same claim, and it is page-wide rather than
# paragraph-wide: every `tools/` path the index writes names a file in this
# tree.
#
# Case 5d holds the last clause of the paragraph, that CI runs both readers. A
# program is reached when a line of the workflow that is not a comment names
# it, or when such a line names a file that names it ON A LINE THAT IS NOT A
# COMMENT EITHER: `tools/taxonomy/drive_n8n.py` is run by a wrapper and the
# workflow never writes its path. One level, and no more, because a second
# level would reach half this repository.
#
# The second comment strip is the whole of whether this case holds anything.
# Without it, deleting the CI step that runs `tools/repo/diataxis-fixtures.sh`
# left the suite at 60 passed and 0 failed, because THIS FILE is run by the
# workflow and names that script in the prose above. A judge that reads a
# comment as a call reports a gate that is gone as a gate that runs. Case 5e
# provokes exactly that.
#
# It is a weaker claim than "this step ran", which no file in this tree can
# make about a workflow. It is the claim that reddens when the step is deleted
# under a paragraph that still credits it, and that has been measured by
# deleting the step rather than assumed.

# tools_paths FILE — every `tools/` file path written anywhere in FILE, sorted
# and deduplicated. Every sort and every `comm` in this group is `LC_ALL=C`,
# because a path is punctuation-heavy: the default collation of this host puts
# `tools/repo/a-b.sh` and `tools/repo/ab.sh` in an order that `comm` then reads
# as unsorted, and `comm` answers with a warning on standard error and a wrong
# set. A match must end in an extension, so a bare `tools/`
# naming the directory is not a path this judge holds. Trailing sentence
# punctuation is stripped before the extension is read, because a path at the
# end of a sentence outside a code span carries it.
tools_paths() {
    grep -oE 'tools/[A-Za-z0-9._/-]+' "$1" |
        sed 's/[.,;:)]*$//' |
        grep -E '\.[A-Za-z0-9]+$' |
        LC_ALL=C sort -u
}

# live_lines FILE OUT — FILE with every whole-line comment removed. `#` opens
# one in shell, in Python and in YAML, which is every language this judge
# reads. A trailing comment on a line of code is left alone: the line is code.
live_lines() {
    grep -v '^[[:space:]]*#' "$1" >"$2" || :
}

# fixture_readme_readers ROOT SELF WORK — one path per line, relative to ROOT
# and sorted: a shell or Python source under `tools/`, other than SELF, whose
# live lines carry all three signals named in the header. WORK is a directory
# the judge writes one file into.
fixture_readme_readers() {
    find "$1/tools" -type f \( -name '*.sh' -o -name '*.py' \) 2>/dev/null |
        LC_ALL=C sort |
        while read -r frr_f; do
            frr_rel=${frr_f#"$1"/}
            [ "$frr_rel" = "$2" ] && continue
            live_lines "$frr_f" "$3/frr-live"
            grep -q 'docs/taxonomies' "$3/frr-live" || continue
            grep -q '/fixtures' "$3/frr-live" || continue
            grep -q 'README' "$3/frr-live" || continue
            echo "$frr_rel"
        done
}

# fixtures_paragraph FILE — the paragraph of the anatomy section that states
# what a `fixtures` directory holds. One logical line, because this repository
# hard-wraps no Markdown. Empty when the bolded lead is gone, which the floor
# in case 5a reports rather than passing over an unread paragraph.
fixtures_paragraph() {
    section_of "$1" "What an entry ships" | grep '^\*\*`fixtures/`'
}

# reader_judge ROOT INDEX WORK SELF — one line per disagreement, nothing when
# the paragraph names exactly the programs that read a fixture page. WORK is a
# directory the judge writes four files into.
reader_judge() {
    fixture_readme_readers "$1" "$4" "$3" >"$3/rj-readers"
    fixtures_paragraph "$2" >"$3/rj-para"
    tools_paths "$3/rj-para" >"$3/rj-named"
    LC_ALL=C comm -23 "$3/rj-readers" "$3/rj-named" |
        sed 's|^|a program reads a fixture page and the paragraph does not name it: |'
    LC_ALL=C comm -13 "$3/rj-readers" "$3/rj-named" |
        sed 's|^|the paragraph names a reader of a fixture page that reads none: |'
}

# ci_reached ROOT WORKFLOW WORK — every `tools/` path a non-comment line of
# WORKFLOW names, plus every `tools/` path a non-comment line of each of those
# files names. Sorted, deduplicated, one per line. The second strip is not
# symmetry: without it this suite's own prose reaches everything it discusses.
ci_reached() {
    live_lines "$2" "$3/cr-live"
    tools_paths "$3/cr-live" >"$3/cr-direct"
    cp "$3/cr-direct" "$3/cr-all"
    while read -r cr_p; do
        [ -f "$1/$cr_p" ] || continue
        live_lines "$1/$cr_p" "$3/cr-inner"
        tools_paths "$3/cr-inner" >>"$3/cr-all"
    done <"$3/cr-direct"
    LC_ALL=C sort -u "$3/cr-all"
}

# ci_claim_judge ROOT WORKFLOW INDEX WORK — one line per program the paragraph
# credits that no step of the workflow reaches.
ci_claim_judge() {
    ci_reached "$1" "$2" "$4" >"$4/cc-reached"
    fixtures_paragraph "$3" >"$4/cc-para"
    tools_paths "$4/cc-para" | LC_ALL=C sort >"$4/cc-named"
    LC_ALL=C comm -23 "$4/cc-named" "$4/cc-reached" |
        sed 's|^|the paragraph says CI runs it and no step of the workflow reaches it: |'
}

# tools_path_judge ROOT FILE — one line per `tools/` path FILE writes that
# names no file under ROOT.
tools_path_judge() {
    tools_paths "$2" | while read -r tpj_p; do
        [ -f "$1/$tpj_p" ] ||
            echo "the page names \`$tpj_p\` and no such file is in the tree"
    done
}

mkdir -p "$scratch/rd"
self=$(cd "$(dirname "$0")" && pwd)/$(basename "$0")
self=${self#"$root"/}
fixture_readme_readers "$root" "$self" "$scratch/rd" >"$scratch/rd/readers"
fixture_readme_readers "$root" "" "$scratch/rd" >"$scratch/rd/readers-unfiltered"
fixtures_paragraph "$index" >"$scratch/rd/para"

# 5a. Floors. A reader population that came back empty, or a paragraph the
#     selector no longer finds, would pass 5b for the wrong reason.
more_than "programs under \`tools/\` read a fixture page" 0 \
    "$(wc -l <"$scratch/rd/readers" | tr -d ' ')"
more_than "the anatomy section carries the paragraph that says who reads one" 0 \
    "$(wc -l <"$scratch/rd/para" | tr -d ' ')"
more_than "the index writes \`tools/\` paths" 0 \
    "$(tools_paths "$index" | wc -l | tr -d ' ')"
same "this suite is not in the population it enumerates" \
    "" "$(grep -c "^$self\$" "$scratch/rd/readers" | sed 's/^0$//')"
same "  and it would be, which is what the exclusion is for" \
    "1" "$(grep -c "^$self\$" "$scratch/rd/readers-unfiltered")"

# 5b. Set equality, both directions. This is the case #813 was filed for.
same "the paragraph names every program that reads a fixture page, and no other" \
    "" "$(reader_judge "$root" "$index" "$scratch/rd" "$self" | tr '\n' '|')"

# 5c. Every `tools/` path the page writes resolves. `tools/diataxis-fixtures.sh`
#     did not, in the same claim, and the vendored copy carried the same line.
same "every \`tools/\` path the index writes names a file in this tree" \
    "" "$(tools_path_judge "$root" "$index" | tr '\n' '|')"

# 5d. The paragraph's last clause: CI reaches every program it credits.
more_than "the workflow runs \`tools/\` programs" 0 \
    "$(ci_reached "$root" "$root/.github/workflows/ci.yml" "$scratch/rd" |
        wc -l | tr -d ' ')"
same "every program the paragraph credits is reached by a step of the workflow" \
    "" "$(ci_claim_judge "$root" "$root/.github/workflows/ci.yml" "$index" \
            "$scratch/rd" | tr '\n' '|')"

# 5e. Every refusal and every agreement, provoked over a scratch tree. Four
#     reader shapes are planted, because three signals in one file is a rule
#     that has to be shown finding each of them: the whole-literal path, the
#     two-line assembly through a variable named `fixtures`, the two-line
#     assembly through a variable named `fx`, and a glob with a `*` in the
#     middle of the path. The first draft of this judge found only the first
#     two, and the run that measured that is in the header.
mkdir -p "$scratch/rp/tools/repo" "$scratch/rp/work"
printf '#!/bin/sh\nentry=docs/taxonomies/alpha\nfixtures="$root/$entry/fixtures"\ncat "$fixtures/%s"\n' \
    'README.md' >"$scratch/rp/tools/repo/alpha-fixtures.sh"
printf '#!/bin/sh\necho this one opens nothing\n' \
    >"$scratch/rp/tools/repo/unrelated.sh"

write_anatomy() {
    printf '## What an entry ships\n\n' >"$1"
    printf '%s\n' "$2" >>"$1"
}

write_anatomy "$scratch/rp/index.md" \
    '**`fixtures/` holds the worked corpus.** Nothing runs any of it.'
same "  a reader the paragraph does not name" \
    "a program reads a fixture page and the paragraph does not name it: tools/repo/alpha-fixtures.sh|" \
    "$(reader_judge "$scratch/rp" "$scratch/rp/index.md" "$scratch/rp/work" "" | tr '\n' '|')"

write_anatomy "$scratch/rp/index.md" \
    '**`fixtures/` holds the worked corpus.** `tools/repo/alpha-fixtures.sh` reads the page of the `alpha` entry, and every other page here is prose.'
same "  the same tree once the paragraph names it" \
    "" "$(reader_judge "$scratch/rp" "$scratch/rp/index.md" "$scratch/rp/work" "" | tr '\n' '|')"

write_anatomy "$scratch/rp/index.md" \
    '**`fixtures/` holds the worked corpus.** `tools/repo/alpha-fixtures.sh` and `tools/repo/unrelated.sh` both read a page here.'
same "  a program the paragraph credits that reads no fixture page" \
    "the paragraph names a reader of a fixture page that reads none: tools/repo/unrelated.sh|" \
    "$(reader_judge "$scratch/rp" "$scratch/rp/index.md" "$scratch/rp/work" "" | tr '\n' '|')"

write_anatomy "$scratch/rp/index.md" \
    '**`fixtures/` holds the worked corpus.** `tools/repo/alpha-fixtures.sh` reads the page of the `alpha` entry.'
printf 'And `tools/alpha-fixtures.sh` measures the addresses, from `tools/` itself.\n' \
    >>"$scratch/rp/index.md"
same "  a \`tools/\` path the page writes that names no file" \
    "the page names \`tools/alpha-fixtures.sh\` and no such file is in the tree|" \
    "$(tools_path_judge "$scratch/rp" "$scratch/rp/index.md" | tr '\n' '|')"

write_anatomy "$scratch/rp/index.md" \
    '**`fixtures/` holds the worked corpus.** `tools/repo/alpha-fixtures.sh` and `tools/repo/unrelated.sh` are both under `tools/`.'
same "  the same page once every path it writes resolves" \
    "" "$(tools_path_judge "$scratch/rp" "$scratch/rp/index.md" | tr '\n' '|')"

mkdir -p "$scratch/rp/.github/workflows"
printf 'jobs:\n  one:\n    steps:\n      # run: sh tools/repo/alpha-fixtures.sh\n      - run: sh tools/repo/unrelated.sh\n' \
    >"$scratch/rp/.github/workflows/ci.yml"
write_anatomy "$scratch/rp/index.md" \
    '**`fixtures/` holds the worked corpus.** `tools/repo/alpha-fixtures.sh` reads the page of the `alpha` entry, and CI runs it.'
same "  a credited program that only a comment of the workflow names" \
    "the paragraph says CI runs it and no step of the workflow reaches it: tools/repo/alpha-fixtures.sh|" \
    "$(ci_claim_judge "$scratch/rp" "$scratch/rp/.github/workflows/ci.yml" \
        "$scratch/rp/index.md" "$scratch/rp/work" | tr '\n' '|')"

printf 'exec python3 "$root/tools/repo/alpha-fixtures.sh"\n' \
    >>"$scratch/rp/tools/repo/unrelated.sh"
same "  the same program once a step reaches it through one wrapper" \
    "" "$(ci_claim_judge "$scratch/rp" "$scratch/rp/.github/workflows/ci.yml" \
        "$scratch/rp/index.md" "$scratch/rp/work" | tr '\n' '|')"

# 5f. The reader shapes this judge was rewritten to find. Each one is planted
#     alone, under a paragraph that names only the first reader, so the line it
#     produces is its own.
plant_reader() {
    printf '%s' "$2" >"$scratch/rp/tools/repo/second.sh"
    write_anatomy "$scratch/rp/index.md" \
        '**`fixtures/` holds the worked corpus.** `tools/repo/alpha-fixtures.sh` reads the page of the `alpha` entry.'
    same "  $1" \
        "a program reads a fixture page and the paragraph does not name it: tools/repo/second.sh|" \
        "$(reader_judge "$scratch/rp" "$scratch/rp/index.md" "$scratch/rp/work" "" |
            tr '\n' '|')"
    rm -f "$scratch/rp/tools/repo/second.sh"
}

plant_reader "a whole literal path on one line" \
    "$(printf '#!/bin/sh\ncat docs/taxonomies/beta/fixtures/%s\n' 'README.md')"
plant_reader "an assembly through a variable named \`fx\`" \
    "$(printf '#!/bin/sh\nfx=docs/taxonomies/beta/fixtures\ncat "$fx/%s"\n' 'README.md')"
plant_reader "a glob with a \`*\` in the middle of the path" \
    "$(printf 'import glob\nfor p in glob.glob("docs/taxonomies/*/fixtures/*/%s"):\n    print(p)\n' 'README.md')"

write_anatomy "$scratch/rp/index.md" \
    '**`fixtures/` holds the worked corpus.** `tools/repo/alpha-fixtures.sh` reads the page of the `alpha` entry.'
same "  a program that names a fixture corpus and no README is not a reader" \
    "" "$(printf '#!/bin/sh\nls docs/taxonomies/beta/fixtures/corpus\n' \
            >"$scratch/rp/tools/repo/second.sh"
          reader_judge "$scratch/rp" "$scratch/rp/index.md" "$scratch/rp/work" "" |
            tr '\n' '|')"
rm -f "$scratch/rp/tools/repo/second.sh"

# 5g. The false positive that made case 5d hold nothing until 2026-09-12: a
#     file the workflow runs that names the program in a COMMENT. Before the
#     second comment strip, this suite was that file and the deleted step still
#     read as reached.
printf 'jobs:\n  one:\n    steps:\n      - run: sh tools/repo/unrelated.sh\n' \
    >"$scratch/rp/.github/workflows/ci.yml"
printf '# tools/repo/alpha-fixtures.sh is discussed here and never run\necho nothing\n' \
    >"$scratch/rp/tools/repo/unrelated.sh"
write_anatomy "$scratch/rp/index.md" \
    '**`fixtures/` holds the worked corpus.** `tools/repo/alpha-fixtures.sh` reads the page of the `alpha` entry, and CI runs it.'
same "  a wrapper that names the program only in a comment reaches nothing" \
    "the paragraph says CI runs it and no step of the workflow reaches it: tools/repo/alpha-fixtures.sh|" \
    "$(ci_claim_judge "$scratch/rp" "$scratch/rp/.github/workflows/ci.yml" \
        "$scratch/rp/index.md" "$scratch/rp/work" | tr '\n' '|')"

printf '# tools/repo/alpha-fixtures.sh is discussed here\nsh tools/repo/alpha-fixtures.sh\n' \
    >"$scratch/rp/tools/repo/unrelated.sh"
same "  and the same wrapper once a live line runs it" \
    "" "$(ci_claim_judge "$scratch/rp" "$scratch/rp/.github/workflows/ci.yml" \
        "$scratch/rp/index.md" "$scratch/rp/work" | tr '\n' '|')"

# ---------------------------------------------------------------------------
# 6. A link into a fixtures README names a heading that the page holds.
#
# The library README, each doctrine and each fixtures README link into
# `docs/taxonomies/<entry>/fixtures/README.md` by fragment, and a fragment is
# the slug of a heading. Nothing else reads one of these links. This
# repository excludes `docs/taxonomies/*/fixtures/**` from its corpus, so
# `link.fragment.unresolved` opens no fixtures README. A carried doctrine
# writes the link as an absolute `blob/main` URL, because `taxonomy publish`
# refuses a relative one that leaves the artifact, and no rule opens a URL.
# `mkdocs.yml` leaves `taxonomies/*/fixtures/` out of the site, so its strict
# build reads none of them either.
#
# #2653 renamed the heading of planted defect 4 in the standards-spec page and
# moved three links with it. With the heading set back and the links kept,
# every suite and `headwater check --strict` stayed green (#1763, PR #2650).
#
# The slug is GitHub's: lower case, every character dropped that is not a
# letter, a digit, a space, a hyphen or an underscore, and each space made a
# hyphen. Two headings of one page with one slug are not told apart here, so
# a link to the second by its `-1` suffix would be named as missing. No page
# has one today, and the floor below is on the links and not on that.

# anchor_links ROOT — one line for each link with a fragment into a fixtures
# README, as `<source>\t<target>\t<fragment>`, both paths relative to ROOT.
# The sources are the library README, each `doctrine.md` and each `README.md`
# under a `fixtures/` directory. A planted corpus under `corpus/` is not read.
anchor_links() {
    (cd "$1" && find docs/taxonomies -type f \( -name README.md -o -name doctrine.md \) |
        grep -v '/corpus/' | LC_ALL=C sort) |
    while IFS= read -r source; do
        awk -v source="$source" '
            function normal(path,    parts, n, i, out, depth, kept) {
                n = split(path, parts, "/"); depth = 0
                for (i = 1; i <= n; i++) {
                    if (parts[i] == "" || parts[i] == ".") continue
                    if (parts[i] == "..") { if (depth > 0) depth--; continue }
                    kept[++depth] = parts[i]
                }
                out = ""
                for (i = 1; i <= depth; i++) out = out (i > 1 ? "/" : "") kept[i]
                return out
            }
            BEGIN {
                here = source; sub(/[^\/]*$/, "", here)
                site = "https://github.com/headwater-ai/headwater/blob/main/"
            }
            {
                line = $0
                while (match(line, /\]\([^)# ]*#[^) ]*\)/)) {
                    link = substr(line, RSTART + 2, RLENGTH - 3)
                    line = substr(line, RSTART + RLENGTH)
                    at = index(link, "#")
                    path = substr(link, 1, at - 1); fragment = substr(link, at + 1)
                    if (index(path, site) == 1) path = substr(path, length(site) + 1)
                    else if (path ~ /^[a-z]+:/) continue
                    else if (path == "") path = source
                    else path = normal(here path)
                    if (path ~ /^docs\/taxonomies\/[^\/]+\/fixtures\/README\.md$/)
                        printf "%s\t%s\t%s\n", source, path, fragment
                }
            }' "$1/$source"
    done
}

# heading_slugs FILE — the slug of every heading of the page, one a line.
# A line inside a fenced block is not a heading.
heading_slugs() {
    awk '
        /^```/ { fenced = !fenced; next }
        fenced { next }
        /^#+ / {
            text = $0; sub(/^#+ +/, "", text); sub(/ +$/, "", text)
            text = tolower(text)
            gsub(/[^a-z0-9 _-]/, "", text); gsub(/ /, "-", text)
            print text
        }' "$1"
}

# anchor_judge ROOT — one line for each link whose fragment is the slug of no
# heading in its target, and one for each link whose target is not a file.
anchor_judge() {
    anchor_links "$1" | while IFS='	' read -r source target fragment; do
        if [ ! -f "$1/$target" ]; then
            echo "$source links to $target, which is not a file"
        elif ! heading_slugs "$1/$target" | grep -q -x -F -e "$fragment"; then
            echo "$source links to $target#$fragment, and no heading of that page has that slug"
        fi
    done
}

echo
echo "6. A link into a fixtures README names a heading that the page holds"

more_than "the links with a fragment into a fixtures README are a population" \
    0 "$(anchor_links "$root" | wc -l | tr -d ' ')"
more_than "  and a page outside every fixtures directory writes one of them" \
    0 "$(anchor_links "$root" | awk -F'\t' '$1 !~ /\/fixtures\//' | wc -l | tr -d ' ')"
same "every such link names a heading of its target" \
    "" "$(anchor_judge "$root" | tr '\n' '|')"
same "  and the same holds for the vendored copy of each carried page, read against this tree" \
    "" "$(mkdir -p "$scratch/av/docs" &&
          cp -R "$root/docs/taxonomies" "$scratch/av/docs/taxonomies" &&
          cp "$vendored" "$scratch/av/docs/taxonomies/README.md" &&
          for carried in "$root"/.headwater/packages/headwater-standard/bundles/*/doctrine.md; do
              entry=$(basename "$(dirname "$carried")")
              [ -d "$scratch/av/docs/taxonomies/$entry" ] &&
                  cp "$carried" "$scratch/av/docs/taxonomies/$entry/doctrine.md"
          done
          anchor_judge "$scratch/av" | tr '\n' '|')"

# The arms. Each plants one page set and reads it with the judge above.
mkdir -p "$scratch/an/docs/taxonomies/alpha/fixtures" "$scratch/an/docs/taxonomies/beta/fixtures"
plant_anchor_page() {
    printf '# The alpha corpus\n\n## %s\n\nText.\n\n```\n## Not a heading, a line of a block\n```\n' "$1" \
        >"$scratch/an/docs/taxonomies/alpha/fixtures/README.md"
}
plant_anchor_page 'Planted defect 4 is an error today, and on 2026-08-25 it reported `nothing`'
slug=planted-defect-4-is-an-error-today-and-on-2026-08-25-it-reported-nothing
printf 'The [page](https://github.com/headwater-ai/headwater/blob/main/docs/taxonomies/alpha/fixtures/README.md#%s) holds the run, and [a block line](https://example.org/x#frag) is not ours.\n' "$slug" \
    >"$scratch/an/docs/taxonomies/alpha/doctrine.md"
printf 'See [the run](../../alpha/fixtures/README.md#%s) and [the top](../../alpha/fixtures/README.md#the-alpha-corpus).\n' "$slug" \
    >"$scratch/an/docs/taxonomies/beta/fixtures/README.md"
printf 'An index with [one link](alpha/fixtures/README.md#%s) and [a doctrine link](alpha/doctrine.md#nothing-here).\n' "$slug" \
    >"$scratch/an/docs/taxonomies/README.md"

same "  a planted tree reads four links, and a link to a doctrine or to another site is not one" \
    "4" "$(anchor_links "$scratch/an" | wc -l | tr -d ' ')"
same "  an absolute link, a relative link and an index link to a heading that stands are quiet" \
    "" "$(anchor_judge "$scratch/an" | tr '\n' '|')"

plant_anchor_page 'Planted defect 4 reports nothing, and that is the measurement'
same "  the heading set back and the links kept names all three, the absolute one included" \
    "docs/taxonomies/README.md links to docs/taxonomies/alpha/fixtures/README.md#$slug, and no heading of that page has that slug|docs/taxonomies/alpha/doctrine.md links to docs/taxonomies/alpha/fixtures/README.md#$slug, and no heading of that page has that slug|docs/taxonomies/beta/fixtures/README.md links to docs/taxonomies/alpha/fixtures/README.md#$slug, and no heading of that page has that slug|" \
    "$(anchor_judge "$scratch/an" | tr '\n' '|')"

plant_anchor_page 'Planted defect 4 is an error today, and on 2026-08-25 it reported `nothing`'
printf 'See [a block line](../../alpha/fixtures/README.md#not-a-heading-a-line-of-a-block).\n' \
    >"$scratch/an/docs/taxonomies/beta/fixtures/README.md"
same "  a line of a fenced block is no heading, so a link to its slug is named" \
    "docs/taxonomies/beta/fixtures/README.md links to docs/taxonomies/alpha/fixtures/README.md#not-a-heading-a-line-of-a-block, and no heading of that page has that slug|" \
    "$(anchor_judge "$scratch/an" | tr '\n' '|')"

printf 'See [a page that is gone](../../gamma/fixtures/README.md#anything).\n' \
    >"$scratch/an/docs/taxonomies/beta/fixtures/README.md"
same "  a link to a fixtures README that is not a file is named, and not skipped" \
    "docs/taxonomies/beta/fixtures/README.md links to docs/taxonomies/gamma/fixtures/README.md, which is not a file|" \
    "$(anchor_judge "$scratch/an" | tr '\n' '|')"

# ---------------------------------------------------------------------------
# 7. A page that says `relation.pair.invalid` reports a pair says that a
#    settled pair passes.
#
# Since #1541 the rule passes a pair that a document at a live state settles:
# that document succeeds one of the two, and it is the other one or links the
# other one (`settles_pair` in `engine/crates/check/src/invalid_pair.rs`).
# Finding 6 of the decision-record doctrine said that the rule "reports the
# pair once in each file that declares the edge" and stopped there, in the
# source and in the vendored copy, in each of the six tagged releases of the
# package from v5.6.1 to v5.12.0 (#2653). No check reads the sentence: a doctrine is prose, and the
# rule's own suite holds what the rule does and not what a page says it does.
#
# The unit is the paragraph, which is one line of a page with no hard wrap.
# A paragraph makes the claim when it names the rule and says that something
# "reports" "the pair", "a pair", "each pair" or "that pair". It states the
# settlement when it says "passes when a document at a live state settles",
# so a paragraph that says such a pair is still reported does not state it.
# "A current decision settles" is the narrowing that the statement
# of `OB-REL-9` carried until 5.12.1, so a paragraph that says it is named
# too: the engine reads the lifecycle role and not the one state name.
#
# The pages are the library README and each `doctrine.md`. A fixtures README
# is not one of them: it describes one planted pair that nothing settles, so
# "reported once in each file" is the whole truth there.

# pair_claims ROOT — one line for each paragraph that makes the claim, as
# `<source>\t<line>\t<verdict>`, the path relative to ROOT. The verdict is
# `settled`, `narrowed` or `unstated`.
pair_claims() {
    (cd "$1" && find docs/taxonomies -type f \( -name README.md -o -name doctrine.md \) |
        grep -v -e '/corpus/' -e '/fixtures/' | LC_ALL=C sort) |
    while IFS= read -r source; do
        awk -v source="$source" '
            /^```/ { fenced = !fenced; next }
            fenced { next }
            /relation\.pair\.invalid/ && /reports? +(the|a|each|that) +pair/ {
                verdict = "unstated"
                if ($0 ~ /passes when a document at a live state settles/) verdict = "settled"
                if ($0 ~ /current decision settles/) verdict = "narrowed"
                printf "%s\t%d\t%s\n", source, NR, verdict
            }' "$1/$source"
    done
}

# pair_judge ROOT — one line for each claim that does not state the settlement
# as the engine reads it.
pair_judge() {
    pair_claims "$1" | while IFS='	' read -r source line verdict; do
        case $verdict in
            unstated) echo "$source:$line says relation.pair.invalid reports a pair, and does not say that a pair passes when a document at a live state settles it" ;;
            narrowed) echo "$source:$line says a current decision settles a pair, and the rule accepts a document at any live state" ;;
        esac
    done
}

echo
echo "7. A page that says relation.pair.invalid reports a pair says that a settled pair passes"

more_than "the paragraphs that say the rule reports a pair are a population" \
    0 "$(pair_claims "$root" | wc -l | tr -d ' ')"
same "every such paragraph says that a pair passes when a document at a live state settles it" \
    "" "$(pair_judge "$root" | tr '\n' '|')"
same "  and the same holds for the vendored copy of each carried page" \
    "" "$(mkdir -p "$scratch/pv/docs/taxonomies" &&
          cp "$vendored" "$scratch/pv/docs/taxonomies/README.md" &&
          for carried in "$root"/.headwater/packages/headwater-standard/bundles/*/doctrine.md; do
              entry=$(basename "$(dirname "$carried")")
              mkdir -p "$scratch/pv/docs/taxonomies/$entry" &&
                  cp "$carried" "$scratch/pv/docs/taxonomies/$entry/doctrine.md"
          done
          pair_judge "$scratch/pv" | tr '\n' '|')"
more_than "  and the vendored copies hold a claim to read" \
    0 "$(pair_claims "$scratch/pv" | wc -l | tr -d ' ')"

# The arms. Each plants one page and reads it with the judge above.
mkdir -p "$scratch/pn/docs/taxonomies/alpha/fixtures"
plant_pair_page() {
    printf '# Alpha\n\n%s\n' "$1" >"$scratch/pn/docs/taxonomies/alpha/doctrine.md"
}
pair_old='PR 1535 added `relation.pair.invalid`, which reads the condition and reports the pair once in each file that declares the edge.'
pair_new='A pair passes when a document at a live state settles it: that document succeeds one of the two, and it is the other one or links the other one.'

plant_pair_page "$pair_old"
same "  the wording of finding 6 before #2653 is named" \
    "docs/taxonomies/alpha/doctrine.md:3 says relation.pair.invalid reports a pair, and does not say that a pair passes when a document at a live state settles it|" \
    "$(pair_judge "$scratch/pn" | tr '\n' '|')"

plant_pair_page "$pair_old $pair_new"
same "  the same paragraph with the settlement stated is quiet" \
    "" "$(pair_judge "$scratch/pn" | tr '\n' '|')"
same "    and it is still read as a claim, so the quiet is a verdict" \
    "docs/taxonomies/alpha/doctrine.md	3	settled|" "$(pair_claims "$scratch/pn" | tr '\n' '|')"

plant_pair_page "$(printf '%s\n\n%s' "$pair_old" "$pair_new")"
same "  the settlement stated in another paragraph does not answer the claim" \
    "docs/taxonomies/alpha/doctrine.md:3 says relation.pair.invalid reports a pair, and does not say that a pair passes when a document at a live state settles it|" \
    "$(pair_judge "$scratch/pn" | tr '\n' '|')"

plant_pair_page "$pair_old A pair passes when a current decision settles it."
same "  a current decision in place of a document at a live state is named as the narrowing" \
    "docs/taxonomies/alpha/doctrine.md:3 says a current decision settles a pair, and the rule accepts a document at any live state|" \
    "$(pair_judge "$scratch/pn" | tr '\n' '|')"

plant_pair_page "$pair_old The rule reads a document at a live state by its lifecycle role."
same "  a document at a live state with no word of settling is not the settlement" \
    "docs/taxonomies/alpha/doctrine.md:3 says relation.pair.invalid reports a pair, and does not say that a pair passes when a document at a live state settles it|" \
    "$(pair_judge "$scratch/pn" | tr '\n' '|')"

plant_pair_page "$pair_old A pair passes when a later decision settles it."
same "  a settlement that does not name a document at a live state is not the settlement" \
    "docs/taxonomies/alpha/doctrine.md:3 says relation.pair.invalid reports a pair, and does not say that a pair passes when a document at a live state settles it|" \
    "$(pair_judge "$scratch/pn" | tr '\n' '|')"

plant_pair_page "$pair_old A pair is reported even when a document at a live state settles it."
same "  a paragraph that says a settled pair is still reported says the opposite, and is named" \
    "docs/taxonomies/alpha/doctrine.md:3 says relation.pair.invalid reports a pair, and does not say that a pair passes when a document at a live state settles it|" \
    "$(pair_judge "$scratch/pn" | tr '\n' '|')"

plant_pair_page "$pair_old A pair passes when a document at a live state links both ends."
same "  a pair that passes for a document at a live state that settles nothing is not the settlement" \
    "docs/taxonomies/alpha/doctrine.md:3 says relation.pair.invalid reports a pair, and does not say that a pair passes when a document at a live state settles it|" \
    "$(pair_judge "$scratch/pn" | tr '\n' '|')"

plant_pair_page 'The rule `relation.pair.invalid` reads the condition as the taxonomy declares it.'
same "  a paragraph that names the rule and makes no claim about a pair is not read" \
    "" "$(pair_claims "$scratch/pn" | tr '\n' '|')"

plant_pair_page "$(printf '```\n%s\n```' "$pair_old")"
same "  a line of a fenced block is no claim" \
    "" "$(pair_claims "$scratch/pn" | tr '\n' '|')"

printf '# The alpha corpus\n\n%s\n' "$pair_old" >"$scratch/pn/docs/taxonomies/alpha/fixtures/README.md"
same "  a fixtures README that says a planted pair is reported is not read" \
    "" "$(pair_claims "$scratch/pn" | tr '\n' '|')"

printf '# The library\n\n%s\n' "$pair_old" >"$scratch/pn/docs/taxonomies/README.md"
same "  the library README is read, and the old wording there is named" \
    "docs/taxonomies/README.md:3 says relation.pair.invalid reports a pair, and does not say that a pair passes when a document at a live state settles it|" \
    "$(pair_judge "$scratch/pn" | tr '\n' '|')"

# Restore standard error and read back what the run captured. A `sort` or a
# `comm` that wrote anything here — a collation warning above all, #828 — was
# wrong to pass silently, so this fails the run rather than leaving the line
# on a stream nothing else in this suite reads.
exec 2>&3 3>&-
same "no sort or comm this run wrote to standard error" \
    "" "$(tr '\n' '|' <"$scratch/stderr")"

echo
echo "$passed passed, $failed failed"
[ "$failed" -eq 0 ]
