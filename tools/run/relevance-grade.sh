#!/bin/sh
# Grade the documents that the two routing paths offered, blind: #1670.
#
# HW-DR-0064 logs, for each person prompt, the documents the deterministic
# route offered and the documents the embedding path would have offered. A
# reading of that log tells how often each path speaks. It does not tell
# whether what a path said was of use. This tool draws a sample of logged
# prompts, writes blind packets in which a rater cannot tell which path
# offered a document, and folds the raters' scores into a consensus. It needs
# only `jq`, `awk`, `git` and `sha256sum`, like its siblings.
#
#     sh tools/run/relevance-grade.sh draw --until <ISO time> --seed <s> [--digest <d>] [--control <n>] [--disjoint <n>] [--owner <n>]
#     sh tools/run/relevance-grade.sh packets --seed <s> [--batch <n>]
#     sh tools/run/relevance-grade.sh ingest <a|b|third|owner>
#     sh tools/run/relevance-grade.sh agreement
#     sh tools/run/relevance-grade.sh third --seed <s>
#     sh tools/run/relevance-grade.sh consensus
#     sh tools/run/relevance-grade.sh grade
#     sh tools/run/relevance-grade.sh score [--variant <command>] [--probe <id>]... [--only prompts|probes] [--walk <n>]
#
# The procedure, in order. Each step is a commit, so the order is on record.
#
#  1. `draw` reads the join of `tools/run/shadow-mine.sh --until <t> --rows`,
#     so that the person-prompt rule has one copy. It keeps the joined
#     prompts under one `model_digest` (default the evaluation's model,
#     sha256:f342437e...8e44) and reads each from its earliest log line. It
#     puts each prompt in one stratum:
#       silent    the route was silent
#       disjoint  both paths offered, and no document is in both offers
#       overlap   both paths offered, and at least one document is in both
#     A prompt in none of the three is excluded as `outside-strata`. Then the
#     exclusion rule below runs, before any draw and before any rating. The
#     draw keeps every `silent` and every `disjoint` prompt (or `--disjoint
#     <n>` of them) and `--control <n>` (default 60) `overlap` prompts. Each
#     draw takes the prompts in ascending order of sha256("<seed>\t<prompt
#     id>"), never an `awk` random number, because mawk and gawk give two
#     sequences for one seed. The owner's spot check is the first `--owner
#     <n>` (default 10) prompts of each stratum of the sample in that order.
#     It writes `sample.tsv`, `excluded.tsv`, `owner-sample.tsv` and
#     `draw.txt` to the record directory, and prints the sizes, the seed and
#     the count excluded in each stratum. The sample carries a digest of each
#     prompt's text and never the text: the texts are a person's own typed
#     prompts, they hold home paths, and the repository is public.
#
#     The exclusion rule. A prompt is excluded when
#       bare-command  its text, trimmed, is one slash command with nothing
#                     after it, such as `/compact`;
#       no-word       its text holds no word of three or more letters outside
#                     the reply list: yes no ok okay go done wait test
#                     continue clear status restart both then and the them
#                     push merge. A word is a run of the letters a to z,
#                     after the text is put in lower case. So `b`, `#`, `2`,
#                     `7 and 9` and `ok Q then` are excluded, and `fix it`
#                     is not;
#       empty-list    neither path offered a document.
#
#  2. `packets` writes the blind packets outside the tree, to the packet
#     directory: `rater-a/` and `rater-b/` hold the same batches of the whole
#     sample, `owner/` holds the owner's prompts, and `key/` holds the labels.
#     A prompt shows its task exactly as the log line's `task` holds it, and
#     then one list of documents. A document that both paths offered appears
#     once. Each document shows a title and a summary, and an opaque label
#     `D1`, `D2` and so on in ascending order of
#     sha256("<seed>\t<prompt id>\t<path>"). The list holds no path, no rank,
#     no score and nothing that names a path.
#
#     The summary source. A route pointer carries its summary inline, and an
#     embedding neighbor carries only `summary_digest`, the sha256 of the
#     summary text. So every document, from either path, is rendered in one
#     way: its digest (a route summary is digested first) names the version
#     in `git log --all -- <path>` whose frontmatter `summary` has that
#     digest, and the title and summary are read from that version. Where
#     both paths offered one document under two digests, the smaller digest
#     is read. A (path, digest) that no version holds is listed in
#     `key/unresolved.tsv` and counted, and that document is left out of the
#     list. It is never rendered from the current text.
#
#     Prompts are put in packet order by sha256("<seed>\tpacket\t<prompt
#     id>"), so that no stratum is grouped, and labelled `P1`, `P2` and so on
#     (`O1` and so on in the owner's packet). A rater writes one score file
#     per batch beside it, `scores-<batch>.tsv`, with one row per document,
#     `P<k>\tD<j>\t<0|1|2>`, and one row per prompt, `P<k>\tmissing\t<0|1>`.
#     A score is whether a session answering the prompt would need the
#     document: 0 no, 1 perhaps, 2 yes. `missing` is 1 when a document such a
#     session would need is not in the list.
#
#  3. `ingest <rater>` maps a rater's score files back through the key and
#     writes `scores-<rater>.tsv` to the record directory: `prompt_id`,
#     `item` (a path, or `missing`) and `value`. A rater never writes a path.
#     It refuses a file that leaves a document unscored or scores one twice.
#
#  4. `agreement` reads `scores-a.tsv` and `scores-b.tsv`. For each stratum,
#     and over all, it reports the share of exact agreement and the
#     quadratic-weighted Cohen's kappa on the 0/1/2 scores, and Cohen's kappa
#     on the `missing` flag, to `agreement.txt`. It lists each item on which
#     the two differ in `disagreements.tsv`.
#
#  5. `third` writes a packet of the disputed prompts to `rater-third/`. It
#     shows the whole list for context, names the labels to score, and shows
#     neither earlier score. `ingest third` reads it back.
#
#  6. `consensus` writes `consensus.tsv`: the agreed value where the two
#     raters agree, and otherwise the median of the three, with `settled_by`
#     `agreed` or `third`. The column also admits `owner`, for an item the
#     owner settles.
#
#  7. `grade` unblinds. It reads `sample.tsv` and `consensus.tsv` and
#     nothing else, never the key or a packet, and writes `grade.txt`. The
#     gate runs first, and nothing is written when it fails: every offered
#     document of every sampled prompt has a consensus value of 0, 1 or 2,
#     every sampled prompt has a `missing` value of 0 or 1, and the
#     consensus scores nothing the sample did not offer, and nothing twice.
#     A sample row has eight columns and one of the three strata, and lists
#     no document twice in one offer. The gate does not
#     wait on owner scores, because the owner waived the spot check on
#     2026-10-03. The path of a document is the column of `sample.tsv` that
#     offered it, `deterministic` or `embedding`, and a document in both
#     offers is credited once to each path. For each stratum and each path
#     it prints the prompts on which the path offered, the documents
#     offered, and at both thresholds, score 2 and score 1 or more: the
#     documents at the threshold, the prompts with one document at it with
#     a Wilson 95% interval, and the prompts whose first offered document is
#     at it. It chooses neither threshold, because the figures were seen
#     before a threshold was fixed. It prints the `missing` count of each
#     stratum and no line that pools the strata, because the overlap
#     stratum is a draw and the other two are whole.
#
#  8. `score` (#1839) scores a route offline, so that a change to routing is
#     measured before a paid screen. It writes nothing and prints its lines.
#     It has two parts, and `--only` runs one of them.
#
#     The graded prompts. For each prompt of `sample.tsv` it reads `task` and
#     `tree_digest` from the log line the row names. It walks back from the
#     row's time through at most `--walk <n>` (default 80) commits of the
#     history and takes the newest whose tree has that digest, which is
#     what `headwater neighbors` prints for a tree. It writes that tree once,
#     with `git archive`, and routes every prompt on it there. A digest that
#     no commit in the walk matches is counted as `tree not found` and never
#     routed against another tree. On 2026-10-23 a walk of 20 found the tree
#     of 261 of the 361 prompts and a walk of 80 found 304, so 80 is the
#     default. A route that exits non-zero or prints no `pointers` list is
#     counted as `route refused`. Both stay out of the denominator. A silent route is a result: it scores 0 and stays in. Of
#     each route it keeps the top 3, seals each path as the record does, and
#     joins it against `consensus.tsv` by prompt and path. Per stratum, and
#     never pooled as a rate, it prints the prompts whose top 1 holds a
#     document graded 2, the prompts whose top 3 holds one, and the pointers
#     in the top 3 that have no consensus value, as `unknown`. An unknown
#     pointer is never counted as relevant. One `all strata` line of each
#     count follows, as a count.
#
#     The tuning probes. It reads the `tuning` and `held-out` sets from the
#     tree's `.headwater/probe.yml` at run time, and names no probe itself.
#     A `--probe <id>` in the held-out set, or a probe in both sets, exits 2
#     before anything is explained, routed or printed, and so does an
#     identifier outside the tuning set. The default is the whole tuning set.
#     `headwater explain` names each probe's path and its `examines` targets,
#     the route gets the text of its `## Task` section, and a hit is a
#     target in the top 1 or the top 3. A probe that examines nothing is
#     counted and left out of the denominator.
#
#     The variant. `--variant '<command>'` names a command that takes
#     `--root <tree> --json <task>` and prints `pointers[].path` in rank
#     order, the contract of `headwater route --json`. The baseline is
#     `headwater route` of the engine at HEADWATER_BIN. Each line prints the
#     variant's count beside the baseline's, over the same prompts and the
#     same trees, and a prompt that either route refuses is refused for both.
#     A budget is `--variant '<engine> route --budget <n>'`.
#
# The seal. A probe is sealed: outside `docs/`, only a fold and the four
# files that state an answer may name one (#1384), and
# `tools/probe/probe-record-fixtures.sh` holds that set. The routing paths
# offer documents of the instrument shelves like any other, so the record
# names each document under `docs/probes/`, `docs/probe-runs/` or
# `docs/probe-results/` as `sealed:` and the first 16 hex digits of the
# sha256 of its path, in `sample.tsv` and in every file of scores. The
# token is the same for one path everywhere, so every figure over the record
# is unchanged. The key outside the tree keeps the path, and a packet
# renders the document as any other.
#
# Where things live. Each has a variable, which the fixtures use:
#     HEADWATER_RELEVANCE_RECORD   the committed record
#                                  (default tools/run/relevance-grade)
#     HEADWATER_RELEVANCE_PACKETS  the packets, outside the tree
#                                  (default <git common dir>/headwater-relevance-grade)
#     HEADWATER_RELEVANCE_HISTORY  the git repository whose history holds
#                                  the summaries (default this checkout)
#     HEADWATER_SHADOW_LOG_DIR     the shadow log, as shadow-mine.sh reads it
#     HEADWATER_TRANSCRIPT_DIRS    the transcripts, as shadow-mine.sh reads them
#     SHADOW_MINE_TOOL             shadow-mine.sh itself
#     HEADWATER_BIN                the engine `score` routes with
#                                  (default engine/target/dev-release/headwater)
#     HEADWATER_RELEVANCE_TREE     the tree whose probes `score` reads and
#                                  routes against (default this checkout)
#     HEADWATER_RELEVANCE_MODEL    the model `neighbors` loads to print a
#                                  tree digest (default <git common dir>/headwater-models)
#
# `score` keeps the embedding cache between trees under the packet
# directory, in `score-cache/embeddings`, and nothing else.
#
# A non-zero exit is an argument or a missing input (2), no `jq` (3), a
# score file that does not cover its batch (4), or at `grade`, a consensus
# that does not cover the sample (4). At `score`, a held-out probe in the
# input, a probe in both sets, or a probe outside the tuning set is 2, and a
# sample of which no prompt has a tree in the walk is 4.
#
# `sh tools/run/relevance-grade-fixtures.sh` holds it.

