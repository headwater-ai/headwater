#!/bin/sh
# What holds `tools/site/fetch-apt.sh`.
#
# The script decides whether the site serves an APT repository, and a wrong
# decision either way costs adopters: served files of two releases fail
# `apt update` with "Hash Sum mismatch", and a repository dropped on a
# network error fails it with 404. Each case below serves a release from a
# local HTTP server, runs the script against it through
# `HEADWATER_APT_BASE`, and reads the exit status, the `apt/` it wrote and
# the line it printed. B is the newest release, A and Z are the two
# before it, and the other releases are variants of these. The case
# "InRelease of A with the rest of B" is the one a re-verify of #764 found
# passing.
#
# The script also keeps the `Packages` of the release before the newest one,
# under `by-hash/`, so an `apt update` that holds the older `InRelease` still
# finds the index which that file states (#2864). `HEADWATER_APT_RELEASES`
# points it at the older releases here. The decisive case reads the digests
# out of the `InRelease` of A and looks for them in the served tree of B. The
# `Release` of each fixture states MD5Sum, SHA1, SHA256 and SHA512, as
# `apt-ftparchive` writes them, because apt asks for the strongest one alone:
# a fixture with SHA256 only passes on a tree that apt refuses. Where the
# host has `apt-get` and `gpg`, that apt reads the tree too, unprivileged and
# with its state under the temporary directory. Where it has not, one line
# says that this half did not run.
#
# The script also keeps the package that the older `Packages` names, so an
# `apt install` that follows an update of that index finds it (#2917). The
# decisive case reads `Filename` and `SHA256` out of the `Packages` of A and
# requires that file in the served tree of B, and apt downloads it from there.
# An older release without its package is served and one line says so. Every
# other fault of the older package stops the build.
#
# Last, no pull request runs `release.yml` (HW-PD-0012), so this suite reads
# its text: each `Release` states `Acquire-By-Hash`, and `smoke-apt` installs
# from a repository that only `by-hash/` can serve.
#
# `fetch-apt.sh` verifies no signature. It reads the armor of `InRelease`
# to take the signed text out, and it has no key. So where `gpg` is on the
# host, the releases are signed with a throwaway key and `InRelease` is a
# real clearsigned file. Where it is not, this script writes the armor that
# `gpg --clearsign` writes, around a signature block that is not a
# signature. A pull request runs on a hosted runner, which has `gpg`, so it
# runs the signed form. A push runs on the self-hosted runner when the
# router sends it there, and that runner has no `gpg` and no `sudo` to
# install it, so it runs the armor form. Up to 2026-09-28 every CI run of
# this script used the signed form, because each push was routed to a hosted
# runner. The armor form was run only on a host with `gpg` removed from
# `PATH` (#764). The first line of output says which form ran.
#
# Needs `python3`, `curl` and the coreutils digests, and uses `gpg` and
# `apt-get` when present. It writes only under a temporary directory.

set -u

root=$(cd "$(dirname "$0")/../.." && pwd)
tool="$root/tools/site/fetch-apt.sh"
for need in python3 curl sha256sum; do
    command -v "$need" >/dev/null || { echo "fetch-apt-fixtures.sh: needs \`$need\`" >&2; exit 1; }
done

. "$root/tools/repo/scratch.sh"
scratch=$(mktemp -d) || exit 1
scratch_root "$scratch" || exit 1
server=
silent=
clean() {
    [ -z "$server" ] || kill "$server" 2>/dev/null
    [ -z "$silent" ] || kill "$silent" 2>/dev/null
    scratch_rm "$scratch"
}
trap clean EXIT HUP INT TERM

passed=0
failed=0

# Each release is signed, as `release.yml` attaches it: the package and four
# metadata files, flat, in $scratch/rel/NAME.
if command -v gpg >/dev/null; then
    signer=gpg
    export GNUPGHOME="$scratch/gpg"
    mkdir -m 0700 "$GNUPGHOME"
    gpg --batch --quiet --passphrase '' --quick-gen-key "fixture <fixture@invalid>" ed25519 sign never 2>/dev/null
else
    signer=armor
fi

