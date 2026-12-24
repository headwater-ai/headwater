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
# It also holds `resolve-latest.py` against the three release shapes that
# matter, with no network reachable and no corpus built: an engine release
# with the asset this action needs, a `taxonomy/…` release (a distinct
# stream, and never a match), and an engine release with no release object
# at all — `v0.1.1`, a real collision this repository's own history carries,
# not a hypothetical one.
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

printf '\n# resolve-latest.py, against the three release shapes that matter\n'

# Shape 1: the ordinary case. Newest first, an engine release with both files.
json1='[
  {"tag_name": "v0.1.2", "assets": [
    {"name": "headwater-v0.1.2-x86_64-unknown-linux-gnu.tar.gz"},
    {"name": "headwater-v0.1.2-x86_64-unknown-linux-gnu.tar.gz.sha256"}
  ]},
  {"tag_name": "v0.1.0", "assets": [
    {"name": "headwater-v0.1.0-x86_64-unknown-linux-gnu.tar.gz"},
    {"name": "headwater-v0.1.0-x86_64-unknown-linux-gnu.tar.gz.sha256"}
  ]}
]'
same 'the newest engine release with both files wins' 'v0.1.2' \
    "$(printf '%s' "$json1" | python3 "$resolver")"

# Shape 2: a taxonomy release, newer by publish order, must not win over the
# engine release beneath it. This is the exact skew this repository's own
# release history carries: `taxonomy/headwater-standard/v4.2.0` published two
# hours before `v0.1.2`.
json2='[
  {"tag_name": "taxonomy/headwater-standard/v4.2.0", "assets": [
    {"name": "headwater-standard-4.2.0.zip"}
  ]},
  {"tag_name": "v0.1.2", "assets": [
    {"name": "headwater-v0.1.2-x86_64-unknown-linux-gnu.tar.gz"},
    {"name": "headwater-v0.1.2-x86_64-unknown-linux-gnu.tar.gz.sha256"}
  ]}
]'
same 'a taxonomy release ahead of it in the list is skipped, never picked' 'v0.1.2' \
    "$(printf '%s' "$json2" | python3 "$resolver")"

# Shape 3: a tag with no release object at all, so it carries no assets —
# `v0.1.1`'s own real shape. Newest by list order, and it must be skipped for
# the newest one that actually carries the archive.
json3='[
  {"tag_name": "v0.1.1", "assets": []},
  {"tag_name": "v0.1.0", "assets": [
    {"name": "headwater-v0.1.0-x86_64-unknown-linux-gnu.tar.gz"},
    {"name": "headwater-v0.1.0-x86_64-unknown-linux-gnu.tar.gz.sha256"}
  ]}
]'
same 'a tag with no asset at all is skipped, never picked' 'v0.1.0' \
    "$(printf '%s' "$json3" | python3 "$resolver")"

# Shape 4: nothing in the v* stream carries the asset. The resolver prints
# nothing and exits 0; the refusal is `resolve-version.sh`'s to write, not
# this script's, and this case holds that the resolver does not invent one.
json4='[
  {"tag_name": "taxonomy/headwater-standard/v4.2.0", "assets": [
    {"name": "headwater-standard-4.2.0.zip"}
  ]}
]'
got=$(printf '%s' "$json4" | python3 "$resolver")
same 'no matching release prints nothing rather than a wrong tag' '' "$got"