set -u

here=$(cd "$(dirname "$0")/../.." && pwd)
tab=$(printf '\t')

die() { echo "relevance-grade: $1" >&2; exit "${2:-2}"; }
usage() {
    sed -n '/^#     sh tools\/run\/relevance-grade.sh/s/^#     /usage: /p' "$0" >&2
    exit 2
}

if ! command -v jq >/dev/null 2>&1; then
    die "no \`jq\` on the path" 3
fi

common_dir() {
    _c=$(git -C "$here" rev-parse --git-common-dir 2>/dev/null) || die "not inside a git checkout"
    case $_c in
        /*) ;;
        *) _c="$here/$_c" ;;
    esac
    printf '%s' "$_c"
}

record=${HEADWATER_RELEVANCE_RECORD:-$here/tools/run/relevance-grade}
packets=${HEADWATER_RELEVANCE_PACKETS:-}
history=${HEADWATER_RELEVANCE_HISTORY:-$here}
mine=${SHADOW_MINE_TOOL:-$here/tools/run/shadow-mine.sh}
log=${HEADWATER_SHADOW_LOG_DIR:-}
evaluation_digest=sha256:f342437e6e5f16aa1b759f8a329adcfc9328236d2caed6c8f289f7364b1e8e44

need_log() {
    if [ -z "$log" ]; then
        log="$(common_dir)/headwater-shadow-log"
    fi
    [ -d "$log" ] || die "no log directory at $log"
}
need_packets() {
    if [ -z "$packets" ]; then
        packets="$(common_dir)/headwater-relevance-grade"
    fi
}

work=$(mktemp -d) || exit 1
[ -n "${RG_KEEP:-}" ] || trap 'rm -rf "$work"' EXIT HUP INT TERM

# sha <string>: the hex sha256 of the string's bytes.
sha() { printf '%s' "$1" | sha256sum | cut -d ' ' -f 1; }

# sealed <path>: the name the record gives a path, by the seal above.
sealed() {
    case $1 in
        docs/probes/* | docs/probe-runs/* | docs/probe-results/*) printf 'sealed:%s' "$(sha "$1" | cut -c 1-16)" ;;
        *) printf '%s' "$1" ;;
    esac
}
# seal_col <file> <column>: the file, with each path in that column sealed.
seal_col() {
    awk -F '\t' -v c="$2" '$c ~ /^docs\/probe(s|-runs|-results)\//' "$1" | cut -f "$2" | LC_ALL=C sort -u > "$work/seal.in"
    : > "$work/seal.map"
    while IFS= read -r _p; do printf '%s\t%s\n' "$_p" "$(sealed "$_p")" >> "$work/seal.map"; done < "$work/seal.in"
    # The map is empty when nothing is sealed, so the first file is told by
    # its name and never by `NR == FNR`.
    awk -F '\t' -v OFS='\t' -v c="$2" 'FILENAME == ARGV[1] { m[$1] = $2; next } ($c in m) { $c = m[$c] } { print }' "$work/seal.map" "$1" > "$work/seal.out" \
        && cat "$work/seal.out" > "$1"
}
# sealed_list <file>: the paths of an offer file, sealed, joined by `|`.
sealed_list() {
    cut -f 1 "$1" | while IFS= read -r _p; do sealed "$_p"; printf '\n'; done | paste -sd '|' -
}

# line_of <file> <line>: one log line, to $work/line.json.
line_of() {
    sed -n "${2}p" "$log/$1" > "$work/line.json"
}

# The jq definitions every read of a log line uses.
JQDEF='def doc: if type == "string" then (try fromjson catch null) else . end;'

# A document of either path as `path<TAB>digest`, one per line, in the
# order the path logged it. A route summary is digested here, so that both
# paths reach the renderer as the same pair.
offers() {
    jq -r "$JQDEF"' (.route | doc) as $r
        | if ($r | type) == "object" and ($r.silence // null) == null
          then $r.pointers[]? | "\(.path)\t\(.summary // "" | tostring | tojson)" else empty end' "$work/line.json" > "$work/route.raw"
    : > "$work/route.tsv"
    while IFS="$tab" read -r _p _s; do
        printf '%s\tsha256:%s\n' "$_p" "$(jq -nj --argjson s "$_s" '$s' | sha256sum | cut -d ' ' -f 1)" >> "$work/route.tsv"
    done < "$work/route.raw"
    jq -r "$JQDEF"' (.neighbors | doc) as $n
        | if ($n | type) == "object" then $n.neighbors[]? | [.path, (.summary_digest // "")] | @tsv else empty end' "$work/line.json" > "$work/emb.tsv"
}

# exclusion <task file>: the reason a task is excluded, or nothing.
exclusion() {
    LC_ALL=C awk '
        BEGIN { split("yes no ok okay go done wait test continue clear status restart both then and the them push merge", r, " "); for (i in r) reply[r[i]] = 1 }
        { t = t (NR > 1 ? " " : "") $0 }
        END {
            s = t; sub(/^[ \t\r]+/, "", s); sub(/[ \t\r]+$/, "", s)
            if (s ~ /^\/[A-Za-z0-9:_-]+$/) { print "bare-command"; exit }
            s = tolower(s); gsub(/[^a-z]+/, " ", s)
            n = split(s, w, " ")
            for (i = 1; i <= n; i++) if (length(w[i]) >= 3 && !(w[i] in reply)) exit
            print "no-word"
        }' "$1"
}

cmd_draw() {
    until=; seed=; digest=$evaluation_digest; control=60; disjoint=all; owner=10
    while [ $# -gt 0 ]; do
        [ $# -ge 2 ] || usage
        case $1 in
            --until) until=$2 ;;
            --seed) seed=$2 ;;
            --digest) digest=$2 ;;
            --control) control=$2 ;;
            --disjoint) disjoint=$2 ;;
            --owner) owner=$2 ;;
            *) usage ;;
        esac
        shift 2
    done
    [ -n "$until" ] && [ -n "$seed" ] || usage
    for _n in "$control" "$owner"; do
        case $_n in '' | *[!0-9]*) usage ;; esac
    done
    case $disjoint in all) ;; '' | *[!0-9]*) usage ;; esac
    need_log

    HEADWATER_SHADOW_LOG_DIR="$log" sh "$mine" --until "$until" --rows "$work/rows.tsv" > "$work/mine.out" 2> "$work/mine.err" \
        || die "shadow-mine.sh failed: $(tail -n 1 "$work/mine.err")"
    joined=$(awk 'NR > 1' "$work/rows.tsv" | wc -l | tr -d ' ')

    : > "$work/cand.tsv"
    : > "$work/excl.tsv"
    awk -F '\t' -v d="$digest" 'NR > 1 && $5 == d' "$work/rows.tsv" > "$work/rows.d"
    while IFS="$tab" read -r id at file line dig det emb; do
        line_of "$file" "$line"
        jq -j '.task // "" | tostring' "$work/line.json" > "$work/task"
        tdig="sha256:$(sha256sum < "$work/task" | cut -d ' ' -f 1)"
        offers
        rp=$(sealed_list "$work/route.tsv")
        ep=$(sealed_list "$work/emb.tsv")
        if [ "$det" = silent ]; then
            st=silent
        elif [ "$det" = offered ] && [ "$emb" = offered ]; then
            cut -f 1 "$work/emb.tsv" > "$work/emb.paths"
            if cut -f 1 "$work/route.tsv" | grep -Fxq -f "$work/emb.paths"; then st=overlap; else st=disjoint; fi
        else
            st=none
        fi
        reason=
        if [ "$st" = none ]; then
            reason=outside-strata
        elif [ -z "$rp" ] && [ -z "$ep" ]; then
            reason=empty-list
        else
            reason=$(exclusion "$work/task")
        fi
        if [ -n "$reason" ]; then
            printf '%s\t%s\t%s\n' "$id" "$st" "$reason" >> "$work/excl.tsv"
        else
            printf '%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\n' "$(sha "$seed$tab$id")" "$id" "$st" "$at" "$file" "$line" "$tdig" "$rp" "$ep" >> "$work/cand.tsv"
        fi
    done < "$work/rows.d"

    mkdir -p "$record" || die "cannot write $record"
    printf 'prompt_id\tstratum\tat\tfile\tline\ttask_digest\tdeterministic\tembedding\n' > "$record/sample.tsv"
    printf 'prompt_id\tstratum\n' > "$record/owner-sample.tsv"
    for st in silent disjoint overlap; do
        case $st in
            silent) take=all ;;
            disjoint) take=$disjoint ;;
            overlap) take=$control ;;
        esac
        awk -F '\t' -v s="$st" '$3 == s' "$work/cand.tsv" | LC_ALL=C sort -t "$tab" -k1,1 > "$work/st.$st"
        if [ "$take" = all ]; then cp "$work/st.$st" "$work/drawn.$st"; else head -n "$take" "$work/st.$st" > "$work/drawn.$st"; fi
        cut -f 2- "$work/drawn.$st" >> "$record/sample.tsv"
        head -n "$owner" "$work/drawn.$st" | cut -f 2,3 >> "$record/owner-sample.tsv"
    done
    printf 'prompt_id\tstratum\treason\n' > "$record/excluded.tsv"
    LC_ALL=C sort -t "$tab" -k2,2 -k3,3 -k1,1 "$work/excl.tsv" >> "$record/excluded.tsv"

    {
        printf 'seed: %s\n' "$seed"
        printf 'until: %s\n' "$until"
        printf 'model digest: %s\n' "$digest"
        printf 'joined: %s\n' "$joined"
        printf 'under the digest: %s\n' "$(wc -l < "$work/rows.d" | tr -d ' ')"
        for st in silent disjoint overlap none; do
            _all=$( { awk -F '\t' -v s="$st" '$3 == s' "$work/cand.tsv"; awk -F '\t' -v s="$st" '$2 == s' "$work/excl.tsv"; } | wc -l | tr -d ' ')
            _ex=$(awk -F '\t' -v s="$st" '$2 == s' "$work/excl.tsv" | wc -l | tr -d ' ')
            _kept=$(awk -F '\t' -v s="$st" '$3 == s' "$work/cand.tsv" | wc -l | tr -d ' ')
            _drawn=0
            [ -f "$work/drawn.$st" ] && _drawn=$(wc -l < "$work/drawn.$st" | tr -d ' ')
            printf 'stratum %s: %s, excluded %s, kept %s, drawn %s\n' "$st" "$_all" "$_ex" "$_kept" "$_drawn"
        done
        for r in bare-command no-word empty-list outside-strata; do
            printf 'excluded %s: %s\n' "$r" "$(awk -F '\t' -v r="$r" '$3 == r' "$work/excl.tsv" | wc -l | tr -d ' ')"
        done
        printf 'disjoint draw: %s\n' "$disjoint"
        printf 'overlap draw: %s\n' "$control"
        printf 'sample: %s\n' "$(awk 'NR > 1' "$record/sample.tsv" | wc -l | tr -d ' ')"
        printf 'owner sample: %s\n' "$(awk 'NR > 1' "$record/owner-sample.tsv" | wc -l | tr -d ' ')"
    } > "$record/draw.txt"
    cat "$record/draw.txt"
}

# The versions of every path in $work/paths, as `path<TAB>digest<TAB>title
# <TAB>summary`, to $work/versions.tsv. A version whose frontmatter does not
# parse to a one-line title and summary is left out.
versions() {
    tr '\n' '\0' < "$work/paths" | xargs -0 git -C "$history" log --all -m --format= --raw --no-abbrev --no-renames -- > "$work/raw.log" 2>/dev/null
    awk -F '\t' 'NR == FNR { want[$0] = 1; next }
        ($2 in want) { split($1, a, " "); if (a[4] !~ /^0+$/) print $2 "\t" a[4] }' "$work/paths" "$work/raw.log" \
        | LC_ALL=C sort -u > "$work/blobs.u"
    : > "$work/versions.tsv"
    while IFS="$tab" read -r _p _b; do
        git -C "$history" cat-file -p "$_b" 2>/dev/null | LC_ALL=C awk '
            function val(s,   q, out, c, i) {
                sub(/^[^:]*:[ \t]*/, "", s); sub(/[ \t\r]+$/, "", s)
                q = substr(s, 1, 1)
                if (q == "\"") {
                    if (length(s) < 2 || substr(s, length(s), 1) != "\"") return "\001"
                    s = substr(s, 2, length(s) - 2); out = ""
                    for (i = 1; i <= length(s); i++) {
                        c = substr(s, i, 1)
                        if (c == "\\") {
                            i++; c = substr(s, i, 1)
                            if (c == "\"" || c == "\\" || c == "/") out = out c
                            else return "\001"
                        } else if (c == "\"") return "\001"
                        else out = out c
                    }
                    return out
                }
                if (q == "\047") {
                    if (length(s) < 2 || substr(s, length(s), 1) != "\047") return "\001"
                    s = substr(s, 2, length(s) - 2); gsub(/\047\047/, "\047", s); return s
                }
                if (q == ">" || q == "|" || s == "") return "\001"
                sub(/[ \t]+#.*$/, "", s)
                return s
            }
            NR == 1 { if ($0 != "---") exit; next }
            $0 == "---" { done = 1; exit }
            /^title:/ { title = val($0) }
            /^summary:/ { summary = val($0); has = 1 }
            END {
                if (!done || !has || summary == "\001" || title == "\001" || index(summary title, "\t")) exit
                printf "%s\t%s\n", title, summary
            }' > "$work/fm"
        [ -s "$work/fm" ] || continue
        IFS="$tab" read -r _t _s < "$work/fm"
        printf '%s\tsha256:%s\t%s\t%s\n' "$_p" "$(sha "$_s")" "$_t" "$_s" >> "$work/versions.tsv"
    done < "$work/blobs.u"
    LC_ALL=C sort -u -t "$tab" -k1,2 "$work/versions.tsv" > "$work/versions.u"
}

