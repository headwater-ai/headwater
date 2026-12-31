#!/usr/bin/env python3
"""release-index.py — write the release index of https://headwater.tools/,
hold back each changelog entry whose release is not in it, and check the live
index after a release.

The index is `releases.json`, one JSON document that lists the published
versions of the engine and of `headwater/standard`, each with its location
and its digest. `docs/interfaces/headwater-releases.md` states the format, and
this script writes format 1 and nothing the page does not state. HW-DR-0187
rules the location. The index is committed nowhere, because it is a fold of
the releases (HW-DR-0049).

WHO RUNS THIS

  `tools/site/build-site.sh` runs `generate` and then `changelog`, in each
  deploy and each preview.
  `.github/workflows/release.yml` and `.github/workflows/release-taxonomy.yml`
  run `check` after the deploy that follows a release. Nobody runs it by hand.
  `tools/site/release-index-fixtures.sh` holds every sentence below.

THE MODES

  generate <out file>
      Read the list of releases from the GitHub API and write the index.
  fold <list file> <out file>
      Write the index from a list that is already a file. It reaches no
      network. `generate` is the fetch and then this.
  changelog <index file> <page>
      Take each entry whose release is not in the index out of the page. The
      page is the served copy of the changelog, and never the file under
      `site/`.
  check [--settle SECONDS] <location> engine <version> <checksum directory>
  check [--settle SECONDS] <location> package <name> <version> <digest>
      Read the index at the location, and exit 1 unless it carries the
      version with the digests the caller states.

WHAT BECOMES AN ENTRY

  A release whose tag is `v<version>` is an engine entry. Each asset named
  `headwater-<tag>-<target>.tar.gz` or `headwater-<tag>-<target>.zip` is one
  target: `location` is the download address of the asset, and `sha256` is
  the digest in the asset's record, which GitHub computes from the bytes it
  serves. The `.sha256` assets, the Debian package and the four APT files are
  not targets.

  A release whose tag is `taxonomy/headwater-standard/v<version>` is an entry
  of the package `headwater/standard`: `location` is the download address of
  `headwater-standard-<version>.zip`, and `digest` is the value on the first
  line of the notes, `release.digest: sha256:<64 hexadecimal digits>`
  (HW-DR-0090). The notes of an engine release state the digest of the
  vendored package, and that value goes nowhere in the index.

WHAT IS SKIPPED, AND WHAT STOPS THE BUILD

  A draft, and a release whose tag is in neither namespace, is skipped with
  one line on standard error.

  A release in a namespace that cannot give a whole entry stops this script
  with exit 1, one line that names the tag and the missing thing, and no file
  written. A release that the index left out in silence is one that every
  installer stops seeing. A build that stops leaves the last good index on
  the live site, which is what `tools/site/fetch-apt.sh` does for `apt/`. A
  list with no engine release or no release of `headwater/standard`, an empty
  list, and a list that the API did not answer in full stop it the same way.
  So does a list that states one tag twice: a release that somebody creates
  or deletes between two pages moves the pages, and the same move can lose a
  release, which nothing in the list shows.

  If a release that nobody can repair ever stops the deploy, the remedy is a
  named list of tags to skip in this file, each with its reason.

WHICH CHANGELOG ENTRY IS SERVED

  An entry of the changelog page is served when its release is an engine entry
  of the index, and not before. The release pull request adds the entry, and
  its merge deploys the site before the release exists, so the entry would
  announce a version that nobody can get and link a page that answers 404
  (#2835). The deploy that follows the release serves the entry.

  An entry starts at its `<h2>v<version></h2>` heading. It ends at the next
  `<h2>`, or for the last entry at the `</div>` at the start of a line, which
  closes the body of the page. The whole version is compared. Each entry held
  back is named in one line on standard error, and every other byte of the
  page stays as it is.

  A page that `changelog` cannot read in full stops the build with exit 1 and
  one line, and the page is not written: a missing page, a page with no
  version heading, an `<h2>` heading of another form, a heading that is not a
  direct child of the element that holds the other entries, a last entry with
  no one end, and a page that would keep no entry. A heading that it passed
  over would be an entry that it let through. A cut from a heading inside a
  comment, a script, an attribute or another element would leave that thing
  open, and a browser then shows nothing below it.

THE OUTPUT IS A FUNCTION OF THE LIST

  The same releases give the same bytes, in whatever order the API lists
  them. The entries of a stream are sorted with the highest version first,
  the targets of an entry by name, and the file states no time and no commit.

THE FETCH, AND HOW LONG IT CAN RUN

  `generate` reads `GET /repos/headwater-ai/headwater/releases`, 100 to a
  page, and follows the `Link` header to each next page. It sends the token in
  `GH_TOKEN`, and without one it stops before any request: it never asks with
  no credential, because 60 requests an hour for a shared address is the
  limit that #1607 exists to leave. No consumer of the index reads the API.
  This is the one place that does, once for each deploy.

  The whole read has one deadline, `HEADWATER_RELEASES_DEADLINE` seconds from
  its start (300 by default). One try of a page takes at most
  `HEADWATER_RELEASES_MAX_TIME` seconds from its request to the last byte of
  its answer (60 by default), and never goes past the deadline. That limit is
  on the clock and not on one read of the socket: a server that sends one
  byte inside each wait would otherwise hold the build for as long as its
  body lasts. A page is tried at most four times: a transport failure, an
  answer that does not end in time, and HTTP 408, 429, 500, 502, 503 and 504
  are tried again after one second, and every other answer is final. A
  redirect is a final answer too, so the token goes to no second host. A next
  page on another scheme or host than the list stops the build for the same
  reason. The path of a next page is the server's to state: GitHub names the
  repository by number there (`/repositories/<id>/releases`) and not by the
  path that was asked. `HEADWATER_RELEASES_API` points the script at another
  server, for a test.

THE CHECK, AND HOW LONG IT CAN RUN

  `wrangler deploy` returns before the edge serves the new files, so `check`
  asks again every five seconds until the index carries the version, for at
  most `--settle` seconds (240 by default). The last time it asks can be at
  the end of that wait, so the check ends at most one
  `HEADWATER_RELEASES_MAX_TIME` after it. A digest that differs is final at
  once. It reads at most 8 MiB of the index and waits at most
  `HEADWATER_RELEASES_MAX_TIME` seconds for each answer, to its last byte,
  because the cost of a document from a location is otherwise the location's
  to set. It sends no credential.

  For the engine, the caller names a directory, and each file there named
  `headwater-v<version>-<target>.tar.gz.sha256` or `.zip.sha256` states one
  digest that the release workflow computed. The targets of the index and the
  targets of the directory must be the same set, with the same digests. So
  the index is checked against what the workflow built, and not against the
  record of GitHub that the index was written from.

Python 3 standard library only.
"""
import html.parser
import http.client
import json
import os
import re
import sys
import threading
import time
import urllib.error
import urllib.parse
import urllib.request

