#!/bin/sh
# What holds `docs/process/how-to/cut-a-release.md`, the guide to cutting a release.
#
# Run it from anywhere:
#     sh tools/repo/release-guide-fixtures.sh
#
# It needs `python3` and `PyYAML` (`python3 -c 'import yaml'`), which the
# `headwater` job of `.github/workflows/ci.yml` installs before this step, as
# it does for `tools/repo/integrations-fixtures.sh`. Without them this suite is
# red, never skipped.
#
# # WHY THIS GUIDE NEEDS A SUITE
#
# A release is cut rarely, so the page that says how is read rarely, and a
# page nobody reads between two releases goes stale with no exit status
# moving. The release sequence lived in the head of whoever cut the last one
# until #982, and the part of that head most likely to be wrong next time is
# which workflow a tag starts. A tag pattern is a string in a workflow file,
# the guide is prose, and nothing else compares the two.
#
# `headwater check` reads the guide's language and its links. It does not read
# a code span as a claim about a file under `.github/workflows/`, and it never
# opens a workflow. So this suite holds the one part of the guide that is a
# copy of another file: the table of release workflows and the trigger each
# one fires on.
#
# # THE TWO POPULATIONS, IN BOTH DIRECTIONS
#
# The tree side is every `(workflow, trigger)` pair a release can start, over
# every `.yml` and `.yaml` file in `.github/workflows/`, because Actions runs
# both extensions:
#
#   - each tag pattern under `on: push: tags:`,
#   - `release` for a workflow that a `release` event starts, and
#   - `workflow_dispatch` for each workflow that a person alone can start,
#     which is a workflow whose `on:` names no other event. That is how
#     `yank-crates.yml` enters the population without being named here.
#
# The guide side is every row of a Markdown table in the guide whose first
# cell is a code span naming `.github/workflows/<name>`, paired with each
# code span in its second cell.
#
# The two sets must be equal. A fourth release workflow added without a guide
# row is red, and a tag pattern changed in a workflow and not in the guide is
# red in both directions at once. Independently, every workflow the guide
# names in a code span anywhere, as a full path or as a bare file name ending
# `.yml` or `.yaml`, must be a file in `.github/workflows/`, so a renamed
# workflow is red by its old name.
#
# # WHY A YAML PARSER AND NOT A LINE WALK
#
# The first cut of this suite walked `on:` line by line, and a verifier left it
# green with a new tag workflow in each of five shapes it did not read: a
# `.yaml` extension, four-space indentation, a flow mapping, a single-quoted
# `'on'` key, and a `release` event. Each is a workflow GitHub runs. A parser
# reads all of them the same way, so the tree side is `yaml.safe_load`. PyYAML
# reads the bare key `on` as the boolean true (YAML 1.1), and both keys are
# accepted. A workflow file that does not parse, or that has no `on`, is a
# finding rather than an empty set, so a new workflow can never drop out of
# the population in silence.
#
# # THE REASONS, AND WHERE A WORKFLOW POINTS AT THEM
#
# The reasons the release process is the way it is live in records under
# `docs/decisions/` and `docs/process/decisions/` (#1006), and the guide and
# the header comment of each release workflow cite them rather than restate
# them. The last group below holds the header side, in both directions: each
# identifier the header of `release.yml`, `release-taxonomy.yml` or
# `publish-crates.yml` cites is exactly one record that governs that
# workflow, and each record that governs one of them is cited in its header.
# The reasons for `ci.yml` moved into records the same way (#1007), so its
# header is held by the same judge, though it is not a release workflow.
# So a reason moved back into a comment with no record, or a record that no
# header points at, is red. The `governs` edge is what makes a record suspect
# when its workflow changes, and `headwater check` reads that half.
#
# # WHAT IS NOT HELD
#
# Whether a record states the same reason as the comment it replaced is prose,
# and no suite reads it.
#
# The steps of the guide, the asset names and the order of the steps are
# prose. The asset names are held against `release.yml` by group 7 of
# `tools/repo/readme-fixtures.sh`, and the guide cites that group rather than
# copying the names a third time. A missing guide is red, never skipped.
#
# One step is held here: the search in step 9. The last group below takes it
# out of the guide and runs it over the seven install files, and it must find
# each line that names the release that README.md checks out (#1315). Which
# of the lines it finds a person must change is still prose.

set -u

root=$(cd "$(dirname "$0")/../.." && pwd)
guide_rel=docs/process/how-to/cut-a-release.md

. "$root/tools/repo/scratch.sh"
scratch=$(mktemp -d "${TMPDIR:-/tmp}/release-guide-fixtures.XXXXXXXX") || exit 1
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

# ---------------------------------------------------------------------------
# tree_pairs ROOT — prints `<basename> <trigger>` for every release trigger of
# every workflow under ROOT, and `unreadable <basename>: <why>` for a workflow
# this cannot read.
# ---------------------------------------------------------------------------
tree_pairs_py='
import glob, os, sys
try:
    import yaml
except ImportError:
    print("unreadable (all): PyYAML is not installed, so no workflow can be read")
    sys.exit(0)

def as_list(v):
    if v is None:
        return []
    if isinstance(v, (list, tuple)):
        return list(v)
    return [v]

out = []
d = os.path.join(sys.argv[1], ".github", "workflows")
files = sorted(glob.glob(os.path.join(d, "*.yml")) + glob.glob(os.path.join(d, "*.yaml")))
for path in files:
    name = os.path.basename(path)
    try:
        with open(path, encoding="utf-8") as f:
            doc = yaml.safe_load(f)
    except Exception as e:
        out.append("unreadable %s: %s" % (name, str(e).splitlines()[0]))
        continue
    if not isinstance(doc, dict):
        out.append("unreadable %s: the file is not a mapping" % name)
        continue
    on = doc.get("on", doc.get(True))
    if on is None:
        out.append("unreadable %s: the file declares no on:" % name)
        continue
    if isinstance(on, dict):
        events = on
    else:
        events = {e: None for e in as_list(on)}
    push = events.get("push")
    if isinstance(push, dict):
        for tag in as_list(push.get("tags")):
            out.append("%s %s" % (name, tag))
    if "release" in events:
        out.append("%s release" % name)
    if set(events) == {"workflow_dispatch"}:
        out.append("%s workflow_dispatch" % name)
for line in sorted(set(out)):
    print(line)
'

tree_pairs() {
    python3 -c "$tree_pairs_py" "$1" | LC_ALL=C sort -u
}

# guide_pairs GUIDE — every `(workflow, trigger)` row of the guide's tables.
guide_pairs() {
    awk '
        /^[ \t]*\|/ {
            n = split($0, cell, /\|/)
            # cell[1] is empty: the text before the leading pipe.
            if (n < 3) next
            if (!match(cell[2], /`\.github\/workflows\/[^`]+\.ya?ml`/)) next
            wf = substr(cell[2], RSTART + 1, RLENGTH - 2)
            sub(/^.*\//, "", wf)
            rest = cell[3]
            while (match(rest, /`[^`]+`/)) {
                print wf " " substr(rest, RSTART + 1, RLENGTH - 2)
                rest = substr(rest, RSTART + RLENGTH)
            }
        }
    ' "$1" | LC_ALL=C sort -u
}

# guide_names GUIDE — the file name of every workflow the guide names in a
# code span: a full `.github/workflows/` path, or a bare file name with no
# directory that ends `.yml` or `.yaml`.
guide_names() {
    {
        grep -o '`\.github/workflows/[^`/]*\.ya\{0,1\}ml`' "$1" | sed 's|.*/||'
        grep -o '`[A-Za-z0-9_.-]*\.ya\{0,1\}ml`' "$1"
    } | tr -d '`' | LC_ALL=C sort -u
}

# ---------------------------------------------------------------------------
# judge ROOT — prints one line per finding, and nothing for a guide that holds.
# ---------------------------------------------------------------------------
judge() {
    r=$1
    g=$r/$guide_rel
    if [ ! -f "$g" ]; then
        echo "no guide at $guide_rel"
        return
    fi
    for n in $(guide_names "$g"); do
        [ -f "$r/.github/workflows/$n" ] ||
            echo "the guide names $n and .github/workflows/ has no such file"
    done
    tree_pairs "$r" >"$scratch/judge.all"
    grep '^unreadable ' "$scratch/judge.all"
    grep -v '^unreadable ' "$scratch/judge.all" >"$scratch/judge.tree"
    guide_pairs "$g" >"$scratch/judge.guide"
    LC_ALL=C comm -23 "$scratch/judge.tree" "$scratch/judge.guide" |
        while read -r wf tr; do
            echo "$wf fires on \`$tr\` and the guide has no row for it"
        done
    LC_ALL=C comm -13 "$scratch/judge.tree" "$scratch/judge.guide" |
        while read -r wf tr; do
            echo "the guide says $wf fires on \`$tr\` and the workflow does not"
        done
}

# ---------------------------------------------------------------------------
# cites ROOT — the header of each cited workflow and the records that
# govern it are one set. Prints one line per finding, and nothing for a tree
# that holds.
#
# The header is the comment block at the top of the file, before the first
# line that is not a comment. Every `HW-DR-NNNN` and `HW-PD-NNNN` in it must be
# the `id:` of exactly one record under `docs/decisions/` or
# `docs/process/decisions/`, and that record's `relations.governs` must name
# the workflow. In the other direction, every record on those two shelves
# whose `governs` names the workflow must be cited in its header. A header
# that cites nothing is a finding. A record cited in a step comment and not in
# the header is not read here: a step may cite a record about one line.
# ---------------------------------------------------------------------------
cited_workflows="release.yml release-taxonomy.yml publish-crates.yml ci.yml deploy-site.yml"

cites_py='
import fnmatch, glob, os, posixpath, re, sys
try:
    import yaml
except ImportError:
    print("PyYAML is not installed, so no record can be read")
    sys.exit(0)

root = sys.argv[1]
workflows = sys.argv[2].split()
ident = re.compile(r"\bHW-(?:DR|PD)-[0-9]{4}\b")

def as_list(v):
    if v is None:
        return []
    if isinstance(v, list):
        return v
    return [v]

# A `governs` value is one entry or a list of entries. An entry is a pattern,
# a list of patterns, or a map whose `to` is either. The engine reads each
# shape as an edge, so each shape is read here.
def governs_targets(rel):
    out = []
    governs = rel.get("governs") if isinstance(rel, dict) else None
    for entry in as_list(governs):
        if isinstance(entry, dict):
            entry = entry.get("to")
        for p in as_list(entry):
            if isinstance(p, str):
                # The engine reads `./x` and `x` as one path, so the judge does too.
                out.append(posixpath.normpath(p))
    return out

records = {}
for shelf in ("docs/decisions", "docs/process/decisions"):
    for path in sorted(glob.glob(os.path.join(root, shelf, "*.md"))):
        with open(path, encoding="utf-8") as f:
            text = f.read()
        if not text.startswith("---\n"):
            continue
        end = text.find("\n---", 4)
        try:
            front = yaml.safe_load(text[4:end]) or {}
        except Exception:
            continue
        rid = front.get("id")
        if not isinstance(rid, str):
            continue
        rel = os.path.relpath(path, root)
        records.setdefault(rid, []).append((rel, governs_targets(front.get("relations"))))

out = []
for wf in workflows:
    wf_path = ".github/workflows/" + wf
    full = os.path.join(root, wf_path)
    if not os.path.isfile(full):
        out.append("%s is not in the tree" % wf)
        continue
    header = []
    with open(full, encoding="utf-8") as f:
        for line in f:
            if not line.lstrip().startswith("#") and line.strip():
                break
            header.append(line)
    cited = sorted(set(ident.findall("".join(header))))
    if not cited:
        out.append("the header of %s cites no record" % wf)
    for rid in cited:
        found = records.get(rid, [])
        if len(found) != 1:
            out.append("the header of %s cites %s and %d records carry that id" % (wf, rid, len(found)))
            continue
        rel, targets = found[0]
        if not any(fnmatch.fnmatchcase(wf_path, t) for t in targets):
            out.append("the header of %s cites %s and %s does not govern it" % (wf, rid, rel))
    for rid in sorted(records):
        for rel, targets in records[rid]:
            if rid not in cited and any(fnmatch.fnmatchcase(wf_path, t) for t in targets):
                out.append("%s governs %s and its header does not cite %s" % (rel, wf, rid))
for line in out:
    print(line)
'

cites() {
    python3 -c "$cites_py" "$1" "$cited_workflows"
}

