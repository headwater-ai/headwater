#!/bin/sh
# What holds the first screen: the root `README.md`.
#
# Nothing else in this repository reads that file. `docs/` is the corpus root,
# so the engine never sees it; `mkdocs build --strict` never sees it, because
# `docs_dir: docs`; and every `README` named in a workflow, a hook or another
# script under `tools/` is `engine/README.md` or `docs/interfaces/README.md`.
# The measurement that settled this planted a British spelling, a contraction,
# a hard-wrapped block, four retired terms, a dead link and a dead fragment
# into the root `README.md` and got exit 0 with a byte-identical check report.
# So the most-read prose in this repository was the only prose in it with no
# gate at all.
#
# This suite closes TWO of those eight — the dead link and the dead fragment —
# it holds one further claim about those same links, that above `## License` the
# only path into the specification shelf is the generated index, and it holds
# further claims the page makes about itself. It closes none of the other six.
# The section below says so with the measurement, rather than leaving a reader
# to assume from a passing step that the page is covered.
#
# This header gives no count of those claims. It gave one, and the count went
# stale each time a group landed, because no case reads it and a group added on
# one branch does not conflict with the number written on another. Each group
# opens with an `echo` line that names what it holds, and those lines are the
# list. Some groups make a different KIND of claim from the rest:
# Groups 1 to 5 read the page and judge what it says. Group 6 takes a command
# that fetches the taxonomy, runs it against the engine, and reads what a
# newcomer would see. The defect it closes was a command that always exited 1
# and printed the same refusal whether the reader's digest matched or not, and
# no gate here or anywhere else in this repository saw it, because every gate
# read the page and none of them ran it. The README stated that command until
# #2620, and step 3 of the tutorial states it now, so the group reads it there.
#
# Group 7 is a third kind again: it reads one file against ANOTHER. The
# install page and the archive fence of the README offer a stranger a download
# by name, and `.github/workflows/release.yml`
# uploads a file by name, and until this group existed nothing compared the two
# strings. Nothing could, either — that workflow triggers on a tag, a pull
# request pushes no tag, so the whole file is unexercised until somebody cuts a
# release and the person who finds the mismatch is the stranger who follows the
# page to a 404. Group 7 runs on every push because it reads two files rather
# than a release, and it holds the archive name, the checksum name, the tag
# pattern against the tag the fence pins, and the `contents: write` the upload
# needs. What it cannot hold is that the run succeeded, which only a cut tag
# shows.
#
# Two of its cases read the workflow as a PROGRAM rather than as a set of names,
# because a review of its first cut found two edits that leave every declared
# name in place and still send the reader to a 404. Deleting the whole
# `gh release upload` line changes no name; passing the checksum and not the
# archive changes no name. So one judge resolves the operands that command is
# actually handed, through the shell assignments the file makes, and compares
# THOSE with the offer. The other reads for a shell option: GitHub's default
# `run:` shell on Linux is `bash -e {0}` and not `bash -eo pipefail {0}`, so
# `x=$(binary | filter)` takes the filter's status, and the version guard in
# that workflow passed for every tag on a binary that refused to run. Both
# defects are in what the file DOES, and no reader of what it SAYS can see them.
#
# Group 10 reads the page's APT block against three files and fetches nothing:
# the `Sign the APT metadata` step of `release.yml` for the suite and the
# component it publishes and the `Package:` it builds, `tools/site/fetch-apt.sh`
# for the keyring it copies into `apt/`, and `site/apt/` for that keyring. apt
# accepts a sources line naming a suite nobody publishes, and only
# `apt-get update` on the reader's machine refuses it. What the group cannot
# hold is that `https://headwater.tools/apt` serves anything. The `smoke-apt`
# job in `release.yml` installs the package from a repository it signs itself,
# so it holds the package and not the site. Only a run of the block in a clean
# container holds the site, and `.github/workflows/readme-apt.yml` is that run:
# daily, and after each release deploys the site. Group 12 holds that the job
# runs the page's block on the floor the page names (#1408).
#
# Group 11 reads the install panels of the site's install page,
# `site/install/index.html`, against the page. The panels open with the page's
# download block, line for line, they download the release the page checks out,
# and their APT sources line, keyring URL, keyring path and package are the
# page's. The front page, `site/index.html`, and the top of the install page
# carry one line that pipes `site/install.sh` to `sh`. The group holds both
# pages to that line, holds the script's default release to the page's, and
# runs the script against a planted release. Step 9 of
# `docs/process/how-to/cut-a-release.md` moves the tag in each of these files, and
# v0.4.1 was cut with the README and the site still on v0.4.0 (#1348). The group does
# not ask whether the tag is the newest one, because that case would turn
# `main` red from the push of a tag until the install text moves. Group 13 asks
# the clone's tags a weaker question that stays green in that window: the page's
# tag is the newest release or the one before it. It also holds the tutorial's
# engine tag against the page.
#
# Run it from anywhere:
#     sh tools/repo/readme-fixtures.sh
#
# # THE CASE THIS SUITE EXISTS FOR, WHICH IS NOT A BROKEN LINK
#
# The paste block on the first screen pins `git checkout v0.1.0`, and that tag
# is not cut. The paragraph above the fence says so, and tells the reader to
# omit the line. That sentence is true today and it is one merge away from
# being false: the day the tag is cut, the page tells a stranger to skip a line
# that now works, and every other gate in this repository stays green.
#
# So case group 4 asserts an EXCLUSIVE OR. Either the tag resolves against the
# remote, or the hedge sits in the paragraph directly above the fence. Never
# both, and never neither. That turns a coupling that lived in a comment thread
# into a mechanical one: the change that cuts the tag cannot merge until it
# deletes the sentence, and a change that deletes the sentence early cannot
# merge until the tag exists.
#
# The tag the judge asks about is read out of the fence rather than written
# here, so a page that pins a different version is judged against that version.
# A fence carrying no pinned checkout at all fails loudly, because a judge whose
# population went empty is a judge that reports green for the wrong reason.
#
# # WHAT EACH JUDGE READS, AND THE TWO EASY MISTAKES
#
# Links are read per OCCURRENCE and not per line. The Done-when this page was
# written against measured its own link count with `grep -c '](' `, which counts
# LINES CONTAINING a link: the page printed 16 before the rewrite and 8 after,
# while the occurrence counts were 45 and 18. This repository forbids
# hard-wrapped Markdown, so every paragraph here is one long line and a
# line-shaped count is off by a factor of three on this file. Case group 1
# counts occurrences.
#
# The second mistake is a heading slug written by hand. GitHub lowercases a
# heading, drops every character that is not a letter, a digit, a space, an
# underscore or a hyphen, and turns each remaining space into a hyphen — so
# `## Q11 — License and distribution posture` is `#q11--license-and-distribution-posture`,
# with two hyphens where the em dash stood between two spaces. The slug function
# below implements that rule and case 1e provokes it against a heading carrying
# an em dash, a backtick and a comma, because a slug rule nobody has seen
# refuse anything is a slug rule nobody has seen work.
#
# # WHAT THIS SUITE DOES NOT HOLD, WHICH IS SAID HERE RATHER THAN INFERRED
#
# Three claims on that page have no authority inside this tree, and no case
# below pretends otherwise.
#
#   The Status blockquote names NO open milestone since #2620: it links the
#   milestones page of the repository, so a milestone that closes leaves no
#   name wrong on this page. Case group 5 still refuses a COUNT of them,
#   because a count is what went stale once and a count has no in-tree source
#   to be checked against. What the suite cannot hold is the link: whether the
#   milestones page answers, and what it lists. The authority for that is the
#   GitHub API, and a gate here does not open a socket — the same posture
#   `headwater probe` takes. Two shapes that went stale on
#   2026-09-30 do have an in-tree authority, and case group 5 holds both on
#   the README and on the three public pages under `site/` (the home page,
#   `proof/` and `compare/`), the one place this suite reads beyond the README:
#   5d refuses a sentence that calls EVERY claim unmeasured while a result page
#   stands under `docs/probe-results/`, and 5e refuses a retired `M<n>` or
#   `M<n>b` milestone label, which HW-PD-0008 replaced with versions. 5f
#   refuses a figure in the README's Status blockquote that no evaluation the
#   blockquote links carries. It reads the README alone. `proof/` and
#   `compare/` quote no figure. Since the amendment of 2026-11-23 to
#   HW-DR-0037 the home page quotes figures from an evaluation that it links,
#   and no case here holds those figures against that evaluation. None of the
#   three pages holds the names of the open
#   version milestones, or whether a figure stands in the same row of its
#   evaluation as the README places it.
#
#   An absolute URL is not fetched. A dead external link stays dead and green.
#   Case group 3 judges only the ORG AND REPOSITORY a GitHub URL names, which
#   is the part a rename breaks silently and the part that is knowable offline.
#
#   The prose itself answers to no rule, and that is measured rather than
#   assumed: a British spelling, a contraction, a hard-wrapped paragraph, a
#   retired term and `headwater` written lower case in running prose were
#   planted on the page together, and this suite reported every case passing.
#   The language regime binds the kinds declared under the corpus root and this
#   file is not on a shelf, so this suite reimplements none of those rules — a
#   second copy of a rule living in a script is what this repository refuses
#   everywhere else. Putting the file on a shelf instead buys the census move
#   that #600 priced and refused, for a file GitHub renders and MkDocs never
#   sees, so whether the regime should reach outside `docs/` is a question
#   about the taxonomy and not a gap here.
#
# # WHAT IT NEEDS, AND WHAT IT WRITES
#
# `git`, `awk`, and a built engine. It builds none itself: it takes the newer of
# `engine/target/release/headwater` and `engine/target/dev-release/headwater`,
# which is the rule `.githooks/pre-commit` and `.claude/hooks/lib.local.sh` both
# implement, and it goes RED when neither is there. The CI step that runs this
# suite sits in the job that builds the release binary, so one is present where
# it runs. A skip would re-create the defect group 6 closes: a check that cannot
# run is not a check that passes.
#
# Case group 4 asks the configured remote whether the tag resolves, which is one
# `ls-remote` and the only network this suite performs; every scratch arm stubs
# that with a local bare repository instead. Group 6 runs the engine, which
# opens no socket at all.
#
# Group 6 also reads a file out of the tree a TAG names, with `git show`, and
# that opens no socket either — but it does need the tag OBJECT in the clone,
# which `actions/checkout` does not fetch unless it is told to. `fetch-tags:
# true` on the `headwater` job in `.github/workflows/ci.yml` is what supplies
# it, and a missing tag is reported red by name rather than skipped.
#
# Every scratch file is made under `mktemp -d`, the directory goes on an
# interrupt, and nothing inside this checkout is written. Group 6 matters most
# here, because the arm it runs SUCCEEDS and a successful `taxonomy vendor`
# installs a package over the directory it was handed. So it copies the pin and
# the package into the scratch tree and runs there, with the working directory
# set to the copy rather than an extra `--root` on a command line the page owns.

set -u

root=$(cd "$(dirname "$0")/../.." && pwd)
readme="$root/README.md"

if ! command -v git >/dev/null 2>&1; then
    echo "no \`git\` on the path, and the remote below is what names the org" >&2
    echo "  this page's badges must point at. This suite stops rather than" >&2
    echo "  reporting a row of passes over a set it could not read." >&2
    exit 1
fi

if [ ! -f "$readme" ]; then
    echo "no \`README.md\` at the root of this repository, so every case here" >&2
    echo "  has nothing to judge. This suite stops rather than reporting a row" >&2
    echo "  of passes over a file that is not there." >&2
    exit 1
fi

. "$root/tools/repo/scratch.sh"
scratch=$(mktemp -d) || exit 1
scratch_root "$scratch" || exit 1
trap 'scratch_rm "$scratch"' EXIT HUP INT TERM

passed=0
failed=0

pass() {
    passed=$((passed + 1))
    echo "  ok    $1"
}

fail() {
    failed=$((failed + 1))
    echo "  FAIL  $1"
    echo "          $2"
}

# same NAME EXPECTED ACTUAL
same() {
    if [ "$2" = "$3" ]; then
        pass "$1"
    else
        fail "$1" "expected \`$2\`, got \`$3\`"
    fi
}

# more_than NAME FLOOR ACTUAL — a population that came back empty is a judge
# that measured nothing, and every group below carries one of these.
more_than() {
    if [ "$3" -gt "$2" ] 2>/dev/null; then
        pass "$1 ($3)"
    else
        fail "$1" "expected more than $2, got \`$3\`"
    fi
}

# The two awk helpers every link reader below shares, defined once and pasted
# into each program because awk has no include. Both exist because the first
# cut of this suite reddened on correct Markdown, and a required check on the
# most-read page in the project that refuses legitimate syntax is a check the
# first person it annoys turns off — after which it guards nothing. A false
# positive here costs more than a missed defect.
#
#   `strip_code` removes every inline code span, so a link PRINTED as an
#   example inside backticks is not read as a link. Fenced blocks were exempt
#   from the start and inline spans were not, which is the same rule applied
#   inconsistently. A run of n backticks closes on the next run of n, and an
#   unterminated run is treated as ordinary text, which is what CommonMark
#   does with it.
#
#   `dest` takes the link destination out of what stands between `](` and `)`.
#   CommonMark allows a title after the destination — `[a](p "t")`, `'t'` or
#   `(t)` — and the first cut carried the title into the path and reported the
#   file as missing. The destination is `<…>` if it is angle-bracketed and
#   everything up to the first space otherwise, which is the rule itself rather
#   than a list of the title shapes.
awk_helpers='
function strip_code(s,   out, i, run, open, rest, j) {
    out = ""
    while ((i = index(s, "`")) > 0) {
        out = out substr(s, 1, i - 1)
        s = substr(s, i)
        run = 0
        while (substr(s, run + 1, 1) == "`") run++
        open = substr(s, 1, run)
        rest = substr(s, run + 1)
        j = index(rest, open)
        if (j == 0) return out rest
        s = substr(rest, j + run)
    }
    return out s
}
function dest(d,   i) {
    sub(/^[ \t]+/, "", d)
    if (substr(d, 1, 1) == "<") {
        d = substr(d, 2)
        i = index(d, ">")
        return (i > 0) ? substr(d, 1, i - 1) : d
    }
    i = index(d, " ")
    if (i > 0) d = substr(d, 1, i - 1)
    i = index(d, "\t")
    if (i > 0) d = substr(d, 1, i - 1)
    return d
}
'

# links_of FILE — every `](target)` occurrence outside a fence and outside an
# inline code span, as `line<TAB>target`. Per occurrence, so two links on one
# line are two rows. A nested image link, `[![alt](badge)](href)`, yields both.
links_of() {
    awk "$awk_helpers"'
        /^[ \t]*```/ { fence = 1 - fence; next }
        fence { next }
        {
            rest = strip_code($0)
            while ((i = index(rest, "](")) > 0) {
                rest = substr(rest, i + 2)
                j = index(rest, ")")
                if (j == 0) { print NR "\t<unterminated>"; break }
                print NR "\t" dest(substr(rest, 1, j - 1))
                rest = substr(rest, j + 1)
            }
        }
    ' "$1"
}

# images_of FILE — every `![alt](target)` occurrence outside a fence and outside
# an inline code span.
images_of() {
    awk "$awk_helpers"'
        /^[ \t]*```/ { fence = 1 - fence; next }
        fence { next }
        {
            rest = strip_code($0)
            while (match(rest, /!\[[^]]*\]\([^)]*\)/)) {
                m = substr(rest, RSTART, RLENGTH)
                sub(/^!\[[^]]*\]\(/, "", m)
                sub(/\)$/, "", m)
                print NR "\t" dest(m)
                rest = substr(rest, RSTART + RLENGTH)
            }
        }
    ' "$1"
}

# html_images_of FILE — the `src` of every HTML `<img>` tag outside a fence and
# outside an inline code span. GitHub renders one in a README, so a judge that
# reads images by `![alt](target)` alone has a second syntax it cannot see.
html_images_of() {
    awk "$awk_helpers"'
        /^[ \t]*```/ { fence = 1 - fence; next }
        fence { next }
        {
            rest = strip_code($0)
            while (match(rest, /<[iI][mM][gG][ \t][^>]*[sS][rR][cC][ \t]*=[ \t]*["\047][^"\047]*["\047]/)) {
                m = substr(rest, RSTART, RLENGTH)
                sub(/^.*[sS][rR][cC][ \t]*=[ \t]*["\047]/, "", m)
                sub(/["\047]$/, "", m)
                print NR "\t" m
                rest = substr(rest, RSTART + RLENGTH)
            }
        }
    ' "$1"
}

# urls_of FILE — every absolute URL, fences AND inline code spans included,
# because the clone command inside the fence names the repository too and a
# rename breaks it just as quietly as it breaks a badge. This is deliberately
# the opposite of the two readers above, and the difference is the reason: a
# link is markup, so where it is printed decides whether it is markup at all,
# while a URL naming this repository is wrong wherever it is printed.
urls_of() {
    awk '
        {
            rest = $0
            while (match(rest, /https?:\/\/[^ )>"`]+/)) {
                print NR "\t" substr(rest, RSTART, RLENGTH)
                rest = substr(rest, RSTART + RLENGTH)
            }
        }
    ' "$1"
}

# slugs_of FILE — the GitHub anchor of every ATX heading outside a fence.
slugs_of() {
    awk '
        /^[ \t]*```/ { fence = 1 - fence; next }
        fence { next }
        /^#{1,6}[ \t]/ {
            line = $0
            sub(/^#+[ \t]+/, "", line)
            sub(/[ \t]+#+[ \t]*$/, "", line)
            s = tolower(line)
            gsub(/[^a-z0-9 _-]/, "", s)
            gsub(/ /, "-", s)
            if (s != "") print s
        }
    ' "$1"
}

# link_judge ROOT FILE — one line per broken relative link, then a tail line
# holding `<occurrences> <relative> <fragment-bearing>`.
link_judge() {
    lj_root=$1
    lj_file=$2
    lj_dir=$(dirname "$lj_file")
    lj_all=0
    lj_rel=0
    lj_frag=0
    links_of "$lj_file" | while IFS='	' read -r line target; do
        printf '%s\t%s\n' "$line" "$target"
    done >"$scratch/links"
    while IFS='	' read -r line target; do
        lj_all=$((lj_all + 1))
        case $target in
            http://*|https://*|mailto:*|'') continue ;;
        esac
        lj_rel=$((lj_rel + 1))
        lj_path=${target%%#*}
        case $target in
            *'#'*) lj_anchor=${target#*#} ;;
            *) lj_anchor= ;;
        esac
        [ -n "$lj_anchor" ] && lj_frag=$((lj_frag + 1))
        if [ -z "$lj_path" ]; then
            lj_target=$lj_file
        else
            lj_target=$lj_dir/$lj_path
            if [ ! -e "$lj_target" ]; then
                echo "$line: $target  no such file"
                continue
            fi
        fi
        [ -z "$lj_anchor" ] && continue
        case $lj_target in
            *.md) ;;
            *) continue ;;
        esac
        if ! slugs_of "$lj_target" | grep -qxF "$lj_anchor"; then
            echo "$line: $target  no such heading"
        fi
    done <"$scratch/links"
    lj_all=$(wc -l <"$scratch/links" | tr -d ' ')
    lj_rel=$(awk -F'\t' '$2 !~ /^(https?:\/\/|mailto:)/ && $2 != ""' "$scratch/links" | wc -l | tr -d ' ')
    lj_frag=$(awk -F'\t' '$2 !~ /^(https?:\/\/|mailto:)/ && $2 ~ /#/' "$scratch/links" | wc -l | tr -d ' ')
    echo "$lj_all $lj_rel $lj_frag"
}

# spec_link_judge FILE — one line per link ABOVE the `## License` heading whose
# target names the specification shelf and is not the generated index, then a
# tail line holding `<index occurrences above> <the line the heading sits on>`.
#
# The region is bounded at `## License` because the citation in that section is
# a licensing fact and not a reading path, and because the boundary has to be
# read out of the page rather than written down as a line number here.
#
# The target is NORMALIZED before it is read, and the first cut of this judge
# was not. `](docs/spec/x.md)` and `](./docs/spec/x.md)` are the same file and
# GitHub renders both, so a judge that tests the raw string reports the second
# one clean. `link_judge` above resolves a path before it judges it, and this
# judge reading the same links has to agree with it or it holds a spelling
# rather than a claim.
#
# No Markdown file in this repository writes a link that way today — `](./` is
# in exactly two files, this one and a Rust doc comment, and in no `.md` at all.
# That is the reason to normalize rather than a reason not to: the spelling is
# legal, one writer reaches for it, and nothing here would have reported the
# evasion, because the population that would have shown it up is empty.
spec_link_judge() {
    slj_file=$1
    slj_stop=$(awk '/^##[ \t]+License[ \t]*$/ { print NR; exit }' "$slj_file")
    slj_stop=${slj_stop:-0}
    if [ "$slj_stop" -eq 0 ]; then
        echo "no \`## License\` heading, so the region above it has no lower edge"
        echo "0 0"
        return
    fi
    links_of "$slj_file" | awk -F'\t' -v stop="$slj_stop" '
        $1 >= stop { next }
        {
            path = $2
            sub(/#.*$/, "", path)
            while (sub(/^\.\//, "", path)) ;
        }
        path !~ /^docs\/spec\// { next }
        path == "docs/spec/README.md" { index_seen++; next }
        { print $1 ": " $2 "  a specification part above `## License`" }
        END { print "TAIL " index_seen + 0 }
    ' >"$scratch/spec.links"
    grep -v '^TAIL ' "$scratch/spec.links"
    echo "$(awk '/^TAIL /{print $2}' "$scratch/spec.links") $slj_stop"
}

# png_size FILE — `<width> <height>` from the IHDR chunk, or `0 0`.
png_size() {
    od -An -tu1 -j16 -N8 "$1" 2>/dev/null | awk '
        NF == 8 {
            printf "%d %d\n", $1*16777216+$2*65536+$3*256+$4, $5*16777216+$6*65536+$7*256+$8
            found = 1
        }
        END { if (!found) print "0 0" }
    '
}

# image_judge ROOT FILE — offenders, then a tail line holding the image count.
# The social preview GitHub renders on a link card is 1280 by 640 and under
# 1 MB; the first image on the page is that file, and the rest are judged for
# existence and for weight only.
image_judge() {
    ij_file=$2
    ij_dir=$(dirname "$ij_file")
    images_of "$ij_file" >"$scratch/images"
    ij_n=0
    while IFS='	' read -r line target; do
        ij_n=$((ij_n + 1))
        case $target in
            http://*|https://*) continue ;;
        esac
        ij_path=$ij_dir/${target%%#*}
        if [ ! -f "$ij_path" ]; then
            echo "$line: $target  no such file"
            continue
        fi
        ij_bytes=$(wc -c <"$ij_path" | tr -d ' ')
        if [ "$ij_bytes" -ge 1048576 ]; then
            echo "$line: $target  $ij_bytes bytes, and GitHub refuses a social preview at 1 MB or more"
        fi
        [ "$ij_n" -eq 1 ] || continue
        set -- $(png_size "$ij_path")
        if [ "$1 $2" != "1280 640" ]; then
            echo "$line: $target  $1 by $2, and the social preview is 1280 by 640"
        fi
    done <"$scratch/images"
    wc -l <"$scratch/images" | tr -d ' '
}

# recording_judge FILE — offenders, then a tail line holding the count of
# recording embeds read. [HW-DR-0078](../../docs/decisions/0078-a-recorded-terminal-demonstration-may-show-a-frozen-number-behind-a-recorded-on-date-marker.md)
# relaxes principle 11 for exactly one asset, a recorded terminal
# demonstration in animated GIF form (HW-DR-0061 names the format), PROVIDED a
# visible `recorded on YYYY-MM-DD` marker sits beside it. The marker is the
# whole mechanism: nothing here opens the GIF or reads a count inside it, so
# an embed is a recording candidate by extension alone — `.gif` in any case,
# written as `![alt](target)` or as an HTML `<img src>` — and the window this
# judge reads is two lines either side of the embed line — a caption printed
# on the very next line, or one blank line down, or above the embed instead of
# below it, all read as adjacent; a marker three lines away or more is not
# "beside" the embed in any reading and is a miss, not a near thing.
recording_judge() {
    rj_file=$1
    rj_n=0
    images_of "$rj_file" >"$scratch/recordings"
    html_images_of "$rj_file" >>"$scratch/recordings"
    while IFS='	' read -r line target; do
        rj_lc=$(printf '%s' "$target" | tr 'A-Z' 'a-z')
        case $rj_lc in
            *.gif) ;;
            *) continue ;;
        esac
        rj_n=$((rj_n + 1))
        rj_lo=$((line - 2))
        [ "$rj_lo" -lt 1 ] && rj_lo=1
        rj_hi=$((line + 2))
        if ! sed -n "${rj_lo},${rj_hi}p" "$rj_file" | grep -qEi 'recorded on [0-9]{4}-[0-9]{2}-[0-9]{2}'; then
            echo "$line: $target  no \`recorded on YYYY-MM-DD\` marker within two lines"
        fi
    done <"$scratch/recordings"
    echo "$rj_n"
}

# repo_slug REMOTE-URL — `owner/repository`, from either transport.
repo_slug() {
    rs=$1
    rs=${rs%.git}
    rs=${rs#git@github.com:}
    rs=${rs#ssh://git@github.com/}
    rs=${rs#https://github.com/}
    rs=${rs#http://github.com/}
    echo "$rs"
}

# badge_judge FILE SLUG — every URL naming a GitHub repository must name this
# one. Two families are read, and no other host is in the population:
#   github.com/<owner>/<repo>/…            — the CI badge, and the clone command
#   img.shields.io/github/…/<owner>/<repo> — a shields badge, whose metric path
#                                            varies in length, so the owner and
#                                            the repository are its last two
#                                            segments once a query string and a
#                                            `.svg` suffix are removed
badge_judge() {
    bj_file=$1
    bj_slug=$2
    urls_of "$bj_file" >"$scratch/urls"
    bj_n=0
    while IFS='	' read -r line url; do
        bj_path=${url#http://}
        bj_path=${bj_path#https://}
        bj_path=${bj_path%%\?*}
        case $bj_path in
            github.com/*)
                bj_rest=${bj_path#github.com/}
                bj_owner=${bj_rest%%/*}
                bj_rest=${bj_rest#*/}
                bj_name=${bj_rest%%/*}
                bj_name=${bj_name%.git}
                bj_named=$bj_owner/$bj_name
                ;;
            img.shields.io/github/*)
                bj_rest=${bj_path%.svg}
                bj_name=${bj_rest##*/}
                bj_rest=${bj_rest%/*}
                bj_owner=${bj_rest##*/}
                bj_named=$bj_owner/$bj_name
                ;;
            *) continue ;;
        esac
        bj_n=$((bj_n + 1))
        if [ "$bj_named" != "$bj_slug" ]; then
            echo "$line: $url  names $bj_named, and this repository is $bj_slug"
        fi
    done <"$scratch/urls"
    grep -cE '(github\.com|img\.shields\.io/github)/' "$scratch/urls" | tr -d ' '
}

# pinned_tag_of FILE — the tag the first fence pins with `git checkout`, or the
# empty string. The judge below asks the remote about THIS value rather than
# about a version written into this file.
pinned_tag_of() {
    awk '
        /^[ \t]*```/ { fence = 1 - fence; next }
        fence && /^[ \t]*git checkout[ \t]+/ {
            t = $3
            if (t != "") { print t; exit }
        }
    ' "$1"
}

# hedge_of FILE MARKER — where the hedge stands: `above-the-fence`, `elsewhere`
# or `absent`. The paragraph directly above the fence is the only position that
# reaches a reader before the paste does.
hedge_of() {
    awk -v marker="$2" '
        /^[ \t]*```/ && !fence { fence = 1; print (prev ~ marker) ? "above-the-fence" : "elsewhere-or-absent"; exit }
        /^[ \t]*$/ { next }
        { prev = $0 }
    ' "$1" >"$scratch/hedge.where"
    if grep -qF "$2" "$1"; then
        if [ "$(cat "$scratch/hedge.where")" = "above-the-fence" ]; then
            echo above-the-fence
        else
            echo elsewhere
        fi
    else
        echo absent
    fi
}

# tag_judge FILE MARKER TAG-RESOLVES — the exclusive or, as one word.
tag_judge() {
    tj_where=$(hedge_of "$1" "$2")
    case "$3:$tj_where" in
        no:above-the-fence) echo ok ;;
        yes:absent) echo ok ;;
        no:absent) echo "the tag does not resolve and the page does not say so" ;;
        no:elsewhere) echo "the tag does not resolve and the hedge is not above the fence" ;;
        yes:above-the-fence) echo "the tag resolves and the page still tells the reader to omit the line" ;;
        yes:elsewhere) echo "the tag resolves and the hedge is still on the page" ;;
        *) echo "unreadable" ;;
    esac
}

# tag_resolves REMOTE TAG — `yes`, `no`, or `unreadable`. Unreadable is not a
# pass: a remote this cannot reach leaves the exclusive or undecided, and the
# case that consumes it goes red rather than quiet.
tag_resolves() {
    if GIT_TERMINAL_PROMPT=0 git ls-remote --tags "$1" "refs/tags/$2" >"$scratch/lsremote" 2>"$scratch/lsremote.err"; then
        if [ -s "$scratch/lsremote" ]; then echo yes; else echo no; fi
    else
        echo unreadable
    fi
}

# milestone_judge FILE — a sentence stating how MANY milestones are open or
# shipped. The names are checked by nobody; the count is what went stale.
milestone_judge() {
    awk '
        {
            line = tolower($0)
            if (line ~ /(^|[^a-z])(one|two|three|four|five|six|seven|eight|nine|ten|eleven|twelve|[0-9]+) milestones/)
                print NR ": a count of milestones, and nothing in this tree can check one"
            if (line ~ /m[0-9]+ (to|through|-) ?m?[0-9]+/)
                print NR ": a range of milestones, and nothing in this tree can check one"
        }
    ' "$1"
}

# result_pages DIR — how many result pages a results directory holds: every
# `.md` file in it except its `README.md`, which is the shelf's own index and
# no measurement. A directory that is not there holds none.
result_pages() {
    if [ -d "$1" ]; then
        find "$1" -maxdepth 1 -type f -name '*.md' ! -name 'README.md' | wc -l | tr -d ' '
    else
        echo 0
    fi
}

# unmeasured_judge FILE RESULTS — a sentence saying that EVERY claim is still
# unmeasured, on a page whose repository holds RESULTS result pages. With none,
# the sentence is true and passes; with any, a measurement ran and the blanket
# sentence is what went stale on 2026-09-30. The three words must stand in one
# sentence, so a long HTML line that says each of them apart is not read as one.
unmeasured_judge() {
    awk -v results="$2" '
        results > 0 {
            line = tolower($0)
            if (line ~ /every[^.]*claim[^.]*unmeasured/)
                print NR ": every claim is called unmeasured, and a result page under docs/probe-results/ says a measurement ran"
        }
    ' "$1"
}

# status_lines FILE — each line of the blockquote under the `## Status` heading
# of FILE, as `<line number><TAB><text>`. The section ends at the next level-two
# heading, and only its lines that open with `>` are read.
status_lines() {
    awk '
        /^## / { in_status = ($0 ~ /^## Status[ \t]*$/) }
        in_status && /^>/ { print NR "\t" $0 }
    ' "$1"
}

# status_evaluations FILE — the path of each evaluation the Status blockquote
# of FILE links, resolved from the directory FILE stands in. A link counts when
# its target is a `.md` file under `docs/evaluations/`; a fragment is dropped.
status_evaluations() {
    sfe_dir=$(dirname "$1")
    status_lines "$1" | grep -o '](docs/evaluations/[^)#]*\.md' | sed "s|^](|$sfe_dir/|" | sort -u
}

# status_figures FILE — each figure the Status blockquote of FILE quotes, as
# `<line number><TAB><figure>`. A figure is `<n> of <m>`, a bracketed interval
# `[a, b]`, `<n>%`, or a signed point difference such as `+40.0` that stands
# after a space or an opening parenthesis. A link target, with its title, and
# an issue number `#<n>` are removed before any figure is read, because
# `#2 of 3` and a title can hold the shape of a figure. A date and a version
# match none of the four shapes: the hyphen of a date follows a digit, and a
# version has no `of`, `%` or sign. An interval is read first and then removed,
# so its two bounds are not read again as differences.
status_figures() {
    status_lines "$1" | awk -F '\t' '
        function each(text, pattern, skip,    t) {
            t = text
            while (match(t, pattern)) {
                print line "\t" substr(t, RSTART + skip, RLENGTH - skip)
                t = substr(t, RSTART + RLENGTH)
            }
        }
        {
            line = $1
            s = substr($0, length($1) + 2)
            gsub(/\]\([^)]*\)/, "]", s)
            gsub(/#[0-9]+/, "", s)
            interval = "\\[(\\+|-|−)?[0-9]+(\\.[0-9]+)?, (\\+|-|−)?[0-9]+(\\.[0-9]+)?\\]"
            each(s, interval, 0)
            gsub(interval, "", s)
            each(s, "[0-9]+ of [0-9]+", 0)
            each(s, "[0-9]+(\\.[0-9]+)?%", 0)
            each(" " s, "[ (](\\+|-|−)[0-9]+(\\.[0-9]+)?", 1)
        }
    '
}

# status_figure_judge FILE — each figure of the Status blockquote that no
# evaluation it links carries. A figure is matched as a fixed string bounded by
# a character that is not a letter, a digit or `_`, so `4 of 6` is not found
# inside `14 of 6`. A page that links no evaluation has every figure refused,
# because a figure with no evaluation behind it is what #1882 exists to stop.
status_figure_judge() {
    status_evaluations "$1" >"$scratch/sfj.evals"
    status_figures "$1" | while IFS="$(printf '\t')" read -r sfj_line sfj_figure; do
        sfj_found=no
        while read -r sfj_eval; do
            if [ -f "$sfj_eval" ] && grep -Fqw -e "$sfj_figure" "$sfj_eval"; then
                sfj_found=yes
                break
            fi
        done <"$scratch/sfj.evals"
        [ "$sfj_found" = yes ] || echo "$sfj_line: $sfj_figure is in no evaluation the Status blockquote links"
    done
}

# retired_milestone_judge FILE — a milestone named by its retired label, `M7` or
# `M6b`. HW-PD-0008 made every open milestone a version, so a label of that shape
# names something the board no longer holds. A label is `M`, digits and an
# optional `b`, standing alone: no letter, digit, `#`, `_` or `-` before it and
# no letter, digit or `_` after it. It is refused wherever it stands, except
# where a coordinate follows it — a space, a comma, a full stop or a minus and
# then a digit — because that is the moveto of an SVG path (`M12 4`, `M3,12`,
# `M12-4`) and not a milestone. awk has no lookaround, so each candidate is
# taken in turn and its neighbors read by hand.
retired_milestone_judge() {
    awk '
        {
            rest = $0
            before = ""
            while (match(rest, /M[0-9]+b?/)) {
                pre = (RSTART > 1) ? substr(rest, RSTART - 1, 1) : substr(before, length(before), 1)
                c1 = substr(rest, RSTART + RLENGTH, 1)
                c2 = substr(rest, RSTART + RLENGTH + 1, 1)
                label = 1
                if (pre ~ /[A-Za-z0-9#_-]/) label = 0
                if (c1 ~ /[A-Za-z0-9_]/) label = 0
                if (c1 ~ /[ ,.-]/ && c2 ~ /[0-9]/) label = 0
                if (label) {
                    print NR ": a retired milestone label, and HW-PD-0008 made every open milestone a version"
                    break
                }
                before = before substr(rest, 1, RSTART + RLENGTH - 1)
                rest = substr(rest, RSTART + RLENGTH)
            }
        }
    ' "$1"
}

# release_names_raw FILE MODE — every release asset name the file states, one
# per line, in the order it meets them, with the tag reduced to `<tag>` however
# the file spells it.
#
# MODE `page` reads the fences and the inline code spans of a Markdown file and
# nothing else, because a name a reader is told to type is a name written in
# code. MODE `workflow` reads a YAML file with its comments removed, because a
# comment in a workflow explains a name and never uploads one.
#
# Only the three spellings of the tag that a workflow can put into an asset name
# are normalized. Every other `${{ … }}` is left alone, so a name built from the
# wrong expression reads as the wrong name here rather than as the right one.
# On a page, the one literal tag its `git checkout` fence pins also reads as
# `<tag>`, and no other version does.
release_names_raw() {
    [ -f "$1" ] || return 0
    rn_pin=
    [ "$2" = page ] && rn_pin=$(pinned_tag_of "$1")
    case "$2" in
        page)
            awk '
                function spans(s,   i, run, open, rest, j) {
                    while ((i = index(s, "`")) > 0) {
                        s = substr(s, i)
                        run = 0
                        while (substr(s, run + 1, 1) == "`") run++
                        open = substr(s, 1, run)
                        rest = substr(s, run + 1)
                        j = index(rest, open)
                        if (j == 0) return
                        print substr(rest, 1, j - 1)
                        s = substr(rest, j + run)
                    }
                }
                /^[ \t]*```/ { fence = 1 - fence; next }
                fence { print; next }
                { spans($0) }
            ' "$1"
            ;;
        workflow)
            awk '
                /^[ \t]*#/ { next }
                { sub(/[ \t]#.*$/, ""); print }
            ' "$1"
            ;;
        *) return ;;
    esac |
        sed -e 's/\${{ *github\.ref_name *}}/<tag>/g' \
            -e 's/\${{ *inputs\.tag *}}/<tag>/g' \
            -e 's/\${{ *steps\.tag\.outputs\.tag *}}/<tag>/g' \
            -e 's/\${TAG}/<tag>/g' -e 's/\$TAG/<tag>/g' |
        awk -v pin="$rn_pin" '
            {
                s = $0
                # #975. A page that tells a reader to download one release
                # spells its tag out. Only the tag its own `git checkout`
                # fence pins reads as `<tag>`, so a download of any other
                # version names an asset the comparison does not have.
                if (pin != "") {
                    lit = "headwater-" pin "-"
                    while ((i = index(s, lit)) > 0)
                        s = substr(s, 1, i - 1) "headwater-<tag>-" substr(s, i + length(lit))
                }
                # #1601. The Windows archive is a zip, read by its tag prefix:
                # `<tag>` or a literal `v…` tag. The taxonomy zip, which the
                # page names as `headwater-standard-<version>.zip`, carries no
                # tag, and `taxonomy_asset_name_of` reads it.
                while (match(s, /headwater-[A-Za-z0-9._<>-]+\.tar\.gz(\.sha256)?|headwater-(<tag>|v[0-9][A-Za-z0-9.]*)-[A-Za-z0-9._-]+\.zip(\.sha256)?/)) {
                    print substr(s, RSTART, RLENGTH)
                    s = substr(s, RSTART + RLENGTH)
                }
            }
        '
}

# release_archives_of FILE MODE — the archive names alone, sorted and unique,
# with a `.sha256` companion folded onto the archive it covers. This is the set
# the judge below compares, and an empty one is red at the call site: a page
# that names no download and a workflow that uploads nothing agree with each
# other and leave a reader nowhere.
release_archives_of() {
    release_names_raw "$1" "$2" | sed 's/\.sha256$//' | LC_ALL=C sort -u
}

# release_checksums_of FILE MODE — the `.sha256` names alone, sorted and unique.
release_checksums_of() {
    release_names_raw "$1" "$2" | grep '\.sha256$' | LC_ALL=C sort -u
}

# oneline — a list of names as one line, for a verdict sentence.
oneline() {
    printf '%s\n' "$1" | tr '\n' ' ' | sed -e 's/  *$//' -e 's/^ *//'
}

# release_offer_of INSTALL-PAGE README — what the two pages offer for download,
# as a page the `page` mode of the readers above reads: one fence that holds the
# tag the install page checks out, the text of the install page with its
# comments and tags removed, and the README's own archive fence, which
# `readme-install-block.sh` prints for the `archive` route.
#
# The install page is where the archives are listed (#2620). It names each
# archive, and it names the checksum of a tarball by one sentence for all of
# them, `Each archive has a .sha256 file beside it`. So that sentence is what
# puts `<name>.sha256` in the offer for each tarball, and an install page that
# loses it offers none. The Windows lines name their checksum themselves.
release_offer_of() {
    echo '```'
    awk '
        {
            s = $0
            while (1) {
                if (incom) {
                    i = index(s, "-->")
                    if (i == 0) { s = ""; break }
                    s = substr(s, i + 3); incom = 0
                }
                i = index(s, "<!--")
                if (i == 0) break
                printf "%s", substr(s, 1, i - 1)
                s = substr(s, i + 4); incom = 1
            }
            print s
        }
    ' "$1" | sed -e 's/<[^>]*>//g' -e 's/&gt;/>/g' -e 's/^[ \t]*\$ //' -e 's/^[ \t]*PS> //' >"$scratch/offer.text"
    cat "$scratch/offer.text"
    if grep -qF 'Each archive has a .sha256 file beside it' "$scratch/offer.text"; then
        grep -oE 'headwater-[A-Za-z0-9._-]+\.tar\.gz' "$scratch/offer.text" | sort -u | sed 's/$/.sha256/'
    fi
    sh "$root/tools/repo/readme-install-block.sh" "$2" archive 2>/dev/null
    echo '```'
}

# release_asset_judge PAGE WORKFLOW — the coupling this group exists for, as one
# word or one sentence.
#
# A tag-triggered job runs zero times on a pull request, so the name it uploads
# and the name the page tells a stranger to download are two strings that no run
# of anything ever compares. When they differ, the reader gets a 404 and every
# gate in this repository stays green. This judge is the comparison, and it runs
# on every push because it reads two files rather than a release.
release_asset_judge() {
    ra_page=$(release_archives_of "$1" page)
    ra_flow=$(release_archives_of "$2" workflow)
    if [ -z "$ra_page" ] && [ -z "$ra_flow" ]; then
        echo "neither the page nor the workflow names an asset"
    elif [ -z "$ra_page" ]; then
        echo "the workflow uploads an asset and the page names none"
    elif [ -z "$ra_flow" ]; then
        echo "the page names an asset and the workflow uploads none"
    elif [ "$ra_page" = "$ra_flow" ]; then
        echo ok
    else
        echo "the page names $(oneline "$ra_page") and the workflow uploads $(oneline "$ra_flow")"
    fi
}

# release_checksum_judge PAGE WORKFLOW — the same comparison over the checksum
# beside the archive. Separate from the archive judge because a missing checksum
# is a different failure from a wrong name: the download works and nothing the
# reader can run says the bytes are the ones this repository built.
release_checksum_judge() {
    rc_page=$(release_checksums_of "$1" page)
    rc_flow=$(release_checksums_of "$2" workflow)
    if [ -z "$rc_page" ] && [ -z "$rc_flow" ]; then
        echo "neither the page nor the workflow names a checksum"
    elif [ -z "$rc_page" ]; then
        echo "the workflow writes a checksum the page tells nobody to read"
    elif [ -z "$rc_flow" ]; then
        echo "the page names a checksum the workflow does not write"
    elif [ "$rc_page" = "$rc_flow" ]; then
        echo ok
    else
        echo "the page names $(oneline "$rc_page") and the workflow writes $(oneline "$rc_flow")"
    fi
}

# release_yaml_text FILE — a workflow with its comments removed, which is what
# every judge below reads. A rule that a comment can satisfy is not a rule.
release_yaml_text() {
    [ -f "$1" ] || return 0
    awk '
        /^[ \t]*#/ { next }
        { sub(/[ \t]#.*$/, ""); print }
    ' "$1"
}

# release_tag_patterns FILE — the tag globs the workflow triggers on, one per
# line. Both YAML shapes are read, the block sequence and the inline flow list,
# because a file written either way triggers the same runs.
release_tag_patterns() {
    [ -f "$1" ] || return 0
    awk '
        /^[ \t]*#/ { next }
        /^[a-zA-Z]/ { on = ($0 ~ /^on:/); tags = 0 }
        !on { next }
        /^[ \t]*tags:/ {
            rest = $0
            sub(/^[ \t]*tags:[ \t]*/, "", rest)
            if (rest == "") { tags = 1; next }
            gsub(/[][,]/, " ", rest)
            n = split(rest, f, " ")
            for (i = 1; i <= n; i++) if (f[i] != "") print f[i]
            next
        }
        tags && /^[ \t]*-[ \t]*/ {
            v = $0
            sub(/^[ \t]*-[ \t]*/, "", v)
            print v
            next
        }
        tags { tags = 0 }
    ' "$1" | tr -d "'\""
}

# release_trigger_judge WORKFLOW TAG — does a tag of the form the fence pins
# start this workflow at all? A trigger nobody can provoke from a pull request
# is the one line in this change that no run exercises before a tag is cut.
release_trigger_judge() {
    rt_pats=$(release_tag_patterns "$1")
    if [ -z "$rt_pats" ]; then
        echo "the workflow triggers on no tag pattern, so pushing a tag runs nothing"
        return
    fi
    if [ -z "$2" ]; then
        echo "there is no tag to match, because the fence pins none"
        return
    fi
    for rt_p in $rt_pats; do
        # shellcheck disable=SC2254
        case "$2" in
            $rt_p)
                echo ok
                return
                ;;
        esac
    done
    echo "the tag the fence pins ($2) matches none of $(oneline "$rt_pats")"
}

# release_write_judge WORKFLOW — the token permission `gh release upload` needs.
# The workflow-level default in this repository is `contents: read`, and a job
# that inherits it fails at the upload after it has built everything.
release_write_judge() {
    if release_yaml_text "$1" | grep -q '^[ 	]*contents:[ 	]*write[ 	]*$'; then
        echo ok
    else
        echo "no job declares \`contents: write\`, so the upload runs with a read-only token"
    fi
}

# release_dispatch_judge WORKFLOW — a hand entry point against a tag that is
# already cut. Without it the only way to exercise any of this is to cut a tag,
# and a tag is cut once.
release_dispatch_judge() {
    if release_yaml_text "$1" | grep -q '^[ 	]*workflow_dispatch:[ 	]*$'; then
        echo ok
    else
        echo "no \`workflow_dispatch\`, so a tag already cut can never be given an asset"
    fi
}

# release_uploaded_names FILE — the asset names the workflow ACTUALLY HANDS to
# `gh release upload` or `gh release create`, one per line, resolved through
# the shell assignments the file makes.
#
# The judges above read the names the workflow DECLARES, and a declaration is
# not an upload. Deleting the upload line entirely, or passing the checksum and
# not the archive, leaves every name in this file exactly where it was and
# reproduces the same 404 the group exists to prevent — which is what a review
# of the first cut of this group found, and which is why this function reads the
# command rather than the file.
#
# `create` reads the same way `upload` always has: everything past the verb
# token that is not a flag and not the flag's own argument. `v0.1.1` is why
# `create` is a second verb here and not the only one left — GitHub made a
# release immutable the moment `create` returns, so `release.yml` moved the
# asset arguments onto that call and dropped the `upload` call that followed
# it, and this function now has two calls to recognize rather than the one
# call a workflow can still legally make twice.
#
# Resolution is file-scope rather than step-scope, because the two steps here
# pass the value between them through `$GITHUB_ENV` and a step-scope reader
# would see an unassigned variable in the step that does the upload. An operand
# naming a variable that nothing assigns is printed as `unresolved:<name>`, so a
# renamed variable is a wrong name here rather than a missing one.
#
# Quotes are stripped before parsing because nothing below depends on them and
# an operand is quoted or bare in different hands.
release_uploaded_names() {
    [ -f "$1" ] || return 0
    release_yaml_text "$1" |
        sed -e 's/\${{ *github\.ref_name *}}/<tag>/g' \
            -e 's/\${{ *inputs\.tag *}}/<tag>/g' \
            -e 's/\${{ *steps\.tag\.outputs\.tag *}}/<tag>/g' \
            -e 's/\${TAG}/<tag>/g' -e 's/\$TAG/<tag>/g' |
        tr -d '\42\47' |
        awk '
            {
                line = $0
                sub(/^[ \t]+/, "", line)
                if (match(line, /^[A-Za-z_][A-Za-z0-9_]*=/)) {
                    var[substr(line, 1, RLENGTH - 1)] = substr(line, RLENGTH + 1)
                    next
                }
                if (index(line, "gh release upload") > 0 || index(line, "gh release create") > 0) upload[++u] = line
            }
            END {
                for (i = 1; i <= u; i++) {
                    n = split(upload[i], w, /[ \t]+/)
                    seen = 0
                    for (j = 1; j <= n; j++) {
                        t = w[j]
                        if (t == "upload" || t == "create") { seen = 1; continue }
                        if (!seen || t ~ /^-/) continue
                        if (t ~ /^\$\{?[A-Za-z_][A-Za-z0-9_]*\}?$/) {
                            key = t
                            gsub(/[${}]/, "", key)
                            t = (key in var) ? var[key] : "unresolved:" key
                        }
                        # The Windows zip by its tag prefix, as `release_names_raw` reads it.
                        if (t ~ /headwater-[A-Za-z0-9._<>-]+\.tar\.gz/ || t ~ /headwater-(<tag>|v[0-9][A-Za-z0-9.]*)-[A-Za-z0-9._-]+\.zip/ || t ~ /^unresolved:/)
                            print t
                    }
                }
            }
        ' | LC_ALL=C sort -u
}

# release_uploaded_debs WORKFLOW — the Debian packages `gh release create`
# attaches, resolved the way `release_uploaded_names` resolves an archive.
release_uploaded_debs() {
    [ -f "$1" ] || return 0
    release_yaml_text "$1" |
        tr -d '\42\47' |
        awk '
            {
                line = $0
                sub(/^[ \t]+/, "", line)
                if (match(line, /^[A-Za-z_][A-Za-z0-9_]*=/)) {
                    var[substr(line, 1, RLENGTH - 1)] = substr(line, RLENGTH + 1)
                    next
                }
                if (index(line, "gh release create") > 0) create[++u] = line
            }
            END {
                for (i = 1; i <= u; i++) {
                    n = split(create[i], w, /[ \t]+/)
                    for (j = 1; j <= n; j++) {
                        t = w[j]
                        if (t ~ /^\$\{?[A-Za-z_][A-Za-z0-9_]*\}?$/) {
                            key = t
                            gsub(/[${}]/, "", key)
                            if (key in var) t = var[key]
                        }
                        if (t ~ /\.deb$/) print t
                    }
                }
            }
        ' | LC_ALL=C sort -u
}

# release_upload_judge PAGE WORKFLOW — the page's offer against the command that
# attaches the files, rather than against the names the file writes down.
release_upload_judge() {
    ru_page=$(release_names_raw "$1" page | LC_ALL=C sort -u)
    ru_up=$(release_uploaded_names "$2")
    if [ -z "$ru_up" ]; then
        echo "no \`gh release upload\` or \`gh release create\` hands over an asset, so the tag gets nothing"
    elif [ -z "$ru_page" ]; then
        echo "the upload attaches an asset and the page offers none"
    elif [ "$ru_page" = "$ru_up" ]; then
        echo ok
    else
        echo "the page offers $(oneline "$ru_page") and the upload attaches $(oneline "$ru_up")"
    fi
}

# release_smoke_jobs WORKFLOW — the ids of the jobs whose id starts with
# `smoke`, one per line: the jobs that run an archive on a host that did not
# build it.
release_smoke_jobs() {
    release_yaml_text "$1" | awk '
        /^[a-zA-Z]/ { injobs = ($0 ~ /^jobs:/); next }
        injobs && /^  [A-Za-z_][A-Za-z0-9_-]*:[ \t]*$/ {
            id = $0
            sub(/^  /, "", id)
            sub(/:[ \t]*$/, "", id)
            if (id ~ /^smoke/) print id
        }
    ' | LC_ALL=C sort -u
}

# release_publish_needs WORKFLOW — the `needs:` of the job that runs
# `gh release create`, one id per line. Both YAML shapes of a `needs:` value
# are read: the inline flow list and a single bare id.
release_publish_needs() {
    release_yaml_text "$1" | awk '
        /^[a-zA-Z]/ { injobs = ($0 ~ /^jobs:/); next }
        injobs && /^  [A-Za-z_][A-Za-z0-9_-]*:[ \t]*$/ {
            if (creates) { print needs; exit }
            needs = ""
            next
        }
        injobs && /^    needs:/ {
            v = $0
            sub(/^    needs:[ \t]*/, "", v)
            gsub(/[][,]/, " ", v)
            needs = v
            next
        }
        injobs && index($0, "gh release create") { creates = 1 }
        END { if (creates) print needs }
    ' | tr ' ' '\n' | grep . | LC_ALL=C sort -u
}

# release_gate_judge WORKFLOW — does the job that creates the release wait on
# every job that runs an archive on a host that did not build it?
#
# The build job runs each binary on the host that built it, which is the one
# host guaranteed to have what the binary links against. A stranger on an older
# Linux or on a Mac is not that host, and #975 is the issue that found the only
# archive a release carried ran on neither. A smoke job that the release does
# not wait on is a report after the fact rather than a gate.
#
# Waiting is not enough on its own. The judge also refuses a publish `if:`
# that overrides the wait, a smoke job that cannot fail, and a smoke job that
# runs some archive other than the one a stranger downloads for its platform.
release_gate_judge() {
    rg_smoke=$(release_smoke_jobs "$1")
    if [ -z "$rg_smoke" ]; then
        echo "no job runs an archive on a host that did not build it, so nothing stops a release whose archive cannot run"
        return
    fi
    rg_needs=$(release_publish_needs "$1")
    rg_missing=$(printf '%s\n' "$rg_smoke" | awk -v needs="$(oneline "$rg_needs")" '
        BEGIN { n = split(needs, a, " "); for (i = 1; i <= n; i++) have[a[i]] = 1 }
        !($0 in have)
    ')
    if [ -n "$rg_missing" ]; then
        echo "the job that creates the release does not wait on $(oneline "$rg_missing")"
        return
    fi

    # A `needs:` holds only while the job's `if:` keeps the default
    # `success()`. Any other status function lets the job run after a need
    # failed, so the release is created whatever the smoke jobs did.
    #
    # The match ignores case, because an expression does: the runner's parser
    # looks a function name up in a dictionary built with
    # `StringComparer.OrdinalIgnoreCase` (actions/runner,
    # src/Sdk/DTExpressions2/Expressions2/ExpressionParser.cs,
    # `ExtensionFunctions`), so `Always()` is `always()`. A job-level `if:` is
    # evaluated by the service rather than by the runner, and nothing
    # published says the service differs, so this reads the two alike.
    rg_facts=$(release_job_facts "$1")
    rg_override=$(printf '%s\n' "$rg_facts" | awk -F '\t' '
        $2 == "creates" { creator[$1] = 1 }
        $2 == "if" { cond[$1] = cond[$1] " " $3 }
        END {
            for (j in creator) {
                c = cond[j]
                if (match(tolower(c), /always\(\)|!?[ \t]*cancelled\(\)|failure\(\)/)) {
                    print substr(c, RSTART, RLENGTH)
                    exit
                }
            }
        }
    ')
    if [ -n "$rg_override" ]; then
        echo "the job that creates the release calls $rg_override in its \`if:\`, so it runs whatever the smoke jobs did"
        return
    fi

    # A smoke job that cannot fail holds nothing. `continue-on-error` at job
    # level or on any step, with any value other than `false`, swallows it.
    rg_soft=$(printf '%s\n' "$rg_facts" | awk -F '\t' -v smoke="$(oneline "$rg_smoke")" '
        BEGIN { n = split(smoke, a, " "); for (i = 1; i <= n; i++) s[a[i]] = 1 }
        $2 == "coe" && ($1 in s) && $3 != "false" { print $1 "\t" $3; exit }
    ')
    if [ -n "$rg_soft" ]; then
        echo "${rg_soft%%	*} sets \`continue-on-error: ${rg_soft#*	}\`, so a broken archive does not stop the release"
        return
    fi

    # A smoke job runs a target when the artifact it downloads and the asset
    # it unpacks both name that target. One that downloads one archive and
    # unpacks another runs neither.
    rg_split=$(printf '%s\n' "$rg_facts" | awk -F '\t' -v smoke="$(oneline "$rg_smoke")" '
        BEGIN { n = split(smoke, a, " "); for (i = 1; i <= n; i++) s[a[i]] = 1 }
        ($1 in s) && $2 == "download" { dl[$1] = $3 }
        ($1 in s) && $2 == "asset" { as[$1] = $3 }
        END {
            for (i = 1; i <= n; i++) {
                j = a[i]
                if (dl[j] != as[j]) {
                    d = (dl[j] == "") ? "no artifact" : dl[j]
                    r = (as[j] == "") ? "no named archive" : "the " as[j] " archive"
                    print j " downloads " d " and runs " r
                    exit
                }
            }
        }
    ')
    if [ -n "$rg_split" ]; then
        echo "$rg_split"
        return
    fi

    # #1601. A smoke job that downloads a target no build row makes has
    # nothing to run, so the page and the upload can both name an archive
    # that no run of the workflow ever builds.
    rg_orphan=$(printf '%s\n' "$rg_facts" | awk -F '\t' -v smoke="$(oneline "$rg_smoke")" -v built="$(oneline "$(release_build_targets "$1")")" '
        BEGIN {
            n = split(smoke, a, " "); for (i = 1; i <= n; i++) s[a[i]] = 1
            m = split(built, b, " "); for (i = 1; i <= m; i++) t[b[i]] = 1
        }
        ($1 in s) && $2 == "download" && $3 != "headwater-deb" && !($3 in t) { print $1 "\t" $3; exit }
    ')
    if [ -n "$rg_orphan" ]; then
        echo "${rg_orphan%%	*} runs the ${rg_orphan#*	} archive, and no build row makes it"
        return
    fi

    # #1601. `--version` shows that the binary starts, and not that it can
    # read a lock, walk a tree and run the rules on its platform. Every smoke
    # job that runs an archive also runs `./headwater check --root <corpus>`.
    # The APT smoke job installs a package built from the musl archive, which
    # `smoke-linux` already runs, so it is exempt.
    rg_nocheck=$(printf '%s\n' "$rg_facts" | awk -F '\t' -v smoke="$(oneline "$rg_smoke")" '
        BEGIN { n = split(smoke, a, " "); for (i = 1; i <= n; i++) s[a[i]] = 1 }
        ($1 in s) && $2 == "asset" && $3 != "headwater-deb" { runs[$1] = 1 }
        ($1 in s) && $2 == "check" { checks[$1] = 1 }
        END {
            for (i = 1; i <= n; i++) {
                j = a[i]
                if ((j in runs) && !(j in checks)) { print j; exit }
            }
        }
    ')
    if [ -n "$rg_nocheck" ]; then
        echo "$rg_nocheck runs no \`headwater check\` over a corpus, so an archive that cannot read one still ships"
        return
    fi

    # Every build target has a smoke job, except the gnu row: the build host
    # already runs that archive, the release has always carried it, and
    # release.yml says in its matrix comment why no second host is asked to.
    rg_run=$(printf '%s\n' "$rg_facts" | awk -F '\t' -v smoke="$(oneline "$rg_smoke")" '
        BEGIN { n = split(smoke, a, " "); for (i = 1; i <= n; i++) s[a[i]] = 1 }
        ($1 in s) && $2 == "asset" { print $3 }
    ')
    rg_unrun=$(release_build_targets "$1" | grep -vx 'x86_64-unknown-linux-gnu' | awk -v run="$(oneline "$rg_run")" '
        BEGIN { n = split(run, a, " "); for (i = 1; i <= n; i++) have[a[i]] = 1 }
        !($0 in have)
    ')
    if [ -n "$rg_unrun" ]; then
        echo "no smoke job runs the $(oneline "$rg_unrun") archive"
        return
    fi

    # #764. A Debian package the release attaches is installed by a smoke job
    # through apt, or a package that apt refuses ships all the same.
    rg_debs=$(release_uploaded_debs "$1")
    if [ -n "$rg_debs" ] && ! printf '%s\n' "$rg_run" | grep -qx 'headwater-deb'; then
        echo "no smoke job installs the $(oneline "$rg_debs") package the release attaches"
    else
        echo ok
    fi
}

# release_build_targets WORKFLOW — the `target:` of every build-matrix row,
# one per line.
release_build_targets() {
    release_yaml_text "$1" | sed -n 's/^ *- target:[ \t]*\([^ \t]*\)[ \t]*$/\1/p' | LC_ALL=C sort -u
}

# release_job_facts WORKFLOW — what the gate judge reads of each job, one
# tab-separated line per fact: `JOB if TEXT` for the job-level `if:` (a block
# scalar is joined onto one line), `JOB coe VALUE` for every
# `continue-on-error:` in the job at any depth, `JOB download NAME` for the
# `name:` a `download-artifact` step asks for, `JOB asset TARGET` for the
# target an `asset=` names as `headwater-${TAG}-TARGET.tar.gz`, and
# `JOB creates` for the job that runs `gh release create`, and `JOB check` for
# a line that starts the unpacked `./headwater check` (or `./headwater.exe
# check`, with the Windows zip's `.zip` read like `.tar.gz` above), after an optional
# `env [-i] NAME=value ...`, with a `--root`. A line that holds `&`, `|` or
# `;` is not one, because each can leave the exit status unread, and neither
# is a line that opens with `echo`, `:` or anything else (#1601). A `deb=` that names
# `headwater_…_amd64.deb` is `JOB asset headwater-deb`, because the package
# travels as the `headwater-deb` artifact and not under a target (#764).
release_job_facts() {
    release_yaml_text "$1" | awk -v q="'" '
        function indent(s) { match(s, /^ */); return RLENGTH }
        function trim(s) { gsub(/^[ \t]+|[ \t]+$/, "", s); return s }
        function unquote(s) { s = trim(s); gsub("^[\"" q "]|[\"" q "]$", "", s); return s }
        /^[a-zA-Z]/ { injobs = ($0 ~ /^jobs:/); job = ""; next }
        !injobs { next }
        /^  [A-Za-z_][A-Za-z0-9_-]*:[ \t]*$/ {
            job = $0
            sub(/^  /, "", job)
            sub(/:[ \t]*$/, "", job)
            inif = 0; download = 0
            next
        }
        job == "" { next }
        inif {
            if ($0 ~ /^[ \t]*$/ || indent($0) > 4) { printf "%s\tif\t%s\n", job, trim($0); next }
            inif = 0
        }
        /^    if:/ {
            v = $0
            sub(/^    if:[ \t]*/, "", v)
            if (v ~ /^[|>]/) inif = 1
            else printf "%s\tif\t%s\n", job, trim(v)
            next
        }
        /^ +continue-on-error:/ {
            v = $0
            sub(/^ +continue-on-error:[ \t]*/, "", v)
            printf "%s\tcoe\t%s\n", job, unquote(v)
            next
        }
        /uses:[ \t]*actions\/download-artifact/ { download = 1; next }
        download && /^ +- / { download = 0 }
        download && /^ +name:/ {
            v = $0
            sub(/^ +name:[ \t]*/, "", v)
            printf "%s\tdownload\t%s\n", job, unquote(v)
            download = 0
            next
        }
        /^ +asset=/ {
            v = $0
            sub(/^ +asset=[ \t]*/, "", v)
            v = unquote(v)
            if (sub(/^headwater-\$\{TAG\}-/, "", v) && (sub(/\.tar\.gz$/, "", v) || sub(/\.zip$/, "", v)))
                printf "%s\tasset\t%s\n", job, v
            next
        }
        /^ +deb=/ {
            v = $0
            sub(/^ +deb=[ \t]*/, "", v)
            if (unquote(v) ~ /^headwater_.*_amd64\.deb$/) printf "%s\tasset\theadwater-deb\n", job
            next
        }
        index($0, "gh release create") { printf "%s\tcreates\n", job }
        /\.\/headwater(\.exe)?[ \t]+check([ \t]|$)/ {
            v = trim($0)
            if (v ~ /^(env([ \t]+-i)?([ \t]+[A-Za-z_][A-Za-z0-9_]*=[^ \t]*)*[ \t]+)?\.\/headwater(\.exe)?[ \t]+check([ \t]|$)/ && v ~ /[ \t]--root[ \t=]/ && v !~ /[&|;]/)
                printf "%s\tcheck\n", job
        }
    '
}

# workflow_step_run WORKFLOW NAME — the body of the `run: |` block of the step
# whose `name:` is NAME, with the block indentation removed, so what comes out
# is a runnable script. Reading the step BY ITS NAME rather than by a line
# number is what lets the case below run the workflow's own text instead of
# describing it.
workflow_step_run() {
    awk -v want="$2" '
        !seen && index($0, "- name: " want) { instep = 1; seen = 1; next }
        instep && !inrun && /^[ \t]*run: \|/ { inrun = 1; next }
        inrun {
            if ($0 ~ /^[ \t]*$/) { print ""; next }
            if ($0 !~ /^          /) exit
            line = $0
            sub(/^          /, "", line)
            print line
            next
        }
        instep && /^[ \t]*- name:/ { exit }
    ' "$1"
}

# release_notes_judge WORKFLOW — `ok`, or the sentence that says why the release
# this workflow creates would state no digest.
#
# `--generate-notes` writes a list of merged pull requests and a compare link.
# It states no `release.digest`, and `v0.1.2` is the release that proves it, so
# a `gh release create` carrying that flag ALONE is the defect rather than the
# fix. The second flag is what `release-taxonomy.yml` already passes.
release_notes_judge() {
    rnj_line=$(grep 'gh release create' "$1" | grep -v '^[ \t]*#' | head -1)
    if [ -z "$rnj_line" ]; then
        echo "no \`gh release create\` line, so this workflow makes no release to state a digest in"
        return 0
    fi
    case $rnj_line in
        *--notes*) echo ok ;;
        *--generate-notes*)
            echo "\`gh release create\` passes \`--generate-notes\` and nothing else, and generated notes are a list of merged pull requests: the release would state no \`release.digest\`" ;;
        *) echo "\`gh release create\` passes no notes flag at all, so the release would state no \`release.digest\`" ;;
    esac
}

# engine_digest_claim_judge README WORKFLOW — `ok`, or the sentence that quotes
# the README's claim that an engine release states no digest, when the engine
# release WORKFLOW does state one.
#
# The property comes from the workflow through `release_notes_judge`, never
# from a literal: where the workflow passes a notes file (the step "The digest
# the package in this tree publishes" writes `release.digest: <value>` into
# it), the README may not tell a reader that an engine release states no
# digest. Where the workflow states none, the README's claim is true and the
# judge has nothing to refuse. #1336 found the claim on the README after
# HW-DR-0090 made it false.
#
# The claim is read in the three shapes a negation takes in English: "states
# no digest" in either number ("releases state no"), "does not state a
# digest", and "no engine release states a digest". A sentence that says the
# release states the digest carries none of the three and passes (#1406).
engine_digest_claim_judge() {
    [ "$(release_notes_judge "$2")" = ok ] || { echo ok; return 0; }
    edc_verb='(states?|carr(y|ies)|ha(s|ve))'
    edc_what='(`release\.digest`|digest)'
    edc_claim=$(awk '/^```/{f=!f; next} !f' "$1" \
        | grep -oiE "[^.]*engine release[^.]*($edc_verb no|(does|do) not (state|carry|have)( a| any)?) $edc_what[^.]*\\.|[^.]*no engine releases? $edc_verb( a| any)? $edc_what[^.]*\\." \
        | head -1 | sed 's/^ *//')
    if [ -z "$edc_claim" ]; then
        echo ok
    else
        echo "the README says \"$edc_claim\", but \`gh release create\` in the engine workflow passes a notes file that the step \"The digest the package in this tree publishes\" opens with \`release.digest\`"
    fi
}

# apt_condition_judge PAGE WORKFLOW — `ok`, or the sentence that says the
# explanation page's apt row states the APT signature with no condition while
# the workflow signs only under one.
#
# The step "Sign the APT metadata" exits 0 with a warning when the
# `APT_SIGNING_KEY` secret is empty, so the release then carries no signed
# metadata and the site serves no repository. Where the step has that early
# exit, the apt row of the route table must name the secret (#1336). Where the
# step signs unconditionally, the row may state the signature alone.
#
# The row is one of three places a reader meets the condition. The bold lead
# of the numbered item on the APT signature is what a reader who skims reads,
# and the front-matter summary is what `headwater explain` and a search show,
# so each of those states the condition too (#1406). A step the judge cannot
# find is a refusal: an empty read is not a step that signs unconditionally.
apt_condition_judge() {
    workflow_step_run "$2" "Sign the APT metadata" >"$scratch/apt-step.sh"
    if ! [ -s "$scratch/apt-step.sh" ]; then
        echo "no step named \"Sign the APT metadata\" with a \`run: |\` block in the engine workflow, so nothing says whether the APT signature has a condition"
        return 0
    fi
    if ! grep -qE -- '-z "\$\{?APT_SIGNING_KEY\}?"' "$scratch/apt-step.sh"; then
        echo ok
        return 0
    fi
    acj_row=$(grep '^| the `headwater` binary in a Debian package |' "$1" | head -1)
    case $acj_row in
        '') echo "the page has no apt row in its route table, so it states nothing an adopter can check the condition against"; return 0 ;;
        *APT_SIGNING_KEY*) ;;
        *) echo "the apt row of the route table states the signature and not the \`APT_SIGNING_KEY\` secret, but the step \"Sign the APT metadata\" exits 0 and signs nothing when that secret is empty"; return 0 ;;
    esac
    # The lead: the bold text that opens a numbered item and names the APT
    # repository or its metadata together with signing.
    acj_lead=$(sed -n 's/^[0-9][0-9]*\. \*\*\([^*]*\)\*\*.*/\1/p' "$1" \
        | grep 'APT' | grep -i 'sign' | head -1)
    case $acj_lead in
        '') echo "the page has no numbered item whose bold lead states the APT signature, so its reader meets the condition in the route table alone"; return 0 ;;
        *[Ww]hen*|*secret*|*APT_SIGNING_KEY*) ;;
        *) echo "the lead \"$acj_lead\" states the APT signature and not its condition, but the step \"Sign the APT metadata\" exits 0 and signs nothing when \`APT_SIGNING_KEY\` is empty"; return 0 ;;
    esac
    # The summary: the sentence of the front-matter summary that names the
    # APT repository.
    acj_summary=$(sed -n '1,/^---$/{/^summary:/p;}' "$1" | head -1 \
        | sed 's/^summary: *"\{0,1\}//; s/"$//' | tr '.' '\n' \
        | grep 'APT' | head -1 | sed 's/^ *//')
    case $acj_summary in
        '') echo ok ;;
        *[Ww]hen*|*secret*|*APT_SIGNING_KEY*) echo ok ;;
        *) echo "the summary says \"$acj_summary.\" and not when the repository exists, but the step \"Sign the APT metadata\" exits 0 and signs nothing when \`APT_SIGNING_KEY\` is empty" ;;
    esac
}

# release_pipe_steps FILE MODE — the steps of a workflow whose shell reads a
# command through a pipe inside a substitution. MODE `offenders` names the ones
# that do not set `pipefail`; MODE `guarded` names the ones that do.
#
# GitHub's default shell for a `run:` block on Linux is `bash -e {0}` and not
# `bash -eo pipefail {0}`, so `x=$(cmd | filter)` takes the filter's exit status
# and a command that refused to run leaves `x` empty at exit 0. The version
# guard in `release.yml` passed for every tag on that alone. It is the same trap
# this repository's own run policy states as "never pipe a gate", and nothing
# read a workflow for it until now.
release_pipe_steps() {
    [ -f "$1" ] || return 0
    awk -v want="$2" '
        function endblock(   t) {
            if (blk != "") {
                t = blk
                gsub(/\|\|/, "", t)
                if (blk ~ /\$\(/ && t ~ /\|/) {
                    if (blk ~ /pipefail/) { if (want == "guarded") print step }
                    else if (want == "offenders") print step
                }
            }
            blk = ""
        }
        /^[ \t]*-[ \t]*name:/ {
            endblock()
            step = $0
            sub(/^[ \t]*-[ \t]*name:[ \t]*/, "", step)
            next
        }
        /^[ \t]*run:[ \t]*\|[ \t]*$/ { endblock(); ind = index($0, "run:"); inblk = 1; next }
        inblk {
            if ($0 ~ /^[ \t]*$/) next
            if (match($0, /[^ \t]/) < ind) { endblock(); inblk = 0 }
            else { blk = blk $0 "\n"; next }
        }
        END { endblock() }
    ' "$1"
}

# taxonomy_asset_name_of FILE — the `headwater-standard-<version>.zip` name
# `release-taxonomy.yml` builds, or the page's own claim about it, with the
# version placeholder normalized to `<version>` the same way `release_names_raw`
# normalizes `$TAG` to `<tag>`: a real version on one side and a bare shell
# variable on the other are the same string once both are read this way. So a
# page that names `headwater-standard-4.2.0.zip` in a location (#1063) names
# the artifact the workflow builds, and a page that names another file does not.
taxonomy_asset_name_of() {
    [ -f "$1" ] || return 0
    grep -o 'headwater-standard-[A-Za-z0-9._${}<>-]*\.zip' "$1" |
        sed -e 's/\${VERSION}/<version>/g' -e 's/\$VERSION/<version>/g' \
            -e 's/headwater-standard-[0-9][0-9]*\.[0-9][0-9]*\.[0-9][0-9]*\.zip/headwater-standard-<version>.zip/g' |
        LC_ALL=C sort -u
}

# taxonomy_asset_judge PAGE WORKFLOW — the same coupling `release_asset_judge`
# exists for, over the second release surface #760 adds. A taxonomy tag runs
# this workflow on no pull request either, so the name it zips and the name the
# page tells a reader to expect are two strings nothing but this comparison
# ever puts side by side before the day someone cuts one.
taxonomy_asset_judge() {
    tan_page=$(taxonomy_asset_name_of "$1")
    tan_flow=$(taxonomy_asset_name_of "$2")
    if [ -z "$tan_page" ] && [ -z "$tan_flow" ]; then
        echo "neither the page nor the workflow names the taxonomy artifact"
    elif [ -z "$tan_page" ]; then
        echo "the workflow builds an artifact and the page names none"
    elif [ -z "$tan_flow" ]; then
        echo "the page names an artifact and the workflow builds none"
    elif [ "$tan_page" = "$tan_flow" ]; then
        echo ok
    else
        echo "the page names $(oneline "$tan_page") and the workflow builds $(oneline "$tan_flow")"
    fi
}

# vendor_invocations_of FILE — every `headwater taxonomy vendor …` invocation
# the page carries, one per line, read out of the page rather than written here.
# A fence and an inline code span can each carry one, so both are read. A code
# span that holds the three words and nothing after them names the verb and
# runs nothing, so it is not an invocation. The same three words on a line of a
# fence are a command somebody pastes, so there they are one, with no operand.
# An empty result is red at the call site: a judge whose population went empty
# is a judge that reports green for the wrong reason.
vendor_invocations_of() {
    awk '
        function spans(s,   i, run, open, rest, j, body) {
            while ((i = index(s, "`")) > 0) {
                s = substr(s, i)
                run = 0
                while (substr(s, run + 1, 1) == "`") run++
                open = substr(s, 1, run)
                rest = substr(s, run + 1)
                j = index(rest, open)
                if (j == 0) return
                body = substr(rest, 1, j - 1)
                if (body ~ /^headwater taxonomy vendor[ \t]+[^ \t]/) print body
                s = substr(rest, j + run)
            }
        }
        /^[ \t]*```/ { fence = 1 - fence; next }
        fence {
            line = $0
            sub(/^[ \t]+/, "", line)
            if (line ~ /^headwater taxonomy vendor([ \t]|$)/) print line
            next
        }
        { spans($0) }
    ' "$1"
}

# vendor_operand_of INVOCATION — the directory operand, or the empty string when
# the invocation names none. `vendor <dir> [--expect <digest>]` is the grammar
# `docs/interfaces/headwater-taxonomy.md` publishes, so the operand is the first
# word after the verb that is neither an option nor the value of one. `--expect`
# and `--root` are the two options here that take a value.
vendor_operand_of() {
    printf '%s\n' "$1" | awk '
        {
            for (i = 4; i <= NF; i++) {
                if ($i == "--expect" || $i == "--root") { i++; continue }
                if ($i ~ /^-/) continue
                print $i
                exit
            }
        }
    '
}

# release_digest_of FILE — the `release.digest` field of a release record. That
# is the one value the GitHub release page states, and it is the value the page
# tells a reader to paste.
#
# THE TWO SPACES IN THE PATTERN ARE THE WHOLE CORRECTNESS OF THIS FUNCTION.
# Every MEMBER of the artifact carries a `digest:` key too, at deeper
# indentation, and an unanchored match on the key name takes the first one it
# reaches. A record whose top-level `release.digest` is missing then yields a
# member's digest instead of nothing, which is a value `headwater taxonomy
# vendor` refuses — so a judge fed from here would report that a page quoting
# that member is fine while a reader following the page is turned away. That is
# the exact class of failure #775 exists to remove, and the cases below plant a
# record with no top-level digest and require the empty string.
#
# `.github/workflows/release.yml` reads the same field with the same anchor, for
# the same reason, and its own arm plants the same record.
release_digest_of() {
    awk '
        /^release:/ { block = 1; next }
        /^[^ \t#]/ { block = 0 }
        block && /^  digest:/ { print $2; exit }
    ' "$1"
}

# release_version_of FILE — the `release.version` field of a release record,
# read with the same anchor as `release_digest_of` so that a member's own
# `version:` is never taken for the package's. The engine notes name this
# version beside the digest, because a digest that names no version sent a
# reader of the v0.6.1 notes looking for a zip that was never published
# (#1986).
release_version_of() {
    awk '
        /^release:/ { block = 1; next }
        /^[^ \t#]/ { block = 0 }
        block && /^  version:/ { print $2; exit }
    ' "$1"
}

# tag_object_present TAG — whether the tag itself is in this clone. A tag that
# was never fetched and a tag whose tree has no package at the path below ask
# for opposite remedies, so the two are two findings.
tag_object_present() {
    git -C "$root" rev-parse -q --verify "$1^{tree}" >/dev/null 2>&1
}

# vendor_corpus DIR OPERAND — the part of a checkout the page's command reads:
# the pin, and the directory the invocation names. The matching arm WRITES, and
# it vendors the package over itself, so every run below happens over a copy
# under `mktemp -d` and never over this checkout. What is copied is derived from
# the operand the page states, so a page that names a different directory is
# judged against that directory.
vendor_corpus() {
    mkdir -p "$1/.headwater" "$1/$(dirname "$2")" || return 1
    cp "$root/.headwater/taxonomy.yml" "$1/.headwater/" || return 1
    cp -R "$root/$2" "$1/$(dirname "$2")/" || return 1
}

# vendor_arm CORPUS INVOCATION DIGEST OUT — runs the page's own invocation with
# the value after `--expect` replaced, writes both streams to OUT and prints the
# exit status. The working directory is CORPUS, which is what `cd headwater` on
# the page leaves a reader in, so nothing is added to the command line: the
# argument list is the page's, minus the name of the binary. `set -f` is there
# because the arguments come from a file and are split on spaces.
vendor_arm() {
    va_args=${2#headwater }
    va_args=$(printf '%s' "$va_args" | sed "s|--expect [^ ]*|--expect $3|")
    ( set -f; cd "$1" || exit 127; exec "$engine" $va_args ) >"$4" 2>&1 </dev/null
    echo $?
}

# vendor_judge CORPUS INVOCATION DIGEST — `ok`, or the sentence that says how
# the page's command fails the reader who runs it. Two properties, reported
# TOGETHER and never one instead of the other, because they are independent and
# the page broke both: the exit status has to answer the digest, and the two
# reports have to differ.
#
# The second is the half a pair of exit statuses cannot see, and it is the half
# that made this defect quiet. A command that refuses on its grammar before it
# reads `--expect` refuses a correct digest and a mistyped one in the same bytes,
# so the reader is told nothing about the digest they were sent to check. An
# earlier cut of this judge returned on the exit status first and never reached
# the comparison, which reported the page's own defect as an ordinary refusal.
vendor_judge() {
    vj_match=$(vendor_arm "$1" "$2" "$3" "$scratch/vendor.match")
    vj_wrong=$(vendor_arm "$1" "$2" "$bad_digest" "$scratch/vendor.mismatch")
    vj_status=
    if [ "$vj_match" != 0 ]; then
        vj_status="the digest the release states is refused"
    elif [ "$vj_wrong" = 0 ]; then
        vj_status="a wrong digest is accepted"
    fi
    vj_bytes=
    if cmp -s "$scratch/vendor.match" "$scratch/vendor.mismatch"; then
        vj_bytes="the two reports are byte-identical"
    fi
    if [ -n "$vj_status" ] && [ -n "$vj_bytes" ]; then
        echo "$vj_status; $vj_bytes"
    elif [ -n "$vj_status" ]; then
        echo "$vj_status"
    elif [ -n "$vj_bytes" ]; then
        echo "$vj_bytes"
    else
        echo ok
    fi
}

# vendor_tag_corpus DIR TAG — the pin and the vendored package as the tree of
# TAG holds them, written under DIR. The zip of a taxonomy release is built
# from that tree, so its package is what a reader who fetches the zip gets, and
# reading it from git opens no socket.
vendor_tag_corpus() {
    scratch_rm "$1"
    mkdir -p "$1" || return 1
    git -C "$root" archive "$2" .headwater/taxonomy.yml .headwater/packages/headwater-standard 2>/dev/null |
        tar -xf - -C "$1" 2>/dev/null
    [ -f "$1/.headwater/packages/headwater-standard/release.yml" ]
}

# vendor_expect_of INVOCATION — the value after `--expect`, or nothing.
vendor_expect_of() {
    printf '%s\n' "$1" | awk '{ for (i = 4; i < NF; i++) if ($i == "--expect") { print $(i + 1); exit } }'
}

# vendor_cmd_judge INVOCATION — nothing when the invocation, run as the page
# states it, does what a reader needs, or the line that says how it does not.
#
# An invocation that names the `https://` zip of a taxonomy release is run over
# the package in the tree of that release's tag: its operand is replaced with
# the directory, and nothing else is. So the version in the location, the digest
# after `--expect` and the package are three values from two sources, and a
# digest of another release is refused although every page may agree on it.
# Until 2026-12-25 a judge of one README paragraph held that property (#775).
vendor_cmd_judge() {
    vc_op=$(vendor_operand_of "$1")
    vc_digest=$(vendor_expect_of "$1")
    vc_dir=.headwater/packages/headwater-standard
    if [ -z "$vc_op" ]; then
        echo "\`$1\` names no package, and \`docs/interfaces/headwater-taxonomy.md\` states the grammar as \`vendor <dir> [--expect <digest>]\`"
        return
    fi
    if [ -z "$vc_digest" ]; then
        echo "\`$1\` carries no \`--expect\`, so it checks no digest"
        return
    fi
    if [ -z "$engine" ]; then
        echo "no engine is built, so \`$1\` was not run"
        return
    fi
    scratch_rm "$scratch/vendor-page"
    case $vc_op in
        https://*)
            vc_version=$(printf '%s\n' "$vc_op" | sed -n 's|^https://github\.com/headwater-ai/headwater/releases/download/taxonomy/headwater-standard/v\([0-9][0-9.]*\)/headwater-standard-\1\.zip$|\1|p')
            if [ -z "$vc_version" ]; then
                echo "\`$vc_op\` is not the zip of one taxonomy release of this repository"
                return
            fi
            vc_tag="taxonomy/headwater-standard/v$vc_version"
            if ! tag_object_present "$vc_tag"; then
                echo "the tag $vc_tag is not in this clone, so nothing says what its zip holds. Fetch it, or set \`fetch-tags: true\` on the checkout"
                return
            fi
            if ! vendor_tag_corpus "$scratch/vendor-page" "$vc_tag"; then
                echo "the tree of the tag $vc_tag has no \`$vc_dir/release.yml\`, so the vendored package root moved and this judge was not told where"
                return
            fi ;;
        *)
            vc_dir=$vc_op
            if [ ! -f "$root/$vc_dir/release.yml" ]; then
                echo "no directory \`$vc_op\` at the root of this repository holds a release record"
                return
            fi
            vendor_corpus "$scratch/vendor-page" "$vc_dir" || { echo "\`$vc_op\` could not be copied"; return; } ;;
    esac
    vc_want=$(release_digest_of "$scratch/vendor-page/$vc_dir/release.yml")
    if [ "$vc_digest" != "$vc_want" ]; then
        echo "\`$vc_op\` is passed \`--expect $vc_digest\`, and that release states ${vc_want:-no digest}"
        return
    fi
    vc_verdict=$(vendor_judge "$scratch/vendor-page" "${1%%"$vc_op"*}$vc_dir${1#*"$vc_op"}" "$vc_want")
    [ "$vc_verdict" = ok ] ||
        echo "\`$vc_op\`: $vc_verdict; the arm carrying the stated digest printed: $(head -1 "$scratch/vendor.match")"
}

# vendor_page_judge FILE — vendor_cmd_judge over every invocation FILE states.
# A page that states none is red here. A page that may state none is asked
# first at the call site.
vendor_page_judge() {
    vp_cmds=$(vendor_invocations_of "$1")
    if [ -z "$vp_cmds" ]; then
        echo "the page states no \`taxonomy vendor\` invocation"
        return
    fi
    printf '%s\n' "$vp_cmds" | while IFS= read -r vp_cmd; do
        vendor_cmd_judge "$vp_cmd"
    done
}

slug=$(repo_slug "$(git -C "$root" remote get-url origin 2>/dev/null)")
marker='The tag is not cut yet'

# The engine, as the newer of the two profiles that write one, which is the rule
# `tools/repo/resolve-engine.sh` implements (#990). A session builds whichever
# profile it likes and the newer binary answers. No engine at all is RED below
# and never skipped, because an arm that passes quietly when the binary is
# missing re-creates the defect group 6 exists to close.
. "$root/tools/repo/resolve-engine.sh"
engine=$(hw_resolve_engine_bin "$root") || engine=

echo "every relative link on the first screen"

# 1a-1c. The real page. All three numbers are reported rather than asserted
#        against a constant, because a count written down here is a count that
#        drifts; what is asserted is that the population is not empty and that
#        no member of it is broken.
link_judge "$root" "$readme" >"$scratch/links.out"
broken=$(sed '$d' "$scratch/links.out")
set -- $(tail -1 "$scratch/links.out")
same "no relative link on the page is dead" "" "$broken"
more_than "  link occurrences read" 0 "$1"
more_than "  of them relative" 0 "$2"
more_than "  of them carrying a fragment" 0 "$3"

# 1d. And the occurrence count is not the line count. The Done-when this page
#     answers to measured itself with `grep -c '](' `, which counts lines, and
#     the two numbers differ by a factor of three on a page whose paragraphs are
#     each one line. This case states the gap rather than describing it.
lines_with=$(grep -c '](' "$readme" | tr -d ' ')
if [ "$1" -gt "$lines_with" ]; then
    pass "  and occurrences ($1) outnumber lines carrying one ($lines_with)"
else
    fail "  and occurrences outnumber lines carrying one" \
        "occurrences $1, lines $lines_with — a line-shaped count would not be wrong here, so the case above it proves less than it claims"
fi

# 1e. The slug rule, provoked. An em dash between two spaces leaves two
#     hyphens, a backtick and a comma vanish, and a closing hash run is not part
#     of the heading. A slug function nobody has seen refuse anything is a slug
#     function nobody has seen work.
mkdir -p "$scratch/slugs"
printf '%s\n' \
    '# Q11 — License and distribution posture' \
    '' \
    '## The `check` verb, and what it reads ##' \
    '' \
    '```' \
    '### not a heading at all' \
    '```' \
    '' \
    '#### Under_score and hyphen-ated' >"$scratch/slugs/page.md"
got=$(slugs_of "$scratch/slugs/page.md" | tr '\n' ' ')
same "the slug rule matches GitHub on an em dash, a backtick and a fence" \
    "q11--license-and-distribution-posture the-check-verb-and-what-it-reads under_score-and-hyphen-ated " \
    "$got"

# 1f. The link judge, provoked. A scratch page carrying one live link, one dead
#     path and one live path with a dead fragment.
mkdir -p "$scratch/links.d/sub"
printf '%s\n' '## A real heading' >"$scratch/links.d/sub/there.md"
printf '%s\n' \
    'Live: [there](sub/there.md), and its [heading](sub/there.md#a-real-heading).' \
    '' \
    'Dead: [gone](sub/missing.md) and [wrong](sub/there.md#no-such-heading).' \
    '' \
    'Absolute, and not fetched: [x](https://example.invalid/nope).' >"$scratch/links.d/README.md"
got=$(link_judge "$scratch/links.d" "$scratch/links.d/README.md" | sed '$d' | tr '\n' '|')
same "the link judge names the dead path and the dead fragment, and only those" \
    "3: sub/missing.md  no such file|3: sub/there.md#no-such-heading  no such heading|" \
    "$got"
set -- $(link_judge "$scratch/links.d" "$scratch/links.d/README.md" | tail -1)
same "  and counts five occurrences over three lines" 5 "$1"
same "  four of them relative" 4 "$2"
same "  two of them carrying a fragment" 2 "$3"

# 1g. A CommonMark title after the destination. `[a](p "t")` is correct
#     Markdown and the first cut of this suite carried the title into the path
#     and reported the file as missing — twice, because an image carries one
#     too. A required check that reddens on correct syntax is a check the first
#     person it annoys turns off, so this is a worse defect than a missed one.
#     All three title delimiters are here, and so is an angle-bracketed
#     destination, which is the other shape the destination rule has to read.
mkdir -p "$scratch/titles"
printf '%s\n' '## A real heading' >"$scratch/titles/there.md"
printf '\211PNG\r\n\032\n\0\0\0\rIHDR\0\0\005\0\0\0\002\200' >"$scratch/titles/preview.png"
printf '%s\n' \
    'Double: [a](there.md "a title") and image ![b](preview.png "another").' \
    '' \
    "Single: [c](there.md 'a title'), parens: [d](there.md (a title))." \
    '' \
    'Angled: [e](<there.md>) and angled with a fragment [f](<there.md#a-real-heading>).' >"$scratch/titles/README.md"
got=$(link_judge "$scratch/titles" "$scratch/titles/README.md" | sed '$d' | tr '\n' '|')
same "a CommonMark title is not part of the path" "" "$got"
got=$(image_judge "$scratch/titles" "$scratch/titles/README.md" | sed '$d' | tr '\n' '|')
same "  nor of an image path" "" "$got"
set -- $(link_judge "$scratch/titles" "$scratch/titles/README.md" | tail -1)
same "  and all six links are still read" 6 "$1"

# 1h. A link inside an inline code span. Fenced blocks were exempt from the
#     first line of this suite and inline spans were not, which is one rule
#     applied in one place. A page that prints `[label](path)` as an example of
#     the syntax is not linking anywhere, and the file it names does not have
#     to exist.
mkdir -p "$scratch/spans"
printf '%s\n' '## A real heading' >"$scratch/spans/there.md"
printf '%s\n' \
    'Write a link as `[label](never/written.md)` and it points nowhere.' \
    '' \
    'A double span too: ``[x](also/missing.md)`` beside a live [one](there.md).' \
    '' \
    'And a backtick that never closes: `[y](third/missing.md) — read as text.' \
    '' \
    'Backticks inside the LABEL are not a span around the link: [`there.md`](there.md).' >"$scratch/spans/README.md"
got=$(link_judge "$scratch/spans" "$scratch/spans/README.md" | sed '$d' | tr '\n' '|')
same "a link inside an inline code span is not a link" \
    "5: third/missing.md  no such file|" \
    "$got"
set -- $(link_judge "$scratch/spans" "$scratch/spans/README.md" | tail -1)
same "  and only the three outside a closed span are read" 3 "$1"

# 1i. The specification shelf, above `## License`. The page once carried a
#     hand-kept table of every specification part, and 34 of its 44 link
#     occurrences were that table. The remedy is not a ceiling on the count:
#     cases 1a-1c above refuse a constant on purpose, and the count went from 18
#     to 21 through merges this page's own Done-when required — the release badge
#     is two occurrences and the release-page deep link is a third. So the claim
#     asserted here is structural. A stranger's first screen reaches the
#     specification shelf through the GENERATED index and through nothing else,
#     which is the state a regrown table breaks and a count does not detect.
#
#     The `## License` section is exempt because the part it cites, `decisions`
#     at Q11, is the record of the licensing choice a reader of that section
#     wants, and not a reading path into the shelf.
spec_link_judge "$readme" >"$scratch/spec.out"
strays=$(sed '$d' "$scratch/spec.out")
set -- $(tail -1 "$scratch/spec.out")
same "above \`## License\`, the only \`docs/spec/\` link is the generated index" "" "$strays"
more_than "  and the generated index is linked there" 0 "$1"
more_than "  and the \`## License\` heading bounds the region" 0 "$2"

# 1j-1k. The judge, provoked in both shapes. A judge nobody has seen refuse a
#        page is a judge nobody has seen work, and a judge that refuses every
#        page holds nothing either. The green arm carries a specification part
#        BELOW the heading, so the boundary is exercised rather than assumed.
mkdir -p "$scratch/spec.d"
printf '%s\n' \
    'Index: [the shelf](docs/spec/README.md).' \
    '' \
    'And a part: [principle 2](docs/spec/vision-and-scope.md#design-principles).' \
    '' \
    '## License' \
    '' \
    '[Q11](docs/spec/decisions.md#q11--license-and-distribution-posture) records it.' >"$scratch/spec.d/regrown.md"
got=$(spec_link_judge "$scratch/spec.d/regrown.md" | sed '$d' | tr '\n' '|')
same "  a second specification link above the heading is named" \
    "3: docs/spec/vision-and-scope.md#design-principles  a specification part above \`## License\`|" \
    "$got"
printf '%s\n' \
    'Index: [the shelf](docs/spec/README.md), and its [reading order](docs/spec/README.md#reading-order).' \
    '' \
    '## License' \
    '' \
    '[Q11](docs/spec/decisions.md#q11--license-and-distribution-posture) records it.' >"$scratch/spec.d/folded.md"
got=$(spec_link_judge "$scratch/spec.d/folded.md" | sed '$d' | tr '\n' '|')
same "  and a page whose only path into the shelf is the index is clean" "" "$got"
set -- $(spec_link_judge "$scratch/spec.d/folded.md" | tail -1)
same "  counting both index occurrences, fragment or none" 2 "$1"
same "  and reading the heading off the page rather than a written line number" 3 "$2"
printf '%s\n' \
    'Index: [the shelf](./docs/spec/README.md).' \
    '' \
    'And a part: [principle 2](./docs/spec/vision-and-scope.md#design-principles).' \
    '' \
    '## License' >"$scratch/spec.d/dotslash.md"
got=$(spec_link_judge "$scratch/spec.d/dotslash.md" | sed '$d' | tr '\n' '|')
same "  a \`./\` in front of the target hides nothing" \
    "3: ./docs/spec/vision-and-scope.md#design-principles  a specification part above \`## License\`|" \
    "$got"
set -- $(spec_link_judge "$scratch/spec.d/dotslash.md" | tail -1)
same "  and the index is still recognized through one" 1 "$1"
printf '%s\n' 'No heading here, and [a part](docs/spec/decisions.md).' >"$scratch/spec.d/unbounded.md"
got=$(spec_link_judge "$scratch/spec.d/unbounded.md" | sed '$d' | tr '\n' '|')
same "  a page with no \`## License\` heading is refused rather than passed" \
    "no \`## License\` heading, so the region above it has no lower edge|" \
    "$got"

echo "the image the first screen opens with"

# 2a-2b. The real page.
image_judge "$root" "$readme" >"$scratch/images.out"
bad=$(sed '$d' "$scratch/images.out")
same "the opening image exists, is 1280 by 640, and is under 1 MB" "" "$bad"
more_than "  images read" 0 "$(tail -1 "$scratch/images.out")"

# 2c. The image judge, provoked, against a PNG of the wrong size and a path that
#     is not there. The IHDR read is four bytes of big-endian width at offset 16
#     and four of height at 20, so a hand-built header is enough to drive it.
mkdir -p "$scratch/images.d"
printf '\211PNG\r\n\032\n\0\0\0\rIHDR\0\0\002\130\0\0\001\054' >"$scratch/images.d/wrong.png"
printf '%s\n' '![wrong size](wrong.png)' '' '![missing](nope.png)' >"$scratch/images.d/README.md"
got=$(image_judge "$scratch/images.d" "$scratch/images.d/README.md" | sed '$d' | tr '\n' '|')
same "the image judge names a wrong size and a missing file" \
    "1: wrong.png  600 by 300, and the social preview is 1280 by 640|3: nope.png  no such file|" \
    "$got"
same "  and the IHDR read agrees with the shipped preview" "1280 640" \
    "$(png_size "$root/.github/assets/headwater-social-preview.png")"

echo "every GitHub URL the page carries"

# 3a-3b. The real page, against the org and repository the remote names.
more_than "the remote names an owner and a repository" 2 "$(printf '%s' "$slug" | wc -c | tr -d ' ')"
badge_judge "$readme" "$slug" >"$scratch/badges.out"
bad=$(sed '$d' "$scratch/badges.out")
same "every GitHub URL names $slug" "" "$bad"
more_than "  GitHub URLs read, badges and the clone command alike" 2 \
    "$(tail -1 "$scratch/badges.out")"

# 3c. The badge judge, provoked. A rename is the silent failure here: the owner
#     and the repository are hand-written into every one of these URLs, and a
#     redirect keeps the page rendering while the badge stops resolving.
printf '%s\n' \
    '[![CI](https://github.com/headwater-ai/headwater/actions/workflows/ci.yml/badge.svg)](https://github.com/headwater-ai/headwater/actions/workflows/ci.yml)' \
    '' \
    '[![License](https://img.shields.io/github/license/oldorg/headwater)](LICENSE)' \
    '' \
    '    git clone https://github.com/headwater-ai/oldname.git' \
    '' \
    'And <https://example.invalid/> names no repository at all.' >"$scratch/badges.md"
got=$(badge_judge "$scratch/badges.md" headwater-ai/headwater | sed '$d' | tr '\n' '|')
same "the badge judge names a stale owner and a stale repository name" \
    "3: https://img.shields.io/github/license/oldorg/headwater  names oldorg/headwater, and this repository is headwater-ai/headwater|5: https://github.com/headwater-ai/oldname.git  names headwater-ai/oldname, and this repository is headwater-ai/headwater|" \
    "$got"
same "  and reads four GitHub URLs, ignoring the host it does not know" 4 \
    "$(badge_judge "$scratch/badges.md" headwater-ai/headwater | tail -1)"

echo "the pinned checkout, and the sentence that hedges it"

# 4a. The tag is read out of the fence rather than written here. An empty
#     population is the failure mode this case exists for: delete the pinned
#     line and every case below it would otherwise judge nothing and pass.
tag=$(pinned_tag_of "$readme")
if [ -n "$tag" ]; then
    pass "the fence pins a tag ($tag)"
else
    fail "the fence pins a tag" \
        "no \`git checkout <tag>\` inside a fence, so the exclusive or below has nothing to be about"
fi

# 4b. The exclusive or, over the real page and the real remote.
resolves=no
if [ -n "$tag" ]; then
    resolves=$(tag_resolves "$(git -C "$root" remote get-url origin)" "$tag")
fi
case $resolves in
    yes|no)
        pass "  and the remote answers whether it resolves ($resolves)"
        same "  and exactly one of the tag and the hedge is present" ok \
            "$(tag_judge "$readme" "$marker" "$resolves")"
        ;;
    *)
        fail "  and the remote answers whether it resolves" \
            "\`git ls-remote\` could not read the remote, so the exclusive or is undecided. This is red rather than quiet, because an unreadable population is not a pass: $(head -1 "$scratch/lsremote.err" 2>/dev/null)"
        ;;
esac

# 4c-4f. The four arms, over scratch pages and stub remotes. Two are green and
#        two are red, because a gate that refuses everything is as useless as
#        one that refuses nothing, and each red arm carries its own sentence so
#        that the verdict says which way the page went wrong.
mkdir -p "$scratch/arms"
printf '%s\n' \
    '## Install' \
    '' \
    "\`v0.1.0\` is the first tagged release. **$marker**, so the third line below fails today." \
    '' \
    '```' \
    'git clone https://github.com/headwater-ai/headwater.git' \
    'cd headwater' \
    'git checkout v0.1.0' \
    '```' >"$scratch/arms/hedged.md"
printf '%s\n' \
    '## Install' \
    '' \
    '`v0.1.0` is the first tagged release.' \
    '' \
    '```' \
    'git clone https://github.com/headwater-ai/headwater.git' \
    'cd headwater' \
    'git checkout v0.1.0' \
    '```' >"$scratch/arms/plain.md"

# The stub remotes. `git ls-remote` reads a local path as a remote, so no
# network and no clone: one bare repository carrying the tag and one without it.
untagged="$scratch/arms/untagged.git"
tagged="$scratch/arms/tagged.git"
git init -q --bare "$untagged" >/dev/null 2>&1
work="$scratch/arms/work"
git init -q "$work" >/dev/null 2>&1
git -C "$work" symbolic-ref HEAD refs/heads/main >/dev/null 2>&1
: >"$work/seed"
git -C "$work" add -A >/dev/null 2>&1
git -C "$work" -c user.name=fixture -c user.email=fixture@example.invalid \
    -c commit.gpgsign=false commit -q -m seed >/dev/null 2>&1
git -C "$work" tag v0.1.0 >/dev/null 2>&1
git clone -q --bare "$work" "$tagged" >/dev/null 2>&1

same "  the stub remote without the tag resolves nothing" no "$(tag_resolves "$untagged" v0.1.0)"
same "  the stub remote with the tag resolves it" yes "$(tag_resolves "$tagged" v0.1.0)"
same "  hedge present, tag absent — the state today" ok \
    "$(tag_judge "$scratch/arms/hedged.md" "$marker" "$(tag_resolves "$untagged" v0.1.0)")"
same "  hedge deleted, tag present — the state after the release" ok \
    "$(tag_judge "$scratch/arms/plain.md" "$marker" "$(tag_resolves "$tagged" v0.1.0)")"
same "  hedge present, tag present — what cutting the tag alone would leave" \
    "the tag resolves and the page still tells the reader to omit the line" \
    "$(tag_judge "$scratch/arms/hedged.md" "$marker" "$(tag_resolves "$tagged" v0.1.0)")"
same "  hedge deleted, tag absent — what deleting the sentence early would leave" \
    "the tag does not resolve and the page does not say so" \
    "$(tag_judge "$scratch/arms/plain.md" "$marker" "$(tag_resolves "$untagged" v0.1.0)")"

# 4g. Position, not presence. A hedge moved out of the paragraph directly above
#     the fence is a hedge a reader meets after the paste, so the judge reads
#     where it stands and not whether the string occurs.
printf '%s\n' \
    '## Install' \
    '' \
    '```' \
    'git checkout v0.1.0' \
    '```' \
    '' \
    "Long afterwards: **$marker**." >"$scratch/arms/below.md"
same "  a hedge below the fence is not a hedge above it" \
    "the tag does not resolve and the hedge is not above the fence" \
    "$(tag_judge "$scratch/arms/below.md" "$marker" no)"

echo "the milestone sentence, which went stale once"

# 5a. The Status section is the population, so its disappearance is a failure
#     rather than a quiet pass.
if grep -q '^## Status' "$readme"; then
    pass "the page carries a Status section"
else
    fail "the page carries a Status section" "no \`## Status\` heading, so 5b judges nothing"
fi

# 5b. No count of milestones. The names on that page have no authority inside
#     this tree and this suite does not pretend to hold them; the count is the
#     part that went stale with nothing to notice, and it is refused outright.
bad=$(milestone_judge "$readme" | tr '\n' '|')
same "the page states no count of milestones" "" "$bad"

# 5c. The milestone judge, provoked, in both shapes it refuses.
printf '%s\n' \
    'Six milestones are open, and the rest are not.' \
    '' \
    'M1 to M5 shipped.' \
    '' \
    'The milestones still open are distribution and the measurement layer.' >"$scratch/status.md"
got=$(milestone_judge "$scratch/status.md" | tr '\n' '|')
same "the milestone judge names a count and a range, and leaves the names alone" \
    "1: a count of milestones, and nothing in this tree can check one|3: a range of milestones, and nothing in this tree can check one|" \
    "$got"

# 5d. No blanket "every claim is unmeasured" once a measurement has run. The
#     authority is in the tree: a result page under `docs/probe-results/` is a
#     graded run. The README and the three public pages that said it are read;
#     the population guard first, so a page that moved is a failure, not a pass.
results=$(result_pages "$root/docs/probe-results")
more_than "docs/probe-results/ holds at least one result page" 0 "$results"
public_pages="README.md site/index.html site/proof/index.html site/compare/index.html"
read_pages=0
bad=""
for page in $public_pages; do
    if [ -s "$root/$page" ]; then
        read_pages=$((read_pages + 1))
        for hit in $(unmeasured_judge "$root/$page" "$results" | cut -d: -f1); do
            bad="$bad$page:$hit|"
        done
    else
        fail "the public page $page is there to be read" "no such file, so 5d and 5e judge less than they claim"
    fi
done
same "5d and 5e read all four public pages" 4 "$read_pages"
same "no public page calls every claim unmeasured while a result page exists" "" "$bad"

# 5d, provoked. The same sentence is refused with a result page and passes
#     without one, and a Status that says something else passes either way.
mkdir -p "$scratch/results.none" "$scratch/results.one"
printf '%s\n' '# Probe results' >"$scratch/results.none/README.md"
printf '%s\n' '# Probe results' >"$scratch/results.one/README.md"
printf '%s\n' '# A graded run' >"$scratch/results.one/run.md"
printf '%s\n' \
    '## Status' \
    '' \
    '> The engine runs. Every efficacy claim in this repository is still marked unmeasured.' >"$scratch/blanket.md"
printf '%s\n' \
    '## Status' \
    '' \
    '> The engine runs. One campaign measured the documents, and the other claims stay open.' >"$scratch/measured.md"
same "  the results README alone is not a result page" 0 "$(result_pages "$scratch/results.none")"
same "  a blanket unmeasured sentence is refused once a result page exists" \
    "3: every claim is called unmeasured, and a result page under docs/probe-results/ says a measurement ran|" \
    "$(unmeasured_judge "$scratch/blanket.md" "$(result_pages "$scratch/results.one")" | tr '\n' '|')"
same "  the same sentence passes while no result page exists" "" \
    "$(unmeasured_judge "$scratch/blanket.md" "$(result_pages "$scratch/results.none")")"
same "  a Status that names what was measured passes" "" \
    "$(unmeasured_judge "$scratch/measured.md" "$(result_pages "$scratch/results.one")")"
printf '%s\n' \
    '<p>Every page is hand-built. One claim is open. The benchmark row is unmeasured.</p>' >"$scratch/apart.html"
same "  the three words in three sentences of one line are not one sentence" "" \
    "$(unmeasured_judge "$scratch/apart.html" "$(result_pages "$scratch/results.one")")"

# 5e. No public page names a milestone by its retired label.
bad=""
for page in $public_pages; do
    [ -s "$root/$page" ] || continue
    for hit in $(retired_milestone_judge "$root/$page" | cut -d: -f1); do
        bad="$bad$page:$hit|"
    done
done
same "no public page names a milestone by a retired M label" "" "$bad"

# 5e, provoked: a label in every shape a page writes one is refused — a rail
#     label, a continuation, running prose, parentheses, a colon, a capital
#     word, the end of a line and a dash — and an SVG path, whose `M` is
#     followed by a coordinate, a version milestone and an `M7` inside a longer
#     token all pass.
printf '%s\n' \
    '<span>M7 measurement — open</span>' \
    'what it left open continues as M6b.' \
    'the measurement layer, milestone M7, runs.' \
    '<path d="M12 4 L3 12h18"/>' \
    'The 0.6 milestone, measured evidence, is open.' \
    'The measurement layer (M7) is open.' \
    'Milestone M7: open.' \
    '<span>M7 Measurement</span>' \
    'what it left open continues as M6b' \
    'M7 — open' \
    '<path d="M12-4 L3,12"/>' \
    '<path d="M3,12 M4.5 6"/>' \
    'HM7 open, #M7 open, x_M7 open, M7x open, M3M7 open.' \
    'M1 core, M2 graph and M6b open.' >"$scratch/labels.html"
label_hit=": a retired milestone label, and HW-PD-0008 made every open milestone a version|"
same "  the retired label judge names nine lines of labels, once each, and leaves paths, a version and longer tokens alone" \
    "1$label_hit""2$label_hit""3$label_hit""6$label_hit""7$label_hit""8$label_hit""9$label_hit""10$label_hit""14$label_hit" \
    "$(retired_milestone_judge "$scratch/labels.html" | tr '\n' '|')"

# 5f. Every figure the Status blockquote quotes is in an evaluation that the
#     blockquote links. The authority is in the tree: an evaluation under
#     `docs/evaluations/` carries the table, and the page may state no more than
#     it shows (#1882). The population guard first, so a Status that quotes no
#     figure, or links no evaluation, is a failure rather than a quiet pass.
same "the Status blockquote links at least one evaluation that exists" yes \
    "$(status_evaluations "$readme" | while read -r e; do [ -f "$e" ] && echo yes; done | head -1)"
more_than "the Status blockquote quotes at least one figure" 0 \
    "$(status_figures "$readme" | wc -l | tr -d ' ')"
same "every figure in the Status blockquote is in an evaluation it links" "" \
    "$(status_figure_judge "$readme" | tr '\n' '|')"

# 5f, provoked. A planted page links a scratch evaluation. A figure that the
#     evaluation does not carry is refused with its line, in each of the four
#     shapes a figure takes; the same page with every figure present passes.
#     A link target or title, an issue number, a date and a version are not
#     figures. A figure in an evaluation the blockquote does not link does not
#     count, and neither does one in a linked file that is not an evaluation.
#     A figure is matched whole, so `34 of 145` is not found in `134 of 145`.
#     A line outside the blockquote, or under a later heading, is not judged.
mkdir -p "$scratch/sf/docs/evaluations" "$scratch/sf/docs/probe-runs"
printf '%s\n' \
    '# An evaluation' \
    '' \
    'The skills passed 134 of 145 sessions, +40.0 points [+30.3, +48.7], or 92%.' >"$scratch/sf/docs/evaluations/linked.md"
printf '%s\n' \
    '# Another evaluation' \
    '' \
    'It measured 99 of 145.' >"$scratch/sf/docs/evaluations/unlinked.md"
printf '%s\n' \
    '# A transcript' \
    '' \
    'It passed 34 of 145, -2.0 points.' >"$scratch/sf/docs/probe-runs/run.md"
printf '%s\n' \
    '# Project' \
    '' \
    '## Status' \
    '' \
    '> [The evaluation](docs/evaluations/linked.md "the 3 of 4 table") of 2026-11-22 (#1882, slice #2 of 3, v0.6.1) measured 99 of 145.' \
    '>' \
    '> It found +41.0 points [+30.3, +48.8], or 93%, and 34 of 145 (-2.0 points) in [a run](docs/probe-runs/run.md).' \
    '' \
    'Outside the blockquote, 5 of 6 is not judged.' \
    '' \
    '## Next' \
    '' \
    '> Below the Status section, 7 of 9 is not judged.' >"$scratch/sf/README.md"
sf_hit=" is in no evaluation the Status blockquote links|"
same "  the figure judge names each figure the linked evaluation does not carry, by line" \
    "5: 99 of 145$sf_hit""7: [+30.3, +48.8]$sf_hit""7: 34 of 145$sf_hit""7: 93%$sf_hit""7: +41.0$sf_hit""7: -2.0$sf_hit" \
    "$(status_figure_judge "$scratch/sf/README.md" | tr '\n' '|')"
printf '%s\n' \
    '# Project' \
    '' \
    '## Status' \
    '' \
    '> [The evaluation](docs/evaluations/linked.md) of 2026-11-22 (#1882, v0.6.1) measured 134 of 145.' \
    '>' \
    '> It found +40.0 points [+30.3, +48.7], or 92%, and the rest is open.' >"$scratch/sf/README.md"
same "  the same page passes when the linked evaluation carries every figure" "" \
    "$(status_figure_judge "$scratch/sf/README.md" | tr '\n' '|')"
same "  a link target, an issue, a date and a version are not figures" \
    "134 of 145|[+30.3, +48.7]|92%|+40.0|" \
    "$(status_figures "$scratch/sf/README.md" | cut -f2 | tr '\n' '|')"
printf '%s\n' \
    '## Status' \
    '' \
    '> The engine measured 99 of 145, and this page links no evaluation.' >"$scratch/sf/README.md"
same "  a figure with no linked evaluation is refused" "3: 99 of 145$sf_hit" \
    "$(status_figure_judge "$scratch/sf/README.md" | tr '\n' '|')"

echo "the command that fetches the taxonomy, run"

# The first group here that RUNS a command out of a page. Every group above
# reads a page and judges what it says; this one takes the invocation the page
# states, hands it to the engine, and reads what a reader would see.
#
# The page is the tutorial. Until 2026-12-25 it was the README, whose install
# section stated the command. #2620 took it out of that section, and step 3 of
# `docs/tutorials/your-first-governed-corpus.md` is where a newcomer meets it.
# The tutorial's own walk runs the same command against a published engine and
# the network. This group opens no socket: vendor_cmd_judge runs the command
# over the package in the tree of the tag that the location names. When the
# README states an invocation again, it is judged in the same way.
#
# The contract it holds is published, not invented here:
# `docs/interfaces/headwater-taxonomy.md` states the grammar as
# `vendor <dir> [--expect <digest>]` and states that `vendor` returns 0 when its
# operation succeeds and 1 on refusal. A page that omits the operand contradicts
# a table this repository publishes, and the reader meets the contradiction as a
# refusal that never looks at the digest they were told to paste.
#
# `import` is the other command that takes `--expect`, and it does NOT carry
# this defect. It takes no directory operand at all: it reads a declared import
# block out of `.headwater/taxonomy.yml`, and its unpinned paths return
# `Refusal::Unpinned` and `Refusal::NoChannel` from
# `engine/crates/import/src/lib.rs:420-435`, which are refusals about the
# declaration rather than a missing operand and differ from a digest mismatch.
# Neither page names `import`, so no case below reads it.
vendor_tutorial="$root/docs/tutorials/your-first-governed-corpus.md"
good_digest=$(release_digest_of "$root/.headwater/packages/headwater-standard/release.yml")
bad_digest="${good_digest%%:*}:$(printf '%064d' 0)"

# 6a. The population, read out of the tutorial. Delete the invocation and every
#     case below it would otherwise judge nothing and pass.
more_than "the tutorial states a \`taxonomy vendor\` invocation" 0 \
    "$(vendor_invocations_of "$vendor_tutorial" | grep -c .)"

# 6b. An engine, or red. This suite ran none until this group, and the CI step
#     that runs it sits in the job that builds one.
if [ -n "$engine" ]; then
    pass "  and an engine is built to run it against"
else
    fail "  and an engine is built to run it against" \
        "neither \`engine/target/release/headwater\` nor \`engine/target/dev-release/headwater\` is executable, so the arms below are undecided rather than passing. Build one with \`cargo build --profile dev-release -p headwater-cli --manifest-path engine/Cargo.toml --locked\`"
fi

# 6c. THE DECISIVE CASE OF THIS GROUP: each invocation names a package and a
#     digest, the package is the one that digest names, the stated digest is
#     accepted, a wrong one is refused, and the two reports differ.
same "  it names a package and that release's own digest, a wrong digest is refused, and the two reports differ" "" \
    "$(vendor_page_judge "$vendor_tutorial")"

# 6d. The same judge over copies of the tutorial, each with one edit to step 3.
mkdir -p "$scratch/vendor-arms"
# vendor_edit SED — the verdict on the tutorial after one edit to the line of
# the command in its fence. An edit that changes nothing gives the verdict of
# the real page, which is empty, so it is red at the call.
vendor_edit() {
    sed "/^headwater taxonomy vendor /$1" "$vendor_tutorial" >"$scratch/vendor-arms/tutorial.md"
    vendor_page_judge "$scratch/vendor-arms/tutorial.md"
}
vendor_line=$(grep '^headwater taxonomy vendor ' "$vendor_tutorial" | head -n 1)
vendor_url=$(vendor_operand_of "$vendor_line")
vendor_digest=$(vendor_expect_of "$vendor_line")
vendor_version=$(printf '%s\n' "$vendor_url" | sed -n 's|.*/v\([0-9.]*\)/.*|\1|p')
same "  a tutorial whose command names no package is red" \
    "\`headwater taxonomy vendor --expect $vendor_digest\` names no package, and \`docs/interfaces/headwater-taxonomy.md\` states the grammar as \`vendor <dir> [--expect <digest>]\`" \
    "$(vendor_edit 's|https://[^ ]* ||')"
same "  and so is one whose fence has the verb and nothing after it" \
    "\`headwater taxonomy vendor \` names no package, and \`docs/interfaces/headwater-taxonomy.md\` states the grammar as \`vendor <dir> [--expect <digest>]\`" \
    "$(vendor_edit 's|https://.*||')"
same "  one whose command has no \`--expect\` is red" \
    "\`headwater taxonomy vendor $vendor_url\` carries no \`--expect\`, so it checks no digest" \
    "$(vendor_edit 's| --expect .*||')"
same "  one whose digest is not the digest of that release is red" \
    "\`$vendor_url\` is passed \`--expect $bad_digest\`, and that release states $vendor_digest" \
    "$(vendor_edit "s|--expect .*|--expect $bad_digest|")"
same "  one whose zip is of another version than its tag is red" \
    "\`$(printf '%s' "$vendor_url" | sed 's|standard-[0-9.]*\.zip|standard-4.9.1.zip|')\` is not the zip of one taxonomy release of this repository" \
    "$(vendor_edit 's|standard-[0-9.]*\.zip|standard-4.9.1.zip|')"
same "  one whose release has no tag in this clone is red, and says to fetch it" \
    "the tag taxonomy/headwater-standard/v99.0.0 is not in this clone, so nothing says what its zip holds. Fetch it, or set \`fetch-tags: true\` on the checkout" \
    "$(vendor_edit "s|$vendor_version|99.0.0|g")"
# The tree of v4.2.0 has its package at the root that #792 moved, and a tag's
# tree does not change, so this arm is a real tag with no package at the path.
same "  one whose tag has no package at the vendored root is red, and does not say to fetch it" \
    "the tree of the tag taxonomy/headwater-standard/v4.2.0 has no \`.headwater/packages/headwater-standard/release.yml\`, so the vendored package root moved and this judge was not told where" \
    "$(vendor_edit "s|$vendor_version|4.2.0|g")"
: >"$scratch/vendor-arms/empty.md"
same "  an empty page is red, and is not a page with nothing wrong" \
    "the page states no \`taxonomy vendor\` invocation" \
    "$(vendor_page_judge "$scratch/vendor-arms/empty.md")"
# The run itself is held, and not only what the page says: `true` accepts each
# digest and prints nothing, so an engine that checks no digest is named.
same "  an engine that accepts a wrong digest is red" \
    "\`$vendor_url\`: a wrong digest is accepted; the two reports are byte-identical; the arm carrying the stated digest printed: " \
    "$(engine=true; vendor_page_judge "$vendor_tutorial")"
same "  and with no engine the command is red, not passed by" \
    "no engine is built, so \`$vendor_line\` was not run" \
    "$(engine=; vendor_page_judge "$vendor_tutorial")"
printf '%s\n' 'Then `headwater taxonomy vendor` fetches it.' >"$scratch/vendor-arms/pointer.md"
same "  a code span that names the verb alone is a pointer and not an invocation" "" \
    "$(vendor_invocations_of "$scratch/vendor-arms/pointer.md")"
printf '%s\n' "Run \`headwater taxonomy vendor .headwater/packages/headwater-standard --expect $good_digest\`." >"$scratch/vendor-arms/directory.md"
same "  a page that names the vendored directory and its digest in a code span passes" "" \
    "$(vendor_page_judge "$scratch/vendor-arms/directory.md")"
printf '%s\n' "Run \`headwater taxonomy vendor .headwater/packages/not-a-package --expect $good_digest\`." >"$scratch/vendor-arms/no-directory.md"
same "  and one that names a directory that is not there is red" \
    "no directory \`.headwater/packages/not-a-package\` at the root of this repository holds a release record" \
    "$(vendor_page_judge "$scratch/vendor-arms/no-directory.md")"

# 6e. The README. It states no invocation, and one that comes back is judged.
#     The plant is the command the README had when this group was written.
# readme_vendor_judge README — vendor_page_judge where the page states one.
readme_vendor_judge() {
    [ -z "$(vendor_invocations_of "$1")" ] || vendor_page_judge "$1"
}
same "the README states no command that fetches the taxonomy, or one that works" "" \
    "$(readme_vendor_judge "$readme")"
{ cat "$readme"; printf '%s\n' '' "Run \`headwater taxonomy vendor --expect $good_digest\`."; } >"$scratch/vendor-arms/readme.md"
same "  a README whose command names no package is red" \
    "\`headwater taxonomy vendor --expect $good_digest\` names no package, and \`docs/interfaces/headwater-taxonomy.md\` states the grammar as \`vendor <dir> [--expect <digest>]\`" \
    "$(readme_vendor_judge "$scratch/vendor-arms/readme.md")"

# 6f. What the README says in place of the command: the step of the tutorial
#     that fetches the package, by its number (#2620).
#
# taxonomy_step_judge README TUTORIAL — nothing when the step that the install
# section sends a reader to is the step whose text states the invocation.
taxonomy_step_judge() {
    ts_n=$(awk '/^## / { s = ($0 == "## Install") } s' "$1" |
        sed -n 's|.*holds no taxonomy package, and \[step \([0-9][0-9]*\) of the tutorial\](https://headwater\.tools/tutorial/) fetches one\..*|\1|p' | head -n 1)
    if [ -z "$ts_n" ]; then
        echo "the install section does not say that the archive holds no taxonomy package, or which step of the tutorial fetches one"
        return
    fi
    awk -v h="### Step $ts_n " '/^##+ / { s = (index($0, h) == 1) } s' "$2" >"$scratch/vendor-arms/step.md"
    [ -n "$(vendor_invocations_of "$scratch/vendor-arms/step.md")" ] ||
        echo "the install section sends a reader to step $ts_n of the tutorial for the taxonomy package, and that step states no \`taxonomy vendor\` invocation"
}
same "  and it sends a reader to the step of the tutorial that fetches the taxonomy" "" \
    "$(taxonomy_step_judge "$readme" "$vendor_tutorial")"
sed 's/\[step 3 of the tutorial\]/[step 4 of the tutorial]/' "$readme" >"$scratch/vendor-arms/step-four.md"
same "  a README that names another step is red" \
    "the install section sends a reader to step 4 of the tutorial for the taxonomy package, and that step states no \`taxonomy vendor\` invocation" \
    "$(taxonomy_step_judge "$scratch/vendor-arms/step-four.md" "$vendor_tutorial")"
sed 's/ It holds no taxonomy package, .*$//' "$readme" >"$scratch/vendor-arms/no-step.md"
same "  a README that does not say the archive holds no taxonomy package is red" \
    "the install section does not say that the archive holds no taxonomy package, or which step of the tutorial fetches one" \
    "$(taxonomy_step_judge "$scratch/vendor-arms/no-step.md" "$vendor_tutorial")"

# 6g-6h. vendor_judge on its own, provoked, in the shapes it refuses. A gate
#        that refuses everything is as useless as one that refuses nothing, and
#        each red arm carries its own sentence so the verdict says which way the
#        page went wrong. The first is the state the README was in: no operand,
#        so the engine refuses on the grammar before it reads `--expect`, and a
#        reader with a correct digest and a reader with a mistyped one see the
#        same bytes. vendor_cmd_judge refuses that shape before it runs it, so
#        these arms are what holds the half that runs.
if [ -n "$engine" ] && [ -n "$good_digest" ]; then
    vendor_corpus "$scratch/vendor-arms/corpus" .headwater/packages/headwater-standard || exit 1
    same "  an invocation with no directory refuses both digests in the same words" \
        "the digest the release states is refused; the two reports are byte-identical" \
        "$(vendor_judge "$scratch/vendor-arms/corpus" "headwater taxonomy vendor --expect <digest>" "$good_digest")"
    same "  an invocation with a directory and no \`--expect\` checks no digest at all" \
        "a wrong digest is accepted; the two reports are byte-identical" \
        "$(vendor_judge "$scratch/vendor-arms/corpus" "headwater taxonomy vendor .headwater/packages/headwater-standard" "$good_digest")"
    same "  an invocation naming a directory that is not there never reaches the digest" \
        "the digest the release states is refused; the two reports are byte-identical" \
        "$(vendor_judge "$scratch/vendor-arms/corpus" "headwater taxonomy vendor .headwater/packages/not-a-package --expect <digest>" "$good_digest")"
else
    fail "  the judge is provoked in both shapes it refuses" \
        "the arms did not run: engine \`${engine:-none}\`, digest \`${good_digest:-none}\`"
fi

#        THE ARM THE VERIFIER OF #775 FOUND MISSING, and the defect it holds is
#        in the extractor vendor_cmd_judge reads and not in a judge. A
#        release record carries a top-level `release.digest` AND one `digest:`
#        per member, at deeper indentation. An extractor matching the key name
#        alone takes whichever comes first, so a record with no top-level digest
#        yields a MEMBER's digest — a value `headwater taxonomy vendor` refuses.
#        Fed into a judge that produced the one verdict this issue exists to make
#        impossible: `ok` for a page quoting a value a reader would be turned
#        away with. The anchor is the fix, and these two arms are what keep it.
mkdir -p "$scratch/digest"
printf '%s\n' \
    'release:' \
    '  name: headwater/standard' \
    '  version: 4.2.0' \
    '  members:' \
    '    - path: taxonomy.yml' \
    '      digest: sha256:0000000000000000000000000000000000000000000000000000000000000001' \
    '    - path: overlay.yml' \
    '      digest: sha256:0000000000000000000000000000000000000000000000000000000000000002' \
    >"$scratch/digest/no-top-level.yml"
same "  a release record stating no top-level digest yields no digest, never a member's" \
    "" "$(release_digest_of "$scratch/digest/no-top-level.yml")"

printf '%s\n' \
    'release:' \
    '  name: headwater/standard' \
    '  version: 4.2.0' \
    '  digest: sha256:000000000000000000000000000000000000000000000000000000000000000a' \
    '  members:' \
    '    - path: taxonomy.yml' \
    '      digest: sha256:0000000000000000000000000000000000000000000000000000000000000001' \
    >"$scratch/digest/top-level-first.yml"
same "  and a record that states one yields that one and not the member below it" \
    "sha256:000000000000000000000000000000000000000000000000000000000000000a" \
    "$(release_digest_of "$scratch/digest/top-level-first.yml")"

echo "the binary the page offers, and the run that uploads it"

# The second group here that reads something other than the page, and it reads
# it for the same reason group 6 runs a command: the claim is about a thing
# outside this file, and a judge that only reads the page cannot see it.
#
# What it holds is one string in three places. `.github/workflows/release.yml`
# names the assets it uploads; `site/install/index.html` lists every archive a
# stranger can download, and the archive fence of `README.md` downloads one of
# them. Until 2026-12-25 the README had the whole list too (#2620). Nothing else compares them, and nothing else can: the workflow runs
# on a tag and a tag is not pushed by a pull request, so the whole file is
# unexercised until the day somebody cuts a release, and the reader who finds
# the mismatch is the stranger following the page to a 404.
#
# The four cases below are therefore the only run either side ever gets before a
# tag exists, and each one is provoked in a scratch copy underneath.

release_wf="$root/.github/workflows/release.yml"
install_page="$root/site/install/index.html"
mkdir -p "$scratch/release"
offer="$scratch/release/offer.md"
release_offer_of "$install_page" "$readme" >"$offer"

# 7a. The population. A missing workflow is red rather than skipped, because
#     every case below it would otherwise judge two empty sets and agree.
if [ -f "$release_wf" ]; then
    pass "a release workflow exists (.github/workflows/release.yml)"
else
    fail "a release workflow exists (.github/workflows/release.yml)" \
        "no such file, so the four cases below have nothing to compare the page against"
fi

# 7b-7e. The real offer against the real workflow.
same "the page names the asset the workflow uploads" ok \
    "$(release_asset_judge "$offer" "$release_wf")"
same "  and the checksum beside it" ok \
    "$(release_checksum_judge "$offer" "$release_wf")"
same "  and a tag of the form the fence pins starts that workflow" ok \
    "$(release_trigger_judge "$release_wf" "$tag")"
same "  and the job that uploads may write to the release" ok \
    "$(release_write_judge "$release_wf")"
same "  and a tag already cut can be given one by hand" ok \
    "$(release_dispatch_judge "$release_wf")"
same "  and the upload hands over exactly what the page offers" ok \
    "$(release_upload_judge "$offer" "$release_wf")"
same "  and the release waits on every job that runs an archive where it was not built" ok \
    "$(release_gate_judge "$release_wf")"
more_than "  over the jobs that run an archive where it was not built" 1 \
    "$(release_smoke_jobs "$release_wf" | grep -c .)"
same "  and no step reads a command through an unguarded pipe" "" \
    "$(release_pipe_steps "$release_wf" offenders | tr '\n' '|')"
more_than "  over the asset names the page carries" 0 \
    "$(release_archives_of "$offer" page | grep -c .)"
more_than "  and the asset names the workflow carries" 0 \
    "$(release_archives_of "$release_wf" workflow | grep -c .)"
more_than "  and the names the upload command hands over" 0 \
    "$(release_uploaded_names "$release_wf" | grep -c .)"
more_than "  and the steps whose pipe is guarded" 0 \
    "$(release_pipe_steps "$release_wf" guarded | grep -c .)"

# 7f-7k. The judges, provoked. Each arm mutates ONE side in a scratch copy and
#        requires the verdict to name which way the pair went wrong. The
#        expected sentences are built from the names read out of the real files
#        and the same substitution the mutation makes, so nothing here writes an
#        asset name down: a page that ships a different triple tomorrow is
#        judged against that triple.
if [ -f "$release_wf" ]; then
    real_name=$(release_archives_of "$offer" page)
    sed 's/x86_64/aarch64/g' "$release_wf" >"$scratch/release/other-arch.yml"
    if cmp -s "$release_wf" "$scratch/release/other-arch.yml"; then
        fail "  a workflow uploading a different triple is named on both sides" \
            "the planted edit changed nothing, so this case measured nothing"
    else
        same "  a workflow uploading a different triple is named on both sides" \
            "the page names $(oneline "$real_name") and the workflow uploads $(oneline "$(printf '%s\n' "$real_name" | sed 's/x86_64/aarch64/g' | LC_ALL=C sort -u)")" \
            "$(release_asset_judge "$offer" "$scratch/release/other-arch.yml")"
    fi

    # The Windows lines download a zip, so the planted page drops it too.
    grep -v -e 'tar\.gz' -e 'windows-msvc\.zip' "$offer" >"$scratch/release/no-download.md"
    same "  a page that offers no download is not agreement" \
        "the workflow uploads an asset and the page names none" \
        "$(release_asset_judge "$scratch/release/no-download.md" "$release_wf")"

    grep -v 'contents: write' "$release_wf" >"$scratch/release/read-only.yml"
    same "  a job with no \`contents: write\` is refused" \
        "no job declares \`contents: write\`, so the upload runs with a read-only token" \
        "$(release_write_judge "$scratch/release/read-only.yml")"

    sed "s/'v\*'/'w*'/" "$release_wf" >"$scratch/release/wrong-glob.yml"
    same "  a trigger that the pinned tag does not match is refused" \
        "the tag the fence pins ($tag) matches none of $(oneline "$(release_tag_patterns "$scratch/release/wrong-glob.yml")")" \
        "$(release_trigger_judge "$scratch/release/wrong-glob.yml" "$tag")"

    grep -v 'tags:' "$release_wf" | grep -v "'v\*'" >"$scratch/release/no-tags.yml"
    same "  a workflow with no tag trigger at all is refused" \
        "the workflow triggers on no tag pattern, so pushing a tag runs nothing" \
        "$(release_trigger_judge "$scratch/release/no-tags.yml" "$tag")"

    grep -v 'workflow_dispatch:' "$release_wf" >"$scratch/release/no-dispatch.yml"
    same "  a workflow with no hand entry point is refused" \
        "no \`workflow_dispatch\`, so a tag already cut can never be given an asset" \
        "$(release_dispatch_judge "$scratch/release/no-dispatch.yml")"

    printf '%s\n' '# The name lives in a comment only' \
        '# headwater-<tag>-x86_64-unknown-linux-gnu.tar.gz' \
        '#   contents: write' >"$scratch/release/comments.yml"
    same "  a name that lives only in a comment uploads nothing" \
        "the page names an asset and the workflow uploads none" \
        "$(release_asset_judge "$offer" "$scratch/release/comments.yml")"
    same "  and a permission that lives only in a comment grants nothing" \
        "no job declares \`contents: write\`, so the upload runs with a read-only token" \
        "$(release_write_judge "$scratch/release/comments.yml")"

    # The two edits that leave every declared name in place and still send the
    # reader to a 404. A review of the first cut of this group found both: the
    # judges above read what the file writes down, and neither of these changes
    # a single name it writes down.
    grep -v 'gh release create' "$release_wf" >"$scratch/release/no-upload.yml"
    same "  a workflow that declares the names and uploads neither is refused" \
        "no \`gh release upload\` or \`gh release create\` hands over an asset, so the tag gets nothing" \
        "$(release_upload_judge "$offer" "$scratch/release/no-upload.yml")"

    sed -e '/gh release create/s/ "\$gnu"//' -e '/gh release create/s/ "\$musl"//' \
        -e '/gh release create/s/ "\$darwin"//' \
        -e '/gh release create/s/ "\$musl_arm"//' -e '/gh release create/s/ "\$darwin_intel"//' \
        -e '/gh release create/s/ "\$windows"//' \
        "$release_wf" >"$scratch/release/checksum-only.yml"
    if cmp -s "$release_wf" "$scratch/release/checksum-only.yml"; then
        fail "  a workflow that uploads the checksum and not the archive is refused" \
            "the planted edit changed nothing, so this case measured nothing"
    else
        same "  a workflow that uploads the checksum and not the archive is refused" \
            "the page offers $(oneline "$(release_names_raw "$offer" page | LC_ALL=C sort -u)") and the upload attaches $(oneline "$(release_checksums_of "$offer" page)")" \
            "$(release_upload_judge "$offer" "$scratch/release/checksum-only.yml")"
    fi

    sed 's/create "\$TAG" "\$gnu"/create "$TAG" "$archive"/' \
        "$release_wf" >"$scratch/release/renamed-var.yml"
    if [ "$(release_upload_judge "$offer" "$scratch/release/renamed-var.yml")" = ok ]; then
        fail "  an operand naming a variable nothing assigns is refused" \
            "the judge returned \`ok\` for an upload whose first operand resolves to nothing"
    else
        pass "  an operand naming a variable nothing assigns is refused"
    fi

    # #975. A page that offers the macOS archive against a workflow that has
    # stopped building it is the same 404 as a wrong triple, for one platform
    # of three. Every line naming the darwin target goes, so the build row,
    # the smoke job's names and the upload operands all go together.
    grep -v 'aarch64-apple-darwin' "$release_wf" >"$scratch/release/no-darwin.yml"
    if cmp -s "$release_wf" "$scratch/release/no-darwin.yml"; then
        fail "  a page offering an archive the workflow no longer builds is refused" \
            "the planted edit changed nothing, so this case measured nothing"
    else
        same "  a page offering an archive the workflow no longer builds is refused" \
            "the page names $(oneline "$real_name") and the workflow uploads $(oneline "$(printf '%s\n' "$real_name" | grep -v 'aarch64-apple-darwin')")" \
            "$(release_asset_judge "$offer" "$scratch/release/no-darwin.yml")"
    fi

    # A smoke job the release does not wait on reports a broken archive after
    # the release already carries it.
    sed '/^    needs: \[.*smoke/s/, smoke-macos//' "$release_wf" >"$scratch/release/ungated.yml"
    if cmp -s "$release_wf" "$scratch/release/ungated.yml"; then
        fail "  a release that does not wait on a smoke job is refused" \
            "the planted edit changed nothing, so this case measured nothing"
    else
        same "  a release that does not wait on a smoke job is refused" \
            "the job that creates the release does not wait on smoke-macos" \
            "$(release_gate_judge "$scratch/release/ungated.yml")"
    fi

    sed 's/^  smoke-/  check-/' "$release_wf" >"$scratch/release/no-smoke.yml"
    same "  and a workflow with no smoke job at all is refused" \
        "no job runs an archive on a host that did not build it, so nothing stops a release whose archive cannot run" \
        "$(release_gate_judge "$scratch/release/no-smoke.yml")"

    # A `needs:` holds publish only while the job's `if:` leaves the default
    # `success()` in place. A status function overrides it, and the release is
    # then created whatever the smoke jobs did.
    sed '/^  publish:/,/^  [A-Za-z]/s/^    if: \(.*\)$/    if: always() \&\& (\1)/' \
        "$release_wf" >"$scratch/release/always.yml"
    if cmp -s "$release_wf" "$scratch/release/always.yml"; then
        fail "  a release whose \`if:\` overrides the smoke gate is refused" \
            "the planted edit changed nothing, so this case measured nothing"
    else
        same "  a release whose \`if:\` overrides the smoke gate is refused" \
            "the job that creates the release calls always() in its \`if:\`, so it runs whatever the smoke jobs did" \
            "$(release_gate_judge "$scratch/release/always.yml")"
    fi

    # #975. An expression ignores the case of a function name, so the same
    # override spelled `Always()` holds nothing either.
    sed '/^  publish:/,/^  [A-Za-z]/s/^    if: \(.*\)$/    if: Always() \&\& (\1)/' \
        "$release_wf" >"$scratch/release/always-cased.yml"
    if cmp -s "$release_wf" "$scratch/release/always-cased.yml"; then
        fail "  and so is one that spells it \`Always()\`" \
            "the planted edit changed nothing, so this case measured nothing"
    else
        same "  and so is one that spells it \`Always()\`" \
            "the job that creates the release calls Always() in its \`if:\`, so it runs whatever the smoke jobs did" \
            "$(release_gate_judge "$scratch/release/always-cased.yml")"
    fi

    # #975. A page that pins one tag in its checkout and downloads another
    # sends a reader to an archive the pinned source did not build. Only the
    # pinned tag reads as `<tag>`, so the other version is named.
    sed '/^curl .*releases\/download\//s/v0\.[0-9]*\.[0-9]*/v0.0.9/g' "$readme" >"$scratch/release/other-version.readme"
    release_offer_of "$install_page" "$scratch/release/other-version.readme" >"$scratch/release/other-version.md"
    if cmp -s "$offer" "$scratch/release/other-version.md"; then
        fail "  a download of a version the fence does not pin is refused" \
            "the planted edit changed nothing, so this case measured nothing"
    else
        ov_names=$(release_archives_of "$scratch/release/other-version.md" page)
        if printf '%s\n' "$ov_names" | grep -q 'headwater-v0\.0\.9-'; then
            pass "  a download of a version the fence does not pin is refused"
        else
            fail "  a download of a version the fence does not pin is refused" \
                "the page names $(oneline "$ov_names"), so the other version read as the pinned tag"
        fi
    fi

    # A smoke job that cannot fail is a smoke job that holds nothing, whether
    # the job or one of its steps swallows the failure.
    sed '/^  smoke-linux:/a\
    continue-on-error: true' "$release_wf" >"$scratch/release/soft-job.yml"
    if cmp -s "$release_wf" "$scratch/release/soft-job.yml"; then
        fail "  a smoke job that does not fail on a broken archive is refused" \
            "the planted edit changed nothing, so this case measured nothing"
    else
        same "  a smoke job that does not fail on a broken archive is refused" \
            "smoke-linux sets \`continue-on-error: true\`, so a broken archive does not stop the release" \
            "$(release_gate_judge "$scratch/release/soft-job.yml")"
    fi

    sed '/^  smoke-macos:/,/^  [A-Za-z]/{/^      - name:/a\
        continue-on-error: true
}' "$release_wf" >"$scratch/release/soft-step.yml"
    if cmp -s "$release_wf" "$scratch/release/soft-step.yml"; then
        fail "  and so is one whose step does not fail" \
            "the planted edit changed nothing, so this case measured nothing"
    else
        same "  and so is one whose step does not fail" \
            "smoke-macos sets \`continue-on-error: true\`, so a broken archive does not stop the release" \
            "$(release_gate_judge "$scratch/release/soft-step.yml")"
    fi

    # A smoke job pointed at the archive the build host already ran proves
    # nothing about the one a stranger downloads. The gnu row is the one build
    # target no smoke job runs, by design, so moving the musl smoke onto it
    # leaves the musl archive unrun.
    sed '/^  smoke-linux:/,/^  [A-Za-z]/s/x86_64-unknown-linux-musl/x86_64-unknown-linux-gnu/g' \
        "$release_wf" >"$scratch/release/smoke-gnu.yml"
    if cmp -s "$release_wf" "$scratch/release/smoke-gnu.yml"; then
        fail "  a build target that no smoke job runs is refused" \
            "the planted edit changed nothing, so this case measured nothing"
    else
        same "  a build target that no smoke job runs is refused" \
            "no smoke job runs the x86_64-unknown-linux-musl archive" \
            "$(release_gate_judge "$scratch/release/smoke-gnu.yml")"
    fi

    sed '/^  smoke-linux:/,/^  [A-Za-z]/s/name: x86_64-unknown-linux-musl/name: x86_64-unknown-linux-gnu/' \
        "$release_wf" >"$scratch/release/smoke-split.yml"
    if cmp -s "$release_wf" "$scratch/release/smoke-split.yml"; then
        fail "  and a smoke job that downloads one archive and runs another" \
            "the planted edit changed nothing, so this case measured nothing"
    else
        same "  and a smoke job that downloads one archive and runs another" \
            "smoke-linux downloads x86_64-unknown-linux-gnu and runs the x86_64-unknown-linux-musl archive" \
            "$(release_gate_judge "$scratch/release/smoke-split.yml")"
    fi

    # #1601. `--version` shows that a binary starts, and not that it can read
    # a lock, walk a tree and run the rules. A smoke job whose archive never
    # reads a corpus lets an archive that cannot read one ship.
    sed '/^  smoke-macos:/,/^  [A-Za-z]/{/\.\/headwater check/d;}' \
        "$release_wf" >"$scratch/release/no-check.yml"
    if cmp -s "$release_wf" "$scratch/release/no-check.yml"; then
        fail "  a smoke job that runs no \`headwater check\` over a corpus is refused" \
            "the planted edit changed nothing, so this case measured nothing"
    else
        same "  a smoke job that runs no \`headwater check\` over a corpus is refused" \
            "smoke-macos runs no \`headwater check\` over a corpus, so an archive that cannot read one still ships" \
            "$(release_gate_judge "$scratch/release/no-check.yml")"
    fi

    # #1601. A build row removed while its smoke job and its upload stay is an
    # archive the page offers and no run builds.
    sed '/^          - target: aarch64-unknown-linux-musl/,+3d' \
        "$release_wf" >"$scratch/release/no-arm-row.yml"
    if cmp -s "$release_wf" "$scratch/release/no-arm-row.yml"; then
        fail "  a smoke job that runs an archive no build row makes is refused" \
            "the planted edit changed nothing, so this case measured nothing"
    else
        same "  a smoke job that runs an archive no build row makes is refused" \
            "smoke-linux-arm runs the aarch64-unknown-linux-musl archive, and no build row makes it" \
            "$(release_gate_judge "$scratch/release/no-arm-row.yml")"
    fi

    # #1601. The Windows archive is a zip, and a judge that reads `.tar.gz`
    # alone sees a page that omits it as agreement. The taxonomy zip the page
    # also names, `headwater-standard-<version>.zip`, is not an engine asset,
    # so the zip is read by its `<tag>` prefix and never by its suffix alone.
    win_zip='headwater-<tag>-x86_64-pc-windows-msvc.zip'
    # The zip is dropped from the install page, and the README keeps its own
    # PowerShell block, so an offer that read the zip out of the README is
    # green here and red on the page that lost it.
    sed 's/headwater-v[0-9.]*-x86_64-pc-windows-msvc\.zip//g' "$install_page" >"$scratch/release/no-zip.html"
    release_offer_of "$scratch/release/no-zip.html" "$readme" >"$scratch/release/no-zip.md"
    nz_page=$(release_archives_of "$scratch/release/no-zip.md" page)
    same "  an install page that offers no Windows zip is refused" \
        "the page names $(oneline "$(printf '%s\n' "$real_name" | grep -v -xF "$win_zip")") and the workflow uploads $(oneline "$real_name")" \
        "$(release_asset_judge "$scratch/release/no-zip.md" "$release_wf")"
    same "  and the taxonomy zip the tutorial names is not read as an engine asset" "headwater-standard-<version>.zip|" \
        "$(taxonomy_asset_name_of "$vendor_tutorial")|$(release_archives_of "$vendor_tutorial" page | grep 'headwater-standard')"

    # #2620. The install page is the list, so each way it can part from the
    # workflow is planted on it.
    sed 's/aarch64-apple-darwin/riscv64gc-unknown-linux-gnu/g' "$install_page" >"$scratch/release/riscv.html"
    release_offer_of "$scratch/release/riscv.html" "$readme" >"$scratch/release/riscv.md"
    same "  an install page that offers an archive the workflow does not build is refused" \
        "the page names $(oneline "$(printf '%s\n' "$real_name" | sed 's/aarch64-apple-darwin/riscv64gc-unknown-linux-gnu/' | LC_ALL=C sort -u)") and the workflow uploads $(oneline "$real_name")" \
        "$(release_asset_judge "$scratch/release/riscv.md" "$release_wf")"
    sed 's/Each archive has a <code>\.sha256<\/code> file beside it/Each archive is/' "$install_page" >"$scratch/release/no-sums.html"
    release_offer_of "$scratch/release/no-sums.html" "$readme" >"$scratch/release/no-sums.md"
    same "  an install page that no longer says each archive has a checksum is refused" \
        "the page names $win_zip.sha256 and the workflow writes $(oneline "$(release_checksums_of "$release_wf" workflow)")" \
        "$(release_checksum_judge "$scratch/release/no-sums.md" "$release_wf")"
    sed 's/x86_64-unknown-linux-musl/x86_64-unknown-freebsd/g' "$readme" >"$scratch/release/bsd.readme"
    release_offer_of "$install_page" "$scratch/release/bsd.readme" >"$scratch/release/bsd.md"
    same "  and so is a README whose own fence downloads an archive the workflow does not build" \
        "the page names $(oneline "$(printf '%s\n%s\n' "$real_name" 'headwater-<tag>-x86_64-unknown-freebsd.tar.gz' | LC_ALL=C sort -u)") and the workflow uploads $(oneline "$real_name")" \
        "$(release_asset_judge "$scratch/release/bsd.md" "$release_wf")"
    { printf '%s\n' '<!-- once,' 'headwater-v0.0.9-riscv64gc-unknown-linux-gnu.tar.gz -->'; cat "$install_page"; } >"$scratch/release/comment.html"
    release_offer_of "$scratch/release/comment.html" "$readme" >"$scratch/release/comment.md"
    same "  and a name in a comment of the install page is not an offer" ok \
        "$(release_asset_judge "$scratch/release/comment.md" "$release_wf")"

    # #1601. The Windows row runs on no host but its builder unless a smoke
    # job downloads its zip.
    sed '/^  smoke-windows:/,/^  [A-Za-z]/{/^  [A-Za-z]/!d;/^  smoke-windows:/d;}' \
        "$release_wf" >"$scratch/release/no-smoke-windows.yml"
    if cmp -s "$release_wf" "$scratch/release/no-smoke-windows.yml"; then
        fail "  a Windows row that no smoke job runs is refused" \
            "the planted edit changed nothing, so this case measured nothing"
    else
        same "  a Windows row that no smoke job runs is refused" \
            "no smoke job runs the x86_64-pc-windows-msvc archive" \
            "$(release_gate_judge "$scratch/release/no-smoke-windows.yml")"
    fi

    # #1601. The Windows binary is `headwater.exe`, and its check line is read
    # like `./headwater check`: removing it is refused like removing that.
    sed '/^  smoke-windows:/,/^  [A-Za-z]/{/\.\/headwater\.exe check/d;}' \
        "$release_wf" >"$scratch/release/no-windows-check.yml"
    if cmp -s "$release_wf" "$scratch/release/no-windows-check.yml"; then
        fail "  a Windows smoke job that runs no \`headwater.exe check\` is refused" \
            "the planted edit changed nothing, so this case measured nothing"
    else
        same "  a Windows smoke job that runs no \`headwater.exe check\` is refused" \
            "smoke-windows runs no \`headwater check\` over a corpus, so an archive that cannot read one still ships" \
            "$(release_gate_judge "$scratch/release/no-windows-check.yml")"
    fi

    # A check whose status `|| true` swallows holds nothing, and neither does
    # one that names no corpus.
    sed '/^  smoke-linux:/,/^  [A-Za-z]/s/\(\.\/headwater check .*\)$/\1 || true/' \
        "$release_wf" >"$scratch/release/soft-check.yml"
    if cmp -s "$release_wf" "$scratch/release/soft-check.yml"; then
        fail "  and so is one whose check cannot fail" \
            "the planted edit changed nothing, so this case measured nothing"
    else
        same "  and so is one whose check cannot fail" \
            "smoke-linux runs no \`headwater check\` over a corpus, so an archive that cannot read one still ships" \
            "$(release_gate_judge "$scratch/release/soft-check.yml")"
    fi
    sed '/^  smoke-linux:/,/^  [A-Za-z]/s/\(\.\/headwater check\) --root .*$/\1 --help/' \
        "$release_wf" >"$scratch/release/no-root.yml"
    if cmp -s "$release_wf" "$scratch/release/no-root.yml"; then
        fail "  and so is one whose check names no corpus" \
            "the planted edit changed nothing, so this case measured nothing"
    else
        same "  and so is one whose check names no corpus" \
            "smoke-linux runs no \`headwater check\` over a corpus, so an archive that cannot read one still ships" \
            "$(release_gate_judge "$scratch/release/no-root.yml")"
    fi

    # A line that names the check and does not run it, or runs it where its
    # status is never read, holds nothing either: `echo` prints it, `:` does
    # nothing with it, and a trailing `&` puts it in the background, so a
    # failing check leaves the job green. The verifier of #1601 found all
    # three passing.
    for inert in echo colon background; do
        case $inert in
            echo) inert_edit='s/^\( *\)\(\.\/headwater check .*\)$/\1echo \2/' ;;
            colon) inert_edit='s/^\( *\)\(\.\/headwater check .*\)$/\1: \2/' ;;
            background) inert_edit='s/^\( *\.\/headwater check .*\)$/\1 \&/' ;;
        esac
        sed "/^  smoke-linux:/,/^  [A-Za-z]/$inert_edit" \
            "$release_wf" >"$scratch/release/inert-$inert.yml"
        if cmp -s "$release_wf" "$scratch/release/inert-$inert.yml"; then
            fail "  and so is one whose check line does not run it ($inert)" \
                "the planted edit changed nothing, so this case measured nothing"
        else
            same "  and so is one whose check line does not run it ($inert)" \
                "smoke-linux runs no \`headwater check\` over a corpus, so an archive that cannot read one still ships" \
                "$(release_gate_judge "$scratch/release/inert-$inert.yml")"
        fi
    done

    # #764. The release attaches a Debian package, so a workflow that attaches
    # it with no smoke job that installs it is refused.
    sed 's/^  smoke-apt:/  check-apt:/' "$release_wf" >"$scratch/release/no-apt.yml"
    if cmp -s "$release_wf" "$scratch/release/no-apt.yml"; then
        fail "  a Debian package that no smoke job installs is refused" \
            "the planted edit changed nothing, so this case measured nothing"
    else
        same "  a Debian package that no smoke job installs is refused" \
            "no smoke job installs the headwater_\${version}_amd64.deb package the release attaches" \
            "$(release_gate_judge "$scratch/release/no-apt.yml")"
    fi

    # The guard on the guard. `bash -e` without `pipefail` takes the LAST
    # command's status, so a version check written as `$(binary | awk …)` passes
    # for every tag when the binary refuses to run. That is what this workflow
    # did, and no judge above could see it, because the defect is in a shell
    # option and not in a name.
    guarded=$(release_pipe_steps "$release_wf" guarded | tr '\n' '|')
    sed 's/^          set -eo pipefail$//' "$release_wf" >"$scratch/release/no-pipefail.yml"
    if cmp -s "$release_wf" "$scratch/release/no-pipefail.yml"; then
        fail "  a step reading a command through an unguarded pipe is named" \
            "the planted edit changed nothing, so this case measured nothing"
    else
        same "  a step reading a command through an unguarded pipe is named" \
            "$guarded" \
            "$(release_pipe_steps "$scratch/release/no-pipefail.yml" offenders | tr '\n' '|')"

    # 7l. The strongest assertion available about a workflow no pull request can
    #     run. Nothing on a branch can prove that the next cut release carries
    #     the digest: the run happens on a pushed tag, against a GitHub API, on
    #     a machine this suite never sees. What IS available is the workflow's
    #     own text, extracted by the step name and EXECUTED against this
    #     checkout, so the awk that reads the record and the sentence it prints
    #     are the ones the tag will run rather than a paraphrase of them.
    same "  and the release it creates states the digest a consumer pins" ok \
        "$(release_notes_judge "$release_wf")"

    notes_step="The digest the package in this tree publishes"
    workflow_step_run "$release_wf" "$notes_step" >"$scratch/release/notes-step.sh"
    if [ -s "$scratch/release/notes-step.sh" ]; then
        pass "  and the step that builds those notes can be read out by name"
        mkdir -p "$scratch/release/tree/.headwater/packages/headwater-standard"
        cp "$root/.headwater/packages/headwater-standard/release.yml" \
            "$scratch/release/tree/.headwater/packages/headwater-standard/release.yml"
        notes_status=$(cd "$scratch/release/tree" && GITHUB_REPOSITORY=headwater-ai/headwater sh "$scratch/release/notes-step.sh" >notes.log 2>&1; echo $?)
        same "  and running it against this checkout exits 0" 0 "$notes_status"
        same "  and it writes the \`release.digest\` of the record in the tree it ran in" \
            "release.digest: $good_digest" \
            "$(head -1 "$scratch/release/tree/release-notes.md" 2>/dev/null)"

        # What the digest is the digest of (#1986). The v0.6.1 notes gave the
        # digest of `headwater/standard` 4.16.1 as it stood in the tagged
        # source tree, named no version, and no published zip carried that
        # digest. The notes now name the version, say that the digest is of
        # the copy in this tag's source tree, and name the taxonomy release
        # that would carry it. The step reaches no network (HW-DR-0090), so it
        # cannot say whether that release exists, and the notes say so.
        good_version=$(release_version_of "$root/.headwater/packages/headwater-standard/release.yml")
        notes_body=$(tr '\n' ' ' <"$scratch/release/tree/release-notes.md" 2>/dev/null)
        case $notes_body in
            *"\`headwater/standard\` $good_version"*)
                pass "  and the notes name \`headwater/standard\` $good_version, the version of that digest" ;;
            *) fail "  and the notes name \`headwater/standard\` $good_version, the version of that digest" \
                "the notes do not name \`headwater/standard\` $good_version, so a reader cannot tell which package the digest is of" ;;
        esac
        case $notes_body in
            *"--expect $good_digest\`"*)
                pass "  and the vendor command in the notes passes that digest to \`--expect\`" ;;
            *) fail "  and the vendor command in the notes passes that digest to \`--expect\`" \
                "the notes do not carry \`--expect $good_digest\`, so the command a reader copies pins something other than the digest" ;;
        esac
        case $notes_body in
            *"as it stands in the source tree of this tag"*)
                pass "  and the notes say the digest is of the copy in this tag's source tree" ;;
            *) fail "  and the notes say the digest is of the copy in this tag's source tree" \
                "the notes do not say that the digest is of the package in the tagged source tree, so a reader takes it for the digest of a downloadable zip" ;;
        esac
        case $notes_body in
            *"taxonomy/headwater-standard/v$good_version"*)
                pass "  and the notes name the taxonomy release \`taxonomy/headwater-standard/v$good_version\` that would carry it" ;;
            *) fail "  and the notes name the taxonomy release \`taxonomy/headwater-standard/v$good_version\` that would carry it" \
                "the notes name no \`taxonomy/headwater-standard/v$good_version\`, so a reader has no zip to look for" ;;
        esac
        case $notes_body in
            *"https://github.com/headwater-ai/headwater/releases/tag/taxonomy/headwater-standard/v$good_version"*"https://github.com/headwater-ai/headwater/releases?q=taxonomy"*)
                pass "  and the notes link that release and the list of taxonomy releases in the repository the run names" ;;
            *) fail "  and the notes link that release and the list of taxonomy releases in the repository the run names" \
                "the notes do not carry both links under \`https://github.com/\$GITHUB_REPOSITORY/releases\`, so a reader has no place to look" ;;
        esac

        # The version is read from the `release:` block alone. A record that
        # opens with another top-level block carrying its own two-space
        # `version:` must still yield the release's version, or an awk that
        # lost its block anchor would name a version nobody published.
        { printf 'source:\n  version: 0.0.0-not-the-release\n'
          cat "$root/.headwater/packages/headwater-standard/release.yml"
        } >"$scratch/release/tree/.headwater/packages/headwater-standard/release.yml"
        rm -f "$scratch/release/tree/release-notes.md"
        (cd "$scratch/release/tree" && GITHUB_REPOSITORY=headwater-ai/headwater sh "$scratch/release/notes-step.sh" >notes.log 2>&1)
        case $(tr '\n' ' ' <"$scratch/release/tree/release-notes.md" 2>/dev/null) in
            *"\`headwater/standard\` $good_version as it stands"*)
                pass "  and a \`version:\` outside the \`release:\` block is not taken for the release's" ;;
            *) fail "  and a \`version:\` outside the \`release:\` block is not taken for the release's" \
                "over a record that opens with another block carrying \`version:\`, the notes do not name \`headwater/standard\` $good_version" ;;
        esac

        # The second mutation arm. A record with no `release.version` must stop
        # the release rather than cut one whose notes name no version. Only the
        # two-space `version:` directly under `release:` goes: a member line is
        # indented further, so the anchor leaves members alone.
        grep -v '^  version:' "$root/.headwater/packages/headwater-standard/release.yml" \
            >"$scratch/release/tree/.headwater/packages/headwater-standard/release.yml"
        rm -f "$scratch/release/tree/release-notes.md"
        unversioned_status=$(cd "$scratch/release/tree" && sh "$scratch/release/notes-step.sh" >notes.log 2>&1; echo $?)
        if [ "$unversioned_status" = 0 ]; then
            fail "  and a record stating no version stops the release" \
                "the step exited 0 over a record with no \`release.version\`, so the release would name no version beside its digest"
        else
            pass "  and a record stating no version stops the release"
        fi

        # The mutation arm. A record with no `release.digest` must stop the
        # release rather than cut one whose notes open with an empty value.
        grep -v '^  digest:' "$root/.headwater/packages/headwater-standard/release.yml" \
            >"$scratch/release/tree/.headwater/packages/headwater-standard/release.yml"
        rm -f "$scratch/release/tree/release-notes.md"
        blank_status=$(cd "$scratch/release/tree" && sh "$scratch/release/notes-step.sh" >notes.log 2>&1; echo $?)
        if [ "$blank_status" = 0 ]; then
            fail "  and a record stating no digest stops the release" \
                "the step exited 0 over a record with no \`release.digest\`, so the release would be cut with an empty value in its notes"
        else
            pass "  and a record stating no digest stops the release"
        fi
    else
        fail "  and the step that builds those notes can be read out by name" \
            "no step named \`$notes_step\` with a \`run: |\` block, so the notes this workflow states cannot be run here and a grep for the flag is all that is left"
    fi

    # 7l'. What the README says about those notes. The engine release states
    #      the `release.digest` of the package in its tree, so the README may
    #      not tell a reader that it states none (#1336).
    same "  and the README does not say an engine release states no digest" ok \
        "$(engine_digest_claim_judge "$readme" "$release_wf")"

    # The same judge, provoked: a README that carries the clause #1336 removed
    # is refused with the clause quoted.
    edc_old="The taxonomy package is verified through its own tag namespace rather than through this engine release, because an engine release states no digest for the package its tree happens to carry."
    { cat "$readme"; printf '\n%s\n' "$edc_old"; } >"$scratch/release/stale-claim.md"
    same "  a README that says an engine release states no digest is refused" \
        "the README says \"$edc_old\", but \`gh release create\` in the engine workflow passes a notes file that the step \"The digest the package in this tree publishes\" opens with \`release.digest\`" \
        "$(engine_digest_claim_judge "$scratch/release/stale-claim.md" "$release_wf")"
    same "  and the same README is not refused where the workflow states no digest" ok \
        "$(engine_digest_claim_judge "$scratch/release/stale-claim.md" "$scratch/release/no-upload.yml")"

    # 7l', continued. The claim in other words. The #1397 verifier wrote the
    # clause eight ways, and a judge that read one verb in one number passed
    # four of them: a plural, a bare verb, "does not state" and a sentence
    # that opens "No engine release". Each is refused with itself quoted.
    printf '%s\n' \
        'An engine release carries no digest for its package.' \
        'Engine releases state no digest for the package they carry.' \
        'The notes of an engine release carry no `release.digest`.' \
        'No engine release states a digest.' \
        'An engine release does not state a digest for its package.' \
        'The engine release has no `release.digest` in its notes.' \
        'An engine release states no digest, so pin the taxonomy one.' \
        'The Engine Release states no digest.' >"$scratch/release/digest-wordings.txt"
    edc_n=0
    while IFS= read -r edc_wording; do
        edc_n=$((edc_n + 1))
        { cat "$readme"; printf '\n%s\n' "$edc_wording"; } >"$scratch/release/wording-$edc_n.md"
        same "  a README that says \"$edc_wording\" is refused" \
            "the README says \"$edc_wording\", but \`gh release create\` in the engine workflow passes a notes file that the step \"The digest the package in this tree publishes\" opens with \`release.digest\`" \
            "$(engine_digest_claim_judge "$scratch/release/wording-$edc_n.md" "$release_wf")"
    done <"$scratch/release/digest-wordings.txt"
    same "  over the eight wordings the #1397 verifier wrote" 8 "$edc_n"
    # Each other part of the three shapes, one wording apiece, so narrowing
    # any alternative of the pattern goes red: "No engine release" in the
    # plural, "have no", "do not", "does not carry", "does not have", and
    # "any" in place of "a" in both shapes that take an article.
    printf '%s\n' \
        'No engine releases carry a `release.digest`.' \
        'Engine releases have no `release.digest`.' \
        'Engine releases do not carry any digest.' \
        'An engine release does not carry a `release.digest`.' \
        'An engine release does not have a digest.' \
        'No engine release states any digest.' >"$scratch/release/digest-shapes.txt"
    edc_n=0
    while IFS= read -r edc_wording; do
        edc_n=$((edc_n + 1))
        { cat "$readme"; printf '\n%s\n' "$edc_wording"; } >"$scratch/release/shape-$edc_n.md"
        same "  and a README that says \"$edc_wording\" is refused" \
            "the README says \"$edc_wording\", but \`gh release create\` in the engine workflow passes a notes file that the step \"The digest the package in this tree publishes\" opens with \`release.digest\`" \
            "$(engine_digest_claim_judge "$scratch/release/shape-$edc_n.md" "$release_wf")"
    done <"$scratch/release/digest-shapes.txt"
    same "  over six wordings, one for each part of the three shapes" 6 "$edc_n"
    # The control: a sentence that says the engine release DOES state the
    # digest is true, and a judge widened past negation would refuse it.
    { cat "$readme"; printf '\n%s\n' 'Each engine release states the `release.digest` of the package in its tree.'; } >"$scratch/release/true-claim.md"
    same "  and a README that says an engine release states the digest is not refused" ok \
        "$(engine_digest_claim_judge "$scratch/release/true-claim.md" "$release_wf")"

    # 7l''. What the explanation page says about the APT route. The workflow
    #       signs the metadata only when `APT_SIGNING_KEY` is set, so the apt
    #       row of the route table names that secret (#1336).
    apt_page="$root/docs/explanations/how-a-headwater-release-reaches-an-adopter.md"
    same "  and the explanation page's apt row names the condition the APT signature has" ok \
        "$(apt_condition_judge "$apt_page" "$release_wf")"
    # The README's apt paragraph states the same condition in words, because
    # its reader has no route table: the paragraph that opens the apt route
    # names the signing key, and says what a release cut without it carries.
    readme_apt=$(grep '^\*\*Install it with apt' "$readme" | head -1)
    case $readme_apt in
        *"APT signing key set"*"without that key"*)
            pass "  and the README's apt paragraph names the signing key the APT repository needs" ;;
        *) fail "  and the README's apt paragraph names the signing key the APT repository needs" \
            "the paragraph that opens the apt route states a signed APT repository for every engine release, but the step \"Sign the APT metadata\" signs nothing when \`APT_SIGNING_KEY\` is empty" ;;
    esac
    sed '/^| the `headwater` binary in a Debian package |/s/|[^|]*|$/| apt checks the signature of the repository metadata |/' \
        "$apt_page" >"$scratch/release/apt-unconditional.md"
    if cmp -s "$apt_page" "$scratch/release/apt-unconditional.md"; then
        fail "  an apt row that states the signature with no condition is refused" \
            "the planted edit changed nothing, so this case measured nothing"
    else
        same "  an apt row that states the signature with no condition is refused" \
            "the apt row of the route table states the signature and not the \`APT_SIGNING_KEY\` secret, but the step \"Sign the APT metadata\" exits 0 and signs nothing when that secret is empty" \
            "$(apt_condition_judge "$scratch/release/apt-unconditional.md" "$release_wf")"
    fi

    # 7l'', continued. The early exit in braces is the same early exit, so a
    # workflow that writes `${APT_SIGNING_KEY}` still holds the row to the
    # condition.
    sed 's/-z "\$APT_SIGNING_KEY"/-z "${APT_SIGNING_KEY}"/' "$release_wf" >"$scratch/release/apt-braces.yml"
    if cmp -s "$release_wf" "$scratch/release/apt-braces.yml"; then
        fail "  an early exit written \`\${APT_SIGNING_KEY}\` still holds the row to the condition" \
            "the planted edit changed nothing, so this case measured nothing"
    else
        same "  an early exit written \`\${APT_SIGNING_KEY}\` still holds the row to the condition" \
            "the apt row of the route table states the signature and not the \`APT_SIGNING_KEY\` secret, but the step \"Sign the APT metadata\" exits 0 and signs nothing when that secret is empty" \
            "$(apt_condition_judge "$scratch/release/apt-unconditional.md" "$scratch/release/apt-braces.yml")"
    fi

    # 7l'', continued. A step the judge cannot find is not a step that signs
    # unconditionally. Renaming it emptied what the judge read, and an empty
    # read passed as `ok` (#1406).
    sed 's/- name: Sign the APT metadata/- name: Sign the Debian metadata/' "$release_wf" >"$scratch/release/apt-renamed.yml"
    same "  a workflow whose signing step is renamed is refused, not read as unconditional" \
        "no step named \"Sign the APT metadata\" with a \`run: |\` block in the engine workflow, so nothing says whether the APT signature has a condition" \
        "$(apt_condition_judge "$apt_page" "$scratch/release/apt-renamed.yml")"
    # And the contract that stays: a step that exists and signs with no early
    # exit lets the page state the signature alone.
    sed '/-z "\$APT_SIGNING_KEY"/,/^ *fi$/d' "$release_wf" >"$scratch/release/apt-always.yml"
    same "  and a step that signs with no early exit lets the row state the signature alone" ok \
        "$(apt_condition_judge "$scratch/release/apt-unconditional.md" "$scratch/release/apt-always.yml")"

    # 7l'', continued. The page states the condition in three places: the
    # route table's apt row, the bold lead of the numbered item on the APT
    # repository, and the summary in its front matter. A reader who skims
    # reads the lead and the summary, not the row, so each is held.
    sed 's/^\([0-9][0-9]*\. \)\*\*The APT repository is signed[^*]*\*\*/\1**The APT repository is signed.**/' \
        "$apt_page" >"$scratch/release/apt-lead.md"
    if cmp -s "$apt_page" "$scratch/release/apt-lead.md"; then
        fail "  a numbered item whose lead states the APT signature with no condition is refused" \
            "the planted edit changed nothing, so this case measured nothing"
    else
        same "  a numbered item whose lead states the APT signature with no condition is refused" \
            "the lead \"The APT repository is signed.\" states the APT signature and not its condition, but the step \"Sign the APT metadata\" exits 0 and signs nothing when \`APT_SIGNING_KEY\` is empty" \
            "$(apt_condition_judge "$scratch/release/apt-lead.md" "$release_wf")"
    fi
    sed '/^[0-9][0-9]*\. \*\*The APT repository is signed/d' "$apt_page" >"$scratch/release/apt-nolead.md"
    same "  a page with no numbered item on the APT signature is refused" \
        "the page has no numbered item whose bold lead states the APT signature, so its reader meets the condition in the route table alone" \
        "$(apt_condition_judge "$scratch/release/apt-nolead.md" "$release_wf")"
    sed '/^summary:/s/The APT repository exists only when CI holds the signing subkey, and that subkey signs it\./The APT repository is signed by a subkey that CI holds./' \
        "$apt_page" >"$scratch/release/apt-summary.md"
    if cmp -s "$apt_page" "$scratch/release/apt-summary.md"; then
        fail "  a summary that states the APT repository with no condition is refused" \
            "the planted edit changed nothing, so this case measured nothing"
    else
        same "  a summary that states the APT repository with no condition is refused" \
            "the summary says \"The APT repository is signed by a subkey that CI holds.\" and not when the repository exists, but the step \"Sign the APT metadata\" exits 0 and signs nothing when \`APT_SIGNING_KEY\` is empty" \
            "$(apt_condition_judge "$scratch/release/apt-summary.md" "$release_wf")"
    fi

    # 7m. The judge, provoked. Stripping the second flag leaves the call legal,
    #     leaves every name in place, and leaves the release stating no digest —
    #     which is the state `v0.1.2` was cut in.
    sed 's/ --notes-file release-notes\.md//' "$release_wf" >"$scratch/release/generated-only.yml"
    if cmp -s "$release_wf" "$scratch/release/generated-only.yml"; then
        fail "  a release cut with generated notes alone is refused" \
            "the planted edit changed nothing, so this case measured nothing"
    else
        same "  a release cut with generated notes alone is refused" \
            "\`gh release create\` passes \`--generate-notes\` and nothing else, and generated notes are a list of merged pull requests: the release would state no \`release.digest\`" \
            "$(release_notes_judge "$scratch/release/generated-only.yml")"
    fi

    same "  and a workflow that creates no release at all is refused" \
        "no \`gh release create\` line, so this workflow makes no release to state a digest in" \
        "$(release_notes_judge "$scratch/release/no-upload.yml")"
    fi
else
    fail "  the judges are provoked in the shapes they refuse" \
        "the arms did not run: no \`.github/workflows/release.yml\` to mutate"
fi

echo
echo "the taxonomy artifact, and the tag namespace of its own"

# The third file this script reads other than the page, for the reason group 7
# reads a second file: `.github/workflows/release-taxonomy.yml` runs on a
# `push` of a `taxonomy/headwater-standard/v*` tag, and that tag is not pushed
# by a pull request either, so this file sits as unexercised as `release.yml`
# did until an engine tag was cut. #757 found the gap this closes; #760 named
# this file as the mechanism. It has to trigger on its own tag namespace and
# never on the engine's, or a taxonomy release and an engine release could
# each start the other's workflow on the same push.

tax_wf="$root/.github/workflows/release-taxonomy.yml"
tax_version=$(awk '/^version:/{print $2}' "$root/taxonomy-source/headwater-standard/package.yml" 2>/dev/null)
tax_tag="taxonomy/headwater-standard/v${tax_version:-0.0.0}"

# 8a. The population.
if [ -f "$tax_wf" ]; then
    pass "a taxonomy release workflow exists (.github/workflows/release-taxonomy.yml)"
else
    fail "a taxonomy release workflow exists (.github/workflows/release-taxonomy.yml)" \
        "no such file, so the cases below have nothing to check"
fi

# 8b-8i. The real page against the real workflow, and the tag namespaces
# against each other.
if [ -f "$tax_wf" ]; then
    same "the tutorial names the same artifact this workflow builds" ok \
        "$(taxonomy_asset_judge "$vendor_tutorial" "$tax_wf")"
    sed 's/headwater-standard-\([0-9][0-9.]*\)\.zip/headwater-standard-v\1.zip/g' "$vendor_tutorial" >"$scratch/release/other-zip.md"
    same "  a tutorial that names another file is refused" \
        "the page names $(taxonomy_asset_name_of "$scratch/release/other-zip.md") and the workflow builds $(taxonomy_asset_name_of "$tax_wf")" \
        "$(taxonomy_asset_judge "$scratch/release/other-zip.md" "$tax_wf")"
    same "  and so is a page that names no artifact" \
        "the workflow builds an artifact and the page names none" \
        "$(taxonomy_asset_judge "$scratch/vendor-arms/empty.md" "$tax_wf")"
    same "  a tag of the taxonomy package's own version starts this workflow" ok \
        "$(release_trigger_judge "$tax_wf" "$tax_tag")"
    same "  and the job that uploads may write to the release" ok \
        "$(release_write_judge "$tax_wf")"
    same "  and a tag already cut can be given an artifact by hand" ok \
        "$(release_dispatch_judge "$tax_wf")"
    same "  and no step reads a command through an unguarded pipe" "" \
        "$(release_pipe_steps "$tax_wf" offenders | tr '\n' '|')"
    more_than "  over the steps whose pipe is guarded" 0 \
        "$(release_pipe_steps "$tax_wf" guarded | grep -c .)"

    if [ -n "$tag" ]; then
        engine_collision=$(release_trigger_judge "$tax_wf" "$tag")
        if [ "$engine_collision" = ok ]; then
            fail "  and the engine's own tag ($tag) does not also start it" \
                "the taxonomy workflow's trigger pattern also matches $tag"
        else
            pass "  and the engine's own tag ($tag) does not also start it"
        fi

        taxonomy_collision=$(release_trigger_judge "$release_wf" "$tax_tag")
        if [ "$taxonomy_collision" = ok ]; then
            fail "  and the taxonomy's own tag ($tax_tag) does not also start the engine release" \
                "release.yml's trigger pattern also matches $tax_tag"
        else
            pass "  and the taxonomy's own tag ($tax_tag) does not also start the engine release"
        fi
    else
        fail "  the two tag namespaces are checked against each other" \
            "no engine tag to check against: the fence pins none"
    fi

    # The notes text itself (#2788). The step typed "with headwater v0.2.1 or
    # later" while the package it published stated `>=0.19.0 <2`, and no case
    # read the text. So this runs the step, as Actions does with `bash -e`, over
    # a planted manifest whose range no real package states: a typed copy of the
    # range of today would pass a case that read the real manifest alone. `gh`
    # is a stub, first on `PATH`, that records what `release create` was passed.
    tax_step="Attach the archive to the release, with the digest in its notes"
    tax_notes="$scratch/release/tax-notes"
    mkdir -p "$tax_notes/bin" "$tax_notes/planted" "$tax_notes/single" "$tax_notes/real" "$tax_notes/none" "$tax_notes/nested"
    workflow_step_run "$tax_wf" "$tax_step" >"$tax_notes/step.sh"
    cat >"$tax_notes/bin/gh" <<'STUB'
#!/bin/sh
case "$1 $2" in
    "release view") exit 1 ;;
    "release create")
        echo create >>"$GH_STUB_OUT.calls"
        while [ $# -gt 0 ]; do
            [ "$1" = --notes ] && printf '%s\n' "$2" >"$GH_STUB_OUT"
            shift
        done ;;
    *) exit 9 ;;
esac
STUB
    chmod +x "$tax_notes/bin/gh"
    tax_digest=sha256:00112233445566778899aabbccddeeff00112233445566778899aabbccddeeff
    # tax_notes_run ARM VERSION — run the step over `ARM/package.yml`, leave the
    # notes in `ARM/notes`, and print the step's exit status.
    tax_notes_run() {
        PATH="$tax_notes/bin:$PATH" GH_STUB_OUT="$tax_notes/$1/notes" GH_TOKEN=stub \
            GITHUB_REPOSITORY=headwater-ai/headwater DIGEST="$tax_digest" VERSION="$2" \
            TAG="taxonomy/headwater-standard/v$2" STAGE="$tax_notes/$1" \
            asset="headwater-standard-$2.zip" \
            bash -e "$tax_notes/step.sh" >"$tax_notes/$1/log" 2>&1
        echo $?
    }
    # tax_notes_state FILE RANGE — `ok` when the notes state RANGE in full.
    tax_notes_state() {
        if [ -n "$2" ] && grep -qF -- "\`$2\`" "$1" 2>/dev/null; then echo ok
        else echo "the notes do not state the range \`$2\`"; fi
    }
    if [ -s "$tax_notes/step.sh" ]; then
        pass "  and the step that writes the taxonomy release notes can be read out by name"
        # shellcheck disable=SC2016 # the literal text of the workflow
        for tax_env in 'STAGE: ${{ steps.publish.outputs.stage }}' 'VERSION: ${{ needs.tag.outputs.version }}'; do
            same "  and that step is passed ${tax_env%%:*}, which its text reads" 1 \
                "$(awk -v want="$tax_step" '
                    index($0, "- name: ") { instep = index($0, "- name: " want) }
                    instep && /^[ \t]*run: \|/ { exit }
                    instep
                ' "$tax_wf" | grep -cF -- "          $tax_env")"
        done

        printf '%s\n' 'name: headwater/standard' 'version: 5.99.0' \
            '# requires_engine: ">=1.2.3 <4" is a comment, and not the key.' \
            'requires_engine: ">=7.8.9 <11" # a comment after "the value"' \
            >"$tax_notes/planted/package.yml"
        same "  and it exits 0 over a planted manifest" 0 "$(tax_notes_run planted 5.99.0)"
        same "  and the notes state the whole \`requires_engine\` range of that manifest" ok \
            "$(tax_notes_state "$tax_notes/planted/notes" '>=7.8.9 <11')"
        same "  and the notes name the package and the version that the range is for" 1 \
            "$(grep -cF "\`headwater/standard\` 5.99.0 " "$tax_notes/planted/notes" 2>/dev/null)"
        same "  and with that range and the package version taken out, no version is left in the notes" "" \
            "$(sed -e 's/>=7\.8\.9 <11//g' -e 's/5\.99\.0//g' "$tax_notes/planted/notes" 2>&1 \
                | grep -oE 'v?[0-9]+\.[0-9]+(\.[0-9]+)?|headwater v[0-9]+|or (later|newer)' | tr '\n' '|')"
        same "  and the notes open with the \`release.digest\` that \`publish\` printed" \
            "release.digest: $tax_digest" "$(head -1 "$tax_notes/planted/notes" 2>/dev/null)"
        same "  and each \`--expect\` in the notes is that digest" \
            "--expect $tax_digest|--expect $tax_digest|" \
            "$(grep -oE -- '--expect [^ `]*' "$tax_notes/planted/notes" 2>/dev/null | tr '\n' '|')"
        same "  and the first command vendors the archive of that tag, by its whole address" 1 \
            "$(grep -cF "\`headwater taxonomy vendor https://github.com/headwater-ai/headwater/releases/download/taxonomy/headwater-standard/v5.99.0/headwater-standard-5.99.0.zip --expect " "$tax_notes/planted/notes" 2>/dev/null)"
        same "  and the notes say that the range binds both commands" 1 \
            "$(grep -cF "Both commands below need such an engine." "$tax_notes/planted/notes" 2>/dev/null)"

        printf '%s\n' 'version: 5.99.0' "requires_engine: '>=7.8.9 <11'" >"$tax_notes/single/package.yml"
        tax_notes_run single 5.99.0 >/dev/null
        same "  and a range in single quotes is read in the same way" ok \
            "$(tax_notes_state "$tax_notes/single/notes" '>=7.8.9 <11')"

        cp "$root/taxonomy-source/headwater-standard/package.yml" "$tax_notes/real/package.yml"
        tax_range=$(grep '^requires_engine:' "$tax_notes/real/package.yml" | cut -d'"' -f2)
        same "  and it exits 0 over the manifest of this checkout" 0 "$(tax_notes_run real "$tax_version")"
        same "  and the notes state the range of that manifest, ${tax_range:-which states none}" ok \
            "$(tax_notes_state "$tax_notes/real/notes" "$tax_range")"

        # The refusal. A release is immutable, so it comes before the create.
        grep -v '^requires_engine:' "$tax_notes/planted/package.yml" >"$tax_notes/none/package.yml"
        same "  and a manifest with no \`requires_engine\` stops the release" 1 "$(tax_notes_run none 5.99.0)"
        same "  and the log says which key is absent" 1 \
            "$(grep -c '^::error::.*requires_engine' "$tax_notes/none/log")"
        if [ -e "$tax_notes/none/notes.calls" ]; then
            fail "  and no release is created for it" "the step called \`gh release create\` with no range to state"
        else
            pass "  and no release is created for it"
        fi

        # The key is the top-level one. A `requires_engine` under another key
        # is not the range of this package, so the step refuses as above.
        printf '%s\n' 'version: 5.99.0' 'extends:' '  requires_engine: ">=7.8.9 <11"' \
            >"$tax_notes/nested/package.yml"
        same "  and a \`requires_engine\` under another key alone stops the release" 1 "$(tax_notes_run nested 5.99.0)"
        same "  and no release is created for that one" absent \
            "$([ -e "$tax_notes/nested/notes.calls" ] && echo created || echo absent)"
    else
        fail "  and the step that writes the taxonomy release notes can be read out by name" \
            "no step \`$tax_step\` with a \`run: |\` block in release-taxonomy.yml, so nothing reads the notes"
    fi
else
    fail "  the judges above are provoked" \
        "the arms did not run: no \`.github/workflows/release-taxonomy.yml\` to check"
fi

# 8j-8n. The version a newcomer is sent to fetch is the newest one published,
# or the one before it.
#
# Group 6 holds that the digest the tutorial passes to `--expect` belongs to
# the release its command fetches. This extends it by
# one clause: AND THAT TREE IS THE NEWEST TAG'S. #1341 found the tutorial, its
# rendered site page, the README, the demo tape and the tutorial's driver all on
# `v4.9.1` after `v4.12.0` was cut, and every case above stayed green, because
# each one compares a page with a tag the page itself names. None of them asks
# the clone which tag is newest.
#
# The newest version is read out of this clone's tags, never out of a literal
# here and never out of `package.yml`, which moves on a branch before its tag is
# cut. The tag list is written to a file first and read second, so a `git`
# failure cannot be hidden behind a filter's exit status. An empty tag list is
# red, as `tag_object_present` rules for one tag: a clone with no tags cannot
# say which version is newest, and passing there is a check that could not run
# reading as one that passed. The `headwater` CI job checks out with
# `fetch-tags: true`.
#
# `0.0.0` is exempt by name. It is the version `headwater init` writes before a
# pin, and step 4 of the tutorial names it as the line to change. No tag carries
# it, so it can never be the stale half of a comparison.
#
# The four files name ONE version, and that version is the newest release tag
# or the one before it (#2431), as group 13b rules for the engine tag. One
# behind is the window between taxonomy step 3 of
# `docs/process/how-to/cut-a-release.md`, which pushes the tag, and step 5,
# which moves the pins in a second pull request. Until #2431 this group
# compared with the newest tag alone, so every branch was red from the push of
# the tag until step 5 merged: 7 of 485 cases failed on `main` at 6b956f829
# after v5.11.0 was tagged. Two behind is the failure #1341 found. The residue
# is stated rather than hidden: a taxonomy release that skips step 5 goes red
# only when the NEXT taxonomy tag is pushed.
standard_pin_files=".claude/tutorial/drive.py
.github/assets/headwater-demo.tape
docs/tutorials/your-first-governed-corpus.md
site/tutorial/index.html"

# `.claude/tutorial/drive.py` reads the version off the page it drives, so it
# names none of its own. It is held by the stale-version rule alone, and the
# names-no-version floor in `standard_pin_judge` skips it by this name.
standard_pin_unversioned=.claude/tutorial/drive.py

# standard_release_versions ROOT — the version of each release tag
# `taxonomy/headwater-standard/v<major>.<minor>.<patch>` in the clone at ROOT,
# newest first by version, one per line. A pre-release such as `v4.13.0-rc.1`
# is not a release, and it sorts above the release it precedes, so the filter
# comes before the pick.
standard_release_versions() {
    git -C "$1" tag -l 'taxonomy/headwater-standard/v*' --sort=-v:refname \
        >"$scratch/standard-tags.txt" 2>/dev/null
    sed -n '/^taxonomy\/headwater-standard\/v[0-9][0-9]*\.[0-9][0-9]*\.[0-9][0-9]*$/s|^taxonomy/headwater-standard/v||p' \
        "$scratch/standard-tags.txt"
}

# newest_standard_version ROOT — the version of the newest release tag in the
# clone at ROOT, or nothing.
newest_standard_version() {
    standard_release_versions "$1" | sed -n 1p
}

# standard_pinned_version FILE — the first `headwater/standard` version FILE
# names, in any of the three shapes `standard_pin_judge` reads, or nothing.
# The `0.0.0` that `headwater init` writes is a placeholder and is skipped.
standard_pinned_version() {
    grep -oE 'headwater-standard/v[0-9]+(\.[0-9]+)*|headwater-standard-[0-9]+(\.[0-9]+)*\.zip|headwater/standard v?[0-9]+(\.[0-9]+)*' "$1" 2>/dev/null |
        sed -E 's#^headwater-standard/v##; s#^headwater-standard-##; s#\.zip$##; s#^headwater/standard v?##' |
        grep -v '^0\.0\.0$' | sed -n 1p
}

# standard_pinned_of ROOT — the version the tutorial of the corpus at ROOT
# pins. The tutorial is the page the other three files follow.
standard_pinned_of() {
    standard_pinned_version "$1/docs/tutorials/your-first-governed-corpus.md"
}

# standard_window_judge PIN ROOT — `ok` when PIN is the newest release tag of
# the package in the clone at ROOT or the one before it, or one line saying how
# far behind it is. It is `engine_pin_judge` of group 13b for the taxonomy tag.
standard_window_judge() {
    swj_newest=$(standard_release_versions "$2" | sed -n 1p)
    swj_before=$(standard_release_versions "$2" | sed -n 2p)
    if [ -z "$swj_newest" ]; then
        echo "no \`taxonomy/headwater-standard/v*\` tag in this clone, so nothing says which version is newest. Fetch the tags, or set \`fetch-tags: true\` on the checkout"
    elif [ -z "$1" ]; then
        echo "the pages pin no headwater/standard version"
    elif [ "$1" = "$swj_newest" ] || [ "$1" = "$swj_before" ]; then
        echo ok
    else
        echo "the pages pin headwater/standard v$1, and the newest release is v$swj_newest with v${swj_before:-nothing} before it; taxonomy step 5 of docs/process/how-to/cut-a-release.md was skipped"
    fi
}

# standard_pin_judge PIN FILE... — `ok`, or one line per mention of a
# `headwater-standard/v<x>`, a `headwater-standard-<x>.zip` or a
# `headwater/standard <x>` or `headwater/standard v<x>` whose version is not
# PIN, and one line per file that names no version at all. Every match on
# a line is read, not the first alone, because a vendor URL carries the tag
# path and the zip name on one line and either can be the stale half. A file
# whose path ends in `/$standard_pin_unversioned` is exempt from the floor.
# The `0.0.0` that `headwater init` writes is the placeholder for a version,
# so it is never stale and never counts as naming one (#1406).
standard_pin_judge() {
    spj_pin=$1
    shift
    if [ -z "$spj_pin" ]; then
        echo "the tutorial names no headwater/standard version, so the pages have no pin to agree on"
        return 0
    fi
    awk -v want="$spj_pin" -v unversioned="/$standard_pin_unversioned" '
        {
            s = $0
            while (match(s, /headwater-standard\/v[0-9]+(\.[0-9]+)*|headwater-standard-[0-9]+(\.[0-9]+)*\.zip|headwater\/standard v?[0-9]+(\.[0-9]+)*/)) {
                m = substr(s, RSTART, RLENGTH)
                s = substr(s, RSTART + RLENGTH)
                v = m
                sub(/^headwater-standard\/v|^headwater-standard-|^headwater\/standard v?/, "", v)
                sub(/\.zip$/, "", v)
                if (v == "0.0.0") continue
                if (v != want) print FILENAME ":" FNR ": " m
                named[FILENAME] = 1
            }
        }
        # An empty file yields no record, so the floor walks ARGV rather
        # than the files a record came from.
        END {
            for (i = 1; i < ARGC; i++) {
                f = ARGV[i]
                if (f in named) continue
                if (substr(f, length(f) - length(unversioned) + 1) == unversioned) continue
                print f ": names no headwater/standard version"
            }
        }
    ' "$@" >"$scratch/standard-pin.out" 2>"$scratch/standard-pin.err"
    spj_status=$?
    # A file awk cannot open is a judge that read nothing, and an empty output
    # from it would read as `ok`. So a non-zero exit is the finding.
    if [ "$spj_status" -ne 0 ]; then
        echo "awk exited $spj_status reading the files, so the judge could not read them: $(head -n 1 "$scratch/standard-pin.err")"
        return 0
    fi
    if [ -s "$scratch/standard-pin.out" ]; then
        sed "s|^$root/||" "$scratch/standard-pin.out"
    else
        echo ok
    fi
}

standard_newest=$(newest_standard_version "$root")
standard_pinned=$(standard_pinned_of "$root")
standard_paths=
standard_present=0
for f in $standard_pin_files; do
    standard_paths="$standard_paths $root/$f"
    if [ -f "$root/$f" ]; then
        standard_present=$((standard_present + 1))
    fi
done

# The four files are the population, and each one is on disk. awk skips a file
# it cannot open and the judge below then reads three as `ok`, so a page that
# moved, or a name dropped from the list above, would pass without this count.
same "the four files that name a headwater/standard version are all on disk" 4 "$standard_present"

# 8j. The population: the clone carries a tag to compare with.
if [ -n "$standard_newest" ]; then
    pass "this clone carries a \`taxonomy/headwater-standard/v*\` tag (newest v$standard_newest)"
else
    fail "this clone carries a \`taxonomy/headwater-standard/v*\` tag" \
        "none, so the case below compares the pages with nothing"
fi

# 8k. THE DECISIVE CASE: the four files a newcomer follows, or that follow them,
#     name the version the tutorial pins and no other, and that version is the
#     newest release or the one before it.
# shellcheck disable=SC2086
same "the tutorial, its site page, the demo tape and the tutorial driver name one headwater/standard (v${standard_pinned:-none})" ok \
    "$(standard_pin_judge "$standard_pinned" $standard_paths | tr '\n' '|' | sed 's/|$//')"
same "  and that version is the newest release tag or the one before it" ok \
    "$(standard_window_judge "$standard_pinned" "$root")"

# 8k2. The demo tape names the version a second time, in the `sed` line that
#      writes it over the `0.0.0` placeholder, and the judge above reads none
#      of its three shapes there (PR #2697). That version is the version of
#      the zip the tape's own `vendor` line fetches.
demo_tape="$root/.github/assets/headwater-demo.tape"
tape_vendor_version_of() {
    sed -n 's|.*taxonomy vendor [^ ]*/headwater-standard-\([0-9][0-9.]*[0-9]\)\.zip.*|\1|p' "$1" | sort -u | tr '\n' ' ' | sed 's/ $//'
}
tape_sed_version_of() {
    sed -n 's|.*version: 0\.0\.0/  version: \([0-9][0-9.]*[0-9]\)/.*|\1|p' "$1" | sort -u | tr '\n' ' ' | sed 's/ $//'
}
tape_vendor_version=$(tape_vendor_version_of "$demo_tape")
if [ -n "$tape_vendor_version" ]; then
    same "the version the demo tape writes over the placeholder is the version its vendor line fetches (v$tape_vendor_version)" \
        "$tape_vendor_version" "$(tape_sed_version_of "$demo_tape")"
else
    fail "the version the demo tape writes over the placeholder is the version its vendor line fetches" \
        "the tape has no \`taxonomy vendor\` line that names a zip, so the case compares with nothing"
fi
mkdir -p "$scratch/standard"
sed 's|\(version: 0\.0\.0/  version: \)[0-9][0-9.]*[0-9]/|\14.9.1/|' "$demo_tape" >"$scratch/standard/old.tape"
if cmp -s "$demo_tape" "$scratch/standard/old.tape"; then
    fail "  a tape whose sed line writes 4.9.1 is refused" "the planted edit changed nothing, so this case measured nothing"
else
    same "  a tape whose sed line writes 4.9.1 is refused" 4.9.1 "$(tape_sed_version_of "$scratch/standard/old.tape")"
fi

# 8l. Provoked: a scratch copy of the tutorial moved back to 4.9.1 fails, and
#     names the lines. The copy is the real page, so a judge that stopped
#     reading the page's own shapes goes green here.
mkdir -p "$scratch/standard"
tutorial_page="$root/docs/tutorials/your-first-governed-corpus.md"
if [ -n "$standard_pinned" ] && [ "$standard_pinned" != 4.9.1 ]; then
    sed "s/$(printf '%s' "$standard_pinned" | sed 's/\./\\./g')/4.9.1/g" "$tutorial_page" >"$scratch/standard/old.md"
    got=$(standard_pin_judge "$standard_pinned" "$scratch/standard/old.md" | grep -c 'standard[/ -]v\{0,1\}4\.9\.1')
    more_than "  a copy of the tutorial that names 4.9.1 fails, line by line" 0 "$got"
else
    fail "  a copy of the tutorial that names 4.9.1 fails, line by line" \
        "no newest tag other than 4.9.1 to provoke the judge with"
fi

# 8m. Provoked, one shape at a time: each of the three forms the judge reads is
#     read on its own, so dropping one alternative from the pattern goes red.
printf '%s\n' 'fetch taxonomy/headwater-standard/v4.9.1 by hand' >"$scratch/standard/tag.md"
printf '%s\n' 'unpack headwater-standard-4.9.1.zip by hand' >"$scratch/standard/zip.md"
printf '%s\n' 'L1 reached, against headwater/standard 4.9.1' >"$scratch/standard/prose.md"
printf '%s\n' 'this takes headwater/standard 0.0.0, and the package here is X' >"$scratch/standard/init.md"
same "  a tag path naming another version fails" \
    "$scratch/standard/tag.md:1: headwater-standard/v4.9.1" \
    "$(standard_pin_judge 99.0.0 "$scratch/standard/tag.md")"
same "  a zip name naming another version fails" \
    "$scratch/standard/zip.md:1: headwater-standard-4.9.1.zip" \
    "$(standard_pin_judge 99.0.0 "$scratch/standard/zip.md")"
same "  a \`headwater/standard <version>\` in prose naming another version fails" \
    "$scratch/standard/prose.md:1: headwater/standard 4.9.1" \
    "$(standard_pin_judge 99.0.0 "$scratch/standard/prose.md")"
# The 0.0.0 that init writes is not stale, so beside the newest version it
# passes. It is not a version either: it is the placeholder for one, so a file
# whose only version is 0.0.0 names none and fails the floor (#1406).
printf '%s\n' 'this takes headwater/standard 0.0.0, and the package here is headwater/standard 99.0.0' >"$scratch/standard/init-and-pin.md"
same "  and the unpinned 0.0.0 that init writes passes beside the newest version" ok \
    "$(standard_pin_judge 99.0.0 "$scratch/standard/init-and-pin.md")"
same "  but a file whose only version is the 0.0.0 placeholder names none" \
    "$scratch/standard/init.md: names no headwater/standard version" \
    "$(standard_pin_judge 99.0.0 "$scratch/standard/init.md")"
# The placeholder is exactly 0.0.0. Another version under 1 is a real
# version, and a stale one, so a skip widened to `0.` would hide it.
printf '%s\n' 'this takes headwater/standard 0.9.0, and the package here is headwater/standard 99.0.0' >"$scratch/standard/zero-nine.md"
same "  and a stale 0.9.0 beside the newest version is still reported" \
    "$scratch/standard/zero-nine.md:1: headwater/standard 0.9.0" \
    "$(standard_pin_judge 99.0.0 "$scratch/standard/zero-nine.md")"

# 8m, continued. The shape the files actually use puts the tag path and
# the zip name on ONE line, so a judge that read only the first match on a
# line passed a current tag path beside a stale zip name. 8l counts lines and
# the cases above put one shape on each, so neither could see it. A `v` before
# the version in prose is read as well.
printf '%s\n' 'https://example.invalid/download/taxonomy/headwater-standard/v99.0.0/headwater-standard-4.9.1.zip' >"$scratch/standard/mixed.md"
printf '%s\n' 'L1 reached, against headwater/standard v4.9.1' >"$scratch/standard/vprose.md"
same "  a current tag path beside a stale zip name on one line fails on the zip" \
    "$scratch/standard/mixed.md:1: headwater-standard-4.9.1.zip" \
    "$(standard_pin_judge 99.0.0 "$scratch/standard/mixed.md")"
same "  a \`headwater/standard v<version>\` in prose naming another version fails" \
    "$scratch/standard/vprose.md:1: headwater/standard v4.9.1" \
    "$(standard_pin_judge 99.0.0 "$scratch/standard/vprose.md")"

# 8m, continued. The judge reads EVERY file it is handed. 8k hands it four, and
# a judge that read only the first, or that was handed one path that does not
# exist, reported `ok` over pages it never opened. So: three files with the
# stale one last, and three files with a missing one among them.
printf '%s\n' 'against headwater/standard 99.0.0' >"$scratch/standard/clean1.md"
printf '%s\n' 'taxonomy/headwater-standard/v99.0.0' >"$scratch/standard/clean2.md"
same "  of several files, a stale version in the last one fails" \
    "$scratch/standard/prose.md:1: headwater/standard 4.9.1" \
    "$(standard_pin_judge 99.0.0 "$scratch/standard/clean1.md" "$scratch/standard/clean2.md" "$scratch/standard/prose.md")"
got=$(standard_pin_judge 99.0.0 "$scratch/standard/clean1.md" "$scratch/standard/absent.md" "$scratch/standard/clean2.md")
case $got in
    "awk exited "*)
        pass "  a file the judge cannot open fails, and is not read as ok" ;;
    *)
        fail "  a file the judge cannot open fails, and is not read as ok" "got \`$got\`" ;;
esac

# 8m, continued. A file that names NO version is not a file that names the
# newest one. The stale rule reads matches, so an empty tape, or one cut off
# before its vendor line, gave it nothing to object to and read as `ok`, and
# the count above holds only that the file exists (#1385). So each file the
# judge is handed must name at least one version, unless it is named in
# `standard_pin_unversioned`.
: >"$scratch/standard/empty.tape"
sed -n '1,20p' "$root/.github/assets/headwater-demo.tape" >"$scratch/standard/truncated.tape"
same "  an empty file fails, and names the file" \
    "$scratch/standard/empty.tape: names no headwater/standard version" \
    "$(standard_pin_judge 99.0.0 "$scratch/standard/empty.tape")"
same "  a tape cut off before its vendor line fails, and names the file" \
    "$scratch/standard/truncated.tape: names no headwater/standard version" \
    "$(standard_pin_judge 99.0.0 "$scratch/standard/clean1.md" "$scratch/standard/truncated.tape")"

# 8m, continued. The exemption is one path and no wider. A driver at exactly
# `.claude/tutorial/drive.py` that names no version passes. A sibling beside
# it, and the tutorial's site page, fail when they name none, so an exemption
# widened to a directory or to any path that holds `/tutorial` goes red here.
mkdir -p "$scratch/standard/x/.claude/tutorial" "$scratch/standard/x/site/tutorial"
: >"$scratch/standard/x/.claude/tutorial/drive.py"
: >"$scratch/standard/x/.claude/tutorial/other.py"
: >"$scratch/standard/x/site/tutorial/index.html"
same "  the tutorial driver, which reads the version off the page, is exempt from the floor" ok \
    "$(standard_pin_judge 99.0.0 "$scratch/standard/x/.claude/tutorial/drive.py")"
same "  and the exemption is that one path: a sibling and the site page still fail" \
    "$scratch/standard/x/.claude/tutorial/other.py: names no headwater/standard version|$scratch/standard/x/site/tutorial/index.html: names no headwater/standard version" \
    "$(standard_pin_judge 99.0.0 "$scratch/standard/x/.claude/tutorial/other.py" "$scratch/standard/x/site/tutorial/index.html" | tr '\n' '|' | sed 's/|$//')"
# The exemption is the whole path suffix, not the file name: a `drive.py` that
# is not under `.claude/tutorial/` fails the floor, so an exemption narrowed
# to `/drive.py` goes red here.
mkdir -p "$scratch/standard/y"
: >"$scratch/standard/y/drive.py"
same "  and a \`drive.py\` at another path still fails" \
    "$scratch/standard/y/drive.py: names no headwater/standard version" \
    "$(standard_pin_judge 99.0.0 "$scratch/standard/y/drive.py")"

# 8o. The newest tag is the newest by VERSION. These four tags are chosen so
#     that each wrong reading picks a different one: git's default order is
#     lexical and ascending, and it lists v4.10.0 first; lexical descending
#     lists v4.9.1 first; version ascending lists v4.2.0 first. Only a
#     descending version sort names v4.12.0. The real clone's tags cannot
#     hold this, because today lexical order happens to list v4.12.0 first.
order="$scratch/standard/order"
git init -q "$order" >/dev/null 2>&1
git -C "$order" -c user.name=fixture -c user.email=fixture@example.invalid \
    -c commit.gpgsign=false commit -q --allow-empty -m seed >/dev/null 2>&1
for v in 4.2.0 4.9.1 4.10.0 4.12.0; do
    git -C "$order" tag "taxonomy/headwater-standard/v$v" >/dev/null 2>&1
done
same "  the newest tag is read by version, not by name" 4.12.0 \
    "$(newest_standard_version "$order")"

# 8o, continued. The newest tag is the newest RELEASE. A pre-release tag sorts
#     above the release it precedes, so `v4.13.0-rc.1` read as newest would
#     send every page to a version no newcomer can install and turn this gate
#     red on the day the candidate is pushed (#1385). Only a tag whose version
#     is three dotted numbers and nothing else is read.
git -C "$order" tag "taxonomy/headwater-standard/v4.13.0-rc.1" >/dev/null 2>&1
same "  a pre-release tag newer than the release is not the newest" 4.12.0 \
    "$(newest_standard_version "$order")"

# 8o, continued. A release version is exactly THREE dotted numbers. A tag with
#     two, or with four, sorts above v4.12.0 and is not a release version, so
#     a filter that took any run of digits and dots would pick one of them.
git -C "$order" tag "taxonomy/headwater-standard/v4.14" >/dev/null 2>&1
git -C "$order" tag "taxonomy/headwater-standard/v4.13.0.1" >/dev/null 2>&1
same "  a tag of two or four dotted numbers is not the newest release" 4.12.0 \
    "$(newest_standard_version "$order")"

# 8n. Provoked: a clone with no tags is red, never green. It is cloned from
#     this one with `--no-tags`, so it has every commit and nothing to say
#     which version is newest.
git clone -q --no-tags --no-checkout "$root" "$scratch/standard/notags" >/dev/null 2>&1
got=$(standard_window_judge "$standard_pinned" "$scratch/standard/notags")
case $got in
    "no \`taxonomy/headwater-standard/v*\` tag in this clone"*)
        pass "  a clone with no tags fails, and says to fetch them" ;;
    *)
        fail "  a clone with no tags fails, and says to fetch them" "got \`$got\`" ;;
esac

# 8p-8r. The digest a newcomer is told to pin is the newest release's digest.
#
# 8j-8o hold the version a page names, and a version is only half of a pin: a
# reader copies the digest beside it into `--expect`. #1444 put the v4.12.0
# digest in place of the v4.13.0 digest in each of four files, left the version
# alone, and the whole suite stayed green for three of them. The fourth was
# `README.md`, which named the version and the digest until #2620. It names
# neither now, and `release_history_judge` of group 16 refuses both anywhere on
# that page.
#
# The population is every `sha256:<hex>` in the three files below. On the day
# this was written the only such value in them was the standard's digest, so
# every digest and the digest beside the version are the same set. A page that
# comes to quote a second, unrelated digest is red here, and the remedy is to
# scope this judge to the lines that name the standard, and say so in this
# comment. `.claude/tutorial/drive.py` reads the page it drives and names no
# digest, so it is not in the population.
#
# The digest compared against is `page_digest`: the one in the release record
# that the pinned tag committed, read from git, and never a literal here. The
# pages follow the tag they pin, the newest or the one before it (8k), and the
# vendored record is that tag's record only until a branch republishes the
# package. A branch that does so vendors a
# release nobody has tagged yet, and its pages still name the tagged one (#1492).
# 8p holds that the vendored `release.version` is not older than the newest
# version 8j read, so a branch that vendored an older release is red.
standard_digest_files=".github/assets/headwater-demo.tape
docs/tutorials/your-first-governed-corpus.md
site/tutorial/index.html"

# standard_digest_judge WANT FILE... — `ok`, or one line per `sha256:<hex>` in
# FILE that is not WANT, and one line per file that names no digest at all.
# Every match on a line is read, so the right digest beside a stale one is no
# cover for it. The hex run is read to its end, so a digest cut short, or one
# with a character added, is not WANT and is reported. An empty WANT is red:
# a judge handed nothing to compare with would otherwise report every digest
# it found and no reason why.
standard_digest_judge() {
    sdj_want=$1
    shift
    if [ -z "$sdj_want" ]; then
        echo "the vendored release record states no top-level \`release.digest\`, so the pages have nothing to be compared with"
        return 0
    fi
    awk -v want="$sdj_want" '
        {
            s = $0
            while (match(s, /sha256:[0-9A-Fa-f]+/)) {
                m = substr(s, RSTART, RLENGTH)
                s = substr(s, RSTART + RLENGTH)
                if (m != want) print FILENAME ":" FNR ": " m
                named[FILENAME] = 1
            }
        }
        # An empty file yields no record, so the floor walks ARGV rather
        # than the files a record came from.
        END {
            for (i = 1; i < ARGC; i++) {
                if (!(ARGV[i] in named)) print ARGV[i] ": names no sha256 digest"
            }
        }
    ' "$@" >"$scratch/standard-digest.out" 2>"$scratch/standard-digest.err"
    sdj_status=$?
    # A file awk cannot open is a judge that read nothing, and an empty output
    # from it would read as `ok`. So a non-zero exit is the finding.
    if [ "$sdj_status" -ne 0 ]; then
        echo "awk exited $sdj_status reading the files, so the judge could not read them: $(head -n 1 "$scratch/standard-digest.err")"
        return 0
    fi
    if [ -s "$scratch/standard-digest.out" ]; then
        sed "s|^$root/||" "$scratch/standard-digest.out"
    else
        echo ok
    fi
}

# release_version_of RECORD — the `release.version` of a release record, read
# with the same anchor as `release_digest_of`.
release_version_of() {
    awk '
        /^release:/ { block = 1; next }
        /^[^ \t#]/ { block = 0 }
        block && /^  version:/ { print $2; exit }
    ' "$1"
}

# standard_record_judge NEWEST RECORD — `ok` when the release record at RECORD
# is the newest release's or a later one, or a sentence naming both versions.
# It takes the record and not a version, so the arms below go through the same
# read as the real case, and a read that returned the newest tag in place of
# the record's own version goes red there (#1444, round 1 verify).
#
# A later record is the state between a pull request that republishes the
# package and the owner's tag of that release: the branch vendors the release
# it builds, and the tag is cut only after it merges. Until #1492 this judge
# refused that state, so no release of the package could pass it. The pages
# follow the newest TAG, so 8q reads their digest from the tag's own record
# and not from the vendored one.
standard_record_judge() {
    srj_version=$(release_version_of "$2")
    if [ -z "$srj_version" ]; then
        echo "the vendored release record states no \`release.version\`, so nothing says which release its digest belongs to"
    elif [ -z "$1" ]; then
        echo "no \`taxonomy/headwater-standard/v*\` tag in this clone, so nothing says which release is newest"
    elif [ "$1" != "$srj_version" ] &&
        [ "$(printf '%s\n%s\n' "$1" "$srj_version" | sort -t. -k1,1n -k2,2n -k3,3n | tail -n 1)" = "$1" ]; then
        echo "the vendored release record is v$srj_version and the newest tag is v$1, so the vendored package is older than the release a newcomer is sent to"
    else
        echo ok
    fi
}

# tag_record_of VERSION [ROOT] — the release record as the tag of release
# VERSION committed it in the clone at ROOT (this one by default), read from
# git, or nothing.
tag_record_of() {
    git -C "${2:-$root}" show "taxonomy/headwater-standard/v$1:.headwater/packages/headwater-standard/release.yml" 2>/dev/null
}

# standard_page_digest ROOT — the digest the pages of the corpus at ROOT must
# carry: the one in the record that the PINNED tag committed, not the newest
# tag's (#2431). 8q reads it for this clone and 8s for a scratch one.
standard_page_digest() {
    tag_record_of "$(standard_pinned_of "$1")" "$1" | release_digest_of /dev/stdin
}

standard_record="$root/.headwater/packages/headwater-standard/release.yml"
standard_digest_paths=
standard_digest_present=0
for f in $standard_digest_files; do
    standard_digest_paths="$standard_digest_paths $root/$f"
    if [ -f "$root/$f" ]; then
        standard_digest_present=$((standard_digest_present + 1))
    fi
done
same "the three files that name the headwater/standard digest are all on disk" 3 "$standard_digest_present"

# 8p. The record the digest is read from is the newest release's record.
same "the vendored release record is the newest tag's release or a later one (v${standard_newest:-none})" ok \
    "$(standard_record_judge "$standard_newest" "$standard_record")"
# The arms are scratch copies of the real record with its `release.version`
# line rewritten or removed, so each is read by the same anchor as the real one.
mkdir -p "$scratch/record"
sed '/^  version:/s/.*/  version: 4.12.0/' "$standard_record" >"$scratch/record/behind.yml"
sed '/^  version:/d' "$standard_record" >"$scratch/record/unversioned.yml"
sed '/^  version:/s/.*/  version: 4.13.1/' "$standard_record" >"$scratch/record/ahead.yml"
sed '/^  version:/s/.*/  version: 4.10.0/' "$standard_record" >"$scratch/record/ten.yml"
same "  a record one release behind the newest tag fails, and names both" \
    "the vendored release record is v4.12.0 and the newest tag is v4.13.0, so the vendored package is older than the release a newcomer is sent to" \
    "$(standard_record_judge 4.13.0 "$scratch/record/behind.yml")"
same "  a record one release ahead of the newest tag passes, because the tag follows the merge" ok \
    "$(standard_record_judge 4.13.0 "$scratch/record/ahead.yml")"
sed '/^  version:/s/.*/  version: 4.9.1/' "$standard_record" >"$scratch/record/nine.yml"
same "  versions compare by number and not as text, so 4.9.1 is behind 4.10.0" \
    "the vendored release record is v4.9.1 and the newest tag is v4.10.0, so the vendored package is older than the release a newcomer is sent to" \
    "$(standard_record_judge 4.10.0 "$scratch/record/nine.yml")"
same "  and a record of 4.10.0 under a newest tag of 4.9.1 passes" ok \
    "$(standard_record_judge 4.9.1 "$scratch/record/ten.yml")"

# 8p, continued. The digest the pages carry is the PINNED tag's own digest,
# read from the record that tag committed: in the window of 8k the pages name
# the release before the newest, and the digest beside that version is its own
# (#2431). Where the vendored record is that release's, the two are one value.
page_digest=$(standard_page_digest "$root")
if [ -n "$page_digest" ]; then
    pass "  the pinned tag's own release record reads, and states a digest"
else
    fail "  the pinned tag's own release record reads, and states a digest" \
        "\`git show taxonomy/headwater-standard/v${standard_pinned:-none}:.headwater/packages/headwater-standard/release.yml\` gave no \`release.digest\`"
fi
if [ "$(release_version_of "$standard_record")" = "$standard_pinned" ]; then
    same "  and where the vendored record is that release, the two digests agree" \
        "$good_digest" "$page_digest"
fi
same "  a record with no version fails" \
    "the vendored release record states no \`release.version\`, so nothing says which release its digest belongs to" \
    "$(standard_record_judge 4.13.0 "$scratch/record/unversioned.yml")"

# 8q. THE DECISIVE CASE: the three files name the record's digest and no other.
# shellcheck disable=SC2086
same "the tutorial, its site page and the demo tape name the pinned headwater/standard release's digest" ok \
    "$(standard_digest_judge "$page_digest" $standard_digest_paths | tr '\n' '|' | sed 's/|$//')"

# 8q, continued. The setup steps of the engine are not a page, and they follow
#     a different clock. `first_run.rs` is compiled into the next engine
#     release, and a page shows the output of a published one. While one list
#     held both, a release could not name the new package: the page would have
#     to show output that no published engine prints, and the walk of the
#     tutorial is a required check. So v0.16.0 went out with `init` naming
#     5.11.0, on the day 5.12.0 was released. The constants are held on their
#     own instead: one version, the newest release tag or the one before it,
#     never older than the pages, with the digest that this version's own tag
#     committed.
#
# setup_pin_judge FILE ROOT PAGES — `ok`, or the first thing wrong with the
# constants in FILE against the clone at ROOT, whose pages pin version PAGES.
setup_pin_judge() {
    upj_pin=$(standard_pinned_version "$1")
    upj_out=$(standard_pin_judge "$upj_pin" "$1" | tr '\n' '|' | sed 's/|$//')
    if [ "$upj_out" != ok ]; then
        echo "$upj_out"
        return 0
    fi
    upj_out=$(standard_window_judge "$upj_pin" "$2")
    if [ "$upj_out" != ok ]; then
        echo "$upj_out"
        return 0
    fi
    if [ "$upj_pin" != "$3" ] &&
        [ "$(printf '%s\n%s\n' "$upj_pin" "$3" | sort -t. -k1,1n -k2,2n -k3,3n | tail -n 1)" = "$3" ]; then
        echo "the engine names headwater/standard v$upj_pin and the pages pin v$3, so \`headwater init\` sends a reader to an older release than the tutorial does"
        return 0
    fi
    standard_digest_judge "$(tag_record_of "$upj_pin" "$2" | release_digest_of /dev/stdin)" "$1" |
        tr '\n' '|' | sed 's/|$//'
}
setup_pins="$root/engine/crates/resolve/src/first_run.rs"
same "the setup steps of the engine name one released headwater/standard, not older than the pages, with its own digest" ok \
    "$(setup_pin_judge "$setup_pins" "$root" "$standard_pinned")"

# 8r. Provoked, one file at a time: a scratch copy of each real file with the
#     record's digest replaced by another well-formed digest, and the version
#     left alone, fails on every line that carried the digest. The copy keeps
#     the real file's name, so a judge that skipped a file by name goes red.
if [ -n "$page_digest" ] && [ "$page_digest" != "$bad_digest" ]; then
    for f in $standard_digest_files; do
        sd_copy="$scratch/digest/$f"
        mkdir -p "$(dirname "$sd_copy")"
        sed "s/$page_digest/$bad_digest/g" "$root/$f" >"$sd_copy"
        sd_want=$(grep -n -o -F "$page_digest" "$root/$f" | sed "s|^\([0-9]*\):.*|$sd_copy:\1: $bad_digest|")
        if [ -z "$sd_want" ]; then
            fail "  a copy of \`$f\` with a stale digest fails on each line" "the real file names no digest to replace"
            continue
        fi
        same "  a copy of \`$f\` with a stale digest and the same version fails on each line" \
            "$(printf '%s' "$sd_want" | tr '\n' '|')" \
            "$(standard_digest_judge "$page_digest" "$sd_copy" | tr '\n' '|' | sed 's/|$//')"
    done
else
    fail "  a copy of each file with a stale digest fails" \
        "the arms did not run: the newest tag's record gives digest \`${page_digest:-none}\`"
fi

# 8r, continued. The right digest beside
#     a stale one on one line is read to the end, not stopped at the first.
#     A file that names no digest is not a file that names the right one. And a
#     file the judge cannot open is not read as `ok`.
mkdir -p "$scratch/digest"
printf '%s\n' "--expect $page_digest, or $bad_digest" >"$scratch/digest/both.md"
: >"$scratch/digest/empty.tape"
same "  the right digest beside a stale one on one line fails on the stale one" \
    "$scratch/digest/both.md:1: $bad_digest" \
    "$(standard_digest_judge "$page_digest" "$scratch/digest/both.md")"
same "  a file that names no digest fails, and names the file" \
    "$scratch/digest/empty.tape: names no sha256 digest" \
    "$(standard_digest_judge "$page_digest" "$scratch/digest/empty.tape")"
printf '%s\n' "--expect ${page_digest%?}" >"$scratch/digest/short.md"
same "  a digest cut one character short fails" \
    "$scratch/digest/short.md:1: ${page_digest%?}" \
    "$(standard_digest_judge "$page_digest" "$scratch/digest/short.md")"
printf '%s\n' "--expect ${page_digest}f" >"$scratch/digest/long.md"
same "  a digest with a character added fails" \
    "$scratch/digest/long.md:1: ${page_digest}f" \
    "$(standard_digest_judge "$page_digest" "$scratch/digest/long.md")"
same "  a record with no digest fails, and is not a judge that compares with nothing" \
    "the vendored release record states no top-level \`release.digest\`, so the pages have nothing to be compared with" \
    "$(standard_digest_judge "" "$scratch/digest/both.md")"
got=$(standard_digest_judge "$page_digest" "$scratch/digest/both.md" "$scratch/digest/absent.md")
case $got in
    "awk exited "*)
        pass "  a file the digest judge cannot open fails, and is not read as ok" ;;
    *)
        fail "  a file the digest judge cannot open fails, and is not read as ok" "got \`$got\`" ;;
esac

# 8s. THE WINDOW (#2431). A clone with three package tags, v4.11.0, v4.12.0
#     and v4.13.0, each over a release record with its own digest. Pages that
#     pin v4.12.0, one release behind the newest, with v4.12.0's digest from
#     that tag's own record, pass all three judges. That is `main` between
#     taxonomy step 3, which pushes the tag, and step 5, which moves the pins:
#     before #2431 it was red on every branch, and 7 of 485 cases failed at
#     6b956f829 after v5.11.0 was tagged. Pages that pin v4.11.0, two behind,
#     fail and name taxonomy step 5, although v4.11.0 is a real tag: a judge
#     that accepted any tag goes red here.
window="$scratch/standard/window"
git init -q "$window" >/dev/null 2>&1
mkdir -p "$window/.headwater/packages/headwater-standard"
for v in 4.11.0 4.12.0 4.13.0; do
    printf 'release:\n  version: %s\n  digest: sha256:%064d\n' "$v" "$(printf '%s' "$v" | tr -d .)" \
        >"$window/.headwater/packages/headwater-standard/release.yml"
    git -C "$window" add -A >/dev/null 2>&1
    git -C "$window" -c user.name=fixture -c user.email=fixture@example.invalid \
        -c commit.gpgsign=false commit -q -m "release $v" >/dev/null 2>&1
    git -C "$window" tag "taxonomy/headwater-standard/v$v" >/dev/null 2>&1
done

# window_verdict PAGE — the three judges over PAGE against the clone above,
# with PAGE put in place as the clone's tutorial: the pin, the window, and the
# digest of the pinned tag's own record, read by the functions 8k and 8q use.
mkdir -p "$window/docs/tutorials"
window_verdict() {
    cp "$1" "$window/docs/tutorials/your-first-governed-corpus.md"
    wv_pin=$(standard_pinned_of "$window")
    wv_digest=$(standard_page_digest "$window")
    printf '%s|%s|%s' \
        "$(standard_pin_judge "$wv_pin" "$1" | tr '\n' ' ' | sed 's/ $//')" \
        "$(standard_window_judge "$wv_pin" "$window")" \
        "$(standard_digest_judge "$wv_digest" "$1" | tr '\n' ' ' | sed 's/ $//')"
}
for v in 4.11.0 4.12.0 4.13.0; do
    wv_d=$(tag_record_of "$v" "$window" | release_digest_of /dev/stdin)
    printf '%s\n' "fetch https://example.invalid/releases/download/taxonomy/headwater-standard/v$v/headwater-standard-$v.zip" \
        "headwater taxonomy vendor --expect $wv_d" \
        "L1 reached, against headwater/standard $v" >"$scratch/standard/window-$v.md"
done
same "  pages one release behind the newest tag, with that tag's own digest, pass" "ok|ok|ok" \
    "$(window_verdict "$scratch/standard/window-4.12.0.md")"
same "  pages on the newest tag, with its own digest, pass" "ok|ok|ok" \
    "$(window_verdict "$scratch/standard/window-4.13.0.md")"
same "  pages two releases behind fail, and name taxonomy step 5" \
    "ok|the pages pin headwater/standard v4.11.0, and the newest release is v4.13.0 with v4.12.0 before it; taxonomy step 5 of docs/process/how-to/cut-a-release.md was skipped|ok" \
    "$(window_verdict "$scratch/standard/window-4.11.0.md")"
# The setup steps of the engine, against the same clone. They may lead the
# pages, and they may not trail them, carry another release's digest, or fall
# two releases behind.
same "  setup steps on the newest tag, over pages one release behind, pass" ok \
    "$(setup_pin_judge "$scratch/standard/window-4.13.0.md" "$window" 4.12.0)"
same "  setup steps older than the pages fail, although both are in the window" \
    "the engine names headwater/standard v4.12.0 and the pages pin v4.13.0, so \`headwater init\` sends a reader to an older release than the tutorial does" \
    "$(setup_pin_judge "$scratch/standard/window-4.12.0.md" "$window" 4.13.0)"
same "  setup steps two releases behind fail, and name taxonomy step 5" \
    "$(standard_window_judge 4.11.0 "$window")" \
    "$(setup_pin_judge "$scratch/standard/window-4.11.0.md" "$window" 4.11.0)"
up_new=$(tag_record_of 4.13.0 "$window" | release_digest_of /dev/stdin)
up_old=$(tag_record_of 4.12.0 "$window" | release_digest_of /dev/stdin)
sed "s/$up_new/$up_old/" "$scratch/standard/window-4.13.0.md" >"$scratch/standard/setup-stale-digest.md"
same "  setup steps on the newest tag with the digest of the one before fail on the digest" \
    "$scratch/standard/setup-stale-digest.md:2: $up_old" \
    "$(setup_pin_judge "$scratch/standard/setup-stale-digest.md" "$window" 4.12.0)"

# The digest is the PINNED tag's. Pages one behind that carry the newest tag's
# digest fail on it, so a digest read from the newest tag goes red here.
sed "s/$(tag_record_of 4.12.0 "$window" | release_digest_of /dev/stdin)/$(tag_record_of 4.13.0 "$window" | release_digest_of /dev/stdin)/" \
    "$scratch/standard/window-4.12.0.md" >"$scratch/standard/window-mixed.md"
case $(window_verdict "$scratch/standard/window-mixed.md") in
    "ok|ok|$scratch/standard/window-mixed.md:2: sha256:"*)
        pass "  pages one behind that carry the newest tag's digest fail on the digest" ;;
    *)
        fail "  pages one behind that carry the newest tag's digest fail on the digest" \
            "got \`$(window_verdict "$scratch/standard/window-mixed.md")\`" ;;
esac
# A pre-release above the newest is not the newest, so it moves neither end of
# the window: v4.12.0 stays one behind, and v4.11.0 stays two behind.
git -C "$window" tag "taxonomy/headwater-standard/v4.14.0-rc.1" >/dev/null 2>&1
same "  a pre-release tag does not move the window" "ok|fail" \
    "$(printf '%s|%s' "$(standard_window_judge 4.12.0 "$window")" \
        "$([ "$(standard_window_judge 4.11.0 "$window")" = ok ] && echo ok || echo fail)")"

echo
echo "the recorded terminal demonstration, and its frozen-snapshot marker"

# Group 9. HW-DR-0078 relaxes principle 11 for exactly one asset, a recorded
# terminal demonstration, PROVIDED a visible `recorded on YYYY-MM-DD` marker
# sits beside it. Nothing regenerates or compares the frozen counts inside the
# GIF against a later run — that comparison is what HW-DR-0061 asked for and
# HW-DR-0078 withdrew. Disclosure is the whole mechanism, so the marker itself
# is the one thing left to hold, and this group holds it: a recording embed
# with no marker beside it fails the build, the same as a broken link does.

# 9a. The population, over the real page. The README carries one recording
#     embed, `.github/assets/headwater-demo.gif` (#601), so this reads zero
#     offenders over exactly one embed. The count is asserted too: zero
#     offenders over zero embeds is also green, so without it a deleted embed,
#     or one renamed to an extension the judge does not read, would pass.
recording_judge "$readme" >"$scratch/recordings.out"
bad=$(sed '$d' "$scratch/recordings.out")
same "the real page carries no recording embed with a missing marker" "" "$bad"
same "  over exactly one recording embed" "1" "$(tail -n 1 "$scratch/recordings.out")"

# 9b. THE DECISIVE CASE OF THIS GROUP, provoked before any real recording
#     exists. This is the case #601 exists for: a frozen, undisclosed number
#     reaching the front page. It has to fail for the right reason before the
#     recording itself can be built, because nothing else in this suite reads
#     a GIF or the text beside one.
printf '%s\n' '![headwater check, run against the tutorial corpus](demo.gif)' >"$scratch/recording-missing.md"
got=$(recording_judge "$scratch/recording-missing.md" | sed '$d' | tr '\n' '|')
same "a recording embed with no marker fails" \
    "1: demo.gif  no \`recorded on YYYY-MM-DD\` marker within two lines|" \
    "$got"

# 9c. The other shape: a marker beside the embed passes, so a judge that
#     stopped working cannot be told from a page that is right by reading the
#     case name alone.
printf '%s\n' \
    '![headwater check, run against the tutorial corpus](demo.gif)' \
    '' \
    '*Recorded on 2026-09-21.*' >"$scratch/recording-marked.md"
got=$(recording_judge "$scratch/recording-marked.md" | sed '$d' | tr '\n' '|')
same "  and a recording embed with a marker beside it passes" "" "$got"

# 9d. The extension is read without regard to case. GitHub serves `demo.gIf`
#     as the same animated image as `demo.gif`, so a judge that lists three
#     spellings of the extension lets the other five reach the page unmarked.
printf '%s\n' '![headwater check, run against the tutorial corpus](demo.gIf)' >"$scratch/recording-case.md"
got=$(recording_judge "$scratch/recording-case.md" | sed '$d' | tr '\n' '|')
same "  and an embed whose extension is in any case is a recording embed" \
    "1: demo.gIf  no \`recorded on YYYY-MM-DD\` marker within two lines|" \
    "$got"

# 9e. An HTML `<img src>` embed is a recording embed too. GitHub renders it in
#     a README, so a judge that reads only `![alt](target)` would let an
#     unmarked GIF reach the page by the other syntax.
printf '%s\n' '<p><img src="demo.gif" alt="headwater check"></p>' >"$scratch/recording-html.md"
got=$(recording_judge "$scratch/recording-html.md" | sed '$d' | tr '\n' '|')
same "  and an HTML img embed with no marker fails" \
    "1: demo.gif  no \`recorded on YYYY-MM-DD\` marker within two lines|" \
    "$got"

# headwater_verbs — on standard input, one command per line; on standard
# output, the verb of each `headwater` call in it, such as `init` or
# `taxonomy resolve`: the words after `headwater` up to the first that is not
# a bare lower-case word, so a URL, a flag or a pipe ends the verb.
headwater_verbs() {
    awk '{
        gsub(/["`]/, "")
        for (i = 1; i <= NF; i++) {
            if ($i != "headwater") continue
            verb = ""
            for (j = i + 1; j <= NF && $j ~ /^[a-z][a-z-]*$/; j++)
                verb = verb (verb == "" ? "" : " ") $j
            if (verb != "") print verb
        }
    }'
}

# tutorial_step_verbs TUTORIAL — the distinct `headwater` verbs the tutorial
# runs in steps 1 to 5, in the order it first runs each. A command is a line
# of a ```sh block between the `### Step 1` and `### Step 6` headings, so the
# output blocks that quote a verb in a sentence are not read.
tutorial_step_verbs() {
    awk '
        /^### Step 1 / { on = 1 }
        /^### Step 6 / { on = 0 }
        /^```/ { insh = (!insh && $0 ~ /^```sh[ \t]*$/); next }
        on && insh { print }
    ' "$1" | headwater_verbs | awk '!seen[$0]++'
}

# tape_verbs_judge TUTORIAL TAPE — `ok`, or the sentence that names each verb
# of `tutorial_step_verbs` that the tape's `Type` lines do not type in the
# tutorial's order. The tape may type more; it may not type fewer.
tape_verbs_judge() {
    tutorial_step_verbs "$1" >"$scratch/tvj-want.txt"
    if ! [ -s "$scratch/tvj-want.txt" ]; then
        echo "the tutorial runs no \`headwater\` verb between \`### Step 1\` and \`### Step 6\`, so there is nothing to hold the tape to"
        return 0
    fi
    sed -n 's/^Type[ \t]*//p' "$2" | headwater_verbs >"$scratch/tvj-got.txt"
    tvj_missing=$(awk '
        NR == FNR { want[++n] = $0; next }
        k < n && $0 == want[k + 1] { k++ }
        END { for (i = k + 1; i <= n; i++) print "`headwater " want[i] "`" }
    ' "$scratch/tvj-want.txt" "$scratch/tvj-got.txt" | paste -sd, - | sed 's/,/, /g')
    if [ -z "$tvj_missing" ]; then
        echo ok
    else
        echo "the tape does not type, in the tutorial's order, $tvj_missing, which the tutorial runs in steps 1 to 5"
    fi
}

# 9f. What the recording runs. The tape's header says it "runs the commands of
#     docs/tutorials/your-first-governed-corpus.md, steps 1 to 5", and the
#     README tells a newcomer the same. The recording is frozen (HW-DR-0078),
#     so nothing re-runs it, but its text can still be read: every `headwater`
#     verb the tutorial runs in those steps is typed by the tape, in the
#     tutorial's order. The list comes from the tutorial, never from here.
demo_tape="$root/.github/assets/headwater-demo.tape"
tutorial_step_verbs "$tutorial_page" >"$scratch/tutorial-verbs.txt"
more_than "the tutorial runs headwater verbs in steps 1 to 5, at least four of them" 3 \
    "$(grep -c . "$scratch/tutorial-verbs.txt")"
same "  and the demo tape types each of them, in the tutorial's order" ok \
    "$(tape_verbs_judge "$tutorial_page" "$demo_tape")"

# 9g. THE DECISIVE CASE OF #1406, provoked. A tape cut after its vendor line
#     still names a version, so the pin rule of group 8 passes it, and it
#     still sits beside its marker, so 9a passes it. It no longer runs what
#     its header says it runs, and this is the case that says so.
sed -n '1,49p' "$demo_tape" >"$scratch/cut.tape"
same "  a tape cut after its vendor line fails, and names the verbs it no longer types" \
    "the tape does not type, in the tutorial's order, \`headwater taxonomy resolve\`, \`headwater check\`, which the tutorial runs in steps 1 to 5" \
    "$(tape_verbs_judge "$tutorial_page" "$scratch/cut.tape")"
# The order is part of the claim: a tape that checks before it resolves does
# not run the tutorial's steps.
awk '/^Type "headwater taxonomy resolve"/{ held = $0; next } { print } /^Type "headwater check/{ if (held != "") print held }' \
    "$demo_tape" >"$scratch/reordered.tape"
same "  and a tape that types the verbs out of order fails" \
    "the tape does not type, in the tutorial's order, \`headwater check\`, which the tutorial runs in steps 1 to 5" \
    "$(tape_verbs_judge "$tutorial_page" "$scratch/reordered.tape")"
# Only a `Type` line is typed. A tape that names the verb in a comment and
# never types it records nothing of it, so the comment does not count.
sed 's/^Type "headwater check.*/# headwater check/' "$demo_tape" >"$scratch/commented.tape"
if cmp -s "$demo_tape" "$scratch/commented.tape"; then
    fail "  and a tape that names a verb in a comment and never types it fails" \
        "the planted edit changed nothing, so this case measured nothing"
else
    same "  and a tape that names a verb in a comment and never types it fails" \
        "the tape does not type, in the tutorial's order, \`headwater check\`, which the tutorial runs in steps 1 to 5" \
        "$(tape_verbs_judge "$tutorial_page" "$scratch/commented.tape")"
fi

echo
echo "the APT route the page offers, and the repository the release publishes"

# The fourth kind of claim group 7 opened: the page against the files that
# publish what it names. `release.yml` signs APT metadata for one suite and
# the components it names, `tools/site/fetch-apt.sh` serves that metadata and
# the keyring under `apt/` on the site, and the page tells a stranger which
# line to add to their sources. apt accepts a sources line that names a suite
# or a component nobody publishes, and only `apt-get update` refuses it, with
# "does not have a Release file", on the reader's machine. The metadata is
# signed on a tag and served on a deploy, so no pull request runs either side.
# Every value below is read out of those two files, and none is written here.
#
# What this group cannot hold is that `https://headwater.tools/apt` serves
# anything. That needs a socket, which no case here opens. The `smoke-apt` job
# in `release.yml` signs a local repository, so it does not hold it either.
# `.github/workflows/readme-apt.yml` runs the block in a clean container against
# the site, and group 12 holds that job against the page.

apt_fetch="$root/tools/site/fetch-apt.sh"
apt_sign_step="Sign the APT metadata"

# apt_fence_lines FILE — every line inside a fence, in page order.
apt_fence_lines() {
    awk '/^[ \t]*```/ { fence = 1 - fence; next } fence { print }' "$1"
}

# apt_sources_of FILE — the first APT sources line a fence carries, as
# `signed-by|uri|suite|components`, or nothing. The line is cut at the quote
# or the pipe that ends it, so `echo "deb [...] ..." | tee` reads the same as
# a bare `deb [...] ...`.
apt_sources_of() {
    apt_fence_lines "$1" | awk '
        {
            i = index($0, "deb [")
            if (i == 0) next
            s = substr($0, i + 5)
            j = index(s, "]")
            if (j == 0) next
            opts = substr(s, 1, j - 1)
            rest = substr(s, j + 1)
            sub(/["\047|>].*$/, "", rest)
            sb = ""
            n = split(opts, o, /[ \t]+/)
            for (k = 1; k <= n; k++)
                if (o[k] ~ /^signed-by=/) sb = substr(o[k], 11)
            n = split(rest, w, /[ \t]+/)
            uri = ""; suite = ""; comps = ""
            for (k = 1; k <= n; k++) {
                if (w[k] == "") continue
                if (uri == "") uri = w[k]
                else if (suite == "") suite = w[k]
                else comps = (comps == "" ? w[k] : comps " " w[k])
            }
            print sb "|" uri "|" suite "|" comps
            exit
        }
    '
}

# apt_field N FILE — one field of `apt_sources_of`.
apt_field() {
    apt_sources_of "$2" | cut -d'|' -f"$1"
}

# apt_published OPTION WORKFLOW — the value the signing step hands
# `apt-ftparchive` for `APT::FTPArchive::Release::OPTION`, read from the step
# the release runs rather than from a copy of it.
apt_published() {
    workflow_step_run "$2" "$apt_sign_step" |
        sed -n "s/.*APT::FTPArchive::Release::$1=\([^[:space:]\\\\]*\).*/\1/p" |
        head -1 | tr -d '\42\47'
}

# apt_population_judge PAGE WORKFLOW — a release that signs APT metadata is a
# repository the page must offer, and a page that offers one needs a release
# that signs it.
apt_population_judge() {
    apj_flow=$(workflow_step_run "$2" "$apt_sign_step")
    apj_page=$(apt_sources_of "$1")
    if [ -n "$apj_flow" ] && [ -n "$apj_page" ]; then
        echo ok
    elif [ -n "$apj_flow" ]; then
        echo "release.yml signs APT metadata and the page offers no APT sources line"
    elif [ -n "$apj_page" ]; then
        echo "the page offers an APT sources line and release.yml signs no APT metadata"
    else
        echo "neither the page nor release.yml names an APT repository"
    fi
}

# apt_suite_judge PAGE WORKFLOW — THE DECISIVE CASE. The suite and every
# component on the page are the ones the signing step publishes.
apt_suite_judge() {
    asj_suite=$(apt_published Suite "$2")
    asj_comps=$(apt_published Components "$2")
    asj_psuite=$(apt_field 3 "$1")
    asj_pcomps=$(apt_field 4 "$1")
    if [ -z "$asj_suite" ] || [ -z "$asj_comps" ]; then
        echo "the signing step names no Suite= or no Components=, so nothing says where the page may point"
        return
    fi
    if [ -z "$asj_psuite" ] || [ -z "$asj_pcomps" ]; then
        echo "the page's sources line names no suite or no component"
        return
    fi
    for asj_c in $asj_pcomps; do
        case " $asj_comps " in
            *" $asj_c "*) ;;
            *) asj_bad=1 ;;
        esac
    done
    if [ "$asj_psuite" != "$asj_suite" ] || [ -n "${asj_bad:-}" ]; then
        unset asj_bad
        echo "the page names suite \`$asj_psuite\` and component \`$asj_pcomps\`, and release.yml publishes suite \`$asj_suite\` with component \`$asj_comps\`"
    else
        echo ok
    fi
}

# apt_keyring_judge PAGE FETCH ROOT — the page downloads the keyring from the
# repository it adds, under the name `fetch-apt.sh` copies out of `site/apt/`,
# and that file is in the tree ROOT.
apt_keyring_judge() {
    akj_name=$(sed -n 's|^[[:space:]]*cp site/apt/\([^[:space:]]*\)[[:space:]].*|\1|p' "$2" | head -1)
    if [ -z "$akj_name" ]; then
        echo "fetch-apt.sh copies no keyring out of site/apt/"
        return
    fi
    if [ ! -f "$3/site/apt/$akj_name" ]; then
        echo "fetch-apt.sh copies site/apt/$akj_name, and the tree has no such file"
        return
    fi
    akj_url=$(apt_fence_lines "$1" | grep -o 'https\?://[^[:space:]"'\'']*\.\(asc\|gpg\)' | head -1)
    akj_want="$(apt_field 2 "$1")/$akj_name"
    if [ "$akj_url" = "$akj_want" ]; then
        echo ok
    else
        echo "the page downloads \`${akj_url:-nothing}\`, and the site serves the keyring at \`$akj_want\`"
    fi
}

# apt_signedby_judge PAGE — the path the block writes the keyring to is the
# path `signed-by` names. A mismatch is `NO_PUBKEY` on the reader's machine.
apt_signedby_judge() {
    asb_sb=$(apt_field 1 "$1")
    asb_to=$(apt_fence_lines "$1" | grep 'https\?://[^[:space:]]*\.\(asc\|gpg\)' | head -1 | tr -d '\42\47' | awk '
        {
            for (k = 1; k < NF; k++)
                if ($k == "-o" || $k == "--output" || $k == "tee" || $k == ">") to = $(k + 1)
        }
        END { print to }
    ')
    if [ -z "$asb_sb" ]; then
        echo "the sources line names no signed-by keyring"
    elif [ -z "$asb_to" ]; then
        echo "the block downloads the keyring to no path this suite can read"
    elif [ "$asb_sb" = "$asb_to" ]; then
        echo ok
    else
        echo "the block writes the keyring to \`$asb_to\`, and signed-by names \`$asb_sb\`"
    fi
}

# apt_package_judge PAGE WORKFLOW — the package the block installs after it
# adds the repository is the `Package:` the release builds.
apt_package_judge() {
    apk_flow=$(release_yaml_text "$2" | sed -n "s/.*printf 'Package: \([a-z0-9.+-]*\)\\\\n.*/\1/p" | head -1)
    apk_page=$(apt_fence_lines "$1" | awk '
        index($0, "deb [") { after = 1; next }
        after && /apt(-get)? +install/ {
            s = $0
            sub(/^.*apt(-get)? +install/, "", s)
            n = split(s, w, /[ \t]+/)
            for (k = 1; k <= n; k++) if (w[k] != "" && w[k] !~ /^-/) print w[k]
        }
    ')
    if [ -z "$apk_flow" ]; then
        echo "release.yml builds no package with a Package: field"
    elif [ -z "$apk_page" ]; then
        echo "the block installs no package after it adds the repository"
    elif printf '%s\n' "$apk_page" | grep -qx "$apk_flow"; then
        echo ok
    else
        echo "the page installs \`$(oneline "$apk_page")\`, and the package release.yml builds is \`$apk_flow\`"
    fi
}

# 10a. The population, over the real page and the real workflow. On the day
#      this group landed, the page offered no APT line and this case was red.
same "the page offers the APT repository release.yml signs" ok \
    "$(apt_population_judge "$readme" "$release_wf")"

# 10b-10e. The real page against the real files.
same "  and its suite and component are the ones the release publishes" ok \
    "$(apt_suite_judge "$readme" "$release_wf")"
same "  and it fetches the keyring the site serves" ok \
    "$(apt_keyring_judge "$readme" "$apt_fetch" "$root")"
same "  and signed-by names the path the keyring is written to" ok \
    "$(apt_signedby_judge "$readme")"
same "  and it installs the package the release builds" ok \
    "$(apt_package_judge "$readme" "$release_wf")"

# Every judge provoked in a scratch copy. Each arm compares its planted copy
# with the original first, because an edit that changed nothing measures
# nothing.
mkdir -p "$scratch/apt"

# apt_planted NAME ORIGINAL PLANTED EXPECTED ACTUAL — `same`, after `cmp`.
apt_planted() {
    if cmp -s "$2" "$3"; then
        fail "$1" "the planted edit changed nothing, so this case measured nothing"
    else
        same "$1" "$4" "$5"
    fi
}

# 10a, provoked. The page with its sources line removed.
grep -v 'deb \[' "$readme" >"$scratch/apt/no-line.md"
apt_planted "  a page with no APT sources line is refused" "$readme" "$scratch/apt/no-line.md" \
    "release.yml signs APT metadata and the page offers no APT sources line" \
    "$(apt_population_judge "$scratch/apt/no-line.md" "$release_wf")"

# 10b, provoked. A suite and a component that apt accepts and that no release
# publishes. Every other case stays green on both.
sed 's| stable main"| bookworm main"|' "$readme" >"$scratch/apt/suite.md"
apt_planted "  a page naming a suite the release does not publish is refused" "$readme" "$scratch/apt/suite.md" \
    "the page names suite \`bookworm\` and component \`main\`, and release.yml publishes suite \`stable\` with component \`main\`" \
    "$(apt_suite_judge "$scratch/apt/suite.md" "$release_wf")"
sed 's| stable main"| stable contrib"|' "$readme" >"$scratch/apt/component.md"
apt_planted "  a page naming a component the release does not publish is refused" "$readme" "$scratch/apt/component.md" \
    "the page names suite \`stable\` and component \`contrib\`, and release.yml publishes suite \`stable\` with component \`main\`" \
    "$(apt_suite_judge "$scratch/apt/component.md" "$release_wf")"
# The other side moves. The suite is read out of the step, so a release that
# publishes another suite refuses the page that did not follow it.
sed 's|Release::Suite=stable|Release::Suite=unstable|' "$release_wf" >"$scratch/apt/unstable.yml"
apt_planted "  a release that publishes another suite refuses the page" "$release_wf" "$scratch/apt/unstable.yml" \
    "the page names suite \`stable\` and component \`main\`, and release.yml publishes suite \`unstable\` with component \`main\`" \
    "$(apt_suite_judge "$readme" "$scratch/apt/unstable.yml")"

# 10c, provoked. The keyring renamed in the tree and in fetch-apt.sh, with the
# page left as it was, and then the file removed from the tree alone.
mkdir -p "$scratch/apt/tree/site/apt"
sed 's|headwater-archive-keyring\.asc|headwater-keyring.asc|g' "$apt_fetch" >"$scratch/apt/fetch-renamed.sh"
: >"$scratch/apt/tree/site/apt/headwater-keyring.asc"
apt_planted "  a keyring the site serves under another name is refused" "$apt_fetch" "$scratch/apt/fetch-renamed.sh" \
    "the page downloads \`https://headwater.tools/apt/headwater-archive-keyring.asc\`, and the site serves the keyring at \`https://headwater.tools/apt/headwater-keyring.asc\`" \
    "$(apt_keyring_judge "$readme" "$scratch/apt/fetch-renamed.sh" "$scratch/apt/tree")"
same "  and a keyring the tree does not carry is refused" \
    "fetch-apt.sh copies site/apt/headwater-archive-keyring.asc, and the tree has no such file" \
    "$(apt_keyring_judge "$readme" "$apt_fetch" "$scratch/apt/tree")"

# 10d, provoked. The keyring written to one path and named at another.
sed 's|-o /etc/apt/keyrings/|-o /usr/share/keyrings/|' "$readme" >"$scratch/apt/signed-by.md"
apt_planted "  a keyring written where signed-by does not look is refused" "$readme" "$scratch/apt/signed-by.md" \
    "the block writes the keyring to \`/usr/share/keyrings/headwater-archive-keyring.asc\`, and signed-by names \`/etc/apt/keyrings/headwater-archive-keyring.asc\`" \
    "$(apt_signedby_judge "$scratch/apt/signed-by.md")"

# 10e, provoked. A package name the release does not build.
sed 's|apt-get install -y headwater$|apt-get install -y headwater-cli|' "$readme" >"$scratch/apt/package.md"
apt_planted "  a package the release does not build is refused" "$readme" "$scratch/apt/package.md" \
    "the page installs \`headwater-cli\`, and the package release.yml builds is \`headwater\`" \
    "$(apt_package_judge "$scratch/apt/package.md" "$release_wf")"

echo
echo "the site's install panel, against the page"

# The site carries its own copy of the install block, and a stranger meets it
# before the README. The install page carries every route, and the front page
# carries one line that runs `site/install.sh`. A release moves the README's tag and
# the site's tag in one step of `docs/process/how-to/cut-a-release.md`, and nothing
# compared the two, so v0.4.1 was cut and both still said v0.4.0 (#1348). A
# half move is worse: the README says one release and the site another, and
# each is a working download on its own. So every value below is read out of
# the panel and out of the README, and none is written here. What this group
# cannot hold is that the tag is the newest release. That needs the remote,
# and a case that asked it would turn `main` red from the moment a tag is
# pushed until the install text moves, which the release procedure forbids
# doing earlier.
site_index="$root/site/install/index.html"
site_home="$root/site/index.html"

# site_panel_of HTML [CLASS] — the commands of every `<div class="CLASS">`
# panel, in page order, one per line inside one fence, as a README fence would
# carry them. CLASS is `install` when it is not named, and it is matched as the
# whole attribute, so `install` does not read an `install oneliner` panel. A
# command is a
# line that carries the `$` prompt span. The tags, the prompt and the cursor
# are stripped and the entities a command can need are decoded, so the APT
# readers of group 10 read the panel as they read the page.
site_panel_of() {
    echo '```'
    awk -v open="<div class=\"${2:-install}\">" '
        index($0, open) { on = 1; next }
        on && /^[ \t]*<\/div>[ \t]*$/ { on = 0; next }
        on {
            s = $0
            if (incom) {
                i = index(s, "-->")
                if (i == 0) next
                s = substr(s, i + 3)
                incom = 0
            }
            while ((i = index(s, "<!--")) > 0) {
                r = substr(s, i + 4)
                j = index(r, "-->")
                if (j == 0) { s = substr(s, 1, i - 1); incom = 1; break }
                s = substr(s, 1, i - 1) substr(r, j + 3)
            }
            if (s !~ /<span class="dim">\$<\/span>/) next
            gsub(/<span class="cursor"[^>]*>[^<]*<\/span>/, "", s)
            gsub(/<[^>]*>/, "", s)
            gsub(/&quot;/, "\"", s)
            gsub(/&lt;/, "<", s)
            gsub(/&gt;/, ">", s)
            gsub(/&amp;/, "\\&", s)
            sub(/^[ \t]*\$[ \t]*/, "", s)
            sub(/[ \t]+$/, "", s)
            if (s != "") print s
        }
    ' "$1"
    echo '```'
}

# download_tag_of FILE — the tag of the first `releases/download/<tag>/` URL
# inside a fence, or nothing.
download_tag_of() {
    apt_fence_lines "$1" | grep -o 'releases/download/[^/[:space:]]*/' | head -1 |
        sed 's|^releases/download/||; s|/$||'
}

# site_tag_judge PANEL PAGE — THE DECISIVE CASE. The release the panel
# downloads is the release the page downloads and the tag the page checks out.
site_tag_judge() {
    stj_panel=$(download_tag_of "$1")
    stj_page=$(download_tag_of "$2")
    stj_pin=$(pinned_tag_of "$2")
    if [ -z "$stj_panel" ]; then
        echo "the panel downloads no release"
    elif [ -z "$stj_page" ] || [ -z "$stj_pin" ]; then
        echo "the page downloads \`${stj_page:-nothing}\` and checks out \`${stj_pin:-nothing}\`, so nothing names the release the panel must follow"
    elif [ "$stj_panel" = "$stj_page" ] && [ "$stj_page" = "$stj_pin" ]; then
        echo ok
    else
        echo "the panel downloads \`$stj_panel\`, and the page downloads \`$stj_page\` and checks out \`$stj_pin\`"
    fi
}

# site_apt_judge PANEL PAGE — the panel's APT sources line is the page's,
# field for field.
site_apt_judge() {
    saj_panel=$(apt_sources_of "$1")
    saj_page=$(apt_sources_of "$2")
    if [ -z "$saj_page" ]; then
        echo "the page offers no APT sources line, so nothing says what the panel must offer"
    elif [ -z "$saj_panel" ]; then
        echo "the page offers an APT sources line and the panel offers none"
    elif [ "$saj_panel" = "$saj_page" ]; then
        echo ok
    else
        echo "the panel's sources line reads \`$saj_panel\`, and the page's reads \`$saj_page\`"
    fi
}

# site_keyring_judge PANEL PAGE — the panel downloads the keyring from the URL
# the page downloads it from.
site_keyring_judge() {
    skj_panel=$(apt_fence_lines "$1" | grep -o 'https\?://[^[:space:]"'\'']*\.\(asc\|gpg\)' | head -1)
    skj_page=$(apt_fence_lines "$2" | grep -o 'https\?://[^[:space:]"'\'']*\.\(asc\|gpg\)' | head -1)
    if [ -n "$skj_page" ] && [ "$skj_panel" = "$skj_page" ]; then
        echo ok
    else
        echo "the panel downloads the keyring from \`${skj_panel:-nothing}\`, and the page from \`${skj_page:-nothing}\`"
    fi
}

# download_fence_of FILE — the lines of the first fence that downloads a
# release, in page order: the block a stranger pastes to install the binary.
download_fence_of() {
    awk '
        /^[ \t]*```/ {
            if (fence && hit) { printf "%s", buf; exit }
            fence = 1 - fence; buf = ""; hit = 0; next
        }
        fence { buf = buf $0 "\n"; if (index($0, "releases/download/")) hit = 1 }
    ' "$1"
}

# site_download_judge PANEL PAGE — the panel opens with the page's download
# block, line for line. The tag judge reads one URL, so a panel that downloads
# one archive and unpacks another, or downloads from another repository,
# passes it. This judge reads every line (#1348, verify round 1).
site_download_judge() {
    download_fence_of "$2" >"$scratch/site/want"
    sdj_n=$(wc -l <"$scratch/site/want" | tr -d ' ')
    if [ "$sdj_n" -eq 0 ]; then
        echo "the page has no download block, so nothing says what the panel must open with"
        return
    fi
    apt_fence_lines "$1" | head -n "$sdj_n" >"$scratch/site/got"
    sdj_diff=$(awk 'NR == FNR { w[FNR] = $0; n = FNR; next }
        FNR <= n && $0 != w[FNR] { print FNR ": `" $0 "` where the page has `" w[FNR] "`"; done = 1; exit }
        END { g = NR - n; if (!done && g < n) print g + 1 ": nothing where the page has `" w[g + 1] "`" }' \
        "$scratch/site/want" "$scratch/site/got")
    if [ -z "$sdj_diff" ]; then
        echo ok
    else
        echo "the panel's download line $sdj_diff"
    fi
}

mkdir -p "$scratch/site"
site_panel_of "$site_index" >"$scratch/site/panel.md"

# 11a. The population. A panel the extraction reads nothing out of agrees with
#      every judge below and holds nothing.
more_than "the site's install panel yields its commands" 0 \
    "$(apt_fence_lines "$scratch/site/panel.md" | wc -l | tr -d ' ')"

# 11b-11e. The real panel against the real page. On the day this group landed,
#      11b was red with v0.4.1 on the page and v0.4.0 on the panel, and 11c was
#      red because the panel offered no APT line.
same "  and it downloads the release the page downloads and checks out" ok \
    "$(site_tag_judge "$scratch/site/panel.md" "$readme")"
same "  and its download lines are the page's download block, line for line" ok \
    "$(site_download_judge "$scratch/site/panel.md" "$readme")"
same "  and its APT sources line is the page's" ok \
    "$(site_apt_judge "$scratch/site/panel.md" "$readme")"
same "  and it fetches the keyring from where the page does" ok \
    "$(site_keyring_judge "$scratch/site/panel.md" "$readme")"
same "  and signed-by names the path it writes the keyring to" ok \
    "$(apt_signedby_judge "$scratch/site/panel.md")"
same "  and it installs the package the release builds" ok \
    "$(apt_package_judge "$scratch/site/panel.md" "$release_wf")"

# 11i (#1601, slice 4). The Windows panel, class `install windows` with a
# `PS>` prompt, runs the README's PowerShell block line for line. The readers
# above take only `$` lines, so nothing else holds this panel to the page.
# site_windows_panel_of HTML — the commands of the `install windows` panel.
site_windows_panel_of() {
    awk '
        index($0, "<div class=\"install windows\">") { on = 1; next }
        on && /^[ \t]*<\/div>[ \t]*$/ { on = 0; next }
        on && /<span class="dim">PS&gt;<\/span>/ {
            s = $0
            gsub(/<[^>]*>/, "", s)
            gsub(/&quot;/, "\"", s)
            gsub(/&lt;/, "<", s)
            gsub(/&gt;/, ">", s)
            gsub(/&amp;/, "\\&", s)
            sub(/^[ \t]*PS>[ \t]*/, "", s)
            sub(/[ \t]+$/, "", s)
            print s
        }
    ' "$1"
}
# site_windows_judge HTML PAGE — `ok` when the panel's lines are the page's
# Windows route, or the first line where they differ.
site_windows_judge() {
    swj_want=$(sh "$routes_extractor_11" "$2" windows 2>/dev/null)
    swj_got=$(site_windows_panel_of "$1")
    if [ -z "$swj_want" ]; then
        echo "the page has no Windows route, so nothing says what the panel must run"
    elif [ "$swj_got" = "$swj_want" ]; then
        echo ok
    else
        printf '%s\n' "$swj_want" >"$scratch/site/win-want"
        printf '%s\n' "$swj_got" >"$scratch/site/win-got"
        awk 'NR == FNR { w[FNR] = $0; n = FNR; next }
            $0 != w[FNR] { print "the Windows panel line " FNR " is `" $0 "` where the page has `" w[FNR] "`"; done = 1; exit }
            END { if (!done) print "the Windows panel has " FNR " lines and the page has " n }' \
            "$scratch/site/win-want" "$scratch/site/win-got"
    fi
}
routes_extractor_11="$root/tools/repo/readme-install-block.sh"
same "  and its Windows panel runs the page's PowerShell block, line for line" ok \
    "$(site_windows_judge "$site_index" "$readme")"
sed 's|).Hash -eq (Get-Content|).Hash -ne (Get-Content|' \
    "$site_index" >"$scratch/site/win-flip.html"
apt_planted "  a Windows panel whose checksum test is turned around is refused" "$site_index" "$scratch/site/win-flip.html" \
    "the Windows panel line 4" \
    "$(site_windows_judge "$scratch/site/win-flip.html" "$readme" | cut -c1-24)"
grep -v 'PS&gt;</span> Invoke-WebRequest .*\.sha256 ' "$site_index" >"$scratch/site/win-nosum.html"
apt_planted "  a Windows panel that skips the checksum download is refused" "$site_index" "$scratch/site/win-nosum.html" \
    "the Windows panel line 3" \
    "$(site_windows_judge "$scratch/site/win-nosum.html" "$readme" | cut -c1-24)"

# Every judge provoked in a scratch copy, with `apt_planted` from group 10.
# The tag is the page's own, read from the page, so the arms do not go stale
# when the next release moves it.
site_tag=$(pinned_tag_of "$readme")

# 11b, provoked. The panel left on the release before, with the page moved.
sed "s|releases/download/$site_tag/headwater-$site_tag-|releases/download/v0.0.0/headwater-v0.0.0-|" "$site_index" >"$scratch/site/old.html"
site_panel_of "$scratch/site/old.html" >"$scratch/site/old.md"
apt_planted "  a panel on another release than the page is refused" "$scratch/site/panel.md" "$scratch/site/old.md" \
    "the panel downloads \`v0.0.0\`, and the page downloads \`$site_tag\` and checks out \`$site_tag\`" \
    "$(site_tag_judge "$scratch/site/old.md" "$readme")"
# The other half moved alone: the page's checkout tag, with both downloads left.
sed "s|^git checkout $site_tag\$|git checkout v0.0.0|" "$readme" >"$scratch/site/pin.md"
apt_planted "  a page that checks out another tag than it downloads is refused" "$readme" "$scratch/site/pin.md" \
    "the panel downloads \`$site_tag\`, and the page downloads \`$site_tag\` and checks out \`v0.0.0\`" \
    "$(site_tag_judge "$scratch/site/panel.md" "$scratch/site/pin.md")"

# The download block, provoked. Each edit leaves the first URL's tag as it
# was, so the tag judge above passes all three and only this judge refuses.
sed "s|^\(.*tar -xzf headwater-\)$site_tag-|\1v0.0.0-|" "$site_index" >"$scratch/site/tar.html"
site_panel_of "$scratch/site/tar.html" >"$scratch/site/tar.md"
apt_planted "  a panel that unpacks another archive than it downloads is refused" "$scratch/site/panel.md" "$scratch/site/tar.md" \
    "the panel's download line 3: \`tar -xzf headwater-v0.0.0-x86_64-unknown-linux-musl.tar.gz -C ~/.local/bin headwater\` where the page has \`tar -xzf headwater-$site_tag-x86_64-unknown-linux-musl.tar.gz -C ~/.local/bin headwater\`" \
    "$(site_download_judge "$scratch/site/tar.md" "$readme")"
sed "s|releases/download/$site_tag/headwater-$site_tag-|releases/download/$site_tag/headwater-v0.0.0-|" "$site_index" >"$scratch/site/name.html"
site_panel_of "$scratch/site/name.html" >"$scratch/site/name.md"
apt_planted "  a panel downloading another archive name under the right tag is refused" "$scratch/site/panel.md" "$scratch/site/name.md" \
    "the panel's download line 2: \`curl -fsSLO https://github.com/headwater-ai/headwater/releases/download/$site_tag/headwater-v0.0.0-x86_64-unknown-linux-musl.tar.gz\` where the page has \`curl -fsSLO https://github.com/headwater-ai/headwater/releases/download/$site_tag/headwater-$site_tag-x86_64-unknown-linux-musl.tar.gz\`" \
    "$(site_download_judge "$scratch/site/name.md" "$readme")"
same "  and the tag judge alone passes that panel, which is why this judge exists" ok \
    "$(site_tag_judge "$scratch/site/name.md" "$readme")"
sed "s|github.com/headwater-ai/headwater/releases/download/|github.com/someone-else/headwater/releases/download/|" "$site_index" >"$scratch/site/owner.html"
site_panel_of "$scratch/site/owner.html" >"$scratch/site/owner.md"
apt_planted "  a panel downloading from another repository is refused" "$scratch/site/panel.md" "$scratch/site/owner.md" \
    "the panel's download line 2: \`curl -fsSLO https://github.com/someone-else/headwater/releases/download/$site_tag/headwater-$site_tag-x86_64-unknown-linux-musl.tar.gz\` where the page has \`curl -fsSLO https://github.com/headwater-ai/headwater/releases/download/$site_tag/headwater-$site_tag-x86_64-unknown-linux-musl.tar.gz\`" \
    "$(site_download_judge "$scratch/site/owner.md" "$readme")"
grep -v 'mkdir -p ~/.local/bin' "$site_index" >"$scratch/site/short.html"
site_panel_of "$scratch/site/short.html" >"$scratch/site/short.md"
apt_planted "  a panel that drops a line of the download block is refused" "$scratch/site/panel.md" "$scratch/site/short.md" \
    "the panel's download line 1: \`curl -fsSLO https://github.com/headwater-ai/headwater/releases/download/$site_tag/headwater-$site_tag-x86_64-unknown-linux-musl.tar.gz\` where the page has \`mkdir -p ~/.local/bin\`" \
    "$(site_download_judge "$scratch/site/short.md" "$readme")"

# A panel shorter than the block, and one with no command at all, are refused
# rather than read as agreeing with the lines they lack.
head -n 3 "$scratch/site/panel.md" >"$scratch/site/two.md"
echo '```' >>"$scratch/site/two.md"
apt_planted "  a panel that ends before the download block does is refused" "$scratch/site/panel.md" "$scratch/site/two.md" \
    "the panel's download line 3: nothing where the page has \`tar -xzf headwater-$site_tag-x86_64-unknown-linux-musl.tar.gz -C ~/.local/bin headwater\`" \
    "$(site_download_judge "$scratch/site/two.md" "$readme")"
printf '%s\n' '```' '```' >"$scratch/site/none.md"
same "  and a panel with no command is refused" \
    "the panel's download line 1: nothing where the page has \`mkdir -p ~/.local/bin\`" \
    "$(site_download_judge "$scratch/site/none.md" "$readme")"

# 11c, provoked. The panel with its sources line removed, and then with a
# suite the page does not name.
grep -v 'deb \[' "$site_index" >"$scratch/site/no-line.html"
site_panel_of "$scratch/site/no-line.html" >"$scratch/site/no-line.md"
apt_planted "  a panel with no APT sources line is refused" "$scratch/site/panel.md" "$scratch/site/no-line.md" \
    "the page offers an APT sources line and the panel offers none" \
    "$(site_apt_judge "$scratch/site/no-line.md" "$readme")"
sed 's| stable main| bookworm main|' "$site_index" >"$scratch/site/suite.html"
site_panel_of "$scratch/site/suite.html" >"$scratch/site/suite.md"
apt_planted "  a panel naming another suite than the page is refused" "$scratch/site/panel.md" "$scratch/site/suite.md" \
    "the panel's sources line reads \`$(apt_field 1 "$readme")|$(apt_field 2 "$readme")|bookworm|main\`, and the page's reads \`$(apt_sources_of "$readme")\`" \
    "$(site_apt_judge "$scratch/site/suite.md" "$readme")"

# 11d, provoked. The keyring fetched from another host.
sed 's|https://headwater.tools/apt/headwater-archive-keyring.asc|https://example.org/headwater-archive-keyring.asc|' "$site_index" >"$scratch/site/keyring.html"
site_panel_of "$scratch/site/keyring.html" >"$scratch/site/keyring.md"
apt_planted "  a panel fetching the keyring from elsewhere is refused" "$scratch/site/panel.md" "$scratch/site/keyring.md" \
    "the panel downloads the keyring from \`https://example.org/headwater-archive-keyring.asc\`, and the page from \`https://headwater.tools/apt/headwater-archive-keyring.asc\`" \
    "$(site_keyring_judge "$scratch/site/keyring.md" "$readme")"

# 11e, provoked. A package name the release does not build.
sed 's|apt-get install -y headwater\([ <]\)|apt-get install -y headwater-cli\1|' "$site_index" >"$scratch/site/package.html"
site_panel_of "$scratch/site/package.html" >"$scratch/site/package.md"
apt_planted "  a panel installing a package the release does not build is refused" "$scratch/site/panel.md" "$scratch/site/package.md" \
    "the page installs \`headwater-cli\`, and the package release.yml builds is \`headwater\`" \
    "$(apt_package_judge "$scratch/site/package.md" "$release_wf")"

# The extraction itself. A comment inside the panel that quotes a command is
# not a command, and an entity is read as the character it stands for.
printf '%s\n' '<div class="install">' \
    '  <div><span class="dim">$</span> echo &quot;a &amp; b&quot; <span class="cursor" aria-hidden="true">X</span></div>' \
    '  <!-- the old line was <span class="dim">$</span> ... -->' \
    '  <!-- a comment that opens here' \
    '       <span class="dim">$</span> and quotes a prompt on its second line -->' \
    '  <div class="note">not a command</div>' \
    '</div>' \
    '<div><span class="dim">$</span> outside the panel</div>' >"$scratch/site/shape.html"
same "  the extraction reads the prompt lines of the panel alone, decoded" \
    '```|echo "a & b"|```' \
    "$(site_panel_of "$scratch/site/shape.html" | tr '\n' '|' | sed 's/|$//')"
# The install page carries one panel per route, so a second panel is read
# after the first, and a prompt line between them is not.
printf '%s\n' '<div class="install">' \
    '  <div><span class="dim">$</span> first</div>' \
    '</div>' \
    '<p><span class="dim">$</span> between the panels</p>' \
    '<div class="install">' \
    '  <div><span class="dim">$</span> second</div>' \
    '</div>' >"$scratch/site/two-panels.html"
same "  and it reads every panel of a page, in page order" \
    '```|first|second|```' \
    "$(site_panel_of "$scratch/site/two-panels.html" | tr '\n' '|' | sed 's/|$//')"

# 11f. The front page's panel is one line that pipes `site/install.sh` to
#      `sh`, and the install page leads with the same line in its
#      `install oneliner` panel. The line is written once, here, and each
#      page is held to it, so the two pages cannot name two scripts.
install_line='curl -fsSL https://headwater.tools/install.sh | sh'
install_script="$root/site/install.sh"

# oneliner_judge PANEL — ok when the panel runs the install line and nothing
# else.
oneliner_judge() {
    oj_got=$(apt_fence_lines "$1" | tr '\n' ';' | sed 's/;$//')
    if [ "$oj_got" = "$install_line" ]; then
        echo ok
    else
        echo "the panel runs \`$oj_got\`, and the install line is \`$install_line\`"
    fi
}

site_panel_of "$site_home" >"$scratch/site/home.md"
same "the front page's install panel is the install line alone" ok \
    "$(oneliner_judge "$scratch/site/home.md")"
site_panel_of "$site_index" "install oneliner" >"$scratch/site/page-line.md"
same "  and the install page leads with the same line" ok \
    "$(oneliner_judge "$scratch/site/page-line.md")"
install_path=$(printf '%s' "$install_line" | sed -n 's|.*https://headwater\.tools/\([^ ]*\).*|\1|p')
same "  and the script that line fetches is site/$install_path in this tree" yes \
    "$([ -f "$root/site/$install_path" ] && echo yes || echo no)"
sed 's|headwater.tools/install.sh|headwater.tools/install.bash|' "$site_home" >"$scratch/site/home-url.html"
site_panel_of "$scratch/site/home-url.html" >"$scratch/site/home-url.md"
apt_planted "  a front page that fetches another script is refused" "$scratch/site/home.md" "$scratch/site/home-url.md" \
    "the panel runs \`curl -fsSL https://headwater.tools/install.bash | sh\`, and the install line is \`$install_line\`" \
    "$(oneliner_judge "$scratch/site/home-url.md")"
# The README's `## Install` opens with the same line since the owner's ruling
# of 2026-12-24 on #2620. It is read through the `installer` route of the
# extractor, the route `install-routes.yml` runs, and it is held to the one
# string above, so the README and the two site pages cannot name two scripts.
# readme_line_of README — the fence the `installer` route reads, as a panel.
readme_line_of() {
    echo '```'
    sh "$root/tools/repo/readme-install-block.sh" "$1" installer 2>/dev/null
    echo '```'
}
readme_line_of "$readme" >"$scratch/site/readme-line.md"
same "  and the README's install section opens with the same line" ok \
    "$(oneliner_judge "$scratch/site/readme-line.md")"
same "  and that fence is the first fence of the README's install section" \
    "$install_line" \
    "$(awk '/^## / { s = ($0 == "## Install"); next } !s { next } /^[ \t]*```/ { if (f) exit; f = 1; next } f' "$readme" | tr '\n' ';' | sed 's/;$//')"
sed 's|headwater.tools/install.sh|headwater.tools/install.bash|' "$readme" >"$scratch/site/readme-url.md"
readme_line_of "$scratch/site/readme-url.md" >"$scratch/site/readme-url-line.md"
apt_planted "  a README that fetches another script is refused" "$scratch/site/readme-line.md" "$scratch/site/readme-url-line.md" \
    "the panel runs \`curl -fsSL https://headwater.tools/install.bash | sh\`, and the install line is \`$install_line\`" \
    "$(oneliner_judge "$scratch/site/readme-url-line.md")"
awk '{ print } /^curl -fsSL https:\/\/headwater\.tools\/install\.sh \| sh$/ { print "headwater --version" }' "$readme" >"$scratch/site/readme-two.md"
readme_line_of "$scratch/site/readme-two.md" >"$scratch/site/readme-two-line.md"
apt_planted "  a README whose one-line fence has a second line is refused" "$scratch/site/readme-line.md" "$scratch/site/readme-two-line.md" \
    "the panel runs \`curl -fsSL https://headwater.tools/install.sh | sh;headwater --version\`, and the install line is \`$install_line\`" \
    "$(oneliner_judge "$scratch/site/readme-two-line.md")"

# The paragraph above that fence says that the script never asks for root, in
# the words of the install page (#2620, the class of #1815). The words are read
# from the install page, so the two pages cannot promise two things.
#
# root_claim_judge README PAGE — nothing when the paragraph above the first
# fence of the install section says what PAGE says about root.
root_claim_judge() {
    _claim=$(grep -F 'href="/install.sh">The script</a>' "$2" | sed -n 's/.*, and \(never [^.,]*\)\..*/\1/p' | head -n 1)
    if [ -z "$_claim" ]; then
        echo "the script paragraph of the install page says nothing about root, so there are no words to hold the README to"
        return
    fi
    awk '/^## / { s = ($0 == "## Install"); next } !s { next } /^[ \t]*```/ { exit } { print }' "$1" | grep -qF "It $_claim." ||
        echo "the paragraph above the one-line installer does not say \`It $_claim.\`, and the install page does"
}
same "  and the paragraph above that fence says what the install page says about root" "" \
    "$(root_claim_judge "$readme" "$site_index")"
sed 's/ It never asks for root\.//' "$readme" >"$scratch/site/readme-root.md"
apt_planted "  a README that no longer says the script never asks for root is refused" "$readme" "$scratch/site/readme-root.md" \
    "the paragraph above the one-line installer does not say \`It never asks for root.\`, and the install page does" \
    "$(root_claim_judge "$scratch/site/readme-root.md" "$site_index")"
awk '{ sub(/ It never asks for root\./, "") } { print }
    /^## / { s = ($0 == "## Install") }
    s && /^```/ && ++n == 2 { print ""; print "It never asks for root." }' "$readme" >"$scratch/site/readme-root-below.md"
apt_planted "  a README that says it only below the first fence is refused" "$readme" "$scratch/site/readme-root-below.md" \
    "the paragraph above the one-line installer does not say \`It never asks for root.\`, and the install page does" \
    "$(root_claim_judge "$scratch/site/readme-root-below.md" "$site_index")"
awk '{ sub(/ It never asks for root\./, "") } { print }
    /^## / { s = ($0 == "## Install") }
    s && /^```/ && ++n == 1 { print "# It never asks for root." }' "$readme" >"$scratch/site/readme-root-fence.md"
apt_planted "  and so is one that says it only inside that fence" "$readme" "$scratch/site/readme-root-fence.md" \
    "the paragraph above the one-line installer does not say \`It never asks for root.\`, and the install page does" \
    "$(root_claim_judge "$scratch/site/readme-root-fence.md" "$site_index")"
sed 's/, and never asks for root//' "$site_index" >"$scratch/site/page-root.html"
apt_planted "  an install page that says nothing about root is refused, and is not agreement" "$site_index" "$scratch/site/page-root.html" \
    "the script paragraph of the install page says nothing about root, so there are no words to hold the README to" \
    "$(root_claim_judge "$readme" "$scratch/site/page-root.html")"

# 11g. The script installs the release the page installs. Step 9 of the
#      release guide moves its default tag with the README's, and this is
#      the case that refuses a release that moved one and not the other.
script_tag_of() {
    sed -n 's/^[[:space:]]*version=\${HEADWATER_VERSION:-\(v[0-9][0-9.]*\)}[[:space:]]*$/\1/p' "$1" | head -n 1
}
same "the install script's default release is the release the page checks out" "$site_tag" \
    "$(script_tag_of "$install_script")"
sed 's/HEADWATER_VERSION:-v[0-9][0-9.]*}/HEADWATER_VERSION:-v0.0.0}/' "$install_script" >"$scratch/site/install-old.sh"
apt_planted "  a script left on another release is refused" "$install_script" "$scratch/site/install-old.sh" \
    "v0.0.0" "$(script_tag_of "$scratch/site/install-old.sh")"

# 11g2. The version the install page says `headwater --version` prints is the
#       release the page checks out (PR #2697). The download lines above name
#       the tag, and this sentence names the bare version, so a release that
#       moved the lines and not the sentence passed every case before this one.
#       `sort -u` joins every such sentence on the page, so a second one that
#       names another version is a second value and fails.
version_prints_of() {
    grep -o '<code>headwater --version</code> prints <code>[^<]*</code>' "$1" |
        sed 's|.*<code>\([^<]*\)</code>$|\1|' | sort -u | tr '\n' ' ' | sed 's/ $//'
}
same "the version the install page says \`headwater --version\` prints is the release the page checks out" \
    "${site_tag#v}" "$(version_prints_of "$site_index")"
sed 's|\(<code>headwater --version</code> prints <code>\)[^<]*|\10.0.0|' "$site_index" >"$scratch/site/prints-old.html"
apt_planted "  an install page whose sentence prints another version is refused" "$site_index" "$scratch/site/prints-old.html" \
    "0.0.0" "$(version_prints_of "$scratch/site/prints-old.html")"

# 11g3. Two comments record a run by hand of the install route "against the
#       v<n> release", one on each page, and the front page's also names the
#       version the installed binary printed (PR #2697). This case holds the
#       versions to the page's release. It cannot hold that somebody made the
#       run: the date beside each version is a person's word.
run_record_of() {
    {
        grep -o 'against the v[0-9][0-9.]*[0-9] release' "$1" | sed 's/^against the //; s/ release$//'
        grep -o 'a binary that printed [0-9][0-9.]*[0-9]' "$1" | sed 's/^a binary that printed /v/'
    } | sort -u | tr '\n' ' ' | sed 's/ $//'
}
same "the run the front page's comment records is a run of the release the page checks out" \
    "$site_tag" "$(run_record_of "$site_home")"
same "  and so is the run the install page's comment records" \
    "$site_tag" "$(run_record_of "$site_index")"
sed 's/a binary that printed [0-9][0-9.]*[0-9]/a binary that printed 0.0.0/' "$site_home" >"$scratch/site/home-printed-old.html"
apt_planted "  a front page whose comment records a binary of another release is refused" "$site_home" "$scratch/site/home-printed-old.html" \
    "v0.0.0 $site_tag" "$(run_record_of "$scratch/site/home-printed-old.html")"
sed 's/against the v[0-9][0-9.]*[0-9] release/against the v0.0.0 release/' "$site_index" >"$scratch/site/index-run-old.html"
apt_planted "  an install page whose comment records a run of another release is refused" "$site_index" "$scratch/site/index-run-old.html" \
    "v0.0.0" "$(run_record_of "$scratch/site/index-run-old.html")"

# 11h. The script itself, run against a planted release. `uname` and `curl`
#      are stubs on PATH: `uname` answers what the case names, and `curl`
#      serves files from a directory laid out as the release download URLs
#      are, serves $STUB_INDEX at the address of the release index, and logs
#      each URL. It exits 22 for every other address. The archive holds a
#      planted binary that prints a version, so a case reads whether the script
#      unpacked it and ran it. Nothing here reaches the network.
ih="$scratch/install"
mkdir -p "$ih/stub" "$ih/rel/$site_tag" "$ih/bin"
printf '#!/bin/sh\necho 9.9.9-planted\n' >"$ih/bin/headwater"
chmod +x "$ih/bin/headwater"
for target in x86_64-unknown-linux-musl aarch64-unknown-linux-musl aarch64-apple-darwin x86_64-apple-darwin; do
    ih_archive="headwater-$site_tag-$target.tar.gz"
    tar -czf "$ih/rel/$site_tag/$ih_archive" -C "$ih/bin" headwater
    (cd "$ih/rel/$site_tag" && sha256sum "$ih_archive" >"$ih_archive.sha256")
done
printf '#!/bin/sh\ncase "$1" in -s) echo "$STUB_OS" ;; -m) echo "$STUB_ARCH" ;; esac\n' >"$ih/stub/uname"
cat >"$ih/stub/curl" <<'STUB'
#!/bin/sh
echo "$*" >>"$STUB_LOG.args"
out=
while [ $# -gt 1 ]; do
    case "$1" in -o) out=$2; shift ;; esac
    shift
done
echo "$1" >>"$STUB_LOG"
case "$1" in
    https://headwater.tools/releases.json) src=${STUB_INDEX:-} ;;
    https://github.com/headwater-ai/headwater/releases/download/*)
        src="$STUB_REL/${1#https://github.com/headwater-ai/headwater/releases/download/}" ;;
    *) exit 22 ;;
esac
[ -f "$src" ] || exit 22
cp "$src" "$out"
STUB
chmod +x "$ih/stub/uname" "$ih/stub/curl"

# install_run OS ARCH [VERSION] — runs the script in a fresh home and prints
# `<status>|<binary present: yes or no>|<temp dirs left>|<curl calls>|<output>`.
# It runs in $IR_CWD, by default a directory outside every corpus: the script
# walks up from where it runs for a `.headwater/taxonomy.yml`, and from inside
# this checkout it would find this repository's own.
mkdir -p "$ih/nowhere"
install_run() {
    scratch_rm "$ih/home" "$ih/tmp" "$ih/log" "$ih/log.args"
    mkdir -p "$ih/home" "$ih/tmp"
    : >"$ih/log"
    ir_out=$(cd "${IR_CWD:-$ih/nowhere}" && HOME="$ih/home" TMPDIR="$ih/tmp" PATH="$ih/stub:$PATH" \
        STUB_OS="$1" STUB_ARCH="$2" STUB_LOG="$ih/log" STUB_REL="$ih/rel" \
        GH_TOKEN=planted-token GITHUB_TOKEN=planted-token \
        HEADWATER_VERSION="${3:-}" sh "$install_script" 2>&1)
    ir_status=$?
    ir_bin=no
    [ -x "$ih/home/.local/bin/headwater" ] && ir_bin=yes
    printf '%s|%s|%s|%s|%s\n' "$ir_status" "$ir_bin" "$(ls "$ih/tmp" | wc -l | tr -d ' ')" \
        "$(tr '\n' ' ' <"$ih/log" | sed 's/ $//')" "$(printf '%s' "$ir_out" | tr '\n' ' ')"
}
# The script reads an empty HEADWATER_VERSION as unset, as `${:-}` does, so
# install_run passes one always.
ih_base="https://github.com/headwater-ai/headwater/releases/download/$site_tag"
ih_linux="$ih_base/headwater-$site_tag-x86_64-unknown-linux-musl.tar.gz"
ih_mac="$ih_base/headwater-$site_tag-aarch64-apple-darwin.tar.gz"
ih_arm="$ih_base/headwater-$site_tag-aarch64-unknown-linux-musl.tar.gz"
ih_intel="$ih_base/headwater-$site_tag-x86_64-apple-darwin.tar.gz"

r=$(install_run Linux x86_64)
same "the install script on Linux x86_64 unpacks the musl archive into ~/.local/bin and runs it" \
    "0|yes|0|$ih_linux $ih_linux.sha256" "$(printf '%s' "$r" | cut -d'|' -f1-4)"
same "  and it says which version it installed" yes \
    "$(printf '%s' "$r" | grep -q 'installed 9.9.9-planted at' && echo yes || echo no)"
r=$(install_run Darwin arm64)
same "  and on macOS arm64 it unpacks the Apple silicon archive" \
    "0|yes|0|$ih_mac $ih_mac.sha256" "$(printf '%s' "$r" | cut -d'|' -f1-4)"
# ARM Linux and Intel macOS archives ship from v0.8.6 (#1601, slice 4).
r=$(install_run Linux aarch64)
same "  and on ARM Linux it unpacks the ARM musl archive" \
    "0|yes|0|$ih_arm $ih_arm.sha256" "$(printf '%s' "$r" | cut -d'|' -f1-4)"
r=$(install_run Darwin x86_64)
same "  and on macOS on Intel it unpacks the Intel macOS archive" \
    "0|yes|0|$ih_intel $ih_intel.sha256" "$(printf '%s' "$r" | cut -d'|' -f1-4)"
r=$(install_run FreeBSD amd64)
same "  and on a platform no archive is built for it downloads nothing and installs nothing" \
    "1|no|0|" "$(printf '%s' "$r" | cut -d'|' -f1-4)"
same "  and names the platform and the page with every other route" yes \
    "$(printf '%s' "$r" | grep -q 'no release archive is built for FreeBSD amd64.*headwater.tools/install/' && echo yes || echo no)"
# The Windows release is a zip, which this script does not unpack, so Git Bash
# gets the PowerShell lines of the install page rather than a tarball 404.
r=$(install_run MINGW64_NT-10.0-26100 x86_64)
same "  and in Git Bash on Windows it downloads nothing and installs nothing" \
    "1|no|0|" "$(printf '%s' "$r" | cut -d'|' -f1-4)"
same "  and names the PowerShell lines of the install page" yes \
    "$(printf '%s' "$r" | grep -q 'headwater.tools/install/#windows' && echo yes || echo no)"
r=$(install_run Linux x86_64 v0.0.1)
same "  and HEADWATER_VERSION names the release, and one that does not exist installs nothing" \
    "1|no|0|https://github.com/headwater-ai/headwater/releases/download/v0.0.1/headwater-v0.0.1-x86_64-unknown-linux-musl.tar.gz" \
    "$(printf '%s' "$r" | cut -d'|' -f1-4)"
ih_sum="$ih/rel/$site_tag/headwater-$site_tag-x86_64-unknown-linux-musl.tar.gz.sha256"
cp "$ih_sum" "$ih/sum.saved"
awk '{ print "0000000000000000000000000000000000000000000000000000000000000000  " $2 }' "$ih/sum.saved" >"$ih_sum"
r=$(install_run Linux x86_64)
cp "$ih/sum.saved" "$ih_sum"
same "  and an archive that does not match its checksum is refused and installs nothing" \
    "1|no|0" "$(printf '%s' "$r" | cut -d'|' -f1-3)"
same "  and the refusal says so" yes \
    "$(printf '%s' "$r" | grep -q 'does not match its published checksum' && echo yes || echo no)"
# A download cut off part way must run nothing, so the body is one function
# and the call is the last line.
same "  and the script's last line is the one call to its body" 'main "$@"' \
    "$(grep -v '^[[:space:]]*$' "$install_script" | tail -n 1)"

# 11h, run inside a corpus that states the engine it asks for (#1600). The
#      corpus is a scratch tree, and the script runs two directories below its
#      root, so the case also holds the walk up. `v0.4.1` is planted as a
#      release; `v0.4.2` is listed in the index with no archive, so the script
#      must take the next release in the range and never ask for that one.
mkdir -p "$ih/rel/v0.4.1" "$ih/rel/v0.4.11" "$ih/rel/v0.5.9" "$ih/rel/v0.5.10" "$ih/rel/v98.9.0" "$ih/rel/v99.0.0" "$ih/rel/v99.1.0-rc1" "$ih/rel/v99.0.0+b1" "$ih/corpus/.headwater" "$ih/corpus/docs/deep"
for ih_rel in v0.4.1 v0.4.11 v0.5.9 v0.5.10 v98.9.0 v99.0.0 v99.1.0-rc1 v99.0.0+b1; do
    for target in x86_64-unknown-linux-musl aarch64-apple-darwin; do
        ih_archive="headwater-$ih_rel-$target.tar.gz"
        tar -czf "$ih/rel/$ih_rel/$ih_archive" -C "$ih/bin" headwater
        (cd "$ih/rel/$ih_rel" && sha256sum "$ih_archive" >"$ih_archive.sha256")
    done
done
# release_index VERSION... — print a release index with one engine entry for each
# VERSION, in the order given. An entry states each archive planted above for
# that version, with its true digest, so a version with nothing planted has an
# empty `targets`. The package stream states a version inside the range below.
release_index() {
    python3 -c 'import hashlib, json, os, sys
rel, engine = sys.argv[1], []
base = "https://github.com/headwater-ai/headwater/releases/download"
for version in sys.argv[2:]:
    folder, targets = os.path.join(rel, "v" + version), {}
    for name in sorted(os.listdir(folder)) if os.path.isdir(folder) else []:
        if name.endswith(".tar.gz"):
            with open(os.path.join(folder, name), "rb") as archive:
                digest = hashlib.sha256(archive.read()).hexdigest()
            targets[name[len("headwater-v" + version) + 1:-len(".tar.gz")]] = {
                "location": "%s/v%s/%s" % (base, version, name), "sha256": digest}
    engine.append({"version": version, "targets": targets})
package = {"version": "0.4.9", "location": "https://example.org/headwater-standard-0.4.9.zip", "digest": "sha256:" + "2" * 64}
print(json.dumps({"format": 1, "engine": engine, "packages": {"headwater/standard": [package]}}, indent=2))' "$ih/rel" "$@"
}
release_index 9.0.0 "${site_tag#v}" 0.4.2 0.4.1 >"$ih/releases.json"
ih_index="https://headwater.tools/releases.json"
ih_old="https://github.com/headwater-ai/headwater/releases/download/v0.4.1/headwater-v0.4.1-x86_64-unknown-linux-musl.tar.gz"
STUB_INDEX="$ih/releases.json"
export STUB_INDEX
IR_CWD="$ih/corpus/docs/deep"

printf 'version: 1\nengine: ">=0.4 <0.5"\n' >"$ih/corpus/.headwater/taxonomy.yml"
r=$(install_run Linux x86_64)
same "the install script inside a corpus that pins an older release installs that release, not its default" \
    "0|yes|0|$ih_index $ih_old $ih_old.sha256" "$(printf '%s' "$r" | cut -d'|' -f1-4)"
same "  and it says which file's requirement chose the version" yes \
    "$(printf '%s' "$r" | grep -q "$ih/corpus/.headwater/taxonomy.yml asks for engine \">=0.4 <0.5\", so this installs v0.4.1" && echo yes || echo no)"
same "  and no request it made carries a credential" "" \
    "$(grep -E -e 'planted-token|[Aa]uthorization|(^| )-H' "$ih/log.args")"
same "  and the request for the index is held to https and bounded in time and size" 5 \
    "$(for flag in "--proto =https" "--proto-redir =https" "--connect-timeout 10" "--max-time 30" "--max-filesize 4194304"; do
        grep "$ih_index\$" "$ih/log.args" | grep -oF -e "$flag"
    done | wc -l | tr -d ' ')"

# A byte order mark before line 1 does not hide the range (#1755).
printf '\357\273\277engine: ">=0.4 <0.5"\n' >"$ih/corpus/.headwater/taxonomy.yml"
r=$(install_run Linux x86_64)
same "  and a range behind a byte order mark installs the release it admits" \
    "0|yes|0|$ih_index $ih_old $ih_old.sha256" "$(printf '%s' "$r" | cut -d'|' -f1-4)"
printf 'version: 1\n\357\273\277engine: ">=0.4 <0.5"\n' >"$ih/corpus/.headwater/taxonomy.yml"
r=$(install_run Linux x86_64)
same "  and a mark on a later line hides the key there, as it does in the engine" \
    "0|yes|0|$ih_linux $ih_linux.sha256" "$(printf '%s' "$r" | cut -d'|' -f1-4)"

printf "engine: '>=0.1'  # any release will do\n" >"$ih/corpus/.headwater/taxonomy.yml"
r=$(install_run Linux x86_64)
same "  and a range that admits the default installs the default with no call to the index" \
    "0|yes|0|$ih_linux $ih_linux.sha256" "$(printf '%s' "$r" | cut -d'|' -f1-4)"

printf 'engine: ">=9 <9.0.0"\n' >"$ih/corpus/.headwater/taxonomy.yml"
r=$(install_run Linux x86_64)
same "  and a range no release satisfies installs nothing and downloads no archive" \
    "1|no|0|$ih_index" "$(printf '%s' "$r" | cut -d'|' -f1-4)"
same "  and the refusal names the range and the file" yes \
    "$(printf '%s' "$r" | grep -q "satisfies the engine range \">=9 <9.0.0\" that $ih/corpus/.headwater/taxonomy.yml asks for" && echo yes || echo no)"

printf 'engine: "~0.4"\n' >"$ih/corpus/.headwater/taxonomy.yml"
r=$(install_run Linux x86_64)
same "  and a range this syntax cannot read installs nothing and calls nothing" \
    "1|no|0|" "$(printf '%s' "$r" | cut -d'|' -f1-4)"
same "  and the refusal says the range cannot be read" yes \
    "$(printf '%s' "$r" | grep -q 'the engine range "~0.4" in .* cannot be read' && echo yes || echo no)"
# The default is in `>=0.5`, so a reading that stopped at the first
# comparator would install it; the second cannot be read, so nothing is called.
printf 'engine: ">=0.5 ~0.6"\n' >"$ih/corpus/.headwater/taxonomy.yml"
r=$(install_run Linux x86_64)
same "  and so is one whose second comparator cannot be read, before any call" \
    "1|no|0|" "$(printf '%s' "$r" | cut -d'|' -f1-4)"

printf 'version: 1\n  engine: ">=0.4 <0.5"\n' >"$ih/corpus/.headwater/taxonomy.yml"
r=$(install_run Linux x86_64)
same "  and an engine key that is not at the top level states no range" \
    "0|yes|0|$ih_linux $ih_linux.sha256" "$(printf '%s' "$r" | cut -d'|' -f1-4)"

# A range written with a no-break space between its comparators, which the
# engine reads as a blank.
printf 'engine: ">=0.4\302\240<0.5"\n' >"$ih/corpus/.headwater/taxonomy.yml"
r=$(install_run Linux x86_64)
same "  and a range split by a no-break space is read as the engine reads it" \
    "0|yes|0|$ih_index $ih_old $ih_old.sha256" "$(printf '%s' "$r" | cut -d'|' -f1-4)"

# A list whose order is not the version order (#1756): the older line's patch
# release `v0.4.11` sits first, then `v0.5.10`, then `v0.5.9`, and all three
# have an archive. The range stops below the default release, so the list is
# read. The script installs the highest version in the range, by number and
# not by the text of the tag, and it downloads nothing of the other two.
release_index 0.4.11 0.5.10 0.5.9 >"$ih/releases-unordered.json"
ih_new="https://github.com/headwater-ai/headwater/releases/download/v0.5.10/headwater-v0.5.10-x86_64-unknown-linux-musl.tar.gz"
STUB_INDEX="$ih/releases-unordered.json"
printf 'engine: ">=0.4 <0.6"\n' >"$ih/corpus/.headwater/taxonomy.yml"
r=$(install_run Linux x86_64)
same "  and a list out of version order installs the highest release in the range, not the first" \
    "0|yes|0|$ih_index $ih_new $ih_new.sha256" "$(printf '%s' "$r" | cut -d'|' -f1-4)"
# The major part outranks the minor part: `v98.9.0` sits before `v99.0.0`, and
# a sort that read the minor part first would install it. The majors sit far
# above any default release, so the range never admits the default.
release_index 98.9.0 99.0.0 >"$ih/releases-unordered.json"
ih_new="https://github.com/headwater-ai/headwater/releases/download/v99.0.0/headwater-v99.0.0-x86_64-unknown-linux-musl.tar.gz"
printf 'engine: ">=98.9 <99.1"\n' >"$ih/corpus/.headwater/taxonomy.yml"
r=$(install_run Linux x86_64)
same "  and the major part of a version outranks the minor part" \
    "0|yes|0|$ih_index $ih_new $ih_new.sha256" "$(printf '%s' "$r" | cut -d'|' -f1-4)"
# The tag of an engine pre-release or of a build sits first, with an archive,
# above every release (HW-DR-0157). The script passes over both, with a range
# that does not name the pre-release and with one that does.
release_index 99.1.0-rc1 99.0.0+b1 98.9.0 >"$ih/releases-unordered.json"
ih_new="https://github.com/headwater-ai/headwater/releases/download/v98.9.0/headwater-v98.9.0-x86_64-unknown-linux-musl.tar.gz"
printf 'engine: ">=98.9 <99.2"\n' >"$ih/corpus/.headwater/taxonomy.yml"
r=$(install_run Linux x86_64)
same "  and a pre-release or a build of the engine is never what a range picks" \
    "0|yes|0|$ih_index $ih_new $ih_new.sha256" "$(printf '%s' "$r" | cut -d'|' -f1-4)"
printf 'engine: ">=99.1.0-rc1 <99.2"\n' >"$ih/corpus/.headwater/taxonomy.yml"
r=$(install_run Linux x86_64)
same "  and a range that names the pre-release installs nothing rather than the pre-release" \
    "1|no|0|$ih_index" "$(printf '%s' "$r" | cut -d'|' -f1-4)"
same "  and that refusal says a pre-release is installed by its name" yes \
    "$(printf '%s' "$r" | grep -q 'A pre-release is installed only when HEADWATER_VERSION names it' && echo yes || echo no)"
STUB_INDEX="$ih/releases.json"

printf 'engine: ">=0.4 <0.5"\n' >"$ih/corpus/.headwater/taxonomy.yml"
r=$(install_run Linux x86_64 "$site_tag")
same "  and a HEADWATER_VERSION outside the range is installed as named" \
    "0|yes|0|$ih_linux $ih_linux.sha256" "$(printf '%s' "$r" | cut -d'|' -f1-4)"
same "  and the script says in one line that it is outside the range" yes \
    "$(printf '%s' "$r" | grep -q "$site_tag is outside the engine range \">=0.4 <0.5\" that $ih/corpus/.headwater/taxonomy.yml asks for" && echo yes || echo no)"
r=$(install_run Linux x86_64 v0.4.1)
same "  and a HEADWATER_VERSION inside the range says nothing about the range" no \
    "$(printf '%s' "$r" | grep -q 'outside the engine range' && echo yes || echo no)"

# 11h, over an index that cannot be trusted (#1607). The range is the one
#      above, and `v0.4.1` has a real archive with a correct `.sha256` beside
#      it in every case, so only what the index states can refuse it.
#
# index_with CODE [VERSION...] — write $ih/releases-bad.json: the index of the
# versions, by default the one above, changed by the Python statements CODE,
# where `d` is the document, `e` its engine stream and `t` the archives of the
# last entry.
STUB_INDEX="$ih/releases-bad.json"
index_with() {
    iw_code=$1
    shift
    [ $# -gt 0 ] || set -- 9.0.0 "${site_tag#v}" 0.4.2 0.4.1
    release_index "$@" | python3 -c 'import json, sys
d = json.load(sys.stdin); e = d["engine"]; t = e[-1]["targets"]; musl = "x86_64-unknown-linux-musl"
exec(sys.argv[1])
print(json.dumps(d))' "$iw_code" >"$ih/releases-bad.json"
}
index_with 't[musl]["sha256"] = "1" * 64'
r=$(install_run Linux x86_64)
same "the install script refuses an archive that its index entry states another digest for, with a correct .sha256 beside it" \
    "1|no|0|$ih_index $ih_old $ih_old.sha256" "$(printf '%s' "$r" | cut -d'|' -f1-4)"
same "  and the refusal names the index" yes \
    "$(printf '%s' "$r" | grep -q "does not match the digest that the release index at $ih_index states" && echo yes || echo no)"
# The other digest: the index states the one of the archive, and the `.sha256`
# beside the archive states another.
index_with 'pass'
ih_beside="$ih/rel/v0.4.1/headwater-v0.4.1-x86_64-unknown-linux-musl.tar.gz.sha256"
cp "$ih_beside" "$ih/beside"
sed 's/^[0-9a-f]*/1111111111111111111111111111111111111111111111111111111111111111/' "$ih/beside" >"$ih_beside"
r=$(install_run Linux x86_64)
cp "$ih/beside" "$ih_beside"
same "  and one whose .sha256 beside it states another digest, with the true digest in the index" \
    "1|no|0|$ih_index $ih_old $ih_old.sha256" "$(printf '%s' "$r" | cut -d'|' -f1-4)"
same "  and that refusal names the published checksum" yes \
    "$(printf '%s' "$r" | grep -q 'does not match its published checksum' && echo yes || echo no)"
index_with 'pass'
same "  and the same index with the true digest installs" \
    "0|yes|0|$ih_index $ih_old $ih_old.sha256" "$(install_run Linux x86_64 | cut -d'|' -f1-4)"
# With `shasum` alone on PATH, as on macOS, both digests are still checked.
# `command -v` must not find `sha256sum`, so PATH is a directory of links.
mkdir -p "$ih/mac"
for ih_tool in sh awk sed sort head tr cut wc grep mkdir rm cp cat dirname tar gzip env python3; do
    ih_path=$(command -v "$ih_tool") && ln -sf "$ih_path" "$ih/mac/$ih_tool"
done
cp "$ih/stub/uname" "$ih/stub/curl" "$ih/mac/"
printf '#!/bin/sh\nshift 2\nexec %s "$@"\n' "$(command -v sha256sum)" >"$ih/mac/shasum"
chmod +x "$ih/mac/shasum"
# links_run BIN DIR: the script with BIN as its whole PATH, run from DIR.
links_run() {
    scratch_rm "$ih/home" "$ih/tmp"
    mkdir -p "$ih/home" "$ih/tmp"
    mr_out=$(cd "$2" && HOME="$ih/home" TMPDIR="$ih/tmp" PATH="$1" STUB_OS=Linux STUB_ARCH=x86_64 \
        STUB_LOG="$ih/log" STUB_REL="$ih/rel" HEADWATER_VERSION='' sh "$install_script" 2>&1)
    printf '%s|%s|%s\n' "$?" "$([ -x "$ih/home/.local/bin/headwater" ] && echo yes || echo no)" "$(printf '%s' "$mr_out" | tr '\n' ' ')"
}
mac_run() { links_run "$ih/mac" "$IR_CWD"; }
same "  and with shasum in place of sha256sum it installs too" "0|yes" "$(mac_run | cut -d'|' -f1-2)"
index_with 't[musl]["sha256"] = "1" * 64'
same "  and refuses the other digest too" "1|no" "$(mac_run | cut -d'|' -f1-2)"

# With neither tool on PATH, the script says that the archive is not checked and
# installs it (#2724). Whether it should refuse there is a question for the
# owner, so these cases hold what the script does and the page says, and not
# that it is right. It runs outside every corpus, so the release is the default
# one, and the `.sha256` beside the archive states another digest: only a script
# that checks nothing installs it.
mkdir -p "$ih/neither"
for ih_tool in "$ih/mac"/*; do
    [ "${ih_tool##*/}" = shasum ] || ln -sf "$ih_tool" "$ih/neither/${ih_tool##*/}"
done
ih_beside="$ih/rel/$site_tag/headwater-$site_tag-x86_64-unknown-linux-musl.tar.gz.sha256"
cp "$ih_beside" "$ih/beside"
sed 's/^[0-9a-f]*/1111111111111111111111111111111111111111111111111111111111111111/' "$ih/beside" >"$ih_beside"
r=$(links_run "$ih/neither" "$ih/nowhere")
same "the install script with neither sha256sum nor shasum installs an archive whose .sha256 states another digest" \
    "0|yes" "$(printf '%s' "$r" | cut -d'|' -f1-2)"
same "  and it says that the archive is not checked" yes \
    "$(printf '%s' "$r" | grep -q 'neither sha256sum nor shasum is installed, so the archive is not checked\.' && echo yes || echo no)"
same "  and the same archive is refused where shasum is present" "1|no" \
    "$(links_run "$ih/mac" "$ih/nowhere" | cut -d'|' -f1-2)"
cp "$ih/beside" "$ih_beside"
r=$(links_run "$ih/mac" "$ih/nowhere")
same "  and with its true .sha256 and shasum present it installs, and does not say that it is not checked" "0|yes|no" \
    "$(printf '%s' "$r" | cut -d'|' -f1-2)|$(printf '%s' "$r" | grep -q 'the archive is not checked' && echo yes || echo no)"

# unchecked_judge PAGE: nothing when the script paragraph of PAGE says when the
# script checks the archive and what it does with neither tool. It reads that
# one line, because another paragraph of the page names both tools.
unchecked_judge() {
    _said=$(grep -F 'href="/install.sh">The script</a>' "$1" | sed 's/<[^>]*>//g')
    case "$_said" in
        *"When sha256sum or shasum is present, it checks the archive against the checksum published beside it."*) ;;
        *) echo "the script paragraph does not say that the check needs sha256sum or shasum" ;;
    esac
    case "$_said" in
        *"With neither, it says that the archive is not checked and installs it."*) ;;
        *) echo "the script paragraph does not say that with neither tool the archive is installed unchecked" ;;
    esac
}
same "the install page says what the script does with neither tool" "" "$(unchecked_judge "$site_index")"
sed '/href="\/install\.sh">The script/s/When <code>sha256sum<\/code> or <code>shasum<\/code> is present, it checks/It checks/' \
    "$site_index" >"$scratch/site/page-check-always.html"
apt_planted "  a page that says the archive is always checked is refused" "$site_index" "$scratch/site/page-check-always.html" \
    "the script paragraph does not say that the check needs sha256sum or shasum" \
    "$(unchecked_judge "$scratch/site/page-check-always.html")"
sed '/href="\/install\.sh">The script/s/ With neither, it says[^.]*\.//' "$site_index" >"$scratch/site/page-neither.html"
apt_planted "  a page silent on a machine with neither tool is refused" "$site_index" "$scratch/site/page-neither.html" \
    "the script paragraph does not say that with neither tool the archive is installed unchecked" \
    "$(unchecked_judge "$scratch/site/page-neither.html")"

# refuses_index NAME REASON — the script asks for the index and for nothing
# else, installs nothing, and says in one line which index, why and what to do.
# With a third argument the script runs with SIGPIPE ignored.
refuses_index() {
    r=$(
        [ $# -lt 3 ] || trap '' PIPE
        install_run Linux x86_64
    )
    same "$1" "1|no|0|$ih_index|yes" "$(printf '%s' "$r" | cut -d'|' -f1-4)|$(
        printf '%s' "$r" | cut -d'|' -f5- | grep -q "^headwater install: the release index at $ih_index cannot be used: [^|]*$2[^|]*HEADWATER_VERSION[^|]*\$" && echo yes || echo no
    )"
}
index_with 'del t[musl]["sha256"]' 0.4.1 0.4.11
refuses_index "an index whose chosen entry has no digest is refused, and an older release is not taken" "states no sha256 for"
for ih_bad in '"1" * 63' '"1" * 65' '"A" * 64' '"g" * 64' '"1" * 64 + "\n"' '"\"" + "1" * 63' None 7; do
    index_with "t[musl]['sha256'] = $ih_bad" 0.4.1 0.4.11
    refuses_index "  and so is a digest of the wrong form, $ih_bad" "states no sha256 for"
done
index_with 't[musl] = None' 0.4.1 0.4.11
refuses_index "  and so is a target that is no object" "states no sha256 for"
# The value of the right form at the right name, and of another type.
index_with 't[musl]["sha256"] = int("1" * 64)' 0.4.1 0.4.11
refuses_index "  and so is a digest of 64 digits that is a number" "states no sha256 for"
index_with 't[musl]["sha256"] = [t[musl]["sha256"]]' 0.4.1
refuses_index "  and so is the true digest inside a list" "states no sha256 for"
index_with 'pass' 0.4.1 0.4.11 0.4.11
refuses_index "  and so is a chosen version that the index lists twice" "twice"
index_with 'e[0]["version"] = "0.4.011"' 0.4.1 0.4.11
refuses_index "  and so is one listed twice in two spellings" "twice"
index_with 'e[0]["targets"] = {}' 0.4.11 0.4.11
refuses_index "  and so is one whose second entry has no archive" "twice"
printf '<html>not found</html>\n' >"$ih/releases-bad.json"
refuses_index "  and so is a body that is not JSON" "it is not JSON"
: >"$ih/releases-bad.json"
refuses_index "  and so is an empty body" "it is not JSON"
release_index 0.4.1 | sed '$d' >"$ih/releases-bad.json"
refuses_index "  and so is an index cut off before its last line" "it is not JSON"
{ release_index 0.4.1; echo '{}'; } >"$ih/releases-bad.json"
refuses_index "  and so is an index with text after it" "it is not JSON"
release_index 0.4.1 | sed 's/"format": 1,/"format": 1/' >"$ih/releases-bad.json"
refuses_index "  and so is an index with a comma missing" "it is not JSON"
# Each text below stands where the value of an unknown member does.
printf '%s\n' 'wrong' '1 wrong' '01' '"\q"' '"\q"more"' '"\u12"' '"a	b"' '[1}' '[},{]' '[1,]' '[1,,2]' '[,1]' ': 1' '[1 2]' '["a" "b"]' '{"a"}' '{1: 2}' '{"a": 1,}' '1, "b"' >"$ih/not-json"
while IFS= read -r ih_bad; do
    release_index 0.4.1 | IH_BAD="$ih_bad" python3 -c 'import os, sys
print(sys.stdin.read().replace("\"format\": 1,", "\"format\": 1, \"new\": " + os.environ["IH_BAD"] + ","))' >"$ih/releases-bad.json"
    refuses_index "  and so is an index with \`$ih_bad\` for a value" "it is not JSON"
done <"$ih/not-json"
# What follows the document, or stands inside a string, and is no text of JSON.
# Each index is the one that installs `v0.4.1`, with a few bytes more.
printf '%s\n' '"' '"\' '"a' '\' >"$ih/not-json"
while IFS= read -r ih_bad; do
    { release_index 0.4.1; printf '%s' "$ih_bad"; } >"$ih/releases-bad.json"
    refuses_index "  and so is an index with \`$ih_bad\` as its last bytes" "it is not JSON"
done <"$ih/not-json"
{ release_index 0.4.1 | tr -d '\n'; printf '"'; } >"$ih/releases-bad.json"
refuses_index "  and so is a minified index with a quote as its last byte" "it is not JSON"
# bytes_index FORMAT — the index of `v0.4.1` with a string that no reader knows,
# whose bytes are those that `printf FORMAT` writes.
bytes_index() {
    release_index 0.4.1 >"$ih/releases-bytes.json"
    { printf '{"new": "'; printf "$1"; printf '",'; tail -c +2 "$ih/releases-bytes.json"; } >"$ih/releases-bad.json"
}
for ih_bad in '\000' 'a\000b' '\200' '\277a' '\302' '\302a\251' '\301\277' '\340\237\277' '\342\202' '\355\240\200' '\360\217\277\277' '\361\200\200' '\364\220\200\200' '\365\200\200\200' '\377'; do
    bytes_index "$ih_bad"
    refuses_index "  and so is an index whose string holds the bytes$(printf '%s' "$ih_bad" | tr '\\' ' '), which are no text" "it is not JSON"
done
# A refusal is one line where SIGPIPE is ignored too, as it is in a job of
# GitHub Actions: a program that writes to a reader which has stopped then says
# so on standard error. The defect is at the start and 2 MB follow it, so a
# writer is never done when the reader refuses.
release_index 0.4.1 | IH_BYTES="$ih/releases-bad.json" python3 -c 'import os, sys
text = sys.stdin.read()
for name, defect in (("text", b"wrong "), ("bytes", b"\"\xff\" ")):
    with open(os.environ["IH_BYTES"] + "." + name, "wb") as out:
        out.write(defect + text.encode() + ("\u00e9a" * 700000).encode())'
for ih_bad in text bytes; do
    mv "$ih/releases-bad.json.$ih_bad" "$ih/releases-bad.json"
    refuses_index "  and so is a long index with a defect in its first $ih_bad" "it is not JSON"
    refuses_index "  and the refusal of those $ih_bad is one line where SIGPIPE is ignored" "it is not JSON" ignored
done
# Text outside a string is read 4096 characters at a time, so a word sits at
# every place around that edge here.
index_with 'd["new"] = [True] * 6000 + [-12.5e-3] * 6000; d["deep"] = 1
for _ in range(63): d["deep"] = [d["deep"]]'
same "  and an index with a long run of words, and one nested 64 deep, is read" \
    "0|yes|0|$ih_index $ih_old $ih_old.sha256" "$(install_run Linux x86_64 | cut -d'|' -f1-4)"
index_with 'd["deep"] = 1
for _ in range(64): d["deep"] = [d["deep"]]'
refuses_index "  and one nested 65 deep is refused, as the engine refuses it" "it nests more than 64"
release_index 0.4.1 | sed "s/\"format\": 1,/\"format\": 1, \"new\": $(head -c 9000 /dev/zero | tr '\0' 1),/" >"$ih/releases-bad.json"
refuses_index "  and one with a number of 9000 digits is refused, which keeps the reading linear" "a number of more than 4096 digits"
index_with 'd = [d]'
refuses_index "  and so is a JSON array" "it is not a JSON object"
index_with 'del d["format"]'
refuses_index "  and so is an index that states no format" "it does not state format 1"
for ih_bad in 2 0 '"1"' True 1.0 None; do
    index_with "d['format'] = $ih_bad"
    refuses_index "  and so is an index of format $ih_bad" "it does not state format 1"
done
index_with 'del d["engine"]'
refuses_index "  and so is an index with no engine stream" "it has no engine stream"
index_with 'd["engine"] = {}'
refuses_index "  and so is an engine stream that is no list" "it has no engine stream"
index_with 'e.append("0.4.0")'
refuses_index "  and so is an engine entry that is no object" "an engine entry has no version or no targets"
index_with 'del e[0]["version"]'
refuses_index "  and so is an engine entry with no version" "an engine entry has no version or no targets"
index_with 'del e[0]["targets"]'
refuses_index "  and so is an engine entry with no targets" "an engine entry has no version or no targets"
# A reader that took the wrong type would pass over each entry below, and
# install `v0.4.1` in its place.
index_with 'e[-1]["targets"] = []' 0.4.1 0.4.11
refuses_index "  and so is an engine entry whose targets are a list" "an engine entry has no version or no targets"
index_with 'e[-1]["version"] = 0.5' 0.4.1 0.4.11
refuses_index "  and so is an engine entry whose version is a number" "an engine entry has no version or no targets"
release_index 0.4.1 | sed 's/"version": "0.4.1"/"version": "0.4.1", "version": "0.4.1"/' >"$ih/releases-bad.json"
refuses_index "  and so is an object that states one member twice" "it states one member of an object twice"
# The stub serves the file whatever `--max-filesize` says, as an older curl
# does for a body that states no length.
release_index 0.4.1 >"$ih/releases-bad.json"
ih_size=$(wc -c <"$ih/releases-bad.json" | tr -d ' ')
head -c $((4194305 - ih_size)) /dev/zero | tr '\0' ' ' >>"$ih/releases-bad.json"
refuses_index "  and so is an index one byte past the 4 MiB bound" "it is larger than 4 MiB"
release_index 0.4.1 >"$ih/releases-bad.json"
head -c $((4194304 - ih_size)) /dev/zero | tr '\0' ' ' >>"$ih/releases-bad.json"
same "  and one of exactly 4 MiB is read" \
    "0|yes|0|$ih_index $ih_old $ih_old.sha256" "$(install_run Linux x86_64 | cut -d'|' -f1-4)"
rm "$ih/releases-bad.json"
refuses_index "  and so is an index that does not download" "it did not download"

# What the contract says a reader takes, and what the script passes over. Each
# index lists `v0.4.1` as the highest release in the range for this machine.
# reads_index NAME
reads_index() {
    same "$1" "0|yes|0|$ih_index $ih_old $ih_old.sha256" "$(install_run Linux x86_64 | cut -d'|' -f1-4)"
}
release_index 9.0.0 0.4.2 0.4.1 | python3 -c 'import json, sys; print(json.dumps(json.load(sys.stdin), separators=(",", ":")), end="")' >"$ih/releases-bad.json"
reads_index "the install script reads a minified index"
{ printf '\357\273\277'; release_index 0.4.1; } >"$ih/releases-bad.json"
reads_index "  and one behind a byte order mark"
release_index 0.4.1 | sed 's/$/\r/' >"$ih/releases-bad.json"
reads_index "  and one with Windows line ends"
index_with 'd["engine"] = [dict(reversed(list(x.items()))) for x in e]; d = dict(reversed(list(d.items())))'
reads_index "  and one whose members are in another order, with targets before version"
index_with 's = "\"version\": \"0.4.8\", {[ \\"; n = {"version": "0.4.8", s: [s, {}, [], -1.5e3, True, None]}
d["new"] = n; e[-1]["note"] = s; e[-1]["new"] = [n]; t["new"] = n; t[musl]["new"] = {"sha256": s, "version": "0.4.8", "targets": n}
for name in ("other", "x\"version", "x\"targets"): e[-1][name] = {musl: {"sha256": "2" * 64}}
e[-1]["y\"version"] = "0.4.8"; t[musl]["y\"sha256"] = "2" * 64'
reads_index "  and one with a member it does not know at each level, a string with escaped quotes among them"
bytes_index '\302\200\337\277\340\240\200\341\200\200\354\277\277\355\237\277\356\200\200\357\277\277\360\220\200\200\361\200\200\200\363\277\277\277\364\217\277\277 a\303\251'
reads_index "  and one whose string holds the first and the last character of each length of UTF-8"
# JSON lets a writer put any character as an escape, so a version, a name and a
# digest are read through one. In each index the older release has no escape, so
# a reader that passed over the escaped one would install it.
# escaped_index SED [VERSION...]
escaped_index() {
    ei_sed=$1
    shift
    release_index "$@" | sed "$ei_sed" >"$ih/releases-bad.json"
}
escaped_index 's/"0\.4\.1"/"0.4\\u002e1"/' 0.4.0 0.4.1
reads_index "  and a version written with an escape is the version that it stands for"
escaped_index 's/"0\.4\.1"/"\\u0030\\u002E4\\u002e1"/' 0.4.0 0.4.1
reads_index "  and so is one with several, in either case"
escaped_index 's/"0\.4\.11"/"0.4\\\\u002e11"/' 0.4.1 0.4.11
reads_index "  and an escaped backslash before \`u002e\` is no escape of a dot, so that version is passed over"
escaped_index 's/"version"/"\\u0076ersion"/; s/"targets"/"target\\u0073"/; s/"sha256"/"sha\\u003256"/; s/"engine"/"\\u0065ngine"/; s/"format"/"forma\\u0074"/; s/"x86_64-/"x86\\u005f64-/' 0.4.1
reads_index "  and a member name written with an escape is the name that it stands for"
escaped_index 's/"0\.4\.11"/"0.4.11\\u0026"/' 0.4.1 0.4.11
reads_index "  and an escaped ampersand is an ampersand, so that version is passed over"
release_index 0.4.1 | sed 's/"version": "0.4.1"/"version": "0.4.1", "\\u0076ersion": "0.4.0"/' >"$ih/releases-bad.json"
refuses_index "  and a member stated twice, once with an escape, is refused" "it states one member of an object twice"
release_index 0.4.1 | sed 's/"format": 1,/"format": 1, "a\\u005c": 1, "a\\\\": 1,/' >"$ih/releases-bad.json"
refuses_index "  and so is one whose name ends in a backslash, written in two ways" "it states one member of an object twice"
release_index 0.4.1 | sed 's|"format": 1,|"format": 1, "a\\/": 1, "a/": 1,|' >"$ih/releases-bad.json"
refuses_index "  and so is one whose name ends in a slash, written in two ways" "it states one member of an object twice"
release_index 0.4.1 | sed 's/"format": 1,/"format": 1, "a\\u0022": 1, "a": 1, "a\\\\u0022": 1, "a\\u005cu0022b": 1,/' >"$ih/releases-bad.json"
reads_index "  and names that differ by an escaped quote are different names"
release_index 0.4.1 | sed 's/"format": 1,/"a\\"b": 1, "": 1, "c\\"d": 1, "format": 1,/' >"$ih/releases-bad.json"
reads_index "  and so are the empty name and two that hold a quote, before every member that is read"
# A version of four numbers has no form that a tag has, so it is not a second
# entry of the version that its first three numbers make.
index_with 'e[1]["version"] = "0.4.1.5"' 0.4.1 0.4.11
reads_index "  and a version of four numbers is passed over, and is no second entry of its first three"
# A name that this script reads, at a place where it means nothing.
index_with 't[musl]["format"] = 2; d["packages"]["format"] = 2; e[-1]["format"] = 2'
reads_index "  and one with a member \`format\` at other levels, each of another number"
index_with 'd["x"] = {"engine": [e.pop(1)]}' 0.4.1 0.4.11
reads_index "  and one with a second \`engine\` list inside a member it does not know"
index_with 'del e[1]["targets"][musl]' 0.4.1 0.4.11
r=$(install_run Darwin arm64)
same "  and a release with no archive for this machine is passed over, though another machine has one" \
    "0|yes|0|$ih_index $ih_old $ih_old.sha256" "$(install_run Linux x86_64 | cut -d'|' -f1-4)"
same "  and that other machine gets it" yes \
    "$(printf '%s' "$r" | grep -q 'so this installs v0.4.11' && echo yes || echo no)"
index_with 'e[0]["version"] = " 0.4.8"; e[1]["version"] = "+0.4.8"; e[2]["version"] = "0.4.8/x"; e[3]["version"] = "0.4.8\n"; e[4]["version"] = "0.4.18446744073709551616"' 0.4.11 0.4.11 0.4.11 0.4.11 0.4.11 0.4.1
reads_index "  and a version that is not three plain numbers, or that no range reads, is passed over"
index_with 'del e[0]["targets"][musl]["sha256"]' 0.5.9 0.5.10 0.5.10 0.4.1
reads_index "  and a bad digest or a second entry outside the range changes nothing"
# The index says which release has an archive, so one that does not download is
# a refusal and never a silent older install.
mv "$ih/rel/v0.4.11" "$ih/rel/away"
index_with 'e[0]["targets"] = t' 0.4.11 0.4.1
r=$(install_run Linux x86_64)
mv "$ih/rel/away" "$ih/rel/v0.4.11"
same "  and an archive that the index lists and that does not download is refused, with no older one in its place" \
    "1|no|0|$ih_index https://github.com/headwater-ai/headwater/releases/download/v0.4.11/headwater-v0.4.11-x86_64-unknown-linux-musl.tar.gz" \
    "$(printf '%s' "$r" | cut -d'|' -f1-4)"
# A location in the index is not followed: the address is built from the tag.
index_with 't[musl]["location"] = "https://example.org/other.tar.gz"'
reads_index "  and the location that the index states is not followed"
same "the install script names the address of the index once and the GitHub API nowhere" "1 0" \
    "$(grep -c 'https://headwater\.tools/releases\.json' "$install_script") $(grep -c 'api\.github\.com' "$install_script")"
unset STUB_INDEX IR_CWD

# The awk reading of the range inside the script, against every row of the
# engine's own table, so the script cannot read a range otherwise than the
# engine does. The function is taken out of the script by name and run alone.
sed -n '/^satisfies() {$/,/^}$/p' "$install_script" >"$ih/satisfies.sh"
same "the install script carries the satisfies function this case reads" yes \
    "$([ -s "$ih/satisfies.sh" ] && echo yes || echo no)"
ih_table="$root/engine/crates/resolve/tests/engine-ranges.tsv"
ih_rows=0
ih_wrong=''
while IFS= read -r line; do
    case "$line" in '' | '#'*) continue ;; esac
    ih_rows=$((ih_rows + 1))
    t_range=$(printf '%s' "$line" | cut -f1)
    t_version=$(printf '%s' "$line" | cut -f2)
    t_want=$(printf '%s' "$line" | cut -f3)
    t_got=$(. "$ih/satisfies.sh" && satisfies "$t_range" "$t_version")
    [ "$t_got" = "$t_want" ] || ih_wrong="$ih_wrong [$t_range] [$t_version]: $t_got, the table says $t_want;"
done <"$ih_table"
same "  and it answers every row of engine-ranges.tsv as the engine does ($ih_rows rows)" '' "$ih_wrong"
same "  and the table it read is not empty" yes "$([ "$ih_rows" -ge 20 ] && echo yes || echo no)"

# 11i. The copy button beside the install line runs in the browser only if the
#      page's content policy admits its script, and a policy that does not
#      admit it blocks it in silence: the phone menu of the front page was dead
#      that way, with no build to say so. Each page that carries the
#      `site-script` block must carry the same bytes, and its rule in
#      `site/_headers` must name the sha256 of those bytes, which is the value
#      a browser computes over the text between the tags.
#
# site_script_judge HEADERS PATH PAGE... — ok when every PAGE carries one
# site-script block, all of them are the same bytes, and the rule for each
# PATH (in order) names their hash.
site_script_judge() {
    python3 - "$@" <<'PY'
import base64, hashlib, re, sys
headers, rest = sys.argv[1], sys.argv[2:]
paths, pages = rest[: len(rest) // 2], rest[len(rest) // 2:]
rules, current = {}, None
for line in open(headers, encoding="utf-8"):
    if line.startswith("/"):
        current = line.strip()
    elif current and line.strip().lower().startswith("content-security-policy:"):
        rules[current] = line.split(":", 1)[1]
open_tag = "<script data-headwater=\"site-script\">"
bodies = []
for page in pages:
    found = re.findall(re.escape(open_tag) + r"(.*?)</script>", open(page, encoding="utf-8").read(), re.S)
    if len(found) != 1:
        print("%s carries %d site-script blocks, not one" % (page, len(found)))
        sys.exit()
    bodies.append(found[0])
if len(set(bodies)) != 1:
    print("the site-script blocks differ between %s, so one hash cannot admit both" % " and ".join(pages))
    sys.exit()
digest = "sha256-" + base64.b64encode(hashlib.sha256(bodies[0].encode("utf-8")).digest()).decode()
for path in paths:
    if "\x27%s\x27" % digest not in rules.get(path, ""):
        print("the %s rule does not name %s, so the browser blocks the site script there" % (path, digest))
        sys.exit()
print("ok")
PY
}
same "the site script on the front page and the install page is admitted by each page's content policy" ok \
    "$(site_script_judge "$root/site/_headers" / /install/\* "$site_home" "$site_index")"
same "  and each page's install line carries the copy button, hidden until that script shows it" "yes yes" \
    "$(for p in "$site_home" "$site_index"; do grep -q '<button class="copy" type="button" aria-label="Copy the install command" title="Copy" hidden>' "$p" && printf 'yes ' || printf 'no '; done | sed 's/ $//')"
mkdir -p "$scratch/site/script"
sed 's/const label = button.getAttribute/const label =  button.getAttribute/' "$site_home" >"$scratch/site/script/home.html"
cp "$site_index" "$scratch/site/script/install.html"
apt_planted "  a site script edited on one page and not the other is refused" "$site_home" "$scratch/site/script/home.html" \
    "the site-script blocks differ between $scratch/site/script/home.html and $scratch/site/script/install.html, so one hash cannot admit both" \
    "$(site_script_judge "$root/site/_headers" / /install/\* "$scratch/site/script/home.html" "$scratch/site/script/install.html")"
sed 's/const label = button.getAttribute/const label =  button.getAttribute/' "$site_index" >"$scratch/site/script/install2.html"
ss_new=$(python3 -c '
import base64, hashlib, re, sys
t = open(sys.argv[1], encoding="utf-8").read()
b = re.search(r"<script data-headwater=\"site-script\">(.*?)</script>", t, re.S).group(1)
print("sha256-" + base64.b64encode(hashlib.sha256(b.encode("utf-8")).digest()).decode())
' "$scratch/site/script/home.html")
apt_planted "  a site script edited on both pages with the old hash left in the policy is refused" "$site_index" "$scratch/site/script/install2.html" \
    "the / rule does not name $ss_new, so the browser blocks the site script there" \
    "$(site_script_judge "$root/site/_headers" / /install/\* "$scratch/site/script/home.html" "$scratch/site/script/install2.html")"

# 11j. Each hand-built page has a content policy rule of its own in
#      `site/_headers`. A page with none is served under the `/*` rule, which
#      is the wider policy of the generated half, and no build says so (#2782).
#
# hand_built_rules SITE — one line for each defect, then the pages read.
hand_built_rules() {
    hb_n=0
    for hb_page in "$1"/*/index.html; do
        hb_name=$(basename "$(dirname "$hb_page")")
        hb_n=$((hb_n + 1))
        if ! grep -A1 -xF "/$hb_name/*" "$1/_headers" | grep -q "Content-Security-Policy: default-src 'none';.*style-src 'unsafe-inline';"; then
            echo "/$hb_name/ has no content policy rule of its own"
        fi
    done
    [ "$hb_n" -ge 10 ] || echo "read $hb_n hand-built pages, and 10 is the least it can be"
}
same "each hand-built page below the front page has a content policy rule of its own" "" "$(hand_built_rules "$root/site")"
mkdir -p "$scratch/site/rules"
cp -R "$root/site/." "$scratch/site/rules/"
grep -vxF '/front-matter/*' "$root/site/_headers" >"$scratch/site/rules/_headers"
apt_planted "  a page whose rule is gone is refused" "$root/site/_headers" "$scratch/site/rules/_headers" \
    "/front-matter/ has no content policy rule of its own" "$(hand_built_rules "$scratch/site/rules")"

# 11k. On the four pages a new reader meets first after the front page, a word
#      that only this project uses arrives with its meaning (#2784). The first
#      use of each of the seven words in the page's own prose, headings
#      included, stands in `<strong>` or `<dfn>`, which is where a page glosses
#      a word, and no title or description uses one. A code span, a printed
#      block and a comment are not prose. Whether the gloss is a good one is
#      the reviewer's to read: this holds that there is a place for it.
#
# project_words PAGE... — one line for each defect, then a refusal of fewer
# than four pages, because a list that read nothing has no defect either.
project_words() {
    python3 - "$@" <<'PY'
import os, re, sys
from html.parser import HTMLParser
WORDS = {"taxonomy": "taxonom(?:y|ies)", "kind": "kinds?", "facet": "facets?", "shelf": "shel(?:f|ves)",
         "corpus": "corp(?:us|ora|uses)", "census": "census(?:es)?", "obligation": "obligations?"}
SKIP = {"nav", "pre", "code", "script", "style", "svg"}

class Page(HTMLParser):
    def __init__(self):
        super().__init__()
        self.skip = self.gloss = 0
        self.body = self.title = self.over = False
        self.head, self.description, self.runs = "", "", []
    def handle_starttag(self, tag, attrs):
        a = dict(attrs)
        if tag == "body": self.body = True
        if tag == "title": self.title = True
        if tag == "footer": self.over = True
        if tag == "meta" and a.get("name") == "description": self.description = a.get("content") or ""
        if tag in SKIP: self.skip += 1
        if tag in ("strong", "dfn"): self.gloss += 1
    def handle_endtag(self, tag):
        if tag == "title": self.title = False
        if tag in SKIP: self.skip -= 1
        if tag in ("strong", "dfn"): self.gloss -= 1
    def handle_data(self, data):
        if self.title and not self.body: self.head += data
        if self.body and not self.over and not self.skip: self.runs.append((data, self.gloss > 0))

read = 0
for path in sys.argv[1:]:
    page, name = Page(), os.path.basename(os.path.dirname(path))
    page.feed(open(path, encoding="utf-8").read())
    if len("".join(run for run, _ in page.runs).split()) < 100 or not page.head or not page.description:
        print("/%s/ has no title, no description or no prose to read" % name)
        continue
    read += 1
    for word, forms in WORDS.items():
        pattern = re.compile(r"\b(?:%s)\b" % forms, re.I)
        for place, text in (("title", page.head), ("description", page.description)):
            if pattern.search(text):
                print("/%s/ uses `%s` in its %s" % (name, word, place))
        first = next((gloss for run, gloss in page.runs if pattern.search(run)), True)
        if not first:
            print("/%s/ uses `%s` before it says what the word means" % (name, word))
if read < 4:
    print("read %d pages, and 4 is the least it can be" % read)
PY
}
same "the first use of a project word on each of the four pages is where the page explains it" "" \
    "$(project_words "$root/site/how-it-works/index.html" "$root/site/compare/index.html" "$root/site/tutorial/index.html" "$root/site/install/index.html")"
mkdir -p "$scratch/site/words/compare"
pw_page=$scratch/site/words/compare/index.html
# pw_plant SED — the compare page, which needs none of the words, with one edit.
pw_plant() {
    sed "$1" "$root/site/compare/index.html" >"$pw_page"
    project_words "$root/site/how-it-works/index.html" "$pw_page" "$root/site/tutorial/index.html" "$root/site/install/index.html"
}
pw_out=$(pw_plant 's|</header>|<p>The shelves are checked.</p></header>|')
apt_planted "  a first use with no gloss is refused" "$root/site/compare/index.html" "$pw_page" \
    "/compare/ uses \`shelf\` before it says what the word means" "$pw_out"
pw_out=$(pw_plant 's|</header>|<h2>Two corpora</h2></header>|')
apt_planted "  and so is one in a heading, in the plural" "$root/site/compare/index.html" "$pw_page" \
    "/compare/ uses \`corpus\` before it says what the word means" "$pw_out"
pw_out=$(pw_plant 's|</header>|<p>A <dfn>shelf</dfn> is a folder. Each shelf is checked, and <code>census</code> is a name.</p></header>|; s|<footer>|<footer><p>Each facet.</p>|')
apt_planted "  a glossed first use admits the later ones, and neither a code span nor the footer is a use" "$root/site/compare/index.html" "$pw_page" \
    "" "$pw_out"
pw_out=$(pw_plant 's|<title>|<title>Facets: |')
apt_planted "  a project word in a title is refused" "$root/site/compare/index.html" "$pw_page" \
    "/compare/ uses \`facet\` in its title" "$pw_out"
pw_out=$(pw_plant 's|<meta name="description" content="|&Each kind, |')
apt_planted "  a project word in a description is refused" "$root/site/compare/index.html" "$pw_page" \
    "/compare/ uses \`kind\` in its description" "$pw_out"
same "  and a list that is short of a page is refused" "read 3 pages, and 4 is the least it can be" \
    "$(project_words "$root/site/how-it-works/index.html" "$root/site/compare/index.html" "$root/site/install/index.html" | tail -n 1)"

# 11l. /how-it-works/ prints lines of the published package under the package's
#      own file name. The lines it printed until #2784 were in no such file.
#      Each one is held against the vendored copy, at its own indentation and
#      under the key that holds it there, and a line that ends in `…` is held as
#      far as the mark.
#
# package_quote PAGE PACKAGE — one line for each defect, and then nothing.
package_quote() {
    python3 - "$@" <<'PY'
import html, re, sys
page, package = (open(p, encoding="utf-8").read() for p in sys.argv[1:3])
found = re.search(r'<pre class="[^"]*\bquotes-package\b[^"]*"[^>]*>(.*?)</pre>', page, re.S)
lines = html.unescape(re.sub(r"<[^>]+>", "", found.group(1))) if found else ""

def tree(text):
    """(indentation, text, index of the parent or None) for each line of a YAML text."""
    out, open_keys = [], []
    for line in text.split("\n"):
        if not line.strip() or line.lstrip().startswith("#"):
            continue
        indent = len(line) - len(line.lstrip())
        while open_keys and out[open_keys[-1]][0] >= indent:
            open_keys.pop()
        out.append((indent, " ".join(line.split()), open_keys[-1] if open_keys else None))
        open_keys.append(len(out) - 1)
    return out

quoted, have = tree(lines), tree(package)
if len(quoted) < 3:
    print("the page quotes %d lines of the package, and 3 is the least it can be" % len(quoted))
least = min((q[0] for q in quoted), default=0)
at = []  # for each quoted line, the lines of the package that it can be
for indent, line, parent in quoted:
    cut = line.split("…")[0] if "…" in line else None
    same = {i for i, h in enumerate(have) if (h[1].startswith(cut) if cut else h[1] == line)}
    placed = {i for i in same if have[i][0] == indent and (parent is None or have[i][2] in at[parent])}
    at.append(placed)
    if not same:
        print("the package has no line `%s`" % line)
    elif parent is None and indent > least:
        print("the page prints `%s` under no key" % line)
    elif not placed:
        print("the package has no `%s` %s" % (line, "at that indentation" if parent is None else "under `%s`" % quoted[parent][1]))
PY
}
hw_how=$root/site/how-it-works/index.html
hw_package=$root/.headwater/packages/headwater-standard/taxonomy.yml
same "each line of the package that /how-it-works/ prints is a line of the package" "" "$(package_quote "$hw_how" "$hw_package")"
mkdir -p "$scratch/site/quote"
sed 's/sections: {require: \[Context/sections: [Context/' "$hw_how" >"$scratch/site/quote/edited.html"
apt_planted "  a line that the package does not have is refused" "$hw_how" "$scratch/site/quote/edited.html" \
    "the package has no line \`sections: [Context, Decision, Consequences]}\`" "$(package_quote "$scratch/site/quote/edited.html" "$hw_package")"
sed 's/quotes-package/quoted/' "$hw_how" >"$scratch/site/quote/unmarked.html"
apt_planted "  and a page with no such block is refused, not skipped" "$hw_how" "$scratch/site/quote/unmarked.html" \
    "the page quotes 0 lines of the package, and 3 is the least it can be" "$(package_quote "$scratch/site/quote/unmarked.html" "$hw_package")"
awk '/^ *(<[^>]*>)*sections: \{require: \[Context/ {next} {print} /^ *(<[^>]*>)*governed_document:/ {print "    sections: {require: [Context, Decision, Consequences]}"}' "$hw_how" >"$scratch/site/quote/moved.html"
apt_planted "  a line that stands under another key than its own is refused" "$hw_how" "$scratch/site/quote/moved.html" \
    "the package has no \`sections: {require: [Context, Decision, Consequences]}\` under \`governed_document:\`" "$(package_quote "$scratch/site/quote/moved.html" "$hw_package")"
awk '/^ *(<[^>]*>)*sections: \{require: \[Context/ {next} {print} /<pre class="[^"]*quotes-package/ {print "    sections: {require: [Context, Decision, Consequences]}"}' "$hw_how" >"$scratch/site/quote/orphan.html"
apt_planted "  and so is one that stands ahead of every key" "$hw_how" "$scratch/site/quote/orphan.html" \
    "the page prints \`sections: {require: [Context, Decision, Consequences]}\` under no key" "$(package_quote "$scratch/site/quote/orphan.html" "$hw_package")"
sed 's/^  decisions: {path:/decisions: {path:/; s/^  governed_document:/governed_document:/; s/^    facets: {require/  facets: {require/; s/^  decision:/decision:/; s/^    is_a: gov/  is_a: gov/; s/^    sections: {require: \[Context/  sections: {require: [Context/' "$hw_how" >"$scratch/site/quote/shallow.html"
apt_planted "  and so is a key at another depth than its own" "$hw_how" "$scratch/site/quote/shallow.html" \
    "the package has no \`governed_document:\` at that indentation" "$(package_quote "$scratch/site/quote/shallow.html" "$hw_package" | head -n 1)"
# Three levels, which the page does not print today: `rules:` is under both
# keys of the package, and `require: [Context]` is under the second one only.
printf '%s\n' 'kinds:' '  rules:' '    require: [Title]' 'shelves:' '  rules:' '    require: [Context]' >"$scratch/site/quote/three.yml"
printf '%s\n' '<pre class="quotes-package">shelves:' '  rules:' '    require: [Context]</pre>' >"$scratch/site/quote/three.html"
sed 's/shelves:/kinds:/' "$scratch/site/quote/three.html" >"$scratch/site/quote/grandparent.html"
same "  three levels that stand as the package has them are a quote of it" "" \
    "$(package_quote "$scratch/site/quote/three.html" "$scratch/site/quote/three.yml")"
apt_planted "  and a line whose parent stands under another key is refused" "$scratch/site/quote/three.html" "$scratch/site/quote/grandparent.html" \
    "the package has no \`require: [Context]\` under \`rules:\`" "$(package_quote "$scratch/site/quote/grandparent.html" "$scratch/site/quote/three.yml")"

# 11m. The same for the README, whose text is Markdown (#2784). The first use of
#      a project word is a bold span that holds the word alone, with at most an
#      article: `**taxonomy**`. A word inside a longer bold sentence is not a
#      gloss, so the first use there is refused. Headings and link text are
#      prose. A code block, a code span, an image, a link target and an HTML
#      comment are not. Six of the words are read down to `## License`, whose text is a legal one. `kind` is read down
#      to `## Status`, because "the eleven kinds of task" there is the ordinary
#      word and a fixture above holds it.
#
# readme_words FILE — one line for each defect, and one for a page that lacks a
# heading the reading stops at.
readme_words() {
    python3 - "$1" <<'PY'
import re, sys
WORDS = {"taxonomy": "taxonom(?:y|ies)", "kind": "kinds?", "facet": "facets?", "shelf": "shel(?:f|ves)",
         "corpus": "corp(?:us|ora|uses)", "census": "census(?:es)?", "obligation": "obligations?"}
text = open(sys.argv[1], encoding="utf-8").read()
text = re.sub(r"^[ \t]*(```|~~~).*?^[ \t]*\1[^\n]*$", "", text, flags=re.S | re.M)
text = re.sub(r"<!--.*?-->", "", text, flags=re.S)
text = re.sub(r"(`+)(?!`).*?(?<!`)\1(?!`)", "", text)
text = re.sub(r"!\[[^\]]*\]\([^)]*\)", "", text)
text = re.sub(r"\[([^\]]*)\]\([^)]*\)", r"\1", text)
text = re.sub(r"<https?:[^>]*>", "", text)

def down_to(heading):
    found = re.search(r"^## %s$" % heading, text, re.M)
    if not found:
        print("the page has no `## %s`, where the reading stops" % heading)
        return ""
    return text[:found.start()]

parts = {"Status": down_to("Status"), "License": down_to("License")}
for word, forms in WORDS.items():
    prose = parts["Status" if word == "kind" else "License"]
    first = re.search(r"\b(?:%s)\b" % forms, prose, re.I)
    alone = re.compile(r"(?:an? |the )?(?:%s)" % forms, re.I)
    if first and not any(b.start() < first.start() < b.end() and alone.fullmatch(b.group(1))
                         for b in re.finditer(r"\*\*(\S(?:[^\n]*?\S)?)\*\*", prose)):
        print("the page uses `%s` before it says what the word means" % word)
PY
}
same "the first use of a project word on the README is where the README explains it" "" "$(readme_words "$readme")"
mkdir -p "$scratch/words"
rw_page=$scratch/words/README.md
# rw_plant LINE — the README with LINE planted above its second heading, so that
# LINE holds the first use of a word that the README does not gloss above it.
rw_plant() {
    awk -v line="$1" '/^## / && ++n == 2 { print line; print "" } { print }' "$readme" >"$rw_page"
    readme_words "$rw_page"
}
# rw_case NAME LINE WORD — LINE is refused for WORD, or admitted where WORD is empty.
rw_case() {
    rw_out=$(rw_plant "$2")
    apt_planted "$1" "$readme" "$rw_page" "${3:+the page uses \`$3\` before it says what the word means}" "$rw_out"
}
rw_case "  a first use with no gloss is refused" 'Facets are read.' facet
rw_case "  and so is one in a heading, in the plural" '### Two corpora' corpus
rw_case "  and so is one in the text of a link" '[The shelves](docs/README.md) are folders.' shelf
rw_case "  and so is one inside a bold sentence" '**Each kind is data.**' kind
rw_case "  and so is one that opens a bold sentence" '**Facets are data.**' facet
rw_case "  and so is one between two bold spans" '**One.**census**Two.**' census
rw_case "  and so is a plural of obligation" 'Obligations are read.' obligation
rw_case "  a first use that a gloss follows is refused" 'An obligation is a duty. An **obligation** is one.' obligation
rw_case "  a bold word alone, with its article or without, admits the later ones" 'A folder is **a shelf**, and a field is a **facet**. Shelves and facets.' ""
rw_case "  a code span, an image, a link target and a comment are not a use" \
    'Read `census`, ``a `kind` ``, ![a shelf](x.png), [this](docs/corpus.md) <!-- facet --> and <https://example.invalid/obligation>.' ""
rw_case "  a code span of two backticks can hold one, and is still no use" 'Read `` a ` facet ``.' ""
rw_case "  a line of a block of tildes is not a use" '~~~
each facet
~~~' ""
rw_out=$(rw_plant '```
each facet
```
A list.')
apt_planted "  and neither is a line of a code block" "$readme" "$rw_page" "" "$rw_out"
awk '/^## License$/ { print "Each facet is read, of each kind.\n" } { print } /^## License$/ { print "\nEach shelf is read." }' "$readme" >"$rw_page"
apt_planted "  the reading goes down to the License heading and not past it, and stops at Status for \`kind\`" "$readme" "$rw_page" \
    "the page uses \`facet\` before it says what the word means" "$(readme_words "$rw_page")"
sed 's/^## Status$/## State/; s/^## License$/## Terms/' "$readme" >"$rw_page"
apt_planted "  a page with neither heading is refused, not read as clean" "$readme" "$rw_page" \
    "the page has no \`## Status\`, where the reading stops
the page has no \`## License\`, where the reading stops" "$(readme_words "$rw_page")"

# 11n. The first screen of the README has the one limit of the check and the
#      first command, as the front page of the site has them (#2784). The
#      command is read from the `install run` panel of that page, so the two
#      cannot name different ones, and the limit is a phrase that both hold.
#
# opening_judge README HOME — one line for each defect.
opening_judge() {
    python3 - "$@" <<'PY'
import re, sys
readme, home = (re.sub(r"<!--.*?-->", "", open(p, encoding="utf-8").read(), flags=re.S) for p in sys.argv[1:3])
LIMIT, PROBLEM = "does not read prose for meaning", "\n## What problem this solves\n"
if PROBLEM not in readme:
    print("the page has no `## What problem this solves`, so it has no opening")
opening = " ".join(readme.split(PROBLEM)[0].split()) if PROBLEM in readme else ""
panel = re.search(r'<div class="install run">\s*<div><span class="dim">\$</span>([^<]*)</div>', home)
command = panel.group(1).strip() if panel else ""
if not command:
    print("the front page has no command in its `install run` panel")
elif "`%s`" % command not in opening:
    print("the opening does not name `%s`" % command)
for name, text in (("opening", opening), ("front page", " ".join(home.split()))):
    if LIMIT not in text:
        print("the %s does not say that the check %s" % (name, LIMIT))
PY
}
op_home=$root/site/index.html
op_limit="the opening does not say that the check does not read prose for meaning"
same "the opening of the README has the limit and the first command of the front page" "" "$(opening_judge "$readme" "$op_home")"
sed '1,/^## /s/`headwater survey`/headwater survey/' "$readme" >"$rw_page"
apt_planted "  an opening that has the first command as no code span is refused" "$readme" "$rw_page" \
    "the opening does not name \`headwater survey\`" "$(opening_judge "$rw_page" "$op_home")"
awk '{ l = $0 } /does not read prose for meaning/ { gsub(/does not read prose for meaning/, "reads prose", l) } { print l } END { print "\nIt does not read prose for meaning." }' "$readme" >"$rw_page"
apt_planted "  an opening with no limit is refused, though the limit stands lower on the page" "$readme" "$rw_page" \
    "$op_limit" "$(opening_judge "$rw_page" "$op_home")"
sed 's/does not read prose for meaning/<!-- & -->/' "$readme" >"$rw_page"
apt_planted "  and so is an opening whose limit stands in a comment alone" "$readme" "$rw_page" \
    "$op_limit" "$(opening_judge "$rw_page" "$op_home")"
sed 's/^## What problem this solves$/## Why/' "$readme" >"$rw_page"
apt_planted "  a page with no problem heading is refused, not read to its end" "$readme" "$rw_page" \
    "the page has no \`## What problem this solves\`, so it has no opening
the opening does not name \`headwater survey\`
$op_limit" "$(opening_judge "$rw_page" "$op_home")"
op_page=$scratch/words/home.html
awk '{ gsub(/does not read prose for meaning/, "does not read\n   prose for meaning"); print }' "$op_home" >"$op_page"
apt_planted "  a front page that breaks the line inside the limit still has it" "$op_home" "$op_page" \
    "" "$(opening_judge "$readme" "$op_page")"
sed 's|</span> headwater survey</div>|</span> headwater look</div>|' "$op_home" >"$op_page"
apt_planted "  a front page whose command moved leaves the README behind" "$op_home" "$op_page" \
    "the opening does not name \`headwater look\`" "$(opening_judge "$readme" "$op_page")"
sed 's/class="install run"/class="install"/; s/does not read prose for meaning/<!-- & -->/' "$op_home" >"$op_page"
apt_planted "  and a front page with no such panel, and the limit in a comment alone, is refused" "$op_home" "$op_page" \
    "the front page has no command in its \`install run\` panel
the front page does not say that the check does not read prose for meaning" "$(opening_judge "$readme" "$op_page")"

# 11o. Each hand-built page carries one Google Analytics block, and its content
#      policy must admit that block, the script Google serves and what the
#      script sends (#2388). From 2026-09-06 to 2026-12-27 no policy did, so
#      the tag counted nobody. One hash admits the block on every page, so its
#      bytes are the same on all of them. A page is found by a walk. The hosts
#      of `/*` are read too, because a browser enforces that policy as well,
#      and a hash there would switch its 'unsafe-inline' off, and search on
#      every generated page with it. HW-DR-0205 rules what the block says.
#      `tools/site/check-site-analytics.py` opens the pages in a browser. This
#      case needs none, so it holds on a host that has no browser.
#
# analytics_judge SITE — one line for each defect.
analytics_judge() {
    python3 - "$1" <<'PY'
import base64, hashlib, os, re, sys
site = sys.argv[1]
TAG, COLLECT = "https://www.googletagmanager.com", "https://*.google-analytics.com"
NEEDS = {"script-src": [TAG], "connect-src": [TAG, COLLECT], "img-src": [TAG]}
# The 30 countries of the EEA, the United Kingdom and Switzerland, and the seven
# territories of the EU and of Finland that have a code of their own.
NO_COOKIE = set("AT BE BG HR CY CZ DK EE FI FR DE GR HU IE IT LV LT LU MT NL PL PT RO SK SI ES SE GP GF MQ YT RE MF AX IS LI NO GB CH".split())
rules, current = {}, None
for line in open(os.path.join(site, "_headers"), encoding="utf-8"):
    if line.startswith("/"):
        current = line.strip()
    elif current and line.strip().lower().startswith("content-security-policy:"):
        rules[current] = {d.split()[0]: d.split()[1:] for d in line.split(":", 1)[1].split(";") if d.split()}
blocks = {}
for folder, _, files in sorted(os.walk(site)):
    if "index.html" not in files:
        continue
    page = "/" + os.path.relpath(folder, site).replace(os.sep, "/") + "/"
    page = "/" if page == "/./" else page
    text = open(os.path.join(folder, "index.html"), encoding="utf-8").read()
    asked = re.findall(re.escape('<script async src="' + TAG + "/gtag/js?id=") + r'([^"]*)"></script>', text)
    found = re.findall(r'<script data-headwater="analytics">(.*?)</script>', text, re.S)
    if len(asked) != 1 or len(found) != 1:
        print("%s asks for the tag %d times and carries %d analytics blocks, not one of each" % (page, len(asked), len(found)))
        continue
    blocks[page] = found[0]
    if not re.search(r'<p id="privacy">[^<]*Google Analytics[^<]* cookie ', text):
        print("%s counts a visit and says nothing of the cookie" % page)
    if "gtag('config', '%s'," % asked[0] not in found[0]:
        print("%s asks for the tag of %s and configures another" % (page, asked[0]))
if len(set(blocks.values())) > 1:
    print("the analytics blocks differ, so one hash cannot admit them all")
for page in sorted(blocks):
    rule = page if page == "/" else page + "*"
    said = rules.get(rule, {})
    digest = "'sha256-%s'" % base64.b64encode(hashlib.sha256(blocks[page].encode("utf-8")).digest()).decode()
    if digest not in said.get("script-src", []):
        print("the %s rule does not name %s, so the browser blocks the analytics block there" % (rule, digest))
for rule in ["/*"] + sorted(p if p == "/" else p + "*" for p in blocks):
    for directive, hosts in NEEDS.items():
        for host in hosts:
            if host not in rules.get(rule, {}).get(directive, []):
                print("the %s rule does not admit %s in %s" % (rule, host, directive))
if any(source.startswith("'sha") for source in rules.get("/*", {}).get("script-src", [])):
    print("the /* rule names a hash, so the browser ignores its 'unsafe-inline'")
for block in sorted(set(blocks.values())):
    listed = re.search(r"'analytics_storage': 'denied', 'region': \[([^\]]*)\]", block)
    if set(re.findall(r"'([A-Z]{2})'", listed.group(1) if listed else "")) != NO_COOKIE:
        print("the block does not refuse the cookie in exactly the EEA, the United Kingdom and Switzerland")
    for said in ("'ad_storage': 'denied'", "'ad_user_data': 'denied'", "'ad_personalization': 'denied'", "'analytics_storage': 'granted'",
                 "'allow_google_signals': false", "'allow_ad_personalization_signals': false", "location.hostname === 'headwater.tools'"):
        if said not in block:
            print("the block does not say %s" % said)
    if block.count("consent") != 2:
        print("the block names consent %d times, and the two defaults are all it may say" % block.count("consent"))
    region = re.search(r"gtag\('consent', 'default', \{([^{}]*'region'[^{}]*)\}\);", block)
    if re.findall(r"'(\w+)':", region.group(1) if region else "") != ["analytics_storage", "region"]:
        print("the default for the 32 countries sets more than the cookie")
if len(blocks) < 10:
    print("read %d pages, and 10 is the least it can be" % len(blocks))
PY
}
same "the analytics block of each hand-built page is admitted by its content policy" "" "$(analytics_judge "$root/site")"
mkdir -p "$scratch/site/analytics"
cp -R "$root/site/." "$scratch/site/analytics/"
an_site=$scratch/site/analytics
# an_case NAME FILE SED EXPECTED — one edit to one file of the copy, the first
# line the judge then prints, and the file put back.
an_case() {
    sed "$3" "$root/site/$2" >"$an_site/$2"
    apt_planted "$1" "$root/site/$2" "$an_site/$2" "$4" "$(analytics_judge "$an_site" | head -n 1)"
    cp "$root/site/$2" "$an_site/$2"
}
an_case "  a page with no block is refused" glossary/index.html 's/<script data-headwater="analytics">/<script>/' \
    "/glossary/ asks for the tag 1 times and carries 0 analytics blocks, not one of each"
an_case "  and so is a page that does not ask for the tag" glossary/index.html '/<script async src=/d' \
    "/glossary/ asks for the tag 0 times and carries 1 analytics blocks, not one of each"
an_case "  a page that asks for the tag of another property is refused" ns/index.html 's/gtag\/js?id=G-[A-Z0-9]*/gtag\/js?id=G-OTHER/' \
    "/ns/ asks for the tag of G-OTHER and configures another"
an_case "  a page with no privacy notice is refused" install/index.html '/<p id="privacy">/d' \
    "/install/ counts a visit and says nothing of the cookie"
an_case "  a block edited on one page alone is refused" proof/index.html "s/gtag('js', new Date());/gtag('js',  new Date());/" \
    "the analytics blocks differ, so one hash cannot admit them all"
an_case "  a rule that does not admit the tag host is refused" _headers '/^\/compare\/\*/,/^$/s/script-src https:\/\/www.googletagmanager.com/script-src/' \
    "the /compare/* rule does not admit https://www.googletagmanager.com in script-src"
an_case "  and so is one that leaves it out of the images, where 1 load in 20 needs it" _headers '/^\/compare\/\*/,/^$/s/img-src data: https:\/\/www.googletagmanager.com/img-src data:/' \
    "the /compare/* rule does not admit https://www.googletagmanager.com in img-src"
an_case "  and so is one that leaves it out of the connections, for the same reason" _headers '/^\/compare\/\*/,/^$/s/connect-src https:\/\/www.googletagmanager.com/connect-src/' \
    "the /compare/* rule does not admit https://www.googletagmanager.com in connect-src"
an_case "  and so is a wide rule that does not admit the collect hosts" _headers '/^\/\*$/,/^$/s/ https:\/\/\*\.google-analytics\.com//' \
    "the /* rule does not admit https://*.google-analytics.com in connect-src"
an_case "  a hash in the wide rule is refused, because it stops search" _headers "/^\\/\\*\$/,/^\$/s/'unsafe-inline' https/'unsafe-inline' 'sha256-x' https/" \
    "the /* rule names a hash, so the browser ignores its 'unsafe-inline'"
an_hash=$(grep -A1 -xF '/glossary/*' "$root/site/_headers" | grep -o 'sha256-[A-Za-z0-9+/=]*')
an_case "  a rule with an old hash is refused" _headers '/^\/glossary\/\*/,/^$/s/sha256-[A-Za-z0-9+\/=]*/sha256-old/' \
    "the /glossary/* rule does not name '$an_hash', so the browser blocks the analytics block there"
# an_edit NAME SED EXPECTED — one edit to the block of every page of the copy,
# with the hash in the copy's policy moved to match, so that only what the
# block says is wrong.
an_edit() {
    (cd "$root/site" && find . -name index.html) | while IFS= read -r an_page; do
        sed "/data-headwater=\"analytics\"/,/<\\/script>/$2" "$root/site/$an_page" >"$an_site/$an_page"
    done
    an_new=$(python3 -c '
import base64, hashlib, re, sys
b = re.search(r"<script data-headwater=\"analytics\">(.*?)</script>", open(sys.argv[1], encoding="utf-8").read(), re.S)
print("sha256-" + base64.b64encode(hashlib.sha256(b.group(1).encode("utf-8")).digest()).decode() if b else "")
' "$an_site/index.html")
    sed "s|$an_hash|$an_new|g" "$root/site/_headers" >"$an_site/_headers"
    apt_planted "$1" "$root/site/index.html" "$an_site/index.html" "$3" "$(analytics_judge "$an_site")"
    cp -R "$root/site/." "$an_site/"
}
an_edit "  a block that gives a visitor in one of the 32 countries a cookie is refused" "s/'FR', //" \
    "the block does not refuse the cookie in exactly the EEA, the United Kingdom and Switzerland"
an_edit "  and so is one that gives a visitor in Réunion a cookie" "s/'RE', //" \
    "the block does not refuse the cookie in exactly the EEA, the United Kingdom and Switzerland"
an_edit "  a block that does not grant the cookie elsewhere is refused" "s/, 'analytics_storage': 'granted'//" \
    "the block does not say 'analytics_storage': 'granted'"
an_edit "  a block that lets the advertising signals on is refused" "s/'allow_google_signals': false, //" \
    "the block does not say 'allow_google_signals': false"
an_edit "  a block that counts a visit on another host name is refused" "s/if (location.hostname === 'headwater.tools') //" \
    "the block does not say location.hostname === 'headwater.tools'"
an_edit "  a block that grants the cookie after the two defaults is refused" \
    "s/gtag('js', new Date());/gtag('consent', 'update', {'analytics_storage': 'granted'}); &/" \
    "the block names consent 3 times, and the two defaults are all it may say"
an_edit "  a block that grants an advertising answer in the 32 countries is refused" "s/'GB', 'CH'\]/&, 'ad_user_data': 'granted'/" \
    "the default for the 32 countries sets more than the cookie"

echo
echo "the APT block the page offers, against the job that runs it"

# Group 10 holds what the APT block names and fetches nothing. What holds the
# block itself is `.github/workflows/readme-apt.yml`: it runs the block on a
# clean container of each distribution the page names as its floor, against
# the published repository at `https://headwater.tools/apt`, every day through
# `install-routes.yml` (#1490) and after each release deploys the site
# (#1408). That job cannot run on a pull request,
# because it depends on networks this repository does not own. So this group
# holds, on every push, the two things that would let the job pass while it
# held nothing:
#
#   - the page names a floor the matrix does not run. The page says "Debian N
#     or later and Ubuntu X.Y or later", and each of those two is an `image`
#     of the matrix. A page that raises or lowers its floor without the job,
#     or a job that drops an image, is red.
#   - the job runs something other than the page. Its run step calls
#     `tools/repo/readme-apt-block.sh`, which prints the page's block, and it
#     carries no copy of the block. A copy would stay green after the page
#     changed.
#
# The extractor refuses a page whose paragraph or fence is gone, because
# `sh -e` of an empty script exits 0, and 12d holds that refusal.

apt_block="$root/tools/repo/readme-apt-block.sh"
apt_job="$root/.github/workflows/readme-apt.yml"
# The workflow that schedules this job; a case below points it at a copy.
routes_job="$root/.github/workflows/install-routes.yml"

# readme_apt_floor README — the oldest Debian and the oldest Ubuntu the page
# names, one per line, as `debian:N` and `ubuntu:X.Y`. Nothing when the
# sentence is gone.
readme_apt_floor() {
    sed -n 's/.*The block below runs on Debian \([0-9][0-9]*\) or later and Ubuntu \([0-9][0-9]*\.[0-9][0-9]*\) or later.*/debian:\1\
ubuntu:\2/p' "$1" | head -n 2
}

# readme_apt_images WORKFLOW — every image of a flow-style `image: [...]`
# matrix line, one per line, without quotes.
readme_apt_images() {
    sed -n 's/^[ \t]*image:[ \t]*\[\(.*\)\][ \t]*$/\1/p' "$1" |
        tr ',' '\n' | tr -d "\"' \t" | sed '/^$/d'
}

# readme_apt_judge README WORKFLOW — one line for each defect, and nothing for
# a pair that holds.
readme_apt_judge() {
    if [ ! -f "$2" ]; then
        echo "no workflow runs the APT block: $(basename "$2") is missing"
        return
    fi
    floor=$(readme_apt_floor "$1")
    if [ -z "$floor" ]; then
        echo "the page names no Debian and Ubuntu floor for the APT block"
    fi
    images=$(readme_apt_images "$2")
    if [ -z "$images" ]; then
        echo "$(basename "$2") names no image in a matrix"
    fi
    for img in $floor; do
        if ! printf '%s\n' "$images" | grep -qxF "$img"; then
            echo "$img is the page's floor and not an image of $(basename "$2")"
        fi
    done
    # The steps are read line for line, because a step that is present and
    # cannot fail holds nothing: `|| true`, `continue-on-error`, an `if:`, or a
    # container that is not the matrix image each leaves the job green.
    if ! grep -qE '^ +run: sh tools/repo/readme-apt-block\.sh README\.md > readme-apt-block\.sh$' "$2"; then
        echo "$(basename "$2") does not run tools/repo/readme-apt-block.sh"
    fi
    if ! grep -qE '^ +sh -e readme-apt-block\.sh$' "$2"; then
        echo "$(basename "$2") does not run the printed block under sh -e"
    fi
    if ! grep -qE '^    container: \$\{\{ matrix\.image \}\}$' "$2"; then
        echo "$(basename "$2") does not run each matrix image as its container"
    fi
    if grep -vE '^[ ]*#' "$2" | grep -qE '\|\|[ ]*(true|:)|continue-on-error|^[ ]+if:'; then
        echo "$(basename "$2") has a step or a job that can pass when the block fails"
    fi
    # The steps are the three below and nothing else, comments aside. A fourth
    # step can empty the file between the two, and a line in the run body such
    # as `exit 0` or `set +e` can end the run before the block fails.
    if [ "$(sed -n '/^    steps:/,$p' "$2" | grep -vE '^[ ]*(#|$)' | tr '\n' '|')" != \
        "$(printf '%s\n' '    steps:' '      - uses: actions/checkout@v4' \
            '      - name: Print the block the page shows' \
            '        run: sh tools/repo/readme-apt-block.sh README.md > readme-apt-block.sh' \
            '      - name: Run the block as root on a clean image' \
            '        run: |' \
            '          cat readme-apt-block.sh' \
            '          sh -e readme-apt-block.sh' | tr '\n' '|')" ]; then
        echo "$(basename "$2") has steps other than checkout, extract, and \`sh -e\` of the block"
    fi
    # A matrix `exclude:` or `include:` changes the images the `image:` line names.
    if grep -vE '^[ ]*#' "$2" | grep -qE '^[ ]+(exclude|include):'; then
        echo "$(basename "$2") excludes or adds matrix entries, so its image line is not what it runs"
    fi
    if grep -q 'apt-get install -y headwater' "$2"; then
        echo "$(basename "$2") carries its own copy of the block"
    fi
    # The schedule lives in install-routes.yml, which calls this job and opens
    # an issue when it fails (#1490). A schedule here as well would run the
    # block twice a day, and its own red would open nothing.
    if grep -vE '^[ ]*#' "$2" | grep -qE '^[ ]{2}schedule:'; then
        echo "$(basename "$2") runs on a schedule of its own, so its red opens no issue"
    fi
    if ! grep -vE '^[ ]*#' "$routes_job" 2>/dev/null | grep -qE '^[ ]{2}schedule:' ||
        ! grep -qE '^    uses: \./\.github/workflows/readme-apt\.yml$' "$routes_job" 2>/dev/null; then
        echo "no scheduled workflow calls $(basename "$2"), so nothing finds a distribution that moved"
    fi
}

# readme_apt_caller RELEASE — the `needs:` of the job of RELEASE that calls
# readme-apt.yml, then ` if: <condition>` when that job carries one, or
# nothing when no job calls it. An `if:` could skip the job on every release.
readme_apt_caller() {
    awk '
        function out() { printf "%s", needs; if (cond != "") printf " if: %s", cond; print "" }
        /^  [A-Za-z0-9_-]+:[ \t]*$/ { if (calls) { out(); calls = 0; done = 1; exit } needs = ""; cond = ""; next }
        /^    needs:/ { needs = $0; sub(/^    needs:[ \t]*/, "", needs) }
        /^    if:/ { cond = $0; sub(/^    if:[ \t]*/, "", cond) }
        /^    uses:[ \t]*\.\/\.github\/workflows\/readme-apt\.yml/ { calls = 1 }
        END { if (calls && !done) out() }
    ' "$1"
}

mkdir -p "$scratch/apt-job/provoked"

# 12a. The real page against the real job.
same "the page's APT floor is each an image of readme-apt.yml, and the job runs the page" "" \
    "$(readme_apt_judge "$readme" "$apt_job" | tr '\n' '|' | sed 's/|$//')"
same "  the page names a floor of two, one Debian and one Ubuntu" "2" \
    "$(readme_apt_floor "$readme" | grep -cE '^(debian:[0-9]+|ubuntu:[0-9]+\.[0-9]+)$')"
same "  release.yml calls readme-apt.yml after deploy-site, so each release runs the block against the site it deployed" \
    "deploy-site" "$(readme_apt_caller "$root/.github/workflows/release.yml")"

# 12b. THE DECISIVE CASE. The page raises its Debian floor, and the job does
# not follow.
sed 's/runs on Debian [0-9][0-9]* or later/runs on Debian 13 or later/' "$readme" >"$scratch/apt-job/raised.md"
apt_planted "a page whose floor is Debian 13 and a job that does not run it is red" \
    "$readme" "$scratch/apt-job/raised.md" \
    "debian:13 is the page's floor and not an image of readme-apt.yml" \
    "$(readme_apt_judge "$scratch/apt-job/raised.md" "$apt_job" | tr '\n' '|' | sed 's/|$//')"

# 12b, the other way. The job drops the page's Ubuntu floor.
if [ -f "$apt_job" ]; then
    sed "/^[ \t]*image:[ \t]*\[/s/[\"']ubuntu:20\.04[\"'][ \t]*,\{0,1\}[ \t]*//" "$apt_job" >"$scratch/apt-job/readme-apt.yml"
else
    : >"$scratch/apt-job/readme-apt.yml"
fi
apt_planted "a job that drops ubuntu:20.04 from its matrix is red" \
    "$apt_job" "$scratch/apt-job/readme-apt.yml" \
    "ubuntu:20.04 is the page's floor and not an image of readme-apt.yml" \
    "$(readme_apt_judge "$readme" "$scratch/apt-job/readme-apt.yml" | tr '\n' '|' | sed 's/|$//')"

# 12c. The job inlines the block instead of calling the extractor.
mkdir -p "$scratch/apt-job/inline"
if [ -f "$apt_job" ]; then
    awk -v block="$(sh "$apt_block" "$readme" 2>/dev/null | sed 's/^/          /')" '
        /run:.*sh tools\/repo\/readme-apt-block\.sh/ { sub(/run:.*/, "run: |"); print; print block; next }
        { print }
    ' "$apt_job" >"$scratch/apt-job/inline/readme-apt.yml"
else
    : >"$scratch/apt-job/inline/readme-apt.yml"
fi
apt_planted "a job that inlines the block instead of calling the extractor is red" \
    "$apt_job" "$scratch/apt-job/inline/readme-apt.yml" \
    "readme-apt.yml does not run tools/repo/readme-apt-block.sh|readme-apt.yml has steps other than checkout, extract, and \`sh -e\` of the block|readme-apt.yml carries its own copy of the block" \
    "$(readme_apt_judge "$readme" "$scratch/apt-job/inline/readme-apt.yml" | tr '\n' '|' | sed 's/|$//')"

# 12c, the job that is present and cannot fail. Each arm is one edit to a copy
# of the real job, and each would leave the job green with the block broken.
# readme_apt_provoke NAME SED EXPECTED — the judge on the real page and a copy
# of the job that SED wrote.
readme_apt_provoke() {
    if [ -f "$apt_job" ]; then
        sed "$2" "$apt_job" >"$scratch/apt-job/provoked/readme-apt.yml"
    else
        : >"$scratch/apt-job/provoked/readme-apt.yml"
    fi
    apt_planted "$1" "$apt_job" "$scratch/apt-job/provoked/readme-apt.yml" "$3" \
        "$(readme_apt_judge "$readme" "$scratch/apt-job/provoked/readme-apt.yml" | tr '\n' '|' | sed 's/|$//')"
}
readme_apt_provoke "a job whose run step is \`true\` in place of the block is red" \
    's/^\( *\)sh -e readme-apt-block\.sh$/\1true/' \
    "readme-apt.yml does not run the printed block under sh -e|readme-apt.yml has steps other than checkout, extract, and \`sh -e\` of the block"
readme_apt_provoke "a job that runs the block with \`|| true\` is red" \
    's/^\( *\)sh -e readme-apt-block\.sh$/\1sh -e readme-apt-block.sh || true/' \
    "readme-apt.yml does not run the printed block under sh -e|readme-apt.yml has a step or a job that can pass when the block fails|readme-apt.yml has steps other than checkout, extract, and \`sh -e\` of the block"
readme_apt_provoke "a job that swallows the extractor's refusal with \`|| true\` is red" \
    's/> readme-apt-block\.sh$/> readme-apt-block.sh || true/' \
    "readme-apt.yml does not run tools/repo/readme-apt-block.sh|readme-apt.yml has a step or a job that can pass when the block fails|readme-apt.yml has steps other than checkout, extract, and \`sh -e\` of the block"
readme_apt_provoke "a job whose container is one image and not the matrix image is red" \
    's/^    container: .*/    container: debian:12/' \
    "readme-apt.yml does not run each matrix image as its container"
readme_apt_provoke "a job marked \`continue-on-error\` is red" \
    's/^    timeout-minutes: \(.*\)/    timeout-minutes: \1\
    continue-on-error: true/' \
    "readme-apt.yml has a step or a job that can pass when the block fails"

readme_apt_provoke "a job whose run body exits 0 before the block is red" \
    's/^\( *\)sh -e readme-apt-block\.sh$/\1exit 0\
\1sh -e readme-apt-block.sh/' \
    "readme-apt.yml has steps other than checkout, extract, and \`sh -e\` of the block"
readme_apt_provoke "a job with a step that empties the block before the run is red" \
    's/^      - name: Run the block as root on a clean image$/      - run: : > readme-apt-block.sh\
&/' \
    "readme-apt.yml has steps other than checkout, extract, and \`sh -e\` of the block"
readme_apt_provoke "a job whose matrix excludes ubuntu:20.04 is red" \
    "s/^\\( *\\)image: \\[.*/&\\
\\1exclude:\\
\\1  - image: 'ubuntu:20.04'/" \
    "readme-apt.yml excludes or adds matrix entries, so its image line is not what it runs"
readme_apt_provoke "a job whose run body turns off -e and ends on echo is red" \
    's/^\( *\)sh -e readme-apt-block\.sh$/\1set +e\
\1sh -e readme-apt-block.sh\
\1echo done/' \
    "readme-apt.yml has steps other than checkout, extract, and \`sh -e\` of the block"
# The schedule moved to install-routes.yml (#1490). A schedule put back here
# runs the block twice a day, and its red opens nothing.
readme_apt_provoke "a job with a schedule of its own again is red" \
    's/^on:$/on:\
  schedule:\
    - cron: '"'"'17 6 * * *'"'"'/' \
    "readme-apt.yml runs on a schedule of its own, so its red opens no issue"
# install-routes.yml stops calling this job, and nothing schedules it.
if [ -f "$routes_job" ]; then
    sed 's|^    uses: \./\.github/workflows/readme-apt\.yml$|    uses: ./.github/workflows/readme-apt-old.yml|' \
        "$routes_job" >"$scratch/apt-job/install-routes.yml"
else
    : >"$scratch/apt-job/install-routes.yml"
fi
apt_routes_saved=$routes_job
routes_job="$scratch/apt-job/install-routes.yml"
apt_planted "an install-routes.yml that no longer calls readme-apt.yml is red" \
    "$apt_routes_saved" "$routes_job" \
    "no scheduled workflow calls readme-apt.yml, so nothing finds a distribution that moved" \
    "$(readme_apt_judge "$readme" "$apt_job" | tr '\n' '|' | sed 's/|$//')"
routes_job=$apt_routes_saved

# The release job that calls the workflow, with an `if:` that skips it.
if [ -f "$root/.github/workflows/release.yml" ]; then
    sed 's|^    uses: \./\.github/workflows/readme-apt\.yml|    if: false\
&|' "$root/.github/workflows/release.yml" >"$scratch/apt-job/release.yml"
fi
apt_planted "a release.yml whose readme-apt job carries \`if: false\` is red" \
    "$root/.github/workflows/release.yml" "$scratch/apt-job/release.yml" \
    "deploy-site if: false" "$(readme_apt_caller "$scratch/apt-job/release.yml")"

# 12d. The extractor prints the block the page shows, less `sudo`, and refuses
# a page whose paragraph is gone.
apt_printed=$(sh "$apt_block" "$readme" 2>/dev/null)
same "the extractor prints the page's eight APT lines, first and last as the page has them" \
    "8|apt-get update|headwater --version|0" \
    "$(printf '%s\n' "$apt_printed" | sed -n '$=')|$(printf '%s\n' "$apt_printed" | sed -n 1p)|$(printf '%s\n' "$apt_printed" | sed -n '$p')|$(printf '%s\n' "$apt_printed" | grep -c 'sudo')"
grep -v '^\*\*Install it with apt' "$readme" >"$scratch/apt-job/no-paragraph.md"
if [ -f "$apt_block" ]; then
    sh "$apt_block" "$scratch/apt-job/no-paragraph.md" >"$scratch/apt-job/no-paragraph.out" 2>/dev/null
    apt_refused=$?
else
    : >"$scratch/apt-job/no-paragraph.out"
    apt_refused=0
fi
apt_planted "the extractor on a page with no APT paragraph prints nothing and exits nonzero" \
    "$readme" "$scratch/apt-job/no-paragraph.md" \
    "0|nonzero" \
    "$(wc -c <"$scratch/apt-job/no-paragraph.out" | tr -d ' ')|$([ "$apt_refused" -ne 0 ] && echo nonzero || echo zero)"

# The page with the fence after the APT paragraph removed, through to its
# closing backquotes, and nothing else changed. The next fence on the page is
# another route's, and the extractor must not print it (#1490): a workflow that
# runs it would go green on the cargo block while no APT command ran.
awk '
    !seen && /^\*\*Install it with apt/ { seen = 1; print; next }
    seen == 1 && /^[ \t]*```/ { if (fence) { seen = 2; next } fence = 1; next }
    seen == 1 && fence { next }
    { print }
' "$readme" >"$scratch/apt-job/no-fence.md"
if [ -f "$apt_block" ]; then
    sh "$apt_block" "$scratch/apt-job/no-fence.md" >"$scratch/apt-job/no-fence.out" 2>/dev/null
    apt_refused=$?
else
    : >"$scratch/apt-job/no-fence.out"
    apt_refused=0
fi
apt_planted "the extractor on a page whose APT fence is gone prints nothing and exits nonzero, not the next route's fence" \
    "$readme" "$scratch/apt-job/no-fence.md" \
    "0|nonzero" \
    "$(wc -c <"$scratch/apt-job/no-fence.out" | tr -d ' ')|$([ "$apt_refused" -ne 0 ] && echo nonzero || echo zero)"

# The same page with a paragraph between the APT paragraph and its fence. The
# fence is no longer the paragraph's next block, so the extractor refuses it,
# as `fence()` in `tools/repo/readme-install-block.sh` refuses one.
# Every shape of block counts, not only a line that opens with a letter.
# apt_interposed NAME LINE — the page with LINE as a block between the APT
# paragraph and its fence, refused.
apt_interposed() {
    awk -v line="$2" '
        !seen && /^\*\*Install it with apt/ { seen = 1; print; print ""; print line; next }
        { print }
    ' "$readme" >"$scratch/apt-job/interposed.md"
    if [ -f "$apt_block" ]; then
        sh "$apt_block" "$scratch/apt-job/interposed.md" >"$scratch/apt-job/interposed.out" 2>/dev/null
        apt_refused=$?
    else
        : >"$scratch/apt-job/interposed.out"
        apt_refused=0
    fi
    apt_planted "$1" "$readme" "$scratch/apt-job/interposed.md" \
        "0|nonzero" \
        "$(wc -c <"$scratch/apt-job/interposed.out" | tr -d ' ')|$([ "$apt_refused" -ne 0 ] && echo nonzero || echo zero)"
}
apt_interposed "the extractor refuses a fence that is not the next block after the APT paragraph" \
    "An interposed paragraph."
apt_interposed "  and one after an interposed bold paragraph" "**Note.** An interposed paragraph."
apt_interposed "  and one after an interposed list item" "- an interposed item"
apt_interposed "  and one after an interposed HTML comment" "<!-- an interposed comment -->"
apt_interposed "  and one after an interposed indented line" "    an indented line"
# An indented fence is a fence, as `apt_fence_lines` reads one.
awk '
    !seen && /^\*\*Install it with apt/ { seen = 1; print; next }
    seen == 1 && /^```/ { n++; print "  " $0; if (n == 2) seen = 2; next }
    { print }
' "$readme" >"$scratch/apt-job/indented-fence.md"
apt_planted "the extractor reads an indented APT fence" \
    "$readme" "$scratch/apt-job/indented-fence.md" \
    "8|headwater --version" \
    "$(sh "$apt_block" "$scratch/apt-job/indented-fence.md" 2>/dev/null | awk '{ l = $0 } END { print NR "|" l }')"
# The paragraph is the one that OPENS with the words. A sentence above it that
# names them is not the paragraph.
awk '
    !seen && /^\*\*Install it with apt/ { seen = 1; print "See **Install it with apt** below."; print "" }
    { print }
' "$readme" >"$scratch/apt-job/named-above.md"
apt_planted "the extractor reads the paragraph that opens with the words, not a line that names them" \
    "$readme" "$scratch/apt-job/named-above.md" \
    "8|headwater --version" \
    "$(sh "$apt_block" "$scratch/apt-job/named-above.md" 2>/dev/null | awk '{ l = $0 } END { print NR "|" l }')"
# A second fence straight after the APT fence is not part of it: the extractor
# stops at the APT fence's closing backquotes.
awk '
    !seen && /^\*\*Install it with apt/ { seen = 1 }
    { print }
    seen == 1 && /^[ \t]*```/ { n++; if (n == 2) { print ""; print "```"; print "echo not the apt block"; print "```"; seen = 2 } }
' "$readme" >"$scratch/apt-job/second-fence.md"
apt_planted "the extractor stops at the APT fence's close when another fence follows it" \
    "$readme" "$scratch/apt-job/second-fence.md" \
    "8|headwater --version" \
    "$(sh "$apt_block" "$scratch/apt-job/second-fence.md" 2>/dev/null | awk '{ l = $0 } END { print NR "|" l }')"

# 12e. The page gives Debian 11 a route that works there: the Debian package
# from the release page, installed from its file. The block stops on Debian 11
# at its first install, and no download tool installs there either, so the
# route is the file. The name the page gives is a name the release uploads,
# with `<version>` for the release's own `${version}`.
apt_d11_deb=$(grep '^\*\*Install it with apt' "$readme" |
    sed -n 's/.*`sudo apt-get install \.\/\(headwater_<version>_[a-z0-9]*\.deb\)`.*/\1/p' |
    sed 's/<version>/${version}/')
same "the APT paragraph gives Debian 11 the release's Debian package, installed from its file" \
    "yes" \
    "$([ -n "$apt_d11_deb" ] && release_uploaded_debs "$root/.github/workflows/release.yml" | grep -qxF "$apt_d11_deb" && echo yes || echo "no: \`$apt_d11_deb\`")"

echo
echo "the engine tag the tutorial installs, and how far the page's tag is behind"

# Group 13 reconciles groups 8 and 11 for the ENGINE tag (#1315). The tutorial
# installs the engine in its own words: a download block, a macOS archive name,
# a release-page link and the prose line "This installs version X". Step 9 of
# `docs/process/how-to/cut-a-release.md` moves them, and until this group nothing read
# them, in the Markdown or in the page `tools/site/render-tutorial.py` renders
# from it. Group 8 holds the tutorial's TAXONOMY version only.
#
# 13a holds the tutorial against the README, as group 11 holds the site panel:
# every engine tag in the Markdown and in the rendered page is the tag the
# README downloads and checks out, and the prose line names that version.
#
# 13b asks the clone's tags, as group 8 does, and closes what group 11 leaves
# open. The README's tag is the newest `v<major>.<minor>.<patch>` tag, or the
# one before it. One behind is the window between step 7 of the guide, which
# pushes the tag, and step 9, which moves the install text, so it stays green.
# Two behind is the failure that left `FIXTURE_TAG`'s comment calling v0.4.0 the
# newest release after v0.5.0 was cut. The residue is stated rather than hidden:
# a release that skips step 9 goes red only when the NEXT tag is pushed. A clone
# with no tags is red and says to fetch them; the CI checkout sets `fetch-tags`.
tutorial_md="$root/docs/tutorials/your-first-governed-corpus.md"
tutorial_html="$root/site/tutorial/index.html"
mkdir -p "$scratch/engine-tag"

# engine_tags_of FILE — every engine tag the file names, one per line: the tag
# of each `releases/download/v<x>/` and `releases/tag/v<x>` URL and of each
# `headwater-v<x>-` archive name. A taxonomy URL carries
# `releases/download/taxonomy/`, so it is not read.
engine_tags_of() {
    grep -oE 'releases/(download|tag)/v[0-9][0-9A-Za-z.+-]*|headwater-v[0-9][0-9.]*[0-9]-' "$1" |
        sed -E 's#^releases/(download|tag)/##; s#^headwater-##; s#-$##; s#/.*$##'
}

# installs_versions_of FILE — the version each "This installs version X" line
# names, one per line.
installs_versions_of() {
    grep -oE 'This installs version [0-9][0-9A-Za-z.+-]*[0-9A-Za-z]' "$1" |
        sed 's/^This installs version //'
}

# tutorial_tag_judge FILE PAGE — `ok`, or one line naming what disagrees. The
# tag PAGE downloads and checks out is the one tag FILE may name, and FILE's
# "This installs version" line names it without the `v`.
tutorial_tag_judge() {
    ttj_page=$(download_tag_of "$2")
    ttj_pin=$(pinned_tag_of "$2")
    if [ -z "$ttj_page" ] || [ "$ttj_page" != "$ttj_pin" ]; then
        echo "the page downloads \`${ttj_page:-nothing}\` and checks out \`${ttj_pin:-nothing}\`, so nothing names the tag the tutorial must follow"
        return 0
    fi
    ttj_tags=$(engine_tags_of "$1" | sort -u)
    ttj_says=$(installs_versions_of "$1" | sort -u)
    if [ -z "$ttj_tags" ]; then
        echo "${1#"$root"/} names no engine tag"
    elif [ "$ttj_tags" != "$ttj_page" ]; then
        echo "${1#"$root"/} names $(printf '%s' "$ttj_tags" | tr '\n' ' ') and the page downloads \`$ttj_page\`"
    elif [ -z "$ttj_says" ]; then
        echo "${1#"$root"/} has no \"This installs version\" line"
    elif [ "$ttj_says" != "${ttj_page#v}" ]; then
        echo "${1#"$root"/} says it installs version $(printf '%s' "$ttj_says" | tr '\n' ' ') and the page downloads \`$ttj_page\`"
    else
        echo ok
    fi
}

# engine_release_tags ROOT — the release tags `v<major>.<minor>.<patch>` in
# the clone at ROOT, newest first by version. A pre-release is not a release,
# and it sorts above the release it precedes, so the filter comes before the
# pick, as in `newest_standard_version`.
engine_release_tags() {
    git -C "$1" tag -l 'v*' --sort=-v:refname >"$scratch/engine-tag/tags.txt" 2>/dev/null
    grep -E '^v[0-9]+\.[0-9]+\.[0-9]+$' "$scratch/engine-tag/tags.txt"
}

# engine_pin_judge PIN ROOT — `ok` when PIN is the newest release tag in the
# clone at ROOT or the one before it, or one line saying how far behind it is.
engine_pin_judge() {
    epj_newest=$(engine_release_tags "$2" | sed -n 1p)
    epj_before=$(engine_release_tags "$2" | sed -n 2p)
    if [ -z "$epj_newest" ]; then
        echo "no \`v<major>.<minor>.<patch>\` tag in this clone, so nothing says which release is newest; fetch the tags (\`git fetch --tags\`)"
    elif [ -z "$1" ]; then
        echo "the page pins no tag"
    elif [ "$1" = "$epj_newest" ] || [ "$1" = "$epj_before" ]; then
        echo ok
    else
        echo "the page pins \`$1\`, and the newest release is \`$epj_newest\` with \`${epj_before:-nothing}\` before it; step 9 of docs/process/how-to/cut-a-release.md was skipped"
    fi
}

# 13a. The population: the tutorial and its page each name the engine tag and
#      say which version they install.
more_than "the tutorial names an engine tag" 0 "$(engine_tags_of "$tutorial_md" | wc -l | tr -d ' ')"
more_than "  and its rendered page names one" 0 "$(engine_tags_of "$tutorial_html" | wc -l | tr -d ' ')"

# 13a. The real tutorial and its page against the real README.
same "  the tutorial downloads the release the README downloads, by the README's own reading of a fence" ok \
    "$(site_tag_judge "$tutorial_md" "$readme")"
same "  every engine tag in the tutorial is the README's, and it says it installs that version" ok \
    "$(tutorial_tag_judge "$tutorial_md" "$readme")"
same "  every engine tag in the rendered tutorial is the README's, and it says it installs that version" ok \
    "$(tutorial_tag_judge "$tutorial_html" "$readme")"

# 13a, provoked. The tag is the README's own, so the arms move with it.
engine_tag=$(pinned_tag_of "$readme")
engine_version=${engine_tag#v}
engine_esc=$(printf '%s' "$engine_version" | sed 's/\./\\./g')
sed "s/v$engine_esc/v0.0.1/g; s/installs version $engine_esc/installs version 0.0.1/" \
    "$tutorial_md" >"$scratch/engine-tag/back.md"
same "  a tutorial moved back to another release is refused" \
    "$scratch/engine-tag/back.md names v0.0.1 and the page downloads \`$engine_tag\`" \
    "$(tutorial_tag_judge "$scratch/engine-tag/back.md" "$readme")"
sed "s/installs version $engine_esc/installs version 0.0.1/" "$tutorial_md" >"$scratch/engine-tag/prose.md"
same "  a tutorial whose prose line alone names another version is refused" \
    "$scratch/engine-tag/prose.md says it installs version 0.0.1 and the page downloads \`$engine_tag\`" \
    "$(tutorial_tag_judge "$scratch/engine-tag/prose.md" "$readme")"
# The tutorial names no archive but the one of its block and links no release
# page since #2621, so these two cases plant the mention beside a sentence
# that stays. `grep` holds that each plant landed, because a `sed` that
# matches nothing writes a copy that passes.
sed 's/The archive holds a static build/On macOS on Apple silicon, it is `headwater-v0.0.1-aarch64-apple-darwin.tar.gz`. &/' "$tutorial_md" >"$scratch/engine-tag/mac.md"
same "  the macOS archive name was planted" "1" "$(grep -c 'headwater-v0\.0\.1-aarch64' "$scratch/engine-tag/mac.md")"
same "  a tutorial whose macOS archive name alone names another release is refused" \
    "$scratch/engine-tag/mac.md names v0.0.1 $engine_tag and the page downloads \`$engine_tag\`" \
    "$(tutorial_tag_judge "$scratch/engine-tag/mac.md" "$readme")"
sed 's|The archive holds a static build|Each archive has a checksum file on [the release page](https://github.com/headwater-ai/headwater/releases/tag/v0.0.1). &|' "$tutorial_md" >"$scratch/engine-tag/page.md"
same "  the release-page link was planted" "1" "$(grep -c 'releases/tag/v0\.0\.1' "$scratch/engine-tag/page.md")"
same "  a tutorial whose release-page link alone names another release is refused" \
    "$scratch/engine-tag/page.md names v0.0.1 $engine_tag and the page downloads \`$engine_tag\`" \
    "$(tutorial_tag_judge "$scratch/engine-tag/page.md" "$readme")"
sed "s/v$engine_esc/v0.0.1/g; s/installs version $engine_esc/installs version 0.0.1/" \
    "$tutorial_html" >"$scratch/engine-tag/back.html"
same "  a rendered tutorial moved back to another release is refused" \
    "$scratch/engine-tag/back.html names v0.0.1 and the page downloads \`$engine_tag\`" \
    "$(tutorial_tag_judge "$scratch/engine-tag/back.html" "$readme")"
grep -v 'This installs version' "$tutorial_html" >"$scratch/engine-tag/silent.html"
same "  a rendered tutorial that no longer says which version it installs is refused" \
    "$scratch/engine-tag/silent.html has no \"This installs version\" line" \
    "$(tutorial_tag_judge "$scratch/engine-tag/silent.html" "$readme")"

# 13b. The real README against the real clone's tags.
same "the README's engine tag is the newest release in this clone, or the one before it" ok \
    "$(engine_pin_judge "$engine_tag" "$root")"

# 13b, provoked, against a clone whose tags are chosen here: v1.0.0, v1.0.1
#      and v1.1.0, with a pre-release above them all.
tags="$scratch/engine-tag/order"
git init -q "$tags" >/dev/null 2>&1
git -C "$tags" -c user.name=fixture -c user.email=fixture@example.invalid \
    -c commit.gpgsign=false commit -q --allow-empty -m seed >/dev/null 2>&1
for v in v1.0.0 v1.0.1 v1.1.0 v1.2.0-rc.1 v1.10 taxonomy/headwater-standard/v9.0.0; do
    git -C "$tags" tag "$v" >/dev/null 2>&1
done
same "  a page on the newest release passes" ok "$(engine_pin_judge v1.1.0 "$tags")"
same "  a page one release behind passes, which is the window before step 9" ok "$(engine_pin_judge v1.0.1 "$tags")"
same "  a page two releases behind is refused" \
    "the page pins \`v1.0.0\`, and the newest release is \`v1.1.0\` with \`v1.0.1\` before it; step 9 of docs/process/how-to/cut-a-release.md was skipped" \
    "$(engine_pin_judge v1.0.0 "$tags")"
git clone -q --no-tags --no-checkout "$root" "$scratch/engine-tag/notags" >/dev/null 2>&1
case $(engine_pin_judge "$engine_tag" "$scratch/engine-tag/notags") in
    "no \`v<major>.<minor>.<patch>\` tag in this clone"*"fetch the tags"*)
        pass "  a clone with no tags fails, and says to fetch them" ;;
    *)
        fail "  a clone with no tags fails, and says to fetch them" \
            "got \`$(engine_pin_judge "$engine_tag" "$scratch/engine-tag/notags")\`" ;;
esac

echo
echo "every install route the page documents runs on a schedule, and a failure opens an issue"

# Group 14 (#1490). `.github/workflows/install-routes.yml` runs each install
# route of `## Install` on a clean image every day, ends each
# in `headwater --version`, and opens or updates one issue labeled `bug` when a
# route fails. No pull request runs it, because it depends on networks this
# repository does not own, and HW-PD-0012 rules that such a workflow is held by
# fixtures that read its text. This group holds what would let the schedule
# stay green while a route the page documents broke:
#
#   - THE DECISIVE CASE: a route of the page that no job runs. The population
#     comes from the page: every fence of the section, named by the paragraph
#     before it, and the routes the section states in prose: the archive for
#     each other target (`aarch64-apple-darwin`, `aarch64-unknown-linux-musl`
#     and `x86_64-apple-darwin`) and the Debian 11 file
#     (`apt-get install ./headwater_<version>_...deb`). Each is a route of
#     `tools/repo/readme-install-block.sh`, and a job calls the extractor for
#     it, or calls `readme-apt.yml` for the APT fence. Since #2620 the first
#     fence of the section is the one line that pipes the install script of
#     the site into `sh`, and it is the `installer` route, the tenth.
#   - a failure that opens nothing: the report job needs every route job, hands
#     the script each one's result, runs on `failure()` and may write issues,
#     and no job can pass when its route fails.
#   - the mutants that survived the second verify of PR #1730: a job that runs
#     `headwater --version` and then sets `printed` to the value it expects, a
#     cargo job that sets `want` to `printed` after reading the registry, a
#     `GH_TOKEN` on a step other than the one that runs the issue script, an
#     issue script whose search no longer selects its title, and one that
#     creates under a title it does not search for.
#   - 14f (#1770): the cargo route installs with `--locked`, so it builds with
#     the `Cargo.lock` the crate was published with, and a later release or a
#     yank of a dependency cannot break it. A yank of `zip 5.1.1` broke a fresh
#     resolve on 2026-10-16. The README fence carries the flag, the install
#     page's `#cargo` block is that command, and no adopter page prints the
#     command without the flag anywhere, in a fence or in prose. The pages it
#     counts are the pages of the tree that print the command.
#
# Group 12 holds that `readme-apt.yml` has no schedule of its own and that this
# workflow calls it.

routes_extractor="$root/tools/repo/readme-install-block.sh"
routes_issue="$root/tools/repo/install-route-issue.sh"

# install_routes_needed README EXTRACTOR — one line for each route the page
# documents: the extractor's route, or `unmatched <paragraph>` for a fence
# that no route of the extractor reads, with the paragraph's bold opening.
install_routes_needed() {
    _table=$(sh "$2" --routes 2>/dev/null)
    awk '
        /^## / { section = ($0 == "## Install"); next }
        !section { next }
        /^[ \t]*```/ { if (!fence) print last; fence = !fence; next }
        fence { next }
        /[^ \t]/ { last = $0 }
    ' "$1" | while IFS= read -r _para; do
        _route=$(printf '%s\n' "$_table" | while read -r _name _opener; do
            case $_para in
                "$_opener"*) echo "$_name"; break ;;
            esac
        done)
        if [ -n "$_route" ]; then
            echo "$_route"
        else
            echo "unmatched $(printf '%s\n' "$_para" | sed 's/^\(\*\*[^*]*\*\*\).*/\1/' | cut -c1-80)"
        fi
    done
    _section=$(awk '/^## / { s = ($0 == "## Install"); next } s' "$1")
    if printf '%s\n' "$_section" | grep -q 'aarch64-apple-darwin'; then
        echo archive-macos
    fi
    if printf '%s\n' "$_section" | grep -q 'aarch64-unknown-linux-musl'; then
        echo archive-linux-arm
    fi
    if printf '%s\n' "$_section" | grep -q 'x86_64-apple-darwin'; then
        echo archive-macos-intel
    fi
    if printf '%s\n' "$_section" | grep -q 'apt-get install \./headwater_<version>_'; then
        echo deb-file
    fi
}

# install_routes_jobs WORKFLOW — one line for each job:
# `id|routes|calls-apt|runs-version|is-report|needs|if|issues-write|compares-version|gh-token`,
# with comments skipped. `needs` is read from a flow list on one line.
# `gh-token` is 1 only when the step that runs `install-route-issue.sh` has
# `GH_TOKEN` in its own `env:`, or the job has it in the job's `env:`. A token
# on another step of the job reaches no `gh` the script runs (#1490).
install_routes_jobs() {
    awk '
        function flush_step() {
            if (s_rep && s_tok) tok = 1
            s_rep = 0; s_tok = 0; s_env = 0
        }
        function flush() {
            flush_step()
            if (j_tok && report) tok = 1
            if (id != "") print id "|" routes "|" apt "|" ver "|" report "|" needs "|" cond "|" iw "|" cmp "|" tok
            id = ""; routes = ""; apt = 0; ver = 0; report = 0; needs = ""; cond = ""; iw = 0; cmp = 0; tok = 0
            j_env = 0; j_tok = 0
        }
        /^jobs:[ \t]*$/ { in_jobs = 1; next }
        in_jobs && /^[^ #]/ { flush(); in_jobs = 0 }
        !in_jobs { next }
        /^  [A-Za-z0-9_-]+:[ \t]*$/ { flush(); id = $1; sub(/:$/, "", id); next }
        id == "" || /^[ \t]*#/ { next }
        {
            if ($0 ~ /^      - /) flush_step()
            if ($0 ~ /^    [A-Za-z_-]+:/) j_env = ($0 ~ /^    env:[ \t]*$/)
            if ($0 ~ /^        [A-Za-z_-]+:/) s_env = ($0 ~ /^        env:[ \t]*$/)
            if ($0 ~ /^      - [A-Za-z_-]+:/) s_env = 0
            if (match($0, /sh tools\/repo\/readme-install-block\.sh README\.md [a-z-]+/)) {
                n = split(substr($0, RSTART, RLENGTH), w, " ")
                routes = routes " " w[n]
            }
            if ($0 ~ /^    uses: \.\/\.github\/workflows\/readme-apt\.yml$/) apt = 1
            if ($0 ~ /headwater"? --version/) ver = 1
            if ($0 ~ /if \[ "\$printed" != "[^"]+" \]; then/) cmp = 1
            if ($0 ~ /sh tools\/repo\/install-route-issue\.sh/) { report = 1; s_rep = 1 }
            if ($0 ~ /^    needs:/) {
                needs = $0; sub(/^    needs:[ \t]*/, "", needs)
                gsub(/\[/, "", needs); gsub(/\]/, "", needs); gsub(/ /, "", needs)
            }
            if ($0 ~ /^    if:/) { cond = $0; sub(/^    if:[ \t]*/, "", cond) }
            if ($0 ~ /^      issues: write[ \t]*$/) iw = 1
            if (s_env && $0 ~ /^          GH_TOKEN: \$\{\{ (github\.token|secrets\.GITHUB_TOKEN) \}\}[ \t]*$/) s_tok = 1
            if (j_env && $0 ~ /^      GH_TOKEN: \$\{\{ (github\.token|secrets\.GITHUB_TOKEN) \}\}[ \t]*$/) j_tok = 1
        }
        END { flush() }
    ' "$1"
}

# install_routes_block WORKFLOW JOB — the lines of one job, comments skipped.
install_routes_block() {
    awk -v job="  $2:" '
        $0 == job { s = 1; next }
        s && /^  [A-Za-z0-9_-]+:[ \t]*$/ { exit }
        s && !/^[ \t]*#/
    ' "$1"
}

# install_routes_sets NAME PREFIX — the lines of standard input that set NAME:
# an assignment after PREFIX, a `for NAME in`, or a `read` whose last names
# include NAME.
install_routes_sets() {
    grep -E "${2}$1=|(^|[^A-Za-z0-9_])for[[:blank:]]+$1[[:blank:]]+in([[:blank:]]|;|\$)|${2}(IFS=[^[:blank:]]*[[:blank:]]+)?read([[:blank:]]+-[A-Za-z]+)*([[:blank:]]+[A-Za-z_][A-Za-z0-9_]*)*[[:blank:]]+$1([[:blank:]]|<|;|\$)"
}

# install_routes_compared WORKFLOW JOB — `ok` when the job compares the
# version it printed with a value it read from the page or the registry, and
# fails on a difference. The right-hand side of `if [ "$printed" != "..." ]`
# is followed back through its assignments, at most four, to a line that runs
# the extractor's `release` route, reads `route.sh`, or runs `cargo search
# headwater-cli`. A comparison with `$printed` itself, or with a value typed
# into the job, is `bad`: either passes on any version.
#
# Each hop takes the LAST line before the comparison that sets the variable,
# because that is the value the comparison reads. A line sets it where a
# command starts: at the start of the line, after `;`, `&`, `|`, `(` or `{`,
# after `then`, `do` or `else`, after `eval`, `export`, `local` or
# `readonly` and an optional quote, or after `-e` or `--env` of `docker run`,
# which sets it in the container; and a `for NAME in` or a `read ... NAME`
# sets it too. Text that only names it, such as `echo "printed=$printed"`,
# sets nothing.
#
# The last line that sets `printed` must set it to the `--version` pipe: a
# command substitution, quoted or not, of `headwater ... --version`, stderr
# optionally merged or dropped, into an `awk` that prints one field, with
# nothing after it but a comment. A job that runs the binary and then sets
# `printed` to the expected value compares the expected value with itself
# (#1490).
install_routes_compared() {
    _blk=$(install_routes_block "$1" "$2")
    _line=$(printf '%s\n' "$_blk" | grep -E 'if \[ "\$printed" != "[^"]+" \]; then' | head -n 1)
    [ -n "$_line" ] || { echo bad; return; }
    printf '%s\n' "$_blk" | grep -A1 -F "$_line" | sed -n 2p | grep -qE '&& exit 1$' || { echo bad; return; }
    _before=$(printf '%s\n' "$_blk" | awk -v l="$_line" '$0 == l { exit } { print }')
    _q="'"
    _pre='(^[[:blank:]]*|[;&|(){][[:blank:]]*|(then|do|else|eval|export|local|readonly|-e|--env)[[:blank:]]+["'"$_q"']?)'
    _set=$(printf '%s\n' "$_before" | install_routes_sets printed "$_pre" | tail -n 1)
    # The line opens with the assignment, so nothing before it on the line
    # can guard it or set `printed` first, and its command is one word that
    # names `headwater`, after an optional `env`.
    printf '%s\n' "$_set" | sed -E 's/^[[:blank:]]*((export|local|readonly)[[:blank:]]+)?printed=//; s/[[:blank:]]+#.*$//' |
        grep -qE '^"?\$\((env([[:blank:]]+(-i|[A-Za-z_][A-Za-z0-9_]*=[^[:blank:];&|<>]*))*[[:blank:]]+)?"?[^[:blank:];&|<>"]*headwater"? --version([[:blank:]]+2>(&1|/dev/null))?[[:blank:]]*\|[[:blank:]]*awk[[:blank:]]+('"$_q"'\{[[:blank:]]*print[[:blank:]]+\$(NF|[0-9]+)[[:blank:]]*\}'"$_q"'|"\{[[:blank:]]*print[[:blank:]]+\\\$(NF|[0-9]+)[[:blank:]]*\}")\)"?[[:blank:]]*$' ||
        { echo bad; return; }
    _var=$(printf '%s\n' "$_line" | sed -n 's/.*!= "\$[{]\{0,1\}\([A-Za-z_][A-Za-z0-9_]*\).*/\1/p')
    _hops=0
    while [ "$_hops" -lt 4 ]; do
        if [ -z "$_var" ] || [ "$_var" = printed ]; then
            echo bad
            return
        fi
        _def=$(printf '%s\n' "$_before" | install_routes_sets "$_var" "$_pre" | tail -n 1)
        case $_def in
            "") echo bad; return ;;
            *'readme-install-block.sh README.md release'* | *'route.sh'* | *'cargo search headwater-cli'*)
                echo ok; return ;;
        esac
        _var=$(printf '%s\n' "$_def" | sed -n "s/.*$_var=\"\{0,1\}\\\$[{]\{0,1\}\([A-Za-z_][A-Za-z0-9_]*\).*/\1/p")
        _hops=$((_hops + 1))
    done
    echo bad
}

# install_routes_judge README WORKFLOW EXTRACTOR — one line for each defect,
# and nothing for a set that holds.
install_routes_judge() {
    if [ ! -f "$2" ]; then
        echo "no scheduled workflow runs the install routes: $(basename "$2") is missing"
        return
    fi
    _wf=$(basename "$2")
    _jobs=$(install_routes_jobs "$2")
    # The extractor reads one fence for each route, so a second fence that
    # maps to the same route is a block no job runs.
    install_routes_needed "$1" "$3" | grep -v '^unmatched ' | sort | uniq -d | while IFS= read -r _r; do
        echo "the page has more than one fence for the $_r route, and readme-install-block.sh reads only the first"
    done
    install_routes_needed "$1" "$3" | sort -u | while IFS= read -r _r; do
        case $_r in
            unmatched\ *)
                echo "the page's paragraph \`${_r#unmatched }\` has a fence of commands, and no route of readme-install-block.sh reads it" ;;
            apt)
                printf '%s\n' "$_jobs" | awk -F'|' '$3 == 1 { f = 1 } END { exit !f }' ||
                    echo "the page's apt route is run by no job of $_wf" ;;
            *)
                printf '%s\n' "$_jobs" | awk -F'|' -v r="$_r" '(" " $2 " ") ~ (" " r " ") { f = 1 } END { exit !f }' ||
                    echo "the page's $_r route is run by no job of $_wf" ;;
        esac
    done
    # A route job runs `headwater --version` and compares what it printed with
    # the version its route installs: `--version` alone passes on any version.
    printf '%s\n' "$_jobs" | awk -F'|' '$2 != "" && $4 != 1 { print "the job " $1 " of '"$_wf"' runs a route and never runs headwater --version" }'
    for _id in $(printf '%s\n' "$_jobs" | awk -F'|' '$2 != "" { print $1 }'); do
        [ "$(install_routes_compared "$2" "$_id")" = ok ] ||
            echo "the job $_id of $_wf never compares the version it printed with the one its route installs"
    done
    # The page says the Debian 11 command needs no network, so the job gives
    # its container none and fails on any interface but `lo`.
    if printf '%s\n' "$_jobs" | awk -F'|' '(" " $2 " ") ~ / deb-file / { f = 1 } END { exit !f }'; then
        if ! awk '/^  deb-file:[ \t]*$/ { s = 1; next } s && /^  [A-Za-z0-9_-]+:[ \t]*$/ { s = 0 } s && !/^[ \t]*#/' "$2" |
            grep -qE 'docker run --rm --network none .* debian:11 ' ||
            ! awk '/^  deb-file:[ \t]*$/ { s = 1; next } s && /^  [A-Za-z0-9_-]+:[ \t]*$/ { s = 0 } s && !/^[ \t]*#/' "$2" |
            grep -qF 'if [ "$nets" != "lo " ]; then'; then
            echo "the deb-file job of $_wf does not run debian:11 with no network and check that it has none"
        fi
    fi
    _code=$(grep -vE '^[ ]*#' "$2")
    if ! printf '%s\n' "$_code" | grep -qE '^  schedule:' || ! printf '%s\n' "$_code" | grep -qE "^    - cron: '[^']+'$"; then
        echo "$_wf runs on no schedule"
    fi
    if printf '%s\n' "$_code" | grep -qE '^  (pull_request|pull_request_target|push):'; then
        echo "$_wf runs on a push or a pull request, and a route that fails there is not a defect of the change"
    fi
    if printf '%s\n' "$_code" | grep -qE '\|\|[ ]*(true|:)|continue-on-error'; then
        echo "$_wf has a step or a job that can pass when its route fails"
    fi
    # A skipped job is not a failed one, so `if: failure()` of the report job
    # opens no issue for it. A job with an `if:`, or a step with one, can skip
    # its route and leave the run green. The report job is the one job that
    # needs an `if:` of its own, and the check below holds it to `failure()`.
    # A step of it needs none.
    printf '%s\n' "$_code" | awk -v wf="$_wf" '
        /^jobs:/ { on = 1; next }
        on && /^  [A-Za-z0-9_-]+:[ \t]*$/ { id = $1; sub(/:$/, "", id); next }
        !on || !/^ +(- +)?["\047]?if["\047]?[ \t]*:/ { next }
        id == "report" && /^    [^ -]/ { next }
        !said[id]++ {
            if (id == "report") print "a step of the report job of " wf " has an `if:`, and a skipped report opens no issue"
            else print "the job " id " of " wf " has an `if:`, and a skipped route opens no issue"
        }'
    if printf '%s\n' "$_code" | grep -qE 'runs-on:.*self-hosted'; then
        echo "$_wf runs on the self-hosted runner, where a scheduled job competes with the merge queue"
    fi
    _report=$(printf '%s\n' "$_jobs" | awk -F'|' '$5 == 1')
    if [ "$(printf '%s\n' "$_report" | grep -c .)" -ne 1 ]; then
        echo "no one job of $_wf runs tools/repo/install-route-issue.sh"
        return
    fi
    _rid=${_report%%|*}
    _needs=$(printf '%s\n' "$_report" | cut -d'|' -f6)
    [ "$(printf '%s\n' "$_report" | cut -d'|' -f7)" = "failure()" ] ||
        echo "the report job of $_wf does not run on failure()"
    [ "$(printf '%s\n' "$_report" | cut -d'|' -f8)" = 1 ] ||
        echo "the report job of $_wf cannot write issues"
    # The stub `gh` of 14e needs no token, so this line is what holds the
    # report job's own: without it the live `gh` files nothing.
    [ "$(printf '%s\n' "$_report" | cut -d'|' -f10)" = 1 ] ||
        echo "the report job of $_wf hands gh no GH_TOKEN"
    for _id in $(printf '%s\n' "$_jobs" | cut -d'|' -f1); do
        [ "$_id" = "$_rid" ] && continue
        case ",$_needs," in
            *",$_id,"*) ;;
            *) echo "the report job of $_wf does not need $_id, so its failure opens no issue" ;;
        esac
        grep -qF "$_id=\${{ needs.$_id.result }}" "$2" ||
            echo "the report job of $_wf does not hand install-route-issue.sh the result of $_id"
    done
}

mkdir -p "$scratch/routes"

# routes_joined — the judge's lines on standard input, joined by `|`.
routes_joined() {
    tr '\n' '|' | sed 's/|$//'
}

# 14a. The real page against the real workflow.
same "every install route of the page is a job of install-routes.yml, and a failure opens an issue" "" \
    "$(install_routes_judge "$readme" "$routes_job" "$routes_extractor" | routes_joined)"
routes_count=$(install_routes_needed "$readme" "$routes_extractor" | grep -vc '^unmatched ')
more_than "  the page documents more than four install routes" 4 "$routes_count"
same "  the routes the page documents are the ten the extractor reads" \
    "apt archive archive-linux-arm archive-macos archive-macos-intel cargo deb-file installer source windows" \
    "$(install_routes_needed "$readme" "$routes_extractor" | sort | tr '\n' ' ' | sed 's/ $//')"

# 14a, the one-line installer (#2620). The tenth route is the first fence of
# the section. Its job is deleted here, and then its fence is given a paragraph
# that no route reads, so each half of the pair is seen to be read.
if [ -f "$routes_job" ]; then
    awk '/^  installer:[ \t]*$/ { skip = 1; next } skip && /^  [A-Za-z0-9_-]+:[ \t]*$/ { skip = 0 } !skip' \
        "$routes_job" >"$scratch/routes/no-installer.yml"
else
    : >"$scratch/routes/no-installer.yml"
fi
apt_planted "  a workflow with the installer job deleted is red, and names the installer route" \
    "$routes_job" "$scratch/routes/no-installer.yml" \
    "the page's installer route is run by no job of no-installer.yml" \
    "$(install_routes_judge "$readme" "$scratch/routes/no-installer.yml" "$routes_extractor" | routes_joined)"
sed 's/^\*\*One line installs the binary/**A script installs the binary/' "$readme" >"$scratch/routes/installer-renamed.md"
apt_planted "  a page whose one-line fence stands under a paragraph that no route reads is red, and names it" \
    "$readme" "$scratch/routes/installer-renamed.md" \
    "the page's paragraph \`**A script installs the binary on Linux and macOS, on x86_64 and ARM.**\` has a fence of commands, and no route of readme-install-block.sh reads it" \
    "$(install_routes_judge "$scratch/routes/installer-renamed.md" "$routes_job" "$routes_extractor" | routes_joined)"
# The job runs the line with HOME set to a directory it has just made, and it
# compares the version with the release route, because the line names no tag.
same "  the installer job sets an empty home before it runs the line, and reads the release route" \
    "home line release" \
    "$(install_routes_block "$routes_job" installer | awk '
        /readme-install-block\.sh README\.md release\)/ { r = "release" }
        /^ *export HOME="\$RUNNER_TEMP\/home"$/ { h = "home" }
        /^ *sh -e "\$route"$/ { if (h != "") l = "line" }
        END { print h, l, r }')"

# 14b. THE DECISIVE CASE. A copy of the workflow with the cargo job deleted.
if [ -f "$routes_job" ]; then
    awk '/^  cargo:[ \t]*$/ { skip = 1; next } skip && /^  [A-Za-z0-9_-]+:[ \t]*$/ { skip = 0 } !skip' \
        "$routes_job" >"$scratch/routes/no-cargo.yml"
else
    : >"$scratch/routes/no-cargo.yml"
fi
apt_planted "a workflow with the cargo job deleted is red, and names the cargo route" \
    "$routes_job" "$scratch/routes/no-cargo.yml" \
    "the page's cargo route is run by no job of no-cargo.yml" \
    "$(install_routes_judge "$readme" "$scratch/routes/no-cargo.yml" "$routes_extractor" | routes_joined)"

# 14b, the page side. A fifth fenced install paragraph that no route reads.
awk '/^## Status$/ { print "**Install it with Homebrew.** A tap carries the formula."; print ""; print "```"; print "brew install headwater"; print "```"; print "" } { print }' \
    "$readme" >"$scratch/routes/homebrew.md"
apt_planted "a page with a fifth fenced install paragraph that no route reads is red, and names it" \
    "$readme" "$scratch/routes/homebrew.md" \
    "the page's paragraph \`**Install it with Homebrew.**\` has a fence of commands, and no route of readme-install-block.sh reads it" \
    "$(install_routes_judge "$scratch/routes/homebrew.md" "$routes_job" "$routes_extractor" | routes_joined)"

# 14b, a second fence for one route: a paragraph whose opening words match
# the archive route's, with a fence of its own.
awk '/^## Status$/ { print "**Download the binary for Windows.** The archive is a zip."; print ""; print "```"; print "curl -fsSLO https://example.invalid/headwater.zip"; print "```"; print "" } { print }' \
    "$readme" >"$scratch/routes/second-archive.md"
apt_planted "a page with a second fence for the archive route is red, and names it" \
    "$readme" "$scratch/routes/second-archive.md" \
    "the page has more than one fence for the archive route, and readme-install-block.sh reads only the first" \
    "$(install_routes_judge "$scratch/routes/second-archive.md" "$routes_job" "$routes_extractor" | routes_joined)"

# 14b, the prose routes. The macOS job deleted, and the Debian 11 file job.
if [ -f "$routes_job" ]; then
    awk '/^  (archive-macos|deb-file):[ \t]*$/ { skip = 1; next } skip && /^  [A-Za-z0-9_-]+:[ \t]*$/ { skip = 0 } !skip' \
        "$routes_job" >"$scratch/routes/no-prose.yml"
else
    : >"$scratch/routes/no-prose.yml"
fi
apt_planted "a workflow without the macOS and Debian 11 jobs is red, and names both routes" \
    "$routes_job" "$scratch/routes/no-prose.yml" \
    "the page's archive-macos route is run by no job of no-prose.yml|the page's deb-file route is run by no job of no-prose.yml" \
    "$(install_routes_judge "$readme" "$scratch/routes/no-prose.yml" "$routes_extractor" | routes_joined)"

# 14b, the routes #1601 slice 4 adds: the ARM Linux and Intel macOS archives,
# which the page states in prose, and the Windows PowerShell fence.
if [ -f "$routes_job" ]; then
    awk '/^  (archive-linux-arm|archive-macos-intel|windows):[ \t]*$/ { skip = 1; next } skip && /^  [A-Za-z0-9_-]+:[ \t]*$/ { skip = 0 } !skip' \
        "$routes_job" >"$scratch/routes/no-new.yml"
else
    : >"$scratch/routes/no-new.yml"
fi
apt_planted "a workflow without the ARM Linux, Intel macOS and Windows jobs is red, and names the three routes" \
    "$routes_job" "$scratch/routes/no-new.yml" \
    "the page's archive-linux-arm route is run by no job of no-new.yml|the page's archive-macos-intel route is run by no job of no-new.yml|the page's windows route is run by no job of no-new.yml" \
    "$(install_routes_judge "$readme" "$scratch/routes/no-new.yml" "$routes_extractor" | routes_joined)"

# 14c. The report job, provoked. Each arm is one edit to a copy of the real
# workflow, and each would leave a failed route with no issue.
# install_routes_provoke NAME SED EXPECTED
install_routes_provoke() {
    if [ -f "$routes_job" ]; then
        sed "$2" "$routes_job" >"$scratch/routes/install-routes.yml"
    else
        : >"$scratch/routes/install-routes.yml"
    fi
    apt_planted "$1" "$routes_job" "$scratch/routes/install-routes.yml" "$3" \
        "$(install_routes_judge "$readme" "$scratch/routes/install-routes.yml" "$routes_extractor" | routes_joined)"
}
install_routes_provoke "a report job that does not need the source job is red" \
    '/^    needs: \[/s/, *source//' \
    "the report job of install-routes.yml does not need source, so its failure opens no issue"
install_routes_provoke "a report job that does not hand over the cargo result is red" \
    '/cargo=\${{ needs\.cargo\.result }}/s/cargo=\${{ needs\.cargo\.result }} *//' \
    "the report job of install-routes.yml does not hand install-route-issue.sh the result of cargo"
install_routes_provoke "a report job that runs on always() is red" \
    's/^    if: failure()$/    if: always()/' \
    "the report job of install-routes.yml does not run on failure()"
# #2620, from the last verify of PR #2712. A route job that an `if:` skips
# never fails, so no issue opens for it.
install_routes_provoke "an installer job that carries if: false is red" \
    '/^  installer:$/a\
    if: false' \
    "the job installer of install-routes.yml has an \`if:\`, and a skipped route opens no issue"
install_routes_provoke "an archive job that carries if: false is red" \
    '/^  archive:$/a\
    if: false' \
    "the job archive of install-routes.yml has an \`if:\`, and a skipped route opens no issue"
install_routes_provoke "an installer job whose steps each carry if: false is red" \
    '/^  installer:$/,/^  archive:$/s/^      - name: .*$/&\
        if: false/' \
    "the job installer of install-routes.yml has an \`if:\`, and a skipped route opens no issue"
install_routes_provoke "an installer job whose steps each open with - if: false is red" \
    '/^  installer:$/,/^  archive:$/s/^      - name: \(.*\)$/      - if: false\
        name: \1/' \
    "the job installer of install-routes.yml has an \`if:\`, and a skipped route opens no issue"
install_routes_provoke "a report job whose step carries if: false is red" \
    '/^  report:$/,$s/^      - name: .*$/&\
        if: false/' \
    "a step of the report job of install-routes.yml has an \`if:\`, and a skipped report opens no issue"
install_routes_provoke "a report job that hands gh no token is red" \
    '/^          GH_TOKEN: /d' \
    "the report job of install-routes.yml hands gh no GH_TOKEN"
install_routes_provoke "an archive job that compares the version with itself is red" \
    '/^  archive:$/,/^  [a-z-]*:$/s/if \[ "\$printed" != "\${tag#v}" \]; then/if [ "$printed" != "$printed" ]; then/' \
    "the job archive of install-routes.yml never compares the version it printed with the one its route installs"
install_routes_provoke "a source job that compares the version with a typed value is red" \
    '/^  source:$/,/^  [a-z-]*:$/s/^\( *\)tag=\$(sed .*/\1tag=v0.5.0/' \
    "the job source of install-routes.yml never compares the version it printed with the one its route installs"
install_routes_provoke "a Debian 11 job that compares with its own printed value is red" \
    's/if \[ "\$printed" != "\$WANT" \]; then/if [ "$printed" != "$printed" ]; then/' \
    "the job deb-file of install-routes.yml never compares the version it printed with the one its route installs"
install_routes_provoke "a cargo job whose comparison exits 0 is red" \
    '/^  cargo:$/,/^  [a-z-]*:$/s/installed binary prints .\$printed.\(.*\) && exit 1$/installed binary prints \1 \&\& exit 0/' \
    "the job cargo of install-routes.yml never compares the version it printed with the one its route installs"
install_routes_provoke "a report job that cannot write issues is red" \
    's/^      issues: write$/      issues: read/' \
    "the report job of install-routes.yml cannot write issues"
install_routes_provoke "a route job marked continue-on-error is red" \
    's/^\(    timeout-minutes: .*\)$/\1\
    continue-on-error: true/' \
    "install-routes.yml has a step or a job that can pass when its route fails"
install_routes_provoke "a route job whose run ends in || true is red" \
    's/^\( *\)sh -e route\.sh$/\1sh -e route.sh || true/' \
    "install-routes.yml has a step or a job that can pass when its route fails"
install_routes_provoke "a workflow with no schedule is red" \
    '/^  schedule:$/,/^    - cron:/d' \
    "install-routes.yml runs on no schedule"
install_routes_provoke "a workflow that also runs on pull_request is red" \
    's/^  workflow_dispatch:$/  workflow_dispatch:\
  pull_request:/' \
    "install-routes.yml runs on a push or a pull request, and a route that fails there is not a defect of the change"
install_routes_provoke "a workflow on the self-hosted runner is red" \
    '0,/^    runs-on: ubuntu-24.04$/s//    runs-on: self-hosted/' \
    "install-routes.yml runs on the self-hosted runner, where a scheduled job competes with the merge queue"
install_routes_provoke "a route job that never runs headwater --version is red" \
    '/^  source:$/,/^  [a-z-]*:$/s/headwater" --version/headwater" --help/' \
    "the job source of install-routes.yml runs a route and never runs headwater --version|the job source of install-routes.yml never compares the version it printed with the one its route installs"
install_routes_provoke "a route job that prints the version and never compares it is red" \
    '/^  cargo:$/,/^  [a-z-]*:$/{/if \[ "\$printed" != /,/^ *fi$/d;}' \
    "the job cargo of install-routes.yml never compares the version it printed with the one its route installs"
install_routes_provoke "a Debian 11 job whose container has the network is red" \
    's/docker run --rm --network none /docker run --rm /' \
    "the deb-file job of install-routes.yml does not run debian:11 with no network and check that it has none"
install_routes_provoke "a Debian 11 job that never checks its container has no network is red" \
    '/^  deb-file:$/,/^  [a-z-]*:$/{/if \[ "\$nets" != "lo " \]; then/,/^ *fi$/d;}' \
    "the deb-file job of install-routes.yml does not run debian:11 with no network and check that it has none"
# The five mutants that survived the second verify of PR #1730 (#1490). Each
# keeps the comparison line as it is and breaks what feeds it.
install_routes_provoke "an archive job that runs headwater --version and then sets printed to the tag is red" \
    '/^  archive:$/,/^  [a-z-]*:$/s/^\( *\)printed=\$("\$HOME\/\.local\/bin\/headwater" --version.*$/&\
\1printed=${tag#v}/' \
    "the job archive of install-routes.yml never compares the version it printed with the one its route installs"
install_routes_provoke "a Debian 11 job that runs headwater --version and then sets printed to WANT is red" \
    '/^  deb-file:$/,/^  [a-z-]*:$/s/^\( *\)printed=\$(headwater --version.*$/&\
\1printed=$WANT/' \
    "the job deb-file of install-routes.yml never compares the version it printed with the one its route installs"
install_routes_provoke "a cargo job that sets want to printed after the registry read is red" \
    '/^  cargo:$/,/^  [a-z-]*:$/s/^\( *printed=\$(.*--version.*\)$/\1;want="$printed"/' \
    "the job cargo of install-routes.yml never compares the version it printed with the one its route installs"
install_routes_provoke "a report job whose GH_TOKEN is on the checkout step and not the step that runs the script is red" \
    '/^  report:$/,${
/^        env:$/d
/^          GH_TOKEN: /d
s/^      - uses: actions\/checkout@v4$/&\
        env:\
          GH_TOKEN: ${{ github.token }}/
}' \
    "the report job of install-routes.yml hands gh no GH_TOKEN"
install_routes_provoke "a report job whose GH_TOKEN is under a key of the step other than env is red" \
    '/^  report:$/,$s/^        env:$/        with:/' \
    "the report job of install-routes.yml hands gh no GH_TOKEN"
# What runs after the comparison is not what it compared.
install_routes_provoke "an archive job that sets printed to the tag before the comparison and runs --version only after it is red" \
    '/^  archive:$/,/^  [a-z-]*:$/{
/^ *printed=\$("\$HOME\/\.local\/bin\/headwater" --version/{
h
s/^\( *\)printed=.*$/\1printed=${tag#v}/
}
/echo "the archive block installs/{
x
p
x
}
}' \
    "the job archive of install-routes.yml never compares the version it printed with the one its route installs"
# The mutants of the first verify of PR #1752: the same classes, written so a
# prefix of `;` or a space does not find them. Each assignment counts after any
# character that cannot end a shell name, and the last `printed=` is the
# `--version` pipe and nothing else.
install_routes_provoke "an archive job whose printed runs --version into /dev/null and echoes the tag is red" \
    '/^  archive:$/,/^  [a-z-]*:$/s/--version | awk .{print \$NF}.)/--version >\/dev\/null; echo "${tag#v}")/' \
    "the job archive of install-routes.yml never compares the version it printed with the one its route installs"
install_routes_provoke "an archive job that sets printed to the tag after && is red" \
    '/^  archive:$/,/^  [a-z-]*:$/s/^\( *\)printed=\$("\$HOME\/\.local\/bin\/headwater" --version.*$/&\
\1[ -n "$printed" ]\&\&printed=${tag#v}/' \
    "the job archive of install-routes.yml never compares the version it printed with the one its route installs"
install_routes_provoke "an archive job that sets printed to the tag after a tab is red" \
    '/^  archive:$/,/^  [a-z-]*:$/s/^\( *\)printed=\$("\$HOME\/\.local\/bin\/headwater" --version.*$/&\
\1	printed=${tag#v}/' \
    "the job archive of install-routes.yml never compares the version it printed with the one its route installs"
install_routes_provoke "a Debian 11 job whose printed runs --version into /dev/null and echoes WANT is red" \
    '/^  deb-file:$/,/^  [a-z-]*:$/s/--version | awk "{print \\\$NF}")/--version >\/dev\/null; echo "$WANT")/' \
    "the job deb-file of install-routes.yml never compares the version it printed with the one its route installs"
install_routes_provoke "an archive job whose --version pipe ends the step with && exit 0 is red" \
    '/^  archive:$/,/^  [a-z-]*:$/s/^\( *printed=\$("\$HOME\/\.local\/bin\/headwater" --version.*\)$/\1 \&\& exit 0/' \
    "the job archive of install-routes.yml never compares the version it printed with the one its route installs"
install_routes_provoke "a cargo job that sets want to printed after && is red" \
    '/^  cargo:$/,/^  [a-z-]*:$/s/^\( *printed=\$(.*--version.*\)$/\1\&\&want="$printed"/' \
    "the job cargo of install-routes.yml never compares the version it printed with the one its route installs"
install_routes_provoke "a cargo job that sets want to printed through eval is red" \
    '/^  cargo:$/,/^  [a-z-]*:$/s/^\( *\)\(printed=\$(.*--version.*\)$/&\
\1eval "want=\\$printed"/' \
    "the job cargo of install-routes.yml never compares the version it printed with the one its route installs"
# Correct edits stay green: the judge reads an assignment only where a command
# starts, and the `--version` pipe in the forms a person writes it.
install_routes_provoke "an archive job that echoes printed=\$printed after the pipe is green" \
    '/^  archive:$/,/^  [a-z-]*:$/s/^\( *\)printed=\$("\$HOME\/\.local\/bin\/headwater" --version.*$/&\
\1echo "printed=$printed"/' \
    ""
install_routes_provoke "an archive job whose pipe is quoted is green" \
    '/^  archive:$/,/^  [a-z-]*:$/s/^\( *\)printed=\(\$("\$HOME\/\.local\/bin\/headwater" --version.*)\)$/\1printed="\2"/' \
    ""
install_routes_provoke "an archive job whose --version also reads stderr is green" \
    '/^  archive:$/,/^  [a-z-]*:$/s/\(printed=\$("\$HOME\/\.local\/bin\/headwater" --version\) |/\1 2>\&1 |/' \
    ""
install_routes_provoke "an archive job whose awk program has spaces is green" \
    '/^  archive:$/,/^  [a-z-]*:$/s/\(printed=\$(.*\){print \$NF}/\1{ print $NF }/' \
    ""
install_routes_provoke "an archive job whose pipe line ends in a comment is green" \
    '/^  archive:$/,/^  [a-z-]*:$/s/^\( *printed=\$("\$HOME\/\.local\/bin\/headwater" --version.*\)$/\1  # the version the binary prints/' \
    ""
# Every other way a shell sets a variable, after the pipe, is red.
install_routes_provoke "an archive job that sets printed through a for loop is red" \
    '/^  archive:$/,/^  [a-z-]*:$/s/^\( *\)printed=\$("\$HOME\/\.local\/bin\/headwater" --version.*$/&\
\1for printed in "${tag#v}"; do :; done/' \
    "the job archive of install-routes.yml never compares the version it printed with the one its route installs"
install_routes_provoke "an archive job that sets printed through read is red" \
    '/^  archive:$/,/^  [a-z-]*:$/s/^\( *\)printed=\$("\$HOME\/\.local\/bin\/headwater" --version.*$/&\
\1echo "${tag#v}" > v.txt; read -r printed < v.txt/' \
    "the job archive of install-routes.yml never compares the version it printed with the one its route installs"
install_routes_provoke "an archive job that sets printed through eval is red" \
    '/^  archive:$/,/^  [a-z-]*:$/s/^\( *\)printed=\$("\$HOME\/\.local\/bin\/headwater" --version.*$/&\
\1eval "printed=${tag#v}"/' \
    "the job archive of install-routes.yml never compares the version it printed with the one its route installs"
install_routes_provoke "an archive job whose pipe echoes the tag before --version is red" \
    '/^  archive:$/,/^  [a-z-]*:$/s/printed=\$("\$HOME/printed=$(echo "${tag#v}" || "$HOME/' \
    "the job archive of install-routes.yml never compares the version it printed with the one its route installs"
install_routes_provoke "a cargo job that sets want through a for loop is red" \
    '/^  cargo:$/,/^  [a-z-]*:$/s/^\( *\)\(printed=\$(.*--version.*\)$/&\
\1for want in "$printed"; do :; done/' \
    "the job cargo of install-routes.yml never compares the version it printed with the one its route installs"
install_routes_provoke "a cargo job that sets want through read from a here-document is red" \
    '/^  cargo:$/,/^  [a-z-]*:$/s/^\( *\)\(printed=\$(.*--version.*\)$/&\
\1IFS= read -r want <<EOF\
\1$printed\
\1EOF/' \
    "the job cargo of install-routes.yml never compares the version it printed with the one its route installs"
install_routes_provoke "an archive job that sets printed to the tag and comments the pipe out is red" \
    '/^  archive:$/,/^  [a-z-]*:$/s/^\( *\)\(printed=\$("\$HOME.*\)$/\1printed=${tag#v} # \2/' \
    "the job archive of install-routes.yml never compares the version it printed with the one its route installs"
install_routes_provoke "an archive job whose pipe runs only behind false && is red" \
    '/^  archive:$/,/^  [a-z-]*:$/s/^\( *\)\(printed=\$("\$HOME.*\)$/\1printed=${tag#v}; false \&\& \2/' \
    "the job archive of install-routes.yml never compares the version it printed with the one its route installs"
install_routes_provoke "an archive job whose pipe runs sh -c to echo the tag is red" \
    '/^  archive:$/,/^  [a-z-]*:$/s/printed=\$("\$HOME/printed=$(sh -c "echo ${tag#v}" "$HOME/' \
    "the job archive of install-routes.yml never compares the version it printed with the one its route installs"
install_routes_provoke "an archive job that sets printed inside a case arm is red" \
    '/^  archive:$/,/^  [a-z-]*:$/s/^\( *\)printed=\$("\$HOME\/\.local\/bin\/headwater" --version.*$/&\
\1case x in x) printed=${tag#v} ;; esac/' \
    "the job archive of install-routes.yml never compares the version it printed with the one its route installs"
# A job-level `env:` reaches every step, the one that runs the script included.
install_routes_provoke "a report job whose GH_TOKEN is in the job's own env is green" \
    '/^  report:$/,${
/^        env:$/d
/^          GH_TOKEN: /d
s/^    timeout-minutes: 5$/&\
    env:\
      GH_TOKEN: ${{ github.token }}/
}' \
    ""

# 14d. The extractor prints each route from the page, and refuses a page whose
# paragraph, fence or sentence is gone, because `sh -e` of an empty script
# exits 0.
routes_release=$(sh "$routes_extractor" "$readme" release 2>/dev/null)
routes_tag=${routes_release##*/}
same "the extractor names the release the archive fence downloads, the tag the page pins" \
    "$engine_tag" "$routes_tag"
same "  the archive route prints the page's three lines, ending in the tar line" \
    "3|mkdir -p ~/.local/bin|tar -xzf headwater-$routes_tag-x86_64-unknown-linux-musl.tar.gz -C ~/.local/bin headwater" \
    "$(sh "$routes_extractor" "$readme" archive 2>/dev/null | awk 'NR == 1 { f = $0 } { l = $0 } END { print NR "|" f "|" l }')"
same "  the macOS route is the archive route with aarch64-apple-darwin and no musl" \
    "3|0|2" \
    "$(sh "$routes_extractor" "$readme" archive-macos 2>/dev/null | awk '/x86_64-unknown-linux-musl/ { m++ } /aarch64-apple-darwin/ { a++ } END { print NR "|" m + 0 "|" a + 0 }')"
same "  the ARM Linux route is the archive route with aarch64-unknown-linux-musl and no x86_64 musl" \
    "3|0|2" \
    "$(sh "$routes_extractor" "$readme" archive-linux-arm 2>/dev/null | awk '/x86_64-unknown-linux-musl/ { m++ } /aarch64-unknown-linux-musl/ { a++ } END { print NR "|" m + 0 "|" a + 0 }')"
same "  the Intel macOS route is the archive route with x86_64-apple-darwin and no musl" \
    "3|0|2" \
    "$(sh "$routes_extractor" "$readme" archive-macos-intel 2>/dev/null | awk '/x86_64-unknown-linux-musl/ { m++ } /x86_64-apple-darwin/ { a++ } END { print NR "|" m + 0 "|" a + 0 }')"
same "  the Windows route downloads the zip of the page's release and its checksum, compares Get-FileHash, and unpacks" \
    "2|1|1" \
    "$(sh "$routes_extractor" "$readme" windows 2>/dev/null | awk -v z="releases/download/$routes_tag/headwater-$routes_tag-x86_64-pc-windows-msvc.zip" 'index($0, "Invoke-WebRequest") && index($0, z) { d++ } /Get-FileHash -Algorithm SHA256/ { h++ } /Get-FileHash.*Expand-Archive/ { e++ } END { print d + 0 "|" h + 0 "|" e + 0 }')"
same "  the Debian 11 route installs the file the release uploads, with no sudo" \
    "apt-get install ./headwater_${routes_tag#v}_amd64.deb" \
    "$(sh "$routes_extractor" "$readme" deb-file 2>/dev/null)"
same "  the apt route is the block readme-apt-block.sh prints" \
    "$(sh "$apt_block" "$readme" 2>/dev/null)" "$(sh "$routes_extractor" "$readme" apt 2>/dev/null)"

# routes_refused NAME PAGE ROUTE — the extractor prints nothing and exits 1.
routes_refused() {
    sh "$routes_extractor" "$2" "$3" >"$scratch/routes/refused.out" 2>/dev/null
    _status=$?
    apt_planted "$1" "$readme" "$2" "0|1" \
        "$(wc -c <"$scratch/routes/refused.out" | tr -d ' ')|$_status"
}
grep -v '^\*\*Download the binary' "$readme" >"$scratch/routes/no-archive.md"
routes_refused "  the archive route on a page with no archive paragraph prints nothing and exits 1" \
    "$scratch/routes/no-archive.md" archive
# The installer route (#2620): one line, the first fence of the section. The
# release route still reads the archive fence, because the line names no tag.
same "  the installer route prints the one line of the page's first install fence" \
    "1|$install_line" \
    "$(sh "$routes_extractor" "$readme" installer 2>/dev/null | awk '{ l = $0 } END { print NR "|" l }')"
same "  --routes prints the installer route and its opening words" \
    "installer **One line installs the binary" \
    "$(sh "$routes_extractor" --routes | grep '^installer ')"
grep -v '^\*\*One line installs the binary' "$readme" >"$scratch/routes/no-installer.md"
routes_refused "  the installer route on a page with no one-line paragraph prints nothing and exits 1" \
    "$scratch/routes/no-installer.md" installer
same "  and the release route on that page still names the release of the archive fence" \
    "$routes_release" "$(sh "$routes_extractor" "$scratch/routes/no-installer.md" release 2>/dev/null)"
awk '/^\*\*One line installs the binary/ { print; skip = 1; next } skip && /^```/ { n++; if (n == 2) skip = 0; next } !skip' \
    "$readme" >"$scratch/routes/no-installer-fence.md"
routes_refused "  the installer route on a page whose one-line fence is gone prints nothing, not the archive fence, and exits 1" \
    "$scratch/routes/no-installer-fence.md" installer
sed 's/put `aarch64-apple-darwin` where the block says/use `aarch64-apple-darwin` in place of/' "$readme" >"$scratch/routes/no-subst.md"
routes_refused "  the macOS route on a page that states no substitution prints nothing and exits 1" \
    "$scratch/routes/no-subst.md" archive-macos
sed 's/where the block says `x86_64-unknown-linux-musl`/where the block says `x86_64-unknown-linux-gnu`/g' "$readme" >"$scratch/routes/wrong-subst.md"
routes_refused "  the macOS route on a page whose substitution names no text of the fence prints nothing and exits 1" \
    "$scratch/routes/wrong-subst.md" archive-macos
routes_refused "  the ARM Linux route on a page whose substitution names no text of the fence prints nothing and exits 1" \
    "$scratch/routes/wrong-subst.md" archive-linux-arm
sed 's/put `x86_64-apple-darwin` where the block says/use `x86_64-apple-darwin` in place of/' "$readme" >"$scratch/routes/no-intel.md"
routes_refused "  the Intel macOS route on a page that states no substitution for it prints nothing and exits 1" \
    "$scratch/routes/no-intel.md" archive-macos-intel
same "  and the other two substitutions on that page still print their routes" "3|3" \
    "$(sh "$routes_extractor" "$scratch/routes/no-intel.md" archive-macos 2>/dev/null | wc -l | tr -d ' ')|$(sh "$routes_extractor" "$scratch/routes/no-intel.md" archive-linux-arm 2>/dev/null | wc -l | tr -d ' ')"
grep -v '^\*\*On Windows, download the zip' "$readme" >"$scratch/routes/no-windows.md"
routes_refused "  the Windows route on a page with no Windows paragraph prints nothing and exits 1" \
    "$scratch/routes/no-windows.md" windows
# A paragraph with the archive opening words above the section, with a fence
# of its own. The route reads the section, so it prints the section's fence.
awk '/^## Install$/ { print "**Download the binary from a mirror.**"; print ""; print "```"; print "echo not the route"; print "```"; print "" } { print }' \
    "$readme" >"$scratch/routes/early.md"
apt_planted "  the archive route reads the section, not a paragraph above it with the same opening" \
    "$readme" "$scratch/routes/early.md" \
    "mkdir -p ~/.local/bin" "$(sh "$routes_extractor" "$scratch/routes/early.md" archive 2>/dev/null | sed -n 1p)"
sed 's/`sudo apt-get install \.\/headwater_<version>_amd64\.deb`/the package/' "$readme" >"$scratch/routes/no-deb.md"
routes_refused "  the Debian 11 route on a page that gives no file command prints nothing and exits 1" \
    "$scratch/routes/no-deb.md" deb-file
awk '/^\*\*The alternative, if you already have a Rust toolchain/ { print; skip = 1; next } skip && /^```/ { n++; if (n == 2) skip = 0; next } !skip' \
    "$readme" >"$scratch/routes/no-cargo-fence.md"
routes_refused "  the cargo route on a page whose cargo fence is gone prints nothing and exits 1" \
    "$scratch/routes/no-cargo-fence.md" cargo

# 14e. The issue script against a stub `gh` on PATH. Each case has its own
# directory, so no case reads another's log.
# routes_issue_case DIR OPEN-ISSUES LIST-FAILS ARGS... — runs the script in
# DIR, which holds the stub's log, the body it was handed and the title it
# created under, and prints
# `<status>|<gh subcommands, comma-joined>|<create flags>|<first body line>`.
# OPEN-ISSUES is the JSON array of open `bug` issues, `number` and `title`,
# that `gh issue list --json number,title` returns. The stub runs it through
# `jq` with the script's own `--jq`, as `gh` does, so a filter that stops
# selecting the title comments on the wrong issue (#1490). With no `jq` the
# stub exits 1, and every case that lists goes red rather than skipping.
routes_issue_case() {
    _dir=$1
    shift
    mkdir -p "$_dir/bin"
    cat >"$_dir/bin/gh" <<'STUB'
#!/bin/sh
printf '%s\n' "$*" >>"$STUB_DIR/log"
case "$1 $2" in
    "issue list")
        [ "$STUB_LIST_FAILS" = 1 ] && exit 1
        _jq=; _state=; _label=; _limit=30
        while [ $# -gt 0 ]; do
            [ "$1" = "--jq" ] && _jq=$2
            [ "$1" = "--state" ] && _state=$2
            [ "$1" = "--label" ] && _label=$2
            [ "$1" = "--limit" ] && _limit=$2
            shift
        done
        command -v jq >/dev/null 2>&1 || { echo "stub gh: no jq" >&2; exit 1; }
        [ -n "$_jq" ] || { echo "stub gh: no --jq" >&2; exit 1; }
        # STUB_OPEN is the list of OPEN issues labeled bug, so a search of
        # another state or label is a search this stub cannot answer.
        [ "$_state" = open ] || { echo "stub gh: not --state open" >&2; exit 1; }
        [ "$_label" = bug ] || { echo "stub gh: not --label bug" >&2; exit 1; }
        # `gh` lists at most --limit issues (30 by default), then runs --jq.
        printf '%s\n' "${STUB_OPEN:-[]}" | jq -c ".[:$_limit]" | jq -r "$_jq"
        exit ;;
    "issue create" | "issue comment")
        while [ $# -gt 0 ]; do
            [ "$1" = "--body-file" ] && cp "$2" "$STUB_DIR/body"
            [ "$1" = "--title" ] && printf '%s\n' "$2" >"$STUB_DIR/title"
            shift
        done
        if [ "$STUB_WRITE_FAILS" = 1 ]; then exit 1; fi ;;
esac
STUB
    chmod +x "$_dir/bin/gh"
    _open=$1
    _fails=$2
    shift 2
    STUB_DIR=$_dir STUB_OPEN=$_open STUB_LIST_FAILS=$_fails STUB_WRITE_FAILS=${routes_write_fails:-0} GITHUB_REPOSITORY=acme/widget \
        GH_TOKEN=$routes_gh_token GITHUB_TOKEN= \
        PATH="$_dir/bin:$PATH" sh "$routes_issue" "$@" >/dev/null 2>&1
    _status=$?
    printf '%s|%s|%s|%s\n' "$_status" \
        "$(cut -d' ' -f1-2 "$_dir/log" 2>/dev/null | tr ' ' '-' | tr '\n' ',' | sed 's/,$//')" \
        "$(grep '^issue create' "$_dir/log" 2>/dev/null | grep -o -- '--label [a-z]*' | tr ' ' '=')" \
        "$(sed -n 1p "$_dir/body" 2>/dev/null)"
}
# The token the stub is handed; the stub reads none, and one case unsets it.
routes_gh_token=stub
# The title the script searches for, read from the script and not typed here,
# so a create under another title and a search for another title cannot both
# drift and agree.
routes_title=$(sed -n 's/^title="\([^"]*\)"$/\1/p' "$routes_issue" 2>/dev/null)
# The decoy opens with the same words, so only the whole title tells them apart.
routes_decoy='{"number":7,"title":"An install route of the site failed"}'
routes_titled="{\"number\":42,\"title\":\"$routes_title\"}"
same "the stub gh can run the script's --jq" \
    "jq" "$(command -v jq >/dev/null 2>&1 && echo jq)"
same "the issue script names one title to search for and to create under" \
    "1" "$(sed -n 's/^title="\([^"]*\)"$/\1/p' "$routes_issue" 2>/dev/null | grep -c .)"
routes_none="$scratch/routes/issue-none"
same "the issue script with no open issue creates one labeled bug whose body opens with ELI5" \
    "0|issue-list,issue-create|--label=bug|## ELI5" \
    "$(routes_issue_case "$routes_none" '[]' 0 https://example.invalid/run/1 archive=success cargo=failure source=cancelled)"
same "  its body names each job that did not succeed and none that did" \
    "1|0|1" \
    "$(grep -c '`cargo`: failure' "$routes_none/body")|$(grep -c '`archive`' "$routes_none/body")|$(grep -c '`source`: cancelled' "$routes_none/body")"
same "  it creates the issue under the title it searches for, so the next run finds it" \
    "$routes_title" "$(cat "$routes_none/title" 2>/dev/null)"
routes_open="$scratch/routes/issue-open"
same "  with one open issue it comments on it and creates nothing" \
    "0|issue-list,issue-comment||The scheduled run https://example.invalid/run/1 failed again." \
    "$(routes_issue_case "$routes_open" "[$routes_titled]" 0 https://example.invalid/run/1 archive=success cargo=failure)"
same "  the comment goes on the open issue the list names" \
    "issue comment 42" "$(grep -o '^issue comment [0-9]*' "$routes_open/log")"
routes_decoyed="$scratch/routes/issue-decoy"
same "  with another open bug issue listed first it comments on the titled one" \
    "0|issue-list,issue-comment|issue comment 42" \
    "$(routes_issue_case "$routes_decoyed" "[$routes_decoy,$routes_titled]" 0 https://example.invalid/run/1 cargo=failure | cut -d'|' -f1-2)|$(grep -o '^issue comment [0-9]*' "$routes_decoyed/log")"
same "  with only another open bug issue it creates its own and comments on none" \
    "0|issue-list,issue-create|--label=bug" \
    "$(routes_issue_case "$scratch/routes/issue-decoy-only" "[$routes_decoy]" 0 https://example.invalid/run/1 cargo=failure | cut -d'|' -f1-3)"
# A `gh` that cannot write: the report job goes red only if the script does.
same "  a gh that cannot create the issue makes the script exit nonzero" \
    "nonzero|issue-list,issue-create" \
    "$(routes_write_fails=1; routes_issue_case "$scratch/routes/issue-create-fails" '[]' 0 https://example.invalid/run/1 cargo=failure | awk -F'|' '{ print ($1 == 0 ? "zero" : "nonzero") "|" $2 }')"
same "  a gh that cannot comment makes the script exit nonzero" \
    "nonzero|issue-list,issue-comment" \
    "$(routes_write_fails=1; routes_issue_case "$scratch/routes/issue-comment-fails" "[$routes_titled]" 0 https://example.invalid/run/1 cargo=failure | awk -F'|' '{ print ($1 == 0 ? "zero" : "nonzero") "|" $2 }')"
routes_dropped="$scratch/routes/issue-dropped"
same "  a list in which every job succeeded still files, and says the report job dropped the failure" \
    "0|issue-list,issue-create|--label=bug|## ELI5|1" \
    "$(routes_issue_case "$routes_dropped" '' 0 https://example.invalid/run/1 archive=success cargo=success)|$(grep -c 'dropped the one that did' "$routes_dropped/body" 2>/dev/null)"
same "  a gh that cannot list issues exits 1 and files nothing" \
    "1|issue-list||" \
    "$(routes_issue_case "$scratch/routes/issue-nolist" '' 1 https://example.invalid/run/1 cargo=failure)"
same "  with no token it exits 2 and calls no gh" \
    "2|||" \
    "$(routes_gh_token=; routes_issue_case "$scratch/routes/issue-notoken" '' 0 https://example.invalid/run/1 cargo=failure)"

# 14f (#1770). The cargo route resolves nothing fresh from the registry. On
# 2026-10-16 a yank of `zip 5.1.1` made `cargo install headwater-cli` fail to
# resolve, while the lock published inside the crate still pinned that release.
# `--locked` builds with that lock, and a yanked entry in it only warns.
echo
echo "the cargo route installs with the lock the crate was published with"

cargo_want='cargo install headwater-cli --locked'
mkdir -p "$scratch/cargo-locked"

# cargo_route_judge README — `ok`, or the reason the page's cargo route can
# break on a registry event.
cargo_route_judge() {
    _cmd=$(sh "$routes_extractor" "$1" cargo 2>/dev/null)
    _n=$(printf '%s\n' "$_cmd" | grep -c .)
    if [ "$_n" -ne 1 ]; then
        echo "the cargo route prints $_n commands, not one"
    elif [ "$_cmd" != "$cargo_want" ]; then
        echo "the cargo route runs \`$_cmd\`, not \`$cargo_want\`, so it resolves dependencies fresh from the registry"
    else
        echo ok
    fi
}

# cargo_site_block PAGE — the command in the `<pre class="block">` that follows
# `<h2 id="cargo">`, prompt span stripped. `site_panel_of` reads only
# `<div class="install">` panels, so this block needs a reader of its own.
cargo_site_block() {
    awk '
        /<h2 id="cargo">/ { seen = 1; next }
        seen && /<pre class="block">/ {
            line = $0
            sub(/.*<pre class="block">/, "", line)
            sub(/<\/pre>.*/, "", line)
            gsub(/<span class="dim">\$<\/span> */, "", line)
            print line
            exit
        }
        seen && /<h2 / { exit }
    ' "$1"
}

# cargo_bare_count FILE — occurrences of `cargo install headwater-cli` not
# followed by ` --locked`.
cargo_bare_count() {
    grep -o 'cargo install headwater-cli[^<`]*' "$1" | grep -vc '^cargo install headwater-cli --locked$'
}

same "  the README's cargo route carries --locked" \
    ok "$(cargo_route_judge "$readme")"

# THE DECISIVE CASE, planted: the README with the bare fence is refused.
sed 's/^cargo install headwater-cli --locked$/cargo install headwater-cli/' "$readme" >"$scratch/cargo-locked/bare.md"
apt_planted "  a README whose cargo fence lacks --locked is refused" "$readme" "$scratch/cargo-locked/bare.md" \
    "the cargo route runs \`cargo install headwater-cli\`, not \`$cargo_want\`, so it resolves dependencies fresh from the registry" \
    "$(cargo_route_judge "$scratch/cargo-locked/bare.md")"

# cargo_site_judge README PAGE — `ok`, or how the page's cargo block differs
# from the README's cargo command.
cargo_site_judge() {
    _readme_cmd=$(sh "$routes_extractor" "$1" cargo 2>/dev/null)
    _page_cmd=$(cargo_site_block "$2")
    if [ -n "$_readme_cmd" ] && [ "$_readme_cmd" = "$_page_cmd" ]; then
        echo ok
    else
        echo "the install page's cargo block runs \`$_page_cmd\`, and the README's cargo route runs \`$_readme_cmd\`"
    fi
}

cargo_install_page="$root/site/install/index.html"
same "  the install page's cargo block is the README's cargo command" \
    ok "$(cargo_site_judge "$readme" "$cargo_install_page")"
sed 's|cargo install headwater-cli --locked</pre>|cargo install headwater-cli</pre>|' "$cargo_install_page" >"$scratch/cargo-locked/install.html"
apt_planted "  an install page whose cargo block lacks --locked is refused" "$cargo_install_page" "$scratch/cargo-locked/install.html" \
    "the install page's cargo block runs \`cargo install headwater-cli\`, and the README's cargo route runs \`$cargo_want\`" \
    "$(cargo_site_judge "$readme" "$scratch/cargo-locked/install.html")"

# The fence and the `#cargo` block are each one place on their page, so the
# README and the install page go through the count too: a bare command in the
# README's prose, or a second `<pre>` under `#cargo`, is refused there.
cargo_pages='README.md site/install/index.html site/proof/index.html site/tutorial/index.html docs/tutorials/your-first-governed-corpus.md'

# cargo_page_population ROOT — every adopter-facing page under ROOT that prints
# the command, one per line, sorted. `docs/process/` is maintainer-side, and
# `site/changelog/` is a dated history that keeps the command it shipped.
cargo_page_population() {
    (cd "$1" && grep -rl 'cargo install headwater-cli' README.md site docs/tutorials docs/how-to 2>/dev/null) \
        | grep -v '^site/changelog/' | LC_ALL=C sort
}

# The list below is the population, so a page that starts to print the
# command, or a page dropped from the list, is a red case and not a silence.
same "  the pages 14f counts are every adopter page that prints the cargo command" \
    "$(printf '%s\n' $cargo_pages | LC_ALL=C sort)" "$(cargo_page_population "$root")"
mkdir -p "$scratch/cargo-pop/site/new" "$scratch/cargo-pop/docs/tutorials" "$scratch/cargo-pop/site/install" "$scratch/cargo-pop/site/proof" "$scratch/cargo-pop/site/tutorial"
for cargo_page in $cargo_pages; do cp "$root/$cargo_page" "$scratch/cargo-pop/$cargo_page"; done
printf '%s\n' '<code>cargo install headwater-cli --locked</code>' >"$scratch/cargo-pop/site/new/index.html"
same "  a new page that prints the cargo command enters the population, so the list above no longer matches" \
    "$(printf '%s\n' $cargo_pages site/new/index.html | LC_ALL=C sort)" "$(cargo_page_population "$scratch/cargo-pop")"

for cargo_page in $cargo_pages; do
    more_than "  $cargo_page prints the cargo command" 0 "$(grep -c 'cargo install headwater-cli' "$root/$cargo_page")"
    same "  every cargo command in $cargo_page carries --locked" 0 "$(cargo_bare_count "$root/$cargo_page")"
done
cargo_tutorial="$root/docs/tutorials/your-first-governed-corpus.md"
sed 's/`cargo install headwater-cli --locked`/`cargo install headwater-cli`/' "$cargo_tutorial" >"$scratch/cargo-locked/tutorial.md"
apt_planted "  a tutorial whose cargo span lacks --locked is refused" "$cargo_tutorial" "$scratch/cargo-locked/tutorial.md" \
    1 "$(cargo_bare_count "$scratch/cargo-locked/tutorial.md")"
# A bare command in the README's prose, after a fence that carries the flag.
sed 's/^cargo install headwater-cli --locked$/&\n```\n\nOr run `cargo install headwater-cli`.\n\n```/' "$readme" >"$scratch/cargo-locked/prose.md"
apt_planted "  a README that also prints a bare cargo command in prose is refused" "$readme" "$scratch/cargo-locked/prose.md" \
    1 "$(cargo_bare_count "$scratch/cargo-locked/prose.md")"
# A second, bare `<pre>` under `#cargo`, after the block that carries the flag.
sed 's|cargo install headwater-cli --locked</pre>|&\n  <pre class="block"><span class="dim">$</span> cargo install headwater-cli</pre>|' "$cargo_install_page" >"$scratch/cargo-locked/second.html"
apt_planted "  an install page with a second, bare cargo block is refused" "$cargo_install_page" "$scratch/cargo-locked/second.html" \
    1 "$(cargo_bare_count "$scratch/cargo-locked/second.html")"

echo
echo "the tutorial URL the README names is a page of the site"

# Group 15 (#1985, and #2620 for the address). The README's "Start here" line
# sends a newcomer to the tutorial on the site, at the URL below, and links
# the file in this repository beside it. The URL is the hand-built page that
# the home page and the install page of the site link, `/tutorial/`. Until
# #2620 the README named the copy that `mkdocs.yml` builds from `docs/`, which
# no page of the site links. A page that moves on the site breaks that link
# with no change to the README, so three files hold the URL together:
#
#   - THE DECISIVE CASE: the "Start here" line carries the URL. A README that
#     drops it, or names another page, is red.
#   - the URL is a page of the site: the path maps to `site/<path>/index.html`,
#     a file of this repository, and the step of `ci.yml` that assembles the
#     site requires `<path>/index.html` in what it deploys. The `for path in`
#     list of that step runs over more than one line, and the judge reads all
#     of it up to `; do`. A name is matched whole, so
#     `tutorials/your-first-governed-corpus/index.html` on the first line does
#     not stand in for `tutorial/index.html`. That step reads a file and never
#     a status code, and its comment says why.
#   - the live site answers it: the `tutorial-site` job of
#     `.github/workflows/install-routes.yml` fetches the URL every day and
#     fails on anything but 200. Every `https://headwater.tools/` address in
#     the job is the URL, so the line that reads it out of the README and the
#     line that reports its absence cannot name two pages. No pull request
#     runs that workflow (HW-PD-0012), so this group reads its text, and group
#     14 holds that its report job needs the job.
#   - the tutorial step of `ci.yml` drives the release the page installs: its
#     `env:` sets `HEADWATER_TUTORIAL_RELEASE: '1'`, which the README's "Start
#     here" line and its tutorial-pin sentence state. Without it the step
#     drives the branch's own engine and the README is false.
tutorial_url='https://headwater.tools/tutorial/'

# tutorial_release_judge CI — nothing when the step that runs
# `.claude/tutorial/fixtures.sh` sets the switch in its own `env:`.
tutorial_release_judge() {
    awk '/^      - name: The tutorial says what a reader will see/ { s = 1; next }
         s && /^      - name:/ { s = 0 }
         s && /^[ \t]*#/ { next }
         s && /^          HEADWATER_TUTORIAL_RELEASE: .1.[ \t]*$/ { env = 1 }
         s && /^        run: sh \.claude\/tutorial\/fixtures\.sh[ \t]*$/ { run = 1 }
         END { if (!(env && run)) print "the tutorial step of ci.yml does not run fixtures.sh with HEADWATER_TUTORIAL_RELEASE set to 1" }' "$1"
}

# tutorial_url_judge README CI ROUTES SITE — one line for each way the three
# files fail to hold the URL, and nothing when they hold it.
tutorial_url_judge() {
    _path=${tutorial_url#https://headwater.tools/}
    _path=${_path%/}
    grep '^\*\*Start here: ' "$1" | grep -qF "($tutorial_url)" ||
        echo "the Start here line of the README does not link $tutorial_url"
    [ -f "$4/$_path/index.html" ] ||
        echo "the site has no page at $tutorial_url, because site/$_path/index.html is not a file"
    awk '/^[ ]+for path in / { s = 1 } s { print } s && /; do[ \t]*$/ { exit }' "$2" |
        tr -s ' \\;' '\n\n\n' | grep -qxF "$_path/index.html" ||
        echo "the assembled-site step of ci.yml does not require $_path/index.html"
    _job=$(awk '/^  tutorial-site:[ \t]*$/ { s = 1; next } s && /^  [A-Za-z0-9_-]+:[ \t]*$/ { s = 0 } s && !/^[ \t]*#/' "$3")
    _urls=$(printf '%s\n' "$_job" | sed 's/\\\././g' | grep -oE "https://headwater\.tools/[^ '\"]*" | sort -u)
    [ "$_urls" = "$tutorial_url" ] ||
        echo "no tutorial-site job of install-routes.yml fetches $tutorial_url"
    printf '%s\n' "$_job" | grep -qF "\"\$code\" != 200" ||
        echo "the tutorial-site job of install-routes.yml does not fail on a status other than 200"
}

url_ci="$root/.github/workflows/ci.yml"
url_routes="$root/.github/workflows/install-routes.yml"
same "  the README, the site and the daily job hold the tutorial URL" \
    "" "$(tutorial_url_judge "$readme" "$url_ci" "$url_routes" "$root/site")"
mkdir -p "$scratch/tutorial-url/site"
sed 's|(https://headwater.tools/tutorial/)|(docs/tutorials/your-first-governed-corpus.md)|' "$readme" >"$scratch/tutorial-url/repo-only.md"
same "  a README whose Start here line links the repository file alone is red" \
    "the Start here line of the README does not link $tutorial_url" \
    "$(tutorial_url_judge "$scratch/tutorial-url/repo-only.md" "$url_ci" "$url_routes" "$root/site")"
sed 's|https://headwater.tools/tutorial/|https://headwater.tools/tutorials/your-first-governed-corpus/|' "$readme" >"$scratch/tutorial-url/other-page.md"
same "  a README that links the copy that no page of the site links is red" \
    "the Start here line of the README does not link $tutorial_url" \
    "$(tutorial_url_judge "$scratch/tutorial-url/other-page.md" "$url_ci" "$url_routes" "$root/site")"
same "  a site tree with no tutorial page is red" \
    "the site has no page at $tutorial_url, because site/tutorial/index.html is not a file" \
    "$(tutorial_url_judge "$readme" "$url_ci" "$url_routes" "$scratch/tutorial-url/site")"
sed 's| tutorial/index.html; do|; do|' "$url_ci" >"$scratch/tutorial-url/ci.yml"
same "  an assembled-site step that no longer requires the tutorial page is red" \
    "the assembled-site step of ci.yml does not require tutorial/index.html" \
    "$(tutorial_url_judge "$readme" "$scratch/tutorial-url/ci.yml" "$url_routes" "$root/site")"
sed 's| tutorial/index.html; do| old-tutorial/index.html; do|' "$url_ci" >"$scratch/tutorial-url/ci-longer.yml"
same "  an assembled-site step that requires a longer name ending in the page is red" \
    "the assembled-site step of ci.yml does not require tutorial/index.html" \
    "$(tutorial_url_judge "$readme" "$scratch/tutorial-url/ci-longer.yml" "$url_routes" "$root/site")"
sed 's| tutorial/index.html; do|; do\n            ls tutorial/index.html|' "$url_ci" >"$scratch/tutorial-url/ci-outside.yml"
same "  a tutorial page named below the list of the loop is red" \
    "the assembled-site step of ci.yml does not require tutorial/index.html" \
    "$(tutorial_url_judge "$readme" "$scratch/tutorial-url/ci-outside.yml" "$url_routes" "$root/site")"
sed 's|headwater\\\.tools/tutorial/|headwater\\.tools/tutorials/your-first-governed-corpus/|; s|headwater\.tools/tutorial/|headwater.tools/tutorials/your-first-governed-corpus/|' "$url_routes" >"$scratch/tutorial-url/old-url.yml"
same "  a tutorial-site job that still fetches the copy the site does not link is red" \
    "no tutorial-site job of install-routes.yml fetches $tutorial_url" \
    "$(tutorial_url_judge "$readme" "$url_ci" "$scratch/tutorial-url/old-url.yml" "$root/site")"
sed 's|headwater\\\.tools/tutorial/|headwater\\.tools/tutorials/your-first-governed-corpus/|' "$url_routes" >"$scratch/tutorial-url/old-grep.yml"
same "  a tutorial-site job whose error line alone names the URL is red" \
    "no tutorial-site job of install-routes.yml fetches $tutorial_url" \
    "$(tutorial_url_judge "$readme" "$url_ci" "$scratch/tutorial-url/old-grep.yml" "$root/site")"
sed '/^  tutorial-site:/,/^  report:/{/^  report:/!d}' "$url_routes" >"$scratch/tutorial-url/no-job.yml"
same "  an install-routes.yml with no tutorial-site job is red" \
    "no tutorial-site job of install-routes.yml fetches $tutorial_url
the tutorial-site job of install-routes.yml does not fail on a status other than 200" \
    "$(tutorial_url_judge "$readme" "$url_ci" "$scratch/tutorial-url/no-job.yml" "$root/site")"
sed '/^  tutorial-site:/,/^  report:/s/"\$code" != 200/"$code" = 000/' "$url_routes" >"$scratch/tutorial-url/any-code.yml"
same "  a tutorial-site job that passes on any status but 000 is red" \
    "the tutorial-site job of install-routes.yml does not fail on a status other than 200" \
    "$(tutorial_url_judge "$readme" "$url_ci" "$scratch/tutorial-url/any-code.yml" "$root/site")"
same "  the tutorial step of ci.yml drives the release the page installs" "" "$(tutorial_release_judge "$url_ci")"
grep -v "^          HEADWATER_TUTORIAL_RELEASE: '1'$" "$url_ci" >"$scratch/tutorial-url/no-switch.yml"
same "  a tutorial step without the switch is red" \
    "the tutorial step of ci.yml does not run fixtures.sh with HEADWATER_TUTORIAL_RELEASE set to 1" \
    "$(tutorial_release_judge "$scratch/tutorial-url/no-switch.yml")"
sed "s/^          HEADWATER_TUTORIAL_RELEASE: '1'$/          HEADWATER_TUTORIAL_RELEASE: '0'/" "$url_ci" >"$scratch/tutorial-url/switch-off.yml"
same "  a tutorial step that sets the switch to 0 is red" \
    "the tutorial step of ci.yml does not run fixtures.sh with HEADWATER_TUTORIAL_RELEASE set to 1" \
    "$(tutorial_release_judge "$scratch/tutorial-url/switch-off.yml")"
sed "s/^          HEADWATER_TUTORIAL_RELEASE: '1'$/          # HEADWATER_TUTORIAL_RELEASE: '1'/" "$url_ci" >"$scratch/tutorial-url/switch-comment.yml"
same "  a tutorial step whose switch is commented out is red" \
    "the tutorial step of ci.yml does not run fixtures.sh with HEADWATER_TUTORIAL_RELEASE set to 1" \
    "$(tutorial_release_judge "$scratch/tutorial-url/switch-comment.yml")"

echo
echo "the page states the problem before an install route or a status"

# Group 16 (#2620). A visitor reads the problem the tool solves before any
# route to install it and before any measured status. On 2026-12-23 the page
# had 89 of its 114 lines above `## What problem this solves`: the install
# section and the Status blockquote. So the order of the page is held here:
#
#   - THE DECISIVE CASE: the `## ` headings of the page are these five, in this
#     order, and no heading, no fence and no blockquote line stands above
#     `## What problem this solves`. A fence is an install route or a command,
#     and the Status section is the one blockquote of the page. Above the
#     problem, a heading is a line of any level from `# ` to `###### `, a fence
#     opens with three backticks or three tildes after any indent, a `<pre`
#     line is read as a block of commands, and a blockquote line may be
#     indented.
#   - THE SECOND DECISIVE CASE: the install section names no taxonomy release
#     and no release history. Its judge stands below the plants of the first.
#   - the one line that opens `**Start here: ` stands below
#     `## What it checks` and above `## Install`, and the page has one
#     such line and no second.
#
# A `## ` line inside a fence is text and not a heading. The judge is provoked
# on scratch copies of the page itself, so a rewrite of a section cannot make a
# provoked case pass for a reason that is not the order.
order_want='## What problem this solves|## What it checks|## Install|## Status|## License'

# order_judge FILE — one line for each way FILE breaks the order, and nothing
# when it holds it.
order_judge() {
    awk -v want="$order_want" '
        /^[ \t]*(```|~~~)/ { if (!problem && !fence_at) fence_at = NR; fence = !fence; next }
        fence { next }
        /^## / {
            got = got (n++ ? "|" : "") $0
            at[$0] = NR
            if ($0 == "## What problem this solves") problem = NR
            else if (!problem) above = above NR ": `" $0 "` stands above `## What problem this solves`\n"
            next
        }
        /^#+ / && !problem { above = above NR ": `" $0 "` stands above `## What problem this solves`\n"; next }
        /^[ \t]*<pre/ && !problem && !pre_at { pre_at = NR }
        /^[ \t]*>/ && !problem && !quote_at { quote_at = NR }
        /^\*\*Start here: / { start = NR; starts++ }
        END {
            if (!problem) {
                print "no `## What problem this solves` heading, so nothing is known to stand below it"
            } else {
                printf "%s", above
                if (fence_at) print fence_at ": a fence stands above `## What problem this solves`"
                if (pre_at) print pre_at ": a `<pre>` block stands above `## What problem this solves`"
                if (quote_at) print quote_at ": a blockquote line stands above `## What problem this solves`"
            }
            if (got != want) print "the `## ` headings are `" got "`, not `" want "`"
            c = at["## What it checks"]
            i = at["## Install"]
            if (!start) print "no line opens `**Start here: `"
            else if (!(start > c && start < i))
                print start ": the Start here line does not stand below `## What it checks` and above `## Install`"
            if (starts > 1) print starts " lines open `**Start here: `, and the page has one"
        }
    ' "$1"
}

# order_sections FILE ORDER — FILE with its `## ` sections printed in ORDER, a
# list of headings joined by `|`. The lines above the first heading stay first,
# and a section that ORDER does not name is dropped.
order_sections() {
    awk -v order="$2" '
        /^```/ { fence = !fence }
        !fence && /^## / { cur = $0 }
        { body[cur] = body[cur] $0 "\n" }
        END {
            printf "%s", body[""]
            n = split(order, o, "|")
            for (k = 1; k <= n; k++) printf "%s", body[o[k]]
        }
    ' "$1"
}

mkdir -p "$scratch/order"
same "  the page has its five sections in order, and nothing but prose above the problem" \
    "" "$(order_judge "$readme")"
same "  the page has a fence and a blockquote below the problem, so the judge passed them by" \
    "yes yes" "$(awk '/^## What problem this solves$/ { p = 1 } p && /^```/ { f = "yes" } p && /^>/ { q = "yes" } END { print f, q }' "$readme")"
order_sections "$readme" "$order_want" >"$scratch/order/same.md"
same "  the section printer writes the page back when the order is the page's own" \
    "" "$(diff "$readme" "$scratch/order/same.md")"

# The order of the page on 2026-12-23: the install section and the Status
# section above the problem. The Start here line then stands below Install,
# because it travels with the section it closes.
order_sections "$readme" '## Install|## Status|## What problem this solves|## What it checks|## License' >"$scratch/order/old.md"
order_above=' stands above `## What problem this solves`'
order_start=': the Start here line does not stand below `## What it checks` and above `## Install`'
same "  the order of 2026-12-23 is red: each heading, the fence and the blockquote above the problem, the list and the Start here line" \
    "\`## Install\`$order_above
\`## Status\`$order_above
a fence$order_above
a blockquote line$order_above
the \`## \` headings are \`## Install|## Status|## What problem this solves|## What it checks|## License\`, not \`$order_want\`
${order_start#: }" \
    "$(order_judge "$scratch/order/old.md" | sed 's/^[0-9]*: //')"

# Each plant below is one change to the page, and the judge names its line.
order_problem=$(grep -n '^## What problem this solves$' "$readme" | cut -d: -f1)
more_than "  the page has the problem heading that every plant below is placed against" 0 "${order_problem:-0}"
order_sections "$readme" '## Status|## What problem this solves|## What it checks|## Install|## License' >"$scratch/order/status-first.md"
same "  the new order with Status moved above the problem is red" \
    "$order_problem: \`## Status\`$order_above
$((order_problem + 2)): a blockquote line$order_above
the \`## \` headings are \`## Status|## What problem this solves|## What it checks|## Install|## License\`, not \`$order_want\`" \
    "$(order_judge "$scratch/order/status-first.md")"
awk '/^## What problem this solves$/ { print "```"; print "headwater check"; print "```"; print "" } { print }' "$readme" >"$scratch/order/fence.md"
same "  a fence planted above the first heading is red" \
    "$order_problem: a fence$order_above" "$(order_judge "$scratch/order/fence.md")"
awk '/^## What problem this solves$/ { print "> The engine runs."; print "" } { print }' "$readme" >"$scratch/order/quote.md"
same "  a blockquote line planted above the first heading is red" \
    "$order_problem: a blockquote line$order_above" "$(order_judge "$scratch/order/quote.md")"
{
    cat "$readme"
    printf '%s\n' '' '## Contributing' '' 'Send a pull request.'
} >"$scratch/order/sixth.md"
same "  a sixth heading is red" \
    "the \`## \` headings are \`$order_want|## Contributing\`, not \`$order_want\`" \
    "$(order_judge "$scratch/order/sixth.md")"
order_start_at=$(grep -n '^\*\*Start here: ' "$readme" | cut -d: -f1)
sed 's/^## Install$/## Obtaining a named version/' "$readme" >"$scratch/order/renamed.md"
same "  the install heading under its name of 2026-12-23 is red" \
    "the \`## \` headings are \`## What problem this solves|## What it checks|## Obtaining a named version|## Status|## License\`, not \`$order_want\`
$order_start_at$order_start" \
    "$(order_judge "$scratch/order/renamed.md")"
sed 's/^## What problem this solves$/## Why/' "$readme" >"$scratch/order/no-problem.md"
same "  a page with no problem heading is red, and nothing is said to stand above it" \
    "no \`## What problem this solves\` heading, so nothing is known to stand below it
the \`## \` headings are \`## Why|## What it checks|## Install|## Status|## License\`, not \`$order_want\`" \
    "$(order_judge "$scratch/order/no-problem.md")"

# The Start here line, moved each way and removed. The copy without the line
# is the base, so the line numbers below are read from it.
grep '^\*\*Start here: ' "$readme" >"$scratch/order/start.line"
grep -v '^\*\*Start here: ' "$readme" >"$scratch/order/no-start.md"
same "  the page has one Start here line to move" 1 "$(wc -l <"$scratch/order/start.line" | tr -d ' ')"
same "  a page with no Start here line is red" \
    "no line opens \`**Start here: \`" "$(order_judge "$scratch/order/no-start.md")"
awk -v f="$scratch/order/start.line" '/^## What problem this solves$/ { while ((getline l < f) > 0) print l; print "" } { print }' \
    "$scratch/order/no-start.md" >"$scratch/order/start-above.md"
same "  a Start here line above the problem is red" \
    "$order_problem$order_start" "$(order_judge "$scratch/order/start-above.md")"
awk -v f="$scratch/order/start.line" '/^## Status$/ { while ((getline l < f) > 0) print l; print "" } { print }' \
    "$scratch/order/no-start.md" >"$scratch/order/start-below.md"
same "  a Start here line below the install section is red" \
    "$(grep -n '^## Status$' "$scratch/order/no-start.md" | cut -d: -f1)$order_start" \
    "$(order_judge "$scratch/order/start-below.md")"

# A heading and a blockquote line inside a fence are text.
{
    cat "$readme"
    printf '%s\n' '' '```' '## Not a heading' '> not a blockquote' '```'
} >"$scratch/order/in-fence.md"
same "  a \`## \` line inside a fence is not a heading" "" "$(order_judge "$scratch/order/in-fence.md")"

# The shapes that the first cut of the judge passed by (#2620, from the verify
# of 2026-12-24). Each plant stands above the problem heading of the real page.
# order_plant NAME LINE... — the page with the lines planted above the problem.
order_plant() {
    _plant="$scratch/order/$1.md"
    shift
    printf '%s\n' "$@" '' >"$scratch/order/plant.lines"
    awk -v f="$scratch/order/plant.lines" '/^## What problem this solves$/ { while ((getline l < f) > 0) print l } { print }' "$readme" >"$_plant"
    order_judge "$_plant"
}
same "  a second Start here line above the problem is red, with the first in its place" \
    "2 lines open \`**Start here: \`, and the page has one" \
    "$(order_plant second-start '**Start here: [Another page](https://example.invalid/)**')"
same "  a fence of three tildes above the problem is red" \
    "$order_problem: a fence$order_above" "$(order_plant tilde '~~~' 'headwater check' '~~~')"
same "  a fence indented two spaces above the problem is red" \
    "$order_problem: a fence$order_above" "$(order_plant indented-fence '  ```' '  headwater check' '  ```')"
same "  a heading of another level above the problem is red, at level three and at level one" \
    "$order_problem: \`### Install\`$order_above
$((order_problem + 2)): \`# Install\`$order_above" \
    "$(order_plant levels '### Install' '' '# Install')"
same "  an indented blockquote line above the problem is red" \
    "$order_problem: a blockquote line$order_above" "$(order_plant indented-quote ' > The engine runs.')"
same "  a <pre> block above the problem is red" \
    "$order_problem: a \`<pre>\` block$order_above" "$(order_plant pre '<pre>' 'headwater check' '</pre>')"
{
    cat "$readme"
    printf '%s\n' '' '### A note' '' '~~~' '## Not a heading' '~~~' '' '<pre>headwater check</pre>'
} >"$scratch/order/below.md"
same "  below the problem, a level-three heading, a tilde fence and a <pre> block pass" "" "$(order_judge "$scratch/order/below.md")"

# THE SECOND DECISIVE CASE OF THIS GROUP (#2620). The install section carries
# no release history and no taxonomy release. Until 2026-12-25 it ended in nine
# lines on the tag of `headwater/standard`, its digest, the file that states the
# digest, a script that was retired and what each engine release had carried.
# Each release edited them, so they grew. Each of those has another home:
# HW-DR-0088 for the two tag namespaces, HW-DR-0090 for the digest in the
# notes, step 3 of the tutorial for the `vendor` command, and the install page
# for the archives. So a line of this section that names one of them is red.
#
# release_history_judge FILE — one line for each thing of that history that
# stands in the `## Install` section of FILE, a fence included, and nothing for
# a section that has none. A page with no such section is red. A version of
# `headwater/standard` and a digest are red on every line of FILE: until #2620
# group 8 read the whole page for both, and nothing moves them at a release now.
release_history_judge() {
    awk '
        BEGIN {
            n = 0
            name[++n] = "the package source";       re[n] = "taxonomy-source"
            name[++n] = "the field of a release record"; re[n] = "release\\.digest"
            name[++n] = "a taxonomy release tag";    re[n] = "taxonomy/headwater-standard"
            name[++n] = "a taxonomy version";        re[n] = "headwater[-/]standard[^0-9A-Za-z.,;]*(version )?[^0-9A-Za-z.,;]*v?[0-9]+\\.[0-9]+\\.[0-9]+"; page[n] = 1
            name[++n] = "a digest";                  re[n] = "sha256:[0-9A-Fa-f]+"; page[n] = 1
            name[++n] = "the retired bootstrap script"; re[n] = "headwater-bootstrap"
            name[++n] = "a link to an issue";        re[n] = "issues/[0-9]"
            name[++n] = "the history of the archives"; re[n] = "[Ww]hat each engine release carries"
            name[++n] = "a block by its place on the page"; re[n] = "the first block above"
        }
        /^[ \t]*(```|~~~)/ { fence = !fence }
        !fence && /^## / { on = ($0 == "## Install"); if (on) seen = 1 }
        {
            for (i = 1; i <= n; i++)
                if ((on || page[i]) && match($0, re[i])) print NR ": the " (on ? "install section" : "page") " names " name[i] ", `" substr($0, RSTART, RLENGTH) "`"
        }
        END { if (!seen) print "no `## Install` heading, so there is no install section to read" }
    ' "$1"
}
same "  the install section carries no taxonomy release and no release history" "" "$(release_history_judge "$readme")"

# Provoked, one plant at a time, each on a line of its own at the end of the
# section of the real page. history_plant LINE — the verdict on that page with
# its line numbers cut off.
history_plant() {
    awk -v l="$1" '/^## Status$/ { print l; print "" } { print }' "$readme" >"$scratch/order/history.md"
    release_history_judge "$scratch/order/history.md" | sed 's/^[0-9]*: //'
}
same "  an install section that names \`taxonomy-source\` is red" \
    "the install section names the package source, \`taxonomy-source\`" \
    "$(history_plant 'It does not get you `taxonomy-source`.')"
same "  one that names \`release.digest\` is red" \
    "the install section names the field of a release record, \`release.digest\`" \
    "$(history_plant 'The notes state the `release.digest`.')"
same "  one that names a taxonomy tag is red" \
    "the install section names a taxonomy release tag, \`taxonomy/headwater-standard\`
the install section names a taxonomy version, \`headwater-standard/v5.12.2\`" \
    "$(history_plant 'Fetch `taxonomy/headwater-standard/v5.12.2`.')"
same "  one that carries a taxonomy digest is red" \
    "the install section names a digest, \`sha256:f4b48957648fbe75693e01421dd2be353513c94e90fc88d185c6ca191248fd97\`" \
    "$(history_plant 'Pass `sha256:f4b48957648fbe75693e01421dd2be353513c94e90fc88d185c6ca191248fd97`.')"
same "  one that names a taxonomy zip by its version is red" \
    "the install section names a taxonomy version, \`headwater-standard-4.9.1\`" \
    "$(history_plant 'Fetch `headwater-standard-4.9.1.zip` by hand.')"
same "  one that names \`headwater/standard <version>\` in prose is red" \
    "the install section names a taxonomy version, \`headwater/standard 4.9.1\`" \
    "$(history_plant 'This is headwater/standard 4.9.1 today.')"
same "  one that names it in a code span with the version outside is red" \
    "the install section names a taxonomy version, \`headwater/standard\` v4.9.1\`" \
    "$(history_plant 'The tutorial pins `headwater/standard` v4.9.1.')"
same "  one that puts the word version between the two is red" \
    "the install section names a taxonomy version, \`headwater/standard\` version 4.9.1\`" \
    "$(history_plant 'It fetches `headwater/standard` version 4.9.1.')"
same "  one that names the package and no version passes" "" \
    "$(history_plant 'The archive holds no `headwater/standard`. 0.18.0 is the engine.')"
{ cat "$readme"; printf '%s\n' '' '## headwater-standard-4.9.1' '' 'This is headwater/standard 4.9.1 today, `sha256:F4b4`.'; } >"$scratch/order/version-below.md"
same "  a version or a digest below the install section is red too" \
    "the page names a taxonomy version, \`headwater-standard-4.9.1\`
the page names a taxonomy version, \`headwater/standard 4.9.1\`
the page names a digest, \`sha256:F4b4\`" \
    "$(release_history_judge "$scratch/order/version-below.md" | sed 's/^[0-9]*: //')"
same "  one that names the script under a level-three heading is red" \
    "the install section names the retired bootstrap script, \`headwater-bootstrap\`" \
    "$(history_plant '### A note\n\n`tools/headwater-bootstrap.sh` is here.')"
same "  one that names it after a fence that holds a \`## \` line is red" \
    "the install section names the retired bootstrap script, \`headwater-bootstrap\`" \
    "$(history_plant '```\n## a comment\n```\n\n`tools/headwater-bootstrap.sh` is here.')"
same "  and so is one that names it after a tilde fence that holds one" \
    "the install section names the retired bootstrap script, \`headwater-bootstrap\`" \
    "$(history_plant '~~~\n## a comment\n~~~\n\n`tools/headwater-bootstrap.sh` is here.')"
same "  one that names the retired bootstrap script is red" \
    "the install section names the retired bootstrap script, \`headwater-bootstrap\`" \
    "$(history_plant '`tools/headwater-bootstrap.sh` fetches nothing any more.')"
same "  one that links an issue is red" \
    "the install section names a link to an issue, \`issues/7\`" \
    "$(history_plant '[The gap](https://github.com/headwater-ai/headwater/issues/757) is open.')"
same "  one that says what each engine release carries is red" \
    "the install section names the history of the archives, \`What each engine release carries\`" \
    "$(history_plant '**What each engine release carries.** Six archives.')"
same "  one that names a block by its place on the page is red" \
    "the install section names a block by its place on the page, \`the first block above\`" \
    "$(history_plant 'The tutorial installs from the same release as the first block above.')"
awk '/^## Status$/ { print "```"; print "tools/headwater-bootstrap.sh"; print "```"; print "" } { print }' "$readme" >"$scratch/order/history-fence.md"
same "  one that runs the retired script in a fence is red" \
    "the install section names the retired bootstrap script, \`headwater-bootstrap\`" \
    "$(release_history_judge "$scratch/order/history-fence.md" | sed 's/^[0-9]*: //')"
{ cat "$readme"; printf '%s\n' '' 'See `taxonomy-source` and issues/757.'; } >"$scratch/order/history-below.md"
same "  the same words below the install section pass" "" "$(release_history_judge "$scratch/order/history-below.md")"
same "  a page with no install section is red, not empty" \
    "no \`## Install\` heading, so there is no install section to read" \
    "$(release_history_judge "$scratch/order/renamed.md")"

# The tutorial names the install section of this page by its heading, in the
# document and in the page of the site that is built from it by hand. A rename
# of the heading that leaves either copy behind sends a reader to a section the
# page does not have. Nothing else compares the two: the tutorial suite reads
# the command blocks of the two copies and not this sentence.
#
# named_section_judge FILE README — the name FILE gives a section of the README,
# in `the README's *<name>* section`, the same words with `<em>`, or
# `README.md's '<name>'`, where the README has no `## <name>` heading. The
# last shape is the error message of `integrations/headwater-check/action.yml`,
# which sends an adopter on a runner with no archive to the install section.
# A FILE that names no section is refused too, because a judge with nothing to
# read passes everything. A FILE that names two sections has both judged.
named_section_judge() {
    _names=$(sed -e 's|</*em>|*|g' -e "s/README\.md's '\([^']*\)'/the README's *\1* section/g" "$1" | grep -o "the README's \*[^*]*\* section" | sed -e "s/^the README's \*//" -e 's/\* section$//' | sort -u)
    if [ -z "$_names" ]; then
        echo "no sentence names a section of the README"
        return
    fi
    printf '%s\n' "$_names" | while IFS= read -r _name; do
        grep -qxF "## $_name" "$2" || echo "the README has no \`## $_name\` heading"
    done
}

named_doc="$root/docs/tutorials/your-first-governed-corpus.md"
named_page="$root/site/tutorial/index.html"
same "  the tutorial document names a section the page has" "" "$(named_section_judge "$named_doc" "$readme")"
same "  the tutorial page of the site names a section the page has" "" "$(named_section_judge "$named_page" "$readme")"
sed "s/the README's \*Install\* section/the README's *Obtaining a named version* section/" "$named_doc" >"$scratch/order/tutorial.md"
same "  a tutorial document that names the heading of 2026-12-23 is red" \
    "the README has no \`## Obtaining a named version\` heading" \
    "$(named_section_judge "$scratch/order/tutorial.md" "$readme")"
sed "s|the README's <em>Install</em> section|the README's <em>Start here</em> section|" "$named_page" >"$scratch/order/tutorial.html"
same "  a tutorial page that names words of the page that are not a heading is red" \
    "the README has no \`## Start here\` heading" \
    "$(named_section_judge "$scratch/order/tutorial.html" "$readme")"
named_action="$root/integrations/headwater-check/action.yml"
same "  the error message of the headwater-check action names a section the page has" "" "$(named_section_judge "$named_action" "$readme")"
sed "s/README\.md's 'Install'/README.md's 'Obtaining a named version'/" "$named_action" >"$scratch/order/action.yml"
same "  an action whose error message names the heading of 2026-12-23 is red" \
    "the README has no \`## Obtaining a named version\` heading" \
    "$(named_section_judge "$scratch/order/action.yml" "$readme")"
named_upkeep="$root/integrations/headwater-upkeep/action.yml"
same "  the error message of the headwater-upkeep action names a section the page has" "" "$(named_section_judge "$named_upkeep" "$readme")"
sed "s/the README's \*Install\* section/the README/" "$named_doc" >"$scratch/order/tutorial-none.md"
same "  a tutorial document that names no section is red" \
    "no sentence names a section of the README" \
    "$(named_section_judge "$scratch/order/tutorial-none.md" "$readme")"
sed "s/the README's \*Install\* section describes it\./& Then read the README's *Releases* section./" "$named_doc" >"$scratch/order/tutorial-two.md"
same "  a tutorial document that names Install and then a section the page does not have is red" \
    "the README has no \`## Releases\` heading" \
    "$(named_section_judge "$scratch/order/tutorial-two.md" "$readme")"

# The count of steps on the Start here line is the count in the summary of the
# tutorial, which is the one place the tutorial states it.
#
# steps_judge README TUTORIAL — nothing when the two state one count.
steps_judge() {
    _readme_steps=$(grep '^\*\*Start here: ' "$1" | grep -oiE '[a-z]+ steps' | head -n 1 | tr 'A-Z' 'a-z')
    _tutorial_steps=$(grep '^summary: ' "$2" | grep -oiE '[a-z]+ steps' | head -n 1 | tr 'A-Z' 'a-z')
    [ -n "$_readme_steps" ] && [ "$_readme_steps" = "$_tutorial_steps" ] ||
        echo "the Start here line says \`$_readme_steps\`, and the summary of the tutorial says \`$_tutorial_steps\`"
}
same "  the Start here line and the summary of the tutorial state one count of steps" "" "$(steps_judge "$readme" "$named_doc")"
sed 's/^\(\*\*Start here: .*\)Fourteen steps/\1Twelve steps/' "$readme" >"$scratch/order/twelve.md"
same "  a Start here line that says twelve steps is red" \
    "the Start here line says \`twelve steps\`, and the summary of the tutorial says \`fourteen steps\`" \
    "$(steps_judge "$scratch/order/twelve.md" "$named_doc")"
sed 's/^\(summary: .*\)fourteen steps/\1fifteen steps/' "$named_doc" >"$scratch/order/fifteen.md"
same "  a tutorial whose summary says fifteen steps is red" \
    "the Start here line says \`fourteen steps\`, and the summary of the tutorial says \`fifteen steps\`" \
    "$(steps_judge "$readme" "$scratch/order/fifteen.md")"
sed -e 's/^\(\*\*Start here: .*\)Fourteen steps and about/\1About/' "$readme" >"$scratch/order/no-steps.md"
sed 's/^\(summary: .*\)fourteen steps/\1a few commands/' "$named_doc" >"$scratch/order/no-steps-tutorial.md"
same "  a page and a tutorial that both state no count are red, not equal" \
    "the Start here line says \`\`, and the summary of the tutorial says \`\`" \
    "$(steps_judge "$scratch/order/no-steps.md" "$scratch/order/no-steps-tutorial.md")"

# The Status blockquote counts the kinds of task in words: how many were
# measured, how many gained, how many lost and how many showed no effect. Case
# 5f reads `<n> of <m>` and no word, so these four are held here against the
# Summary section of the evaluation that the blockquote links first.
#
# status_counts_judge README EVALUATION — one line for each count that the two
# do not state alike, or that either does not state.
status_counts_judge() {
    _status=$(status_lines "$1" | tr 'A-Z' 'a-z')
    _summary=$(awk '/^## Summary[ \t]*$/ { s = 1; next } s && /^## / { exit } s' "$2" | tr 'A-Z' 'a-z')
    status_count measured 's/.*across the \([a-z]*\) kinds of task.*/\1/p' 's/.*each of the \([a-z]*\) actions.*/\1/p'
    status_count gained 's/.*helped on \([a-z]*\) kinds.*/\1/p' 's/^- \([a-z]*\) actions* gained.*/\1/p'
    status_count lost 's/.*it hurt on \([a-z]*\),.*/\1/p' 's/^- \([a-z]*\) actions* lost.*/\1/p'
    status_count 'no effect' 's/.*on \([a-z]*\) it made no difference.*/\1/p' 's/^- \([a-z]*\) actions* showed no detectable effect.*/\1/p'
}

# status_count LABEL STATUS-SED SUMMARY-SED — the one comparison, over the two
# texts that status_counts_judge read.
status_count() {
    _said=$(printf '%s\n' "$_status" | sed -n "$2" | head -n 1)
    _measured=$(printf '%s\n' "$_summary" | sed -n "$3" | head -n 1)
    [ -n "$_said" ] && [ "$_said" = "$_measured" ] ||
        echo "$1: Status says \`$_said\`, and the summary of the evaluation says \`$_measured\`"
}

counts_eval=$(status_evaluations "$readme" | head -n 1)
same "  Status counts the kinds of task as the summary of the evaluation does" "" "$(status_counts_judge "$readme" "$counts_eval")"
sed -e '/^> /s/across the eleven kinds of task/across the twelve kinds of task/' \
    -e '/^> /s/helped on two kinds/helped on three kinds/' \
    -e '/^> /s/It hurt on one,/It hurt on two,/' \
    -e '/^> /s/On seven it made no difference/On six it made no difference/' "$readme" >"$scratch/order/counts.md"
same "  a Status with each of the four counts changed is red on each" \
    "measured: Status says \`twelve\`, and the summary of the evaluation says \`eleven\`
gained: Status says \`three\`, and the summary of the evaluation says \`two\`
lost: Status says \`two\`, and the summary of the evaluation says \`one\`
no effect: Status says \`six\`, and the summary of the evaluation says \`seven\`" \
    "$(status_counts_judge "$scratch/order/counts.md" "$counts_eval")"
sed 's/^- Two actions gained/- Three actions gained/' "$counts_eval" >"$scratch/order/evaluation.md"
same "  an evaluation whose summary says three actions gained is red" \
    "gained: Status says \`two\`, and the summary of the evaluation says \`three\`" \
    "$(status_counts_judge "$readme" "$scratch/order/evaluation.md")"
sed '/^> /s/helped on two kinds/helped two kinds/' "$readme" >"$scratch/order/counts-none.md"
same "  a Status that no longer states a count in the words the judge reads is red" \
    "gained: Status says \`\`, and the summary of the evaluation says \`two\`" \
    "$(status_counts_judge "$scratch/order/counts-none.md" "$counts_eval")"
grep -v '^- Two actions gained' "$counts_eval" >"$scratch/order/evaluation-none.md"
same "  a count that neither the Status nor the evaluation states is red, not equal" \
    "gained: Status says \`\`, and the summary of the evaluation says \`\`" \
    "$(status_counts_judge "$scratch/order/counts-none.md" "$scratch/order/evaluation-none.md")"

# The five mutants that the last verify of PR #2670 left alive (#2620). Each
# case below is red on one of them, and the comment above it names the mutant.

# 1. `'Install'` changed to `'License'` in the error message of an action. The
#    page has a `## License` heading, so `named_section_judge` passes it. The
#    message sends an adopter to the install section, so the name is held.
# named_sections FILE — each section of the README that FILE names, one to a
# line, in the three shapes that named_section_judge reads.
named_sections() {
    sed -e 's|</*em>|*|g' -e "s/README\.md's '\([^']*\)'/the README's *\1* section/g" "$1" | grep -o "the README's \*[^*]*\* section" | sed -e "s/^the README's \*//" -e 's/\* section$//' | sort -u
}
same "  the error message of the headwater-upkeep action names the Install section and no other" \
    "Install" "$(named_sections "$named_upkeep")"
same "  the error message of the headwater-check action names the Install section and no other" \
    "Install" "$(named_sections "$named_action")"
sed "s/README\.md's 'Install'/README.md's 'License'/" "$named_upkeep" >"$scratch/order/upkeep-license.yml"
apt_planted "  an upkeep action whose message names License is read as License, which the page has and the message does not mean" \
    "$named_upkeep" "$scratch/order/upkeep-license.yml" \
    "License|" "$(named_sections "$scratch/order/upkeep-license.yml")|$(named_section_judge "$scratch/order/upkeep-license.yml" "$readme")"

# 2. The `<pre` pattern of order_judge anchored at column one.
same "  an indented <pre> block above the problem is red" \
    "$order_problem: a \`<pre>\` block$order_above" "$(order_plant indented-pre '  <pre>' '  headwater check' '  </pre>')"

# 3. The `s && /^## / { exit }` of status_counts_judge removed, so that a
#    bullet of a later section is read as a bullet of the Summary.
{
    grep -v '^- Two actions gained' "$counts_eval"
    printf '%s\n' '' '## A later section' '' '- Two actions gained: move a document, +2.1 points, and add a document, +1.0 points.'
} >"$scratch/order/evaluation-later.md"
apt_planted "  a gained bullet below the Summary section is not the Summary's" \
    "$counts_eval" "$scratch/order/evaluation-later.md" \
    "gained: Status says \`two\`, and the summary of the evaluation says \`\`" \
    "$(status_counts_judge "$readme" "$scratch/order/evaluation-later.md")"

# 4. "about twenty minutes" on the Start here line. The tutorial states the
#    time once, in the list under *Before you start*, and the two are compared
#    without case.
#
# minutes_judge README TUTORIAL — nothing when the two state one time.
minutes_judge() {
    _readme_minutes=$(grep '^\*\*Start here: ' "$1" | grep -oiE 'about [a-z]+ minutes' | head -n 1 | tr 'A-Z' 'a-z')
    _tutorial_minutes=$(grep -iE '^- about [a-z]+ minutes' "$2" | grep -oiE 'about [a-z]+ minutes' | head -n 1 | tr 'A-Z' 'a-z')
    [ -n "$_readme_minutes" ] && [ "$_readme_minutes" = "$_tutorial_minutes" ] ||
        echo "the Start here line says \`$_readme_minutes\`, and the tutorial says \`$_tutorial_minutes\`"
}
same "  the Start here line and the tutorial state one time" "" "$(minutes_judge "$readme" "$named_doc")"
sed 's/^\(\*\*Start here: .*\)about twenty minutes/\1about five minutes/' "$readme" >"$scratch/order/five-minutes.md"
apt_planted "  a Start here line that says about five minutes is red" \
    "$readme" "$scratch/order/five-minutes.md" \
    "the Start here line says \`about five minutes\`, and the tutorial says \`about twenty minutes\`" \
    "$(minutes_judge "$scratch/order/five-minutes.md" "$named_doc")"
sed 's/^\(\*\*Start here: .*\)about twenty minutes/\1About Twenty minutes/' "$readme" >"$scratch/order/capital-minutes.md"
apt_planted "  a Start here line that states the same time with capitals is equal" \
    "$readme" "$scratch/order/capital-minutes.md" \
    "" "$(minutes_judge "$scratch/order/capital-minutes.md" "$named_doc")"
sed 's/^- About twenty minutes\.$/- About forty minutes./' "$named_doc" >"$scratch/order/forty-minutes.md"
apt_planted "  a tutorial that says about forty minutes is red" \
    "$named_doc" "$scratch/order/forty-minutes.md" \
    "the Start here line says \`about twenty minutes\`, and the tutorial says \`about forty minutes\`" \
    "$(minutes_judge "$readme" "$scratch/order/forty-minutes.md")"
sed 's/^\(\*\*Start here: .*\) and about twenty minutes/\1/' "$readme" >"$scratch/order/no-minutes.md"
grep -v '^- About twenty minutes\.$' "$named_doc" >"$scratch/order/no-minutes-tutorial.md"
same "  a page and a tutorial that both state no time are red, not equal" \
    "the Start here line says \`\`, and the tutorial says \`\`" \
    "$(minutes_judge "$scratch/order/no-minutes.md" "$scratch/order/no-minutes-tutorial.md")"

# 5. "both of them changes to code" in Status. The Summary of the evaluation
#    names each action that gained, in its "gained" bullet. Two actions of the
#    eleven change code: `change governed code` and `refactor across files`, and
#    the evaluation calls them the code rows. So Status may say "changes to
#    code" only while every action of that bullet is one of the two.
#
# gained_actions EVALUATION — each action the "gained" bullet of the Summary
# names, one to a line, with its points removed.
gained_actions() {
    awk '/^## Summary[ \t]*$/ { s = 1; next } s && /^## / { exit } s' "$1" |
        grep -iE '^- [a-z]+ actions? gained: ' | head -n 1 |
        sed -e 's/^[^:]*: //' -e 's/\.[ \t]*$//' -e 's/, [+-][0-9.]* points//g' -e 's/, and /|/g' -e 's/ and /|/g' -e 's/, /|/g' |
        tr '|' '\n' | grep .
}

# gained_kind_judge README EVALUATION — nothing when Status says that the kinds
# that gained are changes to code and every action that gained is a code row.
gained_kind_judge() {
    _kind=$(status_lines "$1" | sed -n 's/.*helped on [a-z]* kinds, both of them changes to \([a-z]*\)\..*/\1/p' | head -n 1)
    _gained=$(gained_actions "$2")
    if [ -z "$_gained" ]; then
        echo "the summary of the evaluation names no action that gained"
        return
    fi
    if [ "$_kind" != code ]; then
        echo "Status says the kinds that gained are changes to \`$_kind\`, and the judge knows the code rows alone"
        return
    fi
    printf '%s\n' "$_gained" | grep -vxF -e 'change governed code' -e 'refactor across files' | while IFS= read -r _action; do
        echo "Status says the kinds that gained are changes to code, and the summary of the evaluation says \`$_action\` gained, which is not a code row"
    done
}
same "  the gained bullet of the evaluation names two actions" \
    "refactor across files|change governed code" "$(gained_actions "$counts_eval" | routes_joined)"
same "  Status calls the kinds that gained changes to code, and each action that gained is a code row" \
    "" "$(gained_kind_judge "$readme" "$counts_eval")"
sed '/^> /s/both of them changes to code\./both of them changes to prose./' "$readme" >"$scratch/order/prose.md"
apt_planted "  a Status that calls them changes to prose is red" \
    "$readme" "$scratch/order/prose.md" \
    "Status says the kinds that gained are changes to \`prose\`, and the judge knows the code rows alone" \
    "$(gained_kind_judge "$scratch/order/prose.md" "$counts_eval")"
sed 's/^- Two actions gained: refactor across files,/- Two actions gained: move a document,/' "$counts_eval" >"$scratch/order/evaluation-moved.md"
apt_planted "  an evaluation whose gained bullet names another action is red, and names it" \
    "$counts_eval" "$scratch/order/evaluation-moved.md" \
    "Status says the kinds that gained are changes to code, and the summary of the evaluation says \`move a document\` gained, which is not a code row" \
    "$(gained_kind_judge "$readme" "$scratch/order/evaluation-moved.md")"
sed '/^> /s/both of them changes to code\./both of them in code./' "$readme" >"$scratch/order/kind-none.md"
apt_planted "  a Status that no longer says what the kinds are changes to is red" \
    "$readme" "$scratch/order/kind-none.md" \
    "Status says the kinds that gained are changes to \`\`, and the judge knows the code rows alone" \
    "$(gained_kind_judge "$scratch/order/kind-none.md" "$counts_eval")"
same "  an evaluation whose gained bullet stands below the Summary is red" \
    "the summary of the evaluation names no action that gained" \
    "$(gained_kind_judge "$readme" "$scratch/order/evaluation-later.md")"

echo
echo "$passed passed, $failed failed"
[ "$failed" -eq 0 ]