API = "https://api.github.com/repos/headwater-ai/headwater/releases"
PACKAGE = "headwater/standard"
PACKAGE_TAG = "taxonomy/headwater-standard/v"
RETRIED = (408, 429, 500, 502, 503, 504)
TRIES = 4
PAGES = 100
LIST_BYTES = 64 * 1024 * 1024
INDEX_BYTES = 8 * 1024 * 1024

# One to three numbers, or a SemVer 2.0.0 version in full: the versions that
# `headwater releases` reads.
IDENT = r"[0-9A-Za-z-]+(?:\.[0-9A-Za-z-]+)*"
VERSION = re.compile(r"[0-9]+(?:\.[0-9]+){0,2}|[0-9]+\.[0-9]+\.[0-9]+(?:-%s)?(?:\+%s)?" % (IDENT, IDENT))
HEX = re.compile(r"[0-9a-f]{64}")
NOTES_DIGEST = re.compile(r"release\.digest: (sha256:[0-9a-f]{64})\s*")
LOCATION = re.compile(r"https://[!-~]+")
TARGET = r"([A-Za-z0-9_][A-Za-z0-9_.]*(?:-[A-Za-z0-9_.]+)*)"

USAGE = """usage: release-index.py generate <out file>
       release-index.py fold <list file> <out file>
       release-index.py changelog <index file> <page>
       release-index.py check [--settle SECONDS] <location> engine <version> <checksum directory>
       release-index.py check [--settle SECONDS] <location> package <name> <version> <digest>
"""