# copy_tree DEST — the inputs of both judges, copied under DEST.
copy_tree() {
    mkdir -p "$1/.github/workflows" "$1/docs/process/how-to" "$1/docs/decisions" "$1/docs/process/decisions"
    for wf in "$root"/.github/workflows/*.yml "$root"/.github/workflows/*.yaml; do
        [ -f "$wf" ] && cp "$wf" "$1/.github/workflows/"
    done
    if [ -f "$root/$guide_rel" ]; then
        cp "$root/$guide_rel" "$1/$guide_rel"
    fi
    cp "$root"/docs/decisions/*.md "$1/docs/decisions/"
    cp "$root"/docs/process/decisions/*.md "$1/docs/process/decisions/"
}

# arm NAME DIR FILE — moves `$scratch/arm.in` to DIR/.github/workflows/FILE
# in a fresh copy of the tree, and requires the judge to report exactly one
# finding: that FILE fires on `v*` and the guide has no row for it. The input
# is a file and not standard input, because a function at the end of a pipe
# runs in a subshell and its pass and fail counts would be lost.
arm() {
    copy_tree "$2"
    mv "$scratch/arm.in" "$2/.github/workflows/$3"
    same "$1" "$3 fires on \`v*\` and the guide has no row for it" \
        "$(judge "$2" | tr '\n' '|' | sed 's/|$//')"
}

# ---------------------------------------------------------------------------
echo "the release workflows on disk"

if python3 -c 'import yaml' 2>/dev/null; then
    pass "python3 reads YAML"
else
    fail "python3 reads YAML" "install PyYAML: every case below reads the workflows with it"
fi

tree_pairs "$root" >"$scratch/real.all"
grep -v '^unreadable ' "$scratch/real.all" >"$scratch/real.tree"
same "every workflow on disk reads" "" \
    "$(grep '^unreadable ' "$scratch/real.all" | tr '\n' '|' | sed 's/|$//')"
n_tree=$(wc -l <"$scratch/real.tree" | tr -d ' ')
if [ "$n_tree" -ge 4 ]; then
    pass "the tree side is not implausibly small ($n_tree release triggers)"
else
    fail "the tree side is not implausibly small" \
        "read $n_tree release triggers; on 2026-09-27 there were 4, so the walk of \`on:\` has stopped matching"
fi
same "  release.yml fires on v*" "release.yml v*" \
    "$(grep '^release.yml ' "$scratch/real.tree")"
same "  release-taxonomy.yml fires on its own namespace" \
    "release-taxonomy.yml taxonomy/headwater-standard/v*" \
    "$(grep '^release-taxonomy.yml ' "$scratch/real.tree")"
same "  yank-crates.yml is started by a person alone" \
    "yank-crates.yml workflow_dispatch" \
    "$(grep '^yank-crates.yml ' "$scratch/real.tree")"
same "  ci.yml, which fires on every push, is not a release workflow" "" \
    "$(grep '^ci.yml ' "$scratch/real.tree")"

echo
echo "the guide and the workflows are one set"

same "the guide in this tree holds against its workflows" "" \
    "$(judge "$root" | tr '\n' '|' | sed 's/|$//')"

echo
echo "the judge refuses what it claims to refuse"

# a. A missing guide is red, never skipped.
mkdir -p "$scratch/a/.github/workflows"
cp "$root"/.github/workflows/*.yml "$scratch/a/.github/workflows/"
same "a tree with no guide is red" "no guide at $guide_rel" "$(judge "$scratch/a")"

if [ -f "$root/$guide_rel" ]; then
    # b. A renamed workflow is red by its old name.
    copy_tree "$scratch/b"
    mv "$scratch/b/.github/workflows/publish-crates.yml" \
        "$scratch/b/.github/workflows/publish-to-crates.yml"
    out=$(judge "$scratch/b")
    case "$out" in
        *"the guide names publish-crates.yml and .github/workflows/ has no such file"*)
            pass "a renamed publish-crates.yml is red and named" ;;
        *) fail "a renamed publish-crates.yml is red and named" "got \`$out\`" ;;
    esac
    case "$out" in
        *"publish-to-crates.yml fires on \`v*\` and the guide has no row for it"*)
            pass "  and the new name is red in the other direction" ;;
        *) fail "  and the new name is red in the other direction" "got \`$out\`" ;;
    esac

    # c. A new v* workflow, in each shape GitHub runs.
    printf '%s\n' 'name: Extra' 'on:' '  push:' '    tags:' "      - 'v*'" 'jobs: {}' >"$scratch/arm.in"
    arm "a v* workflow the guide does not name is red" "$scratch/c1" extra-release.yml
    printf '%s\n' 'on:' '  push:' "    tags: ['v*']" '  workflow_dispatch:' 'jobs: {}' >"$scratch/arm.in"
    arm "  and written with an inline tag list" "$scratch/c2" inline.yml
    printf '%s\n' 'on:' '  push:' '    tags:' "      - 'v*'" 'jobs: {}' >"$scratch/arm.in"
    arm "  and with a .yaml extension" "$scratch/c3" extra-release.yaml
    printf '%s\n' 'on:' '    push:' '        tags:' "            - 'v*'" 'jobs: {}' >"$scratch/arm.in"
    arm "  and with four-space indentation" "$scratch/c4" four.yml
    printf '%s\n' "on: {push: {tags: ['v*']}}" 'jobs: {}' >"$scratch/arm.in"
    arm "  and as a flow mapping" "$scratch/c5" flow.yml
    printf '%s\n' "'on':" '  push:' '    tags:' "      - 'v*'" 'jobs: {}' >"$scratch/arm.in"
    arm "  and under a single-quoted on key" "$scratch/c6" quoted.yml

    # c7. A workflow a release event starts.
    copy_tree "$scratch/c7"
    printf '%s\n' 'on:' '  release:' '    types: [published]' 'jobs: {}' \
        >"$scratch/c7/.github/workflows/on-release.yml"
    same "a workflow a release event starts is red" \
        "on-release.yml fires on \`release\` and the guide has no row for it" \
        "$(judge "$scratch/c7")"

    # c8. A workflow that does not parse is a finding, not an empty set.
    copy_tree "$scratch/c8"
    printf '%s\n' 'on:' '  push:' '    tags: [v*' 'jobs: {}' \
        >"$scratch/c8/.github/workflows/broken.yml"
    out=$(judge "$scratch/c8")
    case "$out" in
        "unreadable broken.yml: "*) pass "a workflow that does not parse is red and named" ;;
        *) fail "a workflow that does not parse is red and named" "got \`$out\`" ;;
    esac

    # d. A tag pattern changed in one workflow.
    copy_tree "$scratch/d"
    sed "s|'taxonomy/headwater-standard/v\*'|'taxonomy/standard/v*'|" \
        "$root/.github/workflows/release-taxonomy.yml" \
        >"$scratch/d/.github/workflows/release-taxonomy.yml"
    same "a tag pattern changed in a workflow is red in both directions" \
        "release-taxonomy.yml fires on \`taxonomy/standard/v*\` and the guide has no row for it|the guide says release-taxonomy.yml fires on \`taxonomy/headwater-standard/v*\` and the workflow does not" \
        "$(judge "$scratch/d" | tr '\n' '|' | sed 's/|$//')"

    # e. A dispatch-only workflow gains a push trigger.
    copy_tree "$scratch/e"
    sed 's/^on:$/on:\n  push:\n    branches: [main]/' \
        "$root/.github/workflows/yank-crates.yml" \
        >"$scratch/e/.github/workflows/yank-crates.yml"
    same "a yank workflow that a push can start no longer matches the guide" \
        "the guide says yank-crates.yml fires on \`workflow_dispatch\` and the workflow does not" \
        "$(judge "$scratch/e")"

    # f. A bare workflow name in the prose that names no file.
    copy_tree "$scratch/f"
    printf '\n%s\n' 'Run `publish-crate.yml` again.' >>"$scratch/f/$guide_rel"
    same "a bare workflow name in the prose that names no file is red" \
        "the guide names publish-crate.yml and .github/workflows/ has no such file" \
        "$(judge "$scratch/f")"
else
    fail "the arms over a copy of the guide" "no guide at $guide_rel, so none of them can run"
fi

echo
echo "each cited workflow header cites the records that govern it"

same "the headers in this tree and the records that govern them are one set" "" \
    "$(cites "$root" | tr '\n' '|' | sed 's/|$//')"
for wf in $cited_workflows; do
    n=$(sed -n '/^[^#]/q;p' "$root/.github/workflows/$wf" | grep -oE 'HW-(DR|PD)-[0-9]{4}' | LC_ALL=C sort -u | wc -l | tr -d ' ')
    if [ "$n" -ge 1 ]; then
        pass "  the header of $wf cites $n records"
    else
        fail "  the header of $wf cites a record" "it cites none, so its reasons live only in the comment"
    fi
done

echo
echo "the citation judge refuses what it claims to refuse"

# contains NAME NEEDLE HAYSTACK
contains() {
    case "$3" in
        *"$2"*) pass "$1" ;;
        *) fail "$1" "expected a line \`$2\`, got \`$3\`" ;;
    esac
}

# g1. A header that cites an identifier no record carries.
copy_tree "$scratch/g1"
sed '1a\
# HW-PD-9999 is cited here and no record carries it.' \
    "$root/.github/workflows/release.yml" >"$scratch/g1/.github/workflows/release.yml"
contains "a header that cites HW-PD-9999 is red" \
    "the header of release.yml cites HW-PD-9999 and 0 records carry that id" "$(cites "$scratch/g1")"

# g2. A header that cites a record that does not govern the workflow.
copy_tree "$scratch/g2"
sed '1a\
# HW-DR-0028 is cited here and governs only the overlay.' \
    "$root/.github/workflows/release-taxonomy.yml" >"$scratch/g2/.github/workflows/release-taxonomy.yml"
contains "a header that cites a record that governs something else is red" \
    "the header of release-taxonomy.yml cites HW-DR-0028 and docs/decisions/0028-q28-whether-an-evaluation-is-governed-prose.md does not govern it" \
    "$(cites "$scratch/g2")"

# g3. A record that governs release.yml and that the header does not cite.
copy_tree "$scratch/g3"
printf '%s\n' '---' 'id: HW-DR-9998' 'relations:' '  governs:' '    - .github/workflows/release.yml' '---' '' '# A reason nobody cites' \
    >"$scratch/g3/docs/decisions/9998-a-reason-nobody-cites.md"
contains "a record that governs release.yml and is not cited there is red" \
    "docs/decisions/9998-a-reason-nobody-cites.md governs release.yml and its header does not cite HW-DR-9998" \
    "$(cites "$scratch/g3")"

# g3b. The same record, with `governs` written as one string rather than a list.
copy_tree "$scratch/g3b"
printf '%s\n' '---' 'id: HW-DR-9998' 'relations:' '  governs: .github/workflows/release.yml' '---' '' '# A reason nobody cites' \
    >"$scratch/g3b/docs/decisions/9998-a-reason-nobody-cites.md"
contains "  and with \`governs\` written as one string" \
    "docs/decisions/9998-a-reason-nobody-cites.md governs release.yml and its header does not cite HW-DR-9998" \
    "$(cites "$scratch/g3b")"

# g3c. The same record, with `governs` written as one map.
copy_tree "$scratch/g3c"
printf '%s\n' '---' 'id: HW-DR-9998' 'relations:' '  governs:' '    to: .github/workflows/release.yml' '---' '' '# A reason nobody cites' \
    >"$scratch/g3c/docs/decisions/9998-a-reason-nobody-cites.md"
contains "  and with \`governs\` written as one map" \
    "docs/decisions/9998-a-reason-nobody-cites.md governs release.yml and its header does not cite HW-DR-9998" \
    "$(cites "$scratch/g3c")"

# g4. A workflow with every citation removed from its comments.
copy_tree "$scratch/g4"
sed -E 's/HW-(DR|PD)-[0-9]{4}//g' "$root/.github/workflows/publish-crates.yml" \
    >"$scratch/g4/.github/workflows/publish-crates.yml"
out=$(cites "$scratch/g4")
contains "a workflow with its citations removed is red" \
    "the header of publish-crates.yml cites no record" "$out"
contains "  and each record that governs it is named" \
    "governs publish-crates.yml and its header does not cite" "$out"

# g5. ci.yml with every citation removed, so a reason moved back into its
# comment and out of a record is red (#1007).
copy_tree "$scratch/g5"
sed -E 's/HW-(DR|PD)-[0-9]{4}//g' "$root/.github/workflows/ci.yml" \
    >"$scratch/g5/.github/workflows/ci.yml"
out=$(cites "$scratch/g5")
contains "ci.yml with its citations removed is red" \
    "the header of ci.yml cites no record" "$out"
contains "  and each record that governs it is named" \
    "governs ci.yml and its header does not cite" "$out"

# g6. A record that governs `./.github/workflows/ci.yml` and that the header
# does not cite. The engine reads `./` as the same path, so the judge must too.
copy_tree "$scratch/g6"
printf '%s\n' '---' 'id: HW-PD-9997' 'relations:' '  governs:' '    - to: ./.github/workflows/ci.yml' '---' '' '# A reason nobody cites' \
    >"$scratch/g6/docs/process/decisions/9997-a-reason-nobody-cites.md"
contains "a record that governs ./.github/workflows/ci.yml and is not cited there is red" \
    "docs/process/decisions/9997-a-reason-nobody-cites.md governs ci.yml and its header does not cite HW-PD-9997" \
    "$(cites "$scratch/g6")"

# ---------------------------------------------------------------------------
# deploys ROOT — the site is deployed by one job, and a release runs it after
# the release exists (#1316). Prints one line per finding, and nothing for a
# tree that holds.
#
# `tools/site/fetch-apt.sh` copies the APT repository out of
# `releases/latest`, so a deploy that runs before the release exists serves
# the previous version. The push to `main` that bumps the version deploys
# before the tag's `release.yml` has created the release, and v0.4.1 served a
# 404 under `apt/` until the next push. So `release.yml` calls the deploy
# after `publish`. It is not an `on: release` workflow, because `publish`
# creates the release with `GITHUB_TOKEN`, and GitHub starts no workflow from
# an event that token caused.
#
# What is held, each in one line:
#
#   - `deploy-site.yml` is started by `workflow_call` alone, and it is the one
#     workflow whose steps run `tools/site/deploy-site.sh` or `wrangler
#     deploy`, so its callers share one job and one concurrency group
#     (HW-DR-0097's one deploy job).
#   - `ci.yml` has a job that calls it.
#   - `release.yml` has a job that calls it, that `needs` `publish`, that
#     passes `ref: main`, and that carries no `if:`. Inside a called workflow
#     `github.ref` is the caller's tag, so without `ref: main` the site rolls
#     back to the tagged tree. With no `if:`, a skipped or failed `publish`
#     skips the deploy, and an `if: always()` would deploy on a
#     `publish: false` hand run.
#   - `release-taxonomy.yml` has a job that calls it, held as the job of
#     `release.yml` is: it `needs` `artifact`, which creates the release, it
#     passes `ref: main`, and it carries no `if:`. Without this call the
#     release index of the site lists a taxonomy release only after the next
#     push to `main` (#1607).
#   - The step of `deploy-site.yml` that runs `tools/site/deploy-site.sh`, and
#     the step of `preview-site.yml` that runs `tools/site/preview-site.sh`,
#     each pass `GH_TOKEN: ${{ github.token }}`. The build reads the list of
#     releases with it and stops without it (#1607).
#   - `release.yml` and `release-taxonomy.yml` each have a job that runs
#     `tools/site/release-index.py check` against the live index, for the
#     engine stream and for `headwater/standard`. The job `needs` the job
#     that calls the deploy, carries no `if:`, and checks out with no `ref`,
#     because the commit of an older tag has no such script. The job of
#     `release-taxonomy.yml` reads the digest from an output of `artifact`,
#     which is the value that `publish` printed (#1607). The step of the
#     check carries no `if:` and no `shell:`, and it waits 240 seconds or more
#     for the edge. The `publish` step writes `digest=` to `GITHUB_OUTPUT`,
#     and the job of `release.yml` reads its checksum files from the `path`
#     of a `download-artifact` step of the same job.
#   - `deploy-site.yml` checks out `inputs.ref`, so the `ref: main` a caller
#     passes reaches the checkout, and each caller passes `secrets`, without
#     which the deploy has no Cloudflare token.
#   - A step outside `deploy-site.yml` that uses `cloudflare/wrangler-action`
#     or `cloudflare/pages-action` in any letter case, or runs `wrangler` and
#     `deploy` or `publish` on one line after backslash continuations are
#     joined, is a second deploy path, and no workflow but `ci.yml`,
#     `release.yml` and `release-taxonomy.yml` calls `deploy-site.yml`
#     (#1342, #1607).
#   - `deploy-site.yml` declares a `ref` input whose default is empty, so a
#     push to `main` deploys its own commit, and the `ci.yml` caller passes no
#     `ref` (#1342).
#   - Each caller passes `secrets: inherit` and no other value, because
#     `deploy-site.yml` declares no secrets and a mapping delivers no token
#     (#1342).
#   - The `ci.yml` caller `needs` `engine`, each of the three jobs that hold a
#     step of the advisory check (`build`, `headwater` and `site`) and the
#     `verdict` job that carries its name (HW-PD-0037), and its `if:` is
#     the push term and the `main` term joined by `&&`, with `success()` at
#     most besides, inside one `${{ }}` or none, so no `!`, `||`, status
#     function such as `always()` or always-true string template admits
#     another event (#1342).
#   - The deploy job of `deploy-site.yml` has one constant concurrency group
#     with `cancel-in-progress: false`, a workflow-level concurrency, if any,
#     is held the same way, and no caller has a concurrency of its own,
#     so every call shares one queue (#1342).
#   - No file that describes the APT route says that a build service of
#     Cloudflare deploys it, by any of the names that service goes by (#1339,
#     #1408). HW-DR-0097 moved the deploy into `deploy-site.yml`,
#     and a maintainer who reads the old route looks for a build that does
#     not exist. `apt_route` below reads the five files that describe it,
#     the README among them, because an adopter reads the route there.
# ---------------------------------------------------------------------------
deploys_py='
import glob, os, re, sys
try:
    import yaml
except ImportError:
    print("PyYAML is not installed, so no workflow can be read")
    sys.exit(0)

callee = "./.github/workflows/deploy-site.yml"
# A step deploys when it runs the script, runs wrangler with deploy later on
# the same line (`npx wrangler deploy`, `wrangler pages deploy`, or the older
# `wrangler pages publish`), or uses a Cloudflare action that deploys, in
# any letter case, as GitHub matches an owner (#1342, verify round 2).
runs_deploy = re.compile(r"tools/site/deploy-site\.sh|\bwrangler\b[^\n]*\b(?:deploy|publish)\b")
deploy_actions = ("cloudflare/wrangler-action", "cloudflare/pages-action")

# A backslash continuation is joined first, because the shell runs
# `npx wrangler \` and `pages deploy site` as one command (#1342 verify
# round 1, as for release-taxonomy.yml below).
def is_deploy(step):
    return isinstance(step, dict) and bool(
        runs_deploy.search(re.sub(r"\\\n", " ", str(step.get("run", ""))))
        or str(step.get("uses", "")).lower().startswith(deploy_actions))

def as_list(v):
    if v is None:
        return []
    if isinstance(v, (list, tuple)):
        return list(v)
    return [v]

d = os.path.join(sys.argv[1], ".github", "workflows")
docs = {}
for path in sorted(glob.glob(os.path.join(d, "*.yml")) + glob.glob(os.path.join(d, "*.yaml"))):
    try:
        with open(path, encoding="utf-8") as f:
            docs[os.path.basename(path)] = yaml.safe_load(f)
    except Exception as e:
        print("%s does not parse: %s" % (os.path.basename(path), str(e).splitlines()[0]))

def jobs(name):
    doc = docs.get(name)
    if not isinstance(doc, dict) or not isinstance(doc.get("jobs"), dict):
        return {}
    return {k: v for k, v in doc["jobs"].items() if isinstance(v, dict)}

def callers(name):
    return {k: v for k, v in jobs(name).items() if v.get("uses") == callee}

out = []
if "deploy-site.yml" not in docs:
    out.append("no .github/workflows/deploy-site.yml, so the site has no one deploy job")
else:
    doc = docs["deploy-site.yml"]
    on = doc.get("on", doc.get(True)) if isinstance(doc, dict) else None
    events = set(on) if isinstance(on, dict) else set(as_list(on))
    if events != {"workflow_call"}:
        out.append("deploy-site.yml is started by %s and not by workflow_call alone" % ", ".join(sorted(map(str, events))))
    # The ref input exists, so the ref: main of release.yml is accepted, and
    # it defaults to empty, so a push to main deploys its own commit (#1342).
    wc = on.get("workflow_call") if isinstance(on, dict) else None
    inputs = wc.get("inputs") if isinstance(wc, dict) else None
    ref = inputs.get("ref") if isinstance(inputs, dict) else None
    if not isinstance(ref, dict):
        out.append("deploy-site.yml declares no ref input, so the ref: main that release.yml passes reaches no checkout")
    elif ref.get("default") not in (None, ""):
        out.append("deploy-site.yml defaults ref to %s, so a push to main deploys that ref and not its own commit" % ref["default"])
    # Each deploy job queues in one constant group and cancels nothing, so the
    # ci.yml and release.yml calls share one queue and the last deploy is the
    # newest one (#1342).
    # A string is a group with cancel-in-progress false, as GitHub reads it.
    # A workflow-level concurrency is optional, and when present it is held
    # the same way, because it wraps every deploy (#1342 verify round 1).
    queues = [("job %s" % job, body.get("concurrency")) for job, body in sorted(jobs("deploy-site.yml").items())]
    if isinstance(doc, dict) and doc.get("concurrency") is not None:
        queues.append(("workflow", doc["concurrency"]))
    for where, c in queues:
        group = c.get("group") if isinstance(c, dict) else c
        if c is None:
            out.append("deploy-site.yml %s has no concurrency group, so two deploys can run at once and an older one can finish last" % where)
        elif not isinstance(group, str) or "${{" in group:
            out.append("deploy-site.yml %s has a concurrency group that is not one constant, so the ci.yml and release.yml deploys do not share one queue" % where)
        if isinstance(c, dict) and c.get("cancel-in-progress", False) is not False:
            out.append("deploy-site.yml %s can cancel a deploy in progress, so a release deploy can be cancelled and apt/ serves the previous release" % where)

for name in sorted(docs):
    for job, body in jobs(name).items():
        for step in as_list(body.get("steps")):
            if is_deploy(step) and name != "deploy-site.yml":
                out.append("%s job %s runs the deploy itself, so the site has two deploy paths" % (name, job))
if "deploy-site.yml" in docs and not any(
    is_deploy(s) for b in jobs("deploy-site.yml").values() for s in as_list(b.get("steps"))
):
    out.append("deploy-site.yml runs no step of tools/site/deploy-site.sh")
if "deploy-site.yml" in docs:
    checkouts = [s for b in jobs("deploy-site.yml").values() for s in as_list(b.get("steps"))
                 if isinstance(s, dict) and str(s.get("uses", "")).startswith("actions/checkout@")]
    if not checkouts or any(not isinstance(s.get("with"), dict)
                            or str(s["with"].get("ref", "")).replace(" ", "") != "${{inputs.ref}}"
                            for s in checkouts):
        out.append("deploy-site.yml checks out a tree other than inputs.ref, so a caller cannot name main")

for name in ("ci.yml", "release.yml", "release-taxonomy.yml"):
    for job, body in sorted(callers(name).items()):
        # deploy-site.yml declares no secrets, so only inherit delivers the
        # token; a mapping such as {} passes the key and no token (#1342).
        if "secrets" not in body:
            out.append("%s job %s passes no secrets, so the deploy has no Cloudflare token" % (name, job))
        elif body["secrets"] != "inherit":
            out.append("%s job %s passes secrets other than inherit, so the deploy has no Cloudflare token" % (name, job))
        if "concurrency" in body:
            out.append("%s job %s has a concurrency of its own, so its deploy does not wait in the one deploy-site queue alone" % (name, job))

# Three workflows call the deploy (HW-DR-0097, and #1607 for the third). A
# fourth caller is held by none of the clauses here, so it could deploy any
# ref (#1342 verify round 2).
for name in sorted(docs):
    if name not in ("ci.yml", "release.yml", "release-taxonomy.yml", "deploy-site.yml"):
        for job in sorted(callers(name)):
            out.append("%s job %s calls deploy-site.yml, so a fourth caller deploys a tree that nothing here holds" % (name, job))

if not callers("ci.yml"):
    out.append("ci.yml has no job that calls deploy-site.yml, so a push to main deploys nothing")
# The ci.yml call runs on a push to main alone, after the engine tests and
# every job of the advisory check, and deploys that push (#1342, #2680).
for job, body in sorted(callers("ci.yml").items()):
    needs = set(map(str, as_list(body.get("needs"))))
    missing = [n for n in ("engine", "build", "headwater", "site", "verdict") if n not in needs]
    if missing:
        out.append("ci.yml job %s does not need %s, so it can deploy a commit that failed CI" % (job, " and ".join(missing)))
    # The condition is exactly the two terms joined by &&, in either order. A
    # substring test passed !(push && main), which runs on every other event,
    # so any other term, a !, a || or a status function such as always() is
    # refused (#1342 verify round 1). success() is the default GitHub adds
    # to an if: with no status function, so it may stand as a third term.
    # The ${{ }} wrapper is stripped only when it holds the whole value. Text
    # outside one ${{ }}, or two of them, makes GitHub read the value as a
    # string template, which is always true, so such a value keeps its
    # braces and fails the terms test (#1342 verify round 2).
    cond = re.sub(r"\s+", "", str(body.get("if", "")))
    whole = re.fullmatch(r"\$\{\{(.*)\}\}", cond)
    if whole:
        cond = whole.group(1)
    terms = cond.split("&&")
    if "if" not in body:
        out.append("ci.yml job %s has no if:, so a pull request or a merge group runs the deploy" % job)
    elif set(terms) - {"success()"} != {"github.event_name==\x27push\x27", "github.ref==\x27refs/heads/main\x27"}:
        out.append("ci.yml job %s has an if: other than a push to main, so an event other than that push can run the deploy" % job)
    w = body.get("with")
    if isinstance(w, dict) and w.get("ref") not in (None, ""):
        out.append("ci.yml job %s passes ref: %s, so a push to main deploys that ref and not its own commit" % (job, w["ref"]))

rel = callers("release.yml")
if not rel:
    out.append("release.yml has no job that calls deploy-site.yml, so apt/ serves the previous release until the next push to main")
for job, body in sorted(rel.items()):
    if "publish" not in as_list(body.get("needs")):
        out.append("release.yml job %s does not need publish, so it can deploy before the release exists" % job)
    w = body.get("with")
    if not isinstance(w, dict) or w.get("ref") != "main":
        out.append("release.yml job %s does not pass ref: main, so it deploys the tagged tree" % job)
    if "if" in body:
        out.append("release.yml job %s has an if:, so it can deploy when publish did not run" % job)

# The third caller, held as the second is (#1607). The site build writes the
# release index from the list of releases, so a taxonomy release reaches the
# index only through a deploy that runs after `artifact` created it.
tax = callers("release-taxonomy.yml")
if not tax:
    out.append("release-taxonomy.yml has no job that calls deploy-site.yml, so the release index lists a taxonomy release only after the next push to main")
for job, body in sorted(tax.items()):
    if "artifact" not in as_list(body.get("needs")):
        out.append("release-taxonomy.yml job %s does not need artifact, so it can deploy before the release exists" % job)
    w = body.get("with")
    if not isinstance(w, dict) or w.get("ref") != "main":
        out.append("release-taxonomy.yml job %s does not pass ref: main, so it deploys the tagged tree" % job)
    if "if" in body:
        out.append("release-taxonomy.yml job %s has an if:, so it can deploy when artifact did not run" % job)

# The build writes the release index from the list of releases, and it reads
# that list with the token of the job. Without the token the build stops, so
# each step that runs the build passes it, and passes no stronger one (#1607).
for name, script in (("deploy-site.yml", "tools/site/deploy-site.sh"), ("preview-site.yml", "tools/site/preview-site.sh")):
    for job, body in sorted(jobs(name).items()):
        for s in as_list(body.get("steps")):
            if isinstance(s, dict) and script in str(s.get("run", "")):
                env = s.get("env") if isinstance(s.get("env"), dict) else {}
                if str(env.get("GH_TOKEN", "")).replace(" ", "") != "${{github.token}}":
                    out.append("%s job %s runs %s without GH_TOKEN: ${{ github.token }}, so the build cannot read the list of releases" % (name, job, script))

# Each release reads the live index for its own tag, after the deploy that
# follows it, and the run is red when the index lacks the release or states
# another digest (#1607).
for name, deployers, stream in (("release.yml", rel, "engine"), ("release-taxonomy.yml", tax, "package headwater/standard")):
    def index_runs(body):
        return [str(s.get("run", "")) for s in as_list(body.get("steps"))
                if isinstance(s, dict) and "tools/site/release-index.py check" in str(s.get("run", ""))]
    checks = {job: body for job, body in jobs(name).items() if index_runs(body)}
    if not checks:
        out.append("%s has no job that runs release-index.py check, so a release that the live index lacks leaves the run green" % name)
    for job, body in sorted(checks.items()):
        # With no deployer at all, the line above for the missing caller says it.
        if deployers and not set(map(str, as_list(body.get("needs")))) & set(deployers):
            out.append("%s job %s does not need the job that deploys the site, so it reads the index of the deploy before" % (name, job))
        if "if" in body:
            out.append("%s job %s has an if:, so it can run when the deploy did not" % (name, job))
        # A check that fails must turn the run red, so neither the job nor the
        # step may continue on an error, and the run of the step is the check
        # and nothing after it.
        steps_of_check = [s for s in as_list(body.get("steps"))
                          if isinstance(s, dict) and "tools/site/release-index.py check" in str(s.get("run", ""))]
        if "continue-on-error" in body or any("continue-on-error" in s for s in steps_of_check):
            out.append("%s job %s has continue-on-error, so a check that fails leaves the run green" % (name, job))
        # The step runs whenever the job does, and in the shell of the runner:
        # an `if:` can skip it, and a `shell:` can end in a command of its own.
        if any("if" in s for s in steps_of_check):
            out.append("%s job %s has an if: on the step of the check, so the step can be skipped and the run stays green" % (name, job))
        if any("shell" in s for s in steps_of_check):
            out.append("%s job %s names a shell for the step of the check, so its exit status can be lost" % (name, job))
        for run in index_runs(body):
            if len(run.strip().splitlines()) != 1 or any(mark in run for mark in ("|", ";", "&")) \
                    or not run.strip().startswith("python3 tools/site/release-index.py check "):
                out.append("%s job %s runs the check inside another command, so its exit status can be lost" % (name, job))
        checkouts = [s for s in as_list(body.get("steps")) if isinstance(s, dict) and str(s.get("uses", "")).startswith("actions/checkout@")]
        if not checkouts:
            out.append("%s job %s checks out nothing, so it has no release-index.py to run" % (name, job))
        if any(isinstance(s.get("with"), dict) and s["with"].get("ref") for s in checkouts):
            out.append("%s job %s checks out a ref, and the commit of an older tag has no release-index.py" % (name, job))
        for run in index_runs(body):
            words = run.split()
            if "https://headwater.tools/releases.json" not in words:
                out.append("%s job %s does not read https://headwater.tools/releases.json" % (name, job))
            if (" %s " % stream) not in " ".join(words):
                out.append("%s job %s does not check the stream %s" % (name, job, stream))
            # The edge can serve the index of the deploy before for a time, so
            # a check that states its wait states the 240 seconds of the
            # script or more.
            if "--settle" in words:
                stated = (words[words.index("--settle") + 1:] + [""])[0]
                if not re.fullmatch(r"[0-9]+", stated) or int(stated) < 240:
                    out.append("%s job %s waits less than 240 seconds for the edge, so it can read the index of the deploy before" % (name, job))
            # The engine check reads the checksum files of this run, and they
            # are where a download-artifact step of the job put them.
            if name == "release.yml":
                paths = [str(s["with"].get("path", "")) for s in as_list(body.get("steps"))
                         if isinstance(s, dict) and str(s.get("uses", "")).startswith("actions/download-artifact@")
                         and isinstance(s.get("with"), dict)]
                after = words[words.index("engine") + 1:] if "engine" in words else []
                if len(after) > 1 and after[1].rstrip(";") not in paths:
                    out.append("release.yml job %s reads its checksum files from a directory that no download-artifact step of the job writes" % job)
        if name == "release-taxonomy.yml":
            envs = [s.get("env") for s in as_list(body.get("steps")) if isinstance(s, dict) and isinstance(s.get("env"), dict)]
            if not any(str(e.get("DIGEST", "")).replace(" ", "") == "${{needs.artifact.outputs.digest}}" for e in envs):
                out.append("release-taxonomy.yml job %s does not read the digest from the output of artifact, so it compares the index with nothing that publish printed" % job)
            if "artifact" not in as_list(body.get("needs")):
                out.append("release-taxonomy.yml job %s does not need artifact, so the output it reads is empty" % job)
            artifact = jobs(name).get("artifact", {})
            outputs = artifact.get("outputs") if isinstance(artifact.get("outputs"), dict) else {}
            if str(outputs.get("digest", "")).replace(" ", "") != "${{steps.publish.outputs.digest}}":
                out.append("release-taxonomy.yml job artifact has no output digest from its publish step, so the index is compared with nothing")
            publishes = [str(s.get("run", "")) for s in as_list(artifact.get("steps")) if isinstance(s, dict) and s.get("id") == "publish"]
            if not any(re.search(r"^\s*echo \"digest=\$\w+\"\s*>>\s*\"\$GITHUB_OUTPUT\"\s*$", run, re.M) for run in publishes):
                out.append("release-taxonomy.yml job artifact has no publish step that writes digest= to GITHUB_OUTPUT, so the output that the index is compared with is empty")

# `fetch-apt.sh` reads `releases/latest`, so that release must be an engine
# release. A taxonomy release carries only its zip, and when one became
# "latest" every deploy served no apt/ (#1449). So each `gh release create`
# in release-taxonomy.yml passes `--latest=false`.
creates = [(job, s) for job, b in sorted(jobs("release-taxonomy.yml").items()) for s in as_list(b.get("steps"))
           if isinstance(s, dict) and re.search(r"\bgh\s+release\s+create\b", str(s.get("run", "")))]
if "release-taxonomy.yml" in docs and not creates:
    out.append("release-taxonomy.yml creates no release, so nothing here can hold that it passes --latest=false")
# The line is read as the shell reads it, so a flag behind a `#`, or inside a
# quoted argument, is no flag (#1449 verify round 1): a backslash continuation
# is joined, and shlex drops a comment and keeps a quoted argument whole.
import shlex
for job, s in creates:
    for line in re.sub(r"\\\n", " ", str(s.get("run", ""))).splitlines():
        try:
            words = shlex.split(line, comments=True)
        except ValueError:
            words = []
        calls = [i for i in range(len(words) - 2) if words[i:i + 3] == ["gh", "release", "create"]]
        if re.search(r"\bgh\s+release\s+create\b", line) and not (calls and "--latest=false" in words[calls[0]:]):
            out.append("release-taxonomy.yml job %s creates a release without --latest=false, so a taxonomy release can become releases/latest and the site serves no apt/" % job)

# The preview of a labelled pull request (preview-site.yml) uploads a
# version that takes no traffic, so it is not a deploy, and the clauses above
# let it stand. These hold what makes that true: it starts on pull_request
# alone, never pull_request_target, which hands secrets to a fork`s code; its
# job runs only for a branch of this repository that carries the label, on a
# hosted runner; and neither script it runs reaches a deploy. The condition is
# read as the ci.yml caller`s is, as a set of terms, so an extra `|| true` or
# a dropped term is refused.
pv = "preview-site.yml"
preview_terms = {
    "github.event.pull_request.head.repo.full_name==github.repository",
    "contains(github.event.pull_request.labels.*.name,\x27site-preview\x27)",
    "(github.event.action!=\x27labeled\x27||github.event.label.name==\x27site-preview\x27)",
}
if pv in docs:
    doc = docs[pv]
    on = doc.get("on", doc.get(True)) if isinstance(doc, dict) else None
    events = set(on) if isinstance(on, dict) else set(as_list(on))
    if events != {"pull_request"}:
        out.append("preview-site.yml is started by %s and not by pull_request alone, so a preview can run with secrets on code nobody labelled" % ", ".join(sorted(map(str, events))))
    for job, body in sorted(jobs(pv).items()):
        cond = re.sub(r"\s+", "", str(body.get("if", "")))
        whole = re.fullmatch(r"\$\{\{(.*)\}\}", cond)
        if whole:
            cond = whole.group(1)
        if set(cond.split("&&")) != preview_terms:
            out.append("preview-site.yml job %s has an if: other than a labelled pull request from a branch of this repository, so an unlabelled or forked pull request can build a preview" % job)
        if body.get("runs-on") != "ubuntu-latest":
            out.append("preview-site.yml job %s runs on %s and not ubuntu-latest, so a pull request reaches the self-hosted pool" % (job, body.get("runs-on")))
# A script reaches a deploy when a line that is not a comment runs wrangler
# with deploy or publish, `wrangler versions deploy` among them, or runs
# deploy-site.sh. preview-site.sh reads the wrangler pin out of deploy-site.sh
# with sed, which runs nothing, so only `sh` before the path counts.
script_deploy = re.compile(r"\bwrangler\b[^\n]*\b(?:deploy|publish)\b|\bsh\s+tools/site/deploy-site\.sh")
for script in ("tools/site/preview-site.sh", "tools/site/build-site.sh", "tools/site/unpreview-site.sh"):
    path = os.path.join(sys.argv[1], script)
    if not os.path.isfile(path):
        continue
    with open(path, encoding="utf-8") as f:
        code = "\n".join(l for l in re.sub(r"\\\n", " ", f.read()).splitlines() if not l.lstrip().startswith("#"))
    if script_deploy.search(code):
        out.append("%s runs a deploy, so a preview can move the live site" % script)

# The end of a preview (unpreview-site.yml) runs with the secrets on a
# closed pull request, so it holds the three things that keep those secrets
# away from a pull request`s code: it starts on pull_request and by hand,
# never pull_request_target; it runs on a hosted runner; and every checkout
# names the default branch, never the pull request`s head or merge ref.
upv = "unpreview-site.yml"
if upv in docs:
    doc = docs[upv]
    on = doc.get("on", doc.get(True)) if isinstance(doc, dict) else None
    events = set(on) if isinstance(on, dict) else set(as_list(on))
    if not events <= {"pull_request", "workflow_dispatch"} or "pull_request" not in events:
        out.append("unpreview-site.yml is started by %s and not by pull_request and workflow_dispatch alone, so a removal can run with secrets on code nobody reviewed" % ", ".join(sorted(map(str, events))))
    for job, body in sorted(jobs(upv).items()):
        if body.get("runs-on") != "ubuntu-latest":
            out.append("unpreview-site.yml job %s runs on %s and not ubuntu-latest, so a pull request reaches the self-hosted pool" % (job, body.get("runs-on")))
        for step in as_list(body.get("steps")):
            if isinstance(step, dict) and str(step.get("uses", "")).startswith("actions/checkout"):
                ref = (step.get("with") or {}).get("ref")
                if ref != "${{ github.event.repository.default_branch }}":
                    out.append("unpreview-site.yml job %s checks out %s and not the default branch, so the pull request`s code runs with the secrets" % (job, ref))

for line in out:
    print(line)
'

deploys() {
    python3 -c "$deploys_py" "$1"
}

# apt_route ROOT — prints one line for each file that describes the APT route
# and says that a build service of Cloudflare deploys it, and nothing for a
# tree that holds. The service has more than one name, so the match reads each
# of them: "Cloudflare build", "Cloudflare Workers Build(s)", "Workers
# Build(s)", "Cloudflare Pages build" and "the build service of Cloudflare"
# (#1408). The match ignores case, a `#` and a line break inside the phrase,
# because the shell and YAML comments wrap it.
#
# It reads a present claim and not the vendor's noun. Two lines in these files
# say what deployed the site before HW-DR-0097, and they are true. So a
# sentence that names the service passes only when it is history: it carries a
# past verb ("ran", "deployed", "was", ...) and no present one ("is", "gets",
# "still", "now", "deploys", "serves", ...). Every other sentence that names
# the service is a claim, and a sentence with both is a claim too, because
# "is deployed by", "has deployed" and "deploys apt/ before" are present. The
# bare phrase "Cloudflare build" is a claim in any tense, as it was before
# #1408, and so is any word it begins, such as "builder": the reader before
# #1408 matched the phrase as a substring, and #1443 found that ending it at a
# word boundary let "The Cloudflare builder deploys apt/." pass. So the widened
# reader loses no line the narrow one caught, and d12k-d12m hold it. A sentence
# ends at `.`, `!`, `?` or `;` and a space, but not after an initial such as
# "J." or after "e.g." and "i.e.". The present list is
# read after the service's own name is removed, so "Workers Builds" is not
# the verb "builds", and after a link target is removed, so a slug is not a
# sentence. d11 holds that the history line passes, and the d10 plants hold
# that each present shape is red.
#
# The reader exits 0 on a claim, 1 on a file that holds, and anything else when
# it could not read the file, and `apt_route` reports that last case as a
# finding. A reader that fails is not a file that holds.
apt_route_py='
import re, sys
service = re.compile(r"cloudflare\s+(?:workers\s+|pages\s+)?builds?\b|\bworkers\s+builds?\b|build\s+service\s+of\s+cloudflare", re.I)
past = re.compile(r"\b(?:ran|deployed|served|built|published|hosted|was|were|had|formerly|previously|used\s+to)\b", re.I)
present = re.compile(r"\b(?:is|are|am|be|has|have|gets?|getting|still|now|currently|deploys|serves|builds|runs|publishes|hosts|does|will|reaches|handles|uploads|pushes|copies|carries)\b|(?<!\bthe )(?<!\ba )\b(?:deploy|serve|run|publish|host)\b", re.I)
always = re.compile(r"cloudflare\s+build", re.I)
try:
    text = open(sys.argv[1], encoding="utf-8").read()
except Exception as err:
    print(f"{sys.argv[1]}: {err}", file=sys.stderr)
    sys.exit(3)
text = re.sub(r"\]\([^)]*\)", "]", text).replace("#", " ")
text = re.sub(r"\s+", " ", text)
if always.search(text):
    sys.exit(0)
for sentence in re.split(r"(?<=[.!?;])(?<!\b[A-Z]\.)(?<!\be\.g\.)(?<!\bi\.e\.)\s", text):
    if not service.search(sentence):
        continue
    rest = service.sub(" ", sentence)
    if present.search(rest) or not past.search(rest):
        sys.exit(0)
sys.exit(1)
'

apt_route_files="docs/decisions/0094-the-apt-repository-is-served-from-headwater-tools-and-signed-by-a-subkey-the-owner-s-offline-key-certifies.md
tools/site/fetch-apt.sh
.github/workflows/ci.yml
docs/process/how-to/rotate-or-revoke-the-apt-signing-subkey.md
README.md"

apt_route() {
    printf '%s\n' "$apt_route_files" | while IFS= read -r f; do
        if [ ! -f "$1/$f" ]; then
            echo "$f is missing, so nothing states the APT route there"
        else
            python3 -c "$apt_route_py" "$1/$f"
            case $? in
                0) echo "$f says a build service of Cloudflare deploys the APT repository" ;;
                1) ;;
                *) echo "$f could not be read, so nothing says whether it names a build service of Cloudflare" ;;
            esac
        fi
    done
}

# edit_wf DIR FILE PYTHON [VALUE] — loads DIR/.github/workflows/FILE, runs
# PYTHON on it as `doc`, and writes it back. PYTHON reads VALUE as
# sys.argv[4], so a value that holds both quotes needs no escaping. A copy
# loses its comments, which no judge here reads.
edit_wf() {
    python3 -c '
import sys, yaml
path = sys.argv[1] + "/.github/workflows/" + sys.argv[2]
with open(path, encoding="utf-8") as f:
    doc = yaml.safe_load(f)
exec(sys.argv[3])
with open(path, "w", encoding="utf-8") as f:
    yaml.safe_dump(doc, f, sort_keys=False)
' "$@"
}

echo
echo "a release deploys the site after it publishes"

same "the tree deploys the site from one job, after the release exists" "" \
    "$(deploys "$root" | tr '\n' '|' | sed 's/|$//')"

# The name of the job in release.yml that calls the deploy, for the arms.
rel_job=$(python3 -c '
import sys, yaml
jobs = yaml.safe_load(open(sys.argv[1] + "/.github/workflows/release.yml", encoding="utf-8"))["jobs"]
print(" ".join(k for k, v in jobs.items() if isinstance(v, dict) and v.get("uses") == "./.github/workflows/deploy-site.yml"))
' "$root" 2>/dev/null)

# The same for ci.yml, and the job of deploy-site.yml that deploys, for the
# arms d17 to d57 (#1342).
ci_job=$(python3 -c '
import sys, yaml
jobs = yaml.safe_load(open(sys.argv[1] + "/.github/workflows/ci.yml", encoding="utf-8"))["jobs"]
print(" ".join(k for k, v in jobs.items() if isinstance(v, dict) and v.get("uses") == "./.github/workflows/deploy-site.yml"))
' "$root" 2>/dev/null)
dep_job=$(python3 -c '
import sys, yaml
jobs = yaml.safe_load(open(sys.argv[1] + "/.github/workflows/deploy-site.yml", encoding="utf-8"))["jobs"]
print(" ".join(k for k, v in jobs.items() if isinstance(v, dict) and "deploy-site.sh" in str(v.get("steps"))))
' "$root" 2>/dev/null)

if [ -n "$rel_job" ]; then
    # d1. The deploy job is deleted from release.yml: the case #1316 exists for.
    copy_tree "$scratch/d1"
    edit_wf "$scratch/d1" release.yml "del doc['jobs']['$rel_job']"
    same "a release with no deploy job is red" \
        "release.yml has no job that calls deploy-site.yml, so apt/ serves the previous release until the next push to main" \
        "$(deploys "$scratch/d1" | tr '\n' '|' | sed 's/|$//')"

    # d2. The deploy no longer waits for publish, so it races the release.
    copy_tree "$scratch/d2"
    edit_wf "$scratch/d2" release.yml "doc['jobs']['$rel_job']['needs'] = [n for n in (doc['jobs']['$rel_job']['needs'] if isinstance(doc['jobs']['$rel_job']['needs'], list) else [doc['jobs']['$rel_job']['needs']]) if n != 'publish'] or ['tag']"
    same "a deploy that does not need publish is red" \
        "release.yml job $rel_job does not need publish, so it can deploy before the release exists" \
        "$(deploys "$scratch/d2" | tr '\n' '|' | sed 's/|$//')"

    # d3. The deploy checks out the caller's ref, which is the tag.
    copy_tree "$scratch/d3"
    edit_wf "$scratch/d3" release.yml "doc['jobs']['$rel_job']['with'].pop('ref')"
    same "a deploy with no ref: main is red" \
        "release.yml job $rel_job does not pass ref: main, so it deploys the tagged tree" \
        "$(deploys "$scratch/d3" | tr '\n' '|' | sed 's/|$//')"

    # d4. An if: always() deploys on a publish: false hand run.
    copy_tree "$scratch/d4"
    edit_wf "$scratch/d4" release.yml "doc['jobs']['$rel_job']['if'] = 'always()'"
    same "a deploy with if: always() is red" \
        "release.yml job $rel_job has an if:, so it can deploy when publish did not run" \
        "$(deploys "$scratch/d4" | tr '\n' '|' | sed 's/|$//')"

    # d7. The release caller passes no secrets, so the deploy fails on the token.
    copy_tree "$scratch/d7"
    edit_wf "$scratch/d7" release.yml "doc['jobs']['$rel_job'].pop('secrets')"
    same "a release deploy that passes no secrets is red" \
        "release.yml job $rel_job passes no secrets, so the deploy has no Cloudflare token" \
        "$(deploys "$scratch/d7" | tr '\n' '|' | sed 's/|$//')"

    # d16. The release caller passes an empty secrets mapping. deploy-site.yml
    # declares no secrets, so no mapping can deliver the token (#1342).
    copy_tree "$scratch/d16"
    edit_wf "$scratch/d16" release.yml "doc['jobs']['$rel_job']['secrets'] = {}"
    same "a release deploy that passes secrets: {} is red" \
        "release.yml job $rel_job passes secrets other than inherit, so the deploy has no Cloudflare token" \
        "$(deploys "$scratch/d16" | tr '\n' '|' | sed 's/|$//')"

    # d41. A mapping that names the token is still not inherit: deploy-site.yml
    # declares no secret, so the call carries none (#1342 verify round 1).
    copy_tree "$scratch/d41"
    edit_wf "$scratch/d41" release.yml "doc['jobs']['$rel_job']['secrets'] = {'CLOUDFLARE_API_TOKEN': '\${{ secrets.CLOUDFLARE_API_TOKEN }}'}"
    same "a release deploy that passes the token as a mapping is red" \
        "release.yml job $rel_job passes secrets other than inherit, so the deploy has no Cloudflare token" \
        "$(deploys "$scratch/d41" | tr '\n' '|' | sed 's/|$//')"

    # d43. The release caller with a queue of its own.
    copy_tree "$scratch/d43"
    edit_wf "$scratch/d43" release.yml "doc['jobs']['$rel_job']['concurrency'] = {'group': 'release-deploy'}"
    same "a release deploy with a concurrency of its own is red" \
        "release.yml job $rel_job has a concurrency of its own, so its deploy does not wait in the one deploy-site queue alone" \
        "$(deploys "$scratch/d43" | tr '\n' '|' | sed 's/|$//')"
else
    fail "release.yml has a job that calls deploy-site.yml" \
        "none, so the arms d1 to d4, d7, d16, d41 and d43 have no job to edit"
fi

# The same eight arms for the caller in release-taxonomy.yml (#1607).
tax_job=$(python3 -c '
import sys, yaml
jobs = yaml.safe_load(open(sys.argv[1] + "/.github/workflows/release-taxonomy.yml", encoding="utf-8"))["jobs"]
print(" ".join(k for k, v in jobs.items() if isinstance(v, dict) and v.get("uses") == "./.github/workflows/deploy-site.yml"))
' "$root" 2>/dev/null)
if [ -n "$tax_job" ]; then
    # dt1. The deploy job is deleted from release-taxonomy.yml.
    copy_tree "$scratch/dt1"
    edit_wf "$scratch/dt1" release-taxonomy.yml "del doc['jobs']['$tax_job']; [j.__setitem__('needs', [n for n in (j['needs'] if isinstance(j['needs'], list) else [j['needs']]) if n != '$tax_job']) for j in doc['jobs'].values() if 'needs' in j]"
    same "a taxonomy release with no deploy job is red" \
        "release-taxonomy.yml has no job that calls deploy-site.yml, so the release index lists a taxonomy release only after the next push to main" \
        "$(deploys "$scratch/dt1" | tr '\n' '|' | sed 's/|$//')"

    # dt2. The deploy no longer waits for artifact, so it races the release.
    copy_tree "$scratch/dt2"
    edit_wf "$scratch/dt2" release-taxonomy.yml "doc['jobs']['$tax_job']['needs'] = [n for n in (doc['jobs']['$tax_job']['needs'] if isinstance(doc['jobs']['$tax_job']['needs'], list) else [doc['jobs']['$tax_job']['needs']]) if n != 'artifact'] or ['tag']"
    same "a taxonomy deploy that does not need artifact is red" \
        "release-taxonomy.yml job $tax_job does not need artifact, so it can deploy before the release exists" \
        "$(deploys "$scratch/dt2" | tr '\n' '|' | sed 's/|$//')"

    # dt3. The deploy checks out the caller's ref, which is the tag.
    copy_tree "$scratch/dt3"
    edit_wf "$scratch/dt3" release-taxonomy.yml "doc['jobs']['$tax_job']['with'].pop('ref')"
    same "a taxonomy deploy with no ref: main is red" \
        "release-taxonomy.yml job $tax_job does not pass ref: main, so it deploys the tagged tree" \
        "$(deploys "$scratch/dt3" | tr '\n' '|' | sed 's/|$//')"

    # dt4. An if: always() deploys when artifact failed or gate refused.
    copy_tree "$scratch/dt4"
    edit_wf "$scratch/dt4" release-taxonomy.yml "doc['jobs']['$tax_job']['if'] = 'always()'"
    same "a taxonomy deploy with if: always() is red" \
        "release-taxonomy.yml job $tax_job has an if:, so it can deploy when artifact did not run" \
        "$(deploys "$scratch/dt4" | tr '\n' '|' | sed 's/|$//')"

    # dt5. The caller passes no secrets, so the deploy fails on the token.
    copy_tree "$scratch/dt5"
    edit_wf "$scratch/dt5" release-taxonomy.yml "doc['jobs']['$tax_job'].pop('secrets')"
    same "a taxonomy deploy that passes no secrets is red" \
        "release-taxonomy.yml job $tax_job passes no secrets, so the deploy has no Cloudflare token" \
        "$(deploys "$scratch/dt5" | tr '\n' '|' | sed 's/|$//')"

    # dt6. An empty secrets mapping delivers no token.
    copy_tree "$scratch/dt6"
    edit_wf "$scratch/dt6" release-taxonomy.yml "doc['jobs']['$tax_job']['secrets'] = {}"
    same "a taxonomy deploy that passes secrets: {} is red" \
        "release-taxonomy.yml job $tax_job passes secrets other than inherit, so the deploy has no Cloudflare token" \
        "$(deploys "$scratch/dt6" | tr '\n' '|' | sed 's/|$//')"

    # dt7. A mapping that names the token is still not inherit.
    copy_tree "$scratch/dt7"
    edit_wf "$scratch/dt7" release-taxonomy.yml "doc['jobs']['$tax_job']['secrets'] = {'CLOUDFLARE_API_TOKEN': '\${{ secrets.CLOUDFLARE_API_TOKEN }}'}"
    same "a taxonomy deploy that passes the token as a mapping is red" \
        "release-taxonomy.yml job $tax_job passes secrets other than inherit, so the deploy has no Cloudflare token" \
        "$(deploys "$scratch/dt7" | tr '\n' '|' | sed 's/|$//')"

    # dt8. The caller with a queue of its own.
    copy_tree "$scratch/dt8"
    edit_wf "$scratch/dt8" release-taxonomy.yml "doc['jobs']['$tax_job']['concurrency'] = {'group': 'taxonomy-deploy'}"
    same "a taxonomy deploy with a concurrency of its own is red" \
        "release-taxonomy.yml job $tax_job has a concurrency of its own, so its deploy does not wait in the one deploy-site queue alone" \
        "$(deploys "$scratch/dt8" | tr '\n' '|' | sed 's/|$//')"
else
    fail "release-taxonomy.yml has a job that calls deploy-site.yml" \
        "none, so the arms dt1 to dt8 have no job to edit"
fi

# The token of the build, and the check of the live index (#1607). Each arm
# names the one line it expects.
index_arm() {
    # index_arm <name> <file> <python> <expected line>
    copy_tree "$scratch/$1"
    edit_wf "$scratch/$1" "$2" "$3"
    same "$1: $4" "$4" "$(deploys "$scratch/$1" | tr '\n' '|' | sed 's/|$//')"
}
step_env="[s for j in doc['jobs'].values() for s in j.get('steps', []) if 'tools/site/%s' in str(s.get('run', ''))][0]['env']"
index_arm di1 deploy-site.yml "$(printf "$step_env" deploy-site.sh).pop('GH_TOKEN')" \
    'deploy-site.yml job deploy runs tools/site/deploy-site.sh without GH_TOKEN: ${{ github.token }}, so the build cannot read the list of releases'
index_arm di2 deploy-site.yml "$(printf "$step_env" deploy-site.sh)['GH_TOKEN'] = '\${{ secrets.RELEASE_PAT }}'" \
    'deploy-site.yml job deploy runs tools/site/deploy-site.sh without GH_TOKEN: ${{ github.token }}, so the build cannot read the list of releases'
index_arm di3 preview-site.yml "$(printf "$step_env" preview-site.sh).pop('GH_TOKEN')" \
    'preview-site.yml job preview runs tools/site/preview-site.sh without GH_TOKEN: ${{ github.token }}, so the build cannot read the list of releases'
for index_wf in release.yml release-taxonomy.yml; do
    index_arm "di4-$index_wf" "$index_wf" "del doc['jobs']['index']" \
        "$index_wf has no job that runs release-index.py check, so a release that the live index lacks leaves the run green"
    index_arm "di5-$index_wf" "$index_wf" "doc['jobs']['index']['needs'] = [n for n in doc['jobs']['index']['needs'] if n != 'deploy-site']" \
        "$index_wf job index does not need the job that deploys the site, so it reads the index of the deploy before"
    index_arm "di6-$index_wf" "$index_wf" "doc['jobs']['index']['if'] = 'always()'" \
        "$index_wf job index has an if:, so it can run when the deploy did not"
    index_arm "di7-$index_wf" "$index_wf" "doc['jobs']['index']['steps'][0]['with'] = {'ref': '\${{ needs.tag.outputs.tag }}'}" \
        "$index_wf job index checks out a ref, and the commit of an older tag has no release-index.py"
    index_arm "di8-$index_wf" "$index_wf" "doc['jobs']['index']['steps'].pop(0)" \
        "$index_wf job index checks out nothing, so it has no release-index.py to run"
    index_arm "di9-$index_wf" "$index_wf" "s = doc['jobs']['index']['steps'][-1]; s['run'] = s['run'].replace('https://headwater.tools/releases.json', 'https://example.org/releases.json')" \
        "$index_wf job index does not read https://headwater.tools/releases.json"
    index_arm "di15-$index_wf" "$index_wf" "s = doc['jobs']['index']['steps'][-1]; s['run'] = s['run'] + ' || true'" \
        "$index_wf job index runs the check inside another command, so its exit status can be lost"
    index_arm "di16-$index_wf" "$index_wf" "s = doc['jobs']['index']['steps'][-1]; s['run'] = s['run'] + '\necho done'" \
        "$index_wf job index runs the check inside another command, so its exit status can be lost"
    index_arm "di17-$index_wf" "$index_wf" "s = doc['jobs']['index']['steps'][-1]; s['run'] = 'if ! ' + s['run'] + '; then echo absent; fi'" \
        "$index_wf job index runs the check inside another command, so its exit status can be lost"
    index_arm "di18-$index_wf" "$index_wf" "doc['jobs']['index']['continue-on-error'] = True" \
        "$index_wf job index has continue-on-error, so a check that fails leaves the run green"
    index_arm "di19-$index_wf" "$index_wf" "doc['jobs']['index']['steps'][-1]['continue-on-error'] = True" \
        "$index_wf job index has continue-on-error, so a check that fails leaves the run green"
    index_arm "di20-$index_wf" "$index_wf" "s = doc['jobs']['index']['steps'][-1]; s['run'] = s['run'] + ' &'" \
        "$index_wf job index runs the check inside another command, so its exit status can be lost"
    index_arm "di21-$index_wf" "$index_wf" "s = doc['jobs']['index']['steps'][-1]; s['run'] = '! ' + s['run']" \
        "$index_wf job index runs the check inside another command, so its exit status can be lost"
    index_arm "di22-$index_wf" "$index_wf" "s = doc['jobs']['index']['steps'][-1]; s['run'] = s['run'] + '; true'" \
        "$index_wf job index runs the check inside another command, so its exit status can be lost"
    index_arm "di23-$index_wf" "$index_wf" "doc['jobs']['index']['steps'][-1]['if'] = False" \
        "$index_wf job index has an if: on the step of the check, so the step can be skipped and the run stays green"
    index_arm "di24-$index_wf" "$index_wf" "doc['jobs']['index']['steps'][-1]['shell'] = 'bash {0}; true'" \
        "$index_wf job index names a shell for the step of the check, so its exit status can be lost"
    index_arm "di25-$index_wf" "$index_wf" "s = doc['jobs']['index']['steps'][-1]; s['run'] = s['run'].replace('--settle 240', '--settle 0')" \
        "$index_wf job index waits less than 240 seconds for the edge, so it can read the index of the deploy before"
    index_arm "di26-$index_wf" "$index_wf" "s = doc['jobs']['index']['steps'][-1]; s['run'] = s['run'].replace('--settle 240', '--settle 239')" \
        "$index_wf job index waits less than 240 seconds for the edge, so it can read the index of the deploy before"
done
index_arm di10 release.yml "s = doc['jobs']['index']['steps'][-1]; s['run'] = s['run'].replace(' engine ', ' package ')" \
    'release.yml job index does not check the stream engine'
index_arm di11 release-taxonomy.yml "s = doc['jobs']['index']['steps'][-1]; s['run'] = s['run'].replace(' package headwater/standard ', ' package headwater/other ')" \
    'release-taxonomy.yml job index does not check the stream package headwater/standard'
index_arm di12 release-taxonomy.yml "doc['jobs']['index']['steps'][-1]['env']['DIGEST'] = '\${{ needs.tag.outputs.version }}'" \
    'release-taxonomy.yml job index does not read the digest from the output of artifact, so it compares the index with nothing that publish printed'
index_arm di13 release-taxonomy.yml "doc['jobs']['artifact'].pop('outputs')" \
    'release-taxonomy.yml job artifact has no output digest from its publish step, so the index is compared with nothing'
index_arm di27 release-taxonomy.yml "s = [s for s in doc['jobs']['artifact']['steps'] if s.get('id') == 'publish'][0]; s['run'] = s['run'].replace('echo \"digest=', 'echo \"sum=')" \
    'release-taxonomy.yml job artifact has no publish step that writes digest= to GITHUB_OUTPUT, so the output that the index is compared with is empty'
index_arm di28 release.yml "[s for s in doc['jobs']['index']['steps'] if 'download-artifact' in str(s.get('uses', ''))][0]['with']['path'] = 'elsewhere'" \
    'release.yml job index reads its checksum files from a directory that no download-artifact step of the job writes'
index_arm di14 release-taxonomy.yml "doc['jobs']['index']['needs'] = ['tag', 'deploy-site']" \
    'release-taxonomy.yml job index does not need artifact, so the output it reads is empty'

# d12. A taxonomy release created without --latest=false can become GitHub's
# "latest" release, and fetch-apt.sh then finds no InRelease (#1449).
copy_tree "$scratch/d12"
edit_wf "$scratch/d12" release-taxonomy.yml "[s.__setitem__('run', s['run'].replace(' --latest=false', '')) for j in doc['jobs'].values() for s in j.get('steps', []) if 'gh release create' in str(s.get('run', ''))]"
contains "a taxonomy release created without --latest=false is red" \
    "release-taxonomy.yml job artifact creates a release without --latest=false" "$(deploys "$scratch/d12")"

# d13. The flag behind a shell comment reaches no `gh`: the line still reads
# "--latest=false", and the shell never passes it.
copy_tree "$scratch/d13"
edit_wf "$scratch/d13" release-taxonomy.yml "[s.__setitem__('run', s['run'].replace(' --latest=false', ' # --latest=false')) for j in doc['jobs'].values() for s in j.get('steps', []) if 'gh release create' in str(s.get('run', ''))]"
contains "a --latest=false behind a shell comment is red" \
    "release-taxonomy.yml job artifact creates a release without --latest=false" "$(deploys "$scratch/d13")"

# d14. The flag inside a quoted argument is text of that argument, not a flag.
copy_tree "$scratch/d14"
edit_wf "$scratch/d14" release-taxonomy.yml "[s.__setitem__('run', s['run'].replace('--notes \"\$notes\" --latest=false', '--notes \"\$notes --latest=false\"')) for j in doc['jobs'].values() for s in j.get('steps', []) if 'gh release create' in str(s.get('run', ''))]"
contains "a --latest=false inside a quoted argument is red" \
    "release-taxonomy.yml job artifact creates a release without --latest=false" "$(deploys "$scratch/d14")"

# d15. A create call split over lines with a backslash still passes the flag.
copy_tree "$scratch/d15"
edit_wf "$scratch/d15" release-taxonomy.yml "[s.__setitem__('run', s['run'].replace(' --latest=false', ' \\\\\n              --latest=false')) for j in doc['jobs'].values() for s in j.get('steps', []) if 'gh release create' in str(s.get('run', ''))]"
same "a create call continued onto a second line that carries the flag holds" "" \
    "$(deploys "$scratch/d15" | grep -F 'latest=false' | tr '\n' '|' | sed 's/|$//')"

# d8. The called workflow checks out its caller's ref, whatever the input, so
# a release deploys its tag.
copy_tree "$scratch/d8"
if [ -f "$scratch/d8/.github/workflows/deploy-site.yml" ]; then
    edit_wf "$scratch/d8" deploy-site.yml "[s.pop('with', None) for j in doc['jobs'].values() for s in j.get('steps', []) if str(s.get('uses', '')).startswith('actions/checkout@')]"
fi
contains "a deploy-site.yml that ignores inputs.ref is red" \
    "deploy-site.yml checks out a tree other than inputs.ref" "$(deploys "$scratch/d8")"

# d5. A copy of the deploy steps inlined into release.yml: two deploy paths.
copy_tree "$scratch/d5"
edit_wf "$scratch/d5" release.yml "doc['jobs']['deploy-copy'] = {'needs': 'publish', 'runs-on': 'ubuntu-latest', 'steps': [{'uses': 'actions/checkout@v4'}, {'run': 'sh tools/site/deploy-site.sh'}]}"
contains "a copy of the deploy steps in release.yml is red" \
    "release.yml job deploy-copy runs the deploy itself, so the site has two deploy paths" \
    "$(deploys "$scratch/d5")"

# d16 to d57 hold what each workflow's own comment states about the one
# deploy job: its ref input, its token, its one path, the ci.yml gate, and its
# one queue (#1342). Each arm applies one shape to a copy and names the line.

# d20. A deploy through Cloudflare's action, inlined into release.yml.
copy_tree "$scratch/d20"
edit_wf "$scratch/d20" release.yml "doc['jobs']['wa'] = {'needs': 'publish', 'runs-on': 'ubuntu-latest', 'steps': [{'uses': 'cloudflare/wrangler-action@v3', 'with': {'command': 'deploy'}}]}"
same "a wrangler-action step in release.yml is red" \
    "release.yml job wa runs the deploy itself, so the site has two deploy paths" \
    "$(deploys "$scratch/d20" | tr '\n' '|' | sed 's/|$//')"

# d21. A wrangler command with words between it and deploy.
copy_tree "$scratch/d21"
edit_wf "$scratch/d21" release.yml "doc['jobs']['wp'] = {'runs-on': 'ubuntu-latest', 'steps': [{'run': 'npx wrangler pages deploy site'}]}"
same "a wrangler pages deploy step in release.yml is red" \
    "release.yml job wp runs the deploy itself, so the site has two deploy paths" \
    "$(deploys "$scratch/d21" | tr '\n' '|' | sed 's/|$//')"

# d42. A deploy through Cloudflare's Pages action.
copy_tree "$scratch/d42"
edit_wf "$scratch/d42" release.yml "doc['jobs']['wpa'] = {'runs-on': 'ubuntu-latest', 'steps': [{'uses': 'cloudflare/pages-action@v1'}]}"
same "a pages-action step in release.yml is red" \
    "release.yml job wpa runs the deploy itself, so the site has two deploy paths" \
    "$(deploys "$scratch/d42" | tr '\n' '|' | sed 's/|$//')"

# d55. GitHub matches an action's owner in any letter case (#1342 verify
# round 2).
copy_tree "$scratch/d55"
edit_wf "$scratch/d55" release.yml "doc['jobs']['wcap'] = {'runs-on': 'ubuntu-latest', 'steps': [{'uses': 'Cloudflare/wrangler-action@v3'}]}"
same "a wrangler-action step whose owner is capitalized is red" \
    "release.yml job wcap runs the deploy itself, so the site has two deploy paths" \
    "$(deploys "$scratch/d55" | tr '\n' '|' | sed 's/|$//')"

# d56. `wrangler pages publish` is the older name of `pages deploy`.
copy_tree "$scratch/d56"
edit_wf "$scratch/d56" release.yml "doc['jobs']['wpub'] = {'runs-on': 'ubuntu-latest', 'steps': [{'run': 'npx wrangler pages publish site'}]}"
same "a wrangler pages publish step in release.yml is red" \
    "release.yml job wpub runs the deploy itself, so the site has two deploy paths" \
    "$(deploys "$scratch/d56" | tr '\n' '|' | sed 's/|$//')"

# d57. A fourth workflow that calls the deploy, by hand, with a tag.
copy_tree "$scratch/d57"
printf '%s\n' 'name: Redeploy' 'on: workflow_dispatch' 'jobs:' '  redeploy:' \
    '    uses: ./.github/workflows/deploy-site.yml' '    with:' '      ref: v0.1.0' \
    '    secrets: inherit' > "$scratch/d57/.github/workflows/redeploy.yml"
same "a fourth workflow that calls deploy-site.yml is red" \
    "redeploy.yml job redeploy calls deploy-site.yml, so a fourth caller deploys a tree that nothing here holds" \
    "$(deploys "$scratch/d57" | tr '\n' '|' | sed 's/|$//')"

# d47. The wrangler command continued onto a second line is one command to
# the shell (#1342 verify round 1).
copy_tree "$scratch/d47"
edit_wf "$scratch/d47" release.yml "doc['jobs']['wc'] = {'runs-on': 'ubuntu-latest', 'steps': [{'run': 'npx wrangler \\\\\n  pages deploy site\n'}]}"
same "a wrangler deploy continued onto a second line in release.yml is red" \
    "release.yml job wc runs the deploy itself, so the site has two deploy paths" \
    "$(deploys "$scratch/d47" | tr '\n' '|' | sed 's/|$//')"

# d48. A workflow-level queue keyed on the ref that cancels, beside the one
# job-level group (#1342 verify round 1).
copy_tree "$scratch/d48"
edit_wf "$scratch/d48" deploy-site.yml "doc['concurrency'] = {'group': 'deploy-\${{ github.ref }}', 'cancel-in-progress': True}"
same "a deploy-site.yml with a workflow queue per ref that cancels is red" \
    "deploy-site.yml workflow has a concurrency group that is not one constant, so the ci.yml and release.yml deploys do not share one queue|deploy-site.yml workflow can cancel a deploy in progress, so a release deploy can be cancelled and apt/ serves the previous release" \
    "$(deploys "$scratch/d48" | tr '\n' '|' | sed 's/|$//')"

# d44. A ref default that names a branch is still a default: a push to main
# deploys the head of that branch, not its own commit.
copy_tree "$scratch/d44"
edit_wf "$scratch/d44" deploy-site.yml "k = 'on' if 'on' in doc else True; doc[k]['workflow_call']['inputs']['ref']['default'] = 'main'"
same "a deploy-site.yml whose ref defaults to main is red" \
    "deploy-site.yml defaults ref to main, so a push to main deploys that ref and not its own commit" \
    "$(deploys "$scratch/d44" | tr '\n' '|' | sed 's/|$//')"

# d18. A ref default makes every push to main deploy that ref.
copy_tree "$scratch/d18"
edit_wf "$scratch/d18" deploy-site.yml "k = 'on' if 'on' in doc else True; doc[k]['workflow_call']['inputs']['ref']['default'] = 'v0.1.0'"
same "a deploy-site.yml whose ref defaults to a tag is red" \
    "deploy-site.yml defaults ref to v0.1.0, so a push to main deploys that ref and not its own commit" \
    "$(deploys "$scratch/d18" | tr '\n' '|' | sed 's/|$//')"

# d19. With no ref input, the ref: main of release.yml has nowhere to go.
copy_tree "$scratch/d19"
edit_wf "$scratch/d19" deploy-site.yml "k = 'on' if 'on' in doc else True; doc[k]['workflow_call']['inputs'].pop('ref')"
same "a deploy-site.yml with no ref input is red" \
    "deploy-site.yml declares no ref input, so the ref: main that release.yml passes reaches no checkout" \
    "$(deploys "$scratch/d19" | tr '\n' '|' | sed 's/|$//')"

if [ -n "$dep_job" ]; then
    # d25. A deploy that cancels the one in progress.
    copy_tree "$scratch/d25"
    edit_wf "$scratch/d25" deploy-site.yml "doc['jobs']['$dep_job']['concurrency']['cancel-in-progress'] = True"
    same "a deploy with cancel-in-progress: true is red" \
        "deploy-site.yml job $dep_job can cancel a deploy in progress, so a release deploy can be cancelled and apt/ serves the previous release" \
        "$(deploys "$scratch/d25" | tr '\n' '|' | sed 's/|$//')"

    # d26. A deploy in no concurrency group.
    copy_tree "$scratch/d26"
    edit_wf "$scratch/d26" deploy-site.yml "doc['jobs']['$dep_job'].pop('concurrency')"
    same "a deploy with no concurrency group is red" \
        "deploy-site.yml job $dep_job has no concurrency group, so two deploys can run at once and an older one can finish last" \
        "$(deploys "$scratch/d26" | tr '\n' '|' | sed 's/|$//')"

    # d27. A group keyed on the ref splits the two callers into two queues.
    copy_tree "$scratch/d27"
    edit_wf "$scratch/d27" deploy-site.yml "doc['jobs']['$dep_job']['concurrency']['group'] = 'deploy-site-\${{ github.ref }}'"
    same "a deploy whose group is keyed on the ref is red" \
        "deploy-site.yml job $dep_job has a concurrency group that is not one constant, so the ci.yml and release.yml deploys do not share one queue" \
        "$(deploys "$scratch/d27" | tr '\n' '|' | sed 's/|$//')"

    # d32. A concurrency mapping with no group queues nothing.
    copy_tree "$scratch/d32"
    edit_wf "$scratch/d32" deploy-site.yml "doc['jobs']['$dep_job']['concurrency'].pop('group')"
    same "a deploy whose concurrency has no group is red" \
        "deploy-site.yml job $dep_job has a concurrency group that is not one constant, so the ci.yml and release.yml deploys do not share one queue" \
        "$(deploys "$scratch/d32" | tr '\n' '|' | sed 's/|$//')"

    # d33. The group written as a string, which cancels nothing, holds.
    copy_tree "$scratch/d33"
    edit_wf "$scratch/d33" deploy-site.yml "doc['jobs']['$dep_job']['concurrency'] = 'deploy-site'"
    same "a deploy whose concurrency is the one group as a string holds" "" \
        "$(deploys "$scratch/d33" | tr '\n' '|' | sed 's/|$//')"

    # d34. A group with no cancel-in-progress cancels nothing, and holds.
    copy_tree "$scratch/d34"
    edit_wf "$scratch/d34" deploy-site.yml "doc['jobs']['$dep_job']['concurrency'].pop('cancel-in-progress')"
    same "a deploy whose group omits cancel-in-progress holds" "" \
        "$(deploys "$scratch/d34" | tr '\n' '|' | sed 's/|$//')"

    # d40. cancel-in-progress as an expression cancels on some refs.
    copy_tree "$scratch/d40"
    edit_wf "$scratch/d40" deploy-site.yml "doc['jobs']['$dep_job']['concurrency']['cancel-in-progress'] = \"\${{ github.ref != 'refs/heads/main' }}\""
    same "a deploy whose cancel-in-progress is an expression is red" \
        "deploy-site.yml job $dep_job can cancel a deploy in progress, so a release deploy can be cancelled and apt/ serves the previous release" \
        "$(deploys "$scratch/d40" | tr '\n' '|' | sed 's/|$//')"
else
    fail "deploy-site.yml has a job that runs tools/site/deploy-site.sh" \
        "none, so the arms d25 to d27, d32 to d34 and d40 have no job to edit"
fi

if [ -n "$ci_job" ]; then
    # d17. The ci.yml caller passes an empty secrets mapping.
    copy_tree "$scratch/d17"
    edit_wf "$scratch/d17" ci.yml "doc['jobs']['$ci_job']['secrets'] = {}"
    same "a ci.yml deploy that passes secrets: {} is red" \
        "ci.yml job $ci_job passes secrets other than inherit, so the deploy has no Cloudflare token" \
        "$(deploys "$scratch/d17" | tr '\n' '|' | sed 's/|$//')"

    # d22. With no if:, a pull request and a merge group deploy.
    copy_tree "$scratch/d22"
    edit_wf "$scratch/d22" ci.yml "doc['jobs']['$ci_job'].pop('if')"
    same "a ci.yml deploy with no if: is red" \
        "ci.yml job $ci_job has no if:, so a pull request or a merge group runs the deploy" \
        "$(deploys "$scratch/d22" | tr '\n' '|' | sed 's/|$//')"

    # d23. An if: always() deploys on every event.
    copy_tree "$scratch/d23"
    edit_wf "$scratch/d23" ci.yml "doc['jobs']['$ci_job']['if'] = 'always()'"
    same "a ci.yml deploy with if: always() is red" \
        "ci.yml job $ci_job has an if: other than a push to main, so an event other than that push can run the deploy" \
        "$(deploys "$scratch/d23" | tr '\n' '|' | sed 's/|$//')"

    # d24. A deploy that does not wait for the engine tests.
    copy_tree "$scratch/d24"
    edit_wf "$scratch/d24" ci.yml "doc['jobs']['$ci_job']['needs'].remove('engine')"
    same "a ci.yml deploy that does not need engine is red" \
        "ci.yml job $ci_job does not need engine, so it can deploy a commit that failed CI" \
        "$(deploys "$scratch/d24" | tr '\n' '|' | sed 's/|$//')"

    # d24b to d24d. A deploy that does not wait for the site job, for the
    # build job or for the verdict job (#2680). The site job holds the
    # checks that read the assembled site, so a deploy that did not wait for
    # it could publish a site whose pages failed them.
    for left in site build verdict; do
        copy_tree "$scratch/d24-$left"
        edit_wf "$scratch/d24-$left" ci.yml "doc['jobs']['$ci_job']['needs'].remove('$left')"
        same "a ci.yml deploy that does not need $left is red" \
            "ci.yml job $ci_job does not need $left, so it can deploy a commit that failed CI" \
            "$(deploys "$scratch/d24-$left" | tr '\n' '|' | sed 's/|$//')"
    done

    # d28. A caller with a queue of its own.
    copy_tree "$scratch/d28"
    edit_wf "$scratch/d28" ci.yml "doc['jobs']['$ci_job']['concurrency'] = {'group': 'ci-deploy', 'cancel-in-progress': True}"
    same "a ci.yml deploy with a concurrency of its own is red" \
        "ci.yml job $ci_job has a concurrency of its own, so its deploy does not wait in the one deploy-site queue alone" \
        "$(deploys "$scratch/d28" | tr '\n' '|' | sed 's/|$//')"

    # d29. The ci.yml caller names a ref, so a push to main deploys that ref.
    copy_tree "$scratch/d29"
    edit_wf "$scratch/d29" ci.yml "doc['jobs']['$ci_job']['with'] = {'ref': 'v0.1.0'}"
    same "a ci.yml deploy that passes a ref is red" \
        "ci.yml job $ci_job passes ref: v0.1.0, so a push to main deploys that ref and not its own commit" \
        "$(deploys "$scratch/d29" | tr '\n' '|' | sed 's/|$//')"

    # d30. A push to main or a pull request: the condition names both terms
    # and still admits a second event.
    copy_tree "$scratch/d30"
    edit_wf "$scratch/d30" ci.yml "doc['jobs']['$ci_job']['if'] = \"\${{ github.event_name == 'push' && github.ref == 'refs/heads/main' || github.event_name == 'pull_request' }}\""
    same "a ci.yml deploy whose if: adds || another event is red" \
        "ci.yml job $ci_job has an if: other than a push to main, so an event other than that push can run the deploy" \
        "$(deploys "$scratch/d30" | tr '\n' '|' | sed 's/|$//')"

    # d31. always() && the push to main runs the deploy after a gate failed.
    copy_tree "$scratch/d31"
    edit_wf "$scratch/d31" ci.yml "doc['jobs']['$ci_job']['if'] = \"\${{ always() && github.event_name == 'push' && github.ref == 'refs/heads/main' }}\""
    same "a ci.yml deploy whose if: adds always() is red" \
        "ci.yml job $ci_job has an if: other than a push to main, so an event other than that push can run the deploy" \
        "$(deploys "$scratch/d31" | tr '\n' '|' | sed 's/|$//')"

    # d35. Main alone: a hand run on main deploys too.
    copy_tree "$scratch/d35"
    edit_wf "$scratch/d35" ci.yml "doc['jobs']['$ci_job']['if'] = \"\${{ github.ref == 'refs/heads/main' }}\""
    same "a ci.yml deploy whose if: drops the push term is red" \
        "ci.yml job $ci_job has an if: other than a push to main, so an event other than that push can run the deploy" \
        "$(deploys "$scratch/d35" | tr '\n' '|' | sed 's/|$//')"

    # d36. A push alone: a push to any branch deploys.
    copy_tree "$scratch/d36"
    edit_wf "$scratch/d36" ci.yml "doc['jobs']['$ci_job']['if'] = \"\${{ github.event_name == 'push' }}\""
    same "a ci.yml deploy whose if: drops the main term is red" \
        "ci.yml job $ci_job has an if: other than a push to main, so an event other than that push can run the deploy" \
        "$(deploys "$scratch/d36" | tr '\n' '|' | sed 's/|$//')"

    # d37. A deploy that does not wait for the corpus check.
    copy_tree "$scratch/d37"
    edit_wf "$scratch/d37" ci.yml "doc['jobs']['$ci_job']['needs'].remove('headwater')"
    same "a ci.yml deploy that does not need headwater is red" \
        "ci.yml job $ci_job does not need headwater, so it can deploy a commit that failed CI" \
        "$(deploys "$scratch/d37" | tr '\n' '|' | sed 's/|$//')"

    # d38 and d39. !cancelled() runs the deploy after a gate failed, and
    # failure() runs it only then.
    for fn in '!cancelled()' 'failure()'; do
        case "$fn" in '!'*) arm=d38 ;; *) arm=d39 ;; esac
        copy_tree "$scratch/$arm"
        edit_wf "$scratch/$arm" ci.yml "doc['jobs']['$ci_job']['if'] = \"\${{ $fn && github.event_name == 'push' && github.ref == 'refs/heads/main' }}\""
        same "a ci.yml deploy whose if: adds $fn is red" \
            "ci.yml job $ci_job has an if: other than a push to main, so an event other than that push can run the deploy" \
            "$(deploys "$scratch/$arm" | tr '\n' '|' | sed 's/|$//')"
    done

    # d45. A ci.yml ref that names a branch, not only a tag.
    copy_tree "$scratch/d45"
    edit_wf "$scratch/d45" ci.yml "doc['jobs']['$ci_job']['with'] = {'ref': 'develop'}"
    same "a ci.yml deploy that passes a branch as ref is red" \
        "ci.yml job $ci_job passes ref: develop, so a push to main deploys that ref and not its own commit" \
        "$(deploys "$scratch/d45" | tr '\n' '|' | sed 's/|$//')"

    # d46. The negated gate names both terms and runs on every other event
    # (#1342 verify round 1).
    copy_tree "$scratch/d46"
    edit_wf "$scratch/d46" ci.yml "doc['jobs']['$ci_job']['if'] = \"\${{ !(github.event_name == 'push' && github.ref == 'refs/heads/main') }}\""
    same "a ci.yml deploy whose if: negates the push to main is red" \
        "ci.yml job $ci_job has an if: other than a push to main, so an event other than that push can run the deploy" \
        "$(deploys "$scratch/d46" | tr '\n' '|' | sed 's/|$//')"

    # d49. The two terms in the other order hold.
    copy_tree "$scratch/d49"
    edit_wf "$scratch/d49" ci.yml "doc['jobs']['$ci_job']['if'] = \"\${{ github.ref == 'refs/heads/main' && github.event_name == 'push' }}\""
    same "a ci.yml deploy whose if: names the two terms in the other order holds" "" \
        "$(deploys "$scratch/d49" | tr '\n' '|' | sed 's/|$//')"

    # d50. success() is the default status function, so naming it holds.
    copy_tree "$scratch/d50"
    edit_wf "$scratch/d50" ci.yml "doc['jobs']['$ci_job']['if'] = \"\${{ success() && github.event_name == 'push' && github.ref == 'refs/heads/main' }}\""
    same "a ci.yml deploy whose if: adds success() holds" "" \
        "$(deploys "$scratch/d50" | tr '\n' '|' | sed 's/|$//')"

    # d51 to d53. Text outside one ${{ }} makes GitHub read the if: as a
    # string template, which is always true (#1342 verify round 2).
    for arm in d51 d52 d53; do
        case "$arm" in
            d51) cond="\${{ github.event_name == 'push' }} && \${{ github.ref == 'refs/heads/main' }}" ;;
            d52) cond="\${{ github.event_name == 'push' && github.ref == 'refs/heads/main' }} && success()" ;;
            d53) cond="github.event_name == 'push' && \${{ github.ref == 'refs/heads/main' }}" ;;
        esac
        copy_tree "$scratch/$arm"
        edit_wf "$scratch/$arm" ci.yml "doc['jobs']['$ci_job']['if'] = sys.argv[4]" "$cond"
        same "a ci.yml deploy whose if: is a template ($arm) is red" \
            "ci.yml job $ci_job has an if: other than a push to main, so an event other than that push can run the deploy" \
            "$(deploys "$scratch/$arm" | tr '\n' '|' | sed 's/|$//')"
    done

    # d54. The two terms with no ${{ }} at all are an expression, and hold.
    copy_tree "$scratch/d54"
    edit_wf "$scratch/d54" ci.yml "doc['jobs']['$ci_job']['if'] = \"github.event_name == 'push' && github.ref == 'refs/heads/main'\""
    same "a ci.yml deploy whose if: has no \${{ }} holds" "" \
        "$(deploys "$scratch/d54" | tr '\n' '|' | sed 's/|$//')"
else
    fail "ci.yml has a job that calls deploy-site.yml" \
        "none, so the arms d17, d22 to d24, d28 to d31, d35 to d39, d45, d46 and d49 to d54 have no job to edit"
fi

# d9. The APT route as each file that describes it states it (#1339).
same "no file says a build service of Cloudflare deploys the APT repository" "" \
    "$(apt_route "$root" | tr '\n' '|' | sed 's/|$//')"

# d10. The phrase planted in a copy of fetch-apt.sh, wrapped as a comment
# wraps it, so the case can fail.
mkdir -p "$scratch/d10"
printf '%s\n' "$apt_route_files" | while IFS= read -r f; do
    mkdir -p "$scratch/d10/$(dirname "$f")"
    cp "$root/$f" "$scratch/d10/$f"
done
printf '%s\n' '#   The site reaches Cloudflare by one path only, the Cloudflare' \
    '#   Build, so this step reads those assets at build time.' >> "$scratch/d10/tools/site/fetch-apt.sh"
same "fetch-apt.sh that names the Cloudflare build is red" \
    "tools/site/fetch-apt.sh says a build service of Cloudflare deploys the APT repository" \
    "$(apt_route "$scratch/d10" | tr '\n' '|' | sed 's/|$//')"

# d10, the other names of the service (#1408). Each is planted in a fresh copy
# of fetch-apt.sh, wrapped as a comment wraps it, and each is red. The first
# half of each plant goes on one line and the name ends it or starts the next,
# so the break falls inside the phrase where it can.
apt_route_plant() {
    scratch_rm "$scratch/$1"
    mkdir -p "$scratch/$1"
    printf '%s\n' "$apt_route_files" | while IFS= read -r f; do
        mkdir -p "$scratch/$1/$(dirname "$f")"
        cp "$root/$f" "$scratch/$1/$f"
    done
    printf '%s\n' "$2" "$3" >> "$scratch/$1/tools/site/fetch-apt.sh"
    if cmp -s "$root/tools/site/fetch-apt.sh" "$scratch/$1/tools/site/fetch-apt.sh"; then
        echo "the plant changed nothing"
    else
        apt_route "$scratch/$1" | tr '\n' '|' | sed 's/|$//'
    fi
}
apt_route_red="tools/site/fetch-apt.sh says a build service of Cloudflare deploys the APT repository"
same "fetch-apt.sh that says Cloudflare Workers Builds deploys the repository is red" "$apt_route_red" \
    "$(apt_route_plant d10w '#   The repository under apt/ is deployed by Cloudflare Workers' '#   Builds, on each push to main.')"
same "fetch-apt.sh that says Workers Build serves the site is red" "$apt_route_red" \
    "$(apt_route_plant d10b '#   Workers' '#   Build serves the site and the APT repository from this tree.')"
same "fetch-apt.sh that says the Cloudflare Pages build deploys the site is red" "$apt_route_red" \
    "$(apt_route_plant d10p '#   The Cloudflare Pages' '#   build deploys the site, and apt/ with it.')"
same "fetch-apt.sh that says the build service of Cloudflare deploys the repository is red" "$apt_route_red" \
    "$(apt_route_plant d10s '#   The APT repository is deployed by the build service of' '#   Cloudflare from this script.')"

# d11. A line that says what deployed the site BEFORE HW-DR-0097 is history,
# and it is true, so it passes. Two of the five files carry one.
same "fetch-apt.sh that says Cloudflare Workers Builds deployed the site before is green" "" \
    "$(apt_route_plant d11 '#   Cloudflare Workers Builds deployed the site before; it could not' '#   wait for CI.')"

# d12. Present claims that carry a past word or a passive, each red. d12e,
# d12g, d12h and d12k-d12m name the phrase the check read before #1408, and
# d12k-d12m name it as the start of a longer word ("builder", "builders",
# "building"), as the narrow reader's substring match did, so the widened
# reader keeps every line the narrow one caught.
same "a claim that the repository is now deployed by Cloudflare Workers Builds is red" "$apt_route_red" \
    "$(apt_route_plant d12a '#   The APT repository is now deployed by Cloudflare Workers' '#   Builds.')"
same "a claim that the site gets deployed by Cloudflare Workers Builds is red" "$apt_route_red" \
    "$(apt_route_plant d12b '#   The site gets deployed by Cloudflare Workers Builds' '#   from this tree.')"
same "a claim that apt/ is built by the Cloudflare build is red" "$apt_route_red" \
    "$(apt_route_plant d12c '#   apt/ is automatically built by the Cloudflare' '#   build.')"
same "a claim that Cloudflare Workers Builds still deploys the site, as it was set up to, is red" "$apt_route_red" \
    "$(apt_route_plant d12d '#   Cloudflare Workers Builds still deploys the site, as it was' '#   set up to do.')"
same "a claim that the Cloudflare build deploys apt/ before the notes go out is red" "$apt_route_red" \
    "$(apt_route_plant d12e '#   The Cloudflare build deploys apt/ before the release notes' '#   go out.')"
same "a claim that Cloudflare Workers Builds deploy the repository is red" "$apt_route_red" \
    "$(apt_route_plant d12f '#   Cloudflare Workers Builds deploy the APT repository from' '#   this tree.')"

same "a claim that the Cloudflare build has deployed apt/ since #1316 is red" "$apt_route_red" \
    "$(apt_route_plant d12g '#   The Cloudflare build has deployed apt/ since' '#   #1316.')"
same "a claim that the Cloudflare build ships apt/, as it was set up to, is red" "$apt_route_red" \
    "$(apt_route_plant d12h '#   The Cloudflare build ships apt/, as it was set up' '#   to do.')"
same "a claim that Workers Builds has deployed apt/ since #1316 is red" "$apt_route_red" \
    "$(apt_route_plant d12i '#   Cloudflare Workers Builds has deployed apt/ since' '#   #1316.')"
same "a claim split by an initial, Workers Builds, which was added by J. Baxter, deploys apt/, is red" "$apt_route_red" \
    "$(apt_route_plant d12j '#   Workers Builds, which was added in #1316 by J.' '#   Baxter, deploys apt/.')"
same "a claim that the Cloudflare builder deploys apt/ is red" "$apt_route_red" \
    "$(apt_route_plant d12k '#   The Cloudflare builder deploys apt/' '#   from this tree.')"
same "a claim that the Cloudflare builders deploy apt/ is red" "$apt_route_red" \
    "$(apt_route_plant d12l '#   The Cloudflare builders deploy apt/' '#   from this tree.')"
same "a claim that Cloudflare building deploys apt/ is red" "$apt_route_red" \
    "$(apt_route_plant d12m '#   Cloudflare building deploys apt/' '#   from this tree.')"

# d13. A file the reader cannot decode is a finding, and not a file that holds.
mkdir -p "$scratch/d13"
printf '%s\n' "$apt_route_files" | while IFS= read -r f; do
    mkdir -p "$scratch/d13/$(dirname "$f")"
    cp "$root/$f" "$scratch/d13/$f"
done
printf '#   \377\376 not UTF-8\n' >> "$scratch/d13/tools/site/fetch-apt.sh"
same "a route file that is not UTF-8 is reported as unread, not as holding" \
    "tools/site/fetch-apt.sh could not be read, so nothing says whether it names a build service of Cloudflare" \
    "$(apt_route "$scratch/d13" 2>/dev/null | tr '\n' '|' | sed 's/|$//')"

# d6. The called workflow gains a second trigger, so a third deploy path.
copy_tree "$scratch/d6"
if [ -f "$scratch/d6/.github/workflows/deploy-site.yml" ]; then
    edit_wf "$scratch/d6" deploy-site.yml "k = 'on' if 'on' in doc else True; doc[k] = dict(doc[k] or {}); doc[k]['push'] = {'branches': ['main']}"
fi
contains "a deploy-site.yml with a trigger of its own is red" \
    "deploy-site.yml is started by" "$(deploys "$scratch/d6")"

# p1 to p7. The preview of a labelled pull request uploads a version and
# deploys nothing. Each arm applies one shape to a copy and names the line.
pv_job=$(python3 -c '
import sys, yaml
jobs = yaml.safe_load(open(sys.argv[1] + "/.github/workflows/preview-site.yml", encoding="utf-8"))["jobs"]
print(" ".join(k for k, v in jobs.items() if isinstance(v, dict) and "preview-site.sh" in str(v.get("steps"))))
' "$root" 2>/dev/null)
if [ -n "$pv_job" ]; then
    # p1. pull_request_target, which runs with secrets on a fork's pull request.
    copy_tree "$scratch/p1"
    edit_wf "$scratch/p1" preview-site.yml "k = 'on' if 'on' in doc else True; doc[k] = {'pull_request_target': {'types': ['labeled']}}"
    contains "a preview started by pull_request_target is red" \
        "preview-site.yml is started by pull_request_target and not by pull_request alone" "$(deploys "$scratch/p1")"

    # p2. The label term dropped, so every pull request builds a preview.
    copy_tree "$scratch/p2"
    edit_wf "$scratch/p2" preview-site.yml "doc['jobs']['$pv_job']['if'] = 'github.event.pull_request.head.repo.full_name == github.repository'"
    contains "a preview that does not ask for the label is red" \
        "preview-site.yml job $pv_job has an if: other than a labelled pull request" "$(deploys "$scratch/p2")"

    # p3. Every term kept, and an `|| true` that makes the whole always true.
    copy_tree "$scratch/p3"
    edit_wf "$scratch/p3" preview-site.yml "doc['jobs']['$pv_job']['if'] = doc['jobs']['$pv_job']['if'] + ' || true'"
    contains "a preview condition widened by || true is red" \
        "preview-site.yml job $pv_job has an if: other than a labelled pull request" "$(deploys "$scratch/p3")"

    # p4. The self-hosted pool, which no pull request job may reach.
    copy_tree "$scratch/p4"
    edit_wf "$scratch/p4" preview-site.yml "doc['jobs']['$pv_job']['runs-on'] = 'self-hosted'"
    contains "a preview on the self-hosted pool is red" \
        "preview-site.yml job $pv_job runs on self-hosted and not ubuntu-latest" "$(deploys "$scratch/p4")"

    # p5. The preview job runs the production deploy script itself.
    copy_tree "$scratch/p5"
    edit_wf "$scratch/p5" preview-site.yml "doc['jobs']['$pv_job']['steps'].append({'run': 'sh tools/site/deploy-site.sh'})"
    contains "a preview job that runs deploy-site.sh is red" \
        "preview-site.yml job $pv_job runs the deploy itself, so the site has two deploy paths" "$(deploys "$scratch/p5")"
fi

# p6. The preview script gains a deploy, once by wrangler across a backslash
# continuation and once by the production script.
p6_arm() {
    copy_tree "$scratch/p6"
    mkdir -p "$scratch/p6/tools/site"
    cp "$root/tools/site/preview-site.sh" "$scratch/p6/tools/site/"
    printf '%s\n' "$2" >> "$scratch/p6/tools/site/preview-site.sh"
    contains "$1" \
        "tools/site/preview-site.sh runs a deploy, so a preview can move the live site" "$(deploys "$scratch/p6")"
}
p6_arm "a preview script that runs wrangler versions deploy across a continuation is red" 'npx wrangler \
    versions deploy'
p6_arm "a preview script that runs deploy-site.sh is red" 'sh tools/site/deploy-site.sh'

# p7. The scripts as committed, comments naming `wrangler deploy` and the sed
# that reads the pin out of deploy-site.sh included, reach no deploy.
copy_tree "$scratch/p7"
mkdir -p "$scratch/p7/tools/site"
cp "$root/tools/site/preview-site.sh" "$root/tools/site/build-site.sh" "$root/tools/site/unpreview-site.sh" "$scratch/p7/tools/site/"
same "the committed preview, unpreview and build scripts reach no deploy" "" \
    "$(deploys "$scratch/p7" | grep 'runs a deploy' | tr '\n' '|' | sed 's/|$//')"

# u1 to u4. The end of a preview runs with the secrets on a closed pull
# request and checks out the default branch. Each arm applies one shape.
if [ -f "$root/.github/workflows/unpreview-site.yml" ]; then
    # u1. pull_request_target, which hands the secrets to a fork's run.
    copy_tree "$scratch/u1"
    edit_wf "$scratch/u1" unpreview-site.yml "k = 'on' if 'on' in doc else True; doc[k] = {'pull_request_target': {'types': ['closed']}}"
    contains "a preview removal started by pull_request_target is red" \
        "unpreview-site.yml is started by pull_request_target and not by pull_request and workflow_dispatch alone" "$(deploys "$scratch/u1")"

    # u2. The checkout moved to the pull request's head.
    copy_tree "$scratch/u2"
    edit_wf "$scratch/u2" unpreview-site.yml "[s.setdefault('with', {}).update(ref='\${{ github.event.pull_request.head.sha }}') for s in doc['jobs']['unpreview']['steps'] if str(s.get('uses', '')).startswith('actions/checkout')]"
    contains "a preview removal that checks out the pull request is red" \
        "unpreview-site.yml job unpreview checks out \${{ github.event.pull_request.head.sha }} and not the default branch" "$(deploys "$scratch/u2")"

    # u3. The self-hosted pool.
    copy_tree "$scratch/u3"
    edit_wf "$scratch/u3" unpreview-site.yml "doc['jobs']['unpreview']['runs-on'] = 'self-hosted'"
    contains "a preview removal on the self-hosted pool is red" \
        "unpreview-site.yml job unpreview runs on self-hosted and not ubuntu-latest" "$(deploys "$scratch/u3")"

    # u4. The workflow as committed.
    same "the committed preview removal raises nothing" "" \
        "$(deploys "$root" | grep 'unpreview' | tr '\n' '|' | sed 's/|$//')"
fi

# u5. The removal script refuses an alias that is not a pull request number,
# before it reads a pin or reaches wrangler.
for bad in '' 'pr-1545' '0' '01' '15a'; do
    rc=0
    sh "$root/tools/site/unpreview-site.sh" "$bad" >/dev/null 2>&1 || rc=$?
    same "unpreview-site.sh refuses '$bad'" "2" "$rc"
done

# ---------------------------------------------------------------------------
# Step 9's search finds every install line (#1315, clause 10). Step 9 of the
# guide gives one `git grep -nE` search that finds each line to move at a
# release. In #1348 a search narrowed to `v<previous>` missed the tutorial's
# "This installs version X" line, which names the version with no `v`. So this
# group takes the search out of the guide text, and never copies the pattern,
# and runs it over the seven install files.
#
# The expected set is built without the guide's pattern: each line of the
# seven files that names the tag `v<version>` as a fixed string, and each line
# that says `version <version>`, which covers "This installs version X" and
# `--version X`. <version> is the tag that README.md checks out. The search must find every line of that set. It can find more,
# because step 9 says that it also finds lines that you must not change.
# `grep -E` reads the same POSIX extended expression that `git grep -E` reads,
# so the scratch copies need no git repository.
# ---------------------------------------------------------------------------
step9_pages="README.md
docs/tutorials/your-first-governed-corpus.md
site/tutorial/index.html
site/index.html
site/install/index.html
site/install.sh
docs/how-to/wire-headwater-check-into-your-own-workflow.md"

# step9_search ROOT — prints the extended pattern of step 9's search, with
# <previous> replaced by the escaped version that ROOT's README.md checks
# out. Prints nothing when the guide or README.md carries no such line.
step9_search() {
    ver=$(sed -n 's/^git checkout v\([0-9][0-9.]*\)[[:space:]]*$/\1/p' "$1/README.md" 2>/dev/null | head -n 1)
    [ -n "$ver" ] || return 0
    esc=$(printf '%s' "$ver" | sed 's/\./\\./g')
    line=$(awk '/^9\. /{s=1; next} /^[0-9]+\. |^#/{s=0} s' "$1/$guide_rel" 2>/dev/null |
        sed -n "s/^[[:space:]]*git grep -nE '\\(.*\\)'[[:space:]]*\$/\\1/p" |
        head -n 1)
    # Replace each <previous> by shell expansion, which keeps the backslashes
    # that `awk -v` and a sed replacement would each read as escapes.
    while :; do
        case "$line" in
            *"<previous>"*) line="${line%%<previous>*}$esc${line#*<previous>}" ;;
            *) break ;;
        esac
    done
    printf '%s' "$line"
}

# step9_found ROOT PAGE — prints each line of PAGE that step 9's search finds.
step9_found() {
    pat=$(step9_search "$1")
    [ -n "$pat" ] || return 0
    grep -nE -e "$pat" "$1/$2" 2>/dev/null
}

# step9_expected ROOT — prints `<page>:<line>` for each install line of the
# seven files, the expected set above. The judge and the count in s1 both read
# it, so the count is the population the judge holds.
step9_expected() {
    ver=$(sed -n 's/^git checkout v\([0-9][0-9.]*\)[[:space:]]*$/\1/p' "$1/README.md" 2>/dev/null | head -n 1)
    [ -n "$ver" ] || return 0
    for page in $step9_pages; do
        { grep -nF -e "v$ver" "$1/$page"; grep -nF -e "version $ver" "$1/$page"; } 2>/dev/null |
            cut -d: -f1 | LC_ALL=C sort -un | sed "s|^|$page:|"
    done
}

# step9_misses ROOT — prints one finding for each install line the search
# does not find, and one when there is no search or no version to look for.
# Prints nothing when every install line is found.
step9_misses() {
    ver=$(sed -n 's/^git checkout v\([0-9][0-9.]*\)[[:space:]]*$/\1/p' "$1/README.md" 2>/dev/null | head -n 1)
    if [ -z "$ver" ]; then
        echo "README.md has no \`git checkout v<version>\` line, so no install line can be named"
        return 0
    fi
    pat=$(step9_search "$1")
    if [ -z "$pat" ]; then
        echo "step 9 of $guide_rel carries no \`git grep -nE '...'\` search"
        return 0
    fi
    step9_expected "$1" | while IFS= read -r at; do
        page=${at%:*}
        n=${at##*:}
        if ! sed -n "${n}p" "$1/$page" | grep -qE -e "$pat"; then
            echo "$at names release $ver and step 9's search does not find it"
        fi
    done
    # The set is never empty: the README.md line that gives the version names
    # `v<version>` itself, so the search is always held against that line.
}

# step9_copy DIR — a scratch copy of the guide and the seven install files.
step9_copy() {
    scratch_rm "$1"
    for f in "$guide_rel" $step9_pages; do
        mkdir -p "$1/$(dirname "$f")"
        cp "$root/$f" "$1/$f"
    done
}

echo
echo "step 9's search finds every install line"

# s1. The real tree: every install line is found, over a population that is
# not empty.
same "step 9's search finds every line of the seven files that names the release" "" \
    "$(step9_misses "$root" | tr '\n' '|' | sed 's/|$//')"
s1_ver=$(sed -n 's/^git checkout v\([0-9][0-9.]*\)[[:space:]]*$/\1/p' "$root/README.md" | head -n 1)
s1_count=$(step9_expected "$root" | wc -l | tr -d ' ')
if [ -n "$s1_ver" ] && [ "$s1_count" -gt 0 ]; then
    pass "the search is held against $s1_count install lines that name v$s1_ver"
else
    fail "the search is held against a population that is not empty" \
        "README.md checks out \`v$s1_ver\` and $s1_count lines of the seven files name it"
fi

# s1p. Each of the seven files is in the population. A line that only a
# bare-version search finds is planted on one page at a time, under a guide
# narrowed to `v<previous>`, and the finding must name that page. A check that
# dropped a page would pass that page's arm. The arms name the seven files
# themselves, and do not read `step9_pages`, so a page dropped from that list
# does not drop its arm too.
for page in README.md docs/tutorials/your-first-governed-corpus.md site/tutorial/index.html site/index.html site/install/index.html site/install.sh docs/how-to/wire-headwater-check-into-your-own-workflow.md; do
    step9_copy "$scratch/s1p"
    sed "/git grep -nE/s/v?<previous>/v<previous>/" "$root/$guide_rel" > "$scratch/s1p/$guide_rel"
    printf '%s\n' "This installs version $s1_ver of the engine." >> "$scratch/s1p/$page"
    contains "a bare-version install line on $page is in the population" \
        "$page:$(wc -l < "$scratch/s1p/$page" | tr -d ' ') names release $s1_ver" \
        "$(step9_misses "$scratch/s1p" | tr '\n' '|')"
done

# s1w. Every engine tag of the workflow guide is the README's (PR #2697). The
# guide pins the action at `@v<n>` and the engine at `version: v<n>`, twice
# each and once more in its prose, and s1 is green when the search finds the
# lines that name the release. So one line left on the previous release, which
# names another version, was no miss. This reads the two forms alone: a line of
# history such as "Engine v0.4.1 and later" has neither.
workflow_guide_rel=docs/how-to/wire-headwater-check-into-your-own-workflow.md
# workflow_tags ROOT — prints `<line>:<tag>` for each pin of the two forms.
workflow_tags() {
    grep -n -o -E '(integrations/headwater-[a-z]+@|`@|version: )v[0-9][0-9.]*[0-9]' "$1/$workflow_guide_rel" |
        sed -E 's/^([0-9]+):.*(v[0-9][0-9.]*[0-9])$/\1:\2/'
}
# workflow_tag_misses ROOT VERSION — prints one line for each pin that is not v<VERSION>.
workflow_tag_misses() {
    workflow_tags "$1" | awk -F: -v want="v$2" -v rel="$workflow_guide_rel" \
        '$2 != want { print rel ":" $1 " pins " $2 ", and README.md checks out " want }'
}
s1w_count=$(workflow_tags "$root" | wc -l | tr -d ' ')
if [ "$s1w_count" -gt 0 ]; then
    same "each of the $s1w_count engine tags of the workflow guide is the release README.md checks out" "" \
        "$(workflow_tag_misses "$root" "$s1_ver" | tr '\n' '|' | sed 's/|$//')"
else
    fail "each engine tag of the workflow guide is the release README.md checks out" \
        "the guide has no \`@v<n>\` and no \`version: v<n>\`, so the case read nothing"
fi
step9_copy "$scratch/s1w"
s1w_line=$(grep -n -m1 '^[[:space:]]*version: v' "$root/$workflow_guide_rel" | cut -d: -f1)
sed "${s1w_line:-0}s/version: v[0-9][0-9.]*[0-9]/version: v0.0.0/" "$root/$workflow_guide_rel" > "$scratch/s1w/$workflow_guide_rel" 2>/dev/null
if cmp -s "$root/$workflow_guide_rel" "$scratch/s1w/$workflow_guide_rel"; then
    fail "one \`version:\` line of the workflow guide left on another release is red" "the plant changed nothing in the guide"
else
    same "one \`version:\` line of the workflow guide left on another release is red" \
        "$workflow_guide_rel:$s1w_line pins v0.0.0, and README.md checks out v$s1_ver" \
        "$(workflow_tag_misses "$scratch/s1w" "$s1_ver" | tr '\n' '|' | sed 's/|$//')"
fi

# s2. The #1348 search: narrowed to `v<previous>`, it misses the tutorial's
# "This installs version X" line, and the group is red.
step9_copy "$scratch/s2"
sed "/git grep -nE/s/v?<previous>/v<previous>/" "$root/$guide_rel" > "$scratch/s2/$guide_rel"
if cmp -s "$root/$guide_rel" "$scratch/s2/$guide_rel"; then
    fail "a search narrowed to v<previous> is red" "the plant changed nothing in the guide"
else
    contains "a search narrowed to v<previous> misses the tutorial's \"This installs version\" line and is red" \
        "docs/tutorials/your-first-governed-corpus.md:" "$(step9_misses "$scratch/s2" | tr '\n' '|')"
fi

# s3. A guide with no step-9 search is red, never skipped.
step9_copy "$scratch/s3"
grep -v "^[[:space:]]*git grep -nE '" "$root/$guide_rel" > "$scratch/s3/$guide_rel"
same "a guide with no step-9 search is red" \
    "step 9 of $guide_rel carries no \`git grep -nE '...'\` search" \
    "$(step9_misses "$scratch/s3" | tr '\n' '|' | sed 's/|$//')"

# s4. An install line in a new form is found by the search, and the group
# stays green with it.
step9_copy "$scratch/s4"
printf '%s\n' "cargo install headwater-cli --git https://github.com/headwater-ai/headwater --tag v$s1_ver --locked" \
    "wget https://github.com/headwater-ai/headwater/releases/download/v$s1_ver/SHA256SUMS" \
    >> "$scratch/s4/docs/tutorials/your-first-governed-corpus.md"
contains "an install line planted as \`--tag v<version>\` is found by the search" \
    "--tag v$s1_ver --locked" \
    "$(step9_found "$scratch/s4" docs/tutorials/your-first-governed-corpus.md | tr '\n' '|')"
contains "an install line planted as \`/download/v<version>/\` is found by the search" \
    "/download/v$s1_ver/SHA256SUMS" \
    "$(step9_found "$scratch/s4" docs/tutorials/your-first-governed-corpus.md | tr '\n' '|')"
same "the tree with both planted lines is green" "" \
    "$(step9_misses "$scratch/s4" | tr '\n' '|' | sed 's/|$//')"

# s4v. `cargo install headwater-cli --version X` names the release with no `v`.
# It is in the population, so a guide narrowed to `v<previous>` is red on it.
step9_copy "$scratch/s4v"
sed "/git grep -nE/s/v?<previous>/v<previous>/" "$root/$guide_rel" > "$scratch/s4v/$guide_rel"
printf '%s\n' "cargo install headwater-cli --version $s1_ver --locked" >> "$scratch/s4v/README.md"
contains "an install line planted as \`--version <version>\` is in the population" \
    "README.md:$(wc -l < "$scratch/s4v/README.md" | tr -d ' ') names release $s1_ver" \
    "$(step9_misses "$scratch/s4v" | tr '\n' '|')"

# s5. README.md with no `git checkout v<version>` line names no release, and
# that is red too.
step9_copy "$scratch/s5"
grep -v '^git checkout v' "$root/README.md" > "$scratch/s5/README.md"
same "a README.md with no checkout line is red" \
    "README.md has no \`git checkout v<version>\` line, so no install line can be named" \
    "$(step9_misses "$scratch/s5" | tr '\n' '|' | sed 's/|$//')"

# s6. The search is read from step 9 alone. A guide that moves it under a
# later heading, out of step 9, is red, as a guide with no search is.
step9_copy "$scratch/s6"
{
    grep -v "^[[:space:]]*git grep -nE '" "$root/$guide_rel"
    printf '\n## Moved\n\n'
    grep "^[[:space:]]*git grep -nE '" "$root/$guide_rel"
} > "$scratch/s6/$guide_rel"
same "a guide whose search is outside step 9 is red" \
    "step 9 of $guide_rel carries no \`git grep -nE '...'\` search" \
    "$(step9_misses "$scratch/s6" | tr '\n' '|' | sed 's/|$//')"

# s7. A new numbered step ends step 9 too, and not only a heading. A step 10
# inserted before the search line puts the search in step 10, which is red.
step9_copy "$scratch/s7"
awk '/^[[:space:]]*git grep -nE '"'"'/ && !done { print "10. **A new step.**"; print ""; done = 1 } { print }' \
    "$root/$guide_rel" > "$scratch/s7/$guide_rel"
same "a guide whose search follows a new step 10 is red" \
    "step 9 of $guide_rel carries no \`git grep -nE '...'\` search" \
    "$(step9_misses "$scratch/s7" | tr '\n' '|' | sed 's/|$//')"

# ---------------------------------------------------------------------------
# The guide traces to what holds step 1 (#1315).
#
# Step 1 says that each internal crate under `[workspace.dependencies]` names
# the `[workspace.package]` version, and that a test in `publish_order.rs`
# holds it. The account of that invariant is this guide, so its front matter
# carries a `traces_to` edge to the test and to the manifest table, and each
# edge carries a `verified_revision`. `governs` is the wrong edge: the guide
# does not rule the manifest, and HW-DR-0023 governs it already.
#
# This group holds what the front matter says: both paths are named, and each
# entry carries a `verified_revision`. It does not hold what `headwater check`
# does with the revision. That check, `relation.target.suspect`, compares the
# revision with the target's content and warns on the guide when the target
# changes, and an edge with no revision gives it nothing to compare. This
# suite does not run the engine, so it does not test that rule.
#
# The judge reads an entry in both forms the engine accepts: a bare path, and
# a mapping whose `to` names the path. A bare path carries no revision, so it
# is red on the second line below.
#
# trace_misses GUIDE — for each path below, in this order, prints
# `traces_to does not name <path>` when no entry of the `traces_to` list of
# GUIDE's front matter names it, and `traces_to <path> carries no
# verified_revision` when the entry that names it has none. It prints one line
# naming the fault when the front matter does not parse, and nothing when both
# paths are named and pinned.
trace_required='engine/crates/cli/tests/publish_order.rs engine/Cargo.toml'
trace_misses_py='
import posixpath, sys, yaml
text = open(sys.argv[1], encoding="utf-8").read()
parts = text.split("\n---\n", 1)
if not text.startswith("---\n") or len(parts) < 2:
    print("the guide has no front matter")
    sys.exit(0)
try:
    meta = yaml.safe_load(parts[0][4:]) or {}
except yaml.YAMLError as e:
    print("the front matter does not parse: %s" % str(e).replace("\n", " "))
    sys.exit(0)
rel = meta.get("relations") or {}
entries = rel.get("traces_to") or [] if isinstance(rel, dict) else []
if not isinstance(entries, list):
    entries = [entries]
named = {}
for entry in entries:
    # The engine reads `./x` and `x` as one path, so the judge does too.
    if isinstance(entry, str):
        named.setdefault(posixpath.normpath(entry), None)
    elif isinstance(entry, dict) and isinstance(entry.get("to"), str):
        to = posixpath.normpath(entry["to"])
        rev = entry.get("verified_revision")
        named[to] = rev if isinstance(rev, str) and rev.startswith("sha256:") else named.get(to)
for path in sys.argv[2:]:
    if path not in named:
        print("traces_to does not name %s" % path)
    elif named[path] is None:
        print("traces_to %s carries no verified_revision" % path)
'
trace_misses() {
    # shellcheck disable=SC2086
    python3 -c "$trace_misses_py" "$1" $trace_required
}

echo
echo "the guide traces to what holds step 1"

# t1. The real guide names both paths, and each path is a file in the tree.
same "the guide's traces_to names publish_order.rs and engine/Cargo.toml" "" \
    "$(trace_misses "$root/$guide_rel" | tr '\n' '|' | sed 's/|$//')"
for path in $trace_required; do
    if [ -f "$root/$path" ]; then
        pass "the traces_to target $path is a file in the tree"
    else
        fail "the traces_to target $path is a file in the tree" "no file at $path"
    fi
done

# t2. A guide with one path removed is red, and the finding names that path
# and only that path. The arms name the two paths themselves and do not read
# `trace_required`, so a path dropped from that list does not drop its arm too.
mkdir -p "$scratch/t2"

# trace_drop PATH WHAT GUIDE — GUIDE with the entry `- to: PATH` changed:
# WHAT is `entry` to remove the entry and its revision line, `revision` to
# remove the revision line alone, and `bare` to write the entry as a bare path
# with no revision.
trace_drop() {
    awk -v p="$1" -v what="$2" '
        skip && /^[[:space:]]*verified_revision:/ { skip = 0; next }
        { skip = 0 }
        { f = $NF; while (f ~ /^\.\//) f = substr(f, 3) }
        $0 ~ "^[[:space:]]*- to: " && f == p {
            if (what == "entry") { skip = 1; next }
            if (what == "revision") { skip = 1; print; next }
            if (what == "bare") { sub(/- to: /, "- "); skip = 1; print; next }
        }
        { print }' "$3"
}

for path in engine/crates/cli/tests/publish_order.rs engine/Cargo.toml; do
    trace_drop "$path" entry "$root/$guide_rel" > "$scratch/t2/guide.md"
    if cmp -s "$root/$guide_rel" "$scratch/t2/guide.md"; then
        fail "a guide whose traces_to drops $path is red" "the plant changed nothing in the guide"
    else
        same "a guide whose traces_to drops $path is red" \
            "traces_to does not name $path" \
            "$(trace_misses "$scratch/t2/guide.md" | tr '\n' '|' | sed 's/|$//')"
    fi
done

# t3. The same two paths under `governs` and not `traces_to` are red on both.
sed 's/^\([[:space:]]*\)traces_to:/\1governs:/' "$root/$guide_rel" > "$scratch/t2/guide.md"
if cmp -s "$root/$guide_rel" "$scratch/t2/guide.md"; then
    fail "a guide that governs the two paths in place of traces_to is red" "the plant changed nothing in the guide"
else
    same "a guide that governs the two paths in place of traces_to is red" \
        "traces_to does not name engine/crates/cli/tests/publish_order.rs|traces_to does not name engine/Cargo.toml" \
        "$(trace_misses "$scratch/t2/guide.md" | tr '\n' '|' | sed 's/|$//')"
fi

# t4. A third traces_to entry beside the two is green: the group requires the
# two paths and does not fix the whole list.
sed 's|^\([[:space:]]*\)- to: \(\./\)*engine/Cargo.toml[[:space:]]*$|\1- to: engine/crates/cli/Cargo.toml\
&|' "$root/$guide_rel" > "$scratch/t2/guide.md"
if cmp -s "$root/$guide_rel" "$scratch/t2/guide.md"; then
    fail "a guide that traces to a third path beside the two is green" "the plant changed nothing in the guide"
else
    same "a guide that traces to a third path beside the two is green" "" \
        "$(trace_misses "$scratch/t2/guide.md" | tr '\n' '|' | sed 's/|$//')"
fi

# t5. An entry that only contains a path is not that path. A guide that
# traces to `engine/Cargo.toml.orig` in place of the manifest is red.
sed 's|^\([[:space:]]*- to: \(\./\)*engine/Cargo.toml\)[[:space:]]*$|\1.orig|' "$root/$guide_rel" > "$scratch/t2/guide.md"
if cmp -s "$root/$guide_rel" "$scratch/t2/guide.md"; then
    fail "a guide that traces to engine/Cargo.toml.orig in place of the manifest is red" "the plant changed nothing in the guide"
else
    same "a guide that traces to engine/Cargo.toml.orig in place of the manifest is red" \
        "traces_to does not name engine/Cargo.toml" \
        "$(trace_misses "$scratch/t2/guide.md" | tr '\n' '|' | sed 's/|$//')"
fi

# t6. A guide with no front matter is red, never skipped.
grep -v '^---$' "$root/$guide_rel" > "$scratch/t2/guide.md"
same "a guide with no front matter is red" "the guide has no front matter" \
    "$(trace_misses "$scratch/t2/guide.md" | tr '\n' '|' | sed 's/|$//')"

# t7. An entry that names its path and carries no `verified_revision` is red,
# and the finding names that path alone. The arms name the paths themselves.
for path in engine/crates/cli/tests/publish_order.rs engine/Cargo.toml; do
    trace_drop "$path" revision "$root/$guide_rel" > "$scratch/t2/guide.md"
    if cmp -s "$root/$guide_rel" "$scratch/t2/guide.md"; then
        fail "a guide whose $path entry has no verified_revision is red" "the plant changed nothing in the guide"
    else
        same "a guide whose $path entry has no verified_revision is red" \
            "traces_to $path carries no verified_revision" \
            "$(trace_misses "$scratch/t2/guide.md" | tr '\n' '|' | sed 's/|$//')"
    fi
done

# t8. A bare path is an entry the engine reads, so the judge reads it as
# naming the path, and it is red only because it carries no revision.
trace_drop engine/Cargo.toml bare "$root/$guide_rel" > "$scratch/t2/guide.md"
if cmp -s "$root/$guide_rel" "$scratch/t2/guide.md"; then
    fail "a bare-path entry names its path and is red for its missing revision" "the plant changed nothing in the guide"
else
    same "a bare-path entry names its path and is red for its missing revision" \
        "traces_to engine/Cargo.toml carries no verified_revision" \
        "$(trace_misses "$scratch/t2/guide.md" | tr '\n' '|' | sed 's/|$//')"
fi

# t10. The engine reads `./engine/Cargo.toml` as `engine/Cargo.toml`, so a
# pinned entry written with `./` names the manifest and is green. The plant
# writes the entry with `./` whatever form the guide uses.
sed 's|^\([[:space:]]*- to: \)\(\./\)*engine/Cargo.toml[[:space:]]*$|\1./engine/Cargo.toml|' "$root/$guide_rel" > "$scratch/t2/guide.md"
if ! grep -q '^[[:space:]]*- to: \./engine/Cargo\.toml$' "$scratch/t2/guide.md"; then
    fail "a pinned entry written as ./engine/Cargo.toml names the manifest" "the plant wrote no ./engine/Cargo.toml entry"
else
    same "a pinned entry written as ./engine/Cargo.toml names the manifest" "" \
        "$(trace_misses "$scratch/t2/guide.md" | tr '\n' '|' | sed 's/|$//')"
fi

# t9. A revision that is not a `sha256:` digest is no revision.
awk 'pin && /verified_revision:/ { sub(/sha256:[0-9a-f]*/, "pending") } { pin = ($0 ~ /- to: (\.\/)*engine\/Cargo.toml$/); print }' \
    "$root/$guide_rel" > "$scratch/t2/guide.md"
