#!/bin/sh
# fetch-apt.sh — copy the signed APT repository of the newest engine release
# into the served directory, so that https://headwater.tools/apt/ serves it,
# with the package index and the package of the release before it kept beside
# its own.
#
# WHY HERE
#
#   The metadata is signed in `.github/workflows/release.yml`, because the
#   signing subkey is a secret there, and the release carries it as four
#   assets beside the package. The site reaches Cloudflare by one job only,
#   `.github/workflows/deploy-site.yml` (HW-DR-0097), so this step reads those
#   assets in that job rather than a second job deploying them. `ci.yml` calls
#   the job on a push to `main`, and `release.yml` calls it after `publish`,
#   so the new release reaches `apt/` (#1316). HW-DR-0094 is the decision.
#
# NOTHING TO SERVE STOPS THE BUILD
#
#   Every case in which this script cannot serve a whole repository ends
#   the same way: it exits 1 and the deploy job fails. A failed job deploys
#   nothing, and the previous deployment, with its `apt/`, goes on serving.
#   A deploy built without `apt/` would drop a repository adopters already
#   use, and every `apt update` would get 404.
#
#   That includes a newest release with no `InRelease`. Until #1449 the
#   script read that as "no release is signed yet", printed one line and
#   exited 0. That state ended with v0.5.0. Then a taxonomy release, which
#   carries only its zip, became GitHub's "latest" release, and every
#   deploy of `main` published a site with no `apt/`, all of them green.
#   The script cannot tell an unsigned engine release from a release that
#   is not an engine release, and both now mean a deploy that removes the
#   repository, so both stop the build. `tools/site/deploy-site.sh` also
#   refuses a served tree with no `apt/dists/stable/Release`, whatever this
#   script returned.
#
#   The files come from `releases/latest/download/<name>`, which is a
#   redirect to the asset and not the REST API, so the API's rate limit for
#   a shared builder address does not apply. So `releases/latest` must be an
#   engine release, and `.github/workflows/release-taxonomy.yml` creates
#   each taxonomy release with `--latest=false` for that reason.
#   `integrations/headwater-check/resolve-version.sh` found the same hazard
#   first, and filters the `v*` stream for it.
#
# ONE RELEASE, NOT TWO
#
#   Each file is a separate download, so a release published between two of
#   them can hand this script files of two releases, and apt then refuses
#   the repository with "Hash Sum mismatch". Three checks chain the files to
#   one release: the signed text of `InRelease` is byte for byte `Release`,
#   `Release` carries the SHA-256 of `Packages`, and `Packages` carries the
#   SHA-256 of the package. `Release.gpg` is read only by an apt that
#   ignores `InRelease`, and this script has no key to check it with, so it
#   is the one file not chained. `tools/site/fetch-apt-fixtures.sh` holds
#   every case.
#
# THE INDEX OF THE RELEASE BEFORE IT, BY DIGEST
#
#   A deploy replaces every file at once, and an `apt update` reads two of
#   them. When it reads `InRelease` before a deploy and `Packages` after it,
#   the second file is not the one the first states, and apt stops with "Hash
#   Sum mismatch" (#2864). So each `Packages` is also served under its own
#   digest, as `by-hash/SHA256/<digest>` and `by-hash/SHA512/<digest>`, and
#   the tree holds the one of the release before the newest too. An apt whose
#   `InRelease` states `Acquire-By-Hash: yes` asks for that address. It asks
#   for the strongest digest that `Release` states and for no other, which is
#   SHA512 here. A tree with SHA256 alone still fails.
#
#   `release.yml` states the field from the first release after v0.21.2. The
#   protection thus starts one release later, when the `InRelease` that an
#   apt still holds has the field. This script serves the files whatever
#   `Release` states.
#
#   The older `Packages` comes from its own release and not from the live
#   site, so a second deploy of the same release writes the same tree. The
#   release before the newest is the highest lower version in `releases.json`
#   of the served directory, which `tools/site/build-site.sh` writes first.
#   The order of its entries has no meaning, so this script compares versions
#   with the function that `tools/site/release-index.py` sorts by. An index
#   read before the newest release existed gives the same answer. A release
#   that answers 404 for `Packages` was cut with no signing key, and the next
#   older one is tried. When no older release has one, the tree is served
#   without it and one line says so. No index, an index that does not read, an
#   older `Packages` that its own `Release` does not state, and every other
#   answer stop the build.
#
# THE PACKAGE OF THE RELEASE BEFORE IT
#
#   An `apt install` reads the index of the last `apt update` and asks for the
#   package at the path that this index names. A machine that updated before a
#   release thus asks for the older package after it (#2917). So the tree also
#   holds the package that the kept older `Packages` names, at that path and
#   with the SHA-256 that it states. This needs no `Acquire-By-Hash`. It
#   reaches one release back: an index older than that names a package the tree
#   does not have, and `apt update` is the remedy.
#
#   The path must be the one `release.yml` writes for that version, so an older
#   index cannot name the path of the newest package or one outside the pool.
#   An older release that answers 404 for its package stops nothing: the tree
#   is served without the package and one line says so. Every other fault of
#   the older package stops the build, as it does for the newest.
#
# TIME
#
#   The whole script has one deadline, `HEADWATER_APT_DEADLINE` seconds
#   from its start (600 by default). Each try of a download may take at most
#   `HEADWATER_APT_MAX_TIME` seconds (120 by default), and never more than
#   what is left of the deadline. A download is tried at most four times: a
#   transport failure and HTTP 408, 429, 500, 502, 503 and 504 are tried
#   again after one second, and every other answer is final. When the
#   deadline has passed, the next try is not started and the build stops.
#
#   So the worst case is the deadline plus the one-second pauses and the
#   local work: under 11 minutes with the defaults, whatever number of
#   files never answer. The deploy job sets no `timeout-minutes`, so this
#   deadline is what stops a silent server, rather than the six hours
#   GitHub gives a job. `tools/site/fetch-apt-fixtures.sh` holds the bound
#   with two silent files and a ten-second deadline.
#
#   The retries are this script's own loop and not `curl --retry`, because
#   curl's retries each get a full `--max-time` and so multiply it.
#
# Usage: sh tools/site/fetch-apt.sh <served directory>
#
# The served directory holds `releases.json` already. Needs `python3`.
set -eu