class Stop(Exception):
    """A reason to write nothing and exit 1."""


def note(text):
    sys.stderr.write("release-index.py: %s\n" % text)


# ---------------------------------------------------------------- the fold


def precedence(version):
    """A sort key: the numbers first, then a release above its pre-releases,
    then the text, so two versions never compare equal."""
    core, _, build = version.partition("+")
    numbers, _, pre = core.partition("-")
    parts = [int(n) for n in numbers.split(".")]
    parts += [0] * (3 - len(parts))
    return (parts, pre == "", pre, build, version)


def sha256_of(asset):
    digest = asset.get("digest")
    if isinstance(digest, str) and digest.startswith("sha256:") and HEX.fullmatch(digest[7:]):
        return digest[7:]
    return None


def location_of(tag, asset):
    location = asset.get("browser_download_url")
    if isinstance(location, str) and LOCATION.fullmatch(location):
        return location
    raise Stop("the asset %s of the release %s has no https location" % (asset.get("name"), tag))


def engine_entry(tag, release):
    archive = re.compile(r"headwater-%s-%s\.(?:tar\.gz|zip)" % (re.escape(tag), TARGET))
    targets = {}
    for asset in release.get("assets") or []:
        name = asset.get("name")
        found = archive.fullmatch(name) if isinstance(name, str) else None
        if not found:
            continue
        target = found.group(1)
        if target in targets:
            raise Stop("the release %s has two archives for %s" % (tag, target))
        sha256 = sha256_of(asset)
        if sha256 is None:
            raise Stop("the asset %s of the release %s has no sha256 digest in its record" % (name, tag))
        targets[target] = {"location": location_of(tag, asset), "sha256": sha256}
    if not targets:
        raise Stop("the release %s has no archive named headwater-%s-<target>.tar.gz or .zip" % (tag, tag))
    return {"version": tag[1:], "targets": {name: targets[name] for name in sorted(targets)}}


def package_entry(tag, release):
    version = tag[len(PACKAGE_TAG):]
    wanted = "headwater-standard-%s.zip" % version
    assets = [a for a in release.get("assets") or [] if a.get("name") == wanted]
    if len(assets) != 1:
        raise Stop("the release %s has no asset %s" % (tag, wanted))
    notes = release.get("body")
    first = notes.split("\n", 1)[0] if isinstance(notes, str) else ""
    found = NOTES_DIGEST.fullmatch(first)
    if not found:
        raise Stop(
            "the notes of the release %s do not open with a release.digest of sha256: and 64 "
            "hexadecimal digits in lower case" % tag
        )
    return {"version": version, "location": location_of(tag, assets[0]), "digest": found.group(1)}


