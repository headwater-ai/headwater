#!/bin/sh
# What holds `tools/site/check-site-analytics.py`.
#
# The check layer (docs/spec/check-layer.md) refuses a check that ships with no
# failing fixture. The checker says that a visit left each page and that no
# content policy refused anything. So each case below breaks one thing in a
# copy of two committed pages and their `_headers`, and the checker must name
# it. The first of them is the defect of #2388 itself: a policy that does not
# admit the tag, which every other check over this site passed for four months.
#
# Run it from anywhere:
#     sh tools/site/site-analytics-fixtures.sh
#
# No case sends anything to Google. The checker answers for every host name on
# 127.0.0.1, and its header says how.
#
# # WHAT IT WRITES
#
# Nothing inside this checkout. The copies go in a new temporary directory,
# under `HEADWATER_SCRATCH` where that names one. On the way out the suite
# removes each file it wrote by its own name, and then the empty directories.
# It deletes nothing it did not name.

set -u

root=$(cd "$(dirname "$0")/../.." && pwd)
tool="$root/tools/site/check-site-analytics.py"

scratch=$(mktemp -d "${HEADWATER_SCRATCH:-${TMPDIR:-/tmp}}/site-analytics-fixtures.XXXXXX") || exit 1
tidy() {
    rm -f "$scratch/browser" "$scratch/site/_headers" "$scratch/site/index.html" "$scratch/site/glossary/index.html" \
        "$scratch/tag.js" "$scratch/more.js" "$scratch/out"
    rmdir "$scratch/site/glossary" "$scratch/site" "$scratch" 2>/dev/null
}
trap tidy EXIT
trap 'exit 130' INT HUP
trap 'exit 143' TERM

site="$scratch/site"
mkdir -p "$site/glossary"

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

fresh() {
    cp "$root/site/_headers" "$site/_headers"
    cp "$root/site/index.html" "$site/index.html"
    cp "$root/site/glossary/index.html" "$site/glossary/index.html"
}

# plant FILE SED — one edit to one file of the copy. An edit that changes
# nothing leaves the case to measure nothing, so it is a failure of its own.
plant() {
    sed "$2" "$root/site/$1" >"$site/$1"
    if cmp -s "$root/site/$1" "$site/$1"; then
        fail "a planted edit to $1" "the edit changed nothing: $2"
    fi
}

# expect NAME STATUS SUBSTRING [argument...] — run the checker over the copy.
expect() {
    name=$1 want=$2 say=$3
    shift 3
    python3 "$tool" "$site" "$@" >"$scratch/out" 2>&1
    got=$?
    if [ "$got" != "$want" ]; then
        fail "$name" "expected exit $want, got $got: $(tail -n 1 "$scratch/out")"
    elif ! grep -qF -- "$say" "$scratch/out"; then
        fail "$name" "exit $got as expected, but the report never said: $say"
    else
        pass "$name"
    fi
    fresh
}

fresh
python3 "$tool" "$site" --path / >"$scratch/out" 2>&1
if [ $? = 3 ]; then
    cat "$scratch/out" >&2
    exit 3
fi

echo "the pages as they are committed"

expect "each page sends one visit, and no policy refuses anything" 0 \
    "0 of 4 loads failed, over 2 pages as headwater.tools: 4 visits, 0 refusals by a content policy, 8 diagnostics" --loads 2
expect "a visitor in France gets no cookie" 0 "0 of 4 loads failed" --region FR --denied --loads 2
expect "  and neither does one in Switzerland" 0 "0 of 2 loads failed" --region CH --denied
expect "  and that is not what a visitor in Australia gets" 1 "the visit says gcs=G101, not G100" --region AU --denied
expect "a page served under another host name sends nothing" 0 \
    "0 of 2 loads failed, over 2 pages as preview.example: 0 visits" --host preview.example
expect "a page whose tag never arrives is still whole" 0 \
    "0 of 2 loads failed, over 2 pages as headwater.tools: 0 visits, 0 refusals" --tag-down

echo "a content policy that does not admit the tag"

plant _headers '/^\/\*$/,/^$/s/ https:\/\/[^ ;]*//g'
expect "the wide policy without the hosts" 1 \
    "/glossary/: a content policy refused https://www.googletagmanager.com/gtag/js"