# render <label> <prompt id> <seed>: one prompt of a packet, from
# $work/line.json, to standard output. It reads the documents through
# $work/resolved.tsv and never through the path that offered them.
render() {
    _id=$2
    { cat "$work/route.tsv"; cat "$work/emb.tsv"; } | LC_ALL=C sort -t "$tab" -k1,1 -k2,2 | awk -F '\t' '!($1 in s) { s[$1] = 1; print }' > "$work/merged.tsv"
    : > "$work/labelled.tsv"
    while IFS="$tab" read -r _p _d; do
        _r=$(awk -F '\t' -v p="$_p" -v d="$_d" '$1 == p && $2 == d { print $3 "\t" $4; exit }' "$work/resolved.tsv")
        if [ -z "$_r" ]; then
            printf '%s\t%s\t%s\n' "$_id" "$_p" "$_d" >> "$work/unresolved.tsv"
            continue
        fi
        printf '%s\t%s\t%s\n' "$(sha "$3$tab$_id$tab$_p")" "$_p" "$_r" >> "$work/labelled.tsv"
    done < "$work/merged.tsv"
    printf '=== %s task ===\n' "$1"
    jq -j '.task // "" | tostring' "$work/line.json"
    printf '\n=== %s documents ===\n' "$1"
    LC_ALL=C sort -t "$tab" -k1,1 "$work/labelled.tsv" | awk -F '\t' -v id="$_id" -v keyf="$work/docs.key" '
        { n++; printf "D%d. %s\n    %s\n", n, $3, $4; printf "%s\tD%d\t%s\n", id, n, $2 >> keyf }'
    printf '\n'
}

