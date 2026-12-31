#!/bin/sh
# What holds that the site publishes a release index that carries each release
# with the digest the release states, or publishes nothing (#1607).
#
# The index is `releases.json` at the root of https://headwater.tools/.
# `tools/site/release-index.py` writes it from the list of releases, and
# `tools/site/build-site.sh` then reads it with the built engine before
# `wrangler` runs. `docs/interfaces/headwater-releases.md` states the format.
#
# THE TWO CASES THE ISSUE EXISTS FOR
#
#   They run through `tools/site/deploy-site.sh`, with `wrangler` stubbed, in
#   the form of `tools/site/figures-fixtures.sh`. A local server answers the
#   list of releases in two pages.
#
#   1. A whole list: two engine releases, two releases of `headwater/standard`,
#      one draft and one release with a tag in neither namespace. The served
#      tree holds `releases.json`, `wrangler` ran once, and `headwater
#      releases` answers each version with the digest the list states. One
#      release of each stream is on the second page, so a generator that reads
#      one page fails here.
#   2. A taxonomy release whose notes state no `release.digest`. The generator
#      exits 1 and names the tag, the served tree holds no `releases.json`,
#      and `wrangler` never ran.
#
# THE ROWS AFTER THEM
#
#   Each refusal of the fold and of the fetch, the two reads of the engine in
#   `build-site.sh`, and the check that a release workflow runs against the
#   live index (`release-index.py check`).
#
#   The changelog page (#2835). A reader gets an entry only when its release is
#   in the index. The first deploy also plants a page with an entry for a draft
#   and one for a version with no release, and serves neither. A second deploy,
#   with the draft released, serves its entry. The last rows read the committed
#   `site/changelog/index.html`.
#
# What is real: `build-site.sh`, `deploy-site.sh`, `release-index.py`,
# `check-site-figures.sh`, `check-site-asset-size.sh` and the engine. What is
# a stub in the scratch tree: `npx`, `mkdocs`, `export-site-src.sh`,
# `assemble-site.sh`, `refresh-figures.sh` and `fetch-apt.sh`, and each of
# those has fixtures of its own. The planted `assemble-site.sh` copies a
# changelog page that a row wrote.
#
# Needs `python3` and a built engine of either profile. It writes only under a
# temporary directory, and its server listens on the loopback address alone.

set -u

root=$(cd "$(dirname "$0")/../.." && pwd)
engine=
for candidate in "$root/engine/target/release/headwater" "$root/engine/target/dev-release/headwater"; do
    if [ -x "$candidate" ] && { [ -z "$engine" ] || [ "$candidate" -nt "$engine" ]; }; then
        engine=$candidate
    fi
done
if [ -z "$engine" ]; then
    echo "release-index-fixtures.sh: no built engine under $root/engine/target" >&2
    echo "  build it: cargo build --profile dev-release -p headwater-cli --manifest-path engine/Cargo.toml --locked" >&2
    exit 1
fi

scratch=$(mktemp -d) || exit 1
# remove <path> - the one recursive delete of this suite. It refuses a path
# that is not the directory `mktemp -d` made above or a path below it.
remove() {
    case $scratch in
        /*/tmp.?*) ;;
        *) echo "release-index-fixtures.sh: '$scratch' is not a scratch directory of this suite, so nothing is deleted" >&2; exit 1 ;;
    esac
    case $1 in
        */../* | */..) echo "release-index-fixtures.sh: '$1' climbs, so nothing is deleted" >&2; exit 1 ;;
        "$scratch" | "$scratch"/?*) rm -rf -- "$1" ;;
        *) echo "release-index-fixtures.sh: '$1' is not below $scratch, so nothing is deleted" >&2; exit 1 ;;
    esac
}
server_pid=
cleanup() {
    [ -z "$server_pid" ] || kill "$server_pid" 2>/dev/null
    remove "$scratch"
}
trap cleanup EXIT
trap 'exit 1' HUP INT TERM
tree="$scratch/tree"
log="$scratch/wrangler.log"
api="$scratch/api"
live="$scratch/live"
requests="$scratch/requests.log"
mkdir -p "$tree/tools" "$tree/engine/target/dev-release" "$scratch/bin" "$scratch/py/mkdocs" "$api" "$live"
cp -R "$root/tools/site" "$tree/tools/site"
cp -p "$engine" "$tree/engine/target/dev-release/headwater"
generator="$tree/tools/site/release-index.py"
cp "$generator" "$scratch/release-index.real" 2>/dev/null || : > "$scratch/release-index.real"

cat > "$scratch/bin/npx" <<STUB
#!/bin/sh
printf '%s\n' "\$*" >> "$log"
STUB
chmod +x "$scratch/bin/npx"
: > "$scratch/py/mkdocs/__init__.py"
printf 'print("the planted mkdocs: nothing rendered")\n' > "$scratch/py/mkdocs/__main__.py"
printf '#!/bin/sh\necho "the planted export-site-src: nothing written"\n' > "$tree/tools/site/export-site-src.sh"
printf '#!/bin/sh\necho "the planted refresh-figures: nothing measured"\n' > "$tree/tools/site/refresh-figures.sh"
# It deletes nothing: `reset` empties the served tree before each deploy. The
# changelog page it copies is `$scratch/changelog.html`, when a row planted one.
cat > "$tree/tools/site/assemble-site.sh" <<STUB
#!/bin/sh
set -eu
mkdir -p .headwater/site-deploy/changelog
echo '<!doctype html><title>a planted page</title>' > .headwater/site-deploy/index.html
[ ! -f "$scratch/changelog.html" ] || cp "$scratch/changelog.html" .headwater/site-deploy/changelog/index.html
STUB
cat > "$tree/tools/site/fetch-apt.sh" <<'STUB'
#!/bin/sh
set -eu
mkdir -p "$1/apt/dists/stable"
echo "a planted Release" >"$1/apt/dists/stable/Release"
echo "a planted InRelease" >"$1/apt/dists/stable/InRelease"
# The real script finds the release before the newest one in the index.
if [ -f "$1/releases.json" ]; then
    echo "the planted fetch-apt: the index is there"
else
    echo "the planted fetch-apt: no index"
fi
STUB

# The server. `/api/releases` answers page N from `api/page-N.json`, with a
# `Link` header to the next page when one is planted, and only to a request
# that carries the fixture's token. The header has the form GitHub writes: it
# names the repository by number, `/repositories/1327498871/releases`, and
# not the path that was asked (read from api.github.com on 2026-12-25). The
# server answers that path as it answers `/api/releases`. `api/page-N.hang`
# makes page N accept the request and never answer. `api/page-N.drip` makes
# page N answer its headers and then one byte of its body every 0.2 seconds.
# A body that is sent so ends after 60 bytes, short of its stated length, so
# that a generator with no limit makes a red run of this suite and not a long
# one. `api/page-N.stall` makes page N answer half of its body, one byte 3.5
# seconds later, and nothing after it. `api/page-N.elsewhere` holds the
# address that the `Link` header of page N names, with `PORT` for the port of
# this server and `OTHER` for a second port that this server listens on,
# and `/other/releases` answers an empty list. A page after the first that
# names a next page names the page before it first, as GitHub does.
# `api/delay` holds a number of seconds, and each page of the list waits that
# long before it answers. `api/flaky`
# holds a number, and that many requests answer 503 first. `/api/redirect`
# answers 302 to
# `/api/releases`. `/releases.json` answers `live/releases.json`, and
# `live/drip` makes it answer one byte every 0.2 seconds. Every request is
# one line of `requests.log`.
cat > "$scratch/server.py" <<'PY'
import http.server
import os
import sys
import threading
import time
import urllib.parse

scratch = sys.argv[1]
ports = []