# sign RELEASE-FILE DIR — write DIR/InRelease and DIR/Release.gpg.
sign() {
    if [ "$signer" = gpg ]; then
        gpg --batch --yes --clearsign -o "$2/InRelease" "$1"
        gpg --batch --yes --armor --detach-sign -o "$2/Release.gpg" "$1"
        return
    fi
    # The shape of RFC 4880 section 7: an armor header, a blank line, the
    # text with every line that opens with a dash escaped as `- `, and the
    # signature block. The block holds no signature, and nothing here reads
    # one.
    {
        printf -- '-----BEGIN PGP SIGNED MESSAGE-----\nHash: SHA512\n\n'
        sed 's/^-/- -/' "$1"
        printf -- '-----BEGIN PGP SIGNATURE-----\n\nbm90IGEgc2lnbmF0dXJl\n-----END PGP SIGNATURE-----\n'
    } >"$2/InRelease"
    printf -- '-----BEGIN PGP SIGNATURE-----\n\nbm90IGEgc2lnbmF0dXJl\n-----END PGP SIGNATURE-----\n' >"$2/Release.gpg"
}

# release NAME VERSION — a release whose package is one line of text.
release() {
    mkdir -p "$scratch/rel/$1"
    printf 'a package of %s\n' "$2" >"$scratch/rel/$1/headwater_$2_amd64.deb"
    describe "$scratch/rel/$1" "$2" "headwater_$2_amd64.deb"
}
# describe DIR VERSION FILENAME — write the four metadata files for the
# package in DIR that FILENAME ends with. FILENAME is what `Packages` states
# below `pool/main/h/headwater/`. With `by_hash_field=no`, the Release states no
# `Acquire-By-Hash`, as every release up to v0.21.2.
by_hash_field=yes
describe() {
    dir=$1
    deb=${3##*/}
    {
        printf 'Package: headwater\nVersion: %s\nArchitecture: amd64\n' "$2"
        printf 'Maintainer: fixture <fixture@invalid>\nDescription: a fixture\n'
        printf 'Filename: pool/main/h/headwater/%s\n' "$3"
        printf 'Size: %s\nSHA256: %s\n\n' "$(wc -c <"$dir/$deb" | tr -d ' ')" "$(sha256sum "$dir/$deb" | cut -d' ' -f1)"
    } >"$dir/Packages"
    {
        printf 'Suite: stable\nCodename: stable\nComponents: main\nArchitectures: amd64\n'
        # A line that opens with a dash, so the clearsign escapes it and the
        # script must undo the escape.
        printf -- '-Note: dash-escaped in InRelease\n'
        printf 'Date: %s\n' "$(LC_ALL=C date -u '+%a, %d %b %Y %H:%M:%S +0000')"
        [ "$by_hash_field" = no ] || printf 'Acquire-By-Hash: yes\n'
        for section in MD5Sum:md5sum SHA1:sha1sum SHA256:sha256sum SHA512:sha512sum; do
            printf '%s:\n %s %s main/binary-amd64/Packages\n' "${section%%:*}" \
                "$("${section##*:}" "$dir/Packages" | cut -d' ' -f1)" "$(wc -c <"$dir/Packages" | tr -d ' ')"
        done
    } >"$dir/Release"
    sign "$dir/Release" "$dir"
}
release Z 0.3.0
release A 0.4.0
release B 0.5.0
release rc 0.5.0~rc.1
release dashed 0.5.0~rc-1
release nine 0.4.9
release ten 0.4.10
release far 0.10.0
by_hash_field=no
release fieldless 0.5.0
by_hash_field=yes

# The older releases, each under its tag as GitHub serves them. In `older`
# every one carries its metadata. In `cut-unsigned` v0.4.0 has none, as a
# release cut with no signing key. In `none-signed` no release has any. In
# `torn` the Packages of v0.4.0 is not the one its Release states, and in
# `torn-release` it has no Release.
older_release() {
    mkdir -p "$scratch/rel/$1/v$2"
    cp "$scratch/rel/$3/"* "$scratch/rel/$1/v$2/"
}
for set in older cut-unsigned torn torn-release forbidden \
    no-package other-package forbidden-package failing-package climbing names-newest full oversize; do
    older_release "$set" 0.3.0 Z
    older_release "$set" 0.4.0 A
    older_release "$set" 0.5.0 B
done
# Under its own tag, so a script that does not find the pre-release in the
# index takes it for the release before itself.
older_release older 0.5.0-rc.1 rc
older_release older 0.5.0-rc-1 dashed
# Versions whose order as text is not their order as versions: v0.10.0 is
# later than v0.5.0, and v0.4.10 is later than v0.4.9.
older_release later 0.10.0 far
older_release later 0.4.0 A
older_release two-digit 0.4.9 nine
older_release two-digit 0.4.10 ten
mkdir -p "$scratch/rel/none-signed"
rm "$scratch/rel/cut-unsigned/v0.4.0/"*Release* "$scratch/rel/cut-unsigned/v0.4.0/Packages"
cp "$scratch/rel/Z/Packages" "$scratch/rel/torn/v0.4.0/Packages"
rm "$scratch/rel/torn-release/v0.4.0/Release"
# The older packages that are not what the older `Packages` states. The
# `Release` of each set states its `Packages`, so the package alone is wrong.
# The server answers 403 and 503 for those of `forbidden-package` and
# `failing-package`.
rm "$scratch/rel/no-package/v0.4.0/headwater_0.4.0_amd64.deb"
echo "another package" >"$scratch/rel/other-package/v0.4.0/headwater_0.4.0_amd64.deb"
describe "$scratch/rel/climbing/v0.4.0" 0.4.0 headwater_/../../headwater/headwater_0.4.0_amd64.deb
# The older release carries a package under the name of the newest one, so a
# script that takes the path as it is writes over the newest package.
echo "not the newest package" >"$scratch/rel/names-newest/v0.4.0/headwater_0.5.0_amd64.deb"
describe "$scratch/rel/names-newest/v0.4.0" 0.4.0 headwater_0.5.0_amd64.deb
# The largest asset that Cloudflare serves, and one byte more.
truncate -s 26214400 "$scratch/rel/full/v0.4.0/headwater_0.4.0_amd64.deb"
describe "$scratch/rel/full/v0.4.0" 0.4.0 headwater_0.4.0_amd64.deb
truncate -s 26214401 "$scratch/rel/oversize/v0.4.0/headwater_0.4.0_amd64.deb"
describe "$scratch/rel/oversize/v0.4.0" 0.4.0 headwater_0.4.0_amd64.deb
release oversize-newest 0.5.0
truncate -s 26214401 "$scratch/rel/oversize-newest/headwater_0.5.0_amd64.deb"
describe "$scratch/rel/oversize-newest" 0.5.0 headwater_0.5.0_amd64.deb

# index NAME VERSION... — a release index as `release-index.py` writes it,
# with the highest version first.
index() {
    python3 -c '
import json, sys
print(json.dumps({"format": 1, "engine": [{"version": v, "targets": {}} for v in sys.argv[1:]], "packages": {}}))
' $(printf '%s\n' "$@" | sed 1d) >"$scratch/$1.json"
}
index whole 0.5.0 0.4.0 0.3.0
index first 0.5.0
index shuffled 0.3.0 0.5.0 0.4.0
index late 0.4.0 0.3.0
index early 0.6.0 0.5.0 0.4.0 0.3.0
index later 0.10.0 0.5.0 0.4.0
index two-digit 0.5.0 0.4.10 0.4.9
index after-rc 0.5.0 0.5.0-rc.1 0.4.0
index after-dashed 0.5.0 0.5.0-rc-1 0.4.0
index of-rc 0.5.0-rc.1 0.4.0 0.3.0
index traversal 0.5.0 0.4.0-x/../../older/v0.4.0
echo "<html>not an index</html>" >"$scratch/html.json"
echo '{"format": 1}' >"$scratch/no-engine.json"

# mix NAME FROM-A... — release B with the named files taken from release A.
mix() {
    name=$1
    shift
    mkdir -p "$scratch/rel/$name"
    cp "$scratch/rel/B/"* "$scratch/rel/$name/"
    for file in "$@"; do
        case "$file" in
            deb) rm "$scratch/rel/$name/headwater_0.5.0_amd64.deb"
                 cp "$scratch/rel/A/headwater_0.4.0_amd64.deb" "$scratch/rel/$name/headwater_0.5.0_amd64.deb" ;;
            *) cp "$scratch/rel/A/$file" "$scratch/rel/$name/$file" ;;
        esac
    done
}
mix inrelease-of-a InRelease
mix packages-of-a Packages
mix package-of-a deb
mkdir -p "$scratch/rel/unsigned"
cp "$scratch/rel/B/"* "$scratch/rel/unsigned/"
rm "$scratch/rel/unsigned/InRelease"
# The shape of a taxonomy release: one zip and none of the APT files. When
# one of these became GitHub's "latest" release, `releases/latest/download`
# answered 404 for every APT file, and a deploy served no `apt/` (#1449).
mkdir -p "$scratch/rel/taxonomy-only"
echo "a taxonomy archive" >"$scratch/rel/taxonomy-only/headwater-standard-4.13.0.zip"
mkdir -p "$scratch/rel/no-release"
cp "$scratch/rel/B/"* "$scratch/rel/no-release/"
rm "$scratch/rel/no-release/Release"
mkdir -p "$scratch/rel/slow"
cp "$scratch/rel/B/"* "$scratch/rel/slow/"

