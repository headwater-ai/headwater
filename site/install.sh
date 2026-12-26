#!/bin/sh
# SPDX-License-Identifier: Apache-2.0
#
# Install the headwater binary:
#
#     curl -fsSL https://headwater.tools/install.sh | sh
#
# It downloads the release archive for this machine from GitHub, checks it
# against the checksum published beside it, and unpacks the one binary into
# ~/.local/bin. It needs `sh`, `curl`, `tar` and `uname`, and it uses
# `sha256sum` or `shasum` to check the archive when either is present. It
# never asks for root and writes nothing outside the install directory and
# one temporary directory that it removes.
#
# Two settings, both optional:
#
#     HEADWATER_VERSION       the release tag to install (default below)
#     HEADWATER_INSTALL_DIR   where the binary goes (default ~/.local/bin)
#
#     curl -fsSL https://headwater.tools/install.sh | HEADWATER_VERSION=v0.19.0 sh
#
# Run inside a repository whose corpus states the engine it asks for, as a
# range in the `engine:` line of `.headwater/taxonomy.yml`, it installs a
# release that range admits. It looks for that file in the current directory
# and in each directory above it, and the first one it finds decides. When the
# default release is in the range, it installs the default. When it is not, it
# reads the release index of headwater.tools and installs the newest release
# in the range that has an archive for this machine, and it refuses when there
# is none. That archive must also match the digest that the index states. It
# says which file chose the version. A release named in
# HEADWATER_VERSION is installed as named, with one line when it is outside the
# range.
#
# Every other route, apt and cargo among them, is at
# https://headwater.tools/install/.
#
# The body is one function called on the last line, so a download cut off
# part way runs nothing.
#
# For this repository: `site/install.sh` is served byte for byte at
# https://headwater.tools/install.sh. Step 9 of `docs/process/how-to/cut-a-release.md`
# moves the default tag below, and `tools/repo/readme-fixtures.sh` holds it to
# the release the README installs. The range is read here with `awk`, because
# the script is served alone and no engine exists yet. `release::satisfies` in
# the engine is the definition, and `tools/repo/readme-fixtures.sh` holds the
# `satisfies` function below to every row of
# `engine/crates/resolve/tests/engine-ranges.tsv`.

set -eu

