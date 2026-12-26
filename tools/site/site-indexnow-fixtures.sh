#!/bin/sh
# What holds the three things #2388 added so that a search engine learns of a
# changed page: the `<lastmod>` rule of `tools/site/sitemap.py`, the IndexNow
# key file under `site/`, and the rule by which `tools/site/indexnow.py`
# chooses the URLs it sends.
#
# The check layer (docs/spec/check-layer.md) refuses a check that ships with no failing fixture. Every refusal
# below is provoked on purpose, and so is every pass.
# `tools/site/site-noindex-fixtures.sh` is the shape.
#
# Run it from anywhere:
#     sh tools/site/site-indexnow-fixtures.sh
#
# # THE CASES THIS SUITE EXISTS FOR
#
# Case 4: a shallow clone, where every file shows the date of the one commit
# the clone holds. The sitemap must carry no `<lastmod>` there, because that
# date on every page is the false answer the rule exists to refuse.
#
# Case 12: every call of `indexnow.py` here passes `--dry-run` or stops before
# the request, and the case holds that a dry run names the endpoint and sends
# a body of exactly four fields.
#
# # WHAT IT WRITES, AND WHAT IT SENDS
#
# Nothing inside this checkout, and nothing to any host. Every synthetic case
# runs under `mktemp -d`.

set -u

root=$(cd "$(dirname "$0")/../.." && pwd)
sitemap="$root/tools/site/sitemap.py"
tool="$root/tools/site/indexnow.py"

scratch=$(mktemp -d) || exit 1
trap 'rm -rf "$scratch"' EXIT HUP INT TERM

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
            why="exit $got as expected, but the output never said: $4"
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

# absent NAME SUBSTRING FILE: the file must not carry the substring.
absent() {
    if grep -qF -- "$2" "$3"; then
        failed=$((failed + 1))
        echo "  FAIL  $1"
        echo "          the output said: $2"
    else
        passed=$((passed + 1))
        echo "  ok    $1"
    fi
}

echo "the key file"

# 1. The committed tree holds one key file, and `indexnow.py` reads it.
python3 "$tool" --after "$root/site/sitemap.xml" --all --dry-run >"$scratch/out" 2>"$scratch/err"
report "1  site/ holds one key file, and a dry run names it" 0 $? '"keyLocation": "https://headwater.tools/' "$scratch/out"

# 2. A key file with a line end is not a key file, and 3. nor are two of them.
mkdir -p "$scratch/keys-a" "$scratch/keys-b"
printf 'aaaaaaaaaaaaaaaa\n' >"$scratch/keys-a/aaaaaaaaaaaaaaaa.txt"
python3 "$tool" --after "$root/site/sitemap.xml" --all --dry-run --site "$scratch/keys-a" >"$scratch/out" 2>"$scratch/err"
report "2  a key file that ends with a line end is refused" 2 $? "holds 0 IndexNow key files" "$scratch/err"
printf 'aaaaaaaaaaaaaaaa' >"$scratch/keys-b/aaaaaaaaaaaaaaaa.txt"
printf 'bbbbbbbbbbbbbbbb' >"$scratch/keys-b/bbbbbbbbbbbbbbbb.txt"
python3 "$tool" --after "$root/site/sitemap.xml" --all --dry-run --site "$scratch/keys-b" >"$scratch/out" 2>"$scratch/err"
report "3  two key files are refused" 2 $? "holds 2 IndexNow key files" "$scratch/err"

echo "the dates of the sitemap"

# A repository of two commits with fixed dates: a hand-built page, a generated
# page, a pointer page, and a page that the second commit changes.
repo="$scratch/repo"
mkdir -p "$repo/site/install" "$repo/docs/spec" "$repo/docs/decisions"
(
    cd "$repo" || exit 1
    git init -q .
    git config user.name fixtures
    git config user.email fixtures@invalid
    echo '<html></html>' >site/index.html
    echo '<html></html>' >site/install/index.html
    echo '# A part' >docs/spec/part.md
    echo 'The list is built when the site is published, and this repository does not store it.' >docs/decisions/README.md
    git add .
    GIT_AUTHOR_DATE=2026-01-02T03:04:05+10:00 GIT_COMMITTER_DATE=2026-01-02T03:04:05+10:00 git commit -qm one --no-verify
    echo '# A part, changed' >docs/spec/part.md
    GIT_AUTHOR_DATE=2026-02-03T04:05:06+10:00 GIT_COMMITTER_DATE=2026-02-03T04:05:06+10:00 git commit -qam two --no-verify
) >/dev/null 2>&1

# dates REPO -> one `URL DATE` line for each URL that git dates
dates() {
    python3 -c 'import sys; sys.path.insert(0, sys.argv[1]); import sitemap
for url, date in sorted(sitemap.source_dates(sys.argv[2]).items()): print(url, date)' "$root/tools/site" "$1" >"$scratch/out" 2>"$scratch/err"
    echo $?
}