# One server for every release, and one that accepts and never answers.
# Under `slow/` the server answers InRelease and Release, and holds the
# request for Release.gpg and for Packages open without a byte: two files
# that never answer on a server that does.
port=$(python3 -c 'import socket; s=socket.socket(); s.bind(("127.0.0.1",0)); print(s.getsockname()[1])')
python3 -c '
import functools, http.server, sys, time
class Handler(http.server.SimpleHTTPRequestHandler):
    def do_GET(self):
        if self.path in ("/slow/Release.gpg", "/slow/Packages"):
            time.sleep(3600)
        if self.path == "/forbidden/v0.4.0/Packages":
            return self.send_error(403)
        if self.path == "/forbidden-package/v0.4.0/headwater_0.4.0_amd64.deb":
            return self.send_error(403)
        if self.path == "/failing-package/v0.4.0/headwater_0.4.0_amd64.deb":
            return self.send_error(503)
        return super().do_GET()
    def log_message(self, *args):
        pass
http.server.ThreadingHTTPServer.daemon_threads = True
http.server.ThreadingHTTPServer(("127.0.0.1", int(sys.argv[1])),
    functools.partial(Handler, directory=sys.argv[2])).serve_forever()
' "$port" "$scratch/rel" >/dev/null 2>&1 &
server=$!
silent_port=$(python3 -c 'import socket; s=socket.socket(); s.bind(("127.0.0.1",0)); print(s.getsockname()[1])')
python3 -c '
import socket, sys, time
s = socket.socket(); s.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
s.bind(("127.0.0.1", int(sys.argv[1]))); s.listen(8)
held = []
while True:
    held.append(s.accept()[0])