def fold(releases):
    """The index, as text, for a list of releases. It reads nothing else."""
    if not isinstance(releases, list):
        raise Stop("the list of releases is not a list")
    if not releases:
        raise Stop("the list of releases is empty")
    engine, package, tags = [], [], set()
    for release in releases:
        tag = release.get("tag_name") if isinstance(release, dict) else None
        if not isinstance(tag, str):
            raise Stop("the list of releases holds an entry with no tag_name")
        if tag in tags:
            raise Stop("the list of releases states the tag %s twice" % tag)
        tags.add(tag)
        if release.get("draft"):
            note("skips %s, a draft" % tag)
        elif tag.startswith(PACKAGE_TAG):
            if not VERSION.fullmatch(tag[len(PACKAGE_TAG):]):
                raise Stop("the tag %s is in the namespace of %s and %s is not a version" % (tag, PACKAGE, tag[len(PACKAGE_TAG):]))
            package.append(package_entry(tag, release))
        elif re.match(r"v[0-9]", tag):
            if not VERSION.fullmatch(tag[1:]):
                raise Stop("the tag %s is in the namespace of the engine and %s is not a version" % (tag, tag[1:]))
            engine.append(engine_entry(tag, release))
        else:
            note("skips %s, a tag of neither the engine nor %s" % (tag, PACKAGE))
    if not engine:
        raise Stop("the list of releases holds no engine release")
    if not package:
        raise Stop("the list of releases holds no release of %s" % PACKAGE)
    engine.sort(key=lambda entry: precedence(entry["version"]), reverse=True)
    package.sort(key=lambda entry: precedence(entry["version"]), reverse=True)
    index = {"format": 1, "engine": engine, "packages": {PACKAGE: package}}
    note("%d engine releases and %d releases of %s" % (len(engine), len(package), PACKAGE))
    return json.dumps(index, indent=2) + "\n"


def write(text, out):
    """The whole file or none of it."""
    partial = out + ".partial"
    with open(partial, "w", encoding="utf-8", newline="\n") as handle:
        handle.write(text)
    os.replace(partial, out)


# --------------------------------------------------------------- the fetch


class NoRedirect(urllib.request.HTTPRedirectHandler):
    def redirect_request(self, *args, **kwargs):
        return None


OPENER = urllib.request.build_opener(NoRedirect)


def number(name, default):
    try:
        return float(os.environ.get(name) or default)
    except ValueError:
        raise Stop("%s is not a number of seconds" % name)


def request_once(url, headers, timeout, limit):
    """One request, in the thread that `read_body` starts. `timeout` is the
    silence of the server that ends it. Nothing here reads the clock."""
    request = urllib.request.Request(url, headers=headers)
    try:
        answer = OPENER.open(request, timeout=timeout)
    except urllib.error.HTTPError as refused:
        refused.close()
        return refused.code, b"", None
    with answer:
        pieces, size = [], 0
        while True:
            piece = answer.read(65536)
            if not piece:
                return answer.status, b"".join(pieces), answer.headers.get("Link")
            pieces.append(piece)
            size += len(piece)
            if size > limit:
                raise Stop("%s answered with more than %d bytes" % (url, limit))


def read_body(url, headers, timeout, limit, stop_at):
    """One request. Returns (status, body, Link header). A transport failure
    raises OSError, and so does an answer whose last byte has not arrived
    `timeout` seconds after the request, or at `stop_at`.

    The timeout of a socket restarts at each read, so it bounds the silence
    of a server and not the length of its answer. The request therefore runs
    in a thread, and this function waits for the thread no longer than the
    time it was given. A thread that it leaves is a daemon: it ends when
    the server ends its answer or is silent for `timeout` seconds, and it
    never holds the exit of the script, which is at most four tries away."""
    ends_at = min(stop_at, time.monotonic() + timeout)
    result = []

    def work():
        try:
            result.append((True, request_once(url, headers, timeout, limit)))
        except BaseException as error:
            result.append((False, error))

    worker = threading.Thread(target=work, daemon=True)
    worker.start()
    worker.join(max(0.0, ends_at - time.monotonic()))
    if not result:
        raise TimeoutError("the answer did not end in time")
    ended, value = result[0]
    if not ended:
        raise value
    return value


def next_page(link):
    for part in (link or "").split(","):
        found = re.fullmatch(r'\s*<([^>]*)>\s*;.*\brel="next".*', part)
        if found:
            return found.group(1)
    return None


def origin(url):
    """The scheme and the host of a URL with its port, as written, or None
    for text that is no URL. The token goes to one origin."""
    try:
        parts = urllib.parse.urlsplit(url)
    except ValueError:
        return None
    return parts.scheme, parts.netloc


def shown(text):
    """Text from a server, for a message: printable ASCII, and no more than
    200 characters of it."""
    return "".join(c if " " <= c <= "~" else "?" for c in text[:200])