if cmp -s "$root/$guide_rel" "$scratch/t2/guide.md"; then
    fail "a revision that is not a sha256 digest is red" "the plant changed nothing in the guide"
else
    same "a revision that is not a sha256 digest is red" \
        "traces_to engine/Cargo.toml carries no verified_revision" \
        "$(trace_misses "$scratch/t2/guide.md" | tr '\n' '|' | sed 's/|$//')"
fi

# ---------------------------------------------------------------------------
# The tag rule for `headwater/standard` (#2270). The owner ruled on #2270,
# refining the ruling on #2023, that a package version stays untagged when it
# adds rules that an engine inside its `requires_engine` floor does not run,
# and that every other version gets a tag, because a tag on such a version lets
# it install on an engine that skips its rules (PR #2245). Nothing else reads
# that sentence, so a guide that loses it, or loses the link to the ruling,
# passes every other group.
#
# tag_rule_misses FILE — prints one line for each part of the rule FILE lacks:
# the rule, the reason, and a link to the ruling.
tag_rule_misses() {
    grep -q 'Leave a `headwater/standard` version untagged when it adds rules that an engine inside its `requires_engine` floor does not run, and tag every other version' "$1" \
        || echo "the guide does not say which headwater/standard versions stay untagged"
    grep -q 'install on an engine that skips some of its rules' "$1" \
        || echo "the guide does not give the reason for the tag rule"
    grep -q 'issues/2270#issuecomment-7455323754' "$1" \
        || echo "the guide does not link the ruling on #2270"
}

