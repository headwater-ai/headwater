#!/bin/sh
# What holds `tools/site/check-site-canonical.py`.
#
# The check layer (docs/spec/check-layer.md) refuses a check that ships with no failing fixture, and the reason
# carries to a gate: a gate that has refused nothing is a gate nobody has seen
# work. Every refusal below is provoked on purpose, and so is every pass,
# because a gate that refuses everything is as useless as one that refuses
# nothing. `tools/site/site-fragments-fixtures.sh` is the shape.
#
# Run it from anywhere:
#     sh tools/site/site-canonical-fixtures.sh
#
# # THE ASSUMPTION IT STATES, AND FAILS ON
#
# The cases over the real corpus need a built generated half. This states that
# and stops when there is none, rather than reporting a row of passes over an
# empty directory. That is the same posture the tool itself takes when it is
# pointed at a directory with no page in it.
#
# # THE TWO CASES THIS SUITE EXISTS FOR
#
# Case 4 deletes the canonical element from one page of the real build, and
# case 5 points one page's canonical at another URL. Those are the two ways the
# gate can be needed, and a presence-only grep would pass case 5. Both run over
# a scratch copy, so neither touches the build in this checkout.
#
# # AND THE TWO IT HOLDS FOR THE ICON
#
# The tool also holds the icon of each page, and every generated page linked
# the stock one of MkDocs until #2600. Case 5a puts that link back on one page
# of the real build, and case 5b puts it back on `404.html`, which is exempt
# from the canonical test alone. Both run over the same scratch copy.
#
# # WHAT IT WRITES
#
# Nothing inside this checkout. Every case runs under `mktemp -d`, and the
# directory goes on an interrupt. `tools/repo/scratch.sh` checks each path
# before this deletes it.

set -u

root=$(cd "$(dirname "$0")/../.." && pwd)
tool="$root/tools/site/check-site-canonical.py"
build="$root/.headwater/site-build"
hand="$root/site"
origin="https://headwater.tools"

# The icon that each page must link, written here a second time and not read out
# of the tool. A suite that took it from there would pass a typo in it.
mark="<link rel=\"icon\" href=\"data:image/svg+xml,<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 100 100'><text y='.9em' font-size='90'>🜄</text></svg>\">"

if [ ! -f "$tool" ]; then
    echo "no checker at \`tools/site/check-site-canonical.py\`." >&2
    exit 1
fi

if [ ! -d "$build" ]; then
    echo "no generated half at \`.headwater/site-build\`, so the cases over the" >&2
    echo "  real corpus cannot run. Build it first:" >&2
    echo "        python3 -m mkdocs build --strict" >&2
    exit 1
fi

. "$root/tools/repo/scratch.sh"
scratch=$(mktemp -d) || exit 1
scratch_root "$scratch" || exit 1
trap 'scratch_rm "$scratch"' EXIT HUP INT TERM

passed=0
failed=0