def fetch(api, token, deadline, max_time):
    """Every page of the list of releases, joined."""
    headers = {
        "Authorization": "Bearer " + token,
        "Accept": "application/vnd.github+json",
        "X-GitHub-Api-Version": "2022-11-28",
        "User-Agent": "headwater-release-index",
    }
    stop_at = time.monotonic() + deadline
    releases = []
    url = api + "?per_page=100"
    for page in range(1, PAGES + 1):
        attempt = 1
        while True:
            left = stop_at - time.monotonic()
            if left <= 0:
                raise Stop("the deadline passed before page %d of the list of releases was read" % page)
            failure = None
            try:
                status, body, link = read_body(url, headers, min(max_time, left), LIST_BYTES, stop_at)
            except (OSError, http.client.HTTPException) as error:
                failure = str(error) or type(error).__name__
            else:
                if status == 200:
                    break
                if status not in RETRIED:
                    raise Stop("page %d of the list of releases answered HTTP %d" % (page, status))
                failure = "HTTP %d" % status
            left = stop_at - time.monotonic()
            if left <= 0:
                raise Stop("the deadline passed before page %d of the list of releases was read" % page)
            if attempt == TRIES:
                raise Stop("page %d of the list of releases could not be read after %d tries (%s)" % (page, TRIES, failure))
            attempt += 1
            time.sleep(min(1.0, left))
        try:
            listed = json.loads(body.decode("utf-8"))
        except ValueError:
            raise Stop("page %d of the list of releases is not JSON" % page)
        if not isinstance(listed, list):
            raise Stop("page %d of the list of releases is not a list" % page)
        releases.extend(listed)
        url = next_page(link)
        if url is None:
            return releases
        if origin(url) != origin(api):
            raise Stop("page %d of the list of releases names a next page on another scheme or host (%s)" % (page, shown(url)))
    raise Stop("the list of releases has more than %d pages" % PAGES)


def generate(out):
    token = os.environ.get("GH_TOKEN")
    if not token:
        raise Stop("GH_TOKEN is not set, and the list of releases is never read with no credential")
    api = os.environ.get("HEADWATER_RELEASES_API") or API
    deadline = number("HEADWATER_RELEASES_DEADLINE", 300)
    max_time = number("HEADWATER_RELEASES_MAX_TIME", 60)
    write(fold(fetch(api, token, deadline, max_time)), out)


def fold_file(source, out):
    try:
        with open(source, encoding="utf-8") as handle:
            releases = json.load(handle)
    except (OSError, ValueError) as error:
        raise Stop("%s is not a list of releases (%s)" % (source, error))
    write(fold(releases), out)


# ----------------------------------------------------------- the changelog


HEADING = re.compile(r"<h2", re.IGNORECASE)
ENTRY = re.compile(r"<h2>v([^<]*)</h2>")
# To the end of the text where nothing closes it, as a browser reads it.
COMMENT = re.compile(r"<!--.*?(?:-->|\Z)", re.DOTALL)
BODY_END = re.compile(r"^</div>", re.MULTILINE)


class Outline(html.parser.HTMLParser):
    """The element that each `<h2>` of a page is a direct child of, and where
    the end tag of each element is. An element is named by the offset of its
    start tag."""

    # The elements that have no end tag.
    VOID = frozenset("area base br col embed hr img input link meta param source track wbr".split())

    def __init__(self, text):
        super().__init__()
        self.lines = [0] + [end.end() for end in re.finditer("\n", text)]
        self.open = []
        self.parents = {}
        self.ends = {}
        self.feed(text)
        self.close()

    def place(self):
        line, column = self.getpos()
        return self.lines[line - 1] + column

    def handle_starttag(self, tag, attrs):
        if tag == "h2":
            self.parents[self.place()] = self.open[-1][1] if self.open else None
        if tag not in self.VOID:
            self.open.append((tag, self.place()))

    def handle_startendtag(self, tag, attrs):
        # HTML reads `<div/>` as `<div>`. The end tag around it closes it.
        self.handle_starttag(tag, attrs)

    def handle_endtag(self, tag):
        for depth in range(len(self.open) - 1, -1, -1):
            if self.open[depth][0] == tag:
                self.ends[self.open[depth][1]] = self.place()
                del self.open[depth:]
                return


