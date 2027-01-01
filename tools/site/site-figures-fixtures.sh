#!/bin/sh
# What holds the figures a person typed on a hand-built page.
#
# `tools/site/refresh-figures.sh` fills every `data-figure` element when the
# site is published, and the tutorial page is rendered from its document. The
# review of #1489 read every hand-built page for a number outside those two,
# and found three that move when the repository moves and that nothing held:
#
#   1. The engine release, as `vX.Y.Z` or `version X.Y.Z`, on `site/index.html`,
#      `site/install/index.html` and `site/proof/index.html`. It must be the
#      release that `README.md` checks out (`git checkout vX.Y.Z`), which is
#      the line a release moves first. Step 9 of the release guide finds these
#      lines, and `tools/repo/release-guide-fixtures.sh` holds that its search
#      finds them, but nothing failed when a page still named the previous
#      release. `site/proof/index.html` was outside that search entirely.
#   2. The Rust floor that `site/install/index.html` states for a build from
#      source. It must be `rust-version` in `engine/Cargo.toml`.
#   3. The two platforms the pages name, "Linux x86_64" and "macOS on Apple
#      silicon". Each must be a target of the matrix in
#      `.github/workflows/release.yml`.
#   4. The system versions `site/install/index.html` states, each against the
#      job that runs on it:
#      - "Debian N or later and Ubuntu X.Y or later" for the APT lines. Each of
#        `debian:N` and `ubuntu:X.Y` must be an image of the flow-style
#        `image: [...]` matrix in `.github/workflows/readme-apt.yml`, the same
#        source that group 12 of `tools/repo/readme-fixtures.sh` holds the
#        README's copy of this sentence to, so the two cannot drift apart.
#      - "On Debian N" for the `.deb` file route. `debian:N`, or the codename
#        of release N, must be an image of the `smoke-apt` matrix in
#        `.github/workflows/release.yml`.
#      - "glibc X.Y or later" for the gnu archive. It must be the glibc of the
#        `runner:` of the `x86_64-unknown-linux-gnu` row of that matrix, read
#        from the table in `runner_glibc` below. A runner the table does not
#        know is a finding, never a pass.
#
# It also holds the survey output that `site/index.html` quotes (#2779). The
# block of the class `quotes-survey` must be, line for line, what
# `headwater survey` prints over `tools/site/fixtures/survey-sample/`, and each
# bold name in the annotations beside it must be the start of a line of that
# output. The sample is the ten files that #2768 lists. That directory holds
# nothing else, because the page and the output count the files, and this
# header is where the sample is explained.
#
# The survey block of `site/outdated-docs/index.html` is held the same way,
# over a sample of two files that `replaced` below writes (#2782). One of the
# two says that it replaces the other, and the other says nothing.
#
# The survey block of `site/decision-records/index.html` is held the same way,
# over a sample of three files that `records` below writes (#2823). That sample
# also has a dead image, a dead HTML link and a dead link in a block quote,
# because the page says that the survey reads none of the three. No case holds
# the other blocks of that page.
#
# `site/docs-for-ai-agents/index.html` shows a record, the rule file that
# `headwater generate` writes for it, the path of that file for each of three
# agent tools, and the output of `generate --check` after an edit. `rulefiles`
# below runs the engine over that record with the package of this checkout, and
# `ruled` compares the page with the result (#2782).
#
# `site/index.html` says what a commit does when one of two records says that it
# replaced the other, or was replaced, and the other does not say so. `pairs`
# below runs `check --strict` over nine pairs of records with the package of
# this checkout. The same page says which links the check reads, and `linked`
# runs the check over a dead link of each form. `promised` holds the sentences
# that the two stand behind (#2822). No case here holds what that page says
# about the links that the survey does not read, or about which generated files
# need a declaration.
#
# The engine here is the one of this checkout, and a visitor installs the last
# release. So a change to what the engine prints changes the page in the same pull
# request, and until the next release the page shows the newer words.
#
# The review record under `docs/reviews/` names this file for each of them,
# and names what holds every other figure on the nine pages of that date.
#
# Run it from anywhere:
#     sh tools/site/site-figures-fixtures.sh
#
# It needs no browser. The cases of the tutorial's fixed date, of the
# survey output, of the rule files and of the one-sided replacements need a
# built engine of either profile, and the rest need none. It writes only under `mktemp -d`.

set -u

root=$(cd "$(dirname "$0")/../.." && pwd)
pages="site/index.html site/install/index.html site/proof/index.html"

# apt_floor PAGE — the oldest Debian and the oldest Ubuntu the install page
# names for the APT lines, one per line, as `debian:N` and `ubuntu:X.Y`.
# Nothing when the sentence is gone. The grammar is `readme_apt_floor` of
# `tools/repo/readme-fixtures.sh`, with the page's wording.
apt_floor() {
    sed -n 's/.*These lines run on Debian \([0-9][0-9]*\) or later and Ubuntu \([0-9][0-9]*\.[0-9][0-9]*\) or later.*/debian:\1\
ubuntu:\2/p' "$1" 2>/dev/null | head -n 2
}

# matrix_images WORKFLOW — every image of a flow-style `image: [...]` matrix
# line, one per line, without quotes. The grammar is `readme_apt_images` of
# `tools/repo/readme-fixtures.sh`.
matrix_images() {
    sed -n 's/^[ \t]*image:[ \t]*\[\(.*\)\][ \t]*$/\1/p' "$1" 2>/dev/null |
        tr ',' '\n' | tr -d "\"' \t" | sed '/^$/d'
}

# debian_codename N — the codename of Debian release N, or nothing.
debian_codename() {
    case "$1" in
    10) echo buster ;;
    11) echo bullseye ;;
    12) echo bookworm ;;
    13) echo trixie ;;
    esac
}

# runner_glibc RUNNER — the glibc of a GitHub-hosted runner image, or nothing
# for one this table does not know. Ubuntu 22.04 ships glibc 2.35 and Ubuntu
# 24.04 ships glibc 2.39.
runner_glibc() {
    case "$1" in
    ubuntu-22.04) echo 2.35 ;;
    ubuntu-24.04) echo 2.39 ;;
    esac
}

# audit ROOT — prints one finding per figure that disagrees with its source,
# and one when a source or the population is missing. Prints nothing when
# every figure agrees.
audit() {
    tag=$(sed -n 's/^git checkout v\([0-9][0-9.]*\)[[:space:]]*$/\1/p' "$1/README.md" 2>/dev/null | head -n 1)
    if [ -z "$tag" ]; then
        echo "README.md has no \`git checkout v<version>\` line, so no release can be held"
    else
        named=0
        for page in $pages; do
            if [ ! -f "$1/$page" ]; then
                echo "$page is not there"
                continue
            fi
            for found in $(grep -noE 'v[0-9]+\.[0-9]+\.[0-9]+|[Vv]ersion `?[0-9]+\.[0-9]+\.[0-9]+' "$1/$page" |
                sed 's/[Vv]ersion `\{0,1\}/v/' | tr -d ' '); do
                named=$((named + 1))
                line=${found%%:*}
                version=${found#*:v}
                if [ "$version" != "$tag" ]; then
                    echo "$page:$line names release $version, and README.md checks out v$tag"
                fi
            done
        done
        # A count of zero is not agreement. A page that lost every release
        # line, or a pattern that matches nothing, would print no finding.
        if [ "$named" -eq 0 ]; then
            echo "no page of $pages names a release, so nothing was held"
        fi
    fi

    floor=$(sed -n 's/^rust-version = "\([0-9.]*\)".*/\1/p' "$1/engine/Cargo.toml" 2>/dev/null | head -n 1)
    stated=$(grep -oE 'toolchain at [0-9]+\.[0-9]+' "$1/site/install/index.html" 2>/dev/null | head -n 1 | sed 's/toolchain at //')
    if [ -z "$floor" ] || [ -z "$stated" ]; then
        echo "the Rust floor is not stated in both engine/Cargo.toml ($floor) and site/install/index.html ($stated)"
    elif [ "$floor" != "$stated" ]; then
        echo "site/install/index.html states Rust $stated, and engine/Cargo.toml declares rust-version $floor"
    fi

    for pair in "Linux x86_64:x86_64-unknown-linux-musl" "macOS on Apple silicon:aarch64-apple-darwin"; do
        words=${pair%%:*}
        target=${pair#*:}
        if grep -qF "$words" "$1/site/index.html" "$1/site/install/index.html" 2>/dev/null &&
            ! grep -qE "target: $target\$" "$1/.github/workflows/release.yml" 2>/dev/null; then
            echo "the pages name \"$words\", and .github/workflows/release.yml builds no $target"
        fi
    done

    install="$1/site/install/index.html"
    release="$1/.github/workflows/release.yml"

    # The APT floor, against the matrix that runs the APT lines.
    floor=$(apt_floor "$install")
    if [ -z "$floor" ]; then
        echo "site/install/index.html names no Debian and Ubuntu floor for the APT lines, so nothing was held"
    fi
    images=$(matrix_images "$1/.github/workflows/readme-apt.yml")
    if [ -z "$images" ]; then
        echo ".github/workflows/readme-apt.yml names no image in a matrix"
    fi
    for img in $floor; do
        if ! printf '%s\n' "$images" | grep -qxF "$img"; then
            case "$img" in
            debian:*) echo "site/install/index.html states Debian ${img#debian:} or later, and $img is not an image of .github/workflows/readme-apt.yml" ;;
            *) echo "$img is the floor site/install/index.html states, and not an image of .github/workflows/readme-apt.yml" ;;
            esac
        fi
    done

    # Debian N for the .deb file route, against the smoke-apt matrix.
    deb=$(sed -n 's/.*On Debian \([0-9][0-9]*\) the lines above.*/\1/p' "$install" 2>/dev/null | head -n 1)
    if [ -z "$deb" ]; then
        echo "site/install/index.html names no Debian release for the .deb file route, so nothing was held"
    else
        smoke=$(matrix_images "$release")
        code=$(debian_codename "$deb")
        if ! printf '%s\n' "$smoke" | grep -qxF "debian:$deb" &&
            { [ -z "$code" ] || ! printf '%s\n' "$smoke" | grep -qxF "debian:$code"; }; then
            echo "site/install/index.html names Debian $deb, and the smoke-apt matrix of .github/workflows/release.yml runs neither debian:$deb nor debian:${code:-<codename>}"
        fi
    fi

    # The glibc floor of the gnu archive, against the runner that builds it.
    glibc=$(grep -oE 'needs glibc [0-9]+\.[0-9]+ or later' "$install" 2>/dev/null | head -n 1 | sed 's/needs glibc \([0-9.]*\) or later/\1/')
    runner=$(sed -n '/target: x86_64-unknown-linux-gnu$/{n;s/^[ \t]*runner:[ \t]*\([^ \t]*\).*/\1/p;}' "$release" 2>/dev/null | head -n 1)
    if [ -z "$glibc" ]; then
        echo "site/install/index.html states no glibc floor for the gnu archive, so nothing was held"
    elif [ -z "$runner" ]; then
        echo ".github/workflows/release.yml has no runner for x86_64-unknown-linux-gnu, so glibc $glibc is held by nothing"
    else
        has=$(runner_glibc "$runner")
        if [ -z "$has" ]; then
            echo "site/install/index.html states glibc $glibc, and the gnu archive is built on $runner, whose glibc this file does not know"
        elif [ "$has" != "$glibc" ]; then
            echo "site/install/index.html states glibc $glibc, and the gnu archive is built on $runner, which has glibc $has"
        fi
    fi
}