class Handler(http.server.BaseHTTPRequestHandler):
    def log_message(self, *args):
        pass

    def answer(self, status, body, headers=()):
        # A caller that stopped waiting has closed the connection.
        try:
            self.send_response(status)
            for name, value in headers:
                self.send_header(name, value)
            self.send_header("Content-Length", str(len(body)))
            self.end_headers()
            self.wfile.write(body)
        except OSError:
            pass

    def drip(self, body):
        self.send_response(200)
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        try:
            for at in range(min(len(body), 60)):
                self.wfile.write(body[at:at + 1])
                self.wfile.flush()
                time.sleep(0.2)
        except OSError:
            pass

    def do_GET(self):
        with open(os.path.join(scratch, "requests.log"), "a") as record:
            record.write("%s %s\n" % (self.path, self.headers.get("Authorization") or "-"))
        parts = urllib.parse.urlsplit(self.path)
        if parts.path == "/releases.json":
            if os.path.exists(os.path.join(scratch, "live", "hang")):
                time.sleep(60)
                return
            path = os.path.join(scratch, "live", "releases.json")
            if not os.path.exists(path):
                self.answer(404, b"not found\n")
                return
            with open(path, "rb") as source:
                if os.path.exists(os.path.join(scratch, "live", "drip")):
                    self.drip(source.read())
                else:
                    self.answer(200, source.read())
            return
        host = self.headers.get("Host")
        if parts.path == "/api/redirect":
            self.answer(302, b"", [("Location", "http://%s/api/releases?per_page=100" % host)])
            return
        if parts.path == "/other/releases":
            self.answer(200, b"[]")
            return
        if parts.path not in ("/api/releases", "/repositories/1327498871/releases"):
            self.answer(404, b"not found\n")
            return
        flaky = os.path.join(scratch, "api", "flaky")
        if os.path.exists(flaky):
            with open(flaky) as count:
                left = int(count.read())
            if left > 0:
                with open(flaky, "w") as count:
                    count.write(str(left - 1))
                self.answer(503, b"busy\n")
                return
        if self.headers.get("Authorization") != "Bearer fixture-token":
            self.answer(401, b'{"message": "Bad credentials"}\n')
            return
        query = urllib.parse.parse_qs(parts.query)
        page = int(query.get("page", ["1"])[0])
        delay = os.path.join(scratch, "api", "delay")
        if os.path.exists(delay):
            with open(delay) as stated:
                time.sleep(float(stated.read()))
        if os.path.exists(os.path.join(scratch, "api", "page-%d.hang" % page)):
            time.sleep(60)
            return
        path = os.path.join(scratch, "api", "page-%d.json" % page)
        if os.path.exists(os.path.join(scratch, "api", "page-%d.drip" % page)):
            path = os.path.join(scratch, "api", "page-%d.drip" % page)
        if os.path.exists(os.path.join(scratch, "api", "page-%d.stall" % page)):
            with open(os.path.join(scratch, "api", "page-%d.stall" % page), "rb") as source:
                body = source.read()
            self.send_response(200)
            self.send_header("Content-Length", str(len(body)))
            self.end_headers()
            try:
                self.wfile.write(body[: len(body) // 2])
                self.wfile.flush()
                time.sleep(3.5)
                self.wfile.write(body[len(body) // 2 : len(body) // 2 + 1])
                self.wfile.flush()
                time.sleep(60)
            except OSError:
                pass
            return
        if not os.path.exists(path):
            self.answer(404, b'{"message": "Not Found"}\n')
            return
        headers = []
        following = os.path.join(scratch, "api", "page-%d" % (page + 1))
        if os.path.exists(os.path.join(scratch, "api", "page-%d.elsewhere" % page)):
            with open(os.path.join(scratch, "api", "page-%d.elsewhere" % page)) as stated:
                elsewhere = stated.read().strip().replace("OTHER", str(ports[1])).replace("PORT", host.rsplit(":", 1)[1])
            headers.append(("Link", '<%s>; rel="next"' % elsewhere))
        elif os.path.exists(following + ".json") or os.path.exists(following + ".hang") or os.path.exists(following + ".drip") or os.path.exists(following + ".stall"):
            numbered = "<http://%s/repositories/1327498871/releases?per_page=100&page=%%d>" % host
            before = numbered % (page - 1) + '; rel="prev", ' if page > 1 else ""
            headers.append(("Link", before + numbered % (page + 1) + '; rel="next"'))
        with open(path, "rb") as source:
            if os.path.exists(os.path.join(scratch, "api", "page-%d.drip" % page)):
                self.drip(source.read())
            else:
                self.answer(200, source.read(), headers)


server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), Handler)
server.daemon_threads = True
other = http.server.ThreadingHTTPServer(("127.0.0.1", 0), Handler)
other.daemon_threads = True
ports.extend([server.server_address[1], other.server_address[1]])
threading.Thread(target=other.serve_forever, daemon=True).start()
with open(os.path.join(scratch, "port.tmp"), "w") as port:
    port.write(str(server.server_address[1]))
os.replace(os.path.join(scratch, "port.tmp"), os.path.join(scratch, "port"))
server.serve_forever()
PY

# The list of releases, in the shape `GET /repos/<owner>/<repo>/releases`
# answers. `plant <scenario>` writes it as `api/page-1.json` and
# `api/page-2.json`, and `three-pages` writes `api/page-3.json` too.
# `all.json` beside them holds the pages joined, for
# the rows that run the fold alone. Each digest is the SHA-256 of the name of
# its asset, so every one is different and a row can state it.
cat > "$scratch/plant.py" <<'PY'
import hashlib
import json
import os
import sys

api, scenario = sys.argv[1], sys.argv[2]
download = "https://github.com/headwater-ai/headwater/releases/download"


def sha(text):
    return hashlib.sha256(text.encode()).hexdigest()


def asset(tag, name):
    return {
        "name": name,
        "state": "uploaded",
        "browser_download_url": "%s/%s/%s" % (download, tag, name),
        "digest": "sha256:" + sha(name),
    }


def engine(tag, targets, draft=False):
    assets = []
    for target in targets:
        suffix = ".zip" if "windows" in target else ".tar.gz"
        name = "headwater-%s-%s%s" % (tag, target, suffix)
        assets.append(asset(tag, name))
        assets.append(asset(tag, name + ".sha256"))
    assets.append(asset(tag, "headwater_%s_amd64.deb" % tag[1:]))
    for name in ("Packages", "Release", "InRelease", "Release.gpg"):
        assets.append(asset(tag, name))
    notes = "release.digest: sha256:%s\n\nThis value is the digest of the vendored package." % sha("vendored " + tag)
    return {"tag_name": tag, "draft": draft, "prerelease": False, "body": notes, "assets": assets}


def package(version):
    tag = "taxonomy/headwater-standard/v" + version
    notes = "release.digest: sha256:%s\n\nPass this value to `headwater taxonomy vendor`." % sha("release " + version)
    return {
        "tag_name": tag,
        "draft": False,
        "prerelease": False,
        "body": notes,
        "assets": [asset(tag, "headwater-standard-%s.zip" % version)],
    }


six = [
    "x86_64-unknown-linux-gnu",
    "x86_64-unknown-linux-musl",
    "aarch64-apple-darwin",
    "aarch64-unknown-linux-musl",
    "x86_64-apple-darwin",
    "x86_64-pc-windows-msvc",
]
draft = engine("v0.19.0", [], draft=True)
other = {
    "tag_name": "nightly-2026-12-01",
    "draft": False,
    "prerelease": True,
    "body": "a nightly build",
    "assets": [asset("nightly-2026-12-01", "headwater-nightly-2026-12-01-x86_64-unknown-linux-gnu.tar.gz")],
}
first = [engine("v0.18.0", six), package("5.12.2"), draft, other]
second = [engine("v0.1.0", ["x86_64-unknown-linux-gnu"]), package("5.6.1")]
third = None

if scenario == "whole":
    pass
elif scenario == "reordered":
    first, second = list(reversed(second)), list(reversed(first))
    for release in first + second:
        release["assets"].reverse()
elif scenario == "no-notes-digest":
    second[1]["body"] = "Notes that state no digest.\n\nrelease.digest: sha256:%s" % sha("too late")
elif scenario == "malformed-notes-digest":
    second[1]["body"] = "release.digest: sha256:%s\n" % sha("release 5.6.1").upper()
elif scenario == "no-notes":
    second[1]["body"] = None
elif scenario == "no-package-zip":
    second[1]["assets"][0]["name"] = "headwater-standard-5.6.0.zip"
elif scenario == "asset-no-digest":
    del first[0]["assets"][4]["digest"]
elif scenario == "asset-null-digest":
    first[0]["assets"][4]["digest"] = None
elif scenario == "asset-malformed-digest":
    first[0]["assets"][4]["digest"] = "sha512:" + sha("x")
elif scenario == "no-archive":
    second[0]["assets"] = [a for a in second[0]["assets"] if not a["name"].endswith(".tar.gz")]
elif scenario == "two-archives-one-target":
    first[0]["assets"].append(asset("v0.18.0", "headwater-v0.18.0-x86_64-unknown-linux-gnu.zip"))
elif scenario == "location-not-https":
    first[0]["assets"][0]["browser_download_url"] = "http://github.com/headwater-ai/headwater/a.tar.gz"
elif scenario == "location-with-control":
    first[0]["assets"][0]["browser_download_url"] += "\u001b[2J"
elif scenario == "engine-version-unread":
    second[0]["tag_name"] = "v0.1.0.0"
elif scenario == "package-version-unread":
    second[1]["tag_name"] = "taxonomy/headwater-standard/vnext"
elif scenario == "tag-twice":
    second.append(package("5.12.2"))
elif scenario == "no-engine":
    first, second = [package("5.12.2"), draft, other], [package("5.6.1")]
elif scenario == "no-package":
    first, second = [engine("v0.18.0", six), draft, other], [engine("v0.1.0", ["x86_64-unknown-linux-gnu"])]
elif scenario == "empty":
    first, second = [], None
elif scenario == "not-a-list":
    first, second = {"message": "API rate limit exceeded"}, None
elif scenario == "second-page-silent":
    second = "hang"
elif scenario == "second-page-slow":
    slow = second
    second = "drip"
elif scenario == "second-page-stalls":
    slow = second
    second = "stall"
elif scenario == "pre-release":
    candidate = engine("v0.19.0-rc.1", ["x86_64-unknown-linux-gnu"])
    candidate["prerelease"] = True
    second.append(candidate)
elif scenario == "draft-released":
    draft["draft"] = False
    draft["assets"] = engine("v0.19.0", six)["assets"]
elif scenario == "three-pages":
    third = [engine("v0.0.9", ["x86_64-unknown-linux-gnu"])]
elif scenario == "crlf-notes":
    second[1]["body"] = "release.digest: sha256:%s\r\n\r\nPass this value to `headwater taxonomy vendor`.\r\n" % sha("release 5.6.1")
else:
    sys.exit("plant.py: no scenario " + scenario)

for name in os.listdir(api):
    os.remove(os.path.join(api, name))
with open(os.path.join(api, "page-1.json"), "w") as out:
    json.dump(first, out)
if second == "hang":
    open(os.path.join(api, "page-2.hang"), "w").close()
elif second in ("drip", "stall"):
    with open(os.path.join(api, "page-2." + second), "w") as out:
        json.dump(slow, out)
elif second is not None:
    with open(os.path.join(api, "page-2.json"), "w") as out:
        json.dump(second, out)
    if third is not None:
        with open(os.path.join(api, "page-3.json"), "w") as out:
            json.dump(third, out)
    with open(os.path.join(api, "all.json"), "w") as out:
        json.dump(first + second + (third or []), out)
else:
    with open(os.path.join(api, "all.json"), "w") as out:
        json.dump(first, out)
PY

python3 "$scratch/server.py" "$scratch" &
server_pid=$!
waited=0
while [ ! -f "$scratch/port" ]; do
    waited=$((waited + 1))
    if [ "$waited" -gt 100 ]; then
        echo "release-index-fixtures.sh: the local server did not start" >&2
        exit 1
    fi
    sleep 0.1
done
port=$(cat "$scratch/port")
base="http://127.0.0.1:$port"

pass=0
fail=0
judge() {
    # judge <name> <expected-status> <actual-status> <needle> <haystack>
    if [ "$2" = "$3" ] && { [ -z "$4" ] || printf '%s' "$5" | grep -qF -- "$4"; }; then
        pass=$((pass + 1))
        echo "ok   $1"
    else
        fail=$((fail + 1))
        echo "FAIL $1 (expected $2, got $3; wanted '$4')"
        printf '%s\n' "$5" | sed 's/^/     /'
    fi
}
# lacks <name> <needle> <haystack> — the haystack must not hold the needle.
lacks() {
    if printf '%s' "$3" | grep -qF -- "$2"; then
        fail=$((fail + 1))
        echo "FAIL $1 (found '$2')"
    else
        pass=$((pass + 1))
        echo "ok   $1"
    fi
}
sha() {
    printf '%s' "$1" | sha256sum | cut -d' ' -f1
}
plant() {
    python3 "$scratch/plant.py" "$api" "$1" || exit 1
}
reset() {
    remove "$tree/.headwater/site-deploy"
    : > "$log"
    : > "$requests"
}
calls() {
    wc -l < "$log" | tr -d ' '
}
asked() {
    wc -l < "$requests" | tr -d ' '
}
deploy() {
    (cd "$tree" && PATH="$scratch/bin:$PATH" PYTHONPATH="$scratch/py" GH_TOKEN=fixture-token \
        HEADWATER_RELEASES_API="$base/api/releases" HEADWATER_RELEASES_DEADLINE="${deadline:-30}" \
        sh tools/site/deploy-site.sh 2>&1)
}
generate() {
    GH_TOKEN=fixture-token HEADWATER_RELEASES_API="$base/api/releases" \
        HEADWATER_RELEASES_DEADLINE="${deadline:-30}" python3 "$generator" generate "$1" 2>&1
}
fold() {
    python3 "$generator" fold "$api/all.json" "$1" 2>&1
}
served="$tree/.headwater/site-deploy/releases.json"
served_page="$tree/.headwater/site-deploy/changelog/index.html"
# page <version>... - a changelog page with one entry for each version, in
# the form of `site/changelog/index.html`. An entry holds an indented `</div>`
# and an escaped heading, which end no entry.
page() {
    printf '<!doctype html>\n<div class="nav">\n</div>\n\n<div class="wrap">\n\n  <h1>Changelog</h1>\n\n'
    for entry in "$@"; do
        printf '  <h2>v%s</h2>\n\n  <p><a href="https://github.com/headwater-ai/headwater/releases/tag/v%s">A release</a> “of %s”.</p>\n\n' "$entry" "$entry" "$entry"
        printf '  <div>\n    <p>An <code>&lt;h2&gt;</code> of %s.</p>\n  </div>\n\n' "$entry"
    done
    printf '</div>\n\n<footer>\n  <div>\n    <p>the planted footer</p>\n  </div>\n</footer>\n'
}
# hold_back <index file> <page> - the mode alone.
hold_back() {
    python3 "$generator" changelog "$1" "$2" 2>&1
}
page 0.20.0 0.19.0 0.18.0 0.1.0 > "$scratch/changelog.html"

# 1. The whole list. The deploy serves an index, and the engine answers each
#    version with the digest the list states.
plant whole
reset
out=$(deploy); status=$?
judge 'a whole list: the deploy exits 0' 0 "$status" 'deploy-site.sh: done' "$out"
judge 'and it calls wrangler once' 1 "$(calls)" '' ''
[ -f "$served" ]; judge 'and the served tree holds releases.json' 0 $? '' ''
judge 'and the index was there before fetch-apt.sh ran, which reads it' 0 0 'the planted fetch-apt: the index is there' "$out"
judge 'and the generator read two pages' 2 "$(asked)" '' ''
judge 'and each request carried the token' 2 "$(grep -c 'Bearer fixture-token$' "$requests")" '' ''
judge 'and the draft is named as skipped' 0 0 'skips v0.19.0, a draft' "$out"
judge 'and the tag in neither namespace is named as skipped' 0 0 'skips nightly-2026-12-01' "$out"
answer=$("$engine" releases --index "$served" 2>&1); status=$?
judge 'the engine reads the engine stream' 0 "$status" '"version": "0.18.0"' "$answer"
judge 'and it answers the release of the second page' 0 0 '"version": "0.1.0"' "$answer"
for target in x86_64-unknown-linux-gnu x86_64-unknown-linux-musl aarch64-apple-darwin aarch64-unknown-linux-musl x86_64-apple-darwin; do
    judge "and v0.18.0 $target carries the digest of its asset" 0 0 \
        "\"sha256\": \"$(sha "headwater-v0.18.0-$target.tar.gz")\"" "$answer"
done
judge 'and the zip of v0.18.0 carries the digest of its asset' 0 0 \
    "\"sha256\": \"$(sha headwater-v0.18.0-x86_64-pc-windows-msvc.zip)\"" "$answer"
judge 'and v0.1.0 carries the digest of its one asset' 0 0 \
    "\"sha256\": \"$(sha headwater-v0.1.0-x86_64-unknown-linux-gnu.tar.gz)\"" "$answer"
judge 'and a location is the download address of the asset' 0 0 \
    '"location": "https://github.com/headwater-ai/headwater/releases/download/v0.1.0/headwater-v0.1.0-x86_64-unknown-linux-gnu.tar.gz"' "$answer"
judge 'and the engine stream has seven targets' 7 "$(printf '%s\n' "$answer" | grep -c '"sha256"')" '' ''
judge 'and two versions' 2 "$(printf '%s\n' "$answer" | grep -c '"version"')" '' ''
answer=$("$engine" releases headwater/standard --index "$served" 2>&1); status=$?
judge 'the engine reads the package stream' 0 "$status" '"version": "5.12.2"' "$answer"
judge 'and it answers the release of the second page' 0 0 '"version": "5.6.1"' "$answer"
judge 'and 5.12.2 carries the digest of its notes' 0 0 "\"digest\": \"sha256:$(sha 'release 5.12.2')\"" "$answer"
judge 'and 5.6.1 carries the digest of its notes' 0 0 "\"digest\": \"sha256:$(sha 'release 5.6.1')\"" "$answer"
judge 'and a location is the download address of the zip' 0 0 \
    '"location": "https://github.com/headwater-ai/headwater/releases/download/taxonomy/headwater-standard/v5.6.1/headwater-standard-5.6.1.zip"' "$answer"
judge 'and two versions' 2 "$(printf '%s\n' "$answer" | grep -c '"version"')" '' ''
index=$(cat "$served" 2>/dev/null)
lacks 'the digest in the notes of an engine release is not in the index' "$(sha 'vendored v0.18.0')" "$index"
lacks 'a .sha256 asset is not a target' "$(sha headwater-v0.18.0-x86_64-unknown-linux-gnu.tar.gz.sha256)" "$index"
lacks 'the Debian package is not a target' "$(sha headwater_0.18.0_amd64.deb)" "$index"
lacks 'the draft is not in the index' '0.19.0' "$index"
lacks 'the tag in neither namespace is not in the index' 'nightly' "$index"
cp "$served" "$scratch/whole.json" 2>/dev/null
# The changelog page of the same deploy. v0.20.0 has no release and v0.19.0 is
# a draft, which is where a version stands between the merge of its release
# pull request and its release. The page a reader gets has neither (#2835).
html=$(cat "$served_page" 2>/dev/null)
lacks 'an entry with no release is not served' '<h2>v0.20.0</h2>' "$html"
lacks 'and its release link is not served' 'releases/tag/v0.20.0' "$html"
lacks 'an entry whose release is a draft is not served' '<h2>v0.19.0</h2>' "$html"
lacks 'and its release link is not served' 'releases/tag/v0.19.0' "$html"
page 0.18.0 0.1.0 > "$scratch/expected.html"
cmp -s "$scratch/expected.html" "$served_page"; judge 'and every other byte of the page is served' 0 $? '' ''
judge 'and the build names the entry with no release' 0 0 'holds back the changelog entry of v0.20.0: ' "$out"
judge 'and the build names the entry of the draft' 0 0 'holds back the changelog entry of v0.19.0: ' "$out"
judge 'and it holds back two entries' 2 "$(printf '%s\n' "$out" | grep -c 'holds back the changelog entry')" '' ''
printf '%s\n' "$out" | awk '/holds back the changelog entry/ { held = NR } /the planted fetch-apt/ { apt = NR } END { exit !(held && apt && held < apt) }'
judge 'and it does so before fetch-apt.sh runs' 0 $? '' ''

# The deploy that follows the release: the same page, and the draft is out.
plant draft-released
reset
out=$(deploy); status=$?
judge 'the deploy after the release exits 0' 0 "$status" 'deploy-site.sh: done' "$out"
page 0.19.0 0.18.0 0.1.0 > "$scratch/expected.html"
cmp -s "$scratch/expected.html" "$served_page"; judge 'and it serves the entry of that release, whole' 0 $? '' ''

# 2. A taxonomy release whose notes state no digest on their first line. It
#    is on the second page. Nothing is served.
plant no-notes-digest
reset
out=$(deploy); status=$?
judge 'notes with no release.digest stop the deploy' 1 "$status" 'taxonomy/headwater-standard/v5.6.1' "$out"
judge 'and the line says what is missing' 1 "$status" 'do not open with a release.digest' "$out"
[ ! -e "$served" ]; judge 'and the served tree holds no releases.json' 0 $? '' ''
judge 'and wrangler is never called' 0 "$(calls)" '' ''

# 3. No token. The generator asks nothing, and never falls back to a call
#    with no credential.
plant whole
reset
out=$(cd "$tree" && PATH="$scratch/bin:$PATH" PYTHONPATH="$scratch/py" GH_TOKEN='' \
    HEADWATER_RELEASES_API="$base/api/releases" sh tools/site/deploy-site.sh 2>&1); status=$?
judge 'no GH_TOKEN stops the deploy' 1 "$status" 'GH_TOKEN' "$out"
judge 'and no request was made' 0 "$(asked)" '' ''
judge 'and wrangler is never called' 0 "$(calls)" '' ''
reset
out=$(GH_TOKEN=another-token HEADWATER_RELEASES_API="$base/api/releases" python3 "$generator" generate "$scratch/out.json" 2>&1); status=$?
judge 'a token the server refuses stops the generator' 1 "$status" 'HTTP 401' "$out"
[ ! -e "$scratch/out.json" ]; judge 'and it writes no file' 0 $? '' ''
judge 'and it asked once, because 401 is final' 1 "$(asked)" '' ''

# 4. The same list gives the same bytes, in whatever order the list comes.
plant whole
out=$(generate "$scratch/again.json"); status=$?
judge 'the generator alone exits 0' 0 "$status" '' "$out"
cmp -s "$scratch/whole.json" "$scratch/again.json"; judge 'the same list twice gives the same bytes' 0 $? '' ''
plant reordered
out=$(generate "$scratch/reordered.json"); status=$?
cmp -s "$scratch/whole.json" "$scratch/reordered.json"; judge 'the list in another order gives the same bytes' 0 $? '' "$out"
plant whole
out=$(fold "$scratch/folded.json"); status=$?
cmp -s "$scratch/whole.json" "$scratch/folded.json"; judge 'the fold of the joined pages gives the same bytes' 0 $? '' "$out"
first_version=$(grep -m1 '"version"' "$scratch/whole.json")
judge 'the highest engine version is written first' 0 0 '"0.18.0"' "$first_version"

# 4a. An engine pre-release is a release, and the index lists it. Notes whose
#     lines end in CR LF state their digest as the others do.
plant pre-release
out=$(fold "$scratch/candidate.json"); status=$?
judge 'a list with an engine pre-release folds' 0 "$status" '' "$out"
answer=$("$engine" releases --index "$scratch/candidate.json" 2>&1); status=$?
judge 'and the engine reads the pre-release from the index' 0 "$status" '"version": "0.19.0-rc.1"' "$answer"
judge 'and the pre-release carries the digest of its asset' 0 0 \
    "\"sha256\": \"$(sha headwater-v0.19.0-rc.1-x86_64-unknown-linux-gnu.tar.gz)\"" "$answer"
judge 'and the engine stream has three versions' 3 "$(printf '%s\n' "$answer" | grep -c '"version"')" '' ''
lacks 'and the fold does not name the pre-release as skipped' 'skips v0.19.0-rc.1' "$out"
plant crlf-notes
out=$(fold "$scratch/crlf.json"); status=$?
judge 'notes whose lines end in CR LF fold' 0 "$status" '' "$out"
cmp -s "$scratch/whole.json" "$scratch/crlf.json"; judge 'and they give the bytes that notes with LF give' 0 $? '' ''
answer=$("$engine" releases headwater/standard --index "$scratch/crlf.json" 2>&1); status=$?
judge 'and 5.6.1 carries the digest of its notes' 0 "$status" "\"digest\": \"sha256:$(sha 'release 5.6.1')\"" "$answer"

# 5. Each release that cannot give a whole entry stops the fold, by name, and
#    no file is written. An index that existed before stays as it was.
refuses() {
    # refuses <scenario> <needle> <second needle>
    plant "$1"
    echo "the index of the build before" > "$scratch/kept.json"
    out=$(fold "$scratch/kept.json"); status=$?
    judge "$1 stops the fold" 1 "$status" "$2" "$out"
    judge "$1: the line says what is missing" 1 "$status" "$3" "$out"
    judge "$1: the file of the build before is not touched" 0 0 'the index of the build before' "$(cat "$scratch/kept.json")"
}
refuses no-notes-digest 'taxonomy/headwater-standard/v5.6.1' 'do not open with a release.digest'
refuses malformed-notes-digest 'taxonomy/headwater-standard/v5.6.1' 'do not open with a release.digest'
refuses no-notes 'taxonomy/headwater-standard/v5.6.1' 'do not open with a release.digest'
refuses no-package-zip 'taxonomy/headwater-standard/v5.6.1' 'no asset headwater-standard-5.6.1.zip'
refuses asset-no-digest 'headwater-v0.18.0-aarch64-apple-darwin.tar.gz of the release v0.18.0' 'has no sha256 digest'
refuses asset-null-digest 'headwater-v0.18.0-aarch64-apple-darwin.tar.gz of the release v0.18.0' 'has no sha256 digest'
refuses asset-malformed-digest 'headwater-v0.18.0-aarch64-apple-darwin.tar.gz of the release v0.18.0' 'has no sha256 digest'
refuses no-archive 'v0.1.0' 'has no archive'
refuses two-archives-one-target 'v0.18.0' 'two archives for x86_64-unknown-linux-gnu'
refuses location-not-https 'v0.18.0' 'no https location'
refuses location-with-control 'v0.18.0' 'no https location'
refuses engine-version-unread 'v0.1.0.0' 'not a version'
refuses package-version-unread 'taxonomy/headwater-standard/vnext' 'not a version'
refuses tag-twice 'taxonomy/headwater-standard/v5.12.2' 'twice'
refuses no-engine 'no engine release' 'the list'
refuses no-package 'no release of headwater/standard' 'the list'
refuses empty 'the list of releases is empty' 'the list'
refuses not-a-list 'is not a list' 'the list'

# 6. A list the server does not answer in full.
plant second-page-silent
reset
start=$(date +%s)
out=$(deadline=4 generate "$scratch/silent.json"); status=$?
spent=$(( $(date +%s) - start ))
judge 'a second page that never answers stops the generator' 1 "$status" 'the deadline passed' "$out"
[ ! -e "$scratch/silent.json" ]; judge 'and it writes no file' 0 $? '' ''
[ "$spent" -le 12 ]; judge "and it stops inside the deadline (it took ${spent}s of a 4s deadline)" 0 $? '' ''
# A second page whose body arrives one byte at a time. Each byte arrives
# inside the wait of one read, so only a limit on the whole answer stops it.
plant second-page-slow
reset
start=$(date +%s)
out=$(deadline=4 generate "$scratch/slow.json"); status=$?
spent=$(( $(date +%s) - start ))
judge 'a second page whose body arrives a byte at a time stops the generator' 1 "$status" 'the deadline passed' "$out"
[ ! -e "$scratch/slow.json" ]; judge 'and it writes no file' 0 $? '' ''
[ "$spent" -le 9 ]; judge "and it stops inside the deadline (it took ${spent}s of a 4s deadline)" 0 $? '' ''
reset
start=$(date +%s)
out=$(HEADWATER_RELEASES_MAX_TIME=1 generate "$scratch/slow.json"); status=$?
spent=$(( $(date +%s) - start ))
judge 'and one try of that page ends at the time of one try' 1 "$status" 'after 4 tries (the answer did not end in time)' "$out"
judge 'and the page was asked four times' 5 "$(asked)" '' ''
[ "$spent" -le 12 ]; judge "and the four tries took ${spent}s of four tries of 1s and three waits of 1s" 0 $? '' ''
# A second page that sends half of its body, one byte 3.5 seconds later and
# nothing more. The clock is inside its time when that byte arrives, so a
# limit that is read between two reads alone waits for the socket once more,
# and ends near 7.5 seconds.
plant second-page-stalls
reset
start=$(date +%s)
out=$(deadline=4 generate "$scratch/stalled.json"); status=$?
spent=$(( $(date +%s) - start ))
judge 'a second page that stops in the middle of its body stops the generator' 1 "$status" 'the deadline passed' "$out"
[ "$spent" -le 6 ]; judge "and it stops at the deadline and not one wait of the socket later (it took ${spent}s of a 4s deadline)" 0 $? '' ''
plant empty
rm -f "$api/page-1.json"
reset
out=$(generate "$scratch/gone.json"); status=$?
judge 'a list that answers 404 stops the generator' 1 "$status" 'HTTP 404' "$out"
judge 'and 404 is asked once' 1 "$(asked)" '' ''
reset
out=$(GH_TOKEN=fixture-token HEADWATER_RELEASES_API="http://127.0.0.1:1/api/releases" HEADWATER_RELEASES_DEADLINE=30 \
    python3 "$generator" generate "$scratch/refused.json" 2>&1); status=$?
judge 'a server that refuses the connection stops the generator after four tries' 1 "$status" 'after 4 tries' "$out"

# The next page is read on the scheme and the host of the list and on no
# other. `localhost` is this server under another name, so a generator that
# went there would leave a line in the log of requests.
plant whole
echo 'http://localhost:PORT/other/releases?per_page=100&page=2' > "$api/page-1.elsewhere"
reset
out=$(generate "$scratch/elsewhere.json"); status=$?
judge 'a next page on another host stops the generator' 1 "$status" 'another scheme or host (http://localhost:' "$out"
judge 'and the token went to no second host' 1 "$(asked)" '' ''
[ ! -e "$scratch/elsewhere.json" ]; judge 'and it writes no file' 0 $? '' ''
echo 'https://127.0.0.1:PORT/api/releases?per_page=100&page=2' > "$api/page-1.elsewhere"
reset
out=$(generate "$scratch/elsewhere.json"); status=$?
judge 'a next page on another scheme stops the generator' 1 "$status" 'another scheme or host (https://127.0.0.1:' "$out"
judge 'and it asked once' 1 "$(asked)" '' ''
echo 'http://127.0.0.1:PORT/other/releases?per_page=100&page=2' > "$api/page-1.elsewhere"
reset
out=$(generate "$scratch/elsewhere.json"); status=$?
judge 'a next page at another path of the same host is read, because the path is the server'"'"'s to state' 0 "$status" '1 engine releases and 1 releases of headwater/standard' "$out"
judge 'and it asked twice' 2 "$(asked)" '' ''
printf 'http://[\033[2J/releases?page=2\n' > "$api/page-1.elsewhere"
reset
out=$(generate "$scratch/elsewhere.json"); status=$?
judge 'a next page that is no address stops the generator' 1 "$status" 'another scheme or host (http://[?[2J/releases?page=2)' "$out"
lacks 'and the line carries no control character of the server' "$(printf '\033')" "$out"
judge 'and it asked once' 1 "$(asked)" '' ''
# An address that opens with the address of the list and names another host
# after an `@`. A comparison of the first characters reads it as the same
# host, and the token would go to `other.test`.
echo 'http://127.0.0.1:PORT@other.test/p2' > "$api/page-1.elsewhere"
reset
out=$(generate "$scratch/after-at.json"); status=$?
judge 'a next page that names another host after the address of the list stops the generator' 1 "$status" 'another scheme or host (http://127.0.0.1:' "$out"
judge 'and it asked once' 1 "$(asked)" '' ''
[ ! -e "$scratch/after-at.json" ]; judge 'and it writes no file' 0 $? '' ''
# The same host on another port is another server. This one listens there
# and would answer page 2, so a generator that went there asks twice.
echo 'http://127.0.0.1:OTHER/api/releases?per_page=100&page=2' > "$api/page-1.elsewhere"
reset
out=$(generate "$scratch/other-port.json"); status=$?
judge 'a next page on another port of the same host stops the generator' 1 "$status" 'another scheme or host (http://127.0.0.1:' "$out"
judge 'and the token went to no second port' 1 "$(asked)" '' ''
[ ! -e "$scratch/other-port.json" ]; judge 'and it writes no file' 0 $? '' ''
# Three pages. The second names the page before it and then the next one, so
# a generator that reads the first part of the header alone stops at two.
plant three-pages
reset
out=$(generate "$scratch/three.json"); status=$?
judge 'a middle page that names the page before it first is followed to the next one' 0 "$status" '3 engine releases and 2 releases of headwater/standard' "$out"
judge 'and the list took three requests' 3 "$(asked)" '' ''
answer=$("$engine" releases --index "$scratch/three.json" 2>&1); status=$?
judge 'and the release of the third page is in the index' 0 "$status" '"version": "0.0.9"' "$answer"
# The deadline is one for the whole list. Each page answers after 1.5
# seconds, which is inside the time of one try, and the third would end at
# 4.5 seconds of a deadline of 4.
echo 1.5 > "$api/delay"
reset
out=$(deadline=4 generate "$scratch/late.json"); status=$?
judge 'three pages that each answer in time and together pass the deadline stop the generator' 1 "$status" 'the deadline passed' "$out"
[ ! -e "$scratch/late.json" ]; judge 'and it writes no file' 0 $? '' ''
reset
out=$(generate "$scratch/late.json"); status=$?
judge 'and the same three slow pages are read inside a deadline of 30 seconds' 0 "$status" '3 engine releases' "$out"
plant whole
reset
out=$(GH_TOKEN=fixture-token HEADWATER_RELEASES_API="$base/api/redirect" python3 "$generator" generate "$scratch/redirected.json" 2>&1); status=$?
judge 'a redirect is a final answer' 1 "$status" 'HTTP 302' "$out"
judge 'and the generator did not follow it' 1 "$(asked)" '' ''
plant whole
echo 2 > "$api/flaky"
reset
out=$(generate "$scratch/flaky.json"); status=$?
judge 'a page that answers 503 twice is read on the third try' 0 "$status" '' "$out"
judge 'and the list took four requests' 4 "$(asked)" '' ''
cmp -s "$scratch/whole.json" "$scratch/flaky.json"; judge 'and the index is the same bytes' 0 $? '' ''

# 7. The two reads of the engine in build-site.sh. A planted generator writes
#    an index that the engine refuses in one stream, and a third one writes
#    nothing and exits 0.
bad_index() {
    cat > "$generator" <<STUB
import sys
print("the planted generator: " + sys.argv[1])
open(sys.argv[2], "w").write('''$1''')
STUB
}
whole_engine='"engine": [{"version": "0.18.0", "targets": {"t": {"location": "https://example.org/a", "sha256": "'$(sha a)'"}}}]'
whole_package='"packages": {"headwater/standard": [{"version": "5.6.1", "location": "https://example.org/b", "digest": "sha256:'$(sha b)'"}]}'
bad_index "{\"format\": 1, \"engine\": [{\"version\": \"0.18.0\", \"targets\": {\"t\": {\"location\": \"https://example.org/a\"}}}], $whole_package}"
reset
out=$(deploy); status=$?
judge 'an index whose engine stream the engine refuses stops the deploy' 1 "$status" 'sha256' "$out"
lacks 'and fetch-apt.sh never reads an index that the engine refused' 'the planted fetch-apt' "$out"
lacks 'and the changelog page is never read against it' 'the planted generator: changelog' "$out"
judge 'and wrangler is never called' 0 "$(calls)" '' ''
[ ! -e "$served" ]; judge 'and the refused index is not left in the served tree' 0 $? '' ''
bad_index "{\"format\": 1, $whole_engine, \"packages\": {\"headwater/standard\": [{\"version\": \"5.6.1\", \"location\": \"https://example.org/b\"}]}}"
reset
out=$(deploy); status=$?
judge 'an index whose package stream the engine refuses stops the deploy' 1 "$status" 'digest' "$out"
judge 'and wrangler is never called' 0 "$(calls)" '' ''
[ ! -e "$served" ]; judge 'and the refused index is not left in the served tree' 0 $? '' ''
bad_index "{\"format\": 1, $whole_engine, $whole_package}"
reset
out=$(deploy); status=$?
judge 'the same planted index, whole, deploys' 0 "$status" 'deploy-site.sh: done' "$out"
judge 'and the changelog page is read against it' 0 0 'the planted generator: changelog' "$out"
printf 'print("the planted generator: nothing written")\n' > "$generator"
reset
out=$(deploy); status=$?
judge 'a served tree with no releases.json stops the deploy' 1 "$status" 'has no releases.json' "$out"
judge 'and wrangler is never called' 0 "$(calls)" '' ''
cp "$scratch/release-index.real" "$generator"

# 8. The changelog page. A page the mode cannot read in full stops the deploy,
#    because a heading it cannot read is an entry that it would let through.
plant whole
page 0.18.0 0.1.0 | sed 's|<h2>v0.18.0</h2>|<h2 id="x">v0.20.0</h2>|' > "$scratch/changelog.html"
reset
out=$(deploy); status=$?
judge 'a heading of another form stops the deploy' 1 "$status" '<h2 id="x">v0.20.0</h2>' "$out"
judge 'and wrangler is never called' 0 "$(calls)" '' ''
cmp -s "$scratch/changelog.html" "$served_page"; judge 'and the page is not written' 0 $? '' ''
rm "$scratch/changelog.html"
reset
out=$(deploy); status=$?
judge 'a served tree with no changelog page stops the deploy' 1 "$status" 'changelog/index.html' "$out"
judge 'and wrangler is never called' 0 "$(calls)" '' ''

# stops <name> <needle> - the mode refuses `edge.html` and leaves its bytes.
edge="$scratch/edge.html"
stops() {
    cp "$edge" "$scratch/edge.before"
    out=$(hold_back "$scratch/whole.json" "$edge"); status=$?
    judge "$1" 1 "$status" "$2" "$out"
    judge 'and it says so in one line' 1 "$(printf '%s\n' "$out" | wc -l | tr -d ' ')" 'so this build stops' "$out"
    cmp -s "$scratch/edge.before" "$edge"; judge 'and the page is not written' 0 $? '' ''
}
page 0.20.0 0.18.0 | sed 's|<h2>v0.20.0</h2>|<H2>v0.20.0</H2>|' > "$edge"
stops 'a heading in capitals stops the build' '<H2>v0.20.0</H2>'
page 0.20.0 0.18.0 | sed 's|<h2>v0.20.0</h2>|<h2>v0.20.0 (soon)</h2>|' > "$edge"
stops 'a heading with more than the version stops the build' '<h2>v0.20.0 (soon)</h2>'
page 0.20.0 0.18.0 | sed 's|<h2>v0.20.0</h2>|<h2>0.20.0</h2>|' > "$edge"
stops 'a heading with no v stops the build' '<h2>0.20.0</h2>'
page 0.20.0 0.18.0 | sed 's|<h2>v0.20.0</h2>|<h2>vnext</h2>|' > "$edge"
stops 'a heading whose version is no version stops the build' '<h2>vnext</h2>'
page > "$edge"
stops 'a page with no entry stops the build' 'no <h2>v<version></h2> heading'
page 0.20.0 0.19.0 > "$edge"
stops 'a page that would keep no entry stops the build' 'none of its entries'
page 0.18.0 0.20.0 | sed 's|^</div>$|  </div>|' > "$edge"
stops 'a page whose last entry has no end stops the build' 'one </div> at the start of a line'
page 0.18.0 0.20.0 | sed 's|^  </div>$|</div>|' > "$edge"
stops 'a page whose last entry could end in two places stops the build' 'one </div> at the start of a line'
# A cut from a heading inside a comment would take the end of the comment and
# leave its start, and a browser then shows nothing below it.
page 0.20.0 0.18.0 | sed 's|^  <h2>v0.20.0</h2>$|  <!-- <h2>v0.20.0</h2> -->|' > "$edge"
stops 'a heading inside a comment stops the build' 'inside a comment'
page 0.20.0 0.18.0 | sed 's|^  <h2>v0.20.0</h2>$|  <!-- a draft\n&\n  -->|' > "$edge"
stops 'a heading inside a comment of three lines stops the build' 'inside a comment'
page 0.18.0 0.1.0 | sed 's|^  <h2>v0.1.0</h2>$|  <!-- a draft\n&|' > "$edge"
stops 'a released heading inside a comment with no end stops the build' 'inside a comment'
page 0.20.0 0.18.0 | sed 's|^  <h2>v0.20.0</h2>$|  <!-- a note -->\n  <!-- <h2>v0.20.0</h2> -->|' > "$edge"
stops 'a heading inside the second comment of a page stops the build' 'inside a comment'
# The same for a heading that a browser reads as text, or that stands in an
# element the other entries do not stand in. No list of elements decides it.
page 0.20.0 0.18.0 | sed 's|^  <h2>v0.20.0</h2>$|  <script>var sample = "<h2>v0.20.0</h2>";</script>|' > "$edge"
stops 'a heading inside a script stops the build' 'not beside the other entries'
page 0.18.0 0.20.0 | sed 's|^  <h2>v0.20.0</h2>$|  <template><h2>v0.20.0</h2></template>|' > "$edge"
stops 'a heading inside a template stops the build' 'not beside the other entries'
page 0.18.0 0.20.0 | sed 's|^  <h2>v0.20.0</h2>$|  <textarea><h2>v0.20.0</h2></textarea>|' > "$edge"
stops 'a heading inside a textarea stops the build' 'not beside the other entries'
page 0.18.0 0.20.0 | sed 's|^  <h2>v0.20.0</h2>$|  <p title="<h2>v0.20.0</h2>">A title.</p>|' > "$edge"
stops 'a heading inside an attribute stops the build' 'not beside the other entries'
# HTML reads `<div/>` as `<div>`, so what follows it stands inside it.
page 0.18.0 0.20.0 | sed 's|^  <h2>v0.20.0</h2>$|  <div class="x"/>\n&|' > "$edge"
stops 'a heading after a <div/> stops the build' 'not beside the other entries'
page 0.18.0 0.20.0 | sed 's|^  <h1>|  <section>\n&|; s|^</div>$|  </section>\n&|' > "$edge"
awk '/<div class="nav">/ { getline; next } { print }' "$edge" > "$edge.new" && mv "$edge.new" "$edge"
stops 'a last entry that ends in another element than it stands in stops the build' 'does not close the element'
page 0.18.0 > "$edge"
echo 'not JSON' > "$scratch/no-index.json"
out=$(hold_back "$scratch/no-index.json" "$edge"); status=$?
judge 'a file that is no index stops the build' 1 "$status" 'not a release index' "$out"

# The comparison is on the whole version. The index has 0.18.0 and 0.1.0.
page 0.18.01 0.18 10.18.0 0.18.0-rc.1 0.18.0 0.1.00 0.1.0 > "$edge"
out=$(hold_back "$scratch/whole.json" "$edge"); status=$?
page 0.18.0 0.1.0 > "$scratch/expected.html"
judge 'a version that is a part of a released one, or holds one, is not that version' 0 "$status" 'v0.18.0-rc.1: ' "$out"
cmp -s "$scratch/expected.html" "$edge"; judge 'and the released two alone stay' 0 $? '' ''
# The versions of the package are not versions of the engine. The index has
# 5.6.1 of `headwater/standard`.
page 5.6.1 0.18.0 0.1.0 > "$edge"
out=$(hold_back "$scratch/whole.json" "$edge"); status=$?
judge 'an entry at a version of the package alone is held back' 0 "$status" 'v5.6.1: ' "$out"
cmp -s "$scratch/expected.html" "$edge"; judge 'and that entry alone goes' 0 $? '' ''
# A comment beside a heading, and a `</div>` at the start of a line in an
# entry that is not the last, are parts of an entry like any other.
page 0.20.0 0.18.0 0.1.0 | awk '{ print } /^  <h2>v0.18.0/ { print "<!-- a note -->\n<div>\n</div>\n<br><img src=\"a\">" }' > "$edge"
awk '{ print } /^  <h2>v0.18.0/ { print "<!-- a note -->\n<div>\n</div>\n<br><img src=\"a\">" }' "$scratch/expected.html" > "$scratch/expected-inner.html"
out=$(hold_back "$scratch/whole.json" "$edge"); status=$?
judge 'an entry with a comment, a </div> at the start of a line and a <br> is read' 0 "$status" 'v0.20.0: ' "$out"
cmp -s "$scratch/expected-inner.html" "$edge"; judge 'and it stays whole' 0 $? '' ''
# The last entry ends at the `</div>` that closes the body of the page.
page 0.18.0 0.1.0 0.0.1 > "$edge"
out=$(hold_back "$scratch/whole.json" "$edge"); status=$?
judge 'the last entry of the page is held back' 0 "$status" 'v0.0.1: ' "$out"
cmp -s "$scratch/expected.html" "$edge"; judge 'and the end of the body and the footer stay' 0 $? '' ''
out=$(hold_back "$scratch/whole.json" "$edge"); status=$?
judge 'a page whose entries all have a release passes' 0 "$status" '' "$out"
lacks 'and nothing is named as held back' 'holds back' "$out"
cmp -s "$scratch/expected.html" "$edge"; judge 'and its bytes do not change' 0 $? '' ''

# A page with CRLF line ends keeps them.
page 0.20.0 0.18.0 0.1.0 | sed 's/$/\r/' > "$edge"
sed 's/$/\r/' "$scratch/expected.html" > "$scratch/expected-crlf.html"
out=$(hold_back "$scratch/whole.json" "$edge"); status=$?
judge 'a page with CRLF line ends is read' 0 "$status" 'v0.20.0: ' "$out"
cmp -s "$scratch/expected-crlf.html" "$edge"; judge 'and the line ends of what stays do not change' 0 $? '' ''

# The committed page. A heading that the mode cannot read fails here, in the
# pull request that adds it, and not in the deploy of `main`.
committed="$root/site/changelog/index.html"
listed="$scratch/listed.txt"
sed -n 's|^  <h2>v\(.*\)</h2>$|\1|p' "$committed" > "$listed"
[ "$(wc -l < "$listed")" -ge 2 ]; judge 'the committed page has two entries or more' 0 $? '' ''
# index_of < <versions, one to a line> - an index with those engine versions.
index_of() {
    python3 -c 'import json, sys; json.dump({"format": 1, "engine": [{"version": v} for v in sys.stdin.read().split()]}, sys.stdout)'
}
index_of < "$listed" > "$scratch/all-out.json"
cp "$committed" "$edge"
out=$(hold_back "$scratch/all-out.json" "$edge"); status=$?
judge 'the committed page, with each release out, passes' 0 "$status" '' "$out"
cmp -s "$committed" "$edge"; judge 'and its bytes do not change' 0 $? '' ''
sed 1d "$listed" | index_of > "$scratch/top-not-out.json"
out=$(hold_back "$scratch/top-not-out.json" "$edge"); status=$?
judge 'the committed page, with its newest release not out, holds back that entry' 0 "$status" "entry of v$(sed -n 1p "$listed"): " "$out"
awk '/^  <h2>/ { heading++ } heading != 1' "$committed" > "$scratch/expected.html"
cmp -s "$scratch/expected.html" "$edge"; judge 'and that entry alone goes' 0 $? '' ''

# 9. The check a release workflow runs against the live index.
sums="$scratch/sums"
mkdir -p "$sums"
for target in x86_64-unknown-linux-gnu x86_64-unknown-linux-musl aarch64-apple-darwin aarch64-unknown-linux-musl x86_64-apple-darwin; do
    name="headwater-v0.18.0-$target.tar.gz"
    echo "$(sha "$name")  $name" > "$sums/$name.sha256"
done
name=headwater-v0.18.0-x86_64-pc-windows-msvc.zip
echo "$(sha "$name")  $name" > "$sums/$name.sha256"
echo "not a checksum of an archive" > "$sums/headwater_0.18.0_amd64.deb"
# check [--settle N] ... — every row states how long it waits, and one second
# is the wait of a row that states none. The 240 seconds of the script itself
# would hold a red run of this suite for four minutes at each row.
check() {
    if [ "$1" = --settle ]; then
        python3 "$generator" check "$@" 2>&1
    else
        python3 "$generator" check --settle 1 "$@" 2>&1
    fi
}
location="$base/releases.json"
cp "$scratch/whole.json" "$live/releases.json"
out=$(check "$location" engine 0.18.0 "$sums"); status=$?
judge 'the live index carries the six digests this run built' 0 "$status" 'with the 6 digests' "$out"
out=$(check "$location" package headwater/standard 5.12.2 "sha256:$(sha 'release 5.12.2')"); status=$?
judge 'the live index carries the digest that publish printed' 0 "$status" '5.12.2' "$out"

mkdir -p "$scratch/later"
name=headwater-v0.20.0-x86_64-unknown-linux-gnu.tar.gz
echo "$(sha "$name")  $name" > "$scratch/later/$name.sha256"
out=$(check --settle 2 "$location" engine 0.20.0 "$scratch/later"); status=$?
judge 'an engine version the index lacks fails the check' 1 "$status" 'no engine release 0.20.0' "$out"
out=$(check --settle 2 "$location" package headwater/standard 5.13.0 "sha256:$(sha x)"); status=$?
judge 'a package version the index lacks fails the check' 1 "$status" 'no release 5.13.0 of headwater/standard' "$out"
out=$(check --settle 2 "$location" package headwater/other 5.12.2 "sha256:$(sha 'release 5.12.2')"); status=$?
judge 'a package the index lacks fails the check' 1 "$status" 'no release 5.12.2 of headwater/other' "$out"
out=$(check "$location" package headwater/standard 5.12.2 "sha256:$(sha 'another digest')"); status=$?
judge 'a package digest that differs fails the check' 1 "$status" 'and this release states' "$out"
# The index lists 15.12.2 and not 5.12.2, with the digest that the caller
# states. A version is the whole of its text.
sed 's/"version": "5\.12\.2"/"version": "15.12.2"/' "$scratch/whole.json" > "$live/releases.json"
judge 'the planted index lists 15.12.2 once' 1 "$(grep -c '"version": "15.12.2"' "$live/releases.json")" '' ''
judge 'and it lists no 5.12.2' 0 "$(grep -c '"version": "5.12.2"' "$live/releases.json")" '' ''
out=$(check --settle 2 "$location" package headwater/standard 5.12.2 "sha256:$(sha 'release 5.12.2')"); status=$?
judge 'a version that is a part of a listed version is not that version' 1 "$status" 'no release 5.12.2 of headwater/standard' "$out"
out=$(check "$location" package headwater/standard 15.12.2 "sha256:$(sha 'release 5.12.2')"); status=$?
judge 'and the version that the index lists passes the check' 0 "$status" '15.12.2' "$out"
cp "$scratch/whole.json" "$live/releases.json"

name=headwater-v0.18.0-aarch64-apple-darwin.tar.gz
echo "$(sha 'another archive')  $name" > "$sums/$name.sha256"
out=$(check "$location" engine 0.18.0 "$sums"); status=$?
judge 'one digest that differs fails the check' 1 "$status" 'aarch64-apple-darwin' "$out"
judge 'and the line states both digests' 1 "$status" "$(sha 'another archive')" "$out"
# A digest that is the digest of the index but for its last character.
near=$(sha "$name")
case $near in
    *0) near="${near%?}1" ;;
    *) near="${near%?}0" ;;