echo
echo "the guide says which headwater/standard versions get a tag"

same "the guide states the tag rule, its reason and the ruling" "" \
    "$(tag_rule_misses "$root/$guide_rel" | tr '\n' '|' | sed 's/|$//')"

mkdir -p "$scratch/tr"
grep -v 'Leave a `headwater/standard` version untagged' "$root/$guide_rel" > "$scratch/tr/guide.md"
same "a guide without the tag rule is red for the rule, the reason and the link" \
    "the guide does not say which headwater/standard versions stay untagged|the guide does not give the reason for the tag rule|the guide does not link the ruling on #2270" \
    "$(tag_rule_misses "$scratch/tr/guide.md" | tr '\n' '|' | sed 's/|$//')"

sed 's/issues\/2270#issuecomment-7455323754/issues\/2270/g' "$root/$guide_rel" > "$scratch/tr/guide.md"
same "a guide that keeps the rule and drops the ruling link is red for the link alone" \
    "the guide does not link the ruling on #2270" \
    "$(tag_rule_misses "$scratch/tr/guide.md" | tr '\n' '|' | sed 's/|$//')"

# ---------------------------------------------------------------------------
# The two pull requests of a release, and the one branch a release branch
# merges (#2431). A release that pins its own tag cannot merge, because groups
# 4b, 6 and 13b of `tools/repo/readme-fixtures.sh` read the tag a page names
# and the advisory check is required with no merge queue (HW-PD-0030): the
# first form of #2482 (v0.13.0) did that. The v0.12.0 release branch merged
# the head of #2421 and met it again as an add/add conflict in #2427. Nothing
# else reads these sentences, so a guide that loses one passes every other
# group.
#
# two_pr_misses FILE — prints one line for each part FILE lacks: the
# two-pull-request rule, its reason, and the rule that a release branch merges
# only `main`, with its reason.
two_pr_misses() {
    grep -q '^### A release is two pull requests$' "$1" \
        || echo "the guide does not state that a release is two pull requests"
    grep -q 'So a release pull request that names its own tag can never merge' "$1" \
        || echo "the guide does not give the reason for the two pull requests"
    grep -q 'A release branch merges only `main`, never the head of an open pull request' "$1" \
        || echo "the guide does not say that a release branch merges only main"
    grep -q 'merged the head of #2421, and #2427 then met the same files again as an add/add conflict' "$1" \
        || echo "the guide does not give the reason a release branch merges only main"
}

