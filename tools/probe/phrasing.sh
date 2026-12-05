#!/bin/sh
# SPDX-License-Identifier: Apache-2.0
#
# The phrasings of a probe's task, read the one way that `campaign.sh` and
# `try.sh` both read them (#1875).
#
#     sh tools/probe/phrasing.sh count <root> <probe>
#     sh tools/probe/phrasing.sh cut <root> <probe> [<n>]
#     sh tools/probe/phrasing.sh files <root> <probe> <dir>
#     sh tools/probe/phrasing.sh files-each <root> <dir> <probe>...
#     sh tools/probe/phrasing.sh draw <seed> <layer> <round> <probe> <repetition> <count>
#     sh tools/probe/phrasing.sh pick <probe> <repetition> <count> [<draw-file>]
#
# HW-DR-0112, "The form of a phrasing": under `## Task`, a probe has two or
# three subsections `### Phrasing 1`, `### Phrasing 2` and `### Phrasing 3`,
# and each one states the whole task. The probe document is the file under
# `<root>/docs/probes` that holds the line `id: <probe>`.
#
# A line inside a fenced code block is not a heading, so a `# comment` in a
# shell fence ends no phrasing and no task, and a `### Phrasing <n>` line in
# a fence is no phrasing. A fence opens on a line of three or more backticks
# or tildes, indented three spaces at most, and closes on a line of the same
# character, at least as long, with nothing after it (CommonMark).
#
# `count` prints the number of `### Phrasing <n>` headings under `## Task`,
# and 0 for a task with none or for a probe that no document declares.
#
# `cut` prints the body of `## Task` without its blank lines at either end.
# With `<n>`, it prints the body of `### Phrasing <n>` alone, without its
# heading, up to the next heading of level three or above, so no other
# phrasing reaches it. That body
# is the prompt (the recorder contract (docs/spec/the-recorder-contract.md)). It prints nothing for a probe that no document
# declares, and nothing for a phrasing the task does not hold.
#
# `files` writes the task files of the probe under `<dir>`, as
# `campaign.sh` keeps them in `<out>/tasks/`: `<probe>.md`, the whole
# `## Task`, for a task with no phrasing, and otherwise `<probe>.<n>.md`, the
# cut of phrasing `<n>`, for each `<n>` from 1 to the count. A dot and not a
# hyphen, because a probe id is a slug of hyphens, so the phrasing file of
# probe `x` is never the task file of a probe `x-1`. It writes the count in
# `<probe>.phrasings`, and it removes a task file of the probe that the count
# does not name: `<probe>.md` and each `<probe>.<digits>.md`, and no other.
# It prints the path of the first file it wrote empty, and nothing when each
# one holds a body.
#
# `files-each` does what `files` does for each probe in turn, in one process
# and with one search of `docs/probes`. It stops at the first probe that
# wrote a file empty and prints `<probe> <path>`, and it prints nothing when
# every file of every probe holds a body.
#
# `draw` prints the phrasing that a fixed draw gives the session, from 1 to
# `<count>`, and 1 where `<count>` is 0, because a task with no phrasing is
# one phrasing. It is the first eight hexadecimal digits of the sha256 of
# `<seed> <layer> <round> <probe> <repetition>`, modulo the count, plus 1. So
# the draw is a function of the seed, the open layer, the round and the
# probe, and every variant of a round reads the same draw. It reads no file.
#
# `pick` prints the phrasing of the job of `<probe>` at `<repetition>`, and 0
# where `<count>` is 0, which names the whole `## Task`. With no draw file,
# repetition `r` takes phrasing `((r - 1) mod count) + 1`, so the phrasings
# are spread evenly over the probe's sessions: a confirmation, a best so far
# and a base. With a draw file, the job takes the `r`-th `draw: <probe> <n>`
# line of the file for its probe: the screen's fixed draw. It exits 5 when
# the file names the probe fewer than `r` times, or names a phrasing above
# the count (above 1 for a task with no phrasing).
#
# Exit status: 0, 2 on a usage error, and 5 on a draw that does not cover the
# job.

