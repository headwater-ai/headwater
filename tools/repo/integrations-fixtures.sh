#!/bin/sh
# What holds `integrations/headwater-check`, the composite action #833
# packages, and the adopter-facing doc beside it. Its last case runs the unit
# tests of `integrations/dashboard` (#505), which need `python3` alone.
#
# There is no engine contract for "a published GitHub Action" to extend —
# #833's own adjudication says so. The nearest precedent is
# `tools/repo/readme-fixtures.sh` group 7: a fixture that reads a claim in
# one file against a claim in another, and fails the build if they disagree.
# This suite gives `docs/how-to/wire-headwater-check-into-your-own-workflow.md`
# and `integrations/headwater-check/action.yml` that same cross-file check,
# so the doc's usage example cannot drift from the action's actual inputs
# unwatched, the way the decisive-fixture workflow's own header found the
# taxonomy-lock skew unwatched the first time it was written.
#
# It also holds the platform limit (#2622): the doc and the refuse step of
# each action say that the action runs on Linux x86_64 runners, and none of
# the three says that the project publishes one binary.
#
# It also holds `resolve-latest.py` against the release index (#1607), with no
# network reachable and no corpus built: an engine release with the archive
# this action needs, a taxonomy release (a distinct stream, and never a
# match), and an engine release with no archive at all, which is `v0.1.1`, a
# real collision this repository's own history carries. An index that cannot
# be trusted is a refusal there. It then runs `resolve-version.sh` and
# `install.sh` in turn over a planted archive, and an index entry whose digest
# is not the archive's installs nothing.
#
# It also holds `assert-no-inline-expression-in-run.py` against the real
# `action.yml` and against a reintroduced copy of the exact injection a
# second-opinion security review found on #1034: `action.yml`'s own `run:`
# steps route every value that traces to `inputs.*` or to another step's
# `steps.*.outputs.*` through `env:`, never splicing a `${{ }}` expression
# into the script text directly, because GitHub substitutes that expression
# into the script BEFORE the shell parses it — a value spliced there becomes
# shell syntax rather than shell data. Nothing before that review parsed or
# executed this file's script bodies at all, so a human reading the diff by
# eye was the only thing standing between a later edit and the same defect.
# This suite is what stands there now.
#
# It also holds `integrations/site-generator/fixtures/build-site.sh` on the
# two things its own CI step cannot see (#1370): the MkDocs pin in
# `docs/how-to/publish-your-corpus-as-a-site.md` against the version the
# fixture runs, and the removal of its temporary directory when it fails. A
# stub stands in for MkDocs and the engine, so these cases need only `sh`.
#
# What this suite does NOT hold: that the action actually passes on a clean
# corpus and fails on a staled one, end to end, against a real download.
# `.github/workflows/integrations-headwater-check.yml` is that suite, and it
# needs a real network and a built corpus, which is why it is a workflow of
# its own and not a case here.
#
# Run it from anywhere:
#     sh tools/repo/integrations-fixtures.sh
#
# It needs `python3`, `PyYAML` (`python3 -c 'import yaml'`, already installed
# in the CI job this runs in, by the `mkdocs` step ahead of it — see that
# step's own comment for why the two pins move together) and nothing else. It
# writes nothing under this checkout.

set -u

root=$(cd "$(dirname "$0")/../.." && pwd)
action="$root/integrations/headwater-check/action.yml"
doc="$root/docs/how-to/wire-headwater-check-into-your-own-workflow.md"
resolver="$root/integrations/headwater-check/resolve-latest.py"
guard="$root/integrations/headwater-check/fixtures/assert-no-inline-expression-in-run.py"
# The upkeep action (#502) shares this doc, this guard and the resolve and
# install scripts of `headwater-check`, so this suite holds it too.
upkeep_action="$root/integrations/headwater-upkeep/action.yml"

passed=0
failed=0

pass() {
    passed=$((passed + 1))
    printf '  ok   %s\n' "$1"
}

fail() {
    failed=$((failed + 1))
    printf '  FAIL %s\n       %s\n' "$1" "$2"
}

same() {
    name=$1 want=$2 got=$3
    if [ "$want" = "$got" ]; then
        pass "$name"
    else
        fail "$name" "expected \`$want\`, got \`$got\`"
    fi
}

[ -f "$action" ] || {
    printf 'no action.yml at %s\n' "$action" >&2
    exit 1
}
[ -f "$doc" ] || {
    printf 'no doc at %s\n' "$doc" >&2
    exit 1
}
[ -x "$resolver" ] || [ -f "$resolver" ] || {
    printf 'no resolve-latest.py at %s\n' "$resolver" >&2
    exit 1
}
[ -f "$upkeep_action" ] || {
    printf 'no upkeep action.yml at %s\n' "$upkeep_action" >&2
    exit 1
}
[ -f "$guard" ] || {
    printf 'no assert-no-inline-expression-in-run.py at %s\n' "$guard" >&2
    exit 1
}