cmd_packets() {
    seed=; batch=12
    while [ $# -gt 0 ]; do
        [ $# -ge 2 ] || usage
        case $1 in
            --seed) seed=$2 ;;
            --batch) batch=$2 ;;
            *) usage ;;
        esac
        shift 2
    done
    [ -n "$seed" ] || usage
    case $batch in '' | *[!0-9]* | 0) usage ;; esac
    [ -f "$record/sample.tsv" ] || die "no sample at $record/sample.tsv: run draw first"
    need_log
    need_packets

    # Every (path, digest) that any sampled prompt offers, to resolve once.
    : > "$work/pairs.tsv"
    awk -F '\t' 'NR > 1' "$record/sample.tsv" > "$work/sample"
    while IFS="$tab" read -r id st at file line tdig rp ep; do
        line_of "$file" "$line"
        offers
        cat "$work/route.tsv" "$work/emb.tsv" >> "$work/pairs.tsv"
    done < "$work/sample"
    cut -f 1 "$work/pairs.tsv" | LC_ALL=C sort -u > "$work/paths"
    versions
    LC_ALL=C sort -u "$work/pairs.tsv" > "$work/pairs.u"
    # The smaller digest wins where one path holds two, so that the choice
    # reads no path.
    LC_ALL=C sort -t "$tab" -k1,1 -k2,2 "$work/pairs.u" | awk -F '\t' 'NR == FNR { v[$1 "\t" $2] = $3 "\t" $4; next } ($1 "\t" $2) in v { print $1 "\t" $2 "\t" v[$1 "\t" $2] }' "$work/versions.u" - > "$work/resolved.tsv"

    rm -rf "$packets/rater-a" "$packets/rater-b" "$packets/owner" "$packets/key"
    mkdir -p "$packets/rater-a" "$packets/rater-b" "$packets/owner" "$packets/key" || die "cannot write $packets"
    : > "$work/docs.key"
    : > "$work/unresolved.tsv"
    printf 'packet\tlabel\tprompt_id\tbatch\n' > "$packets/key/prompts.tsv"

    # The raters' packet: the whole sample, in packet order.
    while IFS="$tab" read -r id rest; do
        printf '%s\t%s\n' "$(sha "$seed${tab}packet$tab$id")" "$id"
    done < "$work/sample" | LC_ALL=C sort -t "$tab" -k1,1 | cut -f 2 > "$work/order"
    k=0
    while IFS= read -r id; do
        k=$((k + 1))
        b=$(( (k - 1) / batch + 1 ))
        bn=$(printf '%02d' "$b")
        row=$(awk -F '\t' -v i="$id" '$1 == i' "$work/sample")
        file=$(printf '%s\n' "$row" | cut -f 4)
        line=$(printf '%s\n' "$row" | cut -f 5)
        line_of "$file" "$line"
        offers
        render "P$k" "$id" "$seed" >> "$work/batch-$bn.md"
        printf 'rater\tP%s\t%s\t%s\n' "$k" "$id" "$bn" >> "$packets/key/prompts.tsv"
    done < "$work/order"
    for f in "$work"/batch-*.md; do
        cp "$f" "$packets/rater-a/"
        cp "$f" "$packets/rater-b/"
    done

    # The owner's packet: the owner's prompts, in packet order, as O1 and on.
    awk -F '\t' 'NR > 1 { print $1 }' "$record/owner-sample.tsv" > "$work/owner.ids"
    grep -Fxf "$work/owner.ids" "$work/order" > "$work/owner.order"
    # The owner's labels are the raters' labels, because a label reads only
    # the seed, the prompt and the path; this pass keeps no second key.
    cp "$work/docs.key" "$work/docs.key.rater"
    {
        printf 'Rate each prompt before you open tools/run/relevance-grade/ or any other\n'
        printf 'file of this grade, because that record names what this packet hides.\n\n'
    } > "$packets/owner/packet.md"
    k=0
    while IFS= read -r id; do
        k=$((k + 1))
        row=$(awk -F '\t' -v i="$id" '$1 == i' "$work/sample")
        line_of "$(printf '%s\n' "$row" | cut -f 4)" "$(printf '%s\n' "$row" | cut -f 5)"
        offers
        render "O$k" "$id" "$seed" >> "$packets/owner/packet.md"
        printf 'owner\tO%s\t%s\t-\n' "$k" "$id" >> "$packets/key/prompts.tsv"
    done < "$work/owner.order"
    printf 'prompt_id\tlabel\tpath\n' > "$packets/key/documents.tsv"
    LC_ALL=C sort -u "$work/docs.key.rater" >> "$packets/key/documents.tsv"
    printf 'prompt_id\tpath\tdigest\n' > "$packets/key/unresolved.tsv"
    LC_ALL=C sort -u "$work/unresolved.tsv" >> "$packets/key/unresolved.tsv"

    nprompts=$(wc -l < "$work/order" | tr -d ' ')
    ndocs=$(wc -l < "$work/docs.key.rater" | tr -d ' ')
    npairs=$(wc -l < "$work/pairs.u" | tr -d ' ')
    nres=$(wc -l < "$work/resolved.tsv" | tr -d ' ')
    nun=$(LC_ALL=C sort -u "$work/unresolved.tsv" | wc -l | tr -d ' ')
    nunpairs=$(cut -f 2,3 "$work/unresolved.tsv" | LC_ALL=C sort -u | wc -l | tr -d ' ')
    {
        printf 'seed: %s\n' "$seed"
        printf 'prompts: %s\n' "$nprompts"
        printf 'batches: %s of up to %s prompts\n' "$(ls "$packets/rater-a" | wc -l | tr -d ' ')" "$batch"
        printf 'documents listed: %s\n' "$ndocs"
        printf 'distinct (path, digest) offered: %s\n' "$npairs"
        printf 'resolved from history: %s\n' "$nres"
        printf 'unresolved (path, digest): %s\n' "$nunpairs"
        printf 'unresolved documents left out of a list: %s\n' "$nun"
        printf 'owner prompts: %s\n' "$(wc -l < "$work/owner.order" | tr -d ' ')"
    } > "$packets/key/packets.txt"
    cat "$packets/key/packets.txt"
}

