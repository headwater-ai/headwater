#!/bin/sh
# build-site.sh — assemble https://headwater.tools/ from this commit into
# `.headwater/site-deploy`, with every figure measured, and serve nothing.
#
# WHO RUNS THIS
#
#   `tools/site/deploy-site.sh`, which then deploys the directory to
#   production, and `tools/site/preview-site.sh`, which uploads it as a
#   preview version that production never serves. One build, so a preview
#   shows the bytes a deploy of the same commit would serve.
#
# WHAT IT DOES, IN ORDER
#
#   1. `tools/site/export-site-src.sh`, the navigation and the full shelf
#      indexes the tree does not store (HW-DR-0154), then `mkdocs build
#      --strict`, the generated half.
#   2. `tools/site/assemble-site.sh`, the two halves into `.headwater/site-deploy`.
#   3. `tools/site/refresh-figures.sh --into .headwater/site-deploy`, which
#      measures this tree and fills every `data-figure` element of the copies.
#      The pages under `site/` are not touched.
#   4. `tools/site/release-index.py generate .headwater/site-deploy/releases.json`,
#      the release index, from the list of releases (#1607, HW-DR-0187). It
#      reads the GitHub API once, with the token in `GH_TOKEN`, and it stops
#      the build when a release cannot give a whole entry. The index is
#      committed nowhere (HW-DR-0049).
#   5. Two reads of that file with the built engine, `headwater releases` for
#      the engine and for `headwater/standard`. The engine did not write the
#      file, so a refusal here is a second opinion, and it stops the build. A
#      tree with no `releases.json` stops it too, whatever step 4 returned,
#      for the reason step 8 gives. `tools/site/release-index-fixtures.sh`
#      holds steps 4, 5 and 6.
#   6. `tools/site/release-index.py changelog`, which takes each entry whose
#      release is not in that index out of the assembled changelog page
#      (#2835). The merge of a release pull request deploys the site before
#      the release exists, and the deploy that follows the release serves the
#      entry. The page under `site/` is not touched. A preview is this build,
#      so it does not show such an entry either.
#   7. `tools/site/fetch-apt.sh .headwater/site-deploy`, the signed APT
#      repository of the newest release. `tools/site/cloudflare-build.sh` ran
#      this step before, and a deploy that dropped it would take the APT
#      repository off the live site. It reads `releases.json` to find the
#      release before that one, whose package index it serves too (#2864), so
#      it runs after steps 4 and 5.
#   8. A look for `apt/dists/stable/Release` and `InRelease` in the assembled
#      directory: a tree without them refuses the build, whatever step 7
#      returned. A taxonomy release that became GitHub's "latest" release
#      once made step 7 exit 0 with no `apt/`, and every deploy then took
#      the APT repository off the live site (#1449).
#   9. A last look at the assembled directory: an empty `data-figure` element
#      there refuses the build.
#
#   Each step runs under `set -eu`, so a step that fails exits with its own
#   status and the caller never reaches `wrangler`. `tools/site/figures-fixtures.sh`
#   holds that through `deploy-site.sh`, with `wrangler` stubbed.
#
# The toolchain is the caller's to install: the Rust engine at
# `engine/target/{release,dev-release}/headwater`, and the pinned `mkdocs`,
# `pymdown-extensions` and `PyYAML` that `.github/workflows/ci.yml` names.
set -eu

root=$(cd "$(dirname "$0")/../.." && pwd)
cd "$root"
out=.headwater/site-deploy

echo "build-site.sh: writing the lists the tree does not store"
sh tools/site/export-site-src.sh

echo "build-site.sh: rendering the generated half"
python3 -m mkdocs build --strict

echo "build-site.sh: composing the served directory"
sh tools/site/assemble-site.sh

echo "build-site.sh: measuring this tree into the assembled pages"
sh tools/site/refresh-figures.sh --into "$out"

echo "build-site.sh: writing the release index from the list of releases"
python3 tools/site/release-index.py generate "$out/releases.json"

echo "build-site.sh: refusing a release index that the engine does not read"
if [ ! -f "$out/releases.json" ]; then
    echo "build-site.sh: the served tree has no releases.json, so this build stops and the site keeps its release index" >&2
    exit 1
fi
hw=
for candidate in engine/target/release/headwater engine/target/dev-release/headwater; do
    if [ -x "$candidate" ] && { [ -z "$hw" ] || [ "$candidate" -nt "$hw" ]; }; then
        hw=$candidate
    fi
done
if [ -z "$hw" ]; then
    echo "build-site.sh: no built engine under engine/target, so nothing can read the release index and this build stops" >&2
    exit 1
fi
for stream in "" headwater/standard; do
    # $stream is unquoted on purpose: the engine stream is no argument at all.
    # shellcheck disable=SC2086
    if ! "$hw" releases $stream --index "$out/releases.json" >/dev/null; then
        echo "build-site.sh: the engine refuses the release index for ${stream:-the engine}, so this build stops and the site keeps its release index" >&2
        rm -f "$out/releases.json"
        exit 1
    fi
done

echo "build-site.sh: holding back each changelog entry whose release is not in the index"
python3 tools/site/release-index.py changelog "$out/releases.json" "$out/changelog/index.html"

echo "build-site.sh: adding the signed APT repository of the newest release"
sh tools/site/fetch-apt.sh "$out"

echo "build-site.sh: refusing an assembled directory with no APT repository"
if [ ! -f "$out/apt/dists/stable/Release" ] || [ ! -f "$out/apt/dists/stable/InRelease" ]; then
    echo "build-site.sh: the served tree has no apt/dists/stable/Release or InRelease, so this build stops and the site keeps its APT repository" >&2
    exit 1
fi

echo "build-site.sh: refusing a blank figure in the assembled directory"
sh tools/site/check-site-figures.sh "$out"

echo "build-site.sh: refusing a file Cloudflare Workers will not serve"
sh tools/site/check-site-asset-size.sh "$out"
