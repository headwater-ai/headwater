#!/bin/sh
# SPDX-License-Identifier: Apache-2.0
#
# Download the release archive `$TAG` names, verify its checksum, unpack the
# `headwater` binary into `$STAGE`, and put `$STAGE` on `$GITHUB_PATH`.
#
# `integrations/headwater-check` and `integrations/headwater-upkeep` both run
# this one script, after `resolve-version.sh`, so the two actions install the
# engine the same way and a fix to one reaches both.
#
# Usage: TAG=<v-tag> STAGE=<dir> sh install.sh
set -eu

tag=${TAG:?set TAG to a release tag, as resolve-version.sh writes it}
stage=${STAGE:?set STAGE to the directory to unpack the engine into}

# The runner's platform picks the archive. x86_64 Linux keeps the glibc build
# it always took. ARM Linux and Intel macOS archives exist from v0.8.6, so an
# older tag on those runners fails at the download and names the URL.
case "$(uname -s) $(uname -m)" in
    "Linux x86_64") target=x86_64-unknown-linux-gnu ;;
    "Linux aarch64" | "Linux arm64") target=aarch64-unknown-linux-musl ;;
    "Darwin arm64") target=aarch64-apple-darwin ;;
    "Darwin x86_64") target=x86_64-apple-darwin ;;
    *)
        echo "install.sh: no release archive is built for $(uname -s) $(uname -m)" >&2
        exit 1
        ;;
esac

asset="headwater-${tag}-${target}.tar.gz"
base="https://github.com/headwater-ai/headwater/releases/download/${tag}"
mkdir -p "$stage"
curl -fsSL -o "$stage/$asset" "$base/$asset"
curl -fsSL -o "$stage/$asset.sha256" "$base/$asset.sha256"
if command -v sha256sum >/dev/null 2>&1; then
    ( cd "$stage" && sha256sum -c "$asset.sha256" )
else
    ( cd "$stage" && shasum -a 256 -c "$asset.sha256" )
fi
tar -xzf "$stage/$asset" -C "$stage" headwater
chmod +x "$stage/headwater"
echo "$stage" >>"$GITHUB_PATH"
"$stage/headwater" --version