# ingest <rater>: the rater's score files, mapped back through the key.
cmd_ingest() {
    [ $# -eq 1 ] || usage
    r=$1
    case $r in a | b | third | owner) ;; *) usage ;; esac
    need_packets
    case $r in
        owner) dir="$packets/owner"; pk=owner ;;
        *) dir="$packets/rater-$r"; pk=rater ;;
    esac
    [ -f "$packets/key/prompts.tsv" ] || die "no key under $packets/key"
    ls "$dir"/scores-*.tsv > /dev/null 2>&1 || die "no score files in $dir"
    cat "$dir"/scores-*.tsv | tr -d '\r' | awk -F '\t' 'NF >= 3 && $1 !~ /^#/' > "$work/raw"
    # Which items a file must cover: every document and the flag of each
    # prompt it was given, or for the third pass the items in dispute.
    if [ "$r" = third ]; then
        [ -f "$packets/key/third-items.tsv" ] || die "no third-pass items: run third first"
        cp "$packets/key/third-items.tsv" "$work/want"
    else
        awk -F '\t' -v pk="$pk" 'NR == FNR { if ($1 == pk) { lab[$3] = $2 }; next }
            FNR > 1 && ($1 in lab) { print lab[$1] "\t" $2 "\t" $1 "\t" $3 }' "$packets/key/prompts.tsv" "$packets/key/documents.tsv" > "$work/want.docs"
        awk -F '\t' -v pk="$pk" '$1 == pk { print $2 "\tmissing\t" $3 "\tmissing" }' "$packets/key/prompts.tsv" > "$work/want.flags"
        # A rater packet covers only the batches that have a score file.
        if [ "$pk" = rater ]; then
            for f in "$dir"/scores-*.tsv; do
                bn=$(basename "$f" .tsv | sed 's/^scores-//')
                awk -F '\t' -v b="$bn" '$1 == "rater" && $4 == b { print $2 }' "$packets/key/prompts.tsv"
            done > "$work/labels"
            cat "$work/want.docs" "$work/want.flags" | awk -F '\t' 'NR == FNR { l[$1] = 1; next } $1 in l' "$work/labels" - > "$work/want"
        else
            cat "$work/want.docs" "$work/want.flags" > "$work/want"
        fi
    fi
    mkdir -p "$record"
    awk -F '\t' -v out="$work/scores" '
        NR == FNR { w[$1 "\t" $2] = $3 "\t" $4; next }
        {
            k = $1 "\t" $2
            if (!(k in w)) { print "an item not in the packet: " $1 " " $2 > "/dev/stderr"; bad = 1; next }
            if (k in got) { print "scored twice: " $1 " " $2 > "/dev/stderr"; bad = 1; next }
            v = $3
            if ($2 == "missing" ? v !~ /^[01]$/ : v !~ /^[012]$/) { print "not a score: " $1 " " $2 " " v > "/dev/stderr"; bad = 1; next }
            got[k] = 1; print w[k] "\t" v > out
        }
        END { for (k in w) if (!(k in got)) { print "not scored: " k > "/dev/stderr"; bad = 1 } ; exit bad ? 4 : 0 }' "$work/want" "$work/raw" || exit 4
    seal_col "$work/scores" 2
    printf 'prompt_id\titem\tvalue\n' > "$record/scores-$r.tsv"
    LC_ALL=C sort -t "$tab" -k1,1 -k2,2 "$work/scores" >> "$record/scores-$r.tsv"
    printf 'scores-%s: %s items\n' "$r" "$(wc -l < "$work/scores" | tr -d ' ')"
}

# The stratum of each sampled prompt, for the joins below.
strata() { awk -F '\t' 'NR > 1 { print $1 "\t" $2 }' "$record/sample.tsv" > "$work/strata"; }

cmd_agreement() {
    [ -f "$record/scores-a.tsv" ] && [ -f "$record/scores-b.tsv" ] || die "need scores-a.tsv and scores-b.tsv"
    strata
    LC_ALL=C awk -F '\t' -v dis="$record/disagreements.tsv" '
        function kappa(pre, cats,   i, j, n, po, pe, num, den, w, k, ci, cj) {
            n = cnt[pre]; if (n == 0) return "n/a"
            k = split(cats, c, " ")
            num = 0; den = 0
            for (i = 1; i <= k; i++) for (j = 1; j <= k; j++) {
                ci = c[i]; cj = c[j]
                w = (k == 2) ? (ci == cj ? 0 : 1) : ((ci - cj) ^ 2) / ((k - 1) ^ 2)
                num += w * (obs[pre, ci, cj] + 0) / n
                den += w * (ma[pre, ci] + 0) * (mb[pre, cj] + 0) / (n * n)
            }
            return den == 0 ? "n/a" : sprintf("%.4f", 1 - num / den)
        }
        function add(pre, x, y) { cnt[pre]++; obs[pre, x, y]++; ma[pre, x]++; mb[pre, y]++; if (x == y) eq[pre]++ }
        function share(pre) { return cnt[pre] ? sprintf("%d of %d (%.4f)", eq[pre], cnt[pre], eq[pre] / cnt[pre]) : "0 of 0 (n/a)" }
        FILENAME ~ /\/strata$/ { st[$1] = $2; next }
        FNR == 1 { next }
        FILENAME ~ /scores-a\.tsv$/ { a[$1 "\t" $2] = $3; next }
        { b[$1 "\t" $2] = $3 }
        END {
            print "prompt_id\titem\tstratum" > dis
            for (k in a) {
                if (!(k in b)) { print "relevance-grade: an item scored by a and not by b: " k > "/dev/stderr"; bad = 1; continue }
                split(k, p, "\t"); s = st[p[1]]; kind = (p[2] == "missing") ? "flag" : "score"
                add(kind " " s, a[k], b[k]); add(kind " all", a[k], b[k])
                if (a[k] != b[k]) print k "\t" s > dis
            }
            for (k in b) if (!(k in a)) { print "relevance-grade: an item scored by b and not by a: " k > "/dev/stderr"; bad = 1 }
            if (bad) exit 4
            split("silent disjoint overlap all", ss, " ")
            for (i = 1; i <= 4; i++) {
                s = ss[i]
                printf "stratum %s documents: %d\n", s, cnt["score " s]
                printf "stratum %s exact agreement on scores: %s\n", s, share("score " s)
                printf "stratum %s quadratic-weighted kappa on scores: %s\n", s, kappa("score " s, "0 1 2")
                printf "stratum %s prompts: %d\n", s, cnt["flag " s]
                printf "stratum %s exact agreement on missing: %s\n", s, share("flag " s)
                printf "stratum %s kappa on missing: %s\n", s, kappa("flag " s, "0 1")
            }
        }' "$work/strata" "$record/scores-a.tsv" "$record/scores-b.tsv" > "$work/agreement" || exit 4
    {
        printf 'statistic: share of exact agreement, and Cohen kappa (quadratic weights on the 0/1/2 scores, unweighted on the missing flag)\n'
        cat "$work/agreement"
        printf 'disagreements: %s\n' "$(awk 'NR > 1' "$record/disagreements.tsv" | wc -l | tr -d ' ')"
    } > "$record/agreement.txt"
    { head -n 1 "$record/disagreements.tsv"; awk 'NR > 1' "$record/disagreements.tsv" | LC_ALL=C sort; } > "$work/dis" && cp "$work/dis" "$record/disagreements.tsv"
    cat "$record/agreement.txt"
}

