#!/usr/bin/env python3
"""Assert that every page in a directory carries its own canonical URL, and
that it links the Headwater mark as its icon.

WHAT THIS READS

  The generated half of the site, as built bytes. `mkdocs build` writes one
  `<link rel="canonical">` per page from `site_url` in `mkdocs.yml`, and it
  writes none at all when that setting is absent. HW-DR-0048 recorded that
  absence and #556 closed it. Nothing in the build says so: with `site_url`
  deleted, `mkdocs build --strict` exits 0 with no warning while every page
  loses the element, which is the same failure mode the corpus-descriptor step
  in `.github/workflows/ci.yml` was added for.

WHAT IT ASSERTS, AND WHY PRESENCE ALONE IS NOT ENOUGH

  1. Every `*.html` page under the directory carries exactly one canonical URL.
  2. Each page's canonical URL is the URL that page is served at.
  3. Every `*.html` page under the directory carries exactly one icon link, and
     that link is the Headwater mark.

  A gate that greps for the string `rel="canonical"` passes a page whose
  canonical names some other page, and that is worse than no canonical at all:
  it hands a search engine a wrong answer confidently, and the wrong answer is
  the one a crawler believes. A wrong origin, a dropped trailing slash and a
  typo in `site_url` all pass assertion 1 and all fail assertion 2.

  Assertion 3 is here for the same kind of silence. The stock `base.html` of
  MkDocs links its own `img/favicon.ico` when `mkdocs.yml` names no icon, and
  `mkdocs build --strict` says nothing. Every generated page served that icon
  until #2600, beside hand-built pages that served the mark. An icon link is a
  `<link>` whose `rel` holds the token `icon`, so the older `shortcut icon` is
  one, and `apple-touch-icon` is not. Two icon links are a finding even when one
  is the mark, because the browser chooses between them.

WHERE THE EXPECTED ICON COMES FROM

  `MARK`, a constant below. It is a second statement of the icon, beside the one
  in `mkdocs/overrides/base.html`, the one on each hand-built page and the one
  in `tools/site/site-canonical-fixtures.sh`, for the reason that the origin has
  one. To change the icon, change all of them.

WHERE THE EXPECTED ORIGIN COMES FROM

  `--site-url`, which defaults to `https://headwater.tools/`. That default is a
  second statement of the origin, beside the one in `mkdocs.yml`, and it is
  deliberate rather than a duplicate to keep in step. A gate that read the
  origin out of the file it is checking would confirm that a typo agrees with
  itself. `tools/site/refresh-crawler-files.sh --check` takes the same posture,
  comparing what is committed against what is measured rather than deriving
  one from the other.

WHAT IS EXEMPT, AND WHY

  Nothing is exempt from assertion 3. One page is exempt from assertions 1 and
  2: `404.html`, the one generated page that carries no canonical URL. MkDocs
  renders it from `mkdocs/overrides/404.html`, which extends `main.html`;
  the canonical element comes from the same template chain as the rest, but a
  404 is served under whatever address the reader mistyped, so it has no URL of
  its own for a canonical to name. The corpus-descriptor step exempts the same
  file for the neighboring reason. The exemption is by exact path at the root of
  the built directory, not by suffix, so a page named `404.html` inside a shelf
  is checked like any other.

  The generated half has no root `index.html` at all: `docs/README.md` does not
  exist and `.headwater/nav.yml` names no root page, so `https://headwater.tools/`
  is served by `site/index.html` from the hand-built half. This tool checks
  that page too, run a second time against `site` rather than the generated
  half's build output, which is what CI and `site-canonical-fixtures.sh` both
  do (#1012).

WHY IT IS NOT POINTED AT THE ASSEMBLED SITE

  `tools/site/check-site-fragments.py` reads the assembled root, both halves
  composed, because a dead fragment is a defect wherever it is served. This one
  runs against each half on its own instead — `.headwater/site-build` for the
  generated half, `site` for the hand-built half — so a build failure in one
  half never hides a canonical defect in the other, and the hand-built half
  needs no `mkdocs build` to be checked at all.

WHAT IT REFUSES TO DO

  Pass over an empty population. A directory with no page in it satisfies every
  assertion vacuously, and a check that reports success while looking at
  nothing is the failure this repository has met more than once. Zero pages is
  exit 2 and not exit 0, and so is a directory whose only page is exempt from
  the canonical test.

USAGE

    python3 tools/site/check-site-canonical.py <directory> [--site-url URL]

  Exit 0 when every page passes, 1 on a finding, 2 when the run could not be
  made at all. `sh tools/site/site-canonical-fixtures.sh` provokes each of those.
"""

import argparse
import pathlib
import sys
from html.parser import HTMLParser

DEFAULT_SITE_URL = "https://headwater.tools/"

# The `href` of the one icon link each page carries. See the header.
MARK = (
    "data:image/svg+xml,<svg xmlns='http://www.w3.org/2000/svg' "
    "viewBox='0 0 100 100'><text y='.9em' font-size='90'>\U0001f704</text></svg>"
)

# Exempt from the canonical test and not from the icon test. Relative to the
# root of the built directory. See the header.
EXEMPT = frozenset({"404.html"})