# quoted PAGE SAMPLE ENGINE — prints one finding for each way in which the
# survey output that PAGE quotes differs from what ENGINE prints over SAMPLE,
# and one when there is nothing to compare. Prints nothing when they agree.
#
# The sample is copied out of this repository before the run. Below
# `tools/site/fixtures/` the engine sees a `fixtures` directory in each path
# and sets the files aside, so it gives another output there. The survey reads
# the files that git tracks, so the copy is a repository with every file added.
# A caller such as a hook can export the three variables, and git would then
# read the caller's repository. The survey also asks git which missing files are
# ignored, so the copy reads no ignore file of the user.
quoted() {
    if [ ! -d "$2" ]; then
        echo "the sample repository $2 is not there"
        return
    fi
    work=$(mktemp -d "$scratch/survey.XXXXXX") || {
        echo "no scratch directory for the sample"
        return
    }
    mkdir "$work/sample"
    cp -R "$2/." "$work/sample/"
    (
        unset GIT_DIR GIT_WORK_TREE GIT_INDEX_FILE
        cd "$work/sample" && git init -q . &&
            git config core.excludesFile /dev/null && git add -A &&
            "$3" survey > "$work/out" 2> "$work/err"
    ) 2> "$work/shell"
    status=$?
    if [ "$status" -ne 0 ]; then
        echo "headwater survey over the sample exited $status: $(cat "$work/shell" "$work/err" 2>/dev/null)"
        return
    fi
    python3 - "$1" "$work/sample" "$work/out" <<'PY'
import difflib
import html
import pathlib
import re
import sys

page, sample, out = map(pathlib.Path, sys.argv[1:])


def shown(markup):
    return html.unescape(re.sub(r"<[^>]+>", "", markup))


def of_class(tag, name, text):
    found = re.findall(r"<%s\b([^>]*)>(.*?)</%s>" % (tag, tag), text, re.S)
    return [
        body
        for attributes, body in found
        if name in " ".join(re.findall(r'class="([^"]*)"', attributes)).split()
    ]


# The page says that the sample is ten Markdown files and that none has a
# header. An eleventh file, a note included, is not part of the sample.
files = [p for p in sorted(sample.rglob("*"))
         if p.is_file() and ".git" not in p.relative_to(sample).parts]
markdown = [p for p in files if p.suffix == ".md"]
if len(files) != 10 or len(markdown) != 10:
    print("the sample holds %d files, %d of them Markdown, and it must hold ten "
          "Markdown files and nothing else" % (len(files), len(markdown)))
for p in markdown:
    if p.read_text().startswith("---"):
        print("%s has front matter, and the page says that no file has a header"
              % p.relative_to(sample))

# What a comment holds is not on the page.
text = re.sub(r"<!--.*?-->", "", page.read_text(), flags=re.S)
printed = out.read_bytes().decode()

blocks = of_class("pre", "quotes-survey", text)
if len(blocks) != 1:
    print("the page has %d blocks of the class quotes-survey, and it must have one"
          % len(blocks))
for block in blocks:
    if not shown(block).strip():
        print("the survey block of the page is empty")
        continue
    quote = shown(block).split("\n")
    # The page shows the command above what it prints.
    real = ["$ headwater survey"] + printed.removesuffix("\n").split("\n")
    if quote != real:
        print("the page does not quote what headwater survey prints over the sample:")
        for line in difflib.unified_diff(
                quote, real, "the page", "headwater survey", n=0, lineterm=""):
            print("  " + line)

# Each annotation beside the block opens with the line that it explains, in
# bold. "In plain words" is a label for all of them and names no line.
section = re.search(r'<section\b[^>]*\bid="survey"[^>]*>(.*?)</section>', text, re.S)
notes = of_class("ul", "notes", section.group(1)) if section else []
names = []
for item in re.findall(r"<li\b[^>]*>(.*?)</li>", "".join(notes), re.S):
    bold = re.match(r"\s*<b>(.*?)</b>", item, re.S)
    if not bold or not shown(bold.group(1)).strip():
        print("an annotation opens with no name in bold: %r" % shown(item)[:60])
        continue
    if shown(bold.group(1)) != "In plain words":
        names.append(shown(bold.group(1)))
if not names:
    print("no annotation beside the survey block names a line, so nothing was held")
for name in names:
    # The name can stop before the end of the line, and not inside a word or a
    # number: `:1` is not the start of `:11`.
    if not any(re.match(re.escape(name) + r"(?!\w)", line.strip())
               for line in printed.split("\n")):
        print("an annotation names %r, and no line of the output starts with it" % name)
PY
    status=$?
    [ "$status" -eq 0 ] || echo "the comparison itself exited $status"
}

# replaced PAGE ENGINE — prints a finding when the one block of the class
# `quotes-survey` on PAGE is not, line for line, what ENGINE prints for `survey`
# over two pages of which one says that it replaces the other. Prints nothing
# when it is. The sample is written here, because the page describes it in one
# sentence and no reader opens the files.
replaced() {
    work=$(mktemp -d "$scratch/replaced.XXXXXX") || {
        echo "no scratch directory for the two pages"
        return
    }
    guides="$work/sample/docs/guides"
    mkdir -p "$guides"
    printf '# Deploy with containers\n\nThis page replaces [Deploy by hand](deploy-by-hand.md).\n' \
        > "$guides/deploy-with-containers.md"
    printf '# Deploy by hand\n\nCopy the build to the server.\n' > "$guides/deploy-by-hand.md"
    surveyed "$1" "$2" "$work"
}

# records PAGE ENGINE [read] — the same comparison for the page on decision
# records, over the two records and the guide that its block names. The guide
# also has a dead link in each of the three forms that the survey does not read.
# With `read`, the link in the block quote loses its quote mark, so the survey
# reads one more dead link and the page no longer agrees.
records() {
    work=$(mktemp -d "$scratch/records.XXXXXX") || {
        echo "no scratch directory for the records"
        return
    }
    mark='> '
    [ "${3:-}" != read ] || mark=''
    mkdir -p "$work/sample/docs/adr"
    printf '# Store attempts in Postgres\n\nSuperseded by [0002](0002-deliver-at-least-once.md).\n\nSee [setup](../guide.md#setup).\n' \
        > "$work/sample/docs/adr/0001-store-attempts-in-postgres.md"
    printf '# Deliver at least once\n\nThe queue sends again.\n' \
        > "$work/sample/docs/adr/0002-deliver-at-least-once.md"
    printf '# Guide\n\nText.\n\nSee [more](missing.md).\n\n%sA quoted [link](gone.md).\n\n![shot](shot.png)\n\n<a href="nope.md">x</a>\n' \
        "$mark" > "$work/sample/docs/guide.md"
    surveyed "$1" "$2" "$work"
}

# surveyed PAGE ENGINE WORK — makes WORK/sample into a repository, in the way
# that `quoted` above does it and for the same reasons, and compares the one
# block of the class `quotes-survey` on PAGE with what ENGINE prints for
# `survey` there. `replaced` and `records` write the sample.
surveyed() {
    work=$3
    (
        unset GIT_DIR GIT_WORK_TREE GIT_INDEX_FILE
        cd "$work/sample" && git init -q . &&
            git config core.excludesFile /dev/null && git add -A &&
            "$2" survey > "$work/out" 2> "$work/err"
    ) 2> "$work/shell"
    status=$?
    if [ "$status" -ne 0 ]; then
        echo "headwater survey over the sample exited $status: $(cat "$work/shell" "$work/err" 2>/dev/null)"
        return
    fi
    python3 - "$1" "$work/out" <<'PY'
import difflib
import html
import pathlib
import re
import sys

page, out = map(pathlib.Path, sys.argv[1:])
# What a comment holds is not on the page.
text = re.sub(r"<!--.*?-->", "", page.read_text(), flags=re.S)
blocks = [
    body
    for attributes, body in re.findall(r"<pre\b([^>]*)>(.*?)</pre>", text, re.S)
    if "quotes-survey" in " ".join(re.findall(r'class="([^"]*)"', attributes)).split()
]
if len(blocks) != 1:
    print("the page has %d blocks of the class quotes-survey, and it must have one"
          % len(blocks))
real = ["$ headwater survey"] + out.read_bytes().decode().removesuffix("\n").split("\n")
for block in blocks:
    quote = html.unescape(re.sub(r"<[^>]+>", "", block)).split("\n")
    if quote != real:
        print("the page does not quote what headwater survey prints over the sample:")
        for line in difflib.unified_diff(
                quote, real, "the page", "headwater survey", n=0, lineterm=""):
            print("  " + line)
PY
    status=$?
    [ "$status" -eq 0 ] || echo "the comparison itself exited $status"
}

