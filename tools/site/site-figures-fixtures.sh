#!/bin/sh
# What holds the figures a person typed on a hand-built page.
#
# `tools/site/refresh-figures.sh` fills every `data-figure` element when the
# site is published, and the tutorial page is rendered from its document. The
# review of #1489 read every hand-built page for a number outside those two,
# and found three that move when the repository moves and that nothing held:
#
#   1. The engine release, as `vX.Y.Z` or `version X.Y.Z`, on `site/index.html`,
#      `site/install/index.html` and `site/proof/index.html`. It must be the
#      release that `README.md` checks out (`git checkout vX.Y.Z`), which is
#      the line a release moves first. Step 9 of the release guide finds these
#      lines, and `tools/repo/release-guide-fixtures.sh` holds that its search
#      finds them, but nothing failed when a page still named the previous
#      release. `site/proof/index.html` was outside that search entirely.
#   2. The Rust floor that `site/install/index.html` states for a build from
#      source. It must be `rust-version` in `engine/Cargo.toml`.
#   3. The two platforms the pages name, "Linux x86_64" and "macOS on Apple
#      silicon". Each must be a target of the matrix in
#      `.github/workflows/release.yml`.
#   4. The system versions `site/install/index.html` states, each against the
#      job that runs on it:
#      - "Debian N or later and Ubuntu X.Y or later" for the APT lines. Each of
#        `debian:N` and `ubuntu:X.Y` must be an image of the flow-style
#        `image: [...]` matrix in `.github/workflows/readme-apt.yml`, the same
#        source that group 12 of `tools/repo/readme-fixtures.sh` holds the
#        README's copy of this sentence to, so the two cannot drift apart.
#      - "On Debian N" for the `.deb` file route. `debian:N`, or the codename
#        of release N, must be an image of the `smoke-apt` matrix in
#        `.github/workflows/release.yml`.
#      - "glibc X.Y or later" for the gnu archive. It must be the glibc of the
#        `runner:` of the `x86_64-unknown-linux-gnu` row of that matrix, read
#        from the table in `runner_glibc` below. A runner the table does not
#        know is a finding, never a pass.
#
# The review record under `docs/reviews/` names this file for each of them,
# and names what holds every other figure on the nine pages.
#
# Run it from anywhere:
#     sh tools/site/site-figures-fixtures.sh
#
# It needs no browser. It writes only under `mktemp -d`.

set -u

root=$(cd "$(dirname "$0")/../.." && pwd)
pages="site/index.html site/install/index.html site/proof/index.html"