' "$silent_port" &
silent=$!
for _ in 1 2 3 4 5 6 7 8 9 10; do
    curl -s -o /dev/null "http://127.0.0.1:$port/" && break
    sleep 0.3
done

# case NAME BASE WANT-STATUS WANT-FILES REQUIRED-TEXT
# The script copies `site/apt/headwater-archive-keyring.asc` from the
# directory it runs in, so each case runs in `$tree`, an empty checkout of
# its own, never in `$root`. Run in `$root`, the case would count the keyring
# this repository commits, and its answer would change with that commit.
tree="$scratch/tree"
mkdir -p "$tree"
# `$index` names the release index of the served directory, and `none` leaves
# it out. `$older` is the address of the older releases.
index=whole
older="http://127.0.0.1:$port/older"
case_() {
    out="$scratch/out-$1"
    mkdir -p "$out"
    [ "$index" = none ] || cp "$scratch/$index.json" "$out/releases.json"
    (cd "$tree" && HEADWATER_APT_BASE="$2" HEADWATER_APT_RELEASES="$older" HEADWATER_APT_MAX_TIME=3 HEADWATER_APT_DEADLINE="${deadline:-600}" sh "$tool" "$out" >"$out.log" 2>&1)
    got=$?
    files=none
    [ -d "$out/apt" ] && files=$(find "$out/apt" -type f | wc -l | tr -d ' ')
    if [ "$got" = "$3" ] && [ "$files" = "$4" ] && grep -qF -- "$5" "$out.log"; then
        passed=$((passed + 1))
        echo "  ok    $1"
    else
        failed=$((failed + 1))
        echo "  FAIL  $1: exit $got (want $3), apt files $files (want $4)"
        sed 's/^/          /' "$out.log"
    fi
}

base="http://127.0.0.1:$port"
echo "fetch-apt.sh, with InRelease written by $signer"
case_ "one signed release is served whole" "$base/B" 0 10 "serving the APT repository"
case_ "and apt finds each file where Packages and Release say" "$base/B" 0 10 "headwater_0.5.0_amd64.deb"
[ -f "$scratch/out-and apt finds each file where Packages and Release say/apt/pool/main/h/headwater/headwater_0.5.0_amd64.deb" ] &&
    [ -f "$scratch/out-and apt finds each file where Packages and Release say/apt/dists/stable/main/binary-amd64/Packages" ] &&
    cmp -s "$scratch/out-and apt finds each file where Packages and Release say/apt/dists/stable/InRelease" "$scratch/rel/B/InRelease" &&
    { passed=$((passed + 1)); echo "  ok      at the pool and dists paths, InRelease unchanged"; } ||
    { failed=$((failed + 1)); echo "  FAIL    at the pool and dists paths, InRelease unchanged"; }