set -u

usage() {
    echo "usage: sh tools/probe/phrasing.sh count <root> <probe> | cut <root> <probe> [<n>] | files <root> <probe> <dir> | files-each <root> <dir> <probe>... | draw <seed> <layer> <round> <probe> <repetition> <count> | pick <probe> <repetition> <count> [<draw-file>]" >&2
    exit 2
}
whole() {
    case $1 in '' | *[!0-9]*) return 1 ;; esac
}

# FENCE: the awk function that keeps `fenced` true on each line of a fenced
# code block, its opening and closing lines included. Every awk program
# below that reads headings starts with it and its first rule.
FENCE='
function marker(s,   t, c, l) {
    t = s
    sub(/^ ? ? ?/, "", t)
    c = substr(t, 1, 1)
    if (c != "`" && c != "~") return 0
    l = 0
    while (substr(t, l + 1, 1) == c) l++
    if (l < 3) return 0
    if (fc == "") { fc = c; fl = l; return 1 }
    if (c == fc && l >= fl && substr(t, l + 1) ~ /^[ \t]*$/) fc = ""
    return 1
}
{ if (fc != "") { marker($0); fenced = 1 } else fenced = marker($0) }
'

# file <root> <probe>: the probe's document, or nothing.
file() {
    [ -d "$1/docs/probes" ] || return 0
    grep -rlx -- "id: $2" "$1/docs/probes" | head -1
}

# count_of <document>: the number of `### Phrasing <n>` headings under its
# `## Task`, and 0 for no document.
count_of() {
    if [ -z "$1" ]; then
        echo 0
        return 0
    fi
    awk "$FENCE"'
        fenced { next }
        /^## Task$/ { on = 1; next }
        on && /^## / { exit }
        on && /^### Phrasing [0-9]+$/ { n++ }
        END { print n + 0 }' "$1"
}