out=${1:?usage: fetch-apt.sh <served directory>}
# These two point the script at another server, for a test: the assets of the
# newest release, and the directory that holds `v<version>/` for each release.
base=${HEADWATER_APT_BASE:-https://github.com/headwater-ai/headwater/releases/latest/download}
releases=${HEADWATER_APT_RELEASES:-https://github.com/headwater-ai/headwater/releases/download}
max_time=${HEADWATER_APT_MAX_TIME:-120}
deadline=$(( $(date +%s) + ${HEADWATER_APT_DEADLINE:-600} ))

stage=$(mktemp -d)

# stop WHY — end this build with the deployed site left as it is.
stop() {
    echo "fetch-apt.sh: $1, so this build stops and the deployed site keeps its APT repository" >&2
    rm -rf "$stage"
    exit 1
}

# get NAME DEST [TAG] — download one asset of the newest release, or of the
# release TAG, and print the HTTP status. Four tries at most, each inside the
# deadline. A transport failure on the last try, or a deadline that has
# passed, stops the build.
get() {
    try=1
    from=${3:+$releases/$3}
    what=$1${3:+ of $3}
    while :; do
        left=$(( deadline - $(date +%s) ))
        [ "$left" -gt 0 ] || stop "the deadline passed before $what was downloaded"
        limit=$max_time
        [ "$left" -ge "$limit" ] || limit=$left
        if code=$(curl -sSL --connect-timeout 20 --max-time "$limit" -o "$2" -w '%{http_code}' "${from:-$base}/$1"); then
            case "$code" in
                408 | 429 | 500 | 502 | 503 | 504) ;;
                *) echo "$code"; return 0 ;;
            esac
        fi
        [ "$try" -lt 4 ] || stop "$what could not be downloaded"
        try=$((try + 1))
        sleep 1
    done
}

# states RELEASE PACKAGES — RELEASE carries the SHA-256 of PACKAGES.
states() {
    grep -q " $(sha256sum "$2" | cut -d' ' -f1) .* main/binary-amd64/Packages\$" "$1"
}

# by_digest PACKAGES — serve that file under each digest an apt can ask for.
by_digest() {
    for sum in SHA256 SHA512; do
        dir="$stage/apt/dists/stable/main/binary-amd64/by-hash/$sum"
        mkdir -p "$dir"
        case "$sum" in
            SHA256) cp "$1" "$dir/$(sha256sum "$1" | cut -d' ' -f1)" ;;
            SHA512) cp "$1" "$dir/$(sha512sum "$1" | cut -d' ' -f1)" ;;
        esac
    done
}

# admit FILE SHA256 DEB WHY — stop the build with WHY unless FILE has that
# digest, and stop it when FILE is larger than the site can serve. Cloudflare
# serves one asset of at most 25 MiB. `release.yml` refuses a larger package,
# and this refuses one again, because a larger file fails the deploy rather
# than this build.
admit() {
    [ "$(sha256sum "$1" | cut -d' ' -f1)" = "$2" ] || stop "$4"
    bytes=$(wc -c <"$1")
    [ "$bytes" -le 26214400 ] || stop "$3 is $bytes bytes, over the 25 MiB a site asset may be"
}

code=$(get InRelease "$stage/InRelease")
[ "$code" != 404 ] ||
    stop "the newest release carries no InRelease"
for name in InRelease Release Release.gpg Packages; do
    [ "$name" = InRelease ] || code=$(get "$name" "$stage/$name")
    [ "$code" = 200 ] || stop "$name answered HTTP $code"
done

# The signed text of a clearsigned file: the lines after the blank line that
# ends its armor header, up to the signature, with dash-escaping undone.
awk '
    /^-----BEGIN PGP SIGNATURE-----$/ { exit }
    body { sub(/^- /, ""); print; next }
    armor && /^$/ { body = 1; next }
    /^-----BEGIN PGP SIGNED MESSAGE-----$/ { armor = 1 }