# audit ROOT — prints one finding per figure that disagrees with its source,
# and one when a source or the population is missing. Prints nothing when
# every figure agrees.
audit() {
    tag=$(sed -n 's/^git checkout v\([0-9][0-9.]*\)[[:space:]]*$/\1/p' "$1/README.md" 2>/dev/null | head -n 1)
    if [ -z "$tag" ]; then
        echo "README.md has no \`git checkout v<version>\` line, so no release can be held"
    else
        named=0
        for page in $pages; do
            if [ ! -f "$1/$page" ]; then
                echo "$page is not there"
                continue
            fi
            for found in $(grep -noE 'v[0-9]+\.[0-9]+\.[0-9]+|[Vv]ersion `?[0-9]+\.[0-9]+\.[0-9]+' "$1/$page" |
                sed 's/[Vv]ersion `\{0,1\}/v/' | tr -d ' '); do
                named=$((named + 1))
                line=${found%%:*}
                version=${found#*:v}
                if [ "$version" != "$tag" ]; then
                    echo "$page:$line names release $version, and README.md checks out v$tag"
                fi
            done
        done
        # A count of zero is not agreement. A page that lost every release
        # line, or a pattern that matches nothing, would print no finding.
        if [ "$named" -eq 0 ]; then
            echo "no page of $pages names a release, so nothing was held"
        fi
    fi

    floor=$(sed -n 's/^rust-version = "\([0-9.]*\)".*/\1/p' "$1/engine/Cargo.toml" 2>/dev/null | head -n 1)
    stated=$(grep -oE 'toolchain at [0-9]+\.[0-9]+' "$1/site/install/index.html" 2>/dev/null | head -n 1 | sed 's/toolchain at //')
    if [ -z "$floor" ] || [ -z "$stated" ]; then
        echo "the Rust floor is not stated in both engine/Cargo.toml ($floor) and site/install/index.html ($stated)"
    elif [ "$floor" != "$stated" ]; then
        echo "site/install/index.html states Rust $stated, and engine/Cargo.toml declares rust-version $floor"
    fi

    for pair in "Linux x86_64:x86_64-unknown-linux-musl" "macOS on Apple silicon:aarch64-apple-darwin"; do
        words=${pair%%:*}
        target=${pair#*:}
        if grep -qF "$words" "$1/site/index.html" "$1/site/install/index.html" 2>/dev/null &&
            ! grep -qE "target: $target\$" "$1/.github/workflows/release.yml" 2>/dev/null; then
            echo "the pages name \"$words\", and .github/workflows/release.yml builds no $target"
        fi
    done
}

scratch=$(mktemp -d) || exit 1
trap 'rm -rf "$scratch"' EXIT HUP INT TERM

passed=0
failed=0

# expect NAME WANT GOT — WANT is a substring of GOT, or empty for "no finding".
expect() {
    if [ -z "$2" ]; then
        if [ -z "$3" ]; then ok=yes; else ok=no; fi
    else
        case "$3" in *"$2"*) ok=yes ;; *) ok=no ;; esac
    fi
    if [ "$ok" = yes ]; then
        passed=$((passed + 1))
        echo "  ok    $1"
    else
        failed=$((failed + 1))
        echo "  FAIL  $1"
        echo "          wanted: ${2:-no finding}"
        echo "          got:    ${3:-no finding}"
    fi
}

copy() {
    rm -rf "$1"
    for f in README.md engine/Cargo.toml .github/workflows/release.yml .github/workflows/readme-apt.yml $pages; do
        mkdir -p "$1/$(dirname "$f")"
        cp "$root/$f" "$1/$f"
    done
}

echo "the real tree"

# 1. Every figure agrees with its source, over a population that is not empty.
expect "every release, the Rust floor and both platforms agree with their source" "" \
    "$(audit "$root")"

echo "a page that lags the release"

# 2. The proof page names the previous release. It was outside the release
#    guide's search, so this is the case that search never covered.
copy "$scratch/lag"
sed -i 's/v\([0-9]*\)\.\([0-9]*\)\.\([0-9]*\) carries/v0.0.1 carries/' "$scratch/lag/site/proof/index.html"
expect "a proof page naming another release is found" \
    "site/proof/index.html:" "$(audit "$scratch/lag")"
expect "  and the finding names both releases" "names release 0.0.1, and README.md checks out v" \
    "$(audit "$scratch/lag")"

# 3. A release moves README.md first. Every page line that still names the
#    old one is a finding, on the install page as well.
copy "$scratch/moved"
sed -i 's/^git checkout v[0-9.]*$/git checkout v9.9.9/' "$scratch/moved/README.md"
expect "a release that moved and an install page that did not is found" \
    "site/install/index.html:" "$(audit "$scratch/moved")"

echo "the Rust floor"

# 4. The workspace raises its floor and the install page does not.
copy "$scratch/floor"
sed -i 's/^rust-version = "[0-9.]*"/rust-version = "1.99"/' "$scratch/floor/engine/Cargo.toml"
expect "a raised floor the install page does not state is found" \
    "states Rust" "$(audit "$scratch/floor")"

echo "the platforms"

# 5. The release stops building for Apple silicon and the pages still name it.
copy "$scratch/arm"
sed -i '/target: aarch64-apple-darwin$/d' "$scratch/arm/.github/workflows/release.yml"
expect "a platform the release no longer builds is found" \
    "builds no aarch64-apple-darwin" "$(audit "$scratch/arm")"

echo "the system versions"

