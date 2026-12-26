"""sitemap.py — write one sitemap from a directory of pages, and never a list
a person typed.

WHAT THIS READS, AND WHY A DIRECTORY IS THE INPUT

  A sitemap is a list of the pages a site serves. The only place that list is
  known is the directory that is served, so that directory is what this reads.
  Every `index.html` under it becomes one `<loc>`, derived from the path.
  Nothing here is typed, and a page added, renamed or removed moves the
  sitemap on the next run.

  `site/sitemap.xml` was a list of seven URLs typed by hand on 2026-09-06.
  `site/changelog/index.html` was already committed on that day and the list
  did not carry it, so the file was stale before it was pushed. That is the
  failure HW-DR-0037 forbids on a hand-built page, and #554 is the report of
  it.

WHY BOTH HALVES CALL THIS, AND WITH WHICH DIRECTORY

  `tools/site/refresh-crawler-files.sh` calls it with `site/`, and commits the
  result as `site/sitemap.xml`. That is what a reader gets while
  `wrangler.jsonc` still names `./site`, and it lists the hand-built pages.

  `tools/site/assemble-site.sh` calls it with `.headwater/site-deploy/`, after it
  has copied both halves there, and overwrites the copy it finds. The
  assembled directory is the only place the two halves exist together, so it
  is the only place a sitemap of the whole site can be derived. That is what a
  reader gets once `wrangler.jsonc` names the assembled directory, which
  HW-DR-0047 orders.

  One walk serves both, so there is no second copy of the rule to keep in
  step.

WHAT MKDOCS WRITES, AND WHY IT IS NOT ENOUGH

  `mkdocs build` writes a `sitemap.xml` of its own into the generated half. It
  knows only that half, which is why it is never enough whatever it carries.

  It carried zero URLs until #556: the MkDocs template emits a `<loc>` from
  `page.canonical_url`, `mkdocs.yml` set no `site_url`, and a page with no
  canonical URL contributes no line, so the generated sitemap was an empty
  `<urlset>` and serving it would have told a crawler this site has no pages at
  all. `mkdocs.yml` now declares `site_url`, so it carries one `<loc>` per
  generated page. The eight hand-built pages are still absent from it, and a
  sitemap that omits the page served at the site root is the wrong one to
  serve.

WHAT IT LEAVES OUT, AND HOW IT KNOWS

  A page that carries `<meta name="robots" content="noindex">` gets no line.
  The page itself says so, so this still reads the served directory and
  nothing a person typed. A sitemap that lists a page the page asks a crawler
  not to index sends the crawler two answers, and #1681 is where the process
  shelves took that meta. `tools/site/check-site-noindex.py` holds the
  assembled sitemap and `llms.txt` against every page that carries it.

WHERE A `<lastmod>` COMES FROM, AND WHERE THERE IS NONE (#2388)

  With `--lastmod`, a `<url>` carries the committer date of the last commit
  that changed the source of its page. The source of a hand-built page is
  `site/<path>/index.html`. The source of a generated page is the Markdown
  file under `docs/` that MkDocs renders at that URL. One `git log` reads
  every date, so the dates are the same on every clone of one commit.

  A `<url>` carries no `<lastmod>` when no true date is known:

    - the clone is shallow, where every file shows the date of the one commit
      the clone holds, or the directory is in no git checkout at all
    - the page has no tracked source, or its source has an uncommitted change
    - the source is a pointer page, whose served text `headwater export`
      writes from the whole shelf, so the pointer's own date is not the
      page's date

  A search engine reads a missing `<lastmod>` as "not stated" and a wrong one
  as a reason to stop trusting the rest, so a missing date is the right
  answer in each case. This never writes the date of the run, and never a
  file mtime, which a fresh clone resets.

  The date is the date of the source and not of the served bytes. The
  figures that `tools/site/refresh-figures.sh` measures into a hand-built
  page, and the footer and navigation of a generated page, can change with
  no change to the source of that page.

  HW-DR-0048 rules "`<loc>` and nothing else", on the ground that the only
  dates were a file mtime and a date a person types. A commit date is neither
  of the two, and HW-DR-0197 narrows that clause to admit it.

  `tools/site/assemble-site.sh` passes `--lastmod`.
  `tools/site/refresh-crawler-files.sh` does not: `site/sitemap.xml` is
  committed, and a committed file cannot carry the date of the commit that
  commits it.

USAGE

  python3 tools/site/sitemap.py <directory>             print the sitemap for a directory
  python3 tools/site/sitemap.py <directory> --lastmod   the same, with each date git can state
"""

import pathlib
import re
import subprocess
import sys

BASE = "https://headwater.tools"

# The robots meta in either attribute order, with `noindex` anywhere in its
# content, as a crawler reads it.
NOINDEX = re.compile(
    r"""<meta\s+(?:name=["']robots["']\s+content=["'][^"']*\bnoindex\b"""
    r"""|content=["'][^"']*\bnoindex\b[^"']*["']\s+name=["']robots["'])""",
    re.IGNORECASE,
)


def noindexed(path):
    """Whether the page at `path` asks a crawler not to index it."""
    return NOINDEX.search(path.read_text(encoding="utf-8", errors="replace")) is not None


