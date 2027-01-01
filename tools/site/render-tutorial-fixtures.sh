#!/bin/sh
# What holds `tools/site/render-tutorial.py` to "Before you start".
#
# The renderer writes the tutorial page's "Before you start" section from the
# tutorial document, and it refuses a document whose prose names a version
# other than the tag in its own download link (#1138). Each case below plants
# one drift in a scratch copy of the page or the document and runs the
# renderer there. The script prints how many cases ran, because an empty run
# is not a pass.

set -u

root=$(cd "$(dirname "$0")/../.." && pwd)
tool="$root/tools/site/render-tutorial.py"
doc_rel=docs/tutorials/your-first-governed-corpus.md
page_rel=site/tutorial/index.html

for f in "$tool" "$root/$doc_rel" "$root/$page_rel"; do
    if [ ! -f "$f" ]; then
        echo "render-tutorial-fixtures: no file at \`$f\`." >&2
        exit 1
    fi
done

# The release the document pins, read from its download link, so that the
# plants below follow each release rather than naming one (#1348).
pin=$(sed -n 's|.*releases/download/v\([0-9][0-9.]*\)/.*|\1|p' "$root/$doc_rel" | head -1)
if [ -z "$pin" ]; then
    echo "render-tutorial-fixtures: \`$doc_rel\` has no release download link to read the pin from." >&2
    exit 1
fi

. "$root/tools/repo/scratch.sh"
scratch=$(mktemp -d) || exit 1
scratch_root "$scratch" || exit 1
trap 'scratch_rm "$scratch"' EXIT HUP INT TERM

passed=0
failed=0

# copy NAME: a scratch root the renderer resolves as its own, since it reads
# `parents[2]` of its own path.
copy() {
    d="$scratch/$1"
    mkdir -p "$d/tools/site" "$d/site/tutorial" "$d/docs/tutorials"
    cp "$tool" "$d/tools/site/"
    cp "$root/$page_rel" "$d/$page_rel"
    cp "$root/$doc_rel" "$d/$doc_rel"
    echo "$d"
}

# plant FILE OLD NEW: replace the first OLD with NEW, and fail the case when
# OLD is not there, so that a fixture that plants nothing never passes.
plant() {
    python3 -c '
import sys, pathlib
p, old, new = pathlib.Path(sys.argv[1]), sys.argv[2], sys.argv[3]
t = p.read_text()
if old not in t:
    sys.exit("plant: %r is not in %s" % (old, p))
p.write_text(t.replace(old, new, 1))
' "$1" "$2" "$3"
}

# run ROOT ARGS...: run the renderer in ROOT and print its exit status.
run() {
    r=$1
    shift
    python3 "$r/tools/site/render-tutorial.py" "$@" >"$scratch/out" 2>"$scratch/err"
    echo $?
}

# report NAME EXPECTED-STATUS ACTUAL-STATUS REQUIRED-TEXT
report() {
    if [ "$2" = "$3" ] && cat "$scratch/out" "$scratch/err" | grep -qF -- "$4"; then
        passed=$((passed + 1))
        echo "  ok    $1"
    else
        failed=$((failed + 1))
        echo "  FAIL  $1 (want exit $2 and \"$4\", got exit $3)"
        sed 's/^/        /' "$scratch/out" "$scratch/err"
    fi
}

echo "the control"
d=$(copy control)
report "an unchanged copy matches" 0 "$(run "$d" --check)" "matches the document"

echo "page drift"
d=$(copy page-prose)
if plant "$d/$page_rel" "This installs version $pin" "This installs version 0.2.1"; then
    report "a changed version on the page is stale" 1 "$(run "$d" --check)" "stale"
else
    report "a changed version on the page is stale" planted unplanted ""
fi

d=$(copy page-block)
if plant "$d/$page_rel" '<pre class="cmd verbatim">mkdir -p ~/.local/bin' '<pre class="cmd verbatim">mkdir -p ~/.local/bin
echo planted'; then
    report "a line added to the install block is stale" 1 "$(run "$d" --check)" "stale"
else
    report "a line added to the install block is stale" planted unplanted ""
fi

echo "document drift"
d=$(copy doc-prereq)
if plant "$d/$doc_rel" "- About twenty minutes." "- About twenty minutes.
- A planted prerequisite."; then
    report "a prerequisite added to the document makes the page stale" 1 "$(run "$d" --check)" "stale"
else
    report "a prerequisite added to the document makes the page stale" planted unplanted ""
fi

