"""Serve the two probe shelf pages under their own titles, outside the nav.

WHY

This repository keeps `docs/probe-runs/` and `docs/probe-results/` outside its
corpus (HW-OBL-0276, #2227). So the generated nav no longer names the two shelf
pages, `docs/probe-runs/README.md` and `docs/probe-results/README.md`, and
`not_in_nav` in `mkdocs.yml` serves them outside it. Without a nav entry, MkDocs
takes a page title from the first H1 only when the H1 is the first element of
the page. Each of the two pages opens with the `headwater:generated` comment, so
MkDocs served both as `Index`. `tools/site/check-site-fragments.py` then failed
the build: one repeated title, and two shelf labels that are not the titles the
lock declares.

WHAT IT DOES

For the two pages only, it reads the first `# ` line of the Markdown and sets
it as the page title. The files on disk do not change, because nothing
regenerates them here and HW-OBL-0276 says that they stay as they were last
written. A page that has a nav title or a `title` in its metadata keeps it.
"""

# Source paths under `docs_dir`, as MkDocs names them on every platform.
SHELF_PAGES = ("probe-runs/README.md", "probe-results/README.md")


def on_page_markdown(markdown, page, **kwargs):
    if page.file.src_uri not in SHELF_PAGES or "title" in page.meta:
        return markdown
    for line in markdown.splitlines():
        if line.startswith("# "):
            page.meta["title"] = line[2:].strip()
            break
    return markdown