# Shape 5 (#1600): a corpus that pins an older release. The corpus states
# `engine: ">=0.4 <0.5"`, so the newest release is the wrong engine, and
# `latest` must answer with the newest release the range admits.
json5='[
  {"tag_name": "v0.6.0", "assets": [
    {"name": "headwater-v0.6.0-x86_64-unknown-linux-gnu.tar.gz"},
    {"name": "headwater-v0.6.0-x86_64-unknown-linux-gnu.tar.gz.sha256"}
  ]},
  {"tag_name": "v0.5.0", "assets": [
    {"name": "headwater-v0.5.0-x86_64-unknown-linux-gnu.tar.gz"},
    {"name": "headwater-v0.5.0-x86_64-unknown-linux-gnu.tar.gz.sha256"}
  ]},
  {"tag_name": "v0.4.1", "assets": [
    {"name": "headwater-v0.4.1-x86_64-unknown-linux-gnu.tar.gz"},
    {"name": "headwater-v0.4.1-x86_64-unknown-linux-gnu.tar.gz.sha256"}
  ]}
]'
same 'a corpus range picks the newest release it admits, not the newest release' 'v0.4.1' \
    "$(printf '%s' "$json5" | python3 "$resolver" --range '>=0.4 <0.5')"
same '  and with no range the newest release still wins' 'v0.6.0' \
    "$(printf '%s' "$json5" | python3 "$resolver")"
same '  and a range no release satisfies prints nothing rather than the newest' '' \
    "$(printf '%s' "$json5" | python3 "$resolver" --range '>=9')"
printf '%s' "$json5" | python3 "$resolver" --range '~0.4' >/dev/null 2>&1
same '  and a range this syntax cannot read exits 2' 2 "$?"
printf '%s' "$json5" | python3 "$resolver" --range '>=0.4 ~0.5' >/dev/null 2>&1
same '  and so does one whose second comparator cannot be read' 2 "$?"

# Shape 6: the tag of a pre-release carries the assets and sits first. It is a
# version that a range can name, and it is skipped by its form, because a
# person installs an engine pre-release by naming its tag (HW-DR-0157).
json6='[
  {"tag_name": "v0.6.0-rc1", "assets": [
    {"name": "headwater-v0.6.0-rc1-x86_64-unknown-linux-gnu.tar.gz"},
    {"name": "headwater-v0.6.0-rc1-x86_64-unknown-linux-gnu.tar.gz.sha256"}
  ]},
  {"tag_name": "v0.4.1", "assets": [
    {"name": "headwater-v0.4.1-x86_64-unknown-linux-gnu.tar.gz"},
    {"name": "headwater-v0.4.1-x86_64-unknown-linux-gnu.tar.gz.sha256"}
  ]}
]'
same '  and a pre-release is never what a range picks' 'v0.4.1' \
    "$(printf '%s' "$json6" | python3 "$resolver" --range '>=0.4')"
same '  and a range that names the pre-release does not pick it either' '' \
    "$(printf '%s' "$json6" | python3 "$resolver" --range '>=0.6.0-rc1')"
same '  and the range does admit it, so the skip is what decides' yes \
    "$(python3 "$resolver" --satisfies '>=0.6.0-rc1' 0.6.0-rc1)"
same '  and a tag with build metadata is skipped in the same way' 'v0.4.1' \
    "$(printf '%s' "$json6" | sed 's/-rc1/+b1/g' | python3 "$resolver" --range '>=0.4')"

# Shape 7 (#1756): the list order is not the version order. A patch release of
# an older line, published after a newer line, sits first. The answer is the
# highest version that qualifies, wherever it sits in the list.
json7='[
  {"tag_name": "v0.4.2", "assets": [
    {"name": "headwater-v0.4.2-x86_64-unknown-linux-gnu.tar.gz"},
    {"name": "headwater-v0.4.2-x86_64-unknown-linux-gnu.tar.gz.sha256"}
  ]},
  {"tag_name": "v0.5.0", "assets": [
    {"name": "headwater-v0.5.0-x86_64-unknown-linux-gnu.tar.gz"},
    {"name": "headwater-v0.5.0-x86_64-unknown-linux-gnu.tar.gz.sha256"}
  ]},
  {"tag_name": "v0.4.1", "assets": [
    {"name": "headwater-v0.4.1-x86_64-unknown-linux-gnu.tar.gz"},
    {"name": "headwater-v0.4.1-x86_64-unknown-linux-gnu.tar.gz.sha256"}
  ]}
]'
same 'a range picks the highest version it admits, not the first in the list' 'v0.5.0' \
    "$(printf '%s' "$json7" | python3 "$resolver" --range '>=0.4')"
