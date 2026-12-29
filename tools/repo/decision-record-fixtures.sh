#!/bin/sh
# What holds the external corpora of the `decision-record` entry: the 10 ADRs
# of `UKGovernmentBEIS/inspect_evals` typed at `decision`, and Sysl's
# `docs/ideas/root.md` typed at `obligation_record`. Both are vendored at a
# pin, assembled into one corpus root at each run, and typed by the entry.
# It also runs the invented Beacon corpus under `fixtures/corpus/` by the
# recipe its README writes, so that the recipe fails here when a release of
# the vendored package breaks it.
#
# Run it from anywhere:
#     sh tools/repo/decision-record-fixtures.sh
#
# # THE DEFECT THIS SUITE EXISTS FOR
#
# The whole value of an external corpus is that its prose was not written to
# pass. A run that is green because somebody quietly repaired a heading, a
# status line or a link in the vendored copy has measured this repository
# against itself again, which is the condition #488 was filed about. Two cases
# catch it and each holds only half.
#
#   THE DIGEST CASE seals every vendored file against the SHA-256 the source
#   table of `fixtures/README.md` records. An edit to a vendored file reddens
#   this suite rather than quietly re-measuring the denominators.
#
#   THE BYTE-IDENTITY CASE strips the front matter this runner wrote and
#   compares what is left against the pinned file with `cmp`. It cannot fail on
#   the CONTENT of a source, because the runner assembles out of the same file
#   it compares back to: it holds the stripper and nothing else.
#
# Neither case reaches the upstream commit, and nothing in this repository
# does. A digest recorded beside the file it was computed from is a seal
# against local drift and not a proof of provenance.
#
# # WHAT CRITERION 4 ASKS, AND WHAT IT DOES NOT ASK
#
# Criterion 4 of `docs/taxonomies/README.md` asks for "at least one external
# real or realistic corpus, typed by the entry and recorded with its source,
# revision, paths, and run". It asks for a recorded run. It does not ask for a
# clean one, and the first population's run is not clean, and the second
# population's is not either, for a different reason each time. The
# denominators are printed and asserted by nothing, because a finding count is
# a property of somebody else's prose and a suite that asserted it would
# redden the day a rule of the engine widened or the day a pin moved.
#
# ONE FINDING CLASS IS ASSERTED FOR THE FIRST POPULATION, and it is the one
# that is a claim about the tradition rather than about one team's prose.
# `section.required.missing` must be reported for no document of the
# `inspect-evals` corpus. The entry's doctrine says that Nygard's three
# sections are a convention the ADR tradition carries, so a real ADR log ought
# to satisfy a contract written from it. A run that started reporting a
# missing section there would be evidence against the entry, and that is worth
# a red suite. `diataxis-site` refused all 4 of its 4 external documents on
# this same rule, which is why the contrast is worth holding.
#
# THE SECOND POPULATION MAKES NO SUCH CLAIM. Sysl's `docs/ideas/root.md` is a
# bare bullet list under one heading, with no Context, Obligation or Discharge
# anywhere in it, because Sysl's `docs/ideas/` tradition has no proposal
# convention at all — that absence is the reason this document was chosen.
# `section.required.missing` on this document is recorded, not asserted, and
# it is not repaired: rewriting the vendored file to carry the headings the
# rule wants would defeat the reason an external corpus is worth vendoring in
# the first place.
#
# # WHAT EACH JUDGE READS
#
# No file name, kind name, shelf path, identifier, date or expected count is
# written in this file. Every population is enumerated out of a declaration:
#
#   THE SOURCE ROWS come from every "### Source, revision and paths" heading of
#   `fixtures/README.md`, in the order they appear: one row per pinned file,
#   naming the kind, the shelf, the source, the assembled path, the digest, and
#   which heading occurrence it came from. A source table names one population;
#   two headings of that exact text name two, and this runner does not care how
#   many there are.
#
#   THE STATUS MAP comes from the table under `### The status map` on the same
#   page: the prose the corpus writes, and the state the front matter carries.
#   It applies only to a source whose own file carries a `## Status` heading. A
#   source with none, which is every row of the second population, carries no
#   status convention to map, and the runner writes a constant instead — the
#   same treatment `summary` already gets below.
#
#   THE PIN AND ITS DATE come from the metadata table under each occurrence of
#   the first heading, so a re-pin of either population moves one page and the
#   run follows it.
#
#   THE DECLARED KINDS AND THE DECLARED LIFECYCLE STATES come from the
#   `.headwater/taxonomy.lock` that the scratch root resolves, which is what
#   the engine itself reads.
#
#   THE IDENTIFIER SCHEME of a kind comes from `kinds.<kind>.identifier.scheme`
#   of that same lock, and the pattern comes from that scheme's own entry
#   under `identifier_schemes`. Neither a scheme name nor a pattern is written
#   here for either population.
#
#   THE SEQUENCE NUMBER of each assembled document is its ordinal position
#   among the source-table rows that share its kind, not a digit read off a
#   file name — Sysl's `root.md` carries none, and a table row is a table row
#   whatever its source is named.
#
#   `status_since` comes from each document's own `## Date` heading where it
#   has one, and from its population's own pin date where it does not.
#
#   THE BEACON ROOT, the invented corpus under `fixtures/corpus/`, is the
#   third population, and case group 8 runs it. Its recipe comes from
#   `### The Beacon root` of `fixtures/README.md`: a table of copies from this
#   repository into the root, and one fenced block for each root file, named
#   by the code span on the line above the fence. The runner writes this
#   repository's own `version` and `digest` where the recipe writes
#   `{version}` and `{digest}`, so the root binds the package this repository
#   vendors and a release that breaks the recipe reddens this suite. The
#   identifier claims come from the lock's own schemes and each document's
#   `id:`. The findings it must report come from the table under
#   `### The findings a run reports`, as (rule, document) pairs, and the check
#   is containment: each pair is reported. The rules it must report on no
#   document come from `### The rules a run reports on no document`. The total
#   is printed and asserted by nothing, for the reason the population guards
#   below give.
#
# ONE VALUE IS A CONSTANT THE RUNNER WRITES, AND IT IS A FINDING. `summary` is
# required on every `governed_document` and nothing in either tradition
# supplies one. `fixtures/README.md` carries that as a result rather than as a
# defect in their writing. `waiting_on` is the same shape for the second
# population alone: `obligation_record` requires it, no source names one, and
# the runner writes `build`, because a bare list of things nobody has coded yet
# is the textbook case that value guards.
#
# # THE POPULATION GUARDS, WHICH ARE NOT COUNTS
#
# Each group opens with a floor of zero. A judge whose population came back
# empty reports green for the wrong reason. No expected number of rows, files
# or findings is written down here, so none can go stale.
#
# # WHAT IT NEEDS, AND WHAT IT WRITES
#
# `awk`, `sed`, `cmp`, `sha256sum` and a built engine. Every scratch tree is
# made under `mktemp -d`, the directory goes on an interrupt, and nothing
# inside this checkout is written.

set -u