mkdir -p "$tree/site/apt"
echo "a public keyring" >"$tree/site/apt/headwater-archive-keyring.asc"
case_ "a committed keyring is served beside the release" "$base/B" 0 11 "serving the APT repository"
cmp -s "$scratch/out-a committed keyring is served beside the release/apt/headwater-archive-keyring.asc" "$tree/site/apt/headwater-archive-keyring.asc" &&
    { passed=$((passed + 1)); echo "  ok      at apt/headwater-archive-keyring.asc, unchanged"; } ||
    { failed=$((failed + 1)); echo "  FAIL    at apt/headwater-archive-keyring.asc, unchanged"; }
rm "$tree/site/apt/headwater-archive-keyring.asc"

# ok NAME COMMAND... — one row for a condition of the case before it.
ok() {
    name=$1
    shift
    if "$@" >/dev/null 2>&1; then
        passed=$((passed + 1)); echo "  ok      $name"
    else
        failed=$((failed + 1)); echo "  FAIL    $name"
    fi
}
fails() { ! "$@"; }
packages=dists/stable/main/binary-amd64
# stated INRELEASE SECTION — the digest that the file states for Packages.
stated() {
    awk -v section="$2:" '
        /^[^ ]/ { on = ($0 == section) }
        on && $3 == "main/binary-amd64/Packages" { print $1 }
    ' "$1"
}
# holds TREE RELEASE — the tree serves the Packages of that release under each
# digest apt can ask for, read from the InRelease of that release.
holds() {
    for section in SHA256 SHA512; do
        digest=$(stated "$scratch/rel/$2/InRelease" "$section")
        [ -n "$digest" ] || return 1
        cmp "$scratch/rel/$2/Packages" "$1/$packages/by-hash/$section/$digest" || return 1
    done
}
# installs TREE RELEASE — the tree holds the package of that release at the
# path and with the SHA-256 that the Packages of that release states.
installs() {
    at=$(sed -n 's/^Filename: //p' "$scratch/rel/$2/Packages")
    digest=$(sed -n 's/^SHA256: //p' "$scratch/rel/$2/Packages")
    [ -n "$at" ] && [ -n "$digest" ] || return 1
    [ "$(sha256sum <"$1/$at" | cut -d' ' -f1)" = "$digest" ] || return 1
    cmp "$scratch/rel/$2/${at##*/}" "$1/$at"
}

# The decisive case. A client holds the InRelease of A, and the site already
# serves B (#2864).
case_ "an old InRelease finds its Packages in the tree of the new release" "$base/B" 0 10 "with the Packages of v0.4.0"
served="$scratch/out-an old InRelease finds its Packages in the tree of the new release"
ok "under the SHA256 and the SHA512 that the InRelease of A states" holds "$served/apt" A
ok "and the InRelease of B finds its own there too" holds "$served/apt" B
ok "and the plain name is the Packages of B" cmp "$served/apt/$packages/Packages" "$scratch/rel/B/Packages"
ok "and the package that the Packages of A names is there, with its SHA-256" installs "$served/apt" A
ok "and the package that the Packages of B names is there too" installs "$served/apt" B
ok "and no line says that the tree omits a package" fails grep -q 'omits the package' "$served.log"
ok "and the last line names both packages" grep -q 'headwater_0\.5\.0_amd64\.deb.*headwater_0\.4\.0_amd64\.deb' "$served.log"