status=$(dates "$repo")
report "5  a generated page carries the date of the last commit to its source" 0 "$status" "https://headwater.tools/spec/part/ 2026-02-03T04:05:06+10:00" "$scratch/out"
report "6  a hand-built page carries the date of the last commit to its file" 0 "$status" "https://headwater.tools/install/ 2026-01-02T03:04:05+10:00" "$scratch/out"
absent "7  a pointer page carries no date" "https://headwater.tools/decisions/" "$scratch/out"

echo '<html><body></body></html>' >"$repo/site/install/index.html"
status=$(dates "$repo")
absent "8  a page whose source has an uncommitted change carries no date" "https://headwater.tools/install/" "$scratch/out"

git clone -q --depth 1 "file://$repo" "$scratch/shallow" >/dev/null 2>&1
status=$(dates "$scratch/shallow")
if [ "$status" = 0 ] && [ ! -s "$scratch/out" ]; then
    passed=$((passed + 1))
    echo "  ok    4  a shallow clone dates no page"
else
    failed=$((failed + 1))
    echo "  FAIL  4  a shallow clone dates no page"
fi

status=$(dates "$scratch")
if [ "$status" = 0 ] && [ ! -s "$scratch/out" ]; then
    passed=$((passed + 1))
    echo "  ok    9  a directory in no checkout dates no page"
else
    failed=$((failed + 1))
    echo "  FAIL  9  a directory in no checkout dates no page"
fi

echo "the URLs a deploy sends"

# map FILE URL[=DATE]... -> a sitemap of those URLs
map() {
    _file=$1
    shift
    {
        echo '<?xml version="1.0" encoding="UTF-8"?>'
        echo '<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">'
        for _entry in "$@"; do
            echo "  <url><loc>https://headwater.tools/${_entry%%=*}</loc>"
            case "$_entry" in *=*) echo "    <lastmod>${_entry#*=}</lastmod>" ;; esac
            echo "  </url>"
        done
        echo '</urlset>'
    } >"$_file"
}

map "$scratch/before.xml" same/=2026-01-01 moved/=2026-01-01 gone/=2026-01-01 undated/ gained-a-date/
map "$scratch/after.xml" same/=2026-01-01 moved/=2026-02-02 new/ undated/ gained-a-date/=2026-02-02

python3 "$tool" --before "$scratch/before.xml" --after "$scratch/after.xml" --dry-run >"$scratch/out" 2>"$scratch/err"
status=$?
report "10 a page whose date moved is sent" 0 "$status" '"https://headwater.tools/moved/"' "$scratch/out"
report "11 a new page and a removed page are sent" 0 "$status" '"https://headwater.tools/new/"' "$scratch/out"
report "11 a new page and a removed page are sent (the removed one)" 0 "$status" '"https://headwater.tools/gone/"' "$scratch/out"
report "12 a dry run names the endpoint and sends nothing" 0 "$status" "dry run, would POST 3 URLs to https://api.indexnow.org/indexnow" "$scratch/out"
fields=$(sed 1d "$scratch/out" | python3 -c 'import json, sys; print(",".join(sorted(json.load(sys.stdin))))')
if [ "$fields" = "host,key,keyLocation,urlList" ]; then
    passed=$((passed + 1))
    echo "  ok    12 the body holds four fields and no other"
else
    failed=$((failed + 1))
    echo "  FAIL  12 the body holds four fields and no other"
    echo "          it holds: $fields"
fi
absent "13 a page with the same date is not sent" '"https://headwater.tools/same/"' "$scratch/out"
absent "14 a page with no date on one side or both is not sent" 'dated/"' "$scratch/out"

# These three stop before the request, so they run without `--dry-run`, as
# the deploy runs them.
python3 "$tool" --before "$scratch/after.xml" --after "$scratch/after.xml" >"$scratch/out" 2>"$scratch/err"
report "15 a deploy that changed no page sends no request" 0 $? "nothing sent, because no URL changed" "$scratch/out"
python3 "$tool" --before "$scratch/absent.xml" --after "$scratch/after.xml" >"$scratch/out" 2>"$scratch/err"
report "16 no earlier sitemap sends nothing and exits 0" 0 $? "nothing sent, because a sitemap could not be read" "$scratch/out"
echo 'not a sitemap' >"$scratch/broken.xml"
python3 "$tool" --before "$scratch/broken.xml" --after "$scratch/after.xml" >"$scratch/out" 2>"$scratch/err"
report "17 an earlier sitemap that does not parse sends nothing and exits 0" 0 $? "nothing sent, because a sitemap could not be read" "$scratch/out"

echo
echo "$passed passed, $failed failed"
[ "$failed" -eq 0 ]
