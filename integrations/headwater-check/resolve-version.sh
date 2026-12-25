#!/bin/sh
# SPDX-License-Identifier: Apache-2.0
#
# Resolve `$REQUESTED` (the `version` input) to a release tag, and write it to
# `$GITHUB_OUTPUT` as `tag`. For `latest`, write the digest that the release
# index states for the archive too, as `sha256`, and `install.sh` checks the
# archive against it. A tag that `version` names is written alone.
#
# `latest` does not mean "the newest tag this repository has cut" — this
# repository also cuts `taxonomy/headwater-standard/v<version>` tags, on a
# release stream of their own, and GitHub's own `/releases/latest` endpoint
# answers with whichever release published most recently across every tag
# namespace, taxonomy releases included. It has already answered with the
# wrong stream once in this repository's own history: the taxonomy release
# `taxonomy/headwater-standard/v4.2.0` published two hours before `v0.1.2`,
# and would be "latest" by publish time alone on a day nobody has cut a newer
# engine tag since. A second, narrower failure sits beside it: `v0.1.1` is a
# real tag with no archive at all (a collision with an immutable
# release, per `.github/workflows/release.yml`'s own account of it), so even
# a query scoped to the `v*` stream cannot stop at the newest tag by name; it
# has to confirm the archive this action needs is actually attached.
#
# So this reads the release index that the site publishes (#1607), which lists
# the engine releases as a stream of their own and the archives of each, and
# picks the highest version that has the archive, wherever it sits in the list
# (#1756). A pre-release is never picked. `docs/interfaces/headwater-releases.md`
# states the format of the index. No GitHub API is asked, so no rate limit of
# it is met. The index is public and the request carries no credential.
#
# The index can be absent or wrong, and then `latest` is a refusal that names
# the index: never a fall back to another list, and never an older release in
# the place of an entry with no digest. The `location` that an entry states is
# not followed. `install.sh` builds the address of the archive from the tag,
# because an index that somebody changed could otherwise name a location and
# the digest that matches it, and the check would prove nothing.
#
# A corpus can state the engine it asks for, as a range in the `engine:` line
# of `$ROOT/.headwater/taxonomy.yml` (#1600). When it does, `latest` picks the
# highest such release whose version the range admits, so a corpus that pins
# an older line is checked by that line and not by the newest release. A
# range no listed release satisfies is a refusal that names the range and the
# file, never a fall back to the newest. The line is read before any engine
# exists, so `resolve-latest.py` reads it and evaluates the range itself;
# `engine/crates/resolve/tests/engine-ranges.tsv` holds its reading to the
# engine's. A tag named in `version` is installed as named, and the engine
# reports a range it is outside when it runs.
set -eu

declaration="${ROOT:-.}/.headwater/taxonomy.yml"
range=""
if [ -f "$declaration" ]; then
    range=$(python3 "$(dirname "$0")/resolve-latest.py" --engine-line "$declaration")
fi

refuse_index() {
    echo "::error::the release index at $index cannot be used: $1, so 'latest' resolves to nothing. Pin 'version' to a tag, which needs no index." >&2
    exit 1
}

sha256=""
case "$REQUESTED" in
    latest)
        index="https://headwater.tools/releases.json"
        body=$(mktemp)
        trap 'rm -f "$body"' EXIT
        # The bounds of `headwater releases`. An older curl does not hold a
        # body that states no length to --max-filesize, so its size is read too.
        if ! curl -fsSL --proto '=https' --proto-redir '=https' --connect-timeout 10 --max-time 30 \
            --max-filesize 4194304 -o "$body" "$index"; then
            refuse_index "it did not download"
        fi
        if [ "$(wc -c <"$body")" -gt 4194304 ]; then
            refuse_index "it is larger than 4 MiB"
        fi
        status=0
        if [ -n "$range" ]; then
            answer=$(python3 "$(dirname "$0")/resolve-latest.py" --range "$range" <"$body") || status=$?
        else
            answer=$(python3 "$(dirname "$0")/resolve-latest.py" <"$body") || status=$?
        fi
        case "$status" in
            0) ;;
            2)
                echo "::error::the engine range \"$range\" in $declaration cannot be read, so 'latest' resolves to nothing. Write it as comparators such as \">=0.5 <0.6\"." >&2
                exit 1
                ;;
            3) refuse_index "$answer" ;;
            *) refuse_index "resolve-latest.py stopped with status $status" ;;
        esac
        if [ -z "$answer" ]; then
            if [ -n "$range" ]; then
                echo "::error::no release of headwater-ai/headwater satisfies the engine range \"$range\" that $declaration asks for and carries a headwater-<tag>-x86_64-unknown-linux-gnu.tar.gz asset, so 'latest' resolves to nothing. Widen the range, or pin 'version' to a tag." >&2
            else
                echo "::error::no release of headwater-ai/headwater in the v* stream carries a headwater-<tag>-x86_64-unknown-linux-gnu.tar.gz asset, so 'latest' resolves to nothing. Pin 'version' to a known-good tag instead." >&2
            fi
            exit 1
        fi
        tag=${answer%% *}
        sha256=${answer#* }
        if [ -n "$range" ]; then
            echo "the engine range \"$range\" in $declaration chose $tag"
        fi
        ;;
    v*)
        tag="$REQUESTED"
        ;;
    *)
        echo "::error::version '$REQUESTED' is not 'latest' and not a tag of the form v<version>" >&2
        exit 1
        ;;
esac

echo "tag=$tag" >>"$GITHUB_OUTPUT"
if [ -n "$sha256" ]; then
    echo "sha256=$sha256" >>"$GITHUB_OUTPUT"
fi
echo "resolved $REQUESTED to $tag"