# cut_of <document> <n>: the body of its `## Task`, or of `### Phrasing <n>`
# where `<n>` is not empty, without blank lines at either end. A line of
# blanks alone is blank at the start, and only an empty line is at the end.
# One `awk` does all three, because a batch cuts every phrasing of every
# probe and each process it starts is most of what a cut costs (#2249).
cut_of() {
    awk -v n="$2" "$FENCE"'
        function keep(line) {
            if (!cut_seen) {
                if (line ~ /^[ \t]*$/) return
                cut_seen = 1
            }
            cut_lines[++cut_count] = line
        }
        !fenced && /^## Task$/ { on = 1; next }
        on && !fenced && /^## / { exit }
        !on { next }
        n == "" { keep($0); next }
        !fenced && /^(#|##|###) / { inside = ($0 == "### Phrasing " n); next }
        inside { keep($0) }
        END {
            while (cut_count > 0 && cut_lines[cut_count] == "") cut_count--
            for (cut_i = 1; cut_i <= cut_count; cut_i++) print cut_lines[cut_i]
        }' "$1"
}

# files_of <probe> <dir> <document>: writes the task files of the probe
# under <dir> from <document>, which is empty for a probe that no document
# declares, and sets `f_empty` to the path of the first file it wrote empty,
# or to nothing. The document is found once, and `count` and each `cut` read
# it in this process: a batch writes the task files of every probe, and a
# process and a search of `docs/probes` for each phrasing were most of what
# that cost (#2249).
files_of() {
    f_empty=
    f_count=$(count_of "$3") || exit $?
    [ -d "$2" ] || { echo "phrasing: no directory at $2." >&2; exit 2; }
    rm -f "$2/$1.md"
    for f_old in "$2/$1".[0-9]*.md; do
        f_n=${f_old#"$2/$1".}
        f_n=${f_n%.md}
        whole "$f_n" && rm -f "$f_old"
    done
    printf '%s\n' "$f_count" > "$2/$1.phrasings"
    if [ "$f_count" = 0 ]; then
        if [ -n "$3" ]; then cut_of "$3" ""; fi > "$2/$1.md"
        [ -s "$2/$1.md" ] || f_empty=$2/$1.md
        return 0
    fi
    f_n=1
    while [ "$f_n" -le "$f_count" ]; do
        cut_of "$3" "$f_n" > "$2/$1.$f_n.md"
        if [ ! -s "$2/$1.$f_n.md" ]; then
            f_empty=$2/$1.$f_n.md
            return 0
        fi
        f_n=$((f_n + 1))
    done
}

# probe_index <root>: one line `<probe> <document>` for each `id:` line of
# `docs/probes`, in the order one search of the shelf meets them, so the first
# line of a probe names the document `file` names for it.
probe_index() {
    [ -d "$1/docs/probes" ] || return 0
    grep -rx -e 'id: [^ ]*' "$1/docs/probes" | awk '{
        at = index($0, ":id: ")
        if (at > 0) print substr($0, at + 5) " " substr($0, 1, at - 1)
    }'
}

[ $# -ge 1 ] || usage
verb=$1
shift
case $verb in
    count)
        [ $# = 2 ] || usage
        p_file=$(file "$1" "$2")
        count_of "$p_file"
        ;;
    cut)
        [ $# = 2 ] || [ $# = 3 ] || usage
        p_n=${3:-}
        [ -z "$p_n" ] || whole "$p_n" || usage
        p_file=$(file "$1" "$2")
        [ -n "$p_file" ] || exit 0
        cut_of "$p_file" "$p_n"
        ;;
    files)
        [ $# = 3 ] || usage
        files_of "$2" "$3" "$(file "$1" "$2")"
        [ -z "$f_empty" ] || echo "$f_empty"
        ;;
    files-each)
        [ $# -ge 2 ] || usage
        e_root=$1
        e_dir=$2
        shift 2
        e_index=$(probe_index "$e_root") || exit $?
        for e_probe in "$@"; do
            e_file=$(printf '%s\n' "$e_index" | awk -v id="$e_probe" '$1 == id { sub(/^[^ ]* /, ""); print; exit }')
            files_of "$e_probe" "$e_dir" "$e_file"
            if [ -n "$f_empty" ]; then
                printf '%s %s\n' "$e_probe" "$f_empty"
                exit 0
            fi
        done
        ;;
    draw)
        [ $# = 6 ] || usage
        whole "$5" && whole "$6" || usage
        d_count=$6
        [ "$d_count" -ge 1 ] || d_count=1
        d_hex=$(printf '%s %s %s %s %s' "$1" "$2" "$3" "$4" "$5" | sha256sum | cut -c1-8)
        echo $((0x$d_hex % d_count + 1))
        ;;
    pick)
        [ $# = 3 ] || [ $# = 4 ] || usage
        k_probe=$1 k_rep=$2 k_count=$3 k_draw=${4:-}
        whole "$k_rep" && whole "$k_count" && [ "$k_rep" -ge 1 ] || usage
        if [ -z "$k_draw" ]; then
            if [ "$k_count" = 0 ]; then echo 0; else echo $(((k_rep - 1) % k_count + 1)); fi
            exit 0
        fi
        if [ ! -f "$k_draw" ]; then
            echo "phrasing: no draw file at $k_draw." >&2
            exit 5
        fi
        k_n=$(awk -v p="$k_probe" -v r="$k_rep" '$1 == "draw:" && $2 == p { seen++; if (seen == r) { print $3; exit } }' "$k_draw")
        if [ -z "$k_n" ]; then
            echo "phrasing: the draw $k_draw names $k_probe fewer than $k_rep times, so its session $k_rep has no phrasing." >&2
            exit 5
        fi
        k_most=$k_count
        [ "$k_most" -ge 1 ] || k_most=1
        if ! whole "$k_n" || [ "$k_n" -lt 1 ] || [ "$k_n" -gt "$k_most" ]; then
            echo "phrasing: the draw $k_draw gives $k_probe phrasing $k_n, and its task holds $k_count phrasings." >&2
            exit 5
        fi
        if [ "$k_count" = 0 ]; then echo 0; else echo "$k_n"; fi
        ;;
    *) usage ;;
esac