# rulefiles DIR ENGINE — makes DIR and leaves in it what ENGINE writes for the
# sample record of `site/docs-for-ai-agents/index.html`: `record.md`, one
# directory for each agent tool with the rule files that `generate` named, and
# `stale`, which is what `generate --check` prints after an edit of the summary.
# Prints a finding when a command does not exit as it must, and nothing when
# each one does. The package is the one of this checkout, copied in before
# `init`, so nothing here reads the network.
rulefiles() {
    mkdir -p "$1" || return
    cat > "$1/record.md" <<'MD'
---
id: ACME-DR-0001
status: current
status_since: 2026-12-27
summary: "The queue delivers each message at least once, and every consumer is idempotent."
last_verified: 2026-12-27
provenance:
  warrant: accepted
  accepted_by: Sam Rivera
relations:
  governs:
    - src/queue/**
---

# Deliver at least once

## Context

The network can fail after a send.

## Decision

The queue sends again until it gets an answer.

## Consequences

A consumer can get one message twice.
MD
    for tool in claude-code copilot-cli codex; do
        repo="$1/$tool.repository"
        record="$repo/docs/decisions/0001-deliver-at-least-once.md"
        mkdir -p "$repo/docs/decisions" "$repo/src/queue" "$repo/.headwater/packages" "$1/$tool"
        cp "$1/record.md" "$record"
        : > "$repo/src/queue/deliver.rs"
        cp -R "$root/.headwater/packages/headwater-standard" "$repo/.headwater/packages/"
        (
            unset GIT_DIR GIT_WORK_TREE GIT_INDEX_FILE
            cd "$repo" && git init -q . &&
                git config core.excludesFile /dev/null && git add -A &&
                "$2" init < /dev/null &&
                sed -i 's/^corpus:$/&\n  namespace: ACME/' .headwater/taxonomy.yml || exit
            # No setting is the default that the page calls Claude Code.
            if [ "$tool" != claude-code ]; then
                printf '\nharness: %s\n' "$tool" >> .headwater/taxonomy.yml
            fi
            "$2" taxonomy resolve < /dev/null && "$2" generate < /dev/null > "$1/$tool.out"
        ) > "$1/$tool.log" 2>&1
        status=$?
        if [ "$status" -ne 0 ]; then
            echo "the engine exited $status before it had written the rule file for $tool: $(tail -n 3 "$1/$tool.log")"
            return
        fi
        for path in $(sed -n 's/^  agent_rules //p' "$1/$tool.out"); do
            mkdir -p "$1/$tool/$(dirname "$path")"
            cp "$repo/$path" "$1/$tool/$path"
        done
    done
    repo="$1/claude-code.repository"
    (
        unset GIT_DIR GIT_WORK_TREE GIT_INDEX_FILE
        cd "$repo" || exit 2
        sed -i 's/every consumer is idempotent/a consumer can get one twice/' \
            docs/decisions/0001-deliver-at-least-once.md
        "$2" generate --check < /dev/null > "$1/check.out" 2> "$1/check.err"
    )
    status=$?
    [ "$status" -eq 1 ] || echo "generate --check over an edited summary exited $status, and it must exit 1"
    { grep -A 1 '^  agent_rules ' "$1/check.out"; tail -n 1 "$1/check.err"; } > "$1/stale"
}

# ruled PAGE DIR — prints a finding when what PAGE shows is not what
# `rulefiles` left in DIR. Four things are held: the header of the record, the
# whole rule file less the line that marks it as generated, the path that the
# table gives for each agent tool, and the output of `generate --check`. Prints
# nothing when all four agree.
ruled() {
    python3 - "$1" "$2" <<'PY'
import difflib
import html
import pathlib
import re
import sys

page, made = map(pathlib.Path, sys.argv[1:])
# What a comment holds is not on the page.
text = re.sub(r"<!--.*?-->", "", page.read_text(), flags=re.S)


def shown(markup):
    return html.unescape(re.sub(r"<[^>]+>", "", markup))


def one(tag, name):
    found = [
        body
        for attributes, body in re.findall(r"<%s\b([^>]*)>(.*?)</%s>" % (tag, tag), text, re.S)
        if name in " ".join(re.findall(r'class="([^"]*)"', attributes)).split()
    ]
    if len(found) != 1:
        print("the page has %d blocks of the class %s, and it must have one" % (len(found), name))
        return None
    return found[0]


def same(name, real, what):
    block = one("pre", name)
    if block is None or shown(block) == real:
        return
    print("the page does not quote %s:" % what)
    for line in difflib.unified_diff(
            shown(block).split("\n"), real.split("\n"), "the page", what, n=0, lineterm=""):
        print("  " + line)


def caption(name, path):
    # The caption is the paragraph that comes straight after the block.
    found = re.search(r'<pre\b[^>]*\b%s"[^>]*>.*?</pre>\s*<p\b[^>]*>(.*?)</p>' % name, text, re.S)
    if not found or not re.search(r"(?<![\w./-])%s(?![\w/-])" % re.escape(path), shown(found.group(1))):
        print("the caption of %s does not name %s" % (name, path))


header = re.match(r"---\n.*?\n---", (made / "record.md").read_text(), re.S).group()
header = re.sub(r"^(?:status_since|last_verified):.*\n|^provenance:\n(?:  .*\n)+", "", header, flags=re.M)
same("quotes-record", header, "the header of the record")
sample = made / "claude-code.repository"
for record in sample.glob("docs/decisions/0*.md"):
    caption("quotes-record", record.relative_to(sample).as_posix())

codes = [shown(code) for code in re.findall(r"<code\b[^>]*>(.*?)</code>", text, re.S)]
files = {}
for tool, name in (("claude-code", "Claude Code"), ("copilot-cli", "Copilot CLI"), ("codex", "Codex")):
    found = [p.relative_to(made / tool).as_posix() for p in (made / tool).rglob("*") if p.is_file()]
    if len(found) != 1:
        print("generate wrote %d rule files for %s, and it must write one" % (len(found), tool))
        continue
    files[name] = found[0]
    if tool != "claude-code" and "harness: " + tool not in codes:
        print("the page does not give the line `harness: %s`" % tool)

if "Claude Code" in files:
    rule = (made / "claude-code" / files["Claude Code"]).read_text()
    rule, marks = re.subn(r'^"headwater:generated":.*\n', "", rule, flags=re.M)
    if marks != 1:
        print("the rule file has %d lines that mark it as generated, and the page says one" % marks)
    same("quotes-rule-file", rule.removesuffix("\n"), "the rule file that headwater generate writes")
    caption("quotes-rule-file", files["Claude Code"])

table = one("table", "agent-files")
if table is not None:
    rows = [[shown(cell).strip() for cell in re.findall(r"<td\b[^>]*>(.*?)</td>", row, re.S)]
            for row in re.findall(r"<tr\b[^>]*>(.*?)</tr>", table, re.S)]
    rows = [row for row in rows if row]
    # The run for Claude Code is the run with no setting, so it is the default.
    real = [[name + " (default)" if name == "Claude Code" else name, path]
            for name, path in files.items()]
    if sorted(rows) != sorted(real):
        print("the table gives %r, and headwater generate writes %r" % (rows, real))

same("quotes-check", "$ headwater generate --check\n" + (made / "stale").read_text().removesuffix("\n"),
     "what headwater generate --check prints")
PY
    status=$?
    [ "$status" -eq 0 ] || echo "the comparison itself exited $status"
}

# pairs DIR ENGINE — makes DIR and runs `check --strict` of ENGINE over two
# decision records, 0001 (old) and 0002 (new), once for each case that the home
# page speaks of: which of the two names the other, and at which status. Prints
# a finding when the verdict of a case is not the one that the page states. A
# case that fails must name the relation that is owed, so another error does
# not satisfy it. The package is the one of this checkout, copied in before
# `init`, so nothing here reads the network.
pairs() {
    base="$1/base"
    mkdir -p "$base/docs/decisions" "$base/.headwater/packages" || return
    cp -R "$root/.headwater/packages/headwater-standard" "$base/.headwater/packages/"
    # Each identifier has the claim file that `headwater new` writes with it,
    # because a record with no claim is an error of its own.
    ids="$base/.headwater/ids/decision_id"
    mkdir -p "$ids"
    echo docs/decisions/0001-store-attempts.md > "$ids/ACME-DR-0001"
    echo docs/decisions/0002-deliver-once.md > "$ids/ACME-DR-0002"
    # `init` takes the corpus root from a Markdown file that is there.
    paired 0001 current '' > "$base/docs/decisions/0001-store-attempts.md"
    (
        unset GIT_DIR GIT_WORK_TREE GIT_INDEX_FILE
        cd "$base" && git init -q . && git config core.excludesFile /dev/null &&
            "$2" init < /dev/null &&
            sed -i 's/^corpus:$/&\n  namespace: ACME/' .headwater/taxonomy.yml &&
            "$2" taxonomy resolve < /dev/null
    ) > "$1/base.log" 2>&1
    status=$?
    if [ "$status" -ne 0 ]; then
        echo "the engine exited $status before it had read one pair: $(tail -n 3 "$1/base.log")"
        return
    fi
    # The name, the status of each record, who names the other, and the verdict.
    while read -r name old new names verdict; do
        repo="$1/$name"
        cp -R "$base" "$repo"
        case "$names" in old | both) back='superseded_by: ACME-DR-0002' ;; *) back='' ;; esac
        case "$names" in new | both) forth='supersedes: ACME-DR-0001' ;; *) forth='' ;; esac
        paired 0001 "$old" "$back" > "$repo/docs/decisions/0001-store-attempts.md"
        paired 0002 "$new" "$forth" > "$repo/docs/decisions/0002-deliver-once.md"
        (
            unset GIT_DIR GIT_WORK_TREE GIT_INDEX_FILE
            cd "$repo" && git add -A && "$2" check --strict < /dev/null
        ) > "$1/$name.out" 2> "$1/$name.err"
        status=$?
        # The engine wraps its lines at a width, so the words are read as one line.
        said=$(tr -s ' \n' '  ' < "$1/$name.out")
        want=0
        owed=
        case "$verdict" in
            old-owes) want=1 owed='docs/decisions/0001-store-attempts.md owes `superseded_by`' ;;
            new-owes) want=1 owed='docs/decisions/0002-deliver-once.md owes `supersedes`' ;;
        esac
        [ "$status" -eq "$want" ] ||
            echo "$name: check --strict exited $status, and the page says $want: $(grep -A 3 ':[0-9]* ✗ error$' "$1/$name.out"; tail -n 3 "$1/$name.err")"
        if [ -n "$owed" ]; then
            case "$said" in
                *"$owed"*) ;;
                *) echo "$name: no finding says that $owed" ;;
            esac
        else
            case "$said" in *' owes `'*) echo "$name: a finding says that a record owes a relation, and the page says that the pair passes" ;; esac
        fi
        # The output also counts the instances of each rule by name, so only the
        # name with its colon, below the line of the file, is the finding.
        warned=no
        case "$said" in
            *'docs/decisions/0001-store-attempts.md:3:1 ▲ warn lifecycle.successor.absent: '*) warned=yes ;;
        esac
        if [ "$verdict" = warns ]; then
            [ "$warned" = yes ] || echo "$name: no warning says that the record names no replacement"
        elif [ "$names" = both ]; then
            [ "$warned" = no ] || echo "$name: a warning says that a record with a replacement names none"
        fi
    done <<'CASES'
neither-names current current nobody passes
new-names-old current current new old-owes
new-names-old-at-superseded superseded current new old-owes
old-names-new superseded current old new-owes
old-names-a-draft superseded draft old new-owes
draft-old-names-new draft current old passes
draft-new-names-old current draft new passes
superseded-names-nothing superseded current nobody warns
both-name superseded current both passes
CASES
}

# paired NUMBER STATUS RELATION — prints one decision record of `pairs`.
paired() {
    printf -- '---\nid: ACME-DR-%s\nstatus: %s\nstatus_since: 2026-12-27\n' "$1" "$2"
    printf 'summary: "The queue keeps every attempt."\nlast_verified: 2026-12-27\n'
    printf 'provenance:\n  warrant: asserted\n  drafted_by: Sam Rivera\n'
    [ -z "$3" ] || printf 'relations:\n  %s\n' "$3"
    printf -- '---\n\n# Record %s\n\n## Context\n\nThe network can fail.\n\n' "$1"
    printf '## Decision\n\nThe queue sends again.\n\n## Consequences\n\nA consumer can get one message twice.\n'
}

# linked PAIRS DIR ENGINE — makes DIR from the pair with no finding that `pairs`
# left in PAIRS, writes a dead link of each form into it, and prints a finding
# when the links that `check` of ENGINE reports are not the three that the home
# page says it reads: a link to a file, and a heading link to the record itself
# and to another record. The page says that it reads no image, no HTML link and
# no link in a block quote or in code, no heading link to a file that is not
# such a record, and no link in a file with no front matter, in a folder that
# nobody declared, in a generated or excluded file, or in a file with another
# extension than `.md`. The census of the run reports the generated sample as
# an error of its own, and no case here reads that.
linked() {
    cp -R "$1/neither-names" "$2" || return
    cat >> "$2/docs/decisions/0001-store-attempts.md" <<'MD'

[file](gone-file.md), [own](#gone-own) and [record](0002-deliver-once.md#gone-record).

[plain](plain.md#gone-plain) and [readme](../../README.md#gone-readme).

![image](gone-image.png) and <a href="gone-html.md">html</a> and `[code](gone-code.md)`.

> [quote](gone-quote.md)
MD
    printf '# Plain\n\n[x](gone-untyped.md)\n' > "$2/docs/decisions/plain.md"
    # Each of these has the front matter of a record, so what keeps its link out
    # of the report is the extension, the marker or the exclusion alone.
    for page in mdx.mdx markdown.markdown generated.md excluded.md; do
        { paired 0003 current ''; printf '\n[x](gone-%s.md)\n' "${page%.*}"; } > "$2/docs/decisions/$page"
    done
    sed -i '2i "headwater:generated": "a sample"' "$2/docs/decisions/generated.md"
    sed -i 's/^corpus:$/&\n  exclude:\n    - path: docs\/decisions\/excluded.md\n      reason: a sample/' \
        "$2/.headwater/taxonomy.yml"
    printf '# Readme\n\nText.\n' > "$2/README.md"
    mkdir "$2/docs/other"
    printf -- '---\nstatus: current\n---\n\n# Other\n\n[x](gone-undeclared.md)\n' > "$2/docs/other/page.md"
    (
        unset GIT_DIR GIT_WORK_TREE GIT_INDEX_FILE
        cd "$2" && git add -A && "$3" check --strict < /dev/null
    ) > "$2.out" 2> "$2.err"
    status=$?
    [ "$status" -eq 1 ] || echo "check --strict over dead links exited $status, and it must exit 1"
    reported=$(grep -o 'gone-[a-z]*' "$2.out" | sort -u | tr '\n' ' ')
    [ "$reported" = "gone-file gone-own gone-record " ] ||
        echo "the check reports these dead links, and the page says file, own and record: $reported"
}

# promised PAGE — prints a finding for each sentence that the cases of `pairs`
# and `linked` stand behind and that PAGE does not show exactly once. The text is the one that a reader sees: no comment, no
# script, no style and no tag. To change one of these sentences, read the cases
# of the two against the new words, and then change it here too.
promised() {
    python3 - "$1" <<'PY'
import html
import pathlib
import re
import sys

text = pathlib.Path(sys.argv[1]).read_text()
text = re.sub(r"<!--.*?-->|<(head|script|style)\b.*?</\1>", "", text, flags=re.S)
text = " ".join(html.unescape(re.sub(r"<[^>]+>", "", text)).split())
for sentence in (
    "When one document replaces another, both must say so. "
    "Headwater fails the commit until they do.",
    "If nobody wrote that a document was replaced, it passes.",
    "Once a document names the one it replaced, or the one that replaced it, "
    "the commit fails until the other names it back.",
    "The commit still passes when the document that names the other is a draft.",
    "A document marked superseded that names no replacement gets a warning, "
    "and the commit passes.",
    "A replacement that one record names, once that record is not a draft, is "
    "recorded on both: supersedes on the new one and superseded_by on the old one.",
    "When a record that is not a draft names the other, the commit fails until "
    "both say so.",
    "In each .md file that has front matter and belongs to a document type you "
    "declared, a Markdown link to a file leads to one that exists. A heading link "
    "(a link to one heading of a file) leads to a heading that exists, when its "
    "target is also such a file. The check does not read generated or excluded "
    "files, images, HTML links, or links in a block quote or in code,",
):
    count = text.count(sentence)
    if count != 1:
        print("the page shows this sentence %d times, and it must show it once: %s"
              % (count, sentence))
PY
    status=$?
    [ "$status" -eq 0 ] || echo "the comparison itself exited $status"
}

scratch=$(mktemp -d) || exit 1
trap 'rm -rf "$scratch"' EXIT HUP INT TERM

passed=0
failed=0

# expect NAME WANT GOT — WANT is a substring of GOT, or empty for "no finding".
expect() {
    if [ -z "$2" ]; then
        if [ -z "$3" ]; then ok=yes; else ok=no; fi
    else
        case "$3" in *"$2"*) ok=yes ;; *) ok=no ;; esac
    fi
    if [ "$ok" = yes ]; then
        passed=$((passed + 1))
        echo "  ok    $1"
    else
        failed=$((failed + 1))
        echo "  FAIL  $1"
        echo "          wanted: ${2:-no finding}"
        echo "          got:    ${3:-no finding}"
    fi
}

copy() {
    rm -rf "$1"
    for f in README.md engine/Cargo.toml .github/workflows/release.yml .github/workflows/readme-apt.yml $pages; do
        mkdir -p "$1/$(dirname "$f")"
        cp "$root/$f" "$1/$f"
    done
}

echo "the real tree"

# 1. Every figure agrees with its source, over a population that is not empty.
expect "every release, the Rust floor, both platforms and the system versions agree with their source" "" \
    "$(audit "$root")"

echo "a page that lags the release"

# 2. The proof page names the previous release. It was outside the release
#    guide's search, so this is the case that search never covered.
copy "$scratch/lag"
sed -i 's/v\([0-9]*\)\.\([0-9]*\)\.\([0-9]*\) carries/v0.0.1 carries/' "$scratch/lag/site/proof/index.html"
expect "a proof page naming another release is found" \
    "site/proof/index.html:" "$(audit "$scratch/lag")"
expect "  and the finding names both releases" "names release 0.0.1, and README.md checks out v" \
    "$(audit "$scratch/lag")"

# 3. A release moves README.md first. Every page line that still names the
#    old one is a finding, on the install page as well.
copy "$scratch/moved"
sed -i 's/^git checkout v[0-9.]*$/git checkout v9.9.9/' "$scratch/moved/README.md"
expect "a release that moved and an install page that did not is found" \
    "site/install/index.html:" "$(audit "$scratch/moved")"

echo "the Rust floor"

# 4. The workspace raises its floor and the install page does not.
copy "$scratch/floor"
sed -i 's/^rust-version = "[0-9.]*"/rust-version = "1.99"/' "$scratch/floor/engine/Cargo.toml"
expect "a raised floor the install page does not state is found" \
    "states Rust" "$(audit "$scratch/floor")"

echo "the platforms"

# 5. The release stops building for Apple silicon and the pages still name it.
copy "$scratch/arm"
sed -i '/target: aarch64-apple-darwin$/d' "$scratch/arm/.github/workflows/release.yml"
expect "a platform the release no longer builds is found" \
    "builds no aarch64-apple-darwin" "$(audit "$scratch/arm")"

echo "the system versions"

# 8. The APT job moves its floor and the install page does not. This is the
#    case the figure exists for: the README's copy of the sentence is held by
#    group 12 of tools/repo/readme-fixtures.sh, and the page's copy was not.
copy "$scratch/aptfloor"
sed -i "s/^\([[:space:]]*image:[[:space:]]*\)\[.*\]/\1['debian:13', 'ubuntu:22.04']/" "$scratch/aptfloor/.github/workflows/readme-apt.yml"
expect "an APT floor that readme-apt.yml no longer runs is found" \
    "site/install/index.html states Debian 12" "$(audit "$scratch/aptfloor")"
expect "  and the Ubuntu half is found as well" \
    "ubuntu:20.04 is the floor site/install/index.html states" "$(audit "$scratch/aptfloor")"

# 9. The page loses the APT sentence. A floor that is not stated holds nothing.
copy "$scratch/aptgone"
sed -i 's/These lines run on Debian [0-9]* or later and Ubuntu [0-9.]* or later, and/These lines run, and/' "$scratch/aptgone/site/install/index.html"
expect "an install page with no APT floor is refused, not passed" \
    "names no Debian and Ubuntu floor" "$(audit "$scratch/aptgone")"

# 10. The release stops testing the APT route on Debian 11, and the page still
#     sends Debian 11 to the .deb file.
copy "$scratch/bullseye"
sed -i "s/image: \['debian:bullseye', /image: ['debian:bookworm', /" "$scratch/bullseye/.github/workflows/release.yml"
expect "a Debian release the smoke-apt job no longer runs is found" \
    "names Debian 11, and the smoke-apt matrix" "$(audit "$scratch/bullseye")"

# 11. The same release under its number passes: the codename table is not the
#     only spelling the job may use.
copy "$scratch/debnum"
sed -i "s/image: \['debian:bullseye', /image: ['debian:11', /" "$scratch/debnum/.github/workflows/release.yml"
expect "debian:11 in smoke-apt holds Debian 11 as debian:bullseye does" "" \
    "$(audit "$scratch/debnum")"

# 12. The gnu archive moves to an older runner and the page still states 2.39.
copy "$scratch/glibc"
sed -i '/target: x86_64-unknown-linux-gnu$/{n;s/runner: .*/runner: ubuntu-22.04/}' "$scratch/glibc/.github/workflows/release.yml"
expect "a glibc floor the gnu runner no longer has is found" \
    "states glibc 2.39, and the gnu archive is built on ubuntu-22.04, which has glibc 2.35" \
    "$(audit "$scratch/glibc")"