esac
echo "$near  $name" > "$sums/$name.sha256"
out=$(check "$location" engine 0.18.0 "$sums"); status=$?
judge 'a digest that differs in its last character alone fails the check' 1 "$status" "this release built $near" "$out"
echo "$(sha "$name")  $name" > "$sums/$name.sha256"
mv "$sums/$name.sha256" "$scratch/held.sha256"
out=$(check "$location" engine 0.18.0 "$sums"); status=$?
judge 'a target of the index that this run did not build fails the check' 1 "$status" 'aarch64-apple-darwin' "$out"
mv "$scratch/held.sha256" "$sums/$name.sha256"
name=headwater-v0.18.0-riscv64gc-unknown-linux-gnu.tar.gz
echo "$(sha "$name")  $name" > "$sums/$name.sha256"
out=$(check "$location" engine 0.18.0 "$sums"); status=$?
judge 'an archive of this run that the index lacks fails the check' 1 "$status" 'riscv64gc-unknown-linux-gnu' "$out"
rm "$sums/$name.sha256"
mkdir -p "$scratch/nosums"
out=$(check "$location" engine 0.18.0 "$scratch/nosums"); status=$?
judge 'a directory with no checksum file fails the check' 1 "$status" 'holds no headwater-v0.18.0-' "$out"
: > "$sums/headwater-v0.18.0-x86_64-apple-darwin.tar.gz.sha256"
out=$(check "$location" engine 0.18.0 "$sums"); status=$?
judge 'an empty checksum file fails the check' 1 "$status" 'states no SHA-256' "$out"
name=headwater-v0.18.0-x86_64-apple-darwin.tar.gz
echo "$(sha "$name")  $name" > "$sums/$name.sha256"