cmd_third() {
    seed=
    while [ $# -gt 0 ]; do
        [ $# -ge 2 ] || usage
        case $1 in --seed) seed=$2 ;; *) usage ;; esac
        shift 2
    done
    [ -n "$seed" ] || usage
    [ -f "$record/disagreements.tsv" ] || die "no disagreements.tsv: run agreement first"
    need_packets
    rm -rf "$packets/rater-third"
    mkdir -p "$packets/rater-third"
    : > "$packets/key/third-items.tsv"
    # The disagreements name a sealed document by its token, so the key is
    # read here with the same seal.
    cp "$packets/key/documents.tsv" "$work/docs.sealed"
    seal_col "$work/docs.sealed" 3
    awk -F '\t' 'NR > 1 { print $1 }' "$record/disagreements.tsv" | LC_ALL=C sort -u > "$work/dprompts"
    awk -F '\t' 'NR == FNR { d[$1] = 1; next } $1 == "rater" && ($3 in d) { print $2 "\t" $3 "\t" $4 }' "$work/dprompts" "$packets/key/prompts.tsv" > "$work/dlab"
    n=0
    while IFS="$tab" read -r lab id bn; do
        n=$((n + 1))
        tb=$(printf '%02d' $(( (n - 1) / 12 + 1 )))
        # The prompt's block from the raters' batch, verbatim.
        awk -v l="$lab" '
            $0 == "=== " l " task ===" { on = 1 }
            on && /^=== P[0-9]+ task ===$/ && $0 != "=== " l " task ===" { exit }
            on { print }' "$packets/rater-a/batch-$bn.md" > "$work/block"
        items=$(awk -F '\t' -v i="$id" 'NR == FNR { if ($1 == i) want[$2] = 1; next }
            FNR > 1 && $1 == i && ($3 in want) { printf "%s ", $2 }' "$record/disagreements.tsv" "$work/docs.sealed")
        flag=$(awk -F '\t' -v i="$id" 'NR > 1 && $1 == i && $2 == "missing" { print "missing"; exit }' "$record/disagreements.tsv")
        {
            cat "$work/block"
            printf 'rate only: %s%s\n\n' "$items" "$flag"
        } >> "$packets/rater-third/batch-$tb.md"
        for it in $items $flag; do
            if [ "$it" = missing ]; then
                printf '%s\tmissing\t%s\tmissing\n' "$lab" "$id" >> "$packets/key/third-items.tsv"
            else
                p=$(awk -F '\t' -v i="$id" -v l="$it" '$1 == i && $2 == l { print $3; exit }' "$work/docs.sealed")
                printf '%s\t%s\t%s\t%s\n' "$lab" "$it" "$id" "$p" >> "$packets/key/third-items.tsv"
            fi
        done
    done < "$work/dlab"
    printf 'third pass: %s prompts, %s items\n' "$n" "$(wc -l < "$packets/key/third-items.tsv" | tr -d ' ')"
}

cmd_consensus() {
    for r in a b; do [ -f "$record/scores-$r.tsv" ] || die "need scores-$r.tsv"; done
    third="$record/scores-third.tsv"
    [ -f "$third" ] || { printf 'prompt_id\titem\tvalue\n' > "$work/third"; third="$work/third"; }
    LC_ALL=C awk -F '\t' '
        FNR == 1 { f++; next }
        f == 1 { a[$1 "\t" $2] = $3; next }
        f == 2 { b[$1 "\t" $2] = $3; next }
        { c[$1 "\t" $2] = $3 }
        END {
            for (k in a) {
                if (a[k] == b[k]) { print k "\t" a[k] "\tagreed"; continue }
                if (!(k in c)) { print "relevance-grade: a disagreement with no third score: " k > "/dev/stderr"; bad = 1; continue }
                x = a[k]; y = b[k]; z = c[k]
                m = (x <= y) ? ((y <= z) ? y : ((x <= z) ? z : x)) : ((x <= z) ? x : ((y <= z) ? z : y))
                print k "\t" m "\tthird"
            }
            exit bad ? 4 : 0
        }' "$record/scores-a.tsv" "$record/scores-b.tsv" "$third" > "$work/cons" || exit 4
    printf 'prompt_id\titem\tvalue\tsettled_by\n' > "$record/consensus.tsv"
    LC_ALL=C sort -t "$tab" -k1,1 -k2,2 "$work/cons" >> "$record/consensus.tsv"
    printf 'consensus: %s items, %s agreed, %s settled by the third pass\n' \
        "$(wc -l < "$work/cons" | tr -d ' ')" "$(awk -F '\t' '$4 == "agreed"' "$work/cons" | wc -l | tr -d ' ')" \
        "$(awk -F '\t' '$4 == "third"' "$work/cons" | wc -l | tr -d ' ')"
}

cmd_grade() {
    [ $# -eq 0 ] || usage
    [ -f "$record/sample.tsv" ] || die "need sample.tsv"
    [ -f "$record/consensus.tsv" ] || die "need consensus.tsv"
    # The gate runs in full before anything is written: every offered
    # document of every sampled prompt has a consensus value of 0, 1 or 2,
    # every sampled prompt has a `missing` value of 0 or 1, and the
    # consensus holds no item that the sample did not offer and none twice.
    # A sample row has eight columns, one of the three strata, and no
    # document twice in one offer. A consensus row has four columns.
    LC_ALL=C awk -F '\t' '
        FNR == 1 { f++; next }
        f == 1 { if (NF != 8) bad("prompt " $1 " has " NF " columns, not 8")
                 if ($1 in seen) { bad("prompt " $1 " is sampled twice") } seen[$1] = 1; want[$1 "\t" "missing"] = 1
                 if ($2 != "silent" && $2 != "disjoint" && $2 != "overlap") bad("prompt " $1 " has the stratum " $2)
                 for (c = 7; c <= 8; c++) {
                     n = ($c == "") ? 0 : split($c, d, "|"); split("", once)
                     for (i = 1; i <= n; i++) { if (d[i] in once) bad("prompt " $1 " lists " d[i] " twice in column " c); once[d[i]] = 1; want[$1 "\t" d[i]] = 1 }
                 }
                 next }
        NF != 4 { bad("a consensus row has " NF " columns, not 4: " $1 "\t" $2); next }
        { k = $1 "\t" $2
          if (!(k in want)) { bad("the consensus scores an item the sample did not offer: " k); next }
          if (k in got) { bad("the consensus scores an item twice: " k); next }
          got[k] = 1
          if ($2 == "missing" ? ($3 != "0" && $3 != "1") : ($3 != "0" && $3 != "1" && $3 != "2")) bad("a consensus value outside the scale: " k "\t" $3) }
        function bad(m) { print "relevance-grade: " m > "/dev/stderr"; fails++ }
        END {
            for (k in want) if (!(k in got)) bad("no consensus value for " k)
            exit fails ? 4 : 0
        }' "$record/sample.tsv" "$record/consensus.tsv" || die "the consensus does not cover the sample, so no figure is written" 4
    # A document's value is credited to each path that offered it, so a
    # document in both offers counts once for each path.
    LC_ALL=C awk -F '\t' '
        function share(k, n) { return n == 0 ? "n/a" : sprintf("%.4f", k / n) }
        function wilson(k, n,   z, p, d, c, h, lo, hi) {
            if (n == 0) return "n/a"
            z = 1.96; p = k / n; d = 1 + z * z / n
            c = (p + z * z / (2 * n)) / d
            h = z * sqrt(p * (1 - p) / n + z * z / (4 * n * n)) / d
            lo = c - h; hi = c + h
            if (lo < 0) lo = 0
            if (hi > 1) hi = 1
            return sprintf("%.4f to %.4f", lo, hi)
        }
        FNR == 1 { f++; next }
        f == 1 { v[$1 "\t" $2] = $3; next }
        {
            id = $1; s = $2; np[s]++
            if (v[id "\t" "missing"] == 1) miss[s]++
            for (c = 7; c <= 8; c++) {
                p = (c == 7) ? "route" : "embedding"
                n = ($c == "") ? 0 : split($c, d, "|")
                if (n == 0) continue
                off[s, p]++; docs[s, p] += n
                for (t = 1; t <= 2; t++) {
                    any = 0
                    for (i = 1; i <= n; i++) if (v[id "\t" d[i]] >= t) { at[s, p, t]++; any = 1 }
                    if (any) pat[s, p, t]++
                    if (v[id "\t" d[1]] >= t) first[s, p, t]++
                }
            }
        }
        END {
            split("silent disjoint overlap", S, " ")
            for (j = 1; j <= 3; j++) {
                s = S[j]
                printf "stratum %s: %d prompts\n", s, np[s]
                for (q = 1; q <= 2; q++) {
                    p = (q == 1) ? "route" : "embedding"
                    o = off[s, p] + 0; dn = docs[s, p] + 0
                    printf "stratum %s path %s: offered on %d of %d prompts, %d documents\n", s, p, o, np[s], dn
                    for (t = 2; t >= 1; t--) {
                        printf "stratum %s path %s score %s: documents %d of %d (%s); prompts %d of %d (%s, Wilson 95%% %s); first offered %d of %d (%s)\n", \
                            s, p, (t == 2) ? "2" : "1 or more", at[s, p, t], dn, share(at[s, p, t], dn), \
                            pat[s, p, t], o, share(pat[s, p, t], o), wilson(pat[s, p, t], o), first[s, p, t], o, share(first[s, p, t], o)
                    }
                }
                printf "stratum %s missing: %d of %d prompts (%s)\n", s, miss[s], np[s], share(miss[s], np[s])
            }
        }' "$record/consensus.tsv" "$record/sample.tsv" > "$work/grade" || exit 1
    {
        printf '%s\n' \
            "# The unblinded grade of #1670, written by \`sh tools/run/relevance-grade.sh grade\`." \
            "# It reads sample.tsv and consensus.tsv of this record and nothing else, so a clone reprints it." \
            "# A path is the deterministic route (column 7 of sample.tsv) or the embedding path (column 8)." \
            "# A document in both offers is credited once to each path. A sealed token is graded like a path." \
            "# Both thresholds are printed and neither is chosen: score 2 (would need) and score 1 or more (perhaps)." \
            "# A prompts figure counts the prompts on which the path offered with at least one document at the threshold." \
            "# A first offered figure counts the prompts whose first offered document of the path is at the threshold." \
            "# No line pools the strata: the overlap stratum is a draw from its kept prompts, and the other two are whole." \
            "# The gate did not wait on owner scores: the owner waived the spot check on 2026-10-03."
        cat "$work/grade"
    } > "$record/grade.txt"
    printf 'grade: %s lines to %s\n' "$(wc -l < "$work/grade" | tr -d ' ')" "$record/grade.txt"
}

# run_route <command> <tree> <task>: the paths the command offers, in rank
# order, one per line, to $work/route.paths. The command is given
# `--root <tree> --json <task>`, the contract of `headwater route --json`.
# Status 1 when it exits non-zero or prints no `pointers` list. A silent
# route prints an empty list, which is a result and not a refusal.
run_route() {
    sh -c "$1"' "$@"' sh --root "$2" --json "$3" < /dev/null > "$work/route.json" 2> "$work/route.err" || return 1
    jq -r 'if (.pointers | type) == "array" then .pointers[] | (.path | tostring) else error("no pointers") end' \
        "$work/route.json" > "$work/route.paths" 2> /dev/null
}

# digest_tree <tree>: the tree digest the shadow log records, which is what
# `headwater neighbors` prints. The embedding cache is kept between trees,
# outside the tree, because without it each tree pays for every vector.
digest_tree() {
    mkdir -p "$ecache" "$1/.headwater/cache/embeddings"
    cp -R "$ecache/." "$1/.headwater/cache/embeddings/"
    "$bin" neighbors --root "$1" --model "$model" --json x < /dev/null > "$work/neighbors.json" 2> "$work/neighbors.err"
    cp -R "$1/.headwater/cache/embeddings/." "$ecache/"
    jq -r '.tree_digest // empty' "$work/neighbors.json" 2> /dev/null
}

# extract <commit> <dir>: the commit's tree, written to the directory. No
# checkout is switched.
extract() {
    rm -rf "$2"
    mkdir -p "$2"
    git -C "$history" archive "$1" | tar -x -C "$2"
}

# digest_of <commit>: the tree digest of the commit, computed once.
digest_of() {
    _d=$(awk -F '\t' -v c="$1" '$1 == c { print $2; exit }' "$work/digests.tsv")
    if [ -z "$_d" ]; then
        extract "$1" "$work/cand"
        _d=$(digest_tree "$work/cand")
        rm -rf "$work/cand"
        printf '%s\t%s\n' "$1" "${_d:--}" >> "$work/digests.tsv"
    fi
    printf '%s' "$_d"
}

# resolve <digest> <at>: the newest commit of the history at or before the
# time, within the walk, whose tree has the digest, or nothing. A commit
# after the time is never a candidate, so a prompt is never routed against
# a tree that did not exist when it was typed.
resolve() {
    git -C "$history" log --before="$2" -n "$walk" --format=%H HEAD > "$work/cands" 2> /dev/null || return 0
    while IFS= read -r _c; do
        if [ "$(digest_of "$_c")" = "$1" ]; then
            printf '%s' "$_c"
            return 0
        fi
    done < "$work/cands"
}

# probe_sets: the `sets` block of the tree's probe.yml as `set<TAB>id`.
probe_sets() {
    [ -f "$tree/.headwater/probe.yml" ] || die "no .headwater/probe.yml under $tree"
    awk '
        /^[^ \t#]/ { insets = ($0 ~ /^sets:[ \t]*$/); set = ""; next }
        !insets || /^[ \t]*#/ { next }
        /^  [A-Za-z0-9_-]+:[ \t]*$/ { set = $1; sub(/:$/, "", set); next }
        /^    - / && set != "" { v = $0; sub(/^    - */, "", v); sub(/[ \t]+#.*$/, "", v); sub(/[ \t]+$/, "", v); print set "\t" v }
    ' "$tree/.headwater/probe.yml" > "$work/sets.tsv"
}

cmd_score() {
    variant=; only=both; walk=80
    : > "$work/probe.in"
    while [ $# -gt 0 ]; do
        [ $# -ge 2 ] || usage
        case $1 in
            --variant) variant=$2 ;;
            --only) only=$2 ;;
            --walk) walk=$2 ;;
            --probe) printf '%s\n' "$2" >> "$work/probe.in" ;;
            *) usage ;;
        esac
        shift 2
    done
    case $only in both | prompts | probes) ;; *) usage ;; esac
    case $walk in '' | *[!0-9]* | 0) usage ;; esac
    if [ -s "$work/probe.in" ] && [ "$only" = prompts ]; then usage; fi
    bin=${HEADWATER_BIN:-$here/engine/target/dev-release/headwater}
    tree=${HEADWATER_RELEVANCE_TREE:-$here}
    baseline="'$bin' route"
    [ -x "$bin" ] || die "no engine at $bin; build it, or name one with HEADWATER_BIN"
    labels=baseline
    [ -z "$variant" ] || labels="baseline variant"

    # The probes are checked before anything is routed, the prompts too: a
    # held-out identifier in the input, or a probe in both sets, exits 2 and
    # nothing is explained, routed or printed. The script names no probe; it
    # reads the sets from the tree at run time.
    if [ "$only" != prompts ]; then
        probe_sets
        awk -F '\t' '$1 == "tuning" { print $2 }' "$work/sets.tsv" > "$work/tuning"
        awk -F '\t' '$1 == "held-out" { print $2 }' "$work/sets.tsv" > "$work/held"
        [ -s "$work/tuning" ] || die "probe.yml declares no tuning set"
        _both=$(grep -Fxf "$work/held" "$work/tuning" | head -n 1)
        [ -z "$_both" ] || die "the probe $_both is in the tuning set and the held-out set, so nothing is routed"
        [ -s "$work/probe.in" ] || cp "$work/tuning" "$work/probe.in"
        while IFS= read -r _p; do
            if grep -Fqx -- "$_p" "$work/held"; then die "the probe $_p is held out, so nothing is routed"; fi
            grep -Fqx -- "$_p" "$work/tuning" || die "the probe $_p is not in the tuning set"
        done < "$work/probe.in"
    fi

    printf 'score: baseline %s' "$baseline"
    [ -z "$variant" ] || printf '; variant %s' "$variant"
    printf '\n'
    if [ "$only" != probes ]; then score_prompts; fi
    if [ "$only" != prompts ]; then score_probes; fi
}