# doc_inputs_declared <action.yml> <action-name>: every `with:` key the doc's
# usage example for <action-name> sets is an input <action.yml> declares.
doc_inputs_declared() {
action_file=$1
action_name=$2
printf '# the doc'"'"'s usage example for %s names inputs its action.yml actually declares\n' "$action_name"

# Every declared input, one per line, by name alone.
declared_inputs=$(awk '
    /^inputs:/ { in_inputs = 1; next }
    /^[a-z]/ { in_inputs = 0 }
    in_inputs && /^  [a-z][a-z-]*:$/ { gsub(/[: ]/, ""); print }
' "$action_file")

# Every `with:` key inside the fenced code block of the doc that also
# contains `uses:.*<action-name>@`, which is the usage example rather than
# any other fence on the page (a page shows one block per action).
used_keys=$(awk -v name="$action_name" '
    /^```/ { fence = 1 - fence; if (fence) { buf = ""; saw_uses = 0 } else { if (saw_uses) print buf; }; next }
    fence { buf = buf $0 "\n"; if (index($0, "uses:") && index($0, "/" name "@")) saw_uses = 1 }
' "$doc" | awk -v name="$action_name" '
    # Only the keys directly under the `with:` mapping of the step that
    # `uses:` this action, one step indented, so `permissions:`, `jobs:`,
    # another step'"'"'s `with:` (a checkout'"'"'s `fetch-depth`) and the
    # workflow'"'"'s other keys at every indent are never mistaken for an
    # action input. Written with the two-argument `match()` (RSTART/RLENGTH),
    # which every awk this repository already runs (see
    # `tools/repo/readme-fixtures.sh`) supports, rather than the array form
    # that only `gawk` carries.
    {
        n = match($0, /[^ ]/)
        indent = (n > 0) ? n - 1 : -1
    }
    indent >= 0 && substr($0, n) ~ /^- / { armed = (index($0, "uses:") && index($0, "/" name "@")) ? 1 : 0 }
    armed && indent >= 0 && substr($0, n) ~ /^with:[ \t]*$/ { depth = indent; in_with = 1; next }
    in_with {
        if (indent < 0) next
        if (indent <= depth) { in_with = 0; next }
        if (indent == depth + 2 && substr($0, n) ~ /^[A-Za-z0-9_-]+:/) {
            key = substr($0, n)
            sub(/:.*/, "", key)
            print key
        }
    }
')

if [ -z "$used_keys" ]; then
    fail 'the doc shows a usage example that sets at least one input' \
        'no fenced block in the doc both `uses:` this action and sets a `with:` key'
else
    unknown=""
    for key in $used_keys; do
        if ! printf '%s\n' "$declared_inputs" | grep -qx "$key"; then
            unknown="$unknown $key"
        fi
    done
    if [ -z "$unknown" ]; then
        pass 'every input the doc sets is declared in action.yml'
    else
        fail 'every input the doc sets is declared in action.yml' \
            "the doc sets$unknown, and action.yml declares: $(printf '%s' "$declared_inputs" | tr '\n' ' ')"
    fi
fi
}

doc_inputs_declared "$action" headwater-check
printf '\n'
doc_inputs_declared "$upkeep_action" headwater-upkeep

printf '\n# the guide and the refuse step of each action state one platform limit, and it is the limit of the action\n'

# platform_claim <label> <file> <text that holds the claim>: the file does not
# say that the project publishes one binary, and the text says that the action
# runs on Linux x86_64 runners. `release.yml` attaches six archives to each
# tag, so the limit belongs to the action and not to the project (#2622).
platform_claim() {
    label=$1 file=$2 text=$3
    name="$label says that the action runs on Linux x86_64 runners, and not that the project publishes one binary"
    if grep -q 'publishes a release binary' "$file"; then
        fail "$name" "$file still holds \`publishes a release binary\`"
    elif ! printf '%s\n' "$text" | grep -q 'runs on Linux x86_64 runners'; then
        fail "$name" "$file does not say \`runs on Linux x86_64 runners\` where the claim goes"
    else
        pass "$name"
    fi
}

# The refuse step of an action is the one `::error::` line that reports
# `runner.os`, so the claim is read there and not in a comment.
refuse_text() {
    grep '::error::' "$1" | grep -F 'runner.os'
}

platform_claim 'the guide' "$doc" "$(cat "$doc")"
platform_claim 'the refuse step of headwater-check' "$action" "$(refuse_text "$action")"
platform_claim 'the refuse step of headwater-upkeep' "$upkeep_action" "$(refuse_text "$upkeep_action")"

printf '\n# the refuse step of each action stops every runner but Linux x86_64\n'

# refuse_runs <label> <action.yml> <os> <arch> <want: stop|go>: the script of
# the first step whose `run:` reads `runner.os`, with the two expressions set
# as GitHub sets them before the shell reads the script, exits non-zero for
# `stop` and 0 for `go`. The claim above is text, and this is the guard the
# text describes: a guard that lost its `runner.arch` half lets an ARM64
# runner download a binary that cannot run there (verify of #2622).
refuse_runs() {
    label=$1 file=$2 os=$3 arch=$4 want=$5
    name="$label: a $os/$arch runner is a $want"
    script=$(python3 - "$file" "$os" "$arch" << 'PY'
import sys
import yaml

steps = yaml.safe_load(open(sys.argv[1]))["runs"]["steps"]
runs = [s["run"] for s in steps if "runner.os" in s.get("run", "")]
if not runs:
    sys.exit(3)
print(runs[0].replace("${{ runner.os }}", sys.argv[2]).replace("${{ runner.arch }}", sys.argv[3]))
PY
    ) || { fail "$name" "no step of $file reads \`runner.os\` in its \`run:\`"; return; }
    case $script in
        *'${{'*) fail "$name" "the refuse step of $file holds an expression that is not \`runner.os\` or \`runner.arch\`"; return ;;
    esac
    bash -c "$script" > /dev/null 2>&1
    code=$?
    if [ "$want" = stop ] && [ "$code" -ne 0 ]; then
        pass "$name"
    elif [ "$want" = go ] && [ "$code" -eq 0 ]; then
        pass "$name"
    else
        fail "$name" "the step exited $code"
    fi
}

for refuse_pair in "headwater-check|$action" "headwater-upkeep|$upkeep_action"; do
    refuse_label=${refuse_pair%%|*}
    refuse_file=${refuse_pair#*|}
    refuse_runs "$refuse_label" "$refuse_file" Linux X64 go
    refuse_runs "$refuse_label" "$refuse_file" Linux ARM64 stop
    refuse_runs "$refuse_label" "$refuse_file" macOS ARM64 stop
    refuse_runs "$refuse_label" "$refuse_file" Windows X64 stop
done

printf '\n# resolve-latest.py, against the release index and the shapes that matter\n'

# engine_index ENTRY... — print a release index with one engine entry for each
# ENTRY, in the order given, and one package stream beside them. `0.5.0`
# states the archive this action needs with a digest, `0.5.0:none` states no
# archive at all, `0.5.0:nodigest` states the archive and no digest, and
# `0.5.0:other` states an archive for another target alone.
ei_sha=1111111111111111111111111111111111111111111111111111111111111111
engine_index() {
    printf '{"format": 1, "engine": ['
    ei_sep=''
    for ei_entry in "$@"; do
        ei_version=${ei_entry%%:*}
        ei_location="https://github.com/headwater-ai/headwater/releases/download/v$ei_version/a.tar.gz"
        case "$ei_entry" in
            *:none) ei_targets='' ;;
            *:nodigest) ei_targets="\"x86_64-unknown-linux-gnu\": {\"location\": \"$ei_location\"}" ;;
            *:other) ei_targets="\"aarch64-apple-darwin\": {\"location\": \"$ei_location\", \"sha256\": \"$ei_sha\"}" ;;
            *) ei_targets="\"x86_64-unknown-linux-gnu\": {\"location\": \"$ei_location\", \"sha256\": \"$ei_sha\"}" ;;
        esac
        printf '%s\n  {"version": "%s", "targets": {%s}}' "$ei_sep" "$ei_version" "$ei_targets"
        ei_sep=','
    done
    printf '],\n "packages": {"headwater/standard": [{"version": "99.0.0", "location": "https://example.org/headwater-standard-99.0.0.zip", "digest": "sha256:%s"}]}}\n' "$ei_sha"
}
# latest_of INDEX [ARGUMENT...] — the version the resolver chose, alone. Its
# answer is `<tag> <sha256>`.
latest_of() {
    lo_index=$1
    shift
    printf '%s' "$lo_index" | python3 "$resolver" "$@" | cut -d' ' -f1
}

# Shape 1: the ordinary case. Newest first, an engine release with the archive.
json1=$(engine_index 0.1.2 0.1.0)
same 'the newest engine release with the archive wins' 'v0.1.2' "$(latest_of "$json1")"
same '  and the digest the index states for it comes with it' "v0.1.2 $ei_sha" \
    "$(printf '%s' "$json1" | python3 "$resolver")"

# Shape 2: a package release of a higher version must not win over the engine
# release. The two streams are apart in the index, and `99.0.0` is in the
# package stream of every index here.
json2=$(engine_index 0.1.2)
same 'a taxonomy release of a higher version is never picked' 'v0.1.2' "$(latest_of "$json2")"

# Shape 3: a release with no archive at all: `v0.1.1`'s own real shape. It is
# skipped for the newest one that carries the archive.
json3=$(engine_index 0.1.1:none 0.1.0)
same 'a release with no archive at all is skipped, never picked' 'v0.1.0' "$(latest_of "$json3")"
same '  and so is one with an archive for another target alone' 'v0.1.0' \
    "$(latest_of "$(engine_index 0.1.1:other 0.1.0)")"

# Shape 4: nothing in the engine stream carries the archive. The resolver
# prints nothing and exits 0. The refusal is `resolve-version.sh`'s to write,
# and this case holds that the resolver does not invent one.
json4=$(engine_index)
got=$(printf '%s' "$json4" | python3 "$resolver"; printf '|%s' "$?")
same 'no matching release prints nothing rather than a wrong tag' '|0' "$got"

# Shape 5 (#1600): a corpus that pins an older release. The corpus states
# `engine: ">=0.4 <0.5"`, so the newest release is the wrong engine, and
# `latest` must answer with the newest release the range admits.
json5=$(engine_index 0.6.0 0.5.0 0.4.1)
same 'a corpus range picks the newest release it admits, not the newest release' 'v0.4.1' \
    "$(latest_of "$json5" --range '>=0.4 <0.5')"
same '  and with no range the newest release still wins' 'v0.6.0' "$(latest_of "$json5")"
same '  and a range no release satisfies prints nothing rather than the newest' '' \
    "$(latest_of "$json5" --range '>=9')"
printf '%s' "$json5" | python3 "$resolver" --range '~0.4' >/dev/null 2>&1
same '  and a range this syntax cannot read exits 2' 2 "$?"
printf '%s' "$json5" | python3 "$resolver" --range '>=0.4 ~0.5' >/dev/null 2>&1
same '  and so does one whose second comparator cannot be read' 2 "$?"

# Shape 6: a pre-release carries the archive and sits first. It is a version
# that a range can name, and it is skipped by its form, because a person
# installs an engine pre-release by naming its tag (HW-DR-0157).
json6=$(engine_index 0.6.0-rc1 0.4.1)
same '  and a pre-release is never what a range picks' 'v0.4.1' "$(latest_of "$json6" --range '>=0.4')"
same '  and a range that names the pre-release does not pick it either' '' \
    "$(latest_of "$json6" --range '>=0.6.0-rc1')"
same '  and the range does admit it, so the skip is what decides' yes \
    "$(python3 "$resolver" --satisfies '>=0.6.0-rc1' 0.6.0-rc1)"
same '  and a version with build metadata is skipped in the same way' 'v0.4.1' \
    "$(latest_of "$(engine_index 0.6.0+b1 0.4.1)" --range '>=0.4')"
# `satisfies` trims a blank and takes a leading `+`, and a tag holds neither.
same '  and a version that only the range reader takes is skipped by its form' 'v0.4.1' \
    "$(latest_of "$(engine_index ' 0.6.0' +0.6.1 0.6.2/x 0.4.1)" --range '>=0.4')"
same '  and with no range as well' 'v0.4.1' \
    "$(latest_of "$(engine_index ' 0.6.0' +0.6.1 '0.6.2\n' 0.4.1)")"
same '  and a version with a number past 2^64, which no range reads, is passed over' 'v0.4.1' \
    "$(latest_of "$(engine_index 0.6.18446744073709551616 0.4.1)")"

# Shape 7 (#1756): the list order is not the version order. A patch release of
# an older line, published after a newer line, sits first. The answer is the
# highest version that qualifies, wherever it sits in the list.
json7=$(engine_index 0.4.2 0.5.0 0.4.1)
same 'a range picks the highest version it admits, not the first in the list' 'v0.5.0' \
    "$(latest_of "$json7" --range '>=0.4')"
same '  and a narrower range picks the highest inside it' 'v0.4.2' \
    "$(latest_of "$json7" --range '>=0.4 <0.5')"
same '  and with no range the highest version wins, not the first' 'v0.5.0' "$(latest_of "$json7")"
same '  and with no range a pre-release is never the answer' 'v0.5.0' \
    "$(latest_of "$(engine_index 0.6.0-rc1 0.5.0)")"
same '  and the highest version with no archive is passed over' 'v0.5.0' \
    "$(latest_of "$(engine_index 0.5.1:none 0.5.0)" --range '>=0.5')"
same '  and versions compare by number, not by the text of the tag' 'v0.4.10' \
    "$(latest_of "$(engine_index 0.4.9 0.4.10)")"
same '  and the major part of a version outranks the minor part' 'v1.0.0' \
    "$(latest_of "$(engine_index 0.9.0 1.0.0)")"

# Shape 8 (#1607): an index that cannot be trusted. Each one exits 3, apart
# from 2 for the range of the corpus, and prints why and no tag. The entry
# below the chosen one is good in most cases, so a reader that passed the bad
# one over would print it.
#
# index_with CODE [ENTRY...] — an index changed by the Python statements CODE,
# where `d` is the document and `e` its engine stream.
index_with() {
    iw_code=$1
    shift
    engine_index "$@" | python3 -c 'import json, sys
d = json.load(sys.stdin); e = d["engine"]
exec(sys.argv[1])
print(json.dumps(d))' "$iw_code"
}
gnu='["targets"]["x86_64-unknown-linux-gnu"]'
# untrusted NAME REASON INDEX [ARGUMENT...]
untrusted() {
    ut_name=$1 ut_reason=$2 ut_index=$3
    shift 3
    ut_got=$(printf '%s' "$ut_index" | python3 "$resolver" "$@" 2>/dev/null)
    ut_status=$?
    case "$ut_got" in
        v[0-9]*) ut_got="an answer of [$ut_got]" ;;
        *"$ut_reason"*) ut_got=refused ;;
    esac
    same "$ut_name" "3 refused" "$ut_status $ut_got"
}
untrusted 'an index whose chosen entry has no digest is refused, and an older release is not taken' 'states no sha256 for' \
    "$(engine_index 0.5.1:nodigest 0.5.0)"
untrusted '  and so is one inside a range' 'states no sha256 for' "$(engine_index 0.5.1:nodigest 0.5.0)" --range '>=0.5'
for ut_bad in '"1" * 63' '"1" * 65' '"A" * 64' '"g" * 64' '"1" * 64 + "\n"' 'None' '7'; do
    untrusted "  and so is a digest of the wrong form, $ut_bad" 'states no sha256 for' \
        "$(index_with "e[0]$gnu['sha256'] = $ut_bad" 0.5.1 0.5.0)"
done
untrusted '  and so is a target that is no object' 'states no sha256 for' "$(index_with "e[0]$gnu = None" 0.5.1 0.5.0)"
untrusted '  and so is a chosen version that the index lists twice' 'twice' "$(engine_index 0.5.0 0.5.0 0.4.1)"
untrusted '  and so is one listed twice in two spellings' 'twice' "$(engine_index 0.5.0 0.5 0.4.1)"
untrusted '  and so is one whose second entry has no archive' 'twice' "$(engine_index 0.5.0 0.5.0:none 0.4.1)"
untrusted '  and so is a body that is not JSON' 'it is not JSON' '<html>not found</html>'
untrusted '  and so is an empty body' 'it is not JSON' ''
untrusted '  and so is an index cut off part way' 'it is not JSON' "$(engine_index 0.5.0 | head -n 2)"
untrusted '  and so is one with a word that Python reads and JSON does not have' 'it is not JSON' \
    "$(index_with 'd["new"] = float("nan")' 0.5.0)"
untrusted '  and so is one nested deeper than the parser goes' 'it is not JSON' "$(head -c 200000 /dev/zero | tr '\0' '[')"
untrusted '  and so is a JSON array' 'it is not a JSON object' '[]'
untrusted '  and so is an index that states no format' 'it does not state format 1' "$(index_with 'del d["format"]' 0.5.0)"
for ut_bad in 2 0 '"1"' True 1.0 None; do
    untrusted "  and so is an index of format $ut_bad" 'it does not state format 1' "$(index_with "d['format'] = $ut_bad" 0.5.0)"
done
untrusted '  and so is an index with no engine stream' 'it has no engine stream' "$(index_with 'del d["engine"]' 0.5.0)"
untrusted '  and so is an engine stream that is no list' 'it has no engine stream' "$(index_with 'd["engine"] = {}' 0.5.0)"
untrusted '  and so is an engine entry that is no object' 'an engine entry has no version or no targets' "$(index_with 'e.append("0.4.0")' 0.5.0)"
untrusted '  and so is an engine entry with no version' 'an engine entry has no version or no targets' "$(index_with 'del e[1]["version"]' 0.5.0 0.4.1)"
untrusted '  and so is an engine entry with no targets' 'an engine entry has no version or no targets' "$(index_with 'del e[1]["targets"]' 0.5.0 0.4.1)"
untrusted '  and so is an object that states one member twice' 'it states one member of an object twice' \
    "$(engine_index 0.5.0 | sed "s/\"sha256\": \"$ei_sha\"}}/\"sha256\": \"$ei_sha\", \"sha256\": \"$ei_sha\"}}/")"
same '  and a bad digest or a second entry outside the range changes nothing' 'v0.4.1' \
    "$(latest_of "$(engine_index 0.6.0:nodigest 0.5.0 0.5.0 0.4.1)" --range '>=0.4 <0.5')"

# What the contract says a reader takes: any layout, any order of members, a
# byte order mark, and an unknown member at each level, one of them a string
# that holds the text of another entry.
same 'a minified index is read' 'v0.5.0' \
    "$(latest_of "$(engine_index 0.5.0 0.4.1 | python3 -c 'import json, sys; print(json.dumps(json.load(sys.stdin), separators=(",", ":")), end="")')")"
same '  and one indented as the site writes it' 'v0.5.0' \
    "$(latest_of "$(engine_index 0.5.0 0.4.1 | python3 -m json.tool --indent 2)")"
same '  and one behind a byte order mark' 'v0.5.0' \
    "$(latest_of "$(printf '\357\273\277'; engine_index 0.5.0)")"
same '  and one whose members are in another order' 'v0.5.0' \
    "$(latest_of "$(index_with 'd["engine"] = [dict(reversed(list(x.items()))) for x in e]; d = dict(reversed(list(d.items())))' 0.5.0 0.4.1)")"
same '  and one with a member this reader does not know at each level' 'v0.5.0' \
    "$(latest_of "$(index_with "t = '\"version\": \"9.9.9\", \\\\'; d['new'] = [1, {'version': '9.9.9'}]; e[0]['note'] = t; e[0]['targets']['new'] = [t]; e[0]$gnu['new'] = {'sha256': t}" 0.5.0 0.4.1)")"

# The same choice through resolve-version.sh, the script both actions run, and
# then install.sh, which runs after it. A stub `curl` on PATH serves shape 5 as
# the index at its one address and the planted archives at theirs, and exits 22
# for every other address. A scratch corpus states the range in the line an
# adopter writes.
. "$root/tools/repo/scratch.sh"
rv=$(mktemp -d) || exit 1
scratch_root "$rv" || exit 1
trap 'scratch_rm "$rv"' EXIT
trap 'exit 130' INT
trap 'exit 143' TERM
mkdir -p "$rv/stub" "$rv/corpus/.headwater" "$rv/bare" "$rv/rel/v0.4.1" "$rv/bin"
rv_index="https://headwater.tools/releases.json"
printf '%s' "$json5" >"$rv/releases.json"
cat >"$rv/stub/curl" <<'STUB'
#!/bin/sh
echo "$*" >>"$STUB_DIR/curl.args"
out=/dev/stdout
while [ $# -gt 1 ]; do
    case "$1" in -o) out=$2; shift ;; esac
    shift
done
echo "$1" >>"$STUB_DIR/curl.log"
case "$1" in
    https://headwater.tools/releases.json) src="$STUB_DIR/releases.json" ;;
    https://github.com/headwater-ai/headwater/releases/download/*)
        src="$STUB_DIR/rel/${1#https://github.com/headwater-ai/headwater/releases/download/}" ;;
    *) exit 22 ;;
esac
[ -f "$src" ] || exit 22
cat "$src" >"$out"
STUB
printf '#!/bin/sh\ncase "$1" in -s) echo "${STUB_OS:-Linux}" ;; -m) echo "${STUB_ARCH:-x86_64}" ;; esac\n' >"$rv/stub/uname"
printf '#!/bin/sh\necho 9.9.9-planted\n' >"$rv/bin/headwater"
chmod +x "$rv/stub/curl" "$rv/stub/uname" "$rv/bin/headwater"
STUB_DIR="$rv"
export STUB_DIR
# resolve_version REQUESTED ROOT — prints `<status>|<GITHUB_OUTPUT>|<stderr>`.
# It plants a token in each variable that a runner could carry one in.
resolve_version() {
    : >"$rv/out"
    : >"$rv/curl.log"
    : >"$rv/curl.args"
    scratch_rm "$rv/tmp"
    mkdir "$rv/tmp"
    rv_err=$(PATH="$rv/stub:$PATH" REQUESTED="$1" ROOT="$2" GITHUB_OUTPUT="$rv/out" TMPDIR="$rv/tmp" \
        GH_TOKEN=planted-token GITHUB_TOKEN=planted-token \
        sh "$root/integrations/headwater-check/resolve-version.sh" 2>&1 >/dev/null)
    rv_status=$?
    printf '%s|%s|%s\n' "$rv_status" "$(tr '\n' ' ' <"$rv/out" | sed 's/ $//')" "$(printf '%s' "$rv_err" | tr '\n' ' ')"
}
printf 'version: 1\nengine: ">=0.4 <0.5"\n' >"$rv/corpus/.headwater/taxonomy.yml"
same 'resolve-version.sh resolves latest to the release the corpus range admits, with its digest' "0|tag=v0.4.1 sha256=$ei_sha" \
    "$(resolve_version latest "$rv/corpus" | cut -d'|' -f1-2)"
same '  and it asks for the index and for nothing else' "$rv_index" "$(cat "$rv/curl.log")"
same '  and that request carries no credential' '' "$(grep -E -e 'planted-token|[Aa]uthorization|(^| )-H' "$rv/curl.args")"
same '  and it is held to https and bounded in time and size' 5 \
    "$(for flag in "--proto =https" "--proto-redir =https" "--connect-timeout 10" "--max-time 30" "--max-filesize 4194304"; do
        grep -oF -e "$flag" "$rv/curl.args"
    done | wc -l | tr -d ' ')"
same '  and it leaves no temporary file' '' "$(ls "$rv/tmp")"
same '  and a tag named in version is installed as named, with no digest' '0|tag=v0.6.0' \
    "$(resolve_version v0.6.0 "$rv/corpus" | cut -d'|' -f1-2)"
same '  and asks for nothing' '' "$(cat "$rv/curl.log")"
same '  and a variable sha256 in the environment is no digest of it' '0|tag=v0.6.0' \
    "$(export sha256=x; resolve_version v0.6.0 "$rv/corpus" | cut -d'|' -f1-2)"
printf "engine: '>=0.5 <0.6'  # the release line this corpus was written for\n" >"$rv/corpus/.headwater/taxonomy.yml"
same '  and a single-quoted range with a comment after it is read' "0|tag=v0.5.0 sha256=$ei_sha" \
    "$(resolve_version latest "$rv/corpus" | cut -d'|' -f1-2)"
printf 'engine: <0.5\n' >"$rv/corpus/.headwater/taxonomy.yml"
same '  and so is an unquoted one' "0|tag=v0.4.1 sha256=$ei_sha" \
    "$(resolve_version latest "$rv/corpus" | cut -d'|' -f1-2)"
printf 'engine: ">=9"\n' >"$rv/corpus/.headwater/taxonomy.yml"
r=$(resolve_version latest "$rv/corpus")
same '  and a range no release satisfies fails and writes no tag' '1|' "$(printf '%s' "$r" | cut -d'|' -f1-2)"
same '  and the refusal names the range and the file' yes \
    "$(printf '%s' "$r" | grep -q "::error::.*\">=9\".*$rv/corpus/.headwater/taxonomy.yml" && echo yes || echo no)"
# A byte order mark before line 1 hides neither range (#1755).
printf '\357\273\277engine: ">=9"\n' >"$rv/corpus/.headwater/taxonomy.yml"
same '  and a range behind a byte order mark that no release satisfies fails and writes no tag' '1|' \
    "$(resolve_version latest "$rv/corpus" | cut -d'|' -f1-2)"
printf '\357\273\277engine: ">=0.4 <0.5"\n' >"$rv/corpus/.headwater/taxonomy.yml"
same '  and a range behind a byte order mark resolves as it does without one' "0|tag=v0.4.1 sha256=$ei_sha" \
    "$(resolve_version latest "$rv/corpus" | cut -d'|' -f1-2)"
printf 'version: 1\n\357\273\277engine: ">=0.4 <0.5"\n' >"$rv/corpus/.headwater/taxonomy.yml"
same '  and a mark on a later line hides the key there, as it does in the engine' "0|tag=v0.6.0 sha256=$ei_sha" \
    "$(resolve_version latest "$rv/corpus" | cut -d'|' -f1-2)"
printf 'engine: "~0.4"\n' >"$rv/corpus/.headwater/taxonomy.yml"
r=$(resolve_version latest "$rv/corpus")
same '  and a range this syntax cannot read fails and says so' '1|' "$(printf '%s' "$r" | cut -d'|' -f1-2)"
same '  and that refusal names the range' yes \
    "$(printf '%s' "$r" | grep -q '::error::the engine range "~0.4" .*cannot be read' && echo yes || echo no)"
same '  and a corpus with no taxonomy file gets the newest release, as before' "0|tag=v0.6.0 sha256=$ei_sha" \
    "$(resolve_version latest "$rv/bare" | cut -d'|' -f1-2)"
printf 'version: 1\n  engine: ">=0.4 <0.5"\n' >"$rv/corpus/.headwater/taxonomy.yml"
same '  and an engine key that is not at the top level states no range' "0|tag=v0.6.0 sha256=$ei_sha" \
    "$(resolve_version latest "$rv/corpus" | cut -d'|' -f1-2)"

# An index the script cannot trust is not the adopter's range (#1607): the
# refusal names the index and the remedy, blames no range, and writes no tag.
printf 'engine: ">=0.4 <0.5"\n' >"$rv/corpus/.headwater/taxonomy.yml"
# refuses_index NAME REASON [ROOT]
refuses_index() {
    r=$(resolve_version latest "${3:-$rv/corpus}")
    same "$1" '1||yes' "$(printf '%s' "$r" | cut -d'|' -f1-2)|$(
        printf '%s' "$r" | grep -v 'the engine range' | grep -q "::error::.*$rv_index cannot be used: .*$2.*Pin 'version' to a tag" && echo yes || echo no
    )"
}
engine_index 0.4.2:nodigest 0.4.1 >"$rv/releases.json"
refuses_index 'resolve-version.sh refuses an index whose chosen entry has no digest, names the index and writes no tag' 'states no sha256 for'
refuses_index '  and with no range too' 'states no sha256 for' "$rv/bare"
printf '<html></html>' >"$rv/releases.json"
refuses_index '  and an index that is not JSON' 'it is not JSON'
# A reader that stops for a reason of its own, as a python3 with a broken
# library does, gives no answer, and no answer is not an empty list. The bare
# corpus states no range, so the read of the index is the only call.
engine_index 0.4.1 >"$rv/releases.json"
printf '#!/bin/sh\nexit 1\n' >"$rv/stub/python3"
chmod +x "$rv/stub/python3"
refuses_index '  and an index whose reader stopped with a status of its own' 'resolve-latest.py stopped with status 1' "$rv/bare"
rm "$rv/stub/python3"
rm "$rv/releases.json"
refuses_index '  and an index that does not download' 'it did not download'
same '  and asks nothing else for a list' "$rv_index" "$(cat "$rv/curl.log")"
refuses_index '  and with no range too' 'it did not download' "$rv/bare"
# One byte past the bound that `headwater releases` reads, and then the bound
# itself. The stub serves the file whatever `--max-filesize` says, as an older
# curl does for a body that states no length.
index_of_size() {
    engine_index 0.4.1 >"$rv/releases.json"
    ios_size=$(wc -c <"$rv/releases.json" | tr -d ' ')
    head -c $(($1 - ios_size)) /dev/zero | tr '\0' ' ' >>"$rv/releases.json"
}
index_of_size 4194305
refuses_index '  and an index one byte past the 4 MiB bound' 'it is larger than 4 MiB'
index_of_size 4194304
same '  and one of exactly 4 MiB is read' "0|tag=v0.4.1 sha256=$ei_sha" \
    "$(resolve_version latest "$rv/corpus" | cut -d'|' -f1-2)"

# The archive is checked against two digests (#1607): the `.sha256` beside it,
# and the one the index states. In both arms below the `.sha256` is right, so
# the index check alone can refuse the second.
rv_target=x86_64-unknown-linux-gnu
rv_archive="headwater-v0.4.1-$rv_target.tar.gz"
tar -czf "$rv/rel/v0.4.1/$rv_archive" -C "$rv/bin" headwater
(cd "$rv/rel/v0.4.1" && sha256sum "$rv_archive" >"$rv_archive.sha256")
rv_sha=$(cut -d' ' -f1 <"$rv/rel/v0.4.1/$rv_archive.sha256")
# install_engine TAG SHA256 — runs install.sh in a fresh stage and prints
# `<status>|<binary: yes or no>|<on the path: yes or no>|<curl calls>|<output>`.
install_engine() {
    scratch_rm "$rv/stage"
    : >"$rv/path"
    : >"$rv/curl.log"
    ie_out=$(PATH="$rv/stub:$PATH" TAG="$1" SHA256="$2" STAGE="$rv/stage" GITHUB_PATH="$rv/path" \
        sh "$root/integrations/headwater-check/install.sh" 2>&1)
    ie_status=$?
    printf '%s|%s|%s|%s|%s\n' "$ie_status" "$([ -e "$rv/stage/headwater" ] && echo yes || echo no)" \
        "$([ -s "$rv/path" ] && echo yes || echo no)" "$(tr '\n' ' ' <"$rv/curl.log" | sed 's/ $//')" \
        "$(printf '%s' "$ie_out" | tr '\n' ' ')"
}
# through_the_index — resolve `latest`, then install what it wrote, as the two
# steps of the action do.
through_the_index() {
    resolve_version latest "$rv/corpus" >/dev/null
    install_engine "$(sed -n 's/^tag=//p' "$rv/out")" "$(sed -n 's/^sha256=//p' "$rv/out")"
}
rv_base="https://github.com/headwater-ai/headwater/releases/download/v0.4.1/$rv_archive"
engine_index 0.4.1 | sed "s/$ei_sha/$rv_sha/" >"$rv/releases.json"
same 'an archive that matches the digest of its index entry is installed by the two scripts in turn' \
    "0|yes|yes|$rv_base $rv_base.sha256" "$(through_the_index | cut -d'|' -f1-4)"
engine_index 0.4.1 >"$rv/releases.json"
r=$(through_the_index)
same '  and one that does not match it is refused, with a correct .sha256 beside the archive' \
    "1|no|no|$rv_base $rv_base.sha256" "$(printf '%s' "$r" | cut -d'|' -f1-4)"
same '  and the refusal names the index' yes \
    "$(printf '%s' "$r" | grep -q '::error::.*release index' && echo yes || echo no)"
same '  and with no digest from the index the archive is checked as before' '0|yes|yes' \
    "$(install_engine v0.4.1 '' | cut -d'|' -f1-3)"
printf '%s  %s\n' "$ei_sha" "$rv_archive" >"$rv/rel/v0.4.1/$rv_archive.sha256"
same '  and a wrong .sha256 is refused whatever the index states' '1|no|no' \
    "$(install_engine v0.4.1 "$rv_sha" | cut -d'|' -f1-3)"
(cd "$rv/rel/v0.4.1" && sha256sum "$rv_archive" >"$rv_archive.sha256")
# The digest is the one of the x86_64 glibc archive, so on another platform it
# is a refusal and never a check that is skipped.
STUB_OS=Darwin STUB_ARCH=arm64
export STUB_OS STUB_ARCH
r=$(install_engine v0.4.1 "$rv_sha")
same '  and a digest given on another platform is refused before any download' '1|no|no|' \
    "$(printf '%s' "$r" | cut -d'|' -f1-4)"
unset STUB_OS STUB_ARCH STUB_DIR
scratch_rm "$rv"

# Both actions hand the digest from the first script to the second through
# `env:`, and neither hands a token to the step that reads the index.
for pair in "headwater-check|$action" "headwater-upkeep|$upkeep_action"; do
    same "${pair%%|*} gives install.sh the digest and gives the resolve step no token" \
        '["REQUESTED", "ROOT"] ${{ steps.resolve.outputs.sha256 }}' \
        "$(python3 -c 'import json, sys, yaml
steps = {s["name"]: s for s in yaml.safe_load(open(sys.argv[1], encoding="utf-8"))["runs"]["steps"]}
print(json.dumps(sorted(steps["Resolve the release tag"]["env"])),
      steps["Download the release archive and verify its checksum"]["env"].get("SHA256"))' "${pair#*|}")"
done
same 'no script of either action names the GitHub API' '' \
    "$(grep -rl 'api\.github\.com' "$root/integrations/headwater-check" "$root/integrations/headwater-upkeep")"

# Every row of the engine's own range table through the Python reading of
# it, so that reading cannot drift from `release::satisfies` unwatched.
table="$root/engine/crates/resolve/tests/engine-ranges.tsv"
table_rows=0
table_wrong=''
while IFS= read -r line; do
    case "$line" in '' | '#'*) continue ;; esac
    table_rows=$((table_rows + 1))
    t_range=$(printf '%s' "$line" | cut -f1)
    t_version=$(printf '%s' "$line" | cut -f2)
    t_want=$(printf '%s' "$line" | cut -f3)
    t_got=$(python3 "$resolver" --satisfies "$t_range" "$t_version")
    [ "$t_got" = "$t_want" ] || table_wrong="$table_wrong [$t_range] [$t_version]: $t_got, the table says $t_want;"
done <"$table"
same "resolve-latest.py answers every row of engine-ranges.tsv as the engine does ($table_rows rows)" '' "$table_wrong"
same '  and the table it read is not empty' yes "$([ "$table_rows" -ge 20 ] && echo yes || echo no)"

printf '\n# assert-no-inline-expression-in-run.py, against the real file and a reintroduced injection\n'

scratch=$(mktemp -d) || exit 1
scratch_root "$scratch" || exit 1
trap 'scratch_rm "$scratch"' EXIT HUP INT TERM

python3 "$guard" "$action" >"$scratch/guard-real.out" 2>&1
same 'the real, fixed action.yml has no forbidden inline expression' 0 "$?"

python3 "$guard" "$upkeep_action" >"$scratch/guard-upkeep.out" 2>&1
same 'the upkeep action.yml has no forbidden inline expression' 0 "$?"

# The exact injection the review found and #1034 fixed: splice
# `${{ steps.merge.outputs.sarif-path }}` straight into the run: text of
# "Fail the job on a strict verdict of fail" instead of reading it back as
# `$SARIF_PATH` from that step's own `env:` mapping. Reintroduced by string
# substitution on a scratch copy rather than committed anywhere, so this case
# proves the guard catches the defect without the defect ever landing on the
# real file.
python3 - "$action" "$scratch/vulnerable.yml" <<'PY'
import sys
src, dst = sys.argv[1], sys.argv[2]
text = open(src, encoding="utf-8").read()
old = 'Read $SARIF_PATH and this job'
new = 'Read ${{ steps.merge.outputs.sarif-path }} and this job'
if old not in text:
    print(f"the line to corrupt ({old!r}) was not found verbatim in {src}", file=sys.stderr)
    sys.exit(2)
open(dst, "w", encoding="utf-8").write(text.replace(old, new))
PY
if [ $? -ne 0 ]; then
    fail 'the exact fixed line still reads $SARIF_PATH verbatim, so the injection can be reintroduced for this case' \
        'action.yml no longer matches the string this case corrupts — update both together'
else
    python3 "$guard" "$scratch/vulnerable.yml" >"$scratch/guard-vuln.out" 2>&1
    same 'reintroducing the exact injection by hand is caught' 1 "$?"
    same '  and the report names the step and the forbidden expression' 1 \
        "$(grep -c "steps.merge.outputs.sarif-path" "$scratch/guard-vuln.out")"
fi

# A second shape of the same class: `inputs.*` spliced into a run: script
# directly, rather than through `steps.*.outputs.*`. Built from nothing on
# the tree, because no real file here carries this one either.
cat >"$scratch/inputs-injection.yml" <<'YAML'
name: synthetic
description: a synthetic action.yml for this one case alone
inputs:
  root:
    required: false
    default: "."
runs:
  using: composite
  steps:
    - name: splice an input straight into the script
      shell: bash
      run: |
        echo "root is ${{ inputs.root }}"
YAML
python3 "$guard" "$scratch/inputs-injection.yml" >"$scratch/guard-inputs.out" 2>&1
same 'an inputs.* expression spliced into run: is caught the same way' 1 "$?"

# The negative case this guard exists not to break: the same expression,
# read back from env: as a shell variable, is the correct and common shape
# every step in the real file already uses, and it must never be flagged.
cat >"$scratch/env-only.yml" <<'YAML'
name: synthetic
description: a synthetic action.yml for this one case alone
inputs:
  root:
    required: false
    default: "."
runs:
  using: composite
  steps:
    - name: read the same value through env instead
      shell: bash
      env:
        ROOT: ${{ inputs.root }}
      run: |
        echo "root is $ROOT"
YAML
python3 "$guard" "$scratch/env-only.yml" >"$scratch/guard-env.out" 2>&1
same 'the same expression read back from env: is not flagged' 0 "$?"

printf '\n# upkeep-report.py'"'"'s finding filters, fed findings the clean end-to-end corpus never raises\n'

python3 "$root/integrations/headwater-upkeep/fixtures/report-filters.py" >"$scratch/report-filters.out" 2>&1
code=$?
if [ "$code" -eq 0 ]; then
    pass 'a suppressed finding and an old one elsewhere are counted, a new one elsewhere is listed'
else
    fail 'a suppressed finding and an old one elsewhere are counted, a new one elsewhere is listed' \
        "$(grep '^FAIL' "$scratch/report-filters.out" | tr '\n' ' ')"
fi

python3 "$root/integrations/headwater-upkeep/fixtures/line-map.py" >"$scratch/line-map.out" 2>&1
code=$?
if [ "$code" -eq 0 ]; then
    pass 'a base finding is carried through the hunks git writes, names with a space or quotes included'
else
    fail 'a base finding is carried through the hunks git writes, names with a space or quotes included' \
        "$(grep '^FAIL' "$scratch/line-map.out" | tr '\n' ' ')"
fi

python3 "$root/integrations/headwater-upkeep/fixtures/lost-governor.py" >"$scratch/lost-governor.out" 2>&1
code=$?
if [ "$code" -eq 0 ]; then
    pass 'a path whose governor the change deleted is named, a pattern the engine did not expand is unmeasured, and a path route cannot read is not measured'
else
    fail 'a path whose governor the change deleted is named, a pattern the engine did not expand is unmeasured, and a path route cannot read is not measured' \
        "$(grep '^FAIL' "$scratch/lost-governor.out" | tr '\n' ' ')"
fi

# `integrations/dashboard` (#505): the page's own unit tests, which hold
# HW-DR-0080's (corpus_identity, id) key and #505's decisive fixture, and
# read this repository's graph export as the worked example. The export is not
# committed (#1251), so it is computed here from the built engine, the way a
# deploy computes it, and handed to the tests by `HEADWATER_EXPORT`.
. "$root/tools/repo/resolve-engine.sh"
if engine=$(hw_resolve_engine_bin "$root"); then
    "$engine" export --format json --root "$root" >"$scratch/export.json" 2>"$scratch/export.err"
    status=$?
else
    status=127
    hw_resolve_engine_missing_message "$root" >"$scratch/export.err"
fi
if [ "$status" -eq 0 ]; then
    pass 'integrations/dashboard: the built engine exports this repository'
else
    fail 'integrations/dashboard: the built engine exports this repository' "$(tail -n 5 "$scratch/export.err")"
fi
HEADWATER_EXPORT="$scratch/export.json" python3 -m unittest discover -s "$root/integrations/dashboard" -p 'test_*.py' >"$scratch/dashboard.out" 2>&1
status=$?
if [ "$status" -eq 0 ]; then
    pass 'integrations/dashboard: its unit tests pass'
else
    fail 'integrations/dashboard: its unit tests pass' "$(tail -n 20 "$scratch/dashboard.out")"
fi

printf '\n# integrations/site-generator: the guide'"'"'s MkDocs pin, and the temporary directory (#1370)\n'

# `build-site.sh` reads the MkDocs pin from the guide's `pip install` line and
# compares it with the version `$MKDOCS --version` reports. A stub stands in
# for both MkDocs and the engine, so neither case needs a build or a network.
# Each case gets a TMPDIR of its own, which must be empty after the run.
site_fixture="$root/integrations/site-generator/fixtures/build-site.sh"
site_guide="$root/docs/how-to/publish-your-corpus-as-a-site.md"
site_stub="$scratch/site-stub"
printf '#!/bin/sh\necho "mkdocs, version 1.6.1 from /stub (Python 3)"\n' >"$site_stub"
chmod +x "$site_stub"
sed 's/mkdocs==1\.6\.1/mkdocs==9.9.9/' "$site_guide" >"$scratch/site-guide-9.9.9.md"

mkdir "$scratch/site-tmp-a"
TMPDIR="$scratch/site-tmp-a" MKDOCS="sh $site_stub" HEADWATER_BIN="$site_stub" \
    HEADWATER_SITE_GUIDE="$scratch/site-guide-9.9.9.md" \
    sh "$site_fixture" "$scratch/no-such-corpus" >"$scratch/site-a.out" 2>"$scratch/site-a.err"
status=$?
if [ "$status" -ne 0 ] && grep -q '9\.9\.9' "$scratch/site-a.err" && grep -q '1\.6\.1' "$scratch/site-a.err"; then
    pass 'site fixture: a guide pin that differs from the MkDocs it runs fails, and names both versions'
else
    fail 'site fixture: a guide pin that differs from the MkDocs it runs fails, and names both versions' "exit $status; $(tail -n 5 "$scratch/site-a.err")"
fi
same 'site fixture: a failed pin check leaves nothing in TMPDIR' '' "$(ls -A "$scratch/site-tmp-a")"
site_pin_line=$(grep -n 'mkdocs==9\.9\.9' "$scratch/site-guide-9.9.9.md" | head -n 1 | cut -d: -f1)
if [ -n "$site_pin_line" ] && grep -q "guide line $site_pin_line:" "$scratch/site-a.err"; then
    pass 'site fixture: a pin mismatch names the guide line that pins it'
else
    fail 'site fixture: a pin mismatch names the guide line that pins it' "want guide line ${site_pin_line:-?}; $(tail -n 2 "$scratch/site-a.err")"
fi

mkdir "$scratch/site-tmp-b"
TMPDIR="$scratch/site-tmp-b" MKDOCS="sh $site_stub" HEADWATER_BIN="$site_stub" \
    sh "$site_fixture" "$scratch/no-such-corpus" >"$scratch/site-b.out" 2>"$scratch/site-b.err"
status=$?
if [ "$status" -ne 0 ] && grep -q 'no \.headwater/overlay\.yml' "$scratch/site-b.err" && ! grep -q '9\.9\.9' "$scratch/site-b.err"; then
    pass 'site fixture: a matching pin passes the check, and a later failure names the missing overlay'
else
    fail 'site fixture: a matching pin passes the check, and a later failure names the missing overlay' "exit $status; $(tail -n 5 "$scratch/site-b.err")"
fi
same 'site fixture: a failure after the pin check leaves nothing in TMPDIR' '' "$(ls -A "$scratch/site-tmp-b")"

# A guide that pins nothing, and a guide that pins two versions, both fail the
# check before the corpus is read.
sed 's/mkdocs==1\.6\.1/mkdocs/' "$site_guide" >"$scratch/site-guide-none.md"
MKDOCS="sh $site_stub" HEADWATER_BIN="$site_stub" HEADWATER_SITE_GUIDE="$scratch/site-guide-none.md" \
    sh "$site_fixture" "$scratch/no-such-corpus" >"$scratch/site-c.out" 2>"$scratch/site-c.err"
status=$?
if [ "$status" -ne 0 ] && grep -q 'pins mkdocs==<version>' "$scratch/site-c.err"; then
    pass 'site fixture: a guide that pins no MkDocs version fails'
else
    fail 'site fixture: a guide that pins no MkDocs version fails' "exit $status; $(tail -n 5 "$scratch/site-c.err")"
fi
sed 's/^python3 -m pip install mkdocs==1\.6\.1$/&\npython3 -m pip install mkdocs==1.6.2/' "$site_guide" >"$scratch/site-guide-two.md"
MKDOCS="sh $site_stub" HEADWATER_BIN="$site_stub" HEADWATER_SITE_GUIDE="$scratch/site-guide-two.md" \
    sh "$site_fixture" "$scratch/no-such-corpus" >"$scratch/site-d.out" 2>"$scratch/site-d.err"
status=$?
if [ "$status" -ne 0 ] && grep -q 'more than one MkDocs version' "$scratch/site-d.err" && grep -q '1\.6\.2' "$scratch/site-d.err"; then
    pass 'site fixture: a guide that pins two MkDocs versions fails, and names both'
else
    fail 'site fixture: a guide that pins two MkDocs versions fails, and names both' "exit $status; $(tail -n 5 "$scratch/site-d.err")"
fi

# A failure whose log the exit trap removes prints that log first: an MkDocs
# whose `--version` fails, with a line only its log holds.
printf '#!/bin/sh\necho "site-stub-broke-here"\nexit 3\n' >"$scratch/site-stub-broken"
mkdir "$scratch/site-tmp-e"
TMPDIR="$scratch/site-tmp-e" MKDOCS="sh $scratch/site-stub-broken" HEADWATER_BIN="$site_stub" \
    sh "$site_fixture" "$scratch/no-such-corpus" >"$scratch/site-e.out" 2>"$scratch/site-e.err"
status=$?
if [ "$status" -ne 0 ] && grep -q 'site-stub-broke-here' "$scratch/site-e.err"; then
    pass 'site fixture: a failure prints the log it names before the log is removed'
else
    fail 'site fixture: a failure prints the log it names before the log is removed' "exit $status; $(tail -n 5 "$scratch/site-e.err")"
fi
same 'site fixture: a failed MkDocs leaves nothing in TMPDIR' '' "$(ls -A "$scratch/site-tmp-e")"

# A run stopped by a signal removes its temporary directory too: an MkDocs
# that sends TERM to the script that runs it.
for site_signal in TERM INT HUP; do
    printf '#!/bin/sh\nkill -%s "$PPID"\necho "mkdocs, version 1.6.1 from /stub (Python 3)"\n' "$site_signal" >"$scratch/site-stub-$site_signal"
    mkdir "$scratch/site-tmp-f-$site_signal"
    TMPDIR="$scratch/site-tmp-f-$site_signal" MKDOCS="sh $scratch/site-stub-$site_signal" HEADWATER_BIN="$site_stub" \
        sh "$site_fixture" "$scratch/no-such-corpus" >"$scratch/site-f.out" 2>"$scratch/site-f.err"
    status=$?
    if [ "$status" -ne 0 ]; then
        pass "site fixture: SIG$site_signal stops the run with a non-zero status"
    else
        fail "site fixture: SIG$site_signal stops the run with a non-zero status" "exit $status"
    fi
    same "site fixture: a run stopped by $site_signal leaves nothing in TMPDIR" '' "$(ls -A "$scratch/site-tmp-f-$site_signal")"
done

# The comparison is exact: an MkDocs 1.6.10 does not pass a 1.6.1 pin.
printf '#!/bin/sh\necho "mkdocs, version 1.6.10 from /stub (Python 3)"\n' >"$scratch/site-stub-1.6.10"
MKDOCS="sh $scratch/site-stub-1.6.10" HEADWATER_BIN="$site_stub" \
    sh "$site_fixture" "$scratch/no-such-corpus" >"$scratch/site-g.out" 2>"$scratch/site-g.err"
status=$?
if [ "$status" -ne 0 ] && grep -q '1\.6\.10' "$scratch/site-g.err" && ! grep -q 'overlay' "$scratch/site-g.err"; then
    pass 'site fixture: an MkDocs 1.6.10 fails a 1.6.1 pin'
else
    fail 'site fixture: an MkDocs 1.6.10 fails a 1.6.1 pin' "exit $status; $(tail -n 5 "$scratch/site-g.err")"
fi

# One version pinned on two lines is one pin, and the run goes on to the corpus.
sed 's/^python3 -m pip install mkdocs==1\.6\.1$/&\n&/' "$site_guide" >"$scratch/site-guide-same-twice.md"
MKDOCS="sh $site_stub" HEADWATER_BIN="$site_stub" HEADWATER_SITE_GUIDE="$scratch/site-guide-same-twice.md" \
    sh "$site_fixture" "$scratch/no-such-corpus" >"$scratch/site-h.out" 2>"$scratch/site-h.err"
status=$?
if [ "$status" -ne 0 ] && grep -q 'no \.headwater/overlay\.yml' "$scratch/site-h.err"; then
    pass 'site fixture: one version pinned on two lines passes the pin check'
else
    fail 'site fixture: one version pinned on two lines passes the pin check' "exit $status; $(tail -n 5 "$scratch/site-h.err")"
fi

printf '\n%s passed, %s failed\n' "$passed" "$failed"
[ "$failed" -eq 0 ]