# 13. A runner the table does not know is a finding, never a pass.
copy "$scratch/glibcnew"
sed -i '/target: x86_64-unknown-linux-gnu$/{n;s/runner: .*/runner: ubuntu-26.04/}' "$scratch/glibcnew/.github/workflows/release.yml"
expect "a gnu runner whose glibc is not known is refused, not passed" \
    "ubuntu-26.04, whose glibc this file does not know" "$(audit "$scratch/glibcnew")"

# 14. The page drops the glibc sentence while the gnu archive still ships.
copy "$scratch/glibcgone"
sed -i 's/needs glibc [0-9.]* or later/needs a recent glibc/' "$scratch/glibcgone/site/install/index.html"
expect "an install page with no glibc floor is refused, not passed" \
    "states no glibc floor" "$(audit "$scratch/glibcgone")"

# 15. The page drops the Debian 11 route. A release that is not named holds
#     nothing.
copy "$scratch/debgone"
sed -i 's/On Debian [0-9]* the lines above/On older releases the lines above/' "$scratch/debgone/site/install/index.html"
expect "an install page with no Debian release for the .deb route is refused, not passed" \
    "names no Debian release for the .deb file route" "$(audit "$scratch/debgone")"

# 16. The job that holds the APT floor is gone. A source that is missing is
#     not agreement.
copy "$scratch/aptjob"
rm "$scratch/aptjob/.github/workflows/readme-apt.yml"
expect "a missing readme-apt.yml is refused, not passed" \
    "readme-apt.yml names no image in a matrix" "$(audit "$scratch/aptjob")"