# The same question, put to apt. `apt_get NAME VERB...` runs on the tree under
# $scratch/rel/NAME, and keeps the state of that name between two calls. The second tree has no by-hash/SHA512, which is what a
# site that wrote SHA256 alone would serve, and apt has to refuse it, or the
# first answer says nothing.
apt_get() {
    from=$1
    shift
    r="$scratch/apt-$from"
    mkdir -p "$r/state/lists/partial" "$r/cache/archives/partial" "$r/parts"
    : >"$r/status"
    echo "deb [arch=amd64 signed-by=$scratch/key.gpg] $base/$from stable main" >"$r/list"
    (cd "$r" && timeout 60 apt-get -o APT::Architecture=amd64 -o Dir::State="$r/state" -o Dir::Cache="$r/cache" -o Dir::State::status="$r/status" \
        -o Dir::Etc::SourceList="$r/list" -o Dir::Etc::SourceParts="$r/parts" -o APT::Sandbox::User= \
        -o APT::Update::Post-Invoke::= -o Acquire::Languages=none -o Acquire::http::Proxy=false \
        -o Acquire::Retries=0 "$@" >"$r.log" 2>&1)
}
if [ "$signer" = gpg ] && command -v apt-get >/dev/null; then
    gpg --batch --export >"$scratch/key.gpg"
    for mixed in mixed mixed-sha256 mixed-bare; do
        cp -R "$served/apt" "$scratch/rel/$mixed"
        cp "$scratch/rel/A/InRelease" "$scratch/rel/$mixed/dists/stable/InRelease"
    done
    scratch_rm "$scratch/rel/mixed-sha256/$packages/by-hash/SHA512"
    rm "$scratch/rel/mixed-bare/pool/main/h/headwater/headwater_0.4.0_amd64.deb"
    ok "and apt-get update accepts that tree with the InRelease of A" apt_get mixed update
    ok "and it reads the version of A" grep -rqx 'Version: 0.4.0' "$scratch/apt-mixed/state/lists"
    ok "and it refuses the same tree with no by-hash/SHA512" fails apt_get mixed-sha256 update
    ok "with a hash mismatch" grep -q 'Hash Sum mismatch\|unexpected size' "$scratch/apt-mixed-sha256.log"
    ok "and after the update to the index of A, apt-get downloads the package" apt_get mixed download headwater
    ok "which is the package of A" cmp "$scratch/apt-mixed/headwater_0.4.0_amd64.deb" "$scratch/rel/A/headwater_0.4.0_amd64.deb"
    ok "a tree with no package of A passes the same update" apt_get mixed-bare update
    ok "and fails the same download" fails apt_get mixed-bare download headwater
    ok "with a 404" grep -q '404 ' "$scratch/apt-mixed-bare.log"
else
    echo "  --      no \`apt-get\` or no \`gpg\` here, so no apt read that tree in this run"
fi

# Each deploy of `main` builds the tree again, with no new release.
cp -R "$served/apt" "$scratch/first-build"
case_ "an old InRelease finds its Packages in the tree of the new release" "$base/B" 0 10 "with the Packages of v0.4.0"
ok "after a second build of the same release, which serves the same tree" diff -r "$scratch/first-build" "$served/apt"

# Which release is the one before.
case_ "a newest release with no Acquire-By-Hash is served" "$base/fieldless" 0 10 "with the Packages of v0.4.0"
index=late
case_ "an index with no entry for the newest release gives its highest version" "$base/B" 0 10 "with the Packages of v0.4.0"
index=early
case_ "an index with a later release gives the version below the newest one served" "$base/B" 0 10 "with the Packages of v0.4.0"
index=shuffled
case_ "the order of the entries in the index has no meaning" "$base/B" 0 10 "with the Packages of v0.4.0"
index=of-rc
case_ "a pre-release is found in the index under its hyphen" "$base/rc" 0 10 "with the Packages of v0.4.0"
ok "and it keeps the Packages of the release before it" holds "$scratch/out-a pre-release is found in the index under its hyphen/apt" A
index=later
older="$base/later"
case_ "v0.10.0 is later than v0.5.0, so it is not the release before" "$base/B" 0 10 "with the Packages of v0.4.0"
ok "and the Packages of v0.4.0 is served by digest" holds "$scratch/out-v0.10.0 is later than v0.5.0, so it is not the release before/apt" A
index=two-digit
older="$base/two-digit"
case_ "v0.4.10 is the release before v0.5.0, and v0.4.9 is not" "$base/B" 0 10 "with the Packages of v0.4.10"
ok "and the Packages of v0.4.10 is served by digest" holds "$scratch/out-v0.4.10 is the release before v0.5.0, and v0.4.9 is not/apt" ten
ok "with its package" installs "$scratch/out-v0.4.10 is the release before v0.5.0, and v0.4.9 is not/apt" ten
index=whole
older="$base/cut-unsigned"
case_ "a release before it with no Packages gives way to the one before that" "$base/B" 0 10 "with the Packages of v0.3.0"
ok "whose Packages is served by digest" holds "$scratch/out-a release before it with no Packages gives way to the one before that/apt" Z
ok "with its package, although v0.4.0 has one" installs "$scratch/out-a release before it with no Packages gives way to the one before that/apt" Z
older="$base/none-signed"
case_ "no older release with a Packages: the newest one is served" "$base/B" 0 7 "found no release before v0.5.0 with a Packages"
older="$base/older"
index=first
case_ "no older release in the index: the newest one is served" "$base/B" 0 7 "found no release before v0.5.0 with a Packages"
index=after-rc
case_ "a pre-release before the newest release is kept" "$base/B" 0 10 "with the Packages of v0.5.0-rc.1"
ok "with its package, under the tilde of its Debian version" installs "$scratch/out-a pre-release before the newest release is kept/apt" rc
index=after-dashed
case_ "a pre-release with a second hyphen is kept" "$base/B" 0 10 "with the Packages of v0.5.0-rc-1"
ok "with its package, where the first hyphen alone is a tilde" installs "$scratch/out-a pre-release with a second hyphen is kept/apt" dashed
index=whole
older="$base/full"
case_ "an older package of exactly 25 MiB is served" "$base/B" 0 10 "with the Packages of v0.4.0"