plant _headers '/^\/glossary\/\*$/,/^$/s/ https:\/\/[^ ;]*//g'
expect "one narrow policy without them" 1 "1 of 2 loads failed"
plant _headers '/^\/glossary\/\*$/,/^$/s/sha256-[A-Za-z0-9+\/=]*/sha256-01oNP2IsO630bR2PZWPuE0GQslT5KwkEz+Gv7tk7xMQ=/'
expect "the hash of another block" 1 "/glossary/: a content policy refused inline"
plant glossary/index.html "s/gtag('js', new Date());/gtag('js',  new Date());/"
expect "one byte moved in the block of one page" 1 "/glossary/: a content policy refused inline"
plant _headers '/^\/glossary\/\*$/,/^$/s/img-src data: https:\/\/[^ ;]*/img-src data:/'
expect "the diagnostic host missing from the images" 1 "/glossary/: a content policy refused https://www.googletagmanager.com/a"
plant _headers '/^\/glossary\/\*$/,/^$/s/ https:\/\/\*\.google-analytics\.com//'
expect "the collect hosts missing from the connections" 1 "/glossary/: a content policy refused https://www.google-analytics.com/g/collect"

echo "a tag that does more than it may"

python3 -B - "$tool" >"$scratch/tag.js" <<'PY'
import importlib.util, sys
spec = importlib.util.spec_from_file_location("checker", sys.argv[1])
checker = importlib.util.module_from_spec(spec)
spec.loader.exec_module(checker)
print(checker.STUB)
PY
# tag LINE — the stub with one line more, as `--tag` reads it.
tag() {
    { cat "$scratch/tag.js"; echo "$1"; } >"$scratch/more.js"
}
tag "fetch('https://www.google.com/ccm/collect', {mode: 'no-cors'});"
expect "a request to a host that no policy names is refused" 1 \
    "a content policy refused https://www.google.com/ccm/collect" --tag "$scratch/more.js"
plant _headers '/^\/glossary\/\*$/,/^$/s/connect-src /connect-src https:\/\/www.google.com /; /^\/\*$/,/^$/s/connect-src /connect-src https:\/\/www.google.com /'
expect "  and one that the policies do admit is still named" 1 \
    "/glossary/: the page reached www.google.com/ccm/collect" --tag "$scratch/more.js"
tag "throw new Error('the tag broke');"
expect "a tag that throws" 1 "the tag broke" --tag "$scratch/more.js"
tag "gtag('config', 'G-SECOND');"
expect "a tag that counts one visit twice" 1 "the tag sent 2 visits, not one" --tag "$scratch/more.js"
tag "document.cookie = '_ga=GA1.1.1.1; path=/; max-age=60; secure';"
expect "a tag that stores a cookie where it may not" 1 \
    "a cookie came back from a visitor who must get none" --tag "$scratch/more.js" --denied --loads 2
sed 's/document.cookie = /void /' "$scratch/tag.js" >"$scratch/more.js"
expect "a tag whose cookie is not kept" 1 "the cookie of the load before did not come back" --tag "$scratch/more.js" --loads 2

tag "gtag('config', 'G-4DJ9K52SWZ');"
expect "a tag that sends a visit from another host name" 1 \
    "events left a page served as preview.example" --tag "$scratch/more.js" --host preview.example

echo "a page that carries no working tag"

plant glossary/index.html '/<script async src=/d'
expect "a page that never asks for it" 1 "/glossary/: the page never asked for the tag"
plant glossary/index.html 's/gtag\/js?id=G-[A-Z0-9]*/gtag\/js?id=G-OTHER/'
expect "a page that asks for another property's" 1 "and the page asked for the tag of G-OTHER"
plant glossary/index.html '/headwater:footer end/d'
expect "a page that is not whole" 1 "/glossary/: the page the browser built has no footer"
expect "a page that is not there" 1 "/absent/: the browser never asked for the page, or no page is there" --path /absent/

# A browser sends no report for a policy that a page states itself.
plant glossary/index.html "s/<head>/<head><meta http-equiv=\"Content-Security-Policy\" content=\"img-src 'none'\">/"
expect "a policy that a page states itself and that refuses the tag" 1 \
    "/glossary/: the console says a content policy refused something"

echo "a browser that does not do its work"

printf '#!/bin/sh\nexit 7\n' >"$scratch/browser"
chmod +x "$scratch/browser"
expect "a browser that fails" 1 "the browser exited 7" --chrome "$scratch/browser"
printf '#!/bin/sh\nexec sleep 5\n' >"$scratch/browser"
expect "a browser that does not finish" 1 "the browser did not finish in 1s" --chrome "$scratch/browser" --timeout 1

echo "the assumptions this tool states rather than reporting zero over"

rm -f "$site/_headers"
expect "a directory with no \`_headers\` exits 2" 2 "no \`_headers\` in"
rm -f "$site/index.html" "$site/glossary/index.html"
expect "a directory with no page exits 2" 2 "checked nothing"
expect "an unknown argument exits 2" 2 "unknown argument" --not-a-flag
expect "no browser is a skip with a status of its own" 3 "no browser at" --chrome /no/such/browser

echo
echo "$passed passed, $failed failed"
[ "$failed" -eq 0 ]