def engine_versions(source):
    try:
        with open(source, encoding="utf-8") as handle:
            return {entry["version"] for entry in json.load(handle)["engine"]}
    except (OSError, ValueError, KeyError, TypeError) as error:
        raise Stop("%s is not a release index (%s: %s)" % (source, type(error).__name__, error))


def changelog(source, page):
    released = engine_versions(source)
    try:
        # No translation of line ends, so the bytes that stay are the same.
        with open(page, encoding="utf-8", newline="") as handle:
            text = handle.read()
    except (OSError, ValueError) as error:
        raise Stop("the changelog page %s cannot be read (%s)" % (page, error))
    outline = Outline(text)
    holder = None
    comments = [comment.span() for comment in COMMENT.finditer(text)]
    entries = []
    for heading in HEADING.finditer(text):
        entry = ENTRY.match(text, heading.start())
        if not entry or not VERSION.fullmatch(entry.group(1)):
            line = text[heading.start():].splitlines()[0]
            raise Stop("%s has the heading %s, which is not <h2>v<version></h2>" % (page, shown(line)))
        if any(start < heading.start() < end for start, end in comments):
            # The cut would take one end of the comment and leave the other.
            raise Stop("%s has the heading %s inside a comment" % (page, entry.group(0)))
        if not entries:
            holder = outline.parents.get(heading.start())
        if holder is None or outline.parents.get(heading.start()) != holder:
            raise Stop("%s has the heading %s, which is not beside the other entries in one element" % (page, entry.group(0)))
        # The spaces before a heading are of its entry and not of the one above.
        start = len(text[:heading.start()].rstrip(" \t"))
        entries.append((start, heading.end(), entry.group(1)))
    if not entries:
        raise Stop("%s has no <h2>v<version></h2> heading" % page)
    ends = [end.start() for end in BODY_END.finditer(text, entries[-1][1])]
    if len(ends) != 1:
        raise Stop("%s has %d and not one </div> at the start of a line after its last entry" % (page, len(ends)))
    if outline.ends.get(holder) != ends[0]:
        raise Stop("%s has a </div> after its last entry that does not close the element of the entries" % page)
    limits = [entry[0] for entry in entries[1:]] + ends
    kept = [text[:entries[0][0]]]
    held = []
    for (start, _, version), end in zip(entries, limits):
        if version in released:
            kept.append(text[start:end])
        else:
            held.append(version)
    if len(held) == len(entries):
        raise Stop("%s would keep none of its entries, because the release index has none of their versions" % page)
    if not held:
        return
    write("".join(kept) + text[ends[0]:], page)
    for version in held:
        note("holds back the changelog entry of v%s: the release index has no engine release of that version" % version)


# --------------------------------------------------------------- the check


class Differs(Exception):
    """The index carries the version and states something else. Final."""


def once(pairs):
    seen = {}
    for name, value in pairs:
        if name in seen:
            raise ValueError("the member %s is stated twice" % name)
        seen[name] = value
    return seen


def live_index(location, max_time):
    """The index at the location, or a string that says why there is none."""
    try:
        status, body, _ = read_body(
            location, {"User-Agent": "headwater-release-index"}, max_time, INDEX_BYTES, time.monotonic() + max_time
        )
    except (OSError, http.client.HTTPException) as error:
        return "it did not answer (%s)" % (str(error) or type(error).__name__)
    if status != 200:
        return "it answered HTTP %d" % status
    try:
        index = json.loads(body.decode("utf-8"), object_pairs_hook=once)
    except ValueError as error:
        return "it is not an index (%s)" % error
    if not isinstance(index, dict) or index.get("format") != 1 or isinstance(index.get("format"), bool):
        return "it is not an index of format 1"
    return index


def entry_of(stream, version):
    if not isinstance(stream, list):
        return None
    for entry in stream:
        if isinstance(entry, dict) and entry.get("version") == version:
            return entry
    return None