# An older release that does not carry its package stops nothing. The body of
# the 404 is not served in its place, and the tree goes back no further.
older="$base/no-package"
case_ "an older package that is missing stops no build" "$base/B" 0 9 "found no headwater_0.4.0_amd64.deb in v0.4.0"
served="$scratch/out-an older package that is missing stops no build"
ok "and one line says so" [ "$(grep -c 'found no' "$served.log")" = 1 ]
ok "and nothing is at its path" [ ! -e "$served/apt/pool/main/h/headwater/headwater_0.4.0_amd64.deb" ]
ok "and the Packages that names it is still served by digest" holds "$served/apt" A
ok "and the newest package is there" installs "$served/apt" B
older="$base/older"

# Every other answer stops the build.
index=none
case_ "a served directory with no release index stops the build" "$base/B" 1 none "releases.json is absent or is not a release index"
index=html
case_ "a release index that is not JSON stops the build" "$base/B" 1 none "releases.json is absent or is not a release index"
index=no-engine
case_ "a release index with no engine stream stops the build" "$base/B" 1 none "releases.json is absent or is not a release index"
index=traversal
case_ "a version in the index that is not a version stops the build" "$base/B" 1 none "releases.json is absent or is not a release index"
index=whole
older="$base/torn"
case_ "an older Packages that its Release does not state stops the build" "$base/B" 1 none "Release of v0.4.0 does not carry the SHA-256 of its Packages"
older="$base/torn-release"
case_ "an older Packages with no Release stops the build" "$base/B" 1 none "Release of v0.4.0 answered HTTP 404"
older="$base/forbidden"
case_ "an older Packages that answers 403 stops the build" "$base/B" 1 none "Packages of v0.4.0 answered HTTP 403"
older="$base/other-package"
case_ "an older package that its Packages does not state stops the build" "$base/B" 1 none "Packages of v0.4.0 does not carry the SHA-256 of headwater_0.4.0_amd64.deb"
older="$base/forbidden-package"
case_ "an older package that answers 403 stops the build" "$base/B" 1 none "headwater_0.4.0_amd64.deb of v0.4.0 answered HTTP 403"
older="$base/failing-package"
case_ "an older package that cannot be downloaded stops the build" "$base/B" 1 none "headwater_0.4.0_amd64.deb of v0.4.0 could not be downloaded"
ok "and nothing runs after that line" [ "$(wc -l <"$scratch/out-an older package that cannot be downloaded stops the build.log")" -eq 1 ]
older="$base/climbing"
case_ "an older Packages whose path climbs stops the build" "$base/B" 1 none "Packages of v0.4.0 names \`pool/main/h/headwater/headwater_/../../headwater/headwater_0.4.0_amd64.deb\`"
older="$base/names-newest"
case_ "an older Packages that names the newest package stops the build" "$base/B" 1 none "Packages of v0.4.0 names \`pool/main/h/headwater/headwater_0.5.0_amd64.deb\`"
older="$base/oversize"
case_ "an older package over 25 MiB stops the build" "$base/B" 1 none "headwater_0.4.0_amd64.deb is 26214401 bytes"
older="$base/older"
case_ "a newest package over 25 MiB stops the build" "$base/oversize-newest" 1 none "headwater_0.5.0_amd64.deb is 26214401 bytes"
older="http://127.0.0.1:1"
case_ "older releases that nobody can reach stop the build" "$base/B" 1 none "Packages of v0.4.0 could not be downloaded"
older="http://127.0.0.1:$silent_port"
deadline=5
start=$(date +%s)
case_ "an older download that never answers stops the build at the deadline" "$base/B" 1 none "the deadline passed before Packages of v0.4.0"
took=$(( $(date +%s) - start ))
deadline=
ok "in ${took}s against a deadline of 5s" [ "$took" -le 8 ]
older="$base/older"

