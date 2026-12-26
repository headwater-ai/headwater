"""indexnow.py — tell the IndexNow search engines which pages a deploy changed.

WHAT INDEXNOW IS, AND WHO READS IT (#2388)

  IndexNow is a protocol by which a site names the URLs it added, changed or
  removed, so that a search engine fetches those and does not wait to find
  them. Bing, Yandex, Seznam and Naver read it, and a URL sent to one of them
  reaches the others. Google does not read it. Google reads the sitemap, which
  was submitted in Search Console on 6 September 2026.
  https://www.indexnow.org/documentation is the protocol, read on 2026-12-26,
  and each rule below is from that page.
  HW-DR-0197 is the record that governs this file, and HW-DR-0200 narrows
  which URLs it sends.

THE KEY, AND WHY IT IS COMMITTED

  The protocol proves that a submission comes from the site with a key file:
  a text file at the root of the host, named `<key>.txt`, that holds the key
  and nothing else. The key is 8 to 128 characters of letters, digits and
  dashes. It is public by design, because every reader can fetch the file, so
  it is a committed file under `site/` and not a repository secret. This
  script reads the key from that file and holds no second copy. To change the
  key, replace the file.

WHICH URLS IT SENDS

  It compares two sitemaps: the one the site served before the deploy, and
  the one the deploy serves. `tools/site/sitemap.py` writes a `<lastmod>` from
  the last commit to the source of each page, so the comparison needs no
  record of which commit was deployed before. A URL is sent when:

    - the new sitemap lists it and the old one did not
    - both list it with a `<lastmod>`, and the two dates differ
    - the old sitemap listed it, the new one does not, and the deploy serves
      no page there that carries `noindex`, so an engine drops it

  The exception in the last line is HW-DR-0200. A page that is still served
  and carries the robots `noindex` meta left the sitemap because it asks not
  to be listed. It is not gone, so no engine is told. `--served` names the
  directory the deploy serves, and this reads the page there and no list of
  paths. A `noindex` page that is deleted later is not sent either, because
  the old sitemap did not list it.

  A URL with no `<lastmod>` on either side is not sent, because nothing says
  that it changed. So the first deploy after the dates appear sends new and
  removed pages only. A file with no URL in it is not a sitemap, so an error
  page that answered 200 is refused and nothing is sent. For the same reason a
  `--served` directory with no `index.html` at its root sends nothing. Each
  page would read as deleted. `--all` sends every URL of the new sitemap,
  once, for an owner who wants to start the engines off.

WHAT IT SENDS, AND WHAT IT NEVER DOES

  One POST for each 10,000 URLs, which is the limit of the protocol, with a
  JSON body of four fields: `host`, `key`, `keyLocation` and `urlList`.
  Nothing else leaves the machine. The protocol asks a site not to submit too
  often and answers 429 to one that does, so a deploy that changed no page
  sends no request.

  A submission that fails prints one line and exits 0. The site is already
  deployed when this runs, and an engine that was not told finds the change
  from the sitemap later.

USAGE

  python3 tools/site/indexnow.py --before OLD.xml --after NEW.xml --served DIR
  python3 tools/site/indexnow.py --before OLD.xml --after NEW.xml --served DIR --dry-run
  python3 tools/site/indexnow.py --after NEW.xml --all --dry-run

  `--dry-run` prints the endpoint and the body, and sends nothing. Exit 2 is
  a wrong argument or a key file that is not exactly one valid file. A
  `--before` with no `--served` is a wrong argument, so that a caller who
  forgot it sends nothing.
"""

import argparse
import http.client
import json
import pathlib
import re
import sys
import urllib.error
import urllib.request
import xml.etree.ElementTree as ET

HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
from sitemap import noindexed  # noqa: E402

HOST = "headwater.tools"
ENDPOINT = "https://api.indexnow.org/indexnow"
LIMIT = 10000
KEY = re.compile(r"[A-Za-z0-9-]{8,128}")
NS = "{http://www.sitemaps.org/schemas/sitemap/0.9}"

ROOT = HERE.parent.parent