# report NAME EXPECTED-STATUS ACTUAL-STATUS [SUBSTRING-THAT-MUST-APPEAR FILE]
report() {
    name=$1
    want=$2
    got=$3
    ok=yes
    if [ "$want" != "$got" ]; then
        ok=no
        why="expected exit $want, got $got"
    fi
    if [ "$ok" = yes ] && [ $# -ge 5 ] && [ -n "$4" ]; then
        if ! grep -qF -- "$4" "$5"; then
            ok=no
            why="exit $got as expected, but the report never said: $4"
        fi
    fi
    if [ "$ok" = yes ]; then
        passed=$((passed + 1))
        echo "  ok    $name"
    else
        failed=$((failed + 1))
        echo "  FAIL  $name"
        echo "          $why"
    fi
}

run() {
    # run DIR [extra args...] -> writes $scratch/out and $scratch/err
    dir=$1
    shift
    ( cd "$root" && python3 "$tool" "$dir" "$@" >"$scratch/out" 2>"$scratch/err" )
    echo $?
}

# page DIR RELATIVE-PATH [CANONICAL-HREF ...]
# Writes a minimal page carrying one `<link rel="canonical">` per href given,
# and none at all when no href is given. It writes the lines of `$icons` too,
# which hold the mark unless a case sets them, so a case about the canonical URL
# fails for that and not for the icon.
icons=$mark
page() {
    dir=$1
    rel=$2
    shift 2
    mkdir -p "$dir/$(dirname "$rel")"
    {
        printf '<!DOCTYPE html>\n<html><head>\n'
        for href in "$@"; do
            printf '<link rel="canonical" href="%s">\n' "$href"
        done
        printf '%s\n' "$icons"
        printf '<title>a page</title>\n</head><body><p>%s</p></body></html>\n' "$rel"
    } >"$dir/$rel"
}

echo "over the generated half of the real site"

# 1. The corpus as it stands. A failure here is a real defect rather than a
#    broken fixture.
status=$(run "$build")
report "every generated page carries its own canonical URL" 0 "$status"

# 2. The denominator is stated and is not zero. A run that checked nothing
#    would report zero findings too, and that is the pass this suite must not
#    accept on the corpus's behalf.
if grep -qE '[1-9][0-9]* of [1-9][0-9]* pages carry one canonical URL' "$scratch/out"; then
    passed=$((passed + 1)); echo "  ok    it states a non-zero denominator"
else
    failed=$((failed + 1)); echo "  FAIL  it states a non-zero denominator"
    echo "          it reported: $(tail -1 "$scratch/out")"
fi

# 3. The one exemption is named on every run rather than being silent. An
#    exemption nobody can see is indistinguishable from a page the walk missed.
report "it names \`404.html\` as the exempt page" 0 "$status" \
    "Exempt: 404.html." "$scratch/out"
report "  and says that the icon is not exempt there" 0 "$status" \
    "That exemption covers the canonical URL and not the icon." "$scratch/out"

# 2a. The icon has a denominator of its own, and it is every page of the build,
#     counted here with `find` and not by the tool.
pages=$(find "$build" -name '*.html' -type f | wc -l | tr -d ' ')
report "every generated page links the Headwater mark, \`404.html\` included" 0 "$status" \
    "$pages of $pages pages link one icon, the Headwater mark." "$scratch/out"

echo
echo "over the hand-built half of the real site"

# 3a. The eight pages under `site/` carried no canonical URL at all until
#     #1012, which is the gap the tool's own header used to call a separate,
#     unresolved question. A failure here is that regression back, not a
#     broken fixture.
status=$(run "$hand")
report "every hand-built page carries its own canonical URL" 0 "$status"

# 3b. The denominator here is the eight pages named in #1012, none of them
#     `404.html`, so it is stated with no exemption at all.
report "it states the denominator with no exemption" 0 "$status" \
    "pages carry one canonical URL naming the URL they are served at" \
    "$scratch/out"
report "  and exempts none of them" 0 "$status" "Exempt: none." "$scratch/out"
pages=$(find "$hand" -name '*.html' -type f | wc -l | tr -d ' ')
report "every hand-built page links the Headwater mark" 0 "$status" \
    "$pages of $pages pages link one icon, the Headwater mark." "$scratch/out"

echo
echo "over a scratch copy of the real build, with one page broken"

copy="$scratch/build"
cp -r "$build" "$copy"
victim=$(cd "$copy" && find . -name index.html | sort | sed -n '1p' | sed 's|^\./||')

# 4. THE FIRST CASE THIS SUITE EXISTS FOR. Delete the canonical from one real
#    page. This is what a dropped `site_url` does to all 302 at once.
grep -v 'rel="canonical"' "$copy/$victim" >"$scratch/stripped"
mv "$scratch/stripped" "$copy/$victim"
status=$(run "$copy")
report "a real page with its canonical deleted is refused" 1 "$status" \
    "pages carrying no canonical URL:" "$scratch/err"
report "  and the refusal names that page" 1 "$status" "$victim" "$scratch/err"

# 5. THE SECOND CASE THIS SUITE EXISTS FOR. Point one real page's canonical at
#    another URL. A gate that greps for the string `rel="canonical"` passes
#    this, and a search engine believes the wrong answer.
#
#    The page is restored from the build first. Without that line this case
#    edits the page case 4 already stripped, the `sed` matches nothing, and the
#    run exits 1 for case 4's reason while reading as a pass for this one. That
#    is the shape this whole suite is against, met inside the suite itself.
cp "$build/$victim" "$copy/$victim"
sed 's|rel="canonical" href="[^"]*"|rel="canonical" href="'"$origin"'/somewhere-else/"|' \
    "$copy/$victim" >"$scratch/pointed"
cp "$scratch/pointed" "$copy/$victim"
status=$(run "$copy")
report "a real page whose canonical names another URL is refused" 1 "$status" \
    "pages whose canonical URL is not the URL they are served at:" "$scratch/err"
report "  and the refusal names that page" 1 "$status" "$victim" "$scratch/err"
report "  and prints both the URL it says and the URL it is served at" 1 "$status" \
    "$origin/somewhere-else/" "$scratch/err"

# stock PAGE HREF
# Restores PAGE from the build, points its icon link at HREF as the stock
# template of MkDocs does, and says whether the page carries that link and the
# build does not. A replacement that matched nothing would leave a sound page,
# or an unsound build, for the next case to misread.
stock() {
    cp "$build/$1" "$copy/$1"
    sed 's|<link rel="icon" href="data:[^"]*">|<link rel="shortcut icon" href="'"$2"'">|' \
        "$copy/$1" >"$scratch/stocked"
    cp "$scratch/stocked" "$copy/$1"
    if grep -qF "<link rel=\"shortcut icon\" href=\"$2\">" "$copy/$1" &&
        ! cmp -s "$build/$1" "$copy/$1"; then
        echo changed
    else
        echo unchanged
    fi
}

# 5a. THE CASE THAT #2600 ADDED. One real page links the stock icon of MkDocs
#     again, which is what a template without the override does to all of them.
report "the stock icon replaces the mark on a real page" changed \
    "$(stock "$victim" ../img/favicon.ico)"
status=$(run "$copy")
report "a real page that links the stock icon is refused" 1 "$status" \
    "pages whose icon is not the Headwater mark:" "$scratch/err"
report "  and the refusal names that page" 1 "$status" "  $victim" "$scratch/err"
report "  and prints the icon that it links" 1 "$status" \
    "it links  ../img/favicon.ico" "$scratch/err"
report "  and the canonical URLs are not what it refuses" 1 "$status" \
    "0 with none, 0 with more than one, 0 naming another URL." "$scratch/out"
cp "$build/$victim" "$copy/$victim"

# 5b. The same on `404.html`. It is exempt from the canonical test, and an
#     exemption that took the page out of the walk would pass this.
report "the stock icon replaces the mark on \`404.html\`" changed \
    "$(stock 404.html /img/favicon.ico)"
status=$(run "$copy")
report "a real \`404.html\` that links the stock icon is refused" 1 "$status" \
    "pages whose icon is not the Headwater mark:" "$scratch/err"
report "  and the refusal names it" 1 "$status" "  404.html" "$scratch/err"

scratch_rm "$copy"

echo
echo "over scratch pages"

# 6. The passing shape, so the suite is not one that refuses everything.
good="$scratch/good"
page "$good" "spec/check-layer/index.html" "$origin/spec/check-layer/"
page "$good" "index.html" "$origin/"
status=$(run "$good")
report "a directory URL and a root page both pass" 0 "$status" \
    "2 of 2 pages" "$scratch/out"

# 7. A missing trailing slash is a different URL, and a presence grep passes it.
slash="$scratch/slash"
page "$slash" "spec/check-layer/index.html" "$origin/spec/check-layer"
status=$(run "$slash")
report "a canonical missing the trailing slash is refused" 1 "$status" \
    "1 naming another URL" "$scratch/out"

# 8. A typo in `site_url` reaches every page as a wrong origin.
typo="$scratch/typo"
page "$typo" "spec/check-layer/index.html" "https://headwater.tool/spec/check-layer/"
status=$(run "$typo")
report "a canonical on the wrong origin is refused" 1 "$status" \
    "https://headwater.tool/spec/check-layer/" "$scratch/err"

# 9. Two canonicals on one page name two answers, which is no answer.
two="$scratch/two"
page "$two" "a/index.html" "$origin/a/" "$origin/b/"
status=$(run "$two")
report "a page carrying two canonical URLs is refused" 1 "$status" \
    "pages carrying more than one canonical URL:" "$scratch/err"

# 10. A page that is not an `index.html` is served at its own path.
flat="$scratch/flat"
page "$flat" "assets/note.html" "$origin/assets/note.html"
status=$(run "$flat")
report "a page that is not an index is served at its own path" 0 "$status"

# 11. The exemption is honored: `404.html` needs no canonical.
notfound="$scratch/notfound"
page "$notfound" "a/index.html" "$origin/a/"
page "$notfound" "404.html"
status=$(run "$notfound")
report "\`404.html\` with no canonical passes" 0 "$status" \
    "Exempt: 404.html." "$scratch/out"

# 12. And the exemption is total rather than presence-only. A wrong canonical
#     on `404.html` is not read either, which is what "exempt" has to mean.
wrong404="$scratch/wrong404"
page "$wrong404" "a/index.html" "$origin/a/"
page "$wrong404" "404.html" "$origin/somewhere/"
status=$(run "$wrong404")
report "\`404.html\` is exempt from the correctness pass too" 0 "$status"

# 13. The exemption is by exact path at the root and not by file name, so a
#     shelf that publishes its own `404.html` is checked like any other page.
deep404="$scratch/deep404"
page "$deep404" "spec/404.html"
status=$(run "$deep404")
report "a \`404.html\` inside a shelf is not exempt" 1 "$status" \
    "spec/404.html" "$scratch/err"

# 14. An empty directory satisfies both assertions vacuously. That is exit 2.
empty="$scratch/empty"
mkdir -p "$empty"
status=$(run "$empty")
report "an empty directory is refused rather than passed" 2 "$status" \
    "would report success without looking" "$scratch/err"

# 15. So is a directory whose only page is the exempt one. The population is
#     empty after the exemption, and the exemption must not create a vacuous
#     pass.
only404="$scratch/only404"
page "$only404" "404.html"
status=$(run "$only404")
report "a directory holding only the exempt page is refused" 2 "$status" \
    "1 of them exempt" "$scratch/err"

# 16. A directory that is not there at all is an environment failure and not a
#     finding, and it names the command that produces one.
status=$(run "$scratch/no-such-directory")
report "a missing directory exits 2 and names \`mkdocs build\`" 2 "$status" \
    "mkdocs build --strict" "$scratch/err"

# 17. `--site-url` is what makes this tool independent of `mkdocs.yml`, and it
#     accepts the origin with or without a trailing slash.
status=$(run "$good" --site-url "$origin")
report "\`--site-url\` without a trailing slash gives the same verdict" 0 "$status"

# 18. And a `--site-url` that disagrees with the pages refuses them, which is
#     the whole reason the origin is stated twice.
status=$(run "$good" --site-url "https://example.invalid/")
report "a \`--site-url\` the pages disagree with is refused" 1 "$status" \
    "2 naming another URL" "$scratch/out"

# 19. The `rel` attribute is matched by token and case-insensitively, which is
#     what HTML says it means. A page carrying `rel="canonical alternate"` is
#     read, and so is `rel="Canonical"`.
tokens="$scratch/tokens"
mkdir -p "$tokens/a"
printf '<!DOCTYPE html><html><head><link rel="Canonical alternate" href="%s/a/">%s<title>t</title></head><body></body></html>\n' \
    "$origin" "$mark" >"$tokens/a/index.html"
status=$(run "$tokens")
report "a multi-token, mixed-case \`rel\` is read as a canonical" 0 "$status" \
    "1 of 1 pages" "$scratch/out"

echo
echo "over scratch pages, for the icon"

# 20. A page with no icon link. A browser asks for `/favicon.ico` then.
icons=
none="$scratch/no-icon"
page "$none" "a/index.html" "$origin/a/"
status=$(run "$none")
report "a page with no icon is refused" 1 "$status" \
    "pages linking no icon:" "$scratch/err"
report "  and the refusal names that page" 1 "$status" "  a/index.html" "$scratch/err"
report "  and the count says so" 1 "$status" \
    "0 of 1 pages link one icon, the Headwater mark." "$scratch/out"

# 21. Two icon links, and the mark is the first. The reader's browser chooses,
#     so a tool that read the first alone would pass the stock icon. `rel` is
#     matched by token and in lower case here too.
icons=$(printf '%s\n<link rel="Shortcut ICON" href="../img/favicon.ico">' "$mark")
both="$scratch/two-icons"
page "$both" "a/index.html" "$origin/a/"
status=$(run "$both")
report "a page with the mark and a second icon is refused" 1 "$status" \
    "pages linking more than one icon:" "$scratch/err"
report "  and the refusal names that page" 1 "$status" "  a/index.html" "$scratch/err"

# 22. The mark twice is two links too.
icons=$(printf '%s\n%s' "$mark" "$mark")
twice="$scratch/mark-twice"
page "$twice" "a/index.html" "$origin/a/"
status=$(run "$twice")
report "a page with the mark twice is refused" 1 "$status" \
    "pages linking more than one icon:" "$scratch/err"

# 23. An icon link with no `href` names nothing. It is a link and not the mark.
icons='<link rel="icon">'
bare="$scratch/bare-icon"
page "$bare" "a/index.html" "$origin/a/"
status=$(run "$bare")
report "an icon link with no \`href\` is refused" 1 "$status" \
    "pages whose icon is not the Headwater mark:" "$scratch/err"
report "  and the refusal says that there is none" 1 "$status" \
    "it links  an icon with no href" "$scratch/err"

# 24. `apple-touch-icon` is another relation. It is no second icon, and it does
#     not stand in for the mark.
touch_icon='<link rel="apple-touch-icon" href="/touch.png">'
icons=$(printf '%s\n%s' "$mark" "$touch_icon")
apple="$scratch/apple"
page "$apple" "a/index.html" "$origin/a/"
status=$(run "$apple")
report "an \`apple-touch-icon\` beside the mark passes" 0 "$status"
icons=$touch_icon
alone="$scratch/apple-alone"
page "$alone" "a/index.html" "$origin/a/"
status=$(run "$alone")
report "  and it does not stand in for the mark" 1 "$status" \
    "pages linking no icon:" "$scratch/err"

# 25. One page can fail for both reasons, and the report carries both.
icons=
neither="$scratch/neither"
page "$neither" "a/index.html"
status=$(run "$neither")
report "a page with no canonical and no icon is refused for the first" 1 "$status" \
    "pages carrying no canonical URL:" "$scratch/err"
report "  and for the second" 1 "$status" "pages linking no icon:" "$scratch/err"

# 26. Another glyph in the same data URI is another icon. A tool that accepted
#     every `data:` link would pass it.
icons=$(printf '%s' "$mark" | sed 's/🜄/🜁/')
glyph="$scratch/other-glyph"
page "$glyph" "a/index.html" "$origin/a/"
report "the other glyph replaces the glyph of the mark" 0 \
    "$(grep -q '🜁' "$glyph/a/index.html"; echo $?)"
status=$(run "$glyph")
report "the data URI of the mark with another glyph is refused" 1 "$status" \
    "pages whose icon is not the Headwater mark:" "$scratch/err"

# 27. The glyph of the mark at another size is not the mark. A tool that looked
#     for the glyph alone would pass it.
icons=$(printf '%s' "$mark" | sed "s/font-size='90'/font-size='80'/")
size="$scratch/other-size"
page "$size" "a/index.html" "$origin/a/"
report "the other size replaces the size of the mark" 0 \
    "$(grep -q "font-size='80'" "$size/a/index.html"; echo $?)"
status=$(run "$size")
report "the mark at another size is refused" 1 "$status" \
    "pages whose icon is not the Headwater mark:" "$scratch/err"
icons=$mark

# 28. An icon link in the body is an icon link. A tool that stopped at `<body>`
#     would count the mark alone.
body="$scratch/icon-in-body"
mkdir -p "$body/a"
printf '<!DOCTYPE html><html><head><link rel="canonical" href="%s/a/">%s<title>t</title></head><body><link rel="icon" href="/x.png"></body></html>\n' \
    "$origin" "$mark" >"$body/a/index.html"
status=$(run "$body")
report "a second icon link in the body is refused" 1 "$status" \
    "pages linking more than one icon:" "$scratch/err"

echo
echo "$passed passed, $failed failed"
[ "$failed" -eq 0 ]