class LinkFinder(HTMLParser):
    """Collect the `href` of every canonical link and every icon link on a page."""

    def __init__(self):
        super().__init__(convert_charrefs=True)
        self.hrefs = []
        self.icons = []

    def handle_starttag(self, tag, attrs):
        if tag != "link":
            return
        attributes = dict(attrs)
        rel = [token.lower() for token in (attributes.get("rel") or "").split()]
        if "canonical" in rel:
            self.hrefs.append(attributes.get("href"))
        if "icon" in rel:
            self.icons.append(attributes.get("href"))


def served_path(relative):
    """The path a page is served at, relative to the site root.

    A directory URL for an `index.html`, and the file path itself otherwise.
    `use_directory_urls` is at its MkDocs default, so every generated page is
    the first form and the trailing slash is part of the URL.
    """
    parts = relative.split("/")
    if parts[-1] == "index.html":
        parent = "/".join(parts[:-1])
        return f"{parent}/" if parent else ""
    return relative


def main(argv):
    parser = argparse.ArgumentParser(add_help=True, description=__doc__)
    parser.add_argument("directory")
    parser.add_argument("--site-url", default=DEFAULT_SITE_URL)
    args = parser.parse_args(argv)

    root = pathlib.Path(args.directory)
    if not root.is_dir():
        print(f"no directory at `{args.directory}`.", file=sys.stderr)
        print("  build the generated half first:", file=sys.stderr)
        print("        python3 -m mkdocs build --strict", file=sys.stderr)
        return 2

    origin = args.site_url.rstrip("/")

    pages = sorted(p for p in root.rglob("*.html") if p.is_file())
    names = [page.relative_to(root).as_posix() for page in pages]
    exempt = [name for name in names if name in EXEMPT]
    checked = [name for name in names if name not in EXEMPT]

    if not checked:
        print(
            f"`{args.directory}` holds no page whose canonical URL this "
            "checks, so this run would report success without looking at one.",
            file=sys.stderr,
        )
        print(
            f"  it holds {len(pages)} html file(s), {len(exempt)} of them exempt.",
            file=sys.stderr,
        )
        return 2

    absent = []
    repeated = []
    wrong = []
    iconless = []
    several = []
    foreign = []
    for page, relative in zip(pages, names):
        finder = LinkFinder()
        finder.feed(page.read_text(encoding="utf-8", errors="replace"))

        if not finder.icons:
            iconless.append(relative)
        elif len(finder.icons) > 1:
            several.append((relative, len(finder.icons)))
        elif finder.icons[0] != MARK:
            foreign.append((relative, finder.icons[0]))

        if relative in EXEMPT:
            continue
        hrefs = [href for href in finder.hrefs if href]
        if not hrefs:
            absent.append(relative)
            continue
        if len(hrefs) > 1:
            repeated.append((relative, hrefs))
            continue
        expected = f"{origin}/{served_path(relative)}"
        if hrefs[0] != expected:
            wrong.append((relative, hrefs[0], expected))

    if absent:
        print("pages carrying no canonical URL:", file=sys.stderr)
        for relative in absent:
            print(f"  {relative}", file=sys.stderr)
    if repeated:
        print("pages carrying more than one canonical URL:", file=sys.stderr)
        for relative, hrefs in repeated:
            print(f"  {relative}: {', '.join(hrefs)}", file=sys.stderr)
    if wrong:
        print(
            "pages whose canonical URL is not the URL they are served at:",
            file=sys.stderr,
        )
        for relative, got, expected in wrong:
            print(f"  {relative}", file=sys.stderr)
            print(f"    it says   {got}", file=sys.stderr)
            print(f"    served at {expected}", file=sys.stderr)

    if iconless:
        print("pages linking no icon:", file=sys.stderr)
        for relative in iconless:
            print(f"  {relative}", file=sys.stderr)
    if several:
        print("pages linking more than one icon:", file=sys.stderr)
        for relative, count in several:
            print(f"  {relative}: {count} icon links", file=sys.stderr)
    if foreign:
        print("pages whose icon is not the Headwater mark:", file=sys.stderr)
        for relative, got in foreign:
            print(f"  {relative}", file=sys.stderr)
            print(f"    it links  {got or 'an icon with no href'}", file=sys.stderr)

    findings = len(absent) + len(repeated) + len(wrong)
    exempted = ", ".join(exempt) if exempt else "none"
    print(
        f"{len(checked) - findings} of {len(checked)} pages carry one "
        f"canonical URL naming the URL they are served at, against "
        f"`{origin}/`."
    )
    print(
        f"{len(absent)} with none, {len(repeated)} with more than one, "
        f"{len(wrong)} naming another URL. Exempt: {exempted}."
    )
    if exempt:
        print("That exemption covers the canonical URL and not the icon.")
    unmarked = len(iconless) + len(several) + len(foreign)
    print(
        f"{len(pages) - unmarked} of {len(pages)} pages link one icon, the "
        f"Headwater mark."
    )
    print(
        f"{len(iconless)} with none, {len(several)} with more than one, "
        f"{len(foreign)} linking another icon."
    )
    return 1 if findings or unmarked else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