def key_of(site):
    """The key of the one key file directly under `site`.

    A key file is a `.txt` file whose name without the suffix is a valid key
    and whose whole content is that key. `llms.txt` and `robots.txt` fail the
    second half, so no list of names is kept here.
    """
    found = []
    for path in sorted(pathlib.Path(site).glob("*.txt")):
        if KEY.fullmatch(path.stem) and path.read_text(encoding="utf-8") == path.stem:
            found.append(path.stem)
    if len(found) != 1:
        sys.stderr.write("indexnow.py: %s holds %d IndexNow key files, and it must hold one: "
                         "a `<key>.txt` whose whole content is the key, with no line end\n"
                         % (site, len(found)))
        sys.exit(2)
    return found[0]


def entries(path):
    """A mapping of each `<loc>` of the sitemap at `path` to its `<lastmod>` or None.

    A file that names no URL raises `ValueError`. Read as an empty sitemap, it
    would make every URL of the other side new or gone, and all of them sent.
    """
    out = {}
    for url in ET.parse(path).getroot().iter(NS + "url"):
        loc = url.findtext(NS + "loc")
        if loc:
            out[loc.strip()] = (url.findtext(NS + "lastmod") or "").strip() or None
    if not out:
        raise ValueError("%s names no URL" % path)
    return out


def changed(before, after, served):
    """The URLs to send, sorted. The module docstring states the rule."""
    prefix = "https://%s/" % HOST

    def hidden(loc):
        page = pathlib.Path(served) / loc[len(prefix):] / "index.html"
        return page.is_file() and noindexed(page)

    urls = set()
    for loc, date in after.items():
        if loc not in before:
            urls.add(loc)
        elif date and before[loc] and date != before[loc]:
            urls.add(loc)
    urls.update(loc for loc in before if loc not in after and not hidden(loc))
    return sorted(url for url in urls if url.startswith(prefix))


def submit(body, opener=urllib.request.urlopen):
    """POST `body` to the endpoint, and return one line that says what happened.

    A failure is a line and never an exception, because the site is already
    live. The fixtures pass an `opener` that opens no socket.
    """
    count = len(body["urlList"])
    request = urllib.request.Request(
        ENDPOINT, data=json.dumps(body).encode("utf-8"), method="POST",
        headers={"Content-Type": "application/json; charset=utf-8"})
    try:
        with opener(request, timeout=30) as answer:
            status = answer.status
    except urllib.error.HTTPError as err:
        status = err.code
    except (OSError, ValueError, http.client.HTTPException) as err:
        return "%d URLs not sent, and the deploy stands: %s" % (count, err)
    # 200 is received, and 202 is received with the key not yet read.
    if status in (200, 202):
        return "sent %d URLs to %s, which answered %d" % (count, ENDPOINT, status)
    return "%d URLs not accepted, and the deploy stands: %s answered %d" % (count, ENDPOINT, status)


def main():
    parser = argparse.ArgumentParser(description="Tell IndexNow which pages a deploy changed.")
    parser.add_argument("--before", help="the sitemap the site served before the deploy")
    parser.add_argument("--after", required=True, help="the sitemap the deploy serves")
    parser.add_argument("--served", help="the directory the deploy serves, required with --before")
    parser.add_argument("--all", action="store_true", help="send every URL of --after")
    parser.add_argument("--dry-run", action="store_true", help="print the request and send nothing")
    parser.add_argument("--site", default=str(ROOT / "site"), help="the directory of the key file")
    args = parser.parse_args()
    if not args.all and not args.before:
        parser.error("give --before, or --all")
    if args.before and not args.served:
        parser.error("--before needs --served, the directory the deploy serves")

    key = key_of(args.site)
    if not args.all and not (pathlib.Path(args.served) / "index.html").is_file():
        print("indexnow.py: nothing sent, because %s holds no index.html" % args.served)
        return 0
    try:
        after = entries(args.after)
        urls = sorted(after) if args.all else changed(entries(args.before), after, args.served)
    except (OSError, ValueError, ET.ParseError) as err:
        print("indexnow.py: nothing sent, because a sitemap could not be read: %s" % err)
        return 0
    if not urls:
        print("indexnow.py: nothing sent, because no URL changed")
        return 0

    for start in range(0, len(urls), LIMIT):
        batch = urls[start:start + LIMIT]
        body = {
            "host": HOST,
            "key": key,
            "keyLocation": "https://%s/%s.txt" % (HOST, key),
            "urlList": batch,
        }
        if args.dry_run:
            print("indexnow.py: dry run, would POST %d URLs to %s:" % (len(batch), ENDPOINT))
            print(json.dumps(body, indent=2))
            continue
        print("indexnow.py: " + submit(body))
    return 0


if __name__ == "__main__":
    sys.exit(main())