def urls(directory, base=BASE):
    """Every served URL under `directory`, sorted, one per `index.html`.

    A page is a directory holding an `index.html`, which is the shape both
    halves use: `mkdocs.yml` sets no `use_directory_urls`, so MkDocs keeps its
    default of directory URLs, and every hand-built page is a directory too.
    A file that is not an `index.html` — `404.html`, a stylesheet, the search
    index — is not a page and gets no line. Nor is a page that carries the
    robots `noindex` meta.
    """
    root = pathlib.Path(directory)
    found = []
    for path in root.glob("**/index.html"):
        if noindexed(path):
            continue
        rel = path.relative_to(root).parent
        tail = "" if rel == pathlib.Path(".") else str(rel) + "/"
        found.append(base + "/" + tail)
    # Sorted by URL rather than by path, so the root sorts first — it is a
    # prefix of every other line — and the file reads top-down.
    return sorted(found)


# A sentence of the pointer page that `headwater generate` writes. The copy
# `mkdocs/hooks/published_indexes.py` reads is the same sentence.
POINTER = "is built when the site is published, and this repository does not store it"


def _git(repo, *args):
    """The output of one git command in `repo`, or None when it fails."""
    try:
        done = subprocess.run(["git", "-C", str(repo)] + list(args),
                              capture_output=True, text=True, check=False)
    except OSError:
        return None
    return done.stdout if done.returncode == 0 else None


def source_dates(repo, base=BASE):
    """The date of the last commit to the source of each URL, as git states it.

    Returns a mapping of URL to an ISO 8601 date with its offset, which is the
    W3C form the sitemap protocol asks for. It is empty when `repo` is not a
    full git checkout. The module docstring says which URLs it leaves out.
    """
    repo = pathlib.Path(repo)
    if (_git(repo, "rev-parse", "--is-shallow-repository") or "").strip() != "false":
        return {}
    # One walk of the history. `%x00` marks a commit line, and the first
    # commit that names a path is the last one that changed it.
    log = _git(repo, "log", "--format=%x00%cI", "--name-only", "--", "docs", "site")
    tracked = _git(repo, "ls-files", "-z", "--", "docs", "site")
    dirty = _git(repo, "status", "--porcelain", "-z", "--", "docs", "site")
    if log is None or tracked is None or dirty is None:
        return {}
    tracked = set(tracked.split("\0"))
    changed = {entry[3:] for entry in dirty.split("\0") if entry}
    last = {}
    date = None
    for line in log.splitlines():
        if line.startswith("\0"):
            date = line[1:]
        elif line and date:
            last.setdefault(line, date)

    def url_of(path):
        parts = pathlib.PurePosixPath(path).parts
        if parts[0] == "site" and parts[-1] == "index.html":
            inner = parts[1:-1]
        elif parts[0] == "docs" and path.endswith(".md"):
            # MkDocs serves `a/README.md` and `a/index.md` at `a/`, and
            # `a/b.md` at `a/b/`.
            stem = parts[-1][:-3]
            inner = parts[1:-1] if stem in ("README", "index") else parts[1:-1] + (stem,)
        else:
            return None
        return base + "/" + "".join(part + "/" for part in inner)

    dates = {}
    # `site/` sorts after `docs/`, so a hand-built page takes a URL that both
    # halves carry, which is the rule `tools/site/assemble-site.sh` serves by.
    for path in sorted(tracked):
        url = url_of(path) if path in last and path not in changed else None
        if url is None:
            continue
        if path.startswith("docs/"):
            text = (repo / path).read_text(encoding="utf-8", errors="replace")
            if POINTER in text:
                continue
        dates[url] = last[path]
    return dates


def sitemap(directory, base=BASE, dates=None):
    """The XML text of the sitemap for `directory`.

    `<loc>`, and `<lastmod>` for each URL that `dates` names. `source_dates`
    is the only maker of `dates`, and it reads git. The other dates available
    are a file mtime, which a fresh clone resets, and a date a person types,
    which is what this module exists to refuse.
    """
    dates = dates or {}
    lines = [
        '<?xml version="1.0" encoding="UTF-8"?>',
        '<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">',
    ]
    for url in urls(directory, base):
        lines.append("  <url>")
        lines.append("    <loc>%s</loc>" % url)
        if url in dates:
            lines.append("    <lastmod>%s</lastmod>" % dates[url])
        lines.append("  </url>")
    lines.append("</urlset>")
    return "\n".join(lines) + "\n"


if __name__ == "__main__":
    args = [arg for arg in sys.argv[1:] if arg != "--lastmod"]
    if len(args) != 1 or args[0].startswith("--"):
        sys.exit("usage: python3 tools/site/sitemap.py <directory> [--lastmod]")
    target = pathlib.Path(args[0])
    if not target.is_dir():
        sys.exit("sitemap.py: not a directory: %s" % target)
    dates = None
    if "--lastmod" in sys.argv[1:]:
        # The checkout this file is in holds the sources, whichever directory
        # is walked.
        dates = source_dates(pathlib.Path(__file__).resolve().parents[2])
        if not dates:
            sys.stderr.write("sitemap.py: git states no date here (a shallow clone, or "
                             "no checkout), so the sitemap carries no `<lastmod>`\n")
    text = sitemap(target, dates=dates)
    if text.count("<loc>") == 0:
        sys.exit("sitemap.py: no `index.html` under %s, so the sitemap would "
                 "tell a crawler this site has no pages" % target)
    sys.stdout.write(text)