# score_prompts: each sampled prompt, routed at its tree, against the
# consensus.
score_prompts() {
    [ -f "$record/sample.tsv" ] || die "need sample.tsv"
    [ -f "$record/consensus.tsv" ] || die "need consensus.tsv"
    need_log
    need_packets
    model=${HEADWATER_RELEVANCE_MODEL:-$(common_dir)/headwater-models}
    ecache="$packets/score-cache/embeddings"
    : > "$work/digests.tsv"
    : > "$work/status.tsv"
    : > "$work/plan.tsv"
    : > "$work/offers.tsv"
    # Each prompt's tree, found by its digest. A digest no commit matches is
    # counted as not found and never routed.
    tail -n +2 "$record/sample.tsv" > "$work/sample.rows"
    while IFS="$tab" read -r _id _s _at _f _l _rest <&3; do
        line_of "$_f" "$_l"
        _td=$(jq -r '.tree_digest // empty' "$work/line.json" 2> /dev/null)
        _c=
        [ -z "$_td" ] || _c=$(resolve "$_td" "$_at")
        if [ -z "$_c" ]; then
            printf '%s\t%s\tnotfound\n' "$_id" "$_s" >> "$work/status.tsv"
        else
            printf '%s\t%s\t%s\t%s\t%s\n' "$_c" "$_id" "$_s" "$_f" "$_l" >> "$work/plan.tsv"
        fi
    done 3< "$work/sample.rows"
    # Each tree is written once, and every prompt on it is routed there. The
    # top 3 of each route is kept, sealed, and nothing past it.
    LC_ALL=C sort -t "$tab" -k1,1 "$work/plan.tsv" > "$work/plan.sorted"
    _cur=
    while IFS="$tab" read -r _c _id _s _f _l <&3; do
        if [ "$_c" != "$_cur" ]; then
            extract "$_c" "$work/tree"
            _cur=$_c
        fi
        line_of "$_f" "$_l"
        _task=$(jq -r '.task' "$work/line.json")
        _ok=1
        : > "$work/prompt.offers"
        for _lab in $labels; do
            if [ "$_lab" = baseline ]; then _cmd=$baseline; else _cmd=$variant; fi
            if ! run_route "$_cmd" "$work/tree" "$_task"; then _ok=0; break; fi
            _r=0
            head -n 3 "$work/route.paths" > "$work/route.top"
            while IFS= read -r _p; do
                _r=$((_r + 1))
                printf '%s\t%s\t%s\t%s\n' "$_id" "$_lab" "$_r" "$(sealed "$_p")" >> "$work/prompt.offers"
            done < "$work/route.top"
        done
        if [ "$_ok" = 1 ]; then
            printf '%s\t%s\tscored\n' "$_id" "$_s" >> "$work/status.tsv"
            cat "$work/prompt.offers" >> "$work/offers.tsv"
        else
            printf '%s\t%s\trefused\n' "$_id" "$_s" >> "$work/status.tsv"
        fi
    done 3< "$work/plan.sorted"
    rm -rf "$work/tree"
    LC_ALL=C awk -F '\t' -v labels="$labels" '
        FILENAME == ARGV[1] { if (FNR > 1) v[$1 "\t" $2] = $3; next }
        FILENAME == ARGV[2] { st[$1] = $2; n[$2]++; c[$2, $3]++; if ($3 == "scored") scored[$1] = 1; next }
        {
            id = $1; l = $2; s = st[id]; k = id "\t" $4
            if (!(id in scored)) next
            ptr[s, l]++
            if (!(k in v)) unk[s, l]++
            else if (v[k] == 2) { if ($3 == 1) top1[id, l] = 1; top3[id, l] = 1 }
        }
        function line(what, s, a, d,   i, out) {
            out = what ":"
            for (i = 1; i <= nl; i++) out = out (i > 1 ? ";" : "") " " L[i] " " (a[s, L[i]] + 0) " of " d
            print out
        }
        END {
            nl = split(labels, L, " ")
            for (id in scored) for (i = 1; i <= nl; i++) {
                if (top1[id, L[i]]) h1[st[id], L[i]]++
                if (top3[id, L[i]]) h3[st[id], L[i]]++
            }
            split("silent disjoint overlap", S, " ")
            for (j = 1; j <= 3; j++) {
                s = S[j]; k = c[s, "scored"] + 0; N = n[s] + 0
                printf "stratum %s: %d prompts; tree not found %d of %d; route refused %d of %d; scored %d of %d\n", s, N, c[s, "notfound"], N, c[s, "refused"], N, k, N
                line("stratum " s " top 1 at score 2", s, h1, k)
                line("stratum " s " top 3 at score 2", s, h3, k)
                out = "stratum " s " unknown in top 3:"
                for (i = 1; i <= nl; i++) out = out (i > 1 ? ";" : "") " " L[i] " " (unk[s, L[i]] + 0) " of " (ptr[s, L[i]] + 0) " pointers"
                print out
                tot += k
                for (i = 1; i <= nl; i++) { a1["all", L[i]] += h1[s, L[i]]; a3["all", L[i]] += h3[s, L[i]] }
            }
            line("all strata top 1 at score 2", "all", a1, tot)
            line("all strata top 3 at score 2", "all", a3, tot)
        }' "$record/consensus.tsv" "$work/status.tsv" "$work/offers.tsv"
    [ -s "$work/plan.sorted" ] || die "no prompt has a tree in the walk, so no figure above counts a prompt; the last engine error was: $(head -n 1 "$work/neighbors.err" 2> /dev/null)" 4
}