main() {
    version=${HEADWATER_VERSION:-v0.19.0}
    dir=${HEADWATER_INSTALL_DIR:-$HOME/.local/bin}

    os=$(uname -s)
    arch=$(uname -m)
    case "$os $arch" in
        "Linux x86_64" | "Linux amd64") target=x86_64-unknown-linux-musl ;;
        "Linux aarch64" | "Linux arm64") target=aarch64-unknown-linux-musl ;;
        "Darwin arm64" | "Darwin aarch64") target=aarch64-apple-darwin ;;
        "Darwin x86_64") target=x86_64-apple-darwin ;;
        MINGW* | MSYS* | CYGWIN*)
            # The Windows release is a zip of headwater.exe, and this script
            # unpacks a tarball, so Git Bash and its kin get the PowerShell
            # route rather than a second unpacker here.
            say "the Windows release is a zip, and this script does not install it."
            say "Use the PowerShell lines at https://headwater.tools/install/#windows."
            exit 1
            ;;
        *)
            say "no release archive is built for $os $arch."
            say "Every other route is at https://headwater.tools/install/."
            exit 1
            ;;
    esac

    # `mkdir` with no -p fails on a path that already exists, so nothing
    # placed there in advance is written through.
    work="${TMPDIR:-/tmp}/headwater-install.$$"
    mkdir "$work"
    trap 'rm -rf "$work"' EXIT
    trap 'exit 1' HUP INT TERM

    # The digest that the release index states, when the index chose the version.
    index_digest=""
    declaration=$(find_declaration)
    range=""
    if [ -n "$declaration" ]; then
        range=$(engine_range_of "$declaration")
    fi

    if [ -n "$range" ] && [ -n "${HEADWATER_VERSION:-}" ]; then
        if [ "$(readable "$range")" = error ]; then
            say "the engine range \"$range\" in $declaration cannot be read. $version is installed because HEADWATER_VERSION names it."
        elif [ "$(satisfies "$range" "${version#v}")" != yes ]; then
            say "$version is outside the engine range \"$range\" that $declaration asks for. It is installed because HEADWATER_VERSION names it."
        fi
        fetch "$version" || refuse_download
    elif [ -n "$range" ]; then
        if [ "$(readable "$range")" = error ]; then
            say "the engine range \"$range\" in $declaration cannot be read, so no release is chosen and nothing was installed."
            say "Write it as comparators, such as engine: \">=0.5 <0.6\", or name a release in HEADWATER_VERSION."
            exit 1
        fi
        if [ "$(satisfies "$range" "${version#v}")" = yes ]; then
            fetch "$version" || refuse_download
        else
            install_from_range
        fi
        say "$declaration asks for engine \"$range\", so this installs $version."
    else
        fetch "$version" || refuse_download
    fi
    curl -fsSL -o "$work/$archive.sha256" "$url.sha256"

    if command -v sha256sum >/dev/null 2>&1; then
        check_archive sha256sum
    elif command -v shasum >/dev/null 2>&1; then
        check_archive shasum -a 256
    else
        say "neither sha256sum nor shasum is installed, so the archive is not checked."
    fi

    mkdir -p "$dir"
    tar -xzf "$work/$archive" -C "$dir" headwater
    say "installed $("$dir/headwater" --version) at $dir/headwater"

    case ":$PATH:" in
        *":$dir:"*) ;;
        *) say "$dir is not on your PATH. Add it, or run $dir/headwater by its full path." ;;
    esac
    say "Next: the tutorial at https://headwater.tools/tutorial/"
}

say() {
    printf 'headwater install: %s\n' "$1"
}

# fetch TAG: download the archive of release TAG for $target into $work, and
# set $version, $archive and $url to it. It fails when that archive does not
# download.
fetch() {
    version=$1
    archive="headwater-$version-$target.tar.gz"
    url="https://github.com/headwater-ai/headwater/releases/download/$version/$archive"
    say "downloading headwater $version for $target"
    curl -fsSL -o "$work/$archive" "$url"
}

# check_archive COMMAND...: hold the archive to the checksum published beside it
# and, when the release index chose the version, to the digest it states.
check_archive() {
    (cd "$work" && "$@" -c "$archive.sha256" >/dev/null) || refuse_checksum
    if [ -n "$index_digest" ] && [ "$("$@" <"$work/$archive" | cut -d' ' -f1)" != "$index_digest" ]; then
        say "the archive does not match the digest that the release index at $index states, so nothing was installed."
        exit 1
    fi
}

refuse_download() {
    say "could not download $url"
    say "Check the version: the releases are at https://github.com/headwater-ai/headwater/releases."
    exit 1
}

# The first .headwater/taxonomy.yml in the current directory or above it.
find_declaration() {
    fd_dir=$PWD
    while :; do
        if [ -f "$fd_dir/.headwater/taxonomy.yml" ]; then
            printf '%s\n' "$fd_dir/.headwater/taxonomy.yml"
            return 0
        fi
        case "$fd_dir" in
            / | "") return 0 ;;
        esac
        fd_dir=$(dirname "$fd_dir")
    done
}