def built_digests(directory, version):
    """target -> SHA-256, from the checksum files of one engine release."""
    pattern = re.compile(r"headwater-v%s-%s\.(?:tar\.gz|zip)\.sha256" % (re.escape(version), TARGET))
    built = {}
    try:
        names = sorted(os.listdir(directory))
    except OSError as error:
        raise Stop("%s cannot be listed (%s)" % (directory, error))
    for name in names:
        found = pattern.fullmatch(name)
        if not found:
            continue
        with open(os.path.join(directory, name), encoding="utf-8", errors="replace") as handle:
            words = handle.read().split()
        if not words or not HEX.fullmatch(words[0]):
            raise Stop("%s states no SHA-256 of 64 hexadecimal digits" % name)
        built[found.group(1)] = words[0]
    if not built:
        raise Stop("%s holds no headwater-v%s-<target> checksum file" % (directory, version))
    return built


def compare_engine(index, version, built):
    entry = entry_of(index.get("engine"), version)
    if entry is None:
        return "it carries no engine release %s" % version
    targets = entry.get("targets")
    targets = targets if isinstance(targets, dict) else {}
    for target in sorted(set(targets) | set(built)):
        if target not in targets:
            raise Differs("the index lists no target %s of %s, and this release built that archive" % (target, version))
        listed = targets[target].get("sha256") if isinstance(targets[target], dict) else None
        if target not in built:
            raise Differs("the index lists the target %s of %s, and this release built no such archive" % (target, version))
        if listed != built[target]:
            raise Differs(
                "the index states sha256 %s for %s of %s, and this release built %s" % (listed, target, version, built[target])
            )
    return None


def compare_package(index, name, version, digest):
    packages = index.get("packages")
    entry = entry_of(packages.get(name) if isinstance(packages, dict) else None, version)
    if entry is None:
        return "it carries no release %s of %s" % (version, name)
    if entry.get("digest") != digest:
        raise Differs(
            "the index states digest %s for %s %s, and this release states %s" % (entry.get("digest"), name, version, digest)
        )
    return None


def check(args):
    settle = 240.0
    if args[:1] == ["--settle"] and len(args) > 1:
        try:
            settle = float(args[1])
        except ValueError:
            return usage()
        args = args[2:]
    if len(args) == 4 and args[1] == "engine":
        location, version = args[0], args[2]
        built = built_digests(args[3], version)
        compare = lambda index: compare_engine(index, version, built)
        said = "the engine release %s with the %d digests this release built" % (version, len(built))
    elif len(args) == 5 and args[1] == "package":
        location, name, version, digest = args[0], args[2], args[3], args[4]
        compare = lambda index: compare_package(index, name, version, digest)
        said = "the release %s of %s with the digest this release states" % (version, name)
    else:
        return usage()
    max_time = number("HEADWATER_RELEASES_MAX_TIME", 20)
    stop_at = time.monotonic() + settle
    while True:
        index = live_index(location, max_time)
        absent = index if isinstance(index, str) else compare(index)
        if absent is None:
            print("release-index.py: %s carries %s" % (location, said))
            return 0
        left = stop_at - time.monotonic()
        if left <= 0:
            raise Stop("%s was asked for %d seconds, and %s" % (location, settle, absent))
        time.sleep(min(5.0, left))


def usage():
    sys.stderr.write(USAGE)
    return 2


def main(args):
    try:
        if len(args) == 2 and args[0] == "generate":
            generate(args[1])
        elif len(args) == 3 and args[0] == "fold":
            fold_file(args[1], args[2])
        elif len(args) == 3 and args[0] == "changelog":
            changelog(args[1], args[2])
        elif args[:1] == ["check"]:
            return check(args[1:])
        else:
            return usage()
    except Differs as differs:
        note("%s, so this check fails" % differs)
        return 1
    except Stop as stop:
        if args[0] == "check":
            note("%s, so this check fails" % stop)
        else:
            note("%s, so this build stops and the deployed site stays as it is" % stop)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