# score_probes: each tuning probe's task, routed at the current tree,
# against the documents the probe examines. The engine's `explain` names
# the probe's path and its `examines` targets, so no held-out document is
# opened here: every identifier was checked against the sets above.
score_probes() {
    _n=0; _t=0; _ref=0
    : > "$work/probe.hits"
    while IFS= read -r _p <&3; do
        _n=$((_n + 1))
        "$bin" explain --root "$tree" --json "$_p" < /dev/null > "$work/explain.json" 2> /dev/null || die "explain refused the probe $_p"
        _path=$(jq -r '.path // empty' "$work/explain.json")
        [ -n "$_path" ] && [ -f "$tree/$_path" ] || die "no document for the probe $_p"
        jq -r '.related[]? | select(.relation == "examines" and .inbound == false) | (.pointer.path // .target)' "$work/explain.json" > "$work/targets"
        [ -s "$work/targets" ] || continue
        _t=$((_t + 1))
        _task=$(awk '/^## Task[ \t]*$/ { f = 1; next } /^## / { f = 0 } f && NF { printf "%s%s", (o++ ? " " : ""), $0 }' "$tree/$_path" | sed 's/[ \t][ \t]*/ /g')
        _ok=1
        : > "$work/probe.one"
        for _lab in $labels; do
            if [ "$_lab" = baseline ]; then _cmd=$baseline; else _cmd=$variant; fi
            if ! run_route "$_cmd" "$tree" "$_task"; then _ok=0; break; fi
            head -n 3 "$work/route.paths" | awk -v l="$_lab" 'FILENAME == ARGV[1] { t[$0] = 1; next } ($0 in t) { print l "\t" FNR; exit }' "$work/targets" - >> "$work/probe.one"
        done
        if [ "$_ok" = 1 ]; then cat "$work/probe.one" >> "$work/probe.hits"; else _ref=$((_ref + 1)); fi
    done 3< "$work/probe.in"
    _k=$((_t - _ref))
    printf 'probes tuning: %d probes; with a target %d of %d; route refused %d of %d; scored %d of %d\n' "$_n" "$_t" "$_n" "$_ref" "$_t" "$_k" "$_t"
    awk -F '\t' -v labels="$labels" -v k="$_k" '
        { if ($2 == 1) h1[$1]++; h3[$1]++ }
        END {
            nl = split(labels, L, " ")
            o1 = "probes tuning top 1 at a target:"; o3 = "probes tuning top 3 at a target:"
            for (i = 1; i <= nl; i++) {
                o1 = o1 (i > 1 ? ";" : "") " " L[i] " " (h1[L[i]] + 0) " of " k
                o3 = o3 (i > 1 ? ";" : "") " " L[i] " " (h3[L[i]] + 0) " of " k
            }
            print o1; print o3
        }' "$work/probe.hits"
}

[ $# -ge 1 ] || usage
sub=$1
shift
case $sub in
    draw) cmd_draw "$@" ;;
    packets) cmd_packets "$@" ;;
    ingest) cmd_ingest "$@" ;;
    agreement) cmd_agreement "$@" ;;
    third) cmd_third "$@" ;;
    consensus) cmd_consensus "$@" ;;
    grade) cmd_grade "$@" ;;
    score) cmd_score "$@" ;;
    *) usage ;;
esac