echo
echo "the guide says a release is two pull requests, and a release branch merges only main"

same "the guide states the two pull requests, the merge rule and the reason for each" "" \
    "$(two_pr_misses "$root/$guide_rel" | tr '\n' '|' | sed 's/|$//')"

mkdir -p "$scratch/tp"
grep -v '^### A release is two pull requests$' "$root/$guide_rel" > "$scratch/tp/guide.md"
same "a guide without the two-pull-request heading is red for that alone" \
    "the guide does not state that a release is two pull requests" \
    "$(two_pr_misses "$scratch/tp/guide.md" | tr '\n' '|' | sed 's/|$//')"
sed 's/So a release pull request that names its own tag can never merge\.//' "$root/$guide_rel" > "$scratch/tp/guide.md"
same "a guide that drops the reason for the two pull requests is red for the reason alone" \
    "the guide does not give the reason for the two pull requests" \
    "$(two_pr_misses "$scratch/tp/guide.md" | tr '\n' '|' | sed 's/|$//')"
grep -v 'A release branch merges only `main`' "$root/$guide_rel" > "$scratch/tp/guide.md"
same "a guide without the merge rule is red for the rule and its reason" \
    "the guide does not say that a release branch merges only main|the guide does not give the reason a release branch merges only main" \
    "$(two_pr_misses "$scratch/tp/guide.md" | tr '\n' '|' | sed 's/|$//')"

echo
echo "$passed passed, $failed failed"
[ "$failed" -eq 0 ]