# 17. The release stops building the gnu archive, and the page still states
#     its glibc floor.
copy "$scratch/nognu"
sed -i '/target: x86_64-unknown-linux-gnu$/,+1d' "$scratch/nognu/.github/workflows/release.yml"
expect "a glibc floor with no gnu row behind it is refused, not passed" \
    "has no runner for x86_64-unknown-linux-gnu" "$(audit "$scratch/nognu")"

echo "the assumptions this states rather than reporting zero over"

# 6. No release named anywhere is not agreement.
copy "$scratch/none"
for page in $pages; do
    sed -i 's/v[0-9]*\.[0-9]*\.[0-9]*//g; s/[Vv]ersion [0-9.]*//g' "$scratch/none/$page"
done
expect "pages that name no release are refused, not passed" \
    "nothing was held" "$(audit "$scratch/none")"

# 7. No README.md tag is not agreement either.
copy "$scratch/notag"
sed -i '/^git checkout v/d' "$scratch/notag/README.md"
expect "a README.md with no release line is refused" \
    "no release can be held" "$(audit "$scratch/notag")"

echo "the fixed date of the tutorial's blocks"

# 18 to 22. The lede of `site/tutorial/index.html` states the date that the
#     blocks of the tutorial are fixed at, inside `<span data-tutorial-date>`,
#     and the tutorial document states it in the sentence "The dates in the
#     blocks are fixed at <date>". `tools/site/refresh-figures.sh --check`
#     compares the two and prints `tutorial drift: the run date` when they
#     differ (#2621). These cases run that script, and not a second copy of
#     its comparison.
#
#     The script measures the corpus with the engine before it reads the
#     tutorial, and one measurement takes about 20 seconds. So the scratch
#     tree holds only the files the script reads, and its `headwater` is a
#     stub that runs the engine of this checkout over this checkout and keeps
#     each answer. The first case pays for the measurement, and each later
#     case reads the kept answers.
tut_doc=docs/tutorials/your-first-governed-corpus.md
tut_page=site/tutorial/index.html
. "$root/tools/repo/resolve-engine.sh"
engine=$(hw_resolve_engine_bin "$root") || engine=
if [ -z "$engine" ]; then
    failed=$((failed + 1))
    echo "  FAIL  the tutorial date cases need a built engine, and none is under $root/engine/target"
    echo "          build it: cargo build --profile dev-release -p headwater-cli --manifest-path engine/Cargo.toml --locked"
else
    tut="$scratch/tutdate"
    memo="$scratch/tutdate-memo"
    mkdir -p "$memo"
    tutcopy() {
        rm -rf "$tut"
        mkdir -p "$tut/engine/target/dev-release" "$tut/site" "$tut/tools"
        cp -R "$root/site/." "$tut/site/"
        cp -R "$root/tools/site" "$root/tools/repo" "$tut/tools/"
        for f in "$tut_doc" docs/interfaces/README.md engine/crates/generate/src/profile.rs; do
            mkdir -p "$tut/$(dirname "$f")"
            cp -p "$root/$f" "$tut/$f"
        done
        cat > "$tut/engine/target/dev-release/headwater" <<STUB
#!/bin/sh
key=\$(printf '%s' "\$*" | tr -c 'a-z\n' '_')
if [ ! -f "$memo/\$key" ]; then
    (cd "$root" && "$engine" "\$@" > "$memo/\$key.part" 2>/dev/null)
    mv "$memo/\$key.part" "$memo/\$key"
fi
cat "$memo/\$key"
STUB
        chmod +x "$tut/engine/target/dev-release/headwater"
    }
    # tutdate — the status and the output of the check over the scratch tree.
    tutdate() {
        tutout=$(cd "$tut" && sh tools/site/refresh-figures.sh --check 2>&1)
        tutstatus=$?
    }
    # tutexpect NAME STATUS WANT — the check exits STATUS, and WANT is in what
    # it printed. An empty WANT asks that no run-date drift was printed.
    tutexpect() {
        if [ "$tutstatus" != "$2" ]; then
            expect "$1" "exit $2" "exit $tutstatus: $tutout"
        elif [ -z "$3" ]; then
            expect "$1" "" "$(printf '%s\n' "$tutout" | grep -F 'tutorial drift: the run date')"
        else
            expect "$1" "$3" "$tutout"
        fi
    }

    # 18. The control: the committed pair agrees, and the document does state
    #     the date in the sentence the script reads.
    tutcopy
    tutdate
    tutexpect "the committed tutorial and its page state one fixed date" 0 ""
    expect "and the document states it in the sentence the check reads" \
        "The dates in the blocks are fixed at 2" "$(grep -o 'The dates in the blocks are fixed at [0-9]' "$tut/$tut_doc")"

    # 19. The document names another day, and the lede keeps its span.
    tutcopy
    sed -i 's/The dates in the blocks are fixed at [0-9-]*/The dates in the blocks are fixed at 2026-09-10/' "$tut/$tut_doc"
    tutdate
    tutexpect "a document that fixes the dates at another day than the lede is drift" 1 \
        "tutorial drift: the run date: page says '2026-09-09', the document says '2026-09-10'"

    # 20. The document drops the sentence. An absent reading is not a date.
    tutcopy
    sed -i 's/The dates in the blocks are fixed at [0-9-]*/The dates in the blocks are fixed/' "$tut/$tut_doc"
    tutdate
    tutexpect "a document that states no fixed date is drift" 1 \
        "tutorial drift: the run date: page says '2026-09-09', the document says None"

    # 21. The document and the lede both drop it. Two absent readings are
    #     equal, and they are not agreement.
    sed -i 's/<span data-tutorial-date>[^<]*<\/span>/a fixed day/' "$tut/$tut_page"
    tutdate
    tutexpect "a date that neither the document nor the lede states is refused, not passed" 1 \
        "tutorial drift: the run date: page says None, the document says None"

    # 22. The lede alone drops its span.
    tutcopy
    sed -i 's/<span data-tutorial-date>[^<]*<\/span>/a fixed day/' "$tut/$tut_page"
    tutdate
    tutexpect "a lede with no date span is drift" 1 \
        "tutorial drift: the run date: page says None, the document says '2026-09-09'"