d=$(copy doc-version)
if plant "$d/$doc_rel" "This installs version $pin" "This installs version 0.2.1"; then
    report "prose naming another version stops --check" 1 "$(run "$d" --check)" "0.2.1"
    report "prose naming another version stops a write, naming the pin" 1 "$(run "$d")" "$pin"
else
    report "prose naming another version stops the renderer" planted unplanted ""
fi

# refuse NAME DIR OLD NEW TEXT: plant NEW for OLD in the document, then
# require that a write exits 1, prints TEXT and leaves the page as it was.
refuse() {
    name=$1
    d=$(copy "$2")
    if ! plant "$d/$doc_rel" "$3" "$4"; then
        report "$name" planted unplanted ""
        return
    fi
    status=$(run "$d")
    if [ "$status" = 1 ] && ! cmp -s "$root/$page_rel" "$d/$page_rel"; then
        status="1, and the page was rewritten"
    fi
    report "$name" 1 "$status" "$5"
}

echo "every version mention answers to the one pin"
# *Before you start* names no archive but the one of its block and links no
# release page since #2621, so each of these two cases plants the mention
# beside a sentence that stays.
refuse "a macOS archive name at another version stops the renderer" mac-archive \
    "The archive holds a static build" "On macOS on Apple silicon, it is \`headwater-v0.3.0-aarch64-apple-darwin.tar.gz\`. The archive holds a static build" \
    "names version 0.3.0, and its download link pins v$pin"
refuse "a release page link at another version stops the renderer" release-tag \
    "The archive holds a static build" "Each archive has a checksum file on [the release page](https://github.com/headwater-ai/headwater/releases/tag/v0.3.0). The archive holds a static build" \
    "names version 0.3.0, and its download link pins v$pin"
refuse "a second download link at another version stops the renderer" two-pins \
    "mkdir -p ~/.local/bin
curl" "mkdir -p ~/.local/bin
curl -fsSLO https://github.com/headwater-ai/headwater/releases/download/v0.3.0/headwater-v0.3.0-x86_64-unknown-linux-musl.tar.gz
curl" \
    "pins 2 (0.3.0, $pin)"
# Two planted versions far past any pin, whose minors have one and two
# digits: a string sort prints 2.10.0 before 2.9.0.
refuse "two more download links are listed in version order" numeric-pins \
    "mkdir -p ~/.local/bin
curl" "mkdir -p ~/.local/bin
curl -fsSLO https://github.com/headwater-ai/headwater/releases/download/v2.10.0/headwater-v2.10.0-x86_64-unknown-linux-musl.tar.gz
curl -fsSLO https://github.com/headwater-ai/headwater/releases/download/v2.9.0/headwater-v2.9.0-x86_64-unknown-linux-musl.tar.gz
curl" \
    "pins 3 ($pin, 2.9.0, 2.10.0)"
refuse "a tag in a code span at another version stops the renderer" code-span \
    "This installs version $pin" 'This installs `v0.3.0`' \
    "names version 0.3.0"
refuse "a version number in a code span stops the renderer" version-span \
    "This installs version $pin" 'This installs version `0.3.0`' \
    "names version 0.3.0"
refuse "a capitalized Version stops the renderer" version-capital \
    "This installs version $pin" "This installs Version 0.3.0" \
    "names version 0.3.0"

echo "a block shape the renderer cannot write is refused, by line"
refuse "a numbered list is refused" numbered \
    "- About twenty minutes." "- About twenty minutes.

1. A numbered item." \
    "your-first-governed-corpus.md line"
refuse "a numbered line under a bullet is refused" numbered-glued \
    "- About twenty minutes." "- About twenty minutes.
1. A numbered line under the bullet." \
    "your-first-governed-corpus.md line"
refuse "an indented sub-bullet is refused" sub-bullet \
    "- About twenty minutes." "- About twenty minutes.
  - An indented sub-item." \
    "your-first-governed-corpus.md line"

refuse "a table is refused" table \
    "- About twenty minutes." "- About twenty minutes.

| tool | why |
|---|---|
| git | history |" \
    "your-first-governed-corpus.md line"
refuse "an inner heading is refused" inner-heading \
    "Three facts about the blocks below." "### Facts

Three facts about the blocks below." \
    "your-first-governed-corpus.md line"
refuse "a quote is refused" quote \
    "- About twenty minutes." "- About twenty minutes.

> A quoted line." \
    "your-first-governed-corpus.md line"
refuse "a star bullet is refused" star-bullet \
    "- About twenty minutes." "- About twenty minutes.
* A star bullet." \
    "your-first-governed-corpus.md line"

echo "a heading the renderer reads"
refuse "a renamed Before you start heading is refused by name" renamed \
    "## Before you start" "## Before you begin" \
    'has no `## Before you start` section'