# The range in the first top-level `engine:` line of FILE, in double quotes,
# single quotes or none, or nothing when FILE states none. One byte order
# mark at the start of line 1 is dropped first, as the engine's loader drops
# it, so a range behind one is read (#1755). The mark is built with printf and
# matched byte for byte in the C locale, because macOS sed and dash read no
# `\xEF` escape.
engine_range_of() {
    er_bom=$(printf '\357\273\277')
    er_value=$(LC_ALL=C sed -n "1s/^$er_bom//; s/^engine:[[:space:]]*//p" "$1" | head -n 1 | tr -d '\r')
    case "$er_value" in
        \"*\"*)
            er_value=${er_value#\"}
            er_value=${er_value%%\"*}
            ;;
        \'*\'*)
            er_value=${er_value#\'}
            er_value=${er_value%%\'*}
            ;;
        *) er_value=$(printf '%s' "$er_value" | sed 's/[[:space:]][[:space:]]*#.*$//') ;;
    esac
    printf '%s' "$er_value" | sed 's/^[[:space:]]*//; s/[[:space:]]*$//'
}

# satisfies RANGE VERSION: print yes, no or error, as the engine's
# `release::satisfies` answers. A version is one to three dot-separated whole
# numbers below 2^64, and an absent part is zero, or it is a SemVer 2.0.0
# version with a pre-release or build metadata. A range is comparators
# separated by blanks, each `>=`, `<=`, `>`, `<` or `=` and a version, and a
# bare version is `=`. Every comparator must hold, and the first that does not
# ends the reading. A pre-release must also be named: some comparator carries a
# pre-release of the same three numbers. Numbers are compared as digit strings,
# so no number is rounded. With HW_EVERY=1 every comparator is read, so a comparator that
# cannot be read is an error wherever it stands.
satisfies() {
    HW_RANGE=$1 HW_VERSION=$2 LC_ALL=C awk '
        # The engine splits and trims on every Unicode white space character,
        # so each one, as UTF-8 bytes, becomes a space before awk splits.
        function blank(s,    i) {
            for (i = 1; i <= nblanks; i++) gsub(blanks[i], " ", s)
            return s
        }
        function trim(s) {
            s = blank(s)
            sub(/^ +/, "", s)
            sub(/ +$/, "", s)
            return s
        }
        function part(s) {
            s = "" s
            if (s !~ /^[+]?[0-9]+$/) return ""
            sub(/^[+]/, "", s)
            sub(/^0+/, "", s)
            if (s == "") s = "0"
            if (length(s) > 20 || (length(s) == 20 && s > "18446744073709551615")) return ""
            return s
        }
        # A version into out[1..3], out["pre"] for the count of pre-release
        # identifiers and out["pre", i] for each. The plain form is read
        # first, and the SemVer form only where the plain one does not read.
        function parse(v, out) {
            v = trim(v)
            out["pre"] = 0
            if (v == "") return 0
            return numbers(v, out) || semver(v, out)
        }
        # Dot-separated identifiers, with no empty one. A pre-release identifier
        # of digits alone has no leading zero.
        function identifiers(s, pre, out,    n, p, i) {
            n = split(s, p, ".")
            if (n == 0) return 0
            for (i = 1; i <= n; i++) {
                if (("" p[i]) !~ /^[0-9A-Za-z-]+$/) return 0
                if (!pre) continue
                if (("" p[i]) ~ /^0[0-9]+$/) return 0
                out["pre", i] = "" p[i]
            }
            if (pre) out["pre"] = n
            return 1
        }
        function semver(v, out,    i, p) {
            i = index(v, "+")
            if (i) {
                if (!identifiers(substr(v, i + 1), 0, out)) return 0
                v = substr(v, 1, i - 1)
            }
            i = index(v, "-")
            if (i) {
                if (!identifiers(substr(v, i + 1), 1, out)) return 0
                v = substr(v, 1, i - 1)
            }
            if (v !~ /^[0-9]+[.][0-9]+[.][0-9]+$/) return 0
            split(v, p, ".")
            for (i = 1; i <= 3; i++) if (("" p[i]) ~ /^0[0-9]/) return 0
            return numbers(v, out)
        }
        function numbers(v, out,    n, p, i) {
            n = split(v, p, ".")
            if (n > 3) return 0
            out[1] = "0"; out[2] = "0"; out[3] = "0"
            for (i = 1; i <= n; i++) {
                out[i] = part(p[i])
                if (out[i] == "") return 0
            }
            return 1
        }
        function order(a, b) {
            if (length(a) != length(b)) return length(a) < length(b) ? -1 : 1
            if (a == b) return 0
            return a < b ? -1 : 1
        }
        # Digits alone compare as a number and sort below every other
        # identifier. The rest compare in ASCII order, which LC_ALL=C gives.
        function identifier(a, b,    na, nb) {
            a = "" a; b = "" b
            na = a ~ /^[0-9]+$/; nb = b ~ /^[0-9]+$/
            if (na && nb) return order(a, b)
            if (na != nb) return na ? -1 : 1
            if (a == b) return 0
            return a < b ? -1 : 1
        }
        function core(x, y,    i, c) {
            for (i = 1; i <= 3; i++) {
                c = order(x[i], y[i])
                if (c != 0) return c
            }
            return 0
        }
        function compare(x, y,    i, c) {
            c = core(x, y)
            if (c != 0) return c
            if (!x["pre"] || !y["pre"]) return (x["pre"] ? 0 : 1) - (y["pre"] ? 0 : 1)
            for (i = 1; i <= x["pre"] && i <= y["pre"]; i++) {
                c = identifier(x["pre", i], y["pre", i])
                if (c != 0) return c
            }
            return x["pre"] - y["pre"]
        }
        BEGIN {
            nblanks = split("\011,\012,\013,\014,\015,\302\205,\302\240,\341\232\200,\342\200\200,\342\200\201,\342\200\202,\342\200\203,\342\200\204,\342\200\205,\342\200\206,\342\200\207,\342\200\210,\342\200\211,\342\200\212,\342\200\250,\342\200\251,\342\200\257,\342\201\237,\343\200\200", blanks, ",")
            every = ENVIRON["HW_EVERY"] == "1"
            if (!parse(ENVIRON["HW_VERSION"], target)) { print "error"; exit }
            n = split(blank(ENVIRON["HW_RANGE"]), terms, " ")
            answer = "yes"
            for (i = 1; i <= n; i++) {
                term = terms[i]
                op = "="; rest = term
                if (substr(term, 1, 2) == ">=" || substr(term, 1, 2) == "<=") {
                    op = substr(term, 1, 2); rest = substr(term, 3)
                } else if (substr(term, 1, 1) == ">" || substr(term, 1, 1) == "<" || substr(term, 1, 1) == "=") {
                    op = substr(term, 1, 1); rest = substr(term, 2)
                }
                if (!parse(rest, bound)) { print "error"; exit }
                c = compare(target, bound)
                if (bound["pre"] && core(target, bound) == 0) named = 1
                held = (op == ">=" && c >= 0) || (op == ">" && c > 0) || (op == "<=" && c <= 0) || (op == "<" && c < 0) || (op == "=" && c == 0)
                if (!held) {
                    answer = "no"
                    if (!every) break
                }
            }
            if (target["pre"] && !named) answer = "no"
            if (n == 0) answer = "error"
            print answer
        }'
}

# readable RANGE: print error when some comparator of RANGE cannot be read.
readable() {
    HW_EVERY=1 satisfies "$1" 0
}

# index_engines TARGET FILE: read the release index in FILE and print one line
# for each engine entry whose version is one to three plain numbers:
#
#     <the three numbers> <the version> <entries of these numbers> <digest>
#
# The digest is the `sha256` that the entry states for TARGET, `none` when it
# lists no archive for TARGET, or `bad` when that archive has no digest of 64
# lower-case hexadecimal digits. Every other version, a pre-release among them,
# is passed over by its form. For an index that cannot be trusted it prints
# `refuse` and the reason. It prints no text of the index that it has not
# matched against a form, because that text can hold anything.
#
# `docs/interfaces/headwater-releases.md` states the format. This is a JSON
# reader, so any layout and any order of members is read, and a member that it
# does not know is ignored. A record ends at a double quote, so the records are
# in turn text outside a string and text inside one, and the work grows with
# the size of the index and no faster.
#
# awk gets one line end after the file, because it does not say whether the
# last record ended at a quote: a quote as the last byte then opens a string
# with a line end in it. It gets each NUL as another control character, which is
# text of JSON nowhere, because an awk can drop a NUL or stop at it. That text
# is a file and not a pipe, because awk stops at the first refusal, and a writer
# to a pipe that nobody reads says so on standard error where SIGPIPE is ignored,
# as it is in a job of GitHub Actions.
#
# An object that states one member twice is refused, except where its name holds
# a quote, or spells in two ways a control character or one outside ASCII. No
# name that is read here holds any of these.
index_engines() {
    if ! utf8 "$2"; then
        echo "refuse it is not JSON"
        return 0
    fi
    { LC_ALL=C tr '\000' '\001' <"$2"; echo; } >"$2.text"
    HW_TARGET=$1 LC_ALL=C awk '
        function refuse(why) {
            refused = 1
            print "refuse " why
            exit
        }
        function not_json() { refuse("it is not JSON") }
        # A value starts: an object, a list, a string or a word. The members
        # that lead to it are key[1], key[2] and so on, to key[depth].
        function value(type, text) {
            if (want != "value" && want != "first") not_json()
            want = "next"
            if (depth == 0 && type != "object") wrong = 1
            if (depth == 1 && key[1] == "format") format = type " " text
            if (depth == 1 && key[1] == "engine") stream = type
            if (key[1] != "engine") return
            if (depth == 2) entries++
            if (depth == 3 && key[3] == "version" && type == "string") version[entries] = "v" text
            if (depth == 3 && key[3] == "targets" && type == "object") targets[entries] = 1
            if (depth < 4 || key[3] != "targets" || key[4] != target) return
            if (depth == 4) digest[entries] = "bad"
            if (depth == 5 && key[5] == "sha256" && type == "string" && length(text) == 64 && text ~ /^[0-9a-f]+$/) digest[entries] = text
        }
        function open(type) {
            value(type, "")
            if (++depth > 64) refuse("it nests more than 64 objects and lists")
            kind[depth] = type
            key[depth] = ""
            object[depth] = ++objects
            want = type == "object" ? "first name" : "first"
        }
        function close_(type) {
            if (depth == 0 || kind[depth] != type) not_json()
            if (want != "next" && want != (type == "object" ? "first name" : "first")) not_json()
            depth--
            want = depth ? "next" : "end"
        }
        # The text of a string with each escape of an ASCII character as that
        # character, so a name or a version reads the same in each spelling. A
        # quote and a backslash become the control characters 2 and 1, which no
        # string holds, and every other escape stays as it is written. Each turn
        # of the loop takes one escape out everywhere, so the turns are few.
        function plain(text,    code) {
            gsub(/\\\\/, "\001", text)
            gsub(/\\\//, "/", text)
            while (match(text, /\\u00[2-7][0-9a-fA-F]/)) {
                code = substr(text, RSTART + 2, 4)
                gsub("\\\\u" code, ascii[tolower(code)], text)
            }
            return text
        }
        # A string ends. It is the name of a member or a value. Its text is empty
        # when a quote stands in it, and no name that is read here has one.
        function string(text) {
            if (want != "name" && want != "first name") {
                value("string", text)
                return
            }
            if (!quoted && (object[depth], text) in stated) refuse("it states one member of an object twice")
            if (!quoted) stated[object[depth], text] = 1
            key[depth] = text
            want = "colon"
        }
        BEGIN {
            RS = "\""
            target = ENVIRON["HW_TARGET"]
            want = "value"
            for (at = 32; at < 128; at++) ascii[sprintf("%04x", at)] = sprintf("%c", at)
            ascii["0022"] = "\002"
            ascii["0026"] = "\\&"
            ascii["005c"] = "\001"
        }
        inside {
            rest = $0
            if (rest ~ /[\001-\037]/) not_json()
            # With each escape gone, a backslash that is left is the last
            # character, and it says that the quote after it is in the string.
            gone = gsub(/\\([\\\/bfnrt]|u[0-9a-fA-F][0-9a-fA-F][0-9a-fA-F][0-9a-fA-F])/, "", rest)
            at = index(rest, "\\")
            if (at && at < length(rest)) not_json()
            if (at) {
                quoted = 1
                next
            }
            inside = 0
            string(quoted ? "" : gone ? plain($0) : $0)
            next
        }
        {
            text = $0
            if (NR == 1 && substr(text, 1, 3) == "\357\273\277") text = substr(text, 4)
            inside = 1
            quoted = 0
            # A piece at a time, because the time of `gsub` grows faster than
            # its text in some awks. A word that a piece cuts goes on in the next.
            word = ""
            for (at = 1; at <= length(text); at += 4096) {
                piece = word substr(text, at, 4096)
                word = ""
                if (at + 4096 <= length(text) && match(piece, /[-+.0-9A-Za-z]+$/)) {
                    word = substr(piece, RSTART)
                    piece = substr(piece, 1, RSTART - 1)
                    if (length(word) > 4096) refuse("it holds a number of more than 4096 digits")
                }
                read(piece)
            }
            next
        }
        function read(piece,    count, i, token) {
            gsub(/\r/, " ", piece)
            gsub(/[{}:,]|\[|\]/, " & ", piece)
            count = split(piece, tokens, " ")
            for (i = 1; i <= count; i++) {
                token = tokens[i]
                if (token == "{") open("object")
                else if (token == "[") open("list")
                else if (token == "}") close_("object")
                else if (token == "]") close_("list")
                else if (token == ":" && want == "colon") want = "value"
                else if (token == "," && want == "next") want = kind[depth] == "object" ? "name" : "value"
                else if (token ~ /^(true|false|null|-?(0|[1-9][0-9]*)([.][0-9]+)?([eE][-+]?[0-9]+)?)$/) value("word", token)
                else not_json()
            }
        }
        END {
            if (refused) exit
            if (want != "end") not_json()
            if (wrong) refuse("it is not a JSON object")
            if (format != "word 1") refuse("it does not state format 1, the one format this script reads")
            if (stream != "list") refuse("it has no engine stream")
            for (i = 1; i <= entries; i++)
                if (!(i in version) || !(i in targets)) refuse("an engine entry has no version or no targets")
            for (i = 1; i <= entries; i++) {
                if (version[i] !~ /^v[0-9]+([.][0-9]+)?([.][0-9]+)?$/) continue
                numbers = ""
                parts = split(substr(version[i], 2), part, ".")
                for (n = 1; n <= 3; n++) {
                    number = n <= parts ? "" part[n] : "0"
                    sub(/^0+/, "", number)
                    numbers = numbers (n > 1 ? "." : "") (number == "" ? "0" : number)
                }
                line[i] = numbers
                same[numbers]++
            }
            for (i = 1; i <= entries; i++)
                if (i in line) print line[i], substr(version[i], 2), same[line[i]], (i in digest ? digest[i] : "none")
        }' "$2.text"
}

# utf8 FILE: whether FILE is UTF-8, which JSON is. Each run of ASCII becomes a
# line end and each other byte a letter for its place in the table of RFC 3629,
# so grep reads letters, whatever the locale: `b`, `c` and `d` follow a first
# byte, `2` to `8` are the first bytes, and `x` is in no character. grep counts
# the lines that are no text, and does not stop at the first, so no writer is
# left with a closed pipe.
utf8() {
    [ "$(LC_ALL=C tr -s '\000-\177' '\n' <"$1" |
        LC_ALL=C tr '\200-\377' 'bbbbbbbbbbbbbbbbccccccccccccccccddddddddddddddddddddddddddddddddxx222222222222222222222222222222344444444444454467778xxxxxxxxxxx' |
        grep -Ecv '^(2[bcd]|3d[bcd]|4[bcd][bcd]|5[bc][bcd]|6[cd][bcd][bcd]|7[bcd][bcd][bcd]|8b[bcd][bcd])*$')" = 0 ]
}

# Install the release with the highest version that the range admits and that
# the release index lists an archive for this machine for. The order of the
# entries in the index has no meaning, so they are sorted by version first
# (#1756). The index is public, and the request carries no credential.
#
# The archive comes from the address that `fetch` builds from the tag, and the
# `location` in the index is not followed: an index that somebody changed could
# otherwise name a location and the digest that matches it, and the check would
# prove nothing. An index that cannot be trusted is a refusal, and never a
# reason to take another list or an older release.
install_from_range() {
    index="https://headwater.tools/releases.json"
    # The bounds of `headwater releases`. An older curl does not hold a body
    # that states no length to --max-filesize, so its size is read as well.
    curl -fsSL --proto '=https' --proto-redir '=https' --connect-timeout 10 --max-time 30 \
        --max-filesize 4194304 -o "$work/releases.json" "$index" || refuse_index "it did not download"
    [ "$(wc -c <"$work/releases.json")" -le 4194304 ] || refuse_index "it is larger than 4 MiB"
    index_engines "$target" "$work/releases.json" >"$work/engines" || refuse_index "awk could not read it"
    case "$(head -n 1 "$work/engines")" in
        "refuse "*) refuse_index "$(sed -n '1s/^refuse //p' "$work/engines")" ;;
    esac
    sort -t. -k1,1nr -k2,2nr -k3,3nr "$work/engines" >"$work/ordered"
    while read -r ir_numbers ir_version ir_entries ir_digest; do
        [ "$ir_digest" != none ] || continue
        [ "$(satisfies "$range" "$ir_version")" = yes ] || continue
        [ "$ir_entries" -eq 1 ] || refuse_index "it lists version $ir_version twice"
        [ "$ir_digest" != bad ] || refuse_index "its entry for $ir_version states no sha256 for $target"
        index_digest=$ir_digest
        fetch "v$ir_version" || refuse_download
        return 0
    done <"$work/ordered"
    say "no release has an archive for $target and satisfies the engine range \"$range\" that $declaration asks for, so nothing was installed."
    say "Widen the range, or name a release in HEADWATER_VERSION. A pre-release is installed only when HEADWATER_VERSION names it. The releases are at https://github.com/headwater-ai/headwater/releases."
    exit 1
}

refuse_index() {
    say "the release index at $index cannot be used: $1, so nothing was installed. Name a release with HEADWATER_VERSION, which needs no index."
    exit 1
}

refuse_checksum() {
    say "the archive does not match its published checksum, so nothing was installed."
    exit 1
}

main "$@"