rm "$live/releases.json"
start=$(date +%s)
out=$(check --settle 3 "$location" engine 0.18.0 "$sums"); status=$?
spent=$(( $(date +%s) - start ))
judge 'an index that never arrives fails the check' 1 "$status" 'HTTP 404' "$out"
[ "$spent" -ge 3 ] && [ "$spent" -le 10 ]; judge "and the check waited as long as it was told and no longer (${spent}s of 3s)" 0 $? '' ''
: > "$live/hang"
start=$(date +%s)
out=$(HEADWATER_RELEASES_MAX_TIME=2 check --settle 3 "$location" engine 0.18.0 "$sums"); status=$?
spent=$(( $(date +%s) - start ))
judge 'a location that never answers fails the check' 1 "$status" 'did not answer' "$out"
[ "$spent" -le 10 ]; judge "and the check stops inside its bound (${spent}s)" 0 $? '' ''
rm "$live/hang"
cp "$scratch/whole.json" "$live/releases.json"
: > "$live/drip"
start=$(date +%s)
out=$(HEADWATER_RELEASES_MAX_TIME=2 check --settle 3 "$location" engine 0.18.0 "$sums"); status=$?
spent=$(( $(date +%s) - start ))
judge 'an index whose body arrives a byte at a time fails the check' 1 "$status" 'did not answer (the answer did not end in time)' "$out"
[ "$spent" -le 10 ]; judge "and the check stops inside its bound (${spent}s)" 0 $? '' ''
rm -f "$live/drip" "$live/releases.json"
(sleep 3; cp "$scratch/whole.json" "$live/releases.json.tmp"; mv "$live/releases.json.tmp" "$live/releases.json") &
out=$(check --settle 30 "$location" engine 0.18.0 "$sums"); status=$?
wait $!
judge 'an index that arrives inside the wait passes the check' 0 "$status" 'with the 6 digests' "$out"
python3 -c 'import sys; sys.stdout.write("{\"format\": 1, \"pad\": \"" + "x" * (9 * 1024 * 1024) + "\"}")' > "$live/releases.json"
out=$(check "$location" engine 0.18.0 "$sums"); status=$?
judge 'an index past the size bound fails the check' 1 "$status" 'more than' "$out"
printf '{"format": 1, "engine": [], "engine": []}' > "$live/releases.json"
out=$(check --settle 1 "$location" engine 0.18.0 "$sums"); status=$?
judge 'an index that states a member twice fails the check' 1 "$status" 'the member engine is stated twice' "$out"
printf '{"format": 2, "engine": []}' > "$live/releases.json"
out=$(check --settle 1 "$location" engine 0.18.0 "$sums"); status=$?
judge 'an index of another format fails the check' 1 "$status" 'not an index of format 1' "$out"
out=$(check "$location" engine); status=$?
judge 'a check with too few arguments prints the usage' 2 "$status" 'usage' "$out"
out=$(python3 "$generator" 2>&1); status=$?
judge 'no mode prints the usage' 2 "$status" 'usage' "$out"

echo
echo "$pass passed, $fail failed"
[ "$fail" -eq 0 ]