echo "a link the reader can follow"
# The pointer to the install page is the one way to the instructions for a
# machine the block does not serve (#2621). A link to an absolute `https://`
# address stays a link on the page, and a link to a path of this repository
# stays plain text, because the renderer derives no site address for it.
#
# linked NAME DIR OLD NEW WANT-STATUS TEXT: plant NEW for OLD in the document,
# write the page, and require that TEXT is on the page (`yes`) or is not (`no`).
linked() {
    d=$(copy "$2")
    if ! plant "$d/$doc_rel" "$3" "$4"; then
        report "$1" planted unplanted ""
        return
    fi
    status=$(run "$d")
    if grep -qF -- "$6" "$d/$page_rel"; then there=yes; else there=no; fi
    cp "$d/$page_rel" "$scratch/out"
    : >"$scratch/err"
    if [ "$status" = 0 ] && [ "$there" = "$5" ]; then
        report "$1" 0 0 ""
    else
        report "$1" "exit 0 and $5" "exit $status and $there" "$6"
    fi
}
d=$(copy link-control)
if grep -qF '<a href="https://headwater.tools/install/">the install page</a>' "$d/$page_rel"; then
    report "the committed page links the install page" 0 "$(run "$d" --check)" "matches the document"
else
    report "the committed page links the install page" linked unlinked ""
fi
linked "an absolute https link stays a link" link-https \
    "follow [the install page](https://headwater.tools/install/)" \
    "follow [the planted page](https://example.org/planted/)" \
    yes '<a href="https://example.org/planted/">the planted page</a>'
linked "a link to a path of this repository stays plain text" link-relative \
    "follow [the install page](https://headwater.tools/install/)" \
    "follow [the planted page](../how-to/planted.md)" \
    no 'planted.md'
linked "and its text stays on the page" link-relative-text \
    "follow [the install page](https://headwater.tools/install/)" \
    "follow [the planted page](../how-to/planted.md)" \
    yes 'follow the planted page in place'
linked "a plain http link stays plain text" link-http \
    "follow [the install page](https://headwater.tools/install/)" \
    "follow [the planted page](http://example.org/planted/)" \
    no 'example.org'

echo "the word list agrees with the document on an obligation"
# The renderer carries the word list over from the page on disk, so `--check`
# is green while an entry there is stale (#2659). This compares the two texts
# and holds no wording of its own.
#
# obligation DIR: exit 0 when the Obligation entry of the page's word list is
# the first sentence of the document's **Obligation** entry, and print which
# it is. An entry that is missing, or is there twice, is a failure.
obligation() {
    python3 - "$1/$doc_rel" "$1/$page_rel" >"$scratch/out" 2>"$scratch/err" <<'PY'
import html, pathlib, re, sys
doc = pathlib.Path(sys.argv[1]).read_text(encoding='utf-8')
page = pathlib.Path(sys.argv[2]).read_text(encoding='utf-8')
entry = re.findall(r'^\*\*Obligation\.\*\* (.+)$', doc, re.M)
word = re.findall(r'<strong>Obligation\.</strong> <span>(.*?)</span></div>', page)
if len(entry) != 1 or len(word) != 1:
    sys.exit(f'obligation: {len(entry)} entries in the document and {len(word)} on the page, not 1 and 1')
first = re.split(r'(?<=\.) ', entry[0])[0].replace('`', '')
shown = html.unescape(re.sub(r'<[^>]+>', '', word[0]))
if first != shown:
    sys.exit(f'obligation: the texts differ\n  document: {first}\n  page:     {shown}')
print('obligation: the texts agree')
PY
    echo $?
}
d=$(copy obligation-control)
report "the word list gives the document's first sentence" 0 "$(obligation "$d")" "the texts agree"
d=$(copy obligation-page)
if plant "$d/$page_rel" "<strong>Obligation.</strong> <span>A claim" "<strong>Obligation.</strong> <span>A planted claim"; then
    report "a changed entry on the page is a difference" 1 "$(obligation "$d")" "the texts differ"
else
    report "a changed entry on the page is a difference" planted unplanted ""
fi
d=$(copy obligation-doc)
if plant "$d/$doc_rel" "**Obligation.** A claim" "**Obligation.** A planted claim"; then
    report "a changed entry in the document is a difference" 1 "$(obligation "$d")" "the texts differ"
else
    report "a changed entry in the document is a difference" planted unplanted ""
fi

echo "$((passed + failed)) cases ran: $passed passed; $failed failed"
[ "$failed" -eq 0 ] && [ "$passed" -gt 0 ]