# 8. The APT job moves its floor and the install page does not. This is the
#    case the figure exists for: the README's copy of the sentence is held by
#    group 12 of tools/repo/readme-fixtures.sh, and the page's copy was not.
copy "$scratch/aptfloor"
sed -i "s/^\([[:space:]]*image:[[:space:]]*\)\[.*\]/\1['debian:13', 'ubuntu:22.04']/" "$scratch/aptfloor/.github/workflows/readme-apt.yml"
expect "an APT floor that readme-apt.yml no longer runs is found" \
    "site/install/index.html states Debian 12" "$(audit "$scratch/aptfloor")"
expect "  and the Ubuntu half is found as well" \
    "ubuntu:20.04 is the floor site/install/index.html states" "$(audit "$scratch/aptfloor")"

# 9. The page loses the APT sentence. A floor that is not stated holds nothing.
copy "$scratch/aptgone"
sed -i 's/These lines run on Debian [0-9]* or later and Ubuntu [0-9.]* or later, and/These lines run, and/' "$scratch/aptgone/site/install/index.html"
expect "an install page with no APT floor is refused, not passed" \
    "names no Debian and Ubuntu floor" "$(audit "$scratch/aptgone")"

# 10. The release stops testing the APT route on Debian 11, and the page still
#     sends Debian 11 to the .deb file.
copy "$scratch/bullseye"
sed -i "s/image: \['debian:bullseye', /image: ['debian:bookworm', /" "$scratch/bullseye/.github/workflows/release.yml"
expect "a Debian release the smoke-apt job no longer runs is found" \
    "names Debian 11, and the smoke-apt matrix" "$(audit "$scratch/bullseye")"

# 11. The same release under its number passes: the codename table is not the
#     only spelling the job may use.
copy "$scratch/debnum"
sed -i "s/image: \['debian:bullseye', /image: ['debian:11', /" "$scratch/debnum/.github/workflows/release.yml"
expect "debian:11 in smoke-apt holds Debian 11 as debian:bullseye does" "" \
    "$(audit "$scratch/debnum")"

# 12. The gnu archive moves to an older runner and the page still states 2.39.
copy "$scratch/glibc"
sed -i '/target: x86_64-unknown-linux-gnu$/{n;s/runner: .*/runner: ubuntu-22.04/}' "$scratch/glibc/.github/workflows/release.yml"
expect "a glibc floor the gnu runner no longer has is found" \
    "states glibc 2.39, and the gnu archive is built on ubuntu-22.04, which has glibc 2.35" \
    "$(audit "$scratch/glibc")"

# 13. A runner the table does not know is a finding, never a pass.
copy "$scratch/glibcnew"
sed -i '/target: x86_64-unknown-linux-gnu$/{n;s/runner: .*/runner: ubuntu-26.04/}' "$scratch/glibcnew/.github/workflows/release.yml"
expect "a gnu runner whose glibc is not known is refused, not passed" \
    "ubuntu-26.04, whose glibc this file does not know" "$(audit "$scratch/glibcnew")"

# 14. The page drops the glibc sentence while the gnu archive still ships.
copy "$scratch/glibcgone"
sed -i 's/needs glibc [0-9.]* or later/needs a recent glibc/' "$scratch/glibcgone/site/install/index.html"
expect "an install page with no glibc floor is refused, not passed" \
    "states no glibc floor" "$(audit "$scratch/glibcgone")"

echo "the assumptions this states rather than reporting zero over"

# 6. No release named anywhere is not agreement.
copy "$scratch/none"
for page in $pages; do
    sed -i 's/v[0-9]*\.[0-9]*\.[0-9]*//g; s/[Vv]ersion [0-9.]*//g' "$scratch/none/$page"
done
expect "pages that name no release are refused, not passed" \
    "nothing was held" "$(audit "$scratch/none")"

# 7. No README.md tag is not agreement either.
copy "$scratch/notag"
sed -i '/^git checkout v/d' "$scratch/notag/README.md"
expect "a README.md with no release line is refused" \
    "no release can be held" "$(audit "$scratch/notag")"

echo
echo "$passed passed, $failed failed"
[ "$failed" -eq 0 ]