case_ "a newest release with no InRelease stops the build and serves nothing" "$base/unsigned" 1 none "the newest release carries no InRelease, so this build stops"
case_ "a taxonomy release as the newest release stops the build" "$base/taxonomy-only" 1 none "the newest release carries no InRelease, so this build stops"
case_ "InRelease of one release with the rest of another stops the build" "$base/inrelease-of-a" 1 none "the signed text of InRelease is not Release"
case_ "Packages of one release with the rest of another stops the build" "$base/packages-of-a" 1 none "Release does not carry the SHA-256 of Packages"
case_ "a package of one release with the rest of another stops the build" "$base/package-of-a" 1 none "Packages does not carry the SHA-256"
case_ "a missing Release stops the build rather than serving nothing" "$base/no-release" 1 none "Release answered HTTP 404"
case_ "a server nobody can reach stops the build" "http://127.0.0.1:1" 1 none "InRelease could not be downloaded"
start=$(date +%s)
case_ "a server that never answers stops the build" "http://127.0.0.1:$silent_port" 1 none "InRelease could not be downloaded"
took=$(( $(date +%s) - start ))
# Three seconds a try, four tries, and a one-second pause between them.
if [ "$took" -le 20 ]; then
    passed=$((passed + 1)); echo "  ok      and gives up in ${took}s, not at the platform timeout"
else
    failed=$((failed + 1)); echo "  FAIL    and gives up in ${took}s"
fi

# The whole script answers to one deadline, however many files never
# answer. With a ten-second deadline, two silent files may not take the
# script past it by more than a pause and the local work. Tries that each
# got a full timeout, as `curl --retry` gives them, would take 19 seconds a
# file and fail this case.
deadline=10
start=$(date +%s)
case_ "two files that never answer stop the build at the deadline" "$base/slow" 1 none "the deadline passed before"
took=$(( $(date +%s) - start ))
deadline=
if [ "$took" -le 13 ]; then
    passed=$((passed + 1)); echo "  ok      in ${took}s against a deadline of 10s"
else
    failed=$((failed + 1)); echo "  FAIL    in ${took}s against a deadline of 10s"
fi

# by_hash_workflow FILE — one line for each thing `release.yml` lacks, and
# nothing for a file that holds. Comments are dropped and a continued command
# is one line, because the shell reads it so.
by_hash_workflow() {
    grep -v '^ *#' "$1" | sed -e ':a' -e '/\\$/{N;s/\\\n//;ba' -e '}' >"$scratch/joined"
    calls=$(grep -c 'apt-ftparchive .* release ' "$scratch/joined")
    [ "$calls" -ge 2 ] || echo "only $calls calls of apt-ftparchive write a Release"
    grep 'apt-ftparchive .* release ' "$scratch/joined" | grep -v -- ' -o APT::FTPArchive::Release::Acquire-By-Hash=yes ' |
        sed 's/.*/a Release states no Acquire-By-Hash/'
    sed -n '/^  package-deb:$/,/^  smoke-apt:$/p' "$scratch/joined" >"$scratch/package-deb"
    grep -q 'for case in .*\bby-hash\b' "$scratch/package-deb" || echo "package-deb makes no by-hash repository"
    sed -n '/^  smoke-apt:$/,/^  gate:$/p' "$scratch/joined" >"$scratch/smoke-apt"
    for verb in update 'install -y headwater'; do
        grep -q "^ *apt_case by-hash $verb\$" "$scratch/smoke-apt" || echo "smoke-apt runs no \`$verb\` on the by-hash repository"
    done
}
# workflow NAME WANT FILE
workflow() {
    said=$(by_hash_workflow "$3")
    if [ "$said" = "$2" ]; then
        passed=$((passed + 1)); echo "  ok    $1"
    else
        failed=$((failed + 1)); echo "  FAIL  $1: want \`$2\`, got \`$said\`"
    fi
}
release_yml="$root/.github/workflows/release.yml"
echo "release.yml"
workflow "each Release states Acquire-By-Hash, and smoke-apt installs through by-hash" "" "$release_yml"
field=' -o APT::FTPArchive::Release::Acquire-By-Hash=yes'
for nth in 1 2; do
    awk -v field="$field" -v nth="$nth" '
        (at = index($0, field)) && ++seen == nth { $0 = substr($0, 1, at - 1) substr($0, at + length(field)) }
        { print }
    ' "$release_yml" >"$scratch/field-$nth.yml"
    workflow "the field removed from call $nth is red" "a Release states no Acquire-By-Hash" "$scratch/field-$nth.yml"
done
sed '/^ *apt_case by-hash install/d' "$release_yml" >"$scratch/no-install.yml"
workflow "a smoke-apt that does not install from by-hash is red" \
    "smoke-apt runs no \`install -y headwater\` on the by-hash repository" "$scratch/no-install.yml"

echo
echo "$passed passed, $failed failed"
[ "$failed" -eq 0 ]