' "$stage/InRelease" >"$stage/InRelease.text"
cmp -s "$stage/InRelease.text" "$stage/Release" ||
    stop "the signed text of InRelease is not Release, so the two came from different releases"
states "$stage/Release" "$stage/Packages" ||
    stop "Release does not carry the SHA-256 of Packages, so the two came from different releases"

path=$(sed -n 's/^Filename: //p' "$stage/Packages" | head -1)
deb=${path##*/}
case "$path" in
    pool/main/h/headwater/headwater_*_amd64.deb) ;;
    *) stop "Packages names \`$path\`, which is not the pool path release.yml writes" ;;
esac
debsum=$(sed -n 's/^SHA256: //p' "$stage/Packages" | head -1)
# The Debian version writes the hyphen of a pre-release as `~`.
version=$(sed -n 's/^Version: //p' "$stage/Packages" | head -1 | tr '~' '-')

# The versions below this one in the index, highest first.
older=$(python3 -c '
import json, runpy, sys
index = runpy.run_path(sys.argv[3])
precedence = index["precedence"]
versions = [entry["version"] for entry in json.load(open(sys.argv[1], encoding="utf-8"))["engine"]]
if not all(index["VERSION"].fullmatch(version) for version in versions):
    sys.exit(1)
newest = precedence(sys.argv[2])
print(" ".join(sorted((v for v in versions if precedence(v) < newest), key=precedence, reverse=True)))
' "$out/releases.json" "$version" "$(dirname "$0")/release-index.py" 2>/dev/null) ||
    stop "$out/releases.json is absent or is not a release index, so nothing says which release came before v$version"

mkdir -p "$stage/apt/dists/stable/main/binary-amd64" "$stage/apt/pool/main/h/headwater"
mv "$stage/InRelease" "$stage/Release" "$stage/Release.gpg" "$stage/apt/dists/stable/"
by_digest "$stage/Packages"
mv "$stage/Packages" "$stage/apt/dists/stable/main/binary-amd64/Packages"
kept=
for before in $older; do
    code=$(get Packages "$stage/older-Packages" "v$before")
    [ "$code" != 404 ] || continue
    [ "$code" = 200 ] || stop "Packages of v$before answered HTTP $code"
    code=$(get Release "$stage/older-Release" "v$before")
    [ "$code" = 200 ] || stop "Release of v$before answered HTTP $code"
    states "$stage/older-Release" "$stage/older-Packages" ||
        stop "Release of v$before does not carry the SHA-256 of its Packages"
    by_digest "$stage/older-Packages"
    kept=$before
    break
done
code=$(get "$deb" "$stage/apt/$path")
[ "$code" = 200 ] || stop "$deb answered HTTP $code"
admit "$stage/apt/$path" "$debsum" "$deb" \
    "Packages does not carry the SHA-256 of $deb, so the two came from different releases"
# The package that the kept older Packages names. It is downloaded beside the
# tree and moved in after its checks, because curl writes the body of a 404.
olddeb=
if [ -n "$kept" ]; then
    # The first hyphen of a pre-release is `~` in the Debian version.
    name="headwater_$(echo "$kept" | sed 's/-/~/')_amd64.deb"
    oldpath=$(sed -n 's/^Filename: //p' "$stage/older-Packages" | head -1)
    [ "$oldpath" = "pool/main/h/headwater/$name" ] ||
        stop "Packages of v$kept names \`$oldpath\`, which is not the pool path release.yml writes for v$kept"
    code=$(get "$name" "$stage/older-deb" "v$kept")
    case "$code" in
        200)
            admit "$stage/older-deb" "$(sed -n 's/^SHA256: //p' "$stage/older-Packages" | head -1)" "$name" \
                "Packages of v$kept does not carry the SHA-256 of $name"
            mv "$stage/older-deb" "$stage/apt/$oldpath"
            olddeb=$name
            ;;
        404) ;;
        *) stop "$name of v$kept answered HTTP $code" ;;
    esac
fi
# The public keyring, when the owner has committed it (HW-DR-0094).
if [ -f site/apt/headwater-archive-keyring.asc ]; then
    cp site/apt/headwater-archive-keyring.asc "$stage/apt/"
fi
rm -rf "$out/apt"
cp -R "$stage/apt" "$out/apt"
rm -rf "$stage"
if [ -n "$kept" ]; then
    echo "fetch-apt.sh: serving the APT repository of the newest release with $deb, and with the Packages of v$kept by its digest${olddeb:+ and $olddeb, the package it names}"
    [ -n "$olddeb" ] ||
        echo "fetch-apt.sh: v$kept carries no $name, so an apt that read the Packages of v$kept gets 404 for its package"
else
    echo "fetch-apt.sh: serving the APT repository of the newest release with $deb"
    echo "fetch-apt.sh: found no release before v$version with a Packages, so the tree holds the one of the newest release alone"
fi
