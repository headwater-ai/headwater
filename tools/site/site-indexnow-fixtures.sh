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
# Case 12: every run of `indexnow.py` here passes `--dry-run`, also where it
# must stop before the request, so a broken rule prints URLs and sends none.
# The case holds that a dry run names the endpoint and sends a body of exactly
# four fields.
#
# Case 18: the first deploy with dates. The live sitemap has none, so every
# page has a date on one side alone, and none of them may be sent.
#
# Case 19: an earlier file that is XML and no sitemap, such as an error page
# that answers 200. Read as "no page was served", it would send every URL.
#
# Case 34: the deploy that put `noindex` on the probe shelves (HW-DR-0200). It
# runs the text of the step in `deploy-site.yml` over planted pages, and the
# list must hold the deleted page and the changed page, and no page that is
# still served with `noindex`. So an argument that the workflow lost fails it.
#
# Cases 35 to 38: the edges of that rule. No directory named, a directory with
# no site in it, a gone page that is served and open to indexing, and a page
# that lost its `noindex`.
#
# Cases 21 to 24: a submission that fails. They call the one function that
# makes the request, and give it a stand-in for the opener, so no socket opens.
#
# # WHAT IT WRITES, AND WHAT IT SENDS
#
# Nothing inside this checkout, and nothing to any host. Every synthetic case
# runs under `mktemp -d`. Case 34 also names a proxy that no process listens
# on, so a run that lost its `--dry-run` reaches nothing.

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
# page, a pointer page, and a page that the second commit changes. The second
# commit has an author date that is not its committer date, and it adds a
# directory index and the `docs/` half of a URL that `site/` serves too.
repo="$scratch/repo"
mkdir -p "$repo/site/install" "$repo/site/both" "$repo/docs/spec" "$repo/docs/decisions" "$repo/docs/guide"
(
    cd "$repo" || exit 1
    git init -q .
    git config user.name fixtures
    git config user.email fixtures@invalid
    echo '<html></html>' >site/index.html
    echo '<html></html>' >site/install/index.html
    echo '<html></html>' >site/both/index.html
    echo '# A part' >docs/spec/part.md
    echo 'The list is built when the site is published, and this repository does not store it.' >docs/decisions/README.md
    git add .
    GIT_AUTHOR_DATE=2026-01-02T03:04:05+10:00 GIT_COMMITTER_DATE=2026-01-02T03:04:05+10:00 git commit -qm one --no-verify
    echo '# A part, changed' >docs/spec/part.md
    echo '# A guide' >docs/guide/index.md
    echo '# The other half' >docs/both.md
    git add .
    GIT_AUTHOR_DATE=2026-01-30T01:01:01+10:00 GIT_COMMITTER_DATE=2026-02-03T04:05:06+10:00 git commit -qm two --no-verify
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
absent "26 the date is the committer date and not the author date" "2026-01-30" "$scratch/out"
report "27 a directory index carries its date at the URL of the directory" 0 "$status" "https://headwater.tools/guide/ 2026-02-03T04:05:06+10:00" "$scratch/out"
report "28 a URL that both halves carry takes the date of the hand-built page" 0 "$status" "https://headwater.tools/both/ 2026-01-02T03:04:05+10:00" "$scratch/out"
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

# The directory the deploy serves. It has a home page and nothing else, so each
# URL below that left the sitemap has no page.
mkdir -p "$scratch/served"
echo '<html></html>' >"$scratch/served/index.html"

map "$scratch/before.xml" same/=2026-01-01 moved/=2026-01-01 gone/=2026-01-01 undated/ gained-a-date/
map "$scratch/after.xml" same/=2026-01-01 moved/=2026-02-02 new/ undated/ gained-a-date/=2026-02-02

python3 "$tool" --before "$scratch/before.xml" --after "$scratch/after.xml" --served "$scratch/served" --dry-run >"$scratch/out" 2>"$scratch/err"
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
absent "14 a page with no date on either side is not sent" '"https://headwater.tools/undated/"' "$scratch/out"
absent "14 a page that gained a date is not sent" '"https://headwater.tools/gained-a-date/"' "$scratch/out"

python3 "$tool" --before "$scratch/after.xml" --after "$scratch/after.xml" --served "$scratch/served" --dry-run >"$scratch/out" 2>"$scratch/err"
report "15 a deploy that changed no page sends no request" 0 $? "nothing sent, because no URL changed" "$scratch/out"
python3 "$tool" --before "$scratch/absent.xml" --after "$scratch/after.xml" --served "$scratch/served" --dry-run >"$scratch/out" 2>"$scratch/err"
report "16 no earlier sitemap sends nothing and exits 0" 0 $? "nothing sent, because a sitemap could not be read" "$scratch/out"
echo 'not a sitemap' >"$scratch/broken.xml"
python3 "$tool" --before "$scratch/broken.xml" --after "$scratch/after.xml" --served "$scratch/served" --dry-run >"$scratch/out" 2>"$scratch/err"
report "17 an earlier sitemap that does not parse sends nothing and exits 0" 0 $? "nothing sent, because a sitemap could not be read" "$scratch/out"

map "$scratch/live.xml" / install/ spec/ decisions/one/
map "$scratch/dated.xml" /=2026-01-01 install/=2026-01-02 spec/=2026-01-03 decisions/one/=2026-01-04
python3 "$tool" --before "$scratch/live.xml" --after "$scratch/dated.xml" --served "$scratch/served" --dry-run >"$scratch/out" 2>"$scratch/err"
report "18 the first deploy with dates sends no page that was already served" 0 $? "nothing sent, because no URL changed" "$scratch/out"
python3 "$tool" --before "$scratch/dated.xml" --after "$scratch/live.xml" --served "$scratch/served" --dry-run >"$scratch/out" 2>"$scratch/err"
report "18 a deploy that loses its dates sends no page either" 0 $? "nothing sent, because no URL changed" "$scratch/out"
echo '<html><body>Down for a moment</body></html>' >"$scratch/page.xml"
python3 "$tool" --before "$scratch/page.xml" --after "$scratch/after.xml" --served "$scratch/served" --dry-run >"$scratch/out" 2>"$scratch/err"
report "19 an earlier file that is XML and no sitemap sends nothing" 0 $? "nothing sent, because a sitemap could not be read" "$scratch/out"
python3 "$tool" --before "$scratch/before.xml" --after "$scratch/page.xml" --served "$scratch/served" --dry-run >"$scratch/out" 2>"$scratch/err"
report "20 a later file that is XML and no sitemap sends nothing" 0 $? "nothing sent, because a sitemap could not be read" "$scratch/out"

# A date is the same date with white space around it.
map "$scratch/spaced.xml" "same/= 2026-01-01 "
map "$scratch/plain.xml" same/=2026-01-01
python3 "$tool" --before "$scratch/spaced.xml" --after "$scratch/plain.xml" --served "$scratch/served" --dry-run >"$scratch/out" 2>"$scratch/err"
report "29 white space around a date is not a change" 0 $? "nothing sent, because no URL changed" "$scratch/out"

# The protocol answers 422 to a URL of another host.
sed 's|</urlset>|<url><loc>https://example.invalid/x/</loc></url></urlset>|' "$scratch/after.xml" >"$scratch/foreign.xml"
python3 "$tool" --before "$scratch/before.xml" --after "$scratch/foreign.xml" --served "$scratch/served" --dry-run >"$scratch/out" 2>"$scratch/err"
report "30 a new URL of this host is sent beside one of another host" 0 $? '"https://headwater.tools/new/"' "$scratch/out"
absent "30 a URL of another host is not sent" "example.invalid" "$scratch/out"

python3 - >"$scratch/many.xml" <<'PY'
print('<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">')
for number in range(10001):
    print("<url><loc>https://headwater.tools/%d/</loc></url>" % number)
print("</urlset>")
PY
python3 "$tool" --after "$scratch/many.xml" --all --dry-run >"$scratch/out" 2>"$scratch/err"
status=$?
batches=$(sed -n 's/.*would POST \([0-9]*\) URLs.*/\1/p' "$scratch/out" | paste -sd, -)
echo "batches: $batches" >"$scratch/batches"
report "31 10001 URLs go in a batch of 10000 and a batch of 1" 0 "$status" "batches: 10000,1" "$scratch/batches"

echo "a submission that fails"

# submit EXPRESSION: the line `indexnow.submit` returns when the opener is the
# Python expression, which reads `request` and `fail`. No socket opens.
submit() {
    python3 - "$root/tools/site" "$1" >"$scratch/out" 2>"$scratch/err" <<'PY'
import http.client, sys, types, urllib.error
sys.path.insert(0, sys.argv[1])
import indexnow

def fail(error):
    raise error

def opener(request, timeout):
    assert request.full_url == indexnow.ENDPOINT and request.get_method() == "POST"
    return eval(sys.argv[2])

class Answer:
    def __init__(self, status):
        self.status = status
    def __enter__(self):
        return self
    def __exit__(self, *rest):
        return False

print(indexnow.submit({"urlList": ["https://headwater.tools/a/"]}, opener=opener))
PY
}

submit 'Answer(202)'
report "21 an accepted submission says so" 0 $? "sent 1 URLs to https://api.indexnow.org/indexnow, which answered 202" "$scratch/out"
submit 'Answer(200)'
report "21 an answer of 200 is an accepted submission too" 0 $? "sent 1 URLs to https://api.indexnow.org/indexnow, which answered 200" "$scratch/out"
submit 'fail(urllib.error.HTTPError("", 429, "", None, None))'
report "22 a refused submission is one line and no error" 0 $? "1 URLs not accepted, and the deploy stands: https://api.indexnow.org/indexnow answered 429" "$scratch/out"
submit 'fail(urllib.error.URLError("no route"))'
report "23 an endpoint that is not reached is one line and no error" 0 $? "1 URLs not sent, and the deploy stands" "$scratch/out"
submit 'fail(http.client.BadStatusLine("junk"))'
report "24 an answer that is not HTTP is one line and no error" 0 $? "1 URLs not sent, and the deploy stands" "$scratch/out"

# The step itself. The deploy stays green when it fails, it never passes
# `--all`, it runs after the deploy, and no other workflow and no script that
# a preview runs names the tool. It compares the file an earlier step fetched
# with the sitemap of the deployed directory, in a job whose checkout has the
# history that dates need.
python3 - "$root" "$scratch/fetch.sh" "$scratch/submit.sh" >"$scratch/out" 2>"$scratch/err" <<'PY'
import pathlib, shlex, sys
import yaml
root = pathlib.Path(sys.argv[1])
flows = {path.name: yaml.safe_load(path.read_text(encoding="utf-8"))
         for path in sorted((root / ".github/workflows").glob("*.yml"))}
calls = [(name, steps, index)
         for name, flow in flows.items()
         for job in flow["jobs"].values()
         for steps in [job.get("steps") or []]
         for index, step in enumerate(steps) if "indexnow.py" in str(step.get("run"))]
assert [name for name, _, _ in calls] == ["deploy-site.yml"], [name for name, _, _ in calls]
_, steps, index = calls[0]
pathlib.Path(sys.argv[3]).write_text(steps[index]["run"].rstrip() + " --dry-run\n", encoding="utf-8")
assert steps[index].get("continue-on-error") is True, "a failed submission turns the deploy red"
assert "--all" not in steps[index]["run"], "the deploy sends every URL"
assert any("deploy-site.sh" in str(step.get("run")) for step in steps[:index]), "it runs before the deploy"
deploy = [i for i, step in enumerate(steps) if "deploy-site.sh" in str(step.get("run"))][0]
words = shlex.split(steps[index]["run"])
fetches = [step["run"] for step in steps[:deploy] if str(step.get("run")).startswith("curl ")]
assert len(fetches) == 1, "%d steps fetch the live sitemap before the deploy" % len(fetches)
fetch = shlex.split(fetches[0])
assert words[words.index("--before") + 1] == fetch[fetch.index("-o") + 1], "--before is not the file that was fetched"
assert words[words.index("--after") + 1] == ".headwater/site-deploy/sitemap.xml", "--after is not the deployed sitemap"
checkouts = [step for step in steps[:deploy] if str(step.get("uses")).startswith("actions/checkout@")]
assert [step["with"].get("fetch-depth") for step in checkouts] == [0], "the checkout is shallow, so no page has a date"
pathlib.Path(sys.argv[2]).write_text(fetches[0] + "\n", encoding="utf-8")
scripts = [path.name for path in sorted((root / "tools/site").glob("*.sh"))
           if path.name != "site-indexnow-fixtures.sh" and "indexnow" in path.read_text(encoding="utf-8")]
assert not scripts, scripts
print("one step of deploy-site.yml submits")
PY
report "25 only the production deploy submits, and its failure leaves the job green" 0 $? "one step of deploy-site.yml submits" "$scratch/out"

# The fetch step, run as the runner runs it, with a `curl` that fails.
mkdir -p "$scratch/bin"
printf '#!/bin/sh\nexit 22\n' >"$scratch/bin/curl"
chmod +x "$scratch/bin/curl"
if [ -s "$scratch/fetch.sh" ]; then
    PATH="$scratch/bin:$PATH" RUNNER_TEMP="$scratch" bash -e "$scratch/fetch.sh" >"$scratch/out" 2>"$scratch/err"
    status=$?
else
    status="no fetch step to run"
fi
report "32 a fetch that fails does not stop the deploy" 0 "$status" "no sitemap was read before this deploy" "$scratch/out"

echo "a page that is still served with noindex"

# sent NAME STATUS URL...: $scratch/out is a dry run whose whole list is URL...
sent() {
    _name=$1
    _status=$2
    shift 2
    _want=$(printf 'https://headwater.tools/%s\n' "$@")
    _got=$(sed 1d "$scratch/out" | python3 -c 'import json, sys; print("\n".join(json.load(sys.stdin)["urlList"]))' 2>>"$scratch/err")
    if [ "$_status" = 0 ] && grep -q 'dry run' "$scratch/out" && [ "$_got" = "$_want" ]; then
        passed=$((passed + 1))
        echo "  ok    $_name"
    else
        failed=$((failed + 1))
        echo "  FAIL  $_name"
        echo "          exit $_status, and the list was:"
        printf '%s\n' "$_got" | sed 's/^/            /'
    fi
}

# plant DIR PATH plain|noindex: one served page
plant() {
    mkdir -p "$1/$2"
    if [ "$3" = noindex ]; then
        echo '<html><head><meta name="robots" content="noindex"></head></html>' >"$1/$2/index.html"
    else
        echo '<html><head></head></html>' >"$1/$2/index.html"
    fi
}

work=$(mktemp -d "$scratch/deploy.XXXXXX") || exit 1
ln -s "$root/tools" "$work/tools"
mkdir -p "$work/runner"
site="$work/.headwater/site-deploy"
plant "$site" . plain
plant "$site" moved plain
plant "$site" probes/a noindex
plant "$site" probe-runs/b noindex
map "$work/runner/sitemap-before.xml" =2026-01-01 moved/=2026-01-01 probes/a/=2026-01-01 probe-runs/b/=2026-01-01 deleted/=2026-01-01
python3 "$sitemap" "$site" >"$work/plain.xml"
sed -e 's|<loc>https://headwater.tools/</loc>|&<lastmod>2026-01-01</lastmod>|' \
    -e 's|<loc>https://headwater.tools/moved/</loc>|&<lastmod>2026-02-02</lastmod>|' "$work/plain.xml" >"$site/sitemap.xml"
if [ -s "$scratch/submit.sh" ]; then
    (cd "$work" && https_proxy=http://127.0.0.1:9 HTTPS_PROXY=http://127.0.0.1:9 RUNNER_TEMP="$work/runner" \
        bash -e "$scratch/submit.sh") >"$scratch/out" 2>"$scratch/err"
    status=$?
else
    : >"$scratch/out"
    status="no step to run"
fi
sent "34 the deploy step tells no engine about a page that is still served with noindex" "$status" deleted/ moved/

# The same rule with no directory to read, and with an empty one. Either could
# read as "each page was deleted", which is the send that must not happen.
python3 "$tool" --before "$scratch/before.xml" --after "$scratch/after.xml" --dry-run >"$scratch/out" 2>"$scratch/err"
report "35 --before with no --served is a wrong argument" 2 $? "--before needs --served" "$scratch/err"
mkdir -p "$scratch/no-site"
python3 "$tool" --before "$scratch/before.xml" --after "$scratch/after.xml" --served "$scratch/no-site" --dry-run >"$scratch/out" 2>"$scratch/err"
report "36 a served directory with no home page sends nothing and exits 0" 0 $? "nothing sent, because $scratch/no-site holds no index.html" "$scratch/out"
absent "36 a served directory with no home page names no URL" "urlList" "$scratch/out"

open=$(mktemp -d "$scratch/open.XXXXXX") || exit 1
plant "$open" . plain
plant "$open" stays plain
# The word in the text of a page is not the robots meta.
echo '<html><head></head><body>A page about noindex.</body></html>' >"$open/stays/index.html"
map "$open/before.xml" =2026-01-01 stays/=2026-01-01
map "$open/after.xml" =2026-01-01
python3 "$tool" --before "$open/before.xml" --after "$open/after.xml" --served "$open" --dry-run >"$scratch/out" 2>"$scratch/err"
sent "37 a page that left the sitemap and is served with no noindex is sent" $? stays/

# A ruling that takes the meta away. The page is new to the sitemap.
plant "$open" probes/a plain
python3 "$sitemap" "$open" >"$open/after.xml"
map "$open/before.xml" =2026-01-01 stays/=2026-01-01
python3 "$tool" --before "$open/before.xml" --after "$open/after.xml" --served "$open" --dry-run >"$scratch/out" 2>"$scratch/err"
sent "38 a page that lost its noindex is sent as a new page" $? probes/a/

grep -E '^[^#]*sitemap\.py' "$root/tools/site/assemble-site.sh" >"$scratch/out"
report "33 the assembly asks for the dates" 0 $? ' --lastmod' "$scratch/out"

echo
echo "$passed passed, $failed failed"
[ "$failed" -eq 0 ]