same '  and a narrower range picks the highest inside it' 'v0.4.2' \
    "$(printf '%s' "$json7" | python3 "$resolver" --range '>=0.4 <0.5')"
same '  and with no range the highest version wins, not the first' 'v0.5.0' \
    "$(printf '%s' "$json7" | python3 "$resolver")"
json7b='[
  {"tag_name": "v0.6.0-rc1", "assets": [
    {"name": "headwater-v0.6.0-rc1-x86_64-unknown-linux-gnu.tar.gz"},
    {"name": "headwater-v0.6.0-rc1-x86_64-unknown-linux-gnu.tar.gz.sha256"}
  ]},
  {"tag_name": "v0.5.0", "assets": [
    {"name": "headwater-v0.5.0-x86_64-unknown-linux-gnu.tar.gz"},
    {"name": "headwater-v0.5.0-x86_64-unknown-linux-gnu.tar.gz.sha256"}
  ]}
]'
same '  and with no range a pre-release is never the answer' 'v0.5.0' \
    "$(printf '%s' "$json7b" | python3 "$resolver")"
json7c='[
  {"tag_name": "v0.5.1", "assets": []},
  {"tag_name": "v0.5.0", "assets": [
    {"name": "headwater-v0.5.0-x86_64-unknown-linux-gnu.tar.gz"},
    {"name": "headwater-v0.5.0-x86_64-unknown-linux-gnu.tar.gz.sha256"}
  ]}
]'
same '  and the highest version with no archive is passed over' 'v0.5.0' \
    "$(printf '%s' "$json7c" | python3 "$resolver" --range '>=0.5')"
json7e='[
  {"tag_name": "v0.5.1", "assets": [
    {"name": "headwater-v0.5.1-x86_64-unknown-linux-gnu.tar.gz"}
  ]},
  {"tag_name": "v0.5.0", "assets": [
    {"name": "headwater-v0.5.0-x86_64-unknown-linux-gnu.tar.gz"},
    {"name": "headwater-v0.5.0-x86_64-unknown-linux-gnu.tar.gz.sha256"}
  ]}
]'
same '  and the highest version with an archive and no checksum is passed over' 'v0.5.0' \
    "$(printf '%s' "$json7e" | python3 "$resolver")"
json7d='[
  {"tag_name": "v0.4.9", "assets": [
    {"name": "headwater-v0.4.9-x86_64-unknown-linux-gnu.tar.gz"},
    {"name": "headwater-v0.4.9-x86_64-unknown-linux-gnu.tar.gz.sha256"}
  ]},
  {"tag_name": "v0.4.10", "assets": [
    {"name": "headwater-v0.4.10-x86_64-unknown-linux-gnu.tar.gz"},
    {"name": "headwater-v0.4.10-x86_64-unknown-linux-gnu.tar.gz.sha256"}
  ]}
]'
same '  and versions compare by number, not by the text of the tag' 'v0.4.10' \
    "$(printf '%s' "$json7d" | python3 "$resolver")"
json7f='[
  {"tag_name": "v0.9.0", "assets": [
    {"name": "headwater-v0.9.0-x86_64-unknown-linux-gnu.tar.gz"},
    {"name": "headwater-v0.9.0-x86_64-unknown-linux-gnu.tar.gz.sha256"}
  ]},
  {"tag_name": "v1.0.0", "assets": [
    {"name": "headwater-v1.0.0-x86_64-unknown-linux-gnu.tar.gz"},
    {"name": "headwater-v1.0.0-x86_64-unknown-linux-gnu.tar.gz.sha256"}
  ]}
]'
same '  and the major part of a version outranks the minor part' 'v1.0.0' \
    "$(printf '%s' "$json7f" | python3 "$resolver")"

