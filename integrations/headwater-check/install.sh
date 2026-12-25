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
# `$SHA256` is optional. It is the digest that the release index states for the
# archive, and `resolve-version.sh` writes it when it read the index. The
# archive must then match it as well as the `.sha256` beside it (#1607). It is
# the digest of the x86_64-unknown-linux-gnu archive, so with another platform
# it is a refusal and never a check that is skipped. The address of the archive
# is built from the tag and not read from the index: `resolve-version.sh` says
# why.
#
# Usage: TAG=<v-tag> STAGE=<dir> [SHA256=<digest>] sh install.sh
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

if [ -n "${SHA256:-}" ] && [ "$target" != x86_64-unknown-linux-gnu ]; then
    echo "::error::SHA256 is the digest of the x86_64-unknown-linux-gnu archive, and this platform takes $target, so nothing is installed." >&2
    exit 1
fi

asset="headwater-${tag}-${target}.tar.gz"
base="https://github.com/headwater-ai/headwater/releases/download/${tag}"
mkdir -p "$stage"
curl -fsSL -o "$stage/$asset" "$base/$asset"
curl -fsSL -o "$stage/$asset.sha256" "$base/$asset.sha256"
if command -v sha256sum >/dev/null 2>&1; then
    hash="sha256sum"
else
    hash="shasum -a 256"
fi
( cd "$stage" && $hash -c "$asset.sha256" )
if [ -n "${SHA256:-}" ] && [ "$($hash <"$stage/$asset" | cut -d' ' -f1)" != "$SHA256" ]; then
    echo "::error::$asset does not match the digest that the release index states for it, so nothing is installed. Pin 'version' to a tag, which needs no index." >&2
    exit 1
fi
tar -xzf "$stage/$asset" -C "$stage" headwater
chmod +x "$stage/headwater"
echo "$stage" >>"$GITHUB_PATH"
"$stage/headwater" --version
