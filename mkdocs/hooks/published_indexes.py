"""Serve the full list of each shelf index that the tree keeps as a pointer page.

WHY

HW-DR-0154 rules that a list with one row for each document is not stored where
documents take consecutive numbers (#2328). `.headwater/overlay.yml` declares
the index of each numbered shelf `committed: false`, so the tree holds a pointer
page at `docs/<shelf>/README.md` that names no document. `headwater export
--into .headwater/site-src` writes the full list at
`.headwater/site-src/docs/<shelf>/README.md`, and
`tools/site/export-site-src.sh` runs it before `mkdocs build`.

WHAT IT DOES

For each Markdown file under `.headwater/site-src/<docs_dir>/`, it finds the
page at the same path under `docs_dir` and reads that page's source from the
full list in place of the pointer page. The page keeps its own path, so its URL,
its canonical link and its place in the navigation do not change. No file on
disk is edited.

It stops the build in three cases, because each one serves a page that says the
list is somewhere else: the directory is not there, a full list has no page at
its path, and a pointer page has no full list.
"""

from pathlib import Path

from mkdocs.exceptions import PluginError

# A sentence of the pointer page that `headwater generate` writes, from
# `pointer_page` in `engine/crates/generate/src/shelf_index.rs`.
POINTER = "is built when the site is published, and this repository does not store it"


def on_files(files, config, **kwargs):
    root = Path(config["config_file_path"]).parent
    docs = Path(config["docs_dir"])
    built = root / ".headwater" / "site-src" / docs.relative_to(root)
    if not built.is_dir():
        raise PluginError(
            f"{built} is not there, so the shelf indexes would be served as pointer pages. "
            "Run `sh tools/site/export-site-src.sh` before `mkdocs build`"
        )
    served = set()
    for full in sorted(built.rglob("*.md")):
        uri = full.relative_to(built).as_posix()
        page = files.get_file_from_path(uri)
        if page is None:
            raise PluginError(
                f"`headwater export --into` wrote {uri}, and the site has no page at that path"
            )
        page.abs_src_path = str(full)
        served.add(uri)
    for page in files.documentation_pages():
        if page.src_uri in served:
            continue
        text = Path(page.abs_src_path).read_text(encoding="utf-8")
        if POINTER in text and text.startswith("<!-- headwater:generated shelf_index."):
            raise PluginError(
                f"{page.src_uri} is a pointer page and `headwater export --into` wrote no full "
                "list for it. Run `sh tools/site/export-site-src.sh` again"
            )
    return files