# The same choice through resolve-version.sh, the script both actions run: a
# stub `curl` on PATH serves shape 5 as the release list, and a scratch
# corpus states the range in the line an adopter writes.
rv=$(mktemp -d) || exit 1
trap 'rm -rf "$rv"' EXIT
trap 'exit 130' INT
trap 'exit 143' TERM
mkdir -p "$rv/stub" "$rv/corpus/.headwater" "$rv/bare"
printf '%s' "$json5" >"$rv/releases.json"
printf '#!/bin/sh\necho "$*" >>"%s/curl.log"\ncat "%s/releases.json"\n' "$rv" "$rv" >"$rv/stub/curl"
chmod +x "$rv/stub/curl"
# resolve_version REQUESTED ROOT — prints `<status>|<GITHUB_OUTPUT>|<stderr>`.
resolve_version() {
    : >"$rv/out"
    rv_err=$(PATH="$rv/stub:$PATH" REQUESTED="$1" ROOT="$2" GITHUB_OUTPUT="$rv/out" GH_TOKEN='' \
        sh "$root/integrations/headwater-check/resolve-version.sh" 2>&1 >/dev/null)
    rv_status=$?
    printf '%s|%s|%s\n' "$rv_status" "$(tr '\n' ' ' <"$rv/out" | sed 's/ $//')" "$(printf '%s' "$rv_err" | tr '\n' ' ')"
}
printf 'version: 1\nengine: ">=0.4 <0.5"\n' >"$rv/corpus/.headwater/taxonomy.yml"
same 'resolve-version.sh resolves latest to the release the corpus range admits' '0|tag=v0.4.1' \
    "$(resolve_version latest "$rv/corpus" | cut -d'|' -f1-2)"
same '  and it asks GitHub for 100 releases a page' yes \
    "$(grep -q 'releases?per_page=100' "$rv/curl.log" && echo yes || echo no)"
same '  and a tag named in version is installed as named' '0|tag=v0.6.0' \
    "$(resolve_version v0.6.0 "$rv/corpus" | cut -d'|' -f1-2)"
printf "engine: '>=0.5 <0.6'  # the release line this corpus was written for\n" >"$rv/corpus/.headwater/taxonomy.yml"
same '  and a single-quoted range with a comment after it is read' '0|tag=v0.5.0' \
    "$(resolve_version latest "$rv/corpus" | cut -d'|' -f1-2)"
printf 'engine: <0.5\n' >"$rv/corpus/.headwater/taxonomy.yml"
same '  and so is an unquoted one' '0|tag=v0.4.1' \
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
same '  and a range behind a byte order mark resolves as it does without one' '0|tag=v0.4.1' \
    "$(resolve_version latest "$rv/corpus" | cut -d'|' -f1-2)"
printf 'version: 1\n\357\273\277engine: ">=0.4 <0.5"\n' >"$rv/corpus/.headwater/taxonomy.yml"
same '  and a mark on a later line hides the key there, as it does in the engine' '0|tag=v0.6.0' \
    "$(resolve_version latest "$rv/corpus" | cut -d'|' -f1-2)"
printf 'engine: "~0.4"\n' >"$rv/corpus/.headwater/taxonomy.yml"
r=$(resolve_version latest "$rv/corpus")
same '  and a range this syntax cannot read fails and says so' '1|' "$(printf '%s' "$r" | cut -d'|' -f1-2)"
same '  and that refusal names the range' yes \
    "$(printf '%s' "$r" | grep -q '::error::the engine range "~0.4" .*cannot be read' && echo yes || echo no)"
same '  and a corpus with no taxonomy file gets the newest release, as before' '0|tag=v0.6.0' \
    "$(resolve_version latest "$rv/bare" | cut -d'|' -f1-2)"
printf 'version: 1\n  engine: ">=0.4 <0.5"\n' >"$rv/corpus/.headwater/taxonomy.yml"
same '  and an engine key that is not at the top level states no range' '0|tag=v0.6.0' \
    "$(resolve_version latest "$rv/corpus" | cut -d'|' -f1-2)"
rm -rf "$rv"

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
trap 'rm -rf "$scratch"' EXIT HUP INT TERM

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
