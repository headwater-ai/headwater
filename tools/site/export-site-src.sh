#!/bin/sh
# export-site-src.sh — write the lists the site reads and the tree does not
# store into `.headwater/site-src/`, before `mkdocs build`.
#
# WHY
#
#   HW-DR-0154 rules that a list with one row for each document is not stored
#   where documents take consecutive numbers, because two pull requests that
#   each add the next document write two adjacent rows of it and the merge
#   queue ejects the second (#2328). `.headwater/overlay.yml` therefore
#   declares the index of each numbered shelf and the site navigation
#   `committed: false`. The tree holds a pointer page at each index's path and
#   no navigation at all. `headwater export --into` writes both in full, and
#   this script runs it into `.headwater/site-src/`, which git ignores:
#
#     .headwater/site-src/.headwater/nav.yml   `mkdocs.yml` inherits it
#     .headwater/site-src/docs/<shelf>/README.md
#                                              `mkdocs/hooks/published_indexes.py`
#                                              serves each one in place of the
#                                              pointer page at the same path
#
#   No build step edits a tracked file.
#
# WHO RUNS THIS
#
#   `tools/site/build-site.sh`, which `deploy-site.sh` and `preview-site.sh`
#   call, and the step of `.github/workflows/ci.yml` that builds the site. Each
#   of them runs it before `mkdocs build`. A person who builds the site by hand
#   runs it first too, or `mkdocs build` stops on the missing navigation.
#
# The directory is removed first, so a list from an earlier run never stands
# in for a document that has since gone. The engine is the newer of the two
# built profiles, as `tools/repo/resolve-engine.sh` decides.
set -eu

root=$(cd "$(dirname "$0")/../.." && pwd)
cd "$root"
out=.headwater/site-src

. "$root/tools/repo/resolve-engine.sh"
if ! engine=$(hw_resolve_engine_bin "$root"); then
    hw_resolve_engine_missing_message "$root" >&2
    exit 1
fi

rm -rf "$out"
"$engine" export --into "$out" --root "$root" >/dev/null
if [ ! -f "$out/.headwater/nav.yml" ]; then
    echo "export-site-src.sh: \`headwater export --into $out\` wrote no $out/.headwater/nav.yml, so \`mkdocs build\` has no navigation to inherit" >&2
    exit 1
fi
echo "export-site-src.sh: wrote the navigation and the full shelf indexes under $out"