root=$(cd "$(dirname "$0")/../.." && pwd)
entry=docs/taxonomies/decision-record
fixtures="$root/$entry/fixtures"
readme="$fixtures/README.md"
vendored="$fixtures/sources/inspect-evals"
sysl_vendored="$fixtures/sources/sysl"

# The newer of the two profiles answers, by the rule in
# `tools/repo/resolve-engine.sh` (#990).
. "$root/tools/repo/resolve-engine.sh"
if ! engine=$(hw_resolve_engine_bin "$root"); then
    echo "decision-record-fixtures: every case below runs an engine, so this suite stops rather than report passes over a missing binary." >&2
    hw_resolve_engine_missing_message "$root" >&2
    exit 1
fi

for needed in "$readme" "$vendored/adr" "$vendored/LICENSE" "$sysl_vendored/root.md" "$fixtures/corpus/docs"; do
    if [ ! -e "$needed" ]; then
        echo "missing $needed, so the cases over the external corpora cannot run." >&2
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
    [ $# -gt 1 ] && echo "          $2"
}

judge() { # name, expected, actual
    if [ "$2" = "$3" ]; then
        pass "$1"
    else
        fail "$1" "expected [$2], read [$3]"
    fi
}

# --- the populations, read out of the declarations -------------------------

# The source table of every population: kind, shelf, source, assembled path,
# digest, and which occurrence of the heading it belongs to (1 for the first
# population, 2 for the second, and so on). Two occurrences of the exact same
# heading text is what makes a second population a population rather than an
# edit to the first.
source_rows() {
    awk -F'|' '
        /^### Source, revision and paths/ { n++; here = 1; next }
        /^### / { here = 0 }
        here && /^\|/ {
            k = $2; sh = $3; s = $4; d = $5; g = $6
            gsub(/[ `]/, "", k); gsub(/[ `]/, "", sh)
            gsub(/[ `]/, "", s); gsub(/[ `]/, "", d); gsub(/[ `]/, "", g)
            if (s ~ /^sources\//) { print k "\t" sh "\t" s "\t" d "\t" g "\t" n }
        }
    ' "$readme"
}

# The status map: the prose the corpus writes, and the state it maps to.
status_rows() {
    awk -F'|' '
        /^### The status map/ { here = 1; next }
        /^### / { here = 0 }
        here && /^\| `/ {
            a = $2; b = $3
            gsub(/[ `]/, "", a); gsub(/[ `]/, "", b)
            if (a != "" && b != "") { print a "\t" b }
        }
    ' "$readme"
}

# A field from the Nth occurrence of the "### Source, revision and paths"
# heading's own metadata table. 1 = which occurrence, 2 = the row's label.
pin_field_n() {
    awk -F'|' -v idx="$1" -v want="$2" '
        /^### Source, revision and paths/ { n++; here = (n == idx); next }
        /^### / { here = 0 }
        here && /^\|/ {
            a = $2; gsub(/^ +| +$/, "", a)
            if (a == want) { b = $3; gsub(/^ +| +$/, "", b); print b; exit }
        }
    ' "$readme"
}

# Every key under `resolved.kinds` of a written lock.
lock_kinds() {
    awk '
        /^  kinds:/ { here = 1; next }
        /^  [a-z_]+:/ { here = 0 }
        here && /^    [a-z_]+:/ { k = $0; sub(/^    /, "", k); sub(/:.*/, "", k); print k }
    ' "$1" | LC_ALL=C sort -u
}

# Every value of `resolved.vocabularies.lifecycle_state` of a written lock.
lock_states() {
    awk '
        /^    lifecycle_state:/ { here = 1; next }
        here && /^    [a-z_]+:/ { here = 0 }
        here && /value:/ {
            v = $0
            sub(/.*value: */, "", v)
            sub(/[,}].*/, "", v)
            gsub(/[" ]/, "", v)
            if (v != "") print v
        }
    ' "$1" | LC_ALL=C sort -u
}

# The `pattern` of an identifier scheme in a written lock.
lock_pattern() { # 1 = lock, 2 = scheme
    awk -v want="$2" '
        /^  identifier_schemes:/ { here = 1; next }
        /^  [a-z_]+:/ { here = 0 }
        here && $0 ~ "^    " want ":" { hit = 1; next }
        here && /^    [a-z_]+:/ { hit = 0 }
        hit && /pattern:/ {
            p = $0; sub(/^[^:]*: */, "", p); gsub(/["]/, "", p); gsub(/ *$/, "", p)
            print p; exit
        }
    ' "$1"
}

# The `identifier.scheme` a kind declares, out of a written lock. This is what
# lets two kinds of two different populations share one runner: neither a
# scheme name nor a pattern is written in this file, only the kind name the
# source table already carries.
lock_kind_scheme() { # 1 = lock, 2 = kind
    awk -v want="$2" '
        /^  kinds:/ { here = 1; next }
        /^  [a-z_]+:/ { here = 0 }
        here && $0 ~ "^    " want ":" { hit = 1; next }
        here && /^    [a-z_]+:/ { hit = 0 }
        hit && /^      identifier:/ { inid = 1; next }
        hit && /^      [a-z_]+:/ { inid = 0 }
        inid && /scheme:/ {
            s = $0; sub(/^ *scheme: */, "", s); gsub(/["]/, "", s); gsub(/ *$/, "", s)
            print s; exit
        }
    ' "$1"
}

# A kind's own required-facets list, out of a written lock. Used only to ask
# "does this kind require `waiting_on`", so that the assembler writes it where
# the taxonomy asks for it and nowhere else, with no kind name compared.
lock_requires_facet() { # 1 = lock, 2 = kind, 3 = facet
    awk -v want="$2" -v facet="$3" '
        /^  kinds:/ { here = 1; next }
        /^  [a-z_]+:/ { here = 0 }
        here && $0 ~ "^    " want ":" { hit = 1; next }
        here && /^    [a-z_]+:/ { hit = 0 }
        hit && /^      facets:/ { inf = 1; next }
        hit && /^      [a-z_]+:/ { inf = 0 }
        inf && $0 ~ ("- " facet "$") { found = 1 }
        END { if (found) print "yes" }
    ' "$1"
}

# The bundles a root has to select to carry this entry: the entry itself, and
# whatever its `requires:` line names. Criterion 6 makes the first entry to
# claim an address its owner, so a dependency is a name this bundle already
# writes down and never a list this runner keeps.
bundle_selection() {
    deps=$(sed -n 's/^requires: *\[\(.*\)\] *$/\1/p' "$root/$entry/bundle.yml" | head -n 1)
    if [ -n "$deps" ]; then
        printf '%s, decision-record' "$deps"
    else
        printf 'decision-record'
    fi
}

# The copies of the Beacon recipe: the repository path, and the root path it
# goes to, one row each of the table under `### The Beacon root`.
beacon_copies() {
    awk -F'|' '
        /^### The Beacon root/ { here = 1; next }
        /^#/ { here = 0 }
        here && /^\| `/ {
            a = $2; b = $3
            gsub(/[ `]/, "", a); gsub(/[ `]/, "", b)
            if (a != "" && b != "") print a "\t" b
        }
    ' "$readme"
}

# The fenced block the Beacon recipe writes into one root file. $1 = the
# root-relative path that the line above the fence names in a code span.
beacon_block() {
    awk -v want="$1" '
        /^### The Beacon root/ { here = 1; next }
        /^#/ && !infence { here = 0 }
        !here { next }
        infence && /^```/ { infence = 0; if (grab) exit; next }
        infence { if (grab) print; next }
        /^```/ { infence = 1; next }
        $0 == "`" want "`:" { grab = 1 }
    ' "$readme"
}

# The (rule, document) pairs the README says a Beacon run reports, one row
# each of the table under `### The findings a run reports`.
beacon_findings() { # 1 = README, this entry's by default
    awk -F'|' '
        /^### The findings a run reports/ { here = 1; next }
        /^#/ { here = 0 }
        here && /^\| `/ {
            a = $2; b = $3
            gsub(/[ `]/, "", a); gsub(/[ `]/, "", b)
            if (a != "" && b != "") print a "\t" b
        }
    ' "${1:-$readme}"
}

# The rules the README says a Beacon run reports on no document, one row each
# of the table under `### The rules a run reports on no document`.
beacon_absent() {
    awk -F'|' '
        /^### The rules a run reports on no document/ { here = 1; next }
        /^#/ { here = 0 }
        here && /^\| `/ { a = $2; gsub(/[ `]/, "", a); if (a != "") print a }
    ' "$readme"
}

# Each link of a doctrine into this entry's fixtures README, as its line
# number and its anchor. A link into another entry's fixtures is not one.
doctrine_links() {
    grep -n -oE '(decision-record/fixtures/README\.md|\(fixtures/README\.md)#[A-Za-z0-9_-]+' "$1" |
        sed -E 's/^([0-9]+):.*#/\1\t/'
}

# The README section that an anchor opens: its heading, through the line
# before the next heading of the same or a higher level. The anchor is the
# heading as GitHub writes it, lower case, punctuation other than `-` and `_`
# dropped and each space a `-`. A heading inside a fence is not a heading.
readme_section() { # 1 = anchor, 2 = README, this entry's by default
    awk -v want="$1" '
        function slug(s) { s = tolower(s); gsub(/[^a-z0-9 _-]/, "", s); gsub(/ /, "-", s); return s }
        /^```/ { fence = !fence }
        !fence && /^#+ / {
            level = index($0, " ") - 1
            if (here && level <= hlevel) exit
            if (!here && slug(substr($0, level + 2)) == want) { here = 1; hlevel = level }
        }
        here { print }
    ' "${2:-$readme}"
}

# Every backticked name of standard input, without its backticks, sorted and
# unique.
backticked() {
    grep -oE '`[^`]+`' | tr -d '`' | LC_ALL=C sort -u
}

# The verdicts of case group 9 over one doctrine and one README, one line
# each: the doctrine line, the verdict, the anchor and a detail. Each link
# gets `missing` when no heading has its anchor, and otherwise `shared` or
# `unshared` by whether the paragraph and the section share a backticked
# name. A link to what a run does not report also gets `clean`, or `named`
# when the paragraph names a rule of `### The findings a run reports`. A link
# to what a run reports is the mirror: it gets `cites` when the paragraph
# names such a rule and `uncited` when it names none, and `denies` when the
# paragraph still says that no rule reports or that the run is clean, the
# words of the finding this group was written against (#1492), or `affirms`.
link_cases() { # 1 = doctrine, 2 = README
    beacon_findings "$2" | cut -f1 | LC_ALL=C sort -u > "$scratch/lc-rules"
    doctrine_links "$1" > "$scratch/lc-links"
    while IFS="$(printf '\t')" read -r line anchor; do
        [ -n "$anchor" ] || continue
        readme_section "$anchor" "$2" > "$scratch/lc-section"
        if [ ! -s "$scratch/lc-section" ]; then
            printf '%s\tmissing\t%s\t\n' "$line" "$anchor"
            continue
        fi
        sed -n "${line}p" "$1" | backticked > "$scratch/lc-para"
        backticked < "$scratch/lc-section" > "$scratch/lc-names"
        shared=$(LC_ALL=C comm -12 "$scratch/lc-para" "$scratch/lc-names" | head -n 3 | tr '\n' ' ')
        if [ -n "$shared" ]; then
            printf '%s\tshared\t%s\t%s\n' "$line" "$anchor" "$shared"
        else
            printf '%s\tunshared\t%s\tthe paragraph names %sand the section names %s\n' "$line" "$anchor" \
                "$(tr '\n' ' ' < "$scratch/lc-para")" "$(tr '\n' ' ' < "$scratch/lc-names")"
        fi
        if [ "$anchor" = what-a-run-does-not-report-and-should ]; then
            named=$(LC_ALL=C comm -12 "$scratch/lc-para" "$scratch/lc-rules" | tr '\n' ' ')
            if [ -z "$named" ]; then
                printf '%s\tclean\t%s\t\n' "$line" "$anchor"
            else
                printf '%s\tnamed\t%s\t%s\n' "$line" "$anchor" "$named"
            fi
        fi
        if [ "$anchor" = what-a-run-reports ]; then
            named=$(LC_ALL=C comm -12 "$scratch/lc-para" "$scratch/lc-rules" | tr '\n' ' ')
            if [ -n "$named" ]; then
                printf '%s\tcites\t%s\t%s\n' "$line" "$anchor" "$named"
            else
                printf '%s\tuncited\t%s\t\n' "$line" "$anchor"
            fi
            denial=$(sed -n "${line}p" "$1" | grep -oiE 'no rule reports|the run is clean|reaches no check, so' | head -n 1)
            if [ -z "$denial" ]; then
                printf '%s\taffirms\t%s\t\n' "$line" "$anchor"
            else
                printf '%s\tdenies\t%s\t%s\n' "$line" "$anchor" "$denial"
            fi
        fi
    done < "$scratch/lc-links"
}

# Every identifier scheme of a written lock: name, pattern, namespace.
lock_schemes() {
    awk '
        /^  identifier_schemes:/ { here = 1; next }
        /^  [a-z_]+:/ { here = 0 }
        here && /^    [a-z_]+:/ {
            if (s != "") print s "\t" p "\t" n
            s = $0; sub(/^ +/, "", s); sub(/:.*/, "", s); p = ""; n = ""; next
        }
        here && /^      pattern:/ { p = $0; sub(/^[^:]*: */, "", p); gsub(/["]/, "", p); gsub(/ *$/, "", p) }
        here && /^      namespace:/ { n = $0; sub(/^[^:]*: */, "", n); gsub(/["]/, "", n); gsub(/ *$/, "", n) }
        END { if (s != "") print s "\t" p "\t" n }
    ' "$1"
}

# A scratch root that selects the entry. $1 = destination.
make_root() {
    at=$1
    mkdir -p "$at/.headwater/packages" "$at/docs"
    cp -r "$root/.headwater/packages/headwater-standard" "$at/.headwater/packages/"
    {
        echo 'taxonomy:'
        echo '  package: headwater/standard'
        sed -n 's/^  version: /  version: /p' "$root/.headwater/taxonomy.yml" | head -n 1
        sed -n 's/^  digest: /  digest: /p' "$root/.headwater/taxonomy.yml" | head -n 1
        echo "  bundles: [$(bundle_selection)]"
        echo '  overlay: .headwater/overlay.yml'
        echo
        echo 'corpus:'
        echo '  root: docs'
    } > "$at/.headwater/taxonomy.yml"
    # The overlay supplies exactly the namespaces the selection is missing, and
    # it is derived rather than listed: an overlay that declares a namespace on
    # a scheme the selection does not carry is itself a refusal.
    echo 'add: {}' > "$at/.headwater/overlay.yml"
    (cd "$at" && "$engine" taxonomy validate) > "$scratch/ns.out" 2> "$scratch/ns.err"
    sed -n 's/.*`identifier_schemes\.\([a-z_]*\)`: identifier integrity: carries no namespace.*/\1/p' \
        "$scratch/ns.out" "$scratch/ns.err" | LC_ALL=C sort -u > "$scratch/ns.list"
    {
        echo 'add:'
        while read -r scheme; do
            [ -n "$scheme" ] || continue
            echo "  identifier_schemes.${scheme}.namespace: IE"
        done < "$scratch/ns.list"
    } > "$at/.headwater/overlay.yml"
}

# The `## Status` value of a source file: the first non-empty line under it.
# Empty where the source carries no such heading, which is itself a reading:
# that source's population states no status convention to map.
status_of() {
    awk '/^## Status/ { seen = 1; next }
         seen && NF { print; exit }' "$1"
}

# The `## Date` value of a source file, by the same reading.
date_of() {
    awk '/^## Date/ { seen = 1; next }
         seen && NF { print; exit }' "$1"
}

# The `# ` title of a source file, with the tradition's own identifier prefix
# removed where it carries one.
title_of() {
    awk '/^# / { t = substr($0, 3); sub(/^ADR-[0-9]+: */, "", t); print t; exit }' "$1"
}

rows=$(source_rows)
row_floor=$(printf '%s\n' "$rows" | grep -c . || true)
smap=$(status_rows)
smap_floor=$(printf '%s\n' "$smap" | grep -c . || true)
# Every vendored file under any population's own `sources/` tree, not just the
# first population's `adr/` subdirectory, so a second population's file is a
# member of this cross-check rather than an unmatched row of the table.
files=$(find "$fixtures/sources" -type f ! -name 'LICENSE' | sed "s|^$fixtures/||" | LC_ALL=C sort)
file_floor=$(printf '%s\n' "$files" | grep -c . || true)

echo "decision-record external fixtures, against $engine"
echo

echo "population guards"
if [ "$row_floor" -eq 0 ]; then
    fail "the source table carries at least one row" "none parsed out of $entry/fixtures/README.md"
else
    pass "the source table carries at least one row ($row_floor read)"
fi
if [ "$smap_floor" -eq 0 ]; then
    fail "the status map carries at least one row" "none parsed out of $entry/fixtures/README.md"
else
    pass "the status map carries at least one row ($smap_floor read)"
fi
if [ "$file_floor" -eq 0 ]; then
    fail "the vendored directory holds at least one file" "none under $entry/fixtures/sources/inspect-evals/adr"
else
    pass "the vendored directory holds at least one file ($file_floor read)"
fi
[ "$row_floor" -eq 0 ] && exit 1
[ "$smap_floor" -eq 0 ] && exit 1
[ "$file_floor" -eq 0 ] && exit 1

# From here on, standard error is captured rather than printed: a `sort` or a
# `comm` this suite runs that writes a diagnostic (for instance `comm`'s "not
# in sorted order" warning, the exact shape a collation mismatch produces and
# that nothing used to read, #828) fails the case near the bottom of this
# file instead of leaving a line on the console nobody reads. fd 3 holds the
# real standard error so it can be restored before the summary. An explicit
# per-command `2>` elsewhere in this file (the engine's own runs) still goes
# to its own scratch file rather than here.
exec 3>&2 2>"$scratch/stderr"

echo
echo "case group 1 — the source table covers the vendored files, in both directions"
printf '%s\n' "$rows" | cut -f3 | LC_ALL=C sort -u > "$scratch/table-files"
printf '%s\n' "$files" > "$scratch/tree-files"
judge "every vendored file has a row in the source table" "" \
    "$(LC_ALL=C comm -13 "$scratch/table-files" "$scratch/tree-files" | tr '\n' ' ' | sed 's/ *$//')"
judge "every row of the source table names a vendored file that is there" "" \
    "$(LC_ALL=C comm -23 "$scratch/table-files" "$scratch/tree-files" | tr '\n' ' ' | sed 's/ *$//')"

echo
echo "case group 2 — the pinned bytes are the bytes the table seals"
# This is the half of the pinning that can fail on the content of a source.
# An edit to a vendored file moves the recorded denominators without moving any
# other assertion here, and this case is what stops that being silent. It runs
# over every row of every population, because a source table row is a source
# table row whichever population declared it.
printf '%s\n' "$rows" | while IFS="$(printf '\t')" read -r k sh src dest digest pop; do
    [ -n "$src" ] || continue
    if [ -z "$digest" ]; then
        echo "  FAIL  $src: the source table records no digest"
        echo fail >> "$scratch/digests"
        continue
    fi
    read_digest=$(sha256sum "$fixtures/$src" | cut -d' ' -f1)
    if [ "$read_digest" = "$digest" ]; then
        echo "  ok    $src is the file the table seals"
        echo ok >> "$scratch/digests"
    else
        echo "  FAIL  $src is not the file the table seals"
        echo "          recorded [$digest], read [$read_digest]"
        echo fail >> "$scratch/digests"
    fi
done
digests_ok=$(grep -c '^ok$' "$scratch/digests" 2>/dev/null | head -n 1)
digests_bad=$(grep -c '^fail$' "$scratch/digests" 2>/dev/null | head -n 1)
passed=$((passed + ${digests_ok:-0}))
failed=$((failed + ${digests_bad:-0}))

license_digest=$(pin_field_n 1 'SHA-256 of `sources/inspect-evals/LICENSE`' | tr -d '` ')
read_license=$(sha256sum "$vendored/LICENSE" | cut -d' ' -f1)
judge "the vendored LICENSE is the file the metadata table seals" \
    "$license_digest" "$read_license"

echo
echo "case group 3 — the corpus resolves, and the table names kinds it declares"
corpus="$scratch/corpus"
make_root "$corpus"
(cd "$corpus" && "$engine" taxonomy resolve) > "$scratch/resolve.out" 2> "$scratch/resolve.err"
code=$?
if [ "$code" -eq 0 ]; then
    pass "a root that selects $(bundle_selection) resolves"
else
    fail "a root that selects $(bundle_selection) resolves" \
        "exit $code: $(sed -n '2p' "$scratch/resolve.err")"
fi
lock="$corpus/.headwater/taxonomy.lock"
if [ ! -f "$lock" ]; then
    fail "the run wrote a lock, which is a validated taxonomy" "no $lock"
    echo
    echo "$passed passed, $failed failed"
    exit 1
fi
pass "the run wrote a lock, which is a validated taxonomy"
lock_kinds "$lock" > "$scratch/declared-kinds"
lock_states "$lock" > "$scratch/declared-states"
printf '%s\n' "$rows" | cut -f1 | LC_ALL=C sort -u > "$scratch/table-kinds"
judge "every kind the source table names is a kind the taxonomy declares" "" \
    "$(LC_ALL=C comm -23 "$scratch/table-kinds" "$scratch/declared-kinds" | tr '\n' ' ' | sed 's/ *$//')"
printf '%s\n' "$smap" | cut -f2 | LC_ALL=C sort -u > "$scratch/mapped-states"
judge "every state the status map targets is a declared lifecycle state" "" \
    "$(LC_ALL=C comm -23 "$scratch/mapped-states" "$scratch/declared-states" | tr '\n' ' ' | sed 's/ *$//')"

echo
echo "case group 4 — the status map reaches every document that declares one, and what it drops"
: > "$scratch/statuses"
printf '%s\n' "$rows" | while IFS="$(printf '\t')" read -r k sh src dest digest pop; do
    [ -n "$src" ] || continue
    raw=$(status_of "$fixtures/$src")
    # A source with no `## Status` heading carries no status convention to
    # map. That is Sysl's `root.md`, and it is a reading rather than a defect:
    # this population's own assembly, below, writes a constant instead.
    [ -n "$raw" ] || continue
    : > "$scratch/hits"
    printf '%s\n' "$smap" | while IFS="$(printf '\t')" read -r prose state; do
        [ -n "$prose" ] || continue
        case "$raw" in
            "$prose"*) printf '%s\t%s\n' "$prose" "$state" >> "$scratch/hits" ;;
        esac
    done
    if [ -s "$scratch/hits" ]; then
        # the longest matching prefix wins
        hit=$(awk -F'\t' '{ if (length($1) > n) { n = length($1); s = $2; p = $1 } } END { print p "\t" s }' "$scratch/hits")
        prose=$(printf '%s' "$hit" | cut -f1)
        state=$(printf '%s' "$hit" | cut -f2)
        lossy=no
        [ "$raw" = "$prose" ] || lossy=yes
        printf '%s\t%s\t%s\t%s\n' "$src" "$state" "$lossy" "$raw" >> "$scratch/statuses"
    else
        printf '%s\t\tUNMAPPED\t%s\n' "$src" "$raw" >> "$scratch/statuses"
    fi
done
unmapped=$(awk -F'\t' '$3 == "UNMAPPED" { print $1 }' "$scratch/statuses" | tr '\n' ' ' | sed 's/ *$//')
judge "every status value a source states matches a row of the status map" "" "$unmapped"
mapped=$(grep -c . "$scratch/statuses" 2>/dev/null | head -n 1)
lossy_n=$(awk -F'\t' '$3 == "yes"' "$scratch/statuses" | grep -c . || true)
echo "  recorded, not asserted: ${lossy_n:-0} of ${mapped:-0} statuses lost a clause to the map"
awk -F'\t' '$3 == "yes" { printf "    %s  [%s] -> %s\n", $1, $4, $2 }' "$scratch/statuses"

echo
echo "case group 5 — the corpus, assembled with front matter and no other edit"
: > "$scratch/idcheck"
printf '%s\n' "$rows" | cut -f1 | LC_ALL=C sort -u | while read -r k; do
    [ -n "$k" ] || continue
    scheme=$(lock_kind_scheme "$lock" "$k")
    pattern=$(lock_pattern "$lock" "$scheme")
    namespace=$(sed -n "s/^  identifier_schemes\.${scheme}\.namespace: *//p" "$corpus/.headwater/overlay.yml")
    if [ -z "$scheme" ] || [ -z "$pattern" ] || [ -z "$namespace" ]; then
        echo "  FAIL  the identifier pattern for $k comes from its declared scheme"
        echo "          scheme=[$scheme] pattern=[$pattern] namespace=[$namespace]"
        echo fail >> "$scratch/idcheck"
    else
        echo "  ok    the identifier pattern for $k comes from its declared scheme ($scheme, $pattern)"
        echo ok >> "$scratch/idcheck"
    fi
done
idok=$(grep -c '^ok$' "$scratch/idcheck" 2>/dev/null | head -n 1)
idbad=$(grep -c '^fail$' "$scratch/idcheck" 2>/dev/null | head -n 1)
passed=$((passed + ${idok:-0}))
failed=$((failed + ${idbad:-0}))

verified1=$(pin_field_n 1 Pin | sed -n 's/.*committed \([0-9][0-9-]*\)T.*/\1/p')
if [ -z "$verified1" ]; then
    fail "the pin date of the first population's metadata is readable" "no ISO date in its Pin row"
else
    pass "the pin date of the first population's metadata is readable ($verified1)"
fi

scratch_rm "$corpus/docs"
: > "$scratch/seqctr"
printf '%s\n' "$rows" | while IFS="$(printf '\t')" read -r k sh src dest digest pop; do
    [ -n "$src" ] || continue
    last=$(awk -F'\t' -v k="$k" '$1 == k { v = $2 } END { print v + 0 }' "$scratch/seqctr")
    n=$((last + 1))
    printf '%s\t%s\n' "$k" "$n" >> "$scratch/seqctr"
    seq=$(printf '%04d' "$n")
    scheme=$(lock_kind_scheme "$lock" "$k")
    pattern=$(lock_pattern "$lock" "$scheme")
    namespace=$(sed -n "s/^  identifier_schemes\.${scheme}\.namespace: *//p" "$corpus/.headwater/overlay.yml")
    id=$(printf '%s' "$pattern" | sed -e "s/{namespace}/$namespace/" -e "s/{seq:04d}/$seq/")
    raw=$(status_of "$fixtures/$src")
    if [ -n "$raw" ]; then
        state=$(awk -F'\t' -v s="$src" '$1 == s { print $2; exit }' "$scratch/statuses")
        since=$(date_of "$fixtures/$src")
        verified="$verified1"
    else
        # No status convention in this source at all. The runner writes the
        # constants below, the same way it already writes `summary`: `draft`
        # because nothing here has been reviewed and accepted by anyone, and
        # the population's own pin date stands in for a date the source does
        # not carry.
        state=draft
        since=$(pin_field_n "$pop" Pin | sed -n 's/.*committed \([0-9][0-9-]*\)T.*/\1/p')
        verified="$since"
    fi
    title=$(title_of "$fixtures/$src" | sed 's/\\/\\\\/g; s/"/\\"/g')
    mkdir -p "$(dirname "$corpus/$dest")"
    # An adopter that mints an identifier claims it, so the assembler does
    # too. Without this the run reports one `identifier.claim.missing` per
    # document, which is a defect of the assembly and not of their prose.
    mkdir -p "$corpus/.headwater/ids/$scheme"
    printf '%s\n' "$dest" > "$corpus/.headwater/ids/$scheme/$id"
    {
        printf -- '---\n'
        printf 'id: %s\n' "$id"
        printf 'title: "%s"\n' "$title"
        printf 'status: %s\n' "$state"
        printf 'status_since: %s\n' "$since"
        printf 'last_verified: %s\n' "$verified"
        printf 'summary: A pinned external %s record, assembled with front matter and no other edit.\n' "$k"
        if [ "$(lock_requires_facet "$lock" "$k" waiting_on)" = "yes" ]; then
            printf 'waiting_on: build\n'
        fi
        printf -- '---\n\n'
        cat "$fixtures/$src"
    } > "$corpus/$dest"
done

# Byte identity, which is the assertion the whole group rests on.
printf '%s\n' "$rows" | while IFS="$(printf '\t')" read -r k sh src dest digest pop; do
    [ -n "$src" ] || continue
    if [ ! -f "$corpus/$dest" ]; then
        echo "  FAIL  $dest was not assembled"
        echo fail >> "$scratch/bytes"
        continue
    fi
    awk 'NR == 1 && $0 == "---" { infm = 1; next }
         infm && $0 == "---" { infm = 0; skipblank = 1; next }
         infm { next }
         skipblank { skipblank = 0; if ($0 == "") next }
         { print }' "$corpus/$dest" > "$scratch/body"
    if cmp -s "$scratch/body" "$fixtures/$src"; then
        echo "  ok    $dest below its front matter is $src, byte for byte"
        echo ok >> "$scratch/bytes"
    else
        echo "  FAIL  $dest below its front matter is not $src"
        echo fail >> "$scratch/bytes"
    fi
done
bytes_ok=$(grep -c '^ok$' "$scratch/bytes" 2>/dev/null | head -n 1)
bytes_bad=$(grep -c '^fail$' "$scratch/bytes" 2>/dev/null | head -n 1)
passed=$((passed + ${bytes_ok:-0}))
failed=$((failed + ${bytes_bad:-0}))

echo
echo "case group 6 — the corpus types, kind by kind"
(cd "$corpus" && "$engine" check --no-cache) > "$scratch/check.out" 2> "$scratch/check.err"
extcode=$?
docs=$(sed -n 's/^ *\([0-9][0-9]*\) files under the corpus root$/\1/p' "$scratch/check.out" | head -n 1)
typed=$(sed -n 's/^ *\([0-9][0-9]*\) typed$/\1/p' "$scratch/check.out" | head -n 1)
if [ "${docs:-0}" -eq 0 ]; then
    fail "the assembled corpus holds at least one document" "the check read 0 files under the corpus root"
else
    pass "the assembled corpus holds at least one document (${docs} read)"
fi
judge "every document of every external population is typed" "${docs:-0}" "${typed:-0}"
# Every kind the source table names types its own row count, not just the
# first kind's — this is what makes the assertion hold with one population or
# with several.
: > "$scratch/kindcheck"
printf '%s\n' "$rows" | cut -f1 | LC_ALL=C sort -u | while read -r k; do
    [ -n "$k" ] || continue
    want=$(printf '%s\n' "$rows" | awk -F'\t' -v k="$k" '$1 == k' | grep -c .)
    got=$(sed -n "s/^ *\([0-9][0-9]*\) typed $k\$/\1/p" "$scratch/check.out" | head -n 1)
    if [ "$want" = "${got:-0}" ]; then
        echo "  ok    every one of the $want row(s) of kind $k types at $k"
        echo ok >> "$scratch/kindcheck"
    else
        echo "  FAIL  every one of the $want row(s) of kind $k types at $k"
        echo "          expected [$want], read [${got:-0}]"
        echo fail >> "$scratch/kindcheck"
    fi
done
kindok=$(grep -c '^ok$' "$scratch/kindcheck" 2>/dev/null | head -n 1)
kindbad=$(grep -c '^fail$' "$scratch/kindcheck" 2>/dev/null | head -n 1)
passed=$((passed + ${kindok:-0}))
failed=$((failed + ${kindbad:-0}))

echo
echo "case group 7 — the section contract: asserted on the first population, recorded on the second"
# Attribute each `section.required.missing` finding to the document named on
# the "path ✗ error"/"path ▲ warn" header line above it, so that a corpus with
# two populations can hold the first to its proven claim without the second's
# honest, unrepaired gap reddening a suite that expects it.
awk '
    /(✗ error|▲ warn)$/ { path = $0; sub(/ (✗ error|▲ warn)$/, "", path); sub(/^ +/, "", path); next }
    /section\.required\.missing \(OB-/ { print path }
' "$scratch/check.out" > "$scratch/missing-by-doc"
ran=$(sed -n 's/^ *\([0-9][0-9]*\) instances of section.required.missing$/\1/p' "$scratch/check.out" | head -n 1)
judge "the section rule ran over every document of every population" "${docs:-0}" "${ran:-0}"

LC_ALL=C sort -u "$scratch/missing-by-doc" > "$scratch/missing-by-doc.sorted" 2>/dev/null || : > "$scratch/missing-by-doc.sorted"
printf '%s\n' "$rows" | awk -F'\t' '$1 == "decision" { print $4 }' | LC_ALL=C sort -u > "$scratch/decision-dests"
missing_decision=$(LC_ALL=C comm -12 "$scratch/decision-dests" "$scratch/missing-by-doc.sorted" | grep -c . || true)
judge "no document of the first (inspect-evals) population is missing a required section" "0" "${missing_decision:-0}"

printf '%s\n' "$rows" | awk -F'\t' '$1 != "decision" { print $4 }' | LC_ALL=C sort -u > "$scratch/other-dests"
other_total=$(printf '%s\n' "$rows" | awk -F'\t' '$1 != "decision"' | grep -c . || true)
if [ "${other_total:-0}" -gt 0 ]; then
    missing_other_docs=$(LC_ALL=C comm -12 "$scratch/other-dests" "$scratch/missing-by-doc.sorted" | grep -c . || true)
    missing_other_findings=$(grep -Ff "$scratch/other-dests" "$scratch/missing-by-doc" 2>/dev/null | grep -c . || true)
    echo "  recorded, not asserted: ${missing_other_docs:-0} of ${other_total} documents outside the first population are missing a required section (${missing_other_findings:-0} finding(s)), and it is not repaired"
fi

(cd "$corpus" && "$engine" check --strict --no-cache) > "$scratch/strict.out" 2> "$scratch/strict.err"
strictcode=$?

echo
echo "case group 8 — the Beacon root, assembled from the recipe the README writes"
# The invented corpus under `fixtures/corpus/`, run as the README tells a
# reader to run it. Every step is read out of `### The Beacon root` and every
# expected finding out of `### The findings a run reports`, so a package
# release that breaks the recipe, or a README that stops telling the truth
# about it, reddens this group rather than a reader's first run.
beacon="$scratch/beacon"
mkdir -p "$beacon/.headwater"
copies=$(beacon_copies)
if [ -z "$copies" ]; then
    fail "the Beacon recipe names at least one copy" "no row under ### The Beacon root in $entry/fixtures/README.md"
else
    pass "the Beacon recipe names at least one copy ($(printf '%s\n' "$copies" | grep -c .) read)"
fi
: > "$scratch/beacon-copies"
printf '%s\n' "$copies" | while IFS="$(printf '\t')" read -r from to; do
    [ -n "$from" ] || continue
    if [ ! -e "$root/$from" ]; then
        echo "  FAIL  the recipe copies $from, which is there"
        echo fail >> "$scratch/beacon-copies"
        continue
    fi
    mkdir -p "$beacon/$to"
    cp -R "$root/$from/." "$beacon/$to"
    echo "  ok    the recipe copies $from, which is there"
    echo ok >> "$scratch/beacon-copies"
done
passed=$((passed + $(grep -c '^ok$' "$scratch/beacon-copies" || true)))
failed=$((failed + $(grep -c '^fail$' "$scratch/beacon-copies" || true)))

# The recipe writes `{version}` and `{digest}` where a reader writes the pin of
# their own checkout, and this runner writes this repository's, so the root
# binds the package that the repository vendors and no version is written here.
pin_version=$(sed -n 's/^  version: *//p' "$root/.headwater/taxonomy.yml" | head -n 1)
pin_digest=$(sed -n 's/^  digest: *//p' "$root/.headwater/taxonomy.yml" | head -n 1)
for f in .headwater/taxonomy.yml .headwater/overlay.yml; do
    beacon_block "$f" | sed -e "s|{version}|$pin_version|" -e "s|{digest}|$pin_digest|" > "$beacon/$f"
    if [ -s "$beacon/$f" ]; then
        pass "the Beacon recipe writes $f"
    else
        fail "the Beacon recipe writes $f" "no fenced block under \`$f\`: in ### The Beacon root"
    fi
done

(cd "$beacon" && "$engine" taxonomy resolve) > "$scratch/beacon-resolve.out" 2> "$scratch/beacon-resolve.err"
beacon_code=$?
beacon_lock="$beacon/.headwater/taxonomy.lock"
if [ "$beacon_code" -eq 0 ] && [ -f "$beacon_lock" ]; then
    pass "the Beacon recipe resolves against headwater/standard $pin_version, and writes a lock"
else
    fail "the Beacon recipe resolves against headwater/standard $pin_version, and writes a lock" \
        "exit $beacon_code: $(grep -v '^ *$' "$scratch/beacon-resolve.err" "$scratch/beacon-resolve.out" | sed 's/^[^:]*://' | head -n 8 | tr '\n' ' ' | sed 's/  */ /g')"
fi

if [ -f "$beacon_lock" ]; then
    # Claim each identifier the tree declares, as an adopter's `headwater new`
    # would. A scheme comes from the lock and an identifier is matched to it by
    # the scheme's own pattern, so no scheme, namespace or identifier is written
    # here. Without this the run reports one `identifier.claim.missing` per
    # document, which is a defect of the assembly and not of the fixture.
    lock_schemes "$beacon_lock" > "$scratch/beacon-schemes"
    find "$beacon/docs" -type f -name '*.md' | LC_ALL=C sort > "$scratch/beacon-docs"
    while read -r doc; do
        id=$(awk 'NR == 1 && $0 != "---" { exit } NR > 1 && $0 == "---" { exit } /^id: / { sub(/^id: */, ""); print; exit }' "$doc")
        [ -n "$id" ] || continue
        rel=${doc#"$beacon/"}
        while IFS="$(printf '\t')" read -r scheme pattern namespace; do
            re=$(printf '%s' "$pattern" | sed -e "s/{namespace}/$namespace/" -e 's/{seq:04d}/[0-9]{4}/')
            case "$re" in *'{'[a-z]*) continue ;; esac
            if printf '%s\n' "$id" | grep -Eqx "$re"; then
                mkdir -p "$beacon/.headwater/ids/$scheme"
                printf '%s\n' "$rel" > "$beacon/.headwater/ids/$scheme/$id"
            fi
        done < "$scratch/beacon-schemes"
    done < "$scratch/beacon-docs"

    (cd "$beacon" && "$engine" check --no-cache) > "$scratch/beacon-check.out" 2> "$scratch/beacon-check.err"
    beacon_check=$?
    beacon_docs=$(sed -n 's/^ *\([0-9][0-9]*\) files under the corpus root$/\1/p' "$scratch/beacon-check.out" | head -n 1)
    beacon_typed=$(sed -n 's/^ *\([0-9][0-9]*\) typed$/\1/p' "$scratch/beacon-check.out" | head -n 1)
    if [ "${beacon_docs:-0}" -eq 0 ]; then
        fail "the Beacon root holds at least one document" "the check read 0 files under the corpus root (exit $beacon_check)"
    else
        pass "the Beacon root holds at least one document (${beacon_docs} read)"
    fi
    judge "every document of the Beacon root is typed" "${beacon_docs:-0}" "${beacon_typed:-0}"

    # Each finding as a (rule, document) pair, the document read off the
    # "path[:line:col] ✗ error" header line above it.
    awk '
        /(✗ error|▲ warn)$/ { path = $0; sub(/ (✗ error|▲ warn)$/, "", path); sub(/^ +/, "", path); sub(/:[0-9]+:[0-9]+$/, "", path); next }
        /^ +[a-z_]+\.[a-z_.]+ \(OB-/ { r = $1; print r "\t" path }
    ' "$scratch/beacon-check.out" | LC_ALL=C sort -u > "$scratch/beacon-reported"
    expected=$(beacon_findings)
    if [ -z "$expected" ]; then
        fail "the README lists at least one finding a run reports" "no row under ### The findings a run reports"
    else
        pass "the README lists at least one finding a run reports ($(printf '%s\n' "$expected" | grep -c .) read)"
    fi
    : > "$scratch/beacon-contained"
    printf '%s\n' "$expected" | while IFS="$(printf '\t')" read -r rule doc; do
        [ -n "$rule" ] || continue
        if grep -Fxq "$(printf '%s\t%s' "$rule" "$doc")" "$scratch/beacon-reported"; then
            echo "  ok    $rule is reported on $doc"
            echo ok >> "$scratch/beacon-contained"
        else
            echo "  FAIL  $rule is reported on $doc"
            on=$(awk -F'\t' -v d="$doc" '$2 == d { printf "%s ", $1 }' "$scratch/beacon-reported")
            echo "          the run reported ${on:-nothing }on it"
            echo fail >> "$scratch/beacon-contained"
        fi
    done
    passed=$((passed + $(grep -c '^ok$' "$scratch/beacon-contained" || true)))
    failed=$((failed + $(grep -c '^fail$' "$scratch/beacon-contained" || true)))

    # The other direction, for the rules the README names: each is reported on
    # no document. This is what holds the claims above and the facets of the
    # fixture, and what keeps a discharged finding from coming back unnoticed.
    absent=$(beacon_absent)
    if [ -z "$absent" ]; then
        fail "the README lists at least one rule a run reports on no document" "no row under ### The rules a run reports on no document"
    else
        pass "the README lists at least one rule a run reports on no document ($(printf '%s\n' "$absent" | grep -c .) read)"
    fi
    : > "$scratch/beacon-absent"
    printf '%s\n' "$absent" | while read -r rule; do
        [ -n "$rule" ] || continue
        on=$(awk -F'\t' -v r="$rule" '$1 == r { printf "%s ", $2 }' "$scratch/beacon-reported")
        if [ -z "$on" ]; then
            echo "  ok    $rule is reported on no document"
            echo ok >> "$scratch/beacon-absent"
        else
            echo "  FAIL  $rule is reported on no document"
            echo "          the run reported it on $on"
            echo fail >> "$scratch/beacon-absent"
        fi
    done
    passed=$((passed + $(grep -c '^ok$' "$scratch/beacon-absent" || true)))
    failed=$((failed + $(grep -c '^fail$' "$scratch/beacon-absent" || true)))

    beacon_findings_n=$(sed -n 's/^ *\([0-9][0-9]*\) findings$/\1/p' "$scratch/beacon-check.out" | head -n 1)
    echo "  recorded, not asserted: ${beacon_findings_n:-0} finding(s) over ${beacon_docs:-0} document(s), check exit $beacon_check; by rule, the documents it reports on:"
    cut -f1 "$scratch/beacon-reported" | LC_ALL=C sort | uniq -c |
        while read -r n rule; do echo "    $n  $rule"; done
fi

echo
echo "case group 9 — every link from the doctrine into this README lands on a section about the same thing"
# The doctrine ships in the package and sends an adopter to this README for
# the evidence of a finding. A finding the engine has since disproved, linked
# to a section that is now about something else, passed every other group
# here (#1492). So each link must open a section of this README, and the
# paragraph that holds the link must share at least one backticked name with
# that section. A paragraph that sends the reader to what a run does not
# report must not name a rule that the run reports. One that sends the reader
# to what a run reports must name such a rule, and must not still say that no
# rule reports or that the run is clean.
link_cases "$root/$entry/doctrine.md" "$readme" > "$scratch/link-cases"
if grep -q . "$scratch/link-cases"; then
    pass "the doctrine links into the fixtures README at least once ($(cut -f1 "$scratch/link-cases" | LC_ALL=C sort -u | grep -c .) read)"
else
    fail "the doctrine links into the fixtures README at least once" "no link to $entry/fixtures/README.md#<anchor> in $entry/doctrine.md"
fi
while IFS="$(printf '\t')" read -r line verdict anchor detail; do
    case "$verdict" in
        missing) fail "doctrine line $line links #$anchor, which opens a section of the README" "no heading of $entry/fixtures/README.md has that anchor" ;;
        shared) pass "doctrine line $line and README #$anchor name the same thing ($detail)" ;;
        unshared) fail "doctrine line $line and README #$anchor name the same thing" "$detail" ;;
        clean) pass "doctrine line $line sends the reader to what a run does not report, and names no rule the run reports" ;;
        named) fail "doctrine line $line sends the reader to what a run does not report, and names no rule the run reports" "it names ${detail}which ### The findings a run reports lists" ;;
        cites) pass "doctrine line $line sends the reader to what a run reports, and names a rule the run reports ($detail)" ;;
        uncited) fail "doctrine line $line sends the reader to what a run reports, and names a rule the run reports" "it names none of ### The findings a run reports" ;;
        affirms) pass "doctrine line $line sends the reader to what a run reports, and does not say the run reports nothing" ;;
        denies) fail "doctrine line $line sends the reader to what a run reports, and does not say the run reports nothing" "it says \"$detail\"" ;;
    esac
done < "$scratch/link-cases"

# The same cases over a planted doctrine and a planted README, so that a
# change which makes any verdict above unreachable reddens this group while
# the real doctrine is correct. Each paragraph plants one defect or one trap:
# 2 an anchor no heading has, 3 a section that shares no name, 4 a rule the
# run reports, sent to what it does not report, 5 a name past a fenced line
# that only looks like a heading, 6 a link into another entry's README, and 7
# a paragraph that names the rule and still says the run is clean. 3 also
# names no rule while it links what a run reports.
planted="$scratch/planted"
mkdir -p "$planted"
{
    echo '# Planted'
    echo '## What a run reports'
    echo '`relation.pair.invalid` and `conflicts_with`.'
    echo '### The findings a run reports'
    echo '| Rule | Document | Planted |'
    echo '|---|---|---|'
    echo '| `relation.pair.invalid` | `a.md` | yes |'
    echo '## What a run does not report, and should'
    echo '`OB-DR-1` only.'
    echo '```yaml'
    echo '# not a heading'
    echo '```'
    echo '`fenced-name` follows the fence.'
    echo '## Later, about `later-name`'
    echo '`later-name` and `OB-DR-9` are here.'
} > "$planted/README.md"
{
    echo '1 names `conflicts_with` and `relation.pair.invalid` and links [it](fixtures/README.md#what-a-run-reports).'
    echo '2 names `conflicts_with` and links [it](fixtures/README.md#no-such-heading).'
    echo '3 names `OB-DR-9` and links [it](fixtures/README.md#what-a-run-reports).'
    echo '4 names `OB-DR-1` and `relation.pair.invalid` and links [it](fixtures/README.md#what-a-run-does-not-report-and-should).'
    echo '5 names `fenced-name` and links [it](fixtures/README.md#what-a-run-does-not-report-and-should).'
    echo '6 names `other` and links [it](https://example.org/docs/taxonomies/diataxis/fixtures/README.md#later-about-later-name).'
    echo '7 names `relation.pair.invalid`, says the run is clean, and links [it](fixtures/README.md#what-a-run-reports).'
} > "$planted/doctrine.md"
link_cases "$planted/doctrine.md" "$planted/README.md" | cut -f1,2 | tr '\t' ' ' | LC_ALL=C sort | tr '\n' ' ' > "$scratch/planted-verdicts"
judge "over a planted doctrine, each defect is reported and each trap is not" \
    "1 affirms 1 cites 1 shared 2 missing 3 affirms 3 uncited 3 unshared 4 named 4 shared 5 clean 5 shared 7 cites 7 denies 7 shared " \
    "$(cat "$scratch/planted-verdicts")"

echo
echo "the run record of criterion 4, recorded and not asserted"
echo "  engine:        $("$engine" --version)"
echo "  taxonomy:      $(sed -n 's/^  version: *//p' "$lock" | head -n 1)"
findings=$(sed -n 's/^ *\([0-9][0-9]*\) findings$/\1/p' "$scratch/check.out" | head -n 1)
errors=$(sed -n 's/^ *\([0-9][0-9]*\) ✗ error$/\1/p' "$scratch/check.out" | head -n 1)
warns=$(sed -n 's/^ *\([0-9][0-9]*\) ▲ warn$/\1/p' "$scratch/check.out" | head -n 1)
echo "  documents:     ${docs:-0}, of which ${typed:-0} typed"
echo "  findings:      ${findings:-0}, of which ${errors:-0} error and ${warns:-0} warn"
echo "  check exit:    $extcode plain, $strictcode strict"
echo "  by rule, over the ${findings:-0}:"
grep -oE '^ +[a-z._]+ \(OB-' "$scratch/check.out" |
    sed 's/ (OB-$//' | sed 's/^ *//' | LC_ALL=C sort | uniq -c |
    while read -r n rule; do echo "    $n  $rule"; done

exec 2>&3 3>&-
judge "no sort or comm in this run wrote to standard error" \
    "" "$(tr '\n' '|' <"$scratch/stderr")"

echo
echo "$passed passed, $failed failed"
[ "$failed" -eq 0 ] || exit 1