fi

echo "the survey output on the home page"

# 23 to 34. The home page quotes the whole output of `headwater survey` over
#     the sample repository in `tools/site/fixtures/survey-sample/`, and its
#     annotations name lines of that output. Each case changes one of the
#     page, the sample and the engine, and leaves the other two.
home="$root/site/index.html"
sample="$root/tools/site/fixtures/survey-sample"
if [ -z "$engine" ]; then
    failed=$((failed + 1))
    echo "  FAIL  the survey cases need a built engine, and none is under $root/engine/target"
    echo "          build it: cargo build --profile dev-release -p headwater-cli --manifest-path engine/Cargo.toml --locked"
else
    # page SCRIPT — the path of a new copy of the home page after a sed SCRIPT.
    page() {
        edited=$(mktemp "$scratch/home.XXXXXX")
        sed "$1" "$home" > "$edited"
        echo "$edited"
    }
    # planted — the path of a new copy of the sample, to edit.
    planted() {
        edited=$(mktemp -d "$scratch/sample.XXXXXX")
        cp -R "$sample/." "$edited/"
        echo "$edited"
    }
    # wrapped LINE — the path of an engine that runs LINE of shell, in which
    # `"$real"` is the engine of this checkout.
    wrapped() {
        edited=$(mktemp "$scratch/engine.XXXXXX")
        printf '#!/bin/sh\nreal=%s\n%s\n' "'$engine'" "$1" > "$edited"
        chmod +x "$edited"
        echo "$edited"
    }

    # 23. The control: the committed page, sample and engine agree.
    expect "the home page quotes what survey prints over the sample" "" \
        "$(quoted "$home" "$sample" "$engine")"

    # 24. One word of the block changes. The finding shows both lines.
    got=$(quoted "$(page 's/^Read 10 Markdown files/Read 10 Markdown pages/')" "$sample" "$engine")
    expect "a page with one other word in the block is found" \
        "-Read 10 Markdown pages and 15 links inside this repository." "$got"
    expect "  and the finding shows the line of the engine" \
        "+Read 10 Markdown files and 15 links inside this repository." "$got"

    # 25. The engine changes its wording and the page does not follow.
    stub=$(wrapped '"$real" "$@" | sed "s/, and no file is there\\.$/, which is missing./"')
    expect "an engine that prints other words than the page is found" \
        "+  links to webhook-secrets.md, which is missing." "$(quoted "$home" "$sample" "$stub")"

    # 26. The sample changes and the page does not follow.
    fixed=$(planted)
    sed -i 's/webhook-secrets\.md/signing-secrets.md/' "$fixed/docs/guide/getting-started.md"
    expect "a sample with one broken link less is found" \
        "+1 dead heading link." "$(quoted "$home" "$fixed" "$engine")"

    # 27. The page says that this is the whole screen, so each line, its place
    #     and its spaces count.
    expect "a page that drops a line of the block is found" \
        "+Read 10 Markdown files" "$(quoted "$(page '/^Read 10 Markdown files/d')" "$sample" "$engine")"
    expect "a page that drops a blank line of the block is found" \
        "does not quote what headwater survey prints" \
        "$(quoted "$(page '/^docs\/guide\/getting-started\.md:11$/{x;s/.*//;x;N;N;s/\n$//}')" "$sample" "$engine")"
    expect "a page that swaps two lines of the block is found" \
        "does not quote what headwater survey prints" \
        "$(quoted "$(page '/^Headwater can check this each time/{N;s/\(.*\)\n\(.*\)/\2\n\1/}')" "$sample" "$engine")"
    expect "a page that loses the indent of a line is found" \
        "-links to #retry-schedule" "$(quoted "$(page 's/^  links to #retry/links to #retry/')" "$sample" "$engine")"
    expect "a page that adds a line to the block is found" \
        "-One more line." "$(quoted "$(page 's/^Read 10 Markdown files/One more line.\n&/')" "$sample" "$engine")"
    expect "a page with a blank line at the end of the block is found" \
        "does not quote what headwater survey prints" \
        "$(quoted "$(page 's/^\(<span class="dim">Nothing was written.*\)<\/pre>/\1\n<\/pre>/')" "$sample" "$engine")"
    expect "an engine that prints a blank line at the end is found" \
        "does not quote what headwater survey prints" \
        "$(quoted "$home" "$sample" "$(wrapped '"$real" "$@"; echo')")"

    # 28. No block, a block in a comment, an empty block and two blocks.
    expect "a page with no survey block is refused, not passed" \
        "has 0 blocks" "$(quoted "$(page 's/ quotes-survey"/"/')" "$sample" "$engine")"
    expect "a survey block in a comment is not on the page" "has 0 blocks" \
        "$(quoted "$(page 's/<pre class="block wrapped quotes-survey">/<!--&/;s/^\(<span class="dim">Nothing was written.*<\/pre>\)/\1-->/')" "$sample" "$engine")"
    expect "an empty survey block is refused, not passed" "survey block of the page is empty" \
        "$(quoted "$(page '/quotes-survey">/,/<\/pre>/c\<pre class="block wrapped quotes-survey"></pre>')" "$sample" "$engine")"
    expect "a second survey block is refused" "has 2 blocks" \
        "$(quoted "$(page 's/^<\/body>/<pre class="quotes-survey">x<\/pre>&/')" "$sample" "$engine")"

    # 29. An annotation names a line that the output does not hold.
    expect "an annotation that names no line of the output is found" \
        "names '4 files look like decision records.'" \
        "$(quoted "$(page 's/<b>3 files look/<b>4 files look/')" "$sample" "$engine")"
    expect "an annotation that stops inside a line number is found" \
        "names 'docs/guide/getting-started.md:1'" \
        "$(quoted "$(page 's/<b>docs\/guide\/getting-started\.md:11/<b>docs\/guide\/getting-started.md:1/')" "$sample" "$engine")"
    expect "a dot in an annotation is a dot and not any character" \
        "names 'docs/guide/getting-started.md.11'" \
        "$(quoted "$(page 's/<b>docs\/guide\/getting-started\.md:11/<b>docs\/guide\/getting-started.md.11/')" "$sample" "$engine")"
    expect "an annotation that names the middle of a line is found" \
        "names 'Markdown files and 15 links'" \
        "$(quoted "$(page 's/<b>3 files look like decision records\./<b>Markdown files and 15 links/')" "$sample" "$engine")"
    expect "only the one label is exempt from the names" "names 'In other words'" \
        "$(quoted "$(page 's/<b>In plain words/<b>In other words/')" "$sample" "$engine")"

    # 30. An annotation with no name, no annotations, and the label alone.
    expect "an annotation with no name in bold is refused, not passed" \
        "opens with no name in bold: 'docs/release-notes.md:5" \
        "$(quoted "$(page 's/<b>\(docs\/release-notes\.md:5\)<\/b>/\1/')" "$sample" "$engine")"
    expect "an annotation with an empty name is refused, not passed" \
        "opens with no name in bold: 'A dead heading link" \
        "$(quoted "$(page 's/<b>docs\/release-notes\.md:5<\/b>/<b><\/b>/')" "$sample" "$engine")"
    expect "a survey section with no annotations is refused, not passed" "so nothing was held" \
        "$(quoted "$(page 's/<ul class="notes">/<ul>/')" "$sample" "$engine")"
    expect "a label with no annotation behind it is refused, not passed" "so nothing was held" \
        "$(quoted "$(page '/<section[^>]*id="survey"/,/<\/section>/{/<li><b>In plain/!{/<li>/d}}')" "$sample" "$engine")"

    # 31. The page says "No file in it has a header", and it counts ten files.
    headed=$(planted)
    { printf -- '---\ntitle: Guide\n---\n' && cat "$sample/docs/guide/signing-secrets.md"; } > "$headed/docs/guide/signing-secrets.md"
    expect "a sample file with front matter is found" \
        "docs/guide/signing-secrets.md has front matter" "$(quoted "$home" "$headed" "$engine")"
    short=$(planted)
    rm "$short/docs/runbooks/replay-the-dead-letter-queue.md"
    expect "a sample with a file missing is found" "the sample holds 9 files, 9 of them Markdown" \
        "$(quoted "$home" "$short" "$engine")"
    noted=$(planted)
    echo "What this sample is for." > "$noted/NOTE.txt"
    expect "a sample with a file that is not Markdown is found" "the sample holds 11 files, 10 of them Markdown" \
        "$(quoted "$home" "$noted" "$engine")"

    # 32. An absent sample, an absent engine, and an engine that fails after it
    #     printed the right text.
    expect "a sample that is not there is refused, not passed" "is not there" \
        "$(quoted "$home" "$scratch/no-sample" "$engine")"
    expect "an engine that is not there is refused, not passed" "exited 127" \
        "$(quoted "$home" "$sample" "$scratch/no-engine")"
    expect "an engine that prints the right text and fails is found" "exited 3" \
        "$(quoted "$home" "$sample" "$(wrapped '"$real" "$@"; exit 3')")"
    expect "  and so is one that fails with status 1" "exited 1" \
        "$(quoted "$home" "$sample" "$(wrapped '"$real" "$@"; exit 1')")"
    expect "a page that is not there is refused, not passed" "the comparison itself exited 1" \
        "$(quoted "$scratch/no-page" "$sample" "$engine" 2>/dev/null)"

    # 33. A caller that exports the variables of its own repository, as a git
    #     hook does, changes nothing.
    expect "the variables of a git hook do not reach the sample" "" \
        "$(GIT_DIR="$scratch/x" GIT_WORK_TREE="$scratch/x" GIT_INDEX_FILE="$scratch/x/index" && \
            export GIT_DIR GIT_WORK_TREE GIT_INDEX_FILE && quoted "$home" "$sample" "$engine")"
    printf '*.md\n' > "$scratch/ignored"
    printf '[core]\n\texcludesFile = %s\n' "$scratch/ignored" > "$scratch/gitconfig"
    expect "a user who ignores Markdown files in every repository gets the same output" "" \
        "$(GIT_CONFIG_GLOBAL="$scratch/gitconfig" && export GIT_CONFIG_GLOBAL && quoted "$home" "$sample" "$engine")"

    # 34. An edit to the text around the quote is not a finding. Neither is a
    #     character that the markup escapes, or a name of an indented line.
    expect "an edit to the page outside the quote and the names passes" "" \
        "$(quoted "$(page 's/This is the whole screen/Here is the whole screen/;s/The file and the line of the finding/A file and a line/')" "$sample" "$engine")"
    expect "an escaped character in the block and in a name passes" "" \
        "$(quoted "$(page 's/^Read 10 Markdown files/Read 10 Markdown \&#102;iles/;s/<b>3 files look/<b>3 \&#102;iles look/')" "$sample" "$engine")"
    expect "an annotation that names an indented line passes" "" \
        "$(quoted "$(page 's/<b>docs\/release-notes\.md:5</<b>links to #retry-schedule</')" "$sample" "$engine")"

    echo "the survey output on the page on outdated documents"

    # 35. The page on outdated documents quotes the whole output of the survey
    #     over two pages, and its first step rests on the pair that it names.
    outdated="$root/site/outdated-docs/index.html"
    # other SCRIPT — the path of a new copy of that page after a sed SCRIPT.
    other() {
        edited=$(mktemp "$scratch/outdated.XXXXXX")
        sed "$1" "$outdated" > "$edited"
        echo "$edited"
    }
    pair="docs/guides/deploy-with-containers.md says it replaces deploy-by-hand.md, which does not say it was replaced."
    expect "the page on outdated documents quotes what survey prints over two pages" "" \
        "$(replaced "$outdated" "$engine")"
    got=$(replaced "$(other 's/which does not say it was replaced/which is silent/')" "$engine")
    expect "a page with other words for the pair is found" \
        "-  docs/guides/deploy-with-containers.md says it replaces deploy-by-hand.md, which is silent." "$got"
    expect "  and the finding shows the line of the engine" "+  $pair" "$got"
    expect "a page that drops a line of the block is found" "+Read 2 Markdown files" \
        "$(replaced "$(other '/^Read 2 Markdown files/d')" "$engine")"
    expect "an engine that names no pair is found" "-  $pair" \
        "$(replaced "$outdated" "$(wrapped '"$real" "$@" | grep -v "says it replaces"')")"
    expect "a page with no survey block is refused, not passed" "has 0 blocks" \
        "$(replaced "$(other 's/ quotes-survey"/"/')" "$engine")"
    expect "a survey block in a comment is not on the page" "has 0 blocks" \
        "$(replaced "$(other 's/<pre class="block wrapped quotes-survey">/<!--&/;s/^Nothing was written.*<\/pre>/&-->/')" "$engine")"
    expect "a second survey block is refused" "has 2 blocks" \
        "$(replaced "$(other 's/^<\/body>/<pre class="quotes-survey">x<\/pre>&/')" "$engine")"
    expect "a page that is not there is refused, not passed" "the comparison itself exited 1" \
        "$(replaced "$scratch/no-page" "$engine" 2>/dev/null)"
    expect "an engine that prints the right text and fails is found" "exited 3" \
        "$(replaced "$outdated" "$(wrapped '"$real" "$@"; exit 3')")"
    expect "the variables of a git hook do not reach the two pages" "" \
        "$(GIT_DIR="$scratch/x" GIT_WORK_TREE="$scratch/x" GIT_INDEX_FILE="$scratch/x/index" && \
            export GIT_DIR GIT_WORK_TREE GIT_INDEX_FILE && replaced "$outdated" "$engine")"
    expect "a user who ignores Markdown files gets the same pair" "" \
        "$(GIT_CONFIG_GLOBAL="$scratch/gitconfig" && export GIT_CONFIG_GLOBAL && replaced "$outdated" "$engine")"
    expect "an edit to the page outside the block passes" "" \
        "$(replaced "$(other 's/<title>[^<]*/<title>Another title/')" "$engine")"

    echo "the survey output on the page on decision records"

    # 36. The page on decision records quotes the whole output of the survey
    #     over two records and a guide, and says which links it does not read.
    adr="$root/site/decision-records/index.html"
    # record SCRIPT — the path of a new copy of that page after a sed SCRIPT.
    record() {
        edited=$(mktemp "$scratch/record.XXXXXX")
        sed "$1" "$adr" > "$edited"
        echo "$edited"
    }
    expect "the page on decision records quotes what survey prints over its records" "" \
        "$(records "$adr" "$engine")"
    got=$(records "$(record 's/links to missing\.md, and no file is there/links to missing.md, which is gone/')" "$engine")
    expect "a page with other words for the broken link is found" \
        "-  links to missing.md, which is gone." "$got"
    expect "  and the finding shows the line of the engine" "+  links to missing.md, and no file is there." "$got"
    expect "a page with no survey block is refused, not passed" "has 0 blocks" \
        "$(records "$(record 's/ quotes-survey"/"/')" "$engine")"
    # The block is then the start of the output, and nothing after it differs.
    expect "a page whose block stops before the last line is found" "+Nothing was written to this repository." \
        "$(records "$(record 's/^To start: headwater init$/&<\/pre>/;/^Nothing was written.*<\/pre>$/d')" "$engine")"
    got=$(records "$adr" "$engine" read)
    expect "the same link outside the block quote is read" "+2 broken links, 1 dead heading link." "$got"
    expect "  and counted" "+Read 3 Markdown files and 4 links inside this repository." "$got"
    unread="does not read images, HTML links or links in a block quote"
    # stated PAGE — prints a finding when PAGE does not say that sentence, and
    # nothing when it does. What a comment holds is not on the page.
    stated() {
        python3 - "$1" "$unread" <<'PY'
import pathlib
import re
import sys

text = re.sub(r"<!--.*?-->", "", pathlib.Path(sys.argv[1]).read_text(), flags=re.S)
if sys.argv[2] not in text:
    print("the page does not say that the survey %s" % sys.argv[2])
PY
        status=$?
        [ "$status" -eq 0 ] || echo "the search itself exited $status"
    }
    expect "the page names the three forms of link that the survey does not read" "" \
        "$(stated "$adr")"
    expect "a page that names them only in a comment is found" "the page does not say" \
        "$(stated "$(record "s/$unread/<!-- & -->/")")"

    echo "the rule files on the page on AI coding agents"

    # 37. The page on AI coding agents shows one record, the rule file that it
    #     gives, the path for each of three agent tools, and the output for a
    #     rule file that is out of date. All of them come from one run.
    agents="$root/site/docs-for-ai-agents/index.html"
    made="$scratch/agents"
    # agent SCRIPT — the path of a new copy of that page after a sed SCRIPT.
    agent() {
        edited=$(mktemp "$scratch/agent.XXXXXX")
        sed "$1" "$agents" > "$edited"
        echo "$edited"
    }
    expect "the engine writes a rule file for each of the three agent tools" "" \
        "$(rulefiles "$made" "$engine")"
    expect "the page on AI coding agents shows what generate writes" "" "$(ruled "$agents" "$made")"
    got=$(ruled "$(agent 's/^Read that document before you edit/Obey that document before you edit/')" "$made")
    expect "a rule file with one other word is found" "-Obey that document before you edit these files." "$got"
    expect "  and the finding shows the line of the engine" "+Read that document before you edit these files." "$got"
    expect "a page with no rule file is refused, not passed" "has 0 blocks of the class quotes-rule-file" \
        "$(ruled "$(agent 's/ quotes-rule-file"/"/')" "$made")"
    expect "a rule file in a comment is not on the page" "has 0 blocks of the class quotes-rule-file" \
        "$(ruled "$(agent 's/<pre class="block wrapped quotes-rule-file">/<!--&/;s/^Read that document.*<\/pre>/&-->/')" "$made")"
    expect "a second rule file is refused" "has 2 blocks of the class quotes-rule-file" \
        "$(ruled "$(agent 's/^<\/body>/<pre class="quotes-rule-file">x<\/pre>&/')" "$made")"
    expect "a record with another pattern than the rule file is found" "+    - src/queue/**" \
        "$(ruled "$(agent 's/^    - src\/queue\/\*\*/    - src\/api\/**/')" "$made")"
    expect "a table with a wrong path is found" "the table gives" \
        "$(ruled "$(agent 's/<wbr>AGENTS\.md<\/code><\/td>/<wbr>AGENT.md<\/code><\/td>/')" "$made")"
    expect "a table that gives a path to the wrong tool is found" "the table gives" \
        "$(ruled "$(agent 's/<td>Codex</<td>CodeX</;s/<td>Copilot CLI</<td>Codex</;s/<td>CodeX</<td>Copilot CLI</')" "$made")"
    expect "a page that names another setting is found" 'does not give the line `harness: codex`' \
        "$(ruled "$(agent 's/harness: codex/harness: openai/')" "$made")"
    expect "a setting that only starts with the right one is found" 'does not give the line `harness: codex`' \
        "$(ruled "$(agent 's/harness: codex</harness: codexx</')" "$made")"
    expect "a table that gives the default to another tool is found" "the table gives" \
        "$(ruled "$(agent 's/<td>Claude Code (default)</<td>Claude Code</;s/<td>Codex</<td>Codex (default)</')" "$made")"
    expect "a caption that names another rule file is found" \
        "the caption of quotes-rule-file does not name .claude/rules/ACME-DR-0001.md" \
        "$(ruled "$(agent '/The whole of/s/ACME-DR-0001\.md/ACME-DR-0009.md/')" "$made")"
    expect "a caption that names another record is found" \
        "the caption of quotes-record does not name docs/decisions/0001-deliver-at-least-once.md" \
        "$(ruled "$(agent '/The header of/s/0001-deliver-at-least-once\.md/0002-deliver-at-least-once.md/')" "$made")"
    expect "an output of generate --check with other words is found" \
        "+    committed, and it is not what this corpus and this lock produce" \
        "$(ruled "$(agent 's/^    committed, and it is not what/    old, and not what/')" "$made")"
    expect "a page that is not there is refused, not passed" "the comparison itself exited 1" \
        "$(ruled "$scratch/no-page" "$made" 2>/dev/null)"
    expect "an edit to the page outside what is held passes" "" \
        "$(ruled "$(agent 's/<title>[^<]*/<title>Another title/')" "$made")"

    # 38. An engine that writes other words, and engines that fail.
    expect "an engine that writes another rule file still runs" "" \
        "$(rulefiles "$scratch/agents-words" "$(wrapped '"$real" "$@"; status=$?; [ ! -d .claude/rules ] || sed -i "s/^Read that/Open that/" .claude/rules/*.md; exit $status')")"
    expect "  and the page is then found" "+Open that document before you edit these files." \
        "$(ruled "$agents" "$scratch/agents-words")"
    expect "an engine that does the work and exits 3 is found" "the engine exited 3" \
        "$(rulefiles "$scratch/agents-fails" "$(wrapped '"$real" "$@"; exit 3')")"
    expect "an engine whose check passes an old rule file is found" "exited 0, and it must exit 1" \
        "$(rulefiles "$scratch/agents-passes" "$(wrapped '"$real" "$@" || [ "$*" = "generate --check" ]')")"
    expect "an engine that drops the line that marks the file still runs" "" \
        "$(rulefiles "$scratch/agents-mark" "$(wrapped '"$real" "$@"; status=$?; [ ! -d .claude/rules ] || sed -i "/headwater:generated/d" .claude/rules/*.md; exit $status')")"
    expect "  and the page is then found" "has 0 lines that mark it as generated" \
        "$(ruled "$agents" "$scratch/agents-mark")"
    expect "an engine that names a second file for a tool still runs" "" \
        "$(rulefiles "$scratch/agents-two" "$(wrapped '"$real" "$@"; status=$?; [ "$*" != generate ] || echo "  agent_rules src/queue/deliver.rs"; exit $status')")"
    expect "  and the page is then found" "generate wrote 2 rule files for codex" \
        "$(ruled "$agents" "$scratch/agents-two")"
    # The caller's repository is a path that nothing has made. A git command
    # that reads its variables makes it.
    expect "a caller that is a git hook gets the same rule files" "" \
        "$(GIT_DIR="$scratch/caller" GIT_WORK_TREE="$scratch/caller" GIT_INDEX_FILE="$scratch/caller/index" && \
            export GIT_DIR GIT_WORK_TREE GIT_INDEX_FILE && rulefiles "$scratch/agents-hook" "$engine")"
    expect "  and its own repository is not written" "" "$(ls -d "$scratch/caller" 2>/dev/null)"

    echo "the sentences on the home page about a one-sided replacement and about links"

    # 39. The control: the engine gives each pair the verdict that the page
    #     states, and the page still states it.
    expect "check --strict gives each pair of records the verdict that the home page states" "" \
        "$(pairs "$scratch/pairs" "$engine")"
    expect "check reports the dead links that the home page says it reads, and no other" "" \
        "$(linked "$scratch/pairs" "$scratch/links" "$engine")"
    expect "the home page shows each sentence that those cases stand behind" "" "$(promised "$home")"

    # 40. An engine that gives one case another verdict. Each line changes one
    #     side alone, so a case that nothing reads would show here.
    got=$(pairs "$scratch/pairs-lax" "$(wrapped '"$real" "$@" || [ "$*" = "check --strict" ]')")
    for name in new-names-old new-names-old-at-superseded old-names-new old-names-a-draft; do
        expect "an engine that passes each one-sided pair is found at $name" \
            "$name: check --strict exited 0, and the page says 1" "$got"
    done
    got=$(pairs "$scratch/pairs-drafts" "$(wrapped '"$real" "$@"; status=$?; [ "$*" != "check --strict" ] || ! grep -q "^status: draft" docs/decisions/*.md || exit 1; exit $status')")
    for name in draft-old-names-new draft-new-names-old; do
        expect "an engine that fails a draft that names the other is found at $name" \
            "$name: check --strict exited 1, and the page says 0" "$got"
    done
    got=$(pairs "$scratch/pairs-fails" "$(wrapped '"$real" "$@"; status=$?; [ "$*" != "check --strict" ] || exit 1; exit $status')")
    for name in neither-names superseded-names-nothing both-name; do
        expect "an engine that fails each pair is found at $name" \
            "$name: check --strict exited 1, and the page says 0" "$got"
    done
    got=$(pairs "$scratch/pairs-other" "$(wrapped '"$real" "$@" > out.txt; status=$?; sed "s/ owes / has /" out.txt; rm out.txt; exit $status')")
    expect "an engine that fails the pair for another reason is found when the new record names the old" \
        'new-names-old: no finding says that docs/decisions/0001-store-attempts.md owes `superseded_by`' "$got"
    expect "  and when the old record names the new" \
        'old-names-new: no finding says that docs/decisions/0002-deliver-once.md owes `supersedes`' "$got"
    expect "an engine that reports a draft and passes it is found" \
        "draft-new-names-old: a finding says that a record owes a relation" \
        "$(pairs "$scratch/pairs-reports" "$(wrapped '"$real" "$@"; status=$?; [ "$*" != "check --strict" ] || echo "  0001 owes \`superseded_by\`"; exit $status')")"

    # 41. The warning. The rule is still counted by name in the output of the
    #     engine that drops the finding, and that count is not the finding.
    expect "an engine that drops the warning is found" \
        "superseded-names-nothing: no warning says that the record names no replacement" \
        "$(pairs "$scratch/pairs-silent" "$(wrapped '"$real" "$@" > out.txt; status=$?; sed "/lifecycle\.successor\.absent: /d" out.txt; rm out.txt; exit $status')")"
    expect "an engine that warns about a pair that names both is found" \
        "both-name: a warning says that a record with a replacement names none" \
        "$(pairs "$scratch/pairs-warns" "$(wrapped '"$real" "$@"; status=$?; [ "$*" != "check --strict" ] || printf "  docs/decisions/0001-store-attempts.md:3:1 ▲ warn\n    lifecycle.successor.absent: none\n"; exit $status')")"
    expect "an engine that resolves no package is found" "the engine exited 3 before it had read one pair" \
        "$(pairs "$scratch/pairs-stops" "$(wrapped '"$real" "$@"; exit 3')")"

    # Each page that the check skips is skipped for its own reason: the same
    # record with the name of a plain `.md` file is read.
    expect "an engine that reads an .mdx file as a record is found" \
        "the page says file, own and record: gone-file gone-mdx gone-own gone-record" \
        "$(linked "$scratch/pairs" "$scratch/links-mdx" "$(wrapped '[ ! -f docs/decisions/mdx.mdx ] || mv docs/decisions/mdx.mdx docs/decisions/0003-mdx.md; exec "$real" "$@"')")"
    expect "an engine that reads a generated file is found" \
        "the page says file, own and record: gone-file gone-generated gone-own gone-record" \
        "$(linked "$scratch/pairs" "$scratch/links-marked" "$(wrapped '[ ! -f docs/decisions/generated.md ] || sed -i /headwater:generated/d docs/decisions/generated.md; exec "$real" "$@"')")"
    expect "an engine that reads an excluded file is found" \
        "the page says file, own and record: gone-excluded gone-file gone-own gone-record" \
        "$(linked "$scratch/pairs" "$scratch/links-excluded" "$(wrapped 'sed -i "/^  exclude:/,/reason: a sample/d" .headwater/taxonomy.yml; exec "$real" "$@"')")"

    # An engine that reads one link more, and one that drops a heading link.
    expect "an engine that reads a heading link to a file with no front matter is found" \
        "the page says file, own and record: gone-file gone-own gone-plain gone-record" \
        "$(linked "$scratch/pairs" "$scratch/links-more" "$(wrapped '"$real" "$@"; status=$?; echo "  links to gone-plain"; exit $status')")"
    expect "an engine that reads no heading link to another record is found" \
        "the page says file, own and record: gone-file gone-own " \
        "$(linked "$scratch/pairs" "$scratch/links-less" "$(wrapped '"$real" "$@" > out.txt; status=$?; sed "s/gone-record//" out.txt; rm out.txt; exit $status')")"

    # 42. A page that loses, changes, hides or repeats a held sentence.
    while read -r words; do
        expect "a page that loses \"${words%%[.\\]*}\" is found" "shows this sentence 0 times" \
            "$(promised "$(page "s/$words//")")"
    done <<'WORDS'
Headwater fails the commit until they do\.
If nobody wrote that a document was replaced, it passes\.
Once a document names the one it replaced, or the one that replaced it, the commit fails until the other names it back\.
The commit still passes when the document that names the other is a draft\.
that names no replacement gets a warning, and the commit passes\.
, once that record is not a draft, is recorded on both
When a record that is not a draft names the other, the commit fails until both say so\.
generated or excluded files,
, when its target is also such a file
WORDS
    expect "a held sentence in a comment is not on the page" "shows this sentence 0 times" \
        "$(promised "$(page 's/If nobody wrote that a document was replaced, it passes\./<!--&-->/')")"
    expect "a held sentence that the page shows twice is found" "shows this sentence 2 times" \
        "$(promised "$(page 's/If nobody wrote that a document was replaced, it passes\./& &/')")"
    expect "an edit to the home page outside the held sentences passes" "" \
        "$(promised "$(page 's/Common questions/Questions/')")"
fi

echo
echo "$passed passed, $failed failed"
[ "$failed" -eq 0 ]
