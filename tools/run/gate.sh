#!/bin/sh
# The gate a build passes before its pull request: `pre-pr.sh`, `clippy.sh` and
# `mutants.sh`, in one call, with one file that says what each one answered.
#
#     sh tools/run/gate.sh <issue|none> <scratch>            writes <scratch>/gate-result.txt
#     sh tools/run/gate.sh <issue|none> <scratch> --cases    writes <scratch>/gate-cases.txt
#
# A builder started the three scripts itself, and waited on each. Over 76
# builder transcripts that was 1,134 wait calls and 77 hours (#2872). A failure
# in the first also hid a failure in the last, so one repair followed another.
# Here all three run although one fails, and a reader is woken once for what
# all of them found.
#
# The working directory is the builder's tree, or a directory in it. The steps
# are the scripts of that tree and never the ones beside this file: `clippy.sh`
# and `mutants.sh` read the tree they stand in, so a caller in another tree
# would otherwise get a pass for the wrong source. This script never pushes,
# calls no `gh` and starts no `claude`.
#
# Exit 0 is a pass and exit 1 a failure, and each leaves a result file. Exit 2
# is a refusal, or a step that could not answer: it is said on standard error,
# and there is no result file. Exit 130 is a signal, with no result file. The
# old result file goes before anything runs, and the new one is moved into
# place whole, so a run that was stopped never leaves an old `pass`.
#
# # THE RESULT FILE
#
# This script owns the format, and no other document states it. A field is
# separated from the next by one TAB, written \t here.
#
#     GATE: pass | fail at <step>[, <step>]
#     HEAD: <full sha of the tree when the last step ended>
#     RUN: <step>\t<exit>\t<log>\t<command as typed>
#     SAID: <step>\t<first line that the step printed>
#     MOVED: <file>
#     FAILED: <step>\t<log>
#       <failing lines, each indented two spaces>
#
# `GATE:` is line 1 and `HEAD:` is line 2. There is one `RUN:` line for each of
# `pre-pr`, `clippy` and `mutants`, in that order. <log> is the absolute path of
# the standard output of the step, and the standard error is beside it, with
# `.err` for `.out`. A step that did not run has `-` as its exit and the reason
# in place of the log. A step can fail with an exit of 0, by the rules below.
#
# `SAID:` has one line for `pre-pr`, one for `mutants`, and one for `clippy`
# when it did not run. It keeps `MUTANTS: not run, ...` and `site review
# skipped` in view under a `GATE: pass`.
#
# `MOVED:` has one line for each file that this script committed. `FAILED:` has
# one block for each log that holds a failure, so a step can have several. A
# block has at most 60 lines, then one line with the count left out and a path.
#
# # THE STEPS, one at a time, because `mutants.sh` writes each mutant into the
# # tree that the other two read
#
# A tree with uncommitted work at the start is a failure at `pre-pr` and not a
# refusal, because the builder can repair it. Nothing runs and nothing is put
# back: a change under `engine/` can be a mutant that a killed run left (#2731).
#
# `pre-pr` is `pre-pr.sh <issue>`. After an exit 0 this script commits what the
# regenerate moved, through the commit hook, so that `HEAD:` names the tree that
# was tested. It adds the paths that `git status` names, and it commits none of
# them, and fails `pre-pr`, on any of these:
#   - a file under `docs/taxonomies/`, or `docs/evaluations/n8n-worked-example.md`.
#     Those are figures of a run, and the builder reads that diff (HW-PD-0028).
#   - an untracked file that `generate.log` does not name as a projection. No
#     step declared it, so it is not committed without a word.
#   - a commit that the hook refuses. The files stay staged.
#
# `clippy` is `tools/engine/clippy.sh`. Every exit but 0 fails it, except a host
# with no `docker`: there the step did not run, `SAID:` says so, and CI runs it.
#
# `mutants` is `mutants.sh <issue>`, whose exit is 0 on every reading, so its
# first line is what is read. A survivor fails the step until it is answered:
# the builder holds it with a case, or says why no case can (HW-PD-0031). An
# answer is one line of `<scratch>/survivors.tsv`, which the builder writes:
#
#     <survivor without its :line:column>\t<reason>
#
# The position is left out because an edit above the line moves it. One line
# answers one survivor, so two survivors with one text need two lines, and an
# answer cannot hide a second, new one. A line with no reason answers nothing.
# Tests that fail before any mutant is tried fail the step. Any other `not run`
# passes, and `SAID:` states it. A first line that this script does not know is
# exit 2, and so is a `RESTORED: failed`, because the tree then holds a mutant.
# When `pre-pr` failed at `fetch`, `merge` or `build`, the mutants are skipped,
# because their baseline would fail for the same cause.
#
# At the end, the tree must be as it was after `pre-pr`. When HEAD moved or a
# file changed, something else wrote the tree under the gate, and that is exit 2.
#
# # --cases
#
# For the push that adds only the cases that a verifier named. `pre-pr.sh` must
# not merge there, because `cases-only.sh` reads the files of the merge. So it
# runs `--only fmt,build,check,fixtures`, and then clippy, and no mutants. It
# commits nothing, and any file that moved fails it. It writes its own file, so
# a part of the gate never replaces the full one that a pull request cites.
#
# # WHAT IT DOES NOT DO
#
#   - After a failure at `fmt` or `site`, `pre-pr.sh` stops, so its later steps
#     are read by the next gate and not by this one.
#   - It puts no bound on a step. `clippy.sh` waits on its lock for as long as
#     another run holds it (HW-OBL-0293 item 7).
#   - `mutants.sh` stops at its own cap, and the mutants after it are unread.
#     The gate says so and passes (HW-OBL-0290 item 10).
#   - On INT, TERM or HUP it ends the step that runs and the direct children of
#     it. A `cargo` below those can run on after a stopped `pre-pr.sh`
#     (HW-OBL-0290 item 5). A stopped `mutants.sh` is waited for, because it
#     then puts `engine/` back. The gate starts no process of its own that can
#     outlive it.
#
# The logs of each run are in a new directory, `<scratch>/gate-XXXXXX`, and
# nothing is removed. The steps get `HEADWATER_SCRATCH`, because a caller
# outside the harness has no `CLAUDE_JOB_DIR`, and `pre-pr.sh --failed` would
# then find no record. It is the parent of <scratch> when <scratch> has the name
# that the two scripts add, `issue-<N>` or `run-lessons`, and else <scratch>.
# For a fixture, `HW_GATE_PRE_PR`, `HW_GATE_CLIPPY` and `HW_GATE_MUTANTS` name a
# script to run in place of a step.

set -u

limit=60
tab=$(printf '\t')

refuse() { printf 'gate: %s\n' "$1" >&2; exit 2; }
usage() {
    sed -n '/^#     sh tools\/run\/gate.sh/p' "$0" | sed 's/^# *//' >&2
    exit 2
}

# --- the arguments -------------------------------------------------------------
[ $# -eq 2 ] || [ $# -eq 3 ] || usage
issue=$1
case $issue in
    none) own=run-lessons ;;
    '' | *[!0-9]*) refuse "\`$issue\` is not an issue number or \`none\`." ;;
    *) own=issue-$issue ;;
esac
cases='' file=gate-result.txt
if [ $# -eq 3 ]; then
    [ "$3" = --cases ] || refuse "\`$3\` is not \`--cases\`."
    cases=yes file=gate-cases.txt
fi
scratch=$(cd "$2" 2>/dev/null && pwd -P) || refuse "there is no scratch directory at \`$2\`."
result=$scratch/$file
rm -f -- "$result" || refuse "cannot remove the old $result."

# --- the tree --------------------------------------------------------------------
tree=$(git rev-parse --show-toplevel 2>/dev/null) || refuse 'not inside a git worktree.'
cd "$tree" && tree=$(pwd -P) || refuse "cannot enter $tree."
gitdir=$(cd "$(git rev-parse --absolute-git-dir)" && pwd -P)
common=$(cd "$(git rev-parse --git-common-dir)" && pwd -P)
[ "$gitdir" != "$common" ] || refuse 'this is the main checkout, and a build never runs here.'
branch=$(git symbolic-ref --short -q HEAD)
case $branch in
    '') refuse 'the tree is on a detached HEAD, and a build runs on its own branch.' ;;
    main) refuse 'the tree is on `main`, and a build runs on its own branch.' ;;
esac
case $scratch/ in "$tree"/*) refuse "the scratch directory $scratch is inside the tree, so its logs would read as uncommitted work." ;; esac

logs=$(mktemp -d "$scratch/gate-XXXXXX") || refuse "cannot make a log directory in $scratch."
case ${scratch##*/} in "$own") HEADWATER_SCRATCH=${scratch%/*} ;; *) HEADWATER_SCRATCH=$scratch ;; esac
export HEADWATER_SCRATCH
pre_pr=${HW_GATE_PRE_PR:-$tree/tools/run/pre-pr.sh}
clippy=${HW_GATE_CLIPPY:-$tree/tools/engine/clippy.sh}
mutants=${HW_GATE_MUTANTS:-$tree/tools/run/mutants.sh}
only='fmt,build,check,fixtures'

# The parts of the result file, put together at the end.
: > "$logs/run"; : > "$logs/said"; : > "$logs/moved"; : > "$logs/failed"
failed_steps=''
# fail_step STEP: name it once on line 1.
fail_step() {
    case ", $failed_steps," in *", $1,"*) ;; *) failed_steps="${failed_steps:+$failed_steps, }$1" ;; esac
}
row() { printf 'RUN: %s\t%s\t%s\t%s\n' "$1" "$2" "$3" "$4" >> "$logs/run"; }
said() { printf 'SAID: %s\t%s\n' "$1" "$2" >> "$logs/said"; }

# changed: what `git status` names, one `XY path` to a line, and nothing for a
# clean tree. `-z` keeps a name with a space or an accent as it is.
changed() {
    git status --porcelain -z --untracked-files=all --no-renames > "$logs/status.z" || refuse 'git status failed.'
    tr '\0' '\n' < "$logs/status.z"
}
# state: one line that differs when HEAD, the set of changed files or the content
# of a tracked file differs.
state() {
    changed > "$logs/status"
    printf '%s %s %s\n' "$(git rev-parse HEAD)" "$(cksum < "$logs/status")" "$(git diff HEAD | cksum)"
}

# --- the failing lines of a log ----------------------------------------------------
# reading KIND LOG: the lines of LOG that say what failed.
reading() {
    case $1 in
        # The commit gate prints every advisory finding, 27,000 lines on a run
        # that passes. So this takes what `.githooks/pre-commit` takes: the line
        # on the engine range, the section `blocks a strict run`, and each
        # finding whose location line ends in `error`, with the lines indented
        # under it. It passes over `not reported`, which the hook does not: those
        # findings are suppressed and block nothing, and a run that passes has
        # about 150 of them. A line that opens with a number is the count of the
        # findings and not one of them.
        check) awk '
            /^[^ ]/ { section = $0; show = 0 }
            section == "not reported" { next }
            index($0, "this corpus asks for engine") { print; next }
            section == "blocks a strict run" { if (NF) print; next }
            { at = match($0, /[^ ]/); indent = at - 1 }
            show && at > 0 && indent > base { print; next }
            / error$/ && NF > 1 && $1 !~ /^[0-9]+$/ { print; show = 1; base = indent; next }
            { show = 0 }
        ' "$2" ;;
        # What `generate`, `generate --check` and a git hook print. A hook indents
        # the report of `generate --check` under words of its own, and it prints
        # suppressed findings too, so the lines that failed can be the last of
        # 500. Three things are left out, at any indent, and every other line is
        # kept. In a list of projections, that is each one that is current: it has
        # `unchanged` under it, or nothing, or that the site build writes it. The
        # list of what `generate` does not write goes whole. So does a finding
        # that says `not reported (`, because it is suppressed.
        report) awk '
            function flush() { if (block != "" && !drop) print block; block = "" }
            { at = match($0, /[^ ]/); indent = at - 1 }
            block != "" && at > 0 && indent > base {
                block = block "\n" $0
                if (/^ *not reported \(/) drop = 1
                next
            }
            { flush() }
            list && at > 0 && indent <= top { list = 0 }
            /^Auto-merging / { next }
            /^ *projections(,|$)/ { list = 1; top = indent; title = $0; held = ""; next }
            /^ *what this verb does not write/ { list = 2; top = indent; next }
            list == 2 || (list == 1 && !NF) { next }
            list == 1 && indent == top + 2 { held = $0; next }
            list == 1 && (/^ *unchanged$/ || /^ *built at publish time /) { next }
            list == 1 {
                if (title != "") print title
                if (held != "") print held
                title = held = ""
                print
                next
            }
            / error$/ && NF > 1 && $1 !~ /^[0-9]+$/ { block = $0; base = indent; drop = 0; next }
            { print }
            END { flush() }
        ' "$2" ;;
        # cargo, clippy and cargo-mutants: from each error to the next blank
        # line, each test that failed, and what it printed, blank lines and all.
        cargo) awk '
            /^failures:$/ || /^test result: / { stdout = 0 }
            /^---- .* stdout ----$/ { stdout = 1 }
            stdout { print; next }
            /^test .* FAILED$/ || /^test result: FAILED/ { print; next }
            /^(error|ERROR)/ { show = 1 }
            show { print }
            !NF { show = 0 }
        ' "$2" ;;
        # A fixture suite: from each FAIL to the next case that passed.
        suite) awk '
            /^ *FAIL/ { show = 1 }
            /^ *ok / || /^#/ { show = 0 }
            show
        ' "$2" ;;
        # The block of `pre-pr.sh`: each line that is not good news.
        block) grep -vE -e ': ok$' -e '^SUITE: (pass|not run)' -e '^BUILT: /' -e '^MERGED: origin/main at ' \
            -e ': not selected$' -e '^LOGS: ' "$2" ;;
        *) cat "$2" ;;
    esac
}
# show STEP LOG LINES [ALL]: one FAILED block with the lines in the file LINES. ALL
# is the path that the count of the rest names, and LOG when it is not given.
show() {
    fail_step "$1"
    total=$(wc -l < "$3" | tr -d ' ')
    {
        printf 'FAILED: %s\t%s\n' "$1" "$2"
        head -n "$limit" "$3" | sed 's/^/  /'
        [ "$total" -le "$limit" ] || printf '  %s more lines are in %s\n' "$((total - limit))" "${4:-$2}"
    } >> "$logs/failed"
}
# show_log STEP KIND LOG: the block of a log. When no line of it reads as a
# failure, the block has its last lines and says so.
show_log() {
    if [ ! -f "$3" ]; then
        printf '(there is no such file)\n' > "$logs/lines"
    else
        reading "$2" "$3" > "$logs/lines"
        if [ ! -s "$logs/lines" ]; then
            { echo '(no line of this log reads as a failure, so its last lines follow)'; tail -n $((limit - 1)) "$3"; } > "$logs/lines"
        fi
    fi
    show "$1" "$3" "$logs/lines"
}

# finish: put the result file in place, print its path and line 1, and exit.
finish() {
    verdict=pass
    [ -z "$failed_steps" ] || verdict="fail at $failed_steps"
    {
        printf 'GATE: %s\nHEAD: %s\n' "$verdict" "$(git rev-parse HEAD)"
        cat "$logs/run" "$logs/said" "$logs/moved" "$logs/failed"
    } > "$logs/result" && mv -- "$logs/result" "$result" || refuse "cannot write $result."
    printf '%s\nGATE: %s\n' "$result" "$verdict"
    [ "$verdict" = pass ]
    exit
}

# --- a signal ----------------------------------------------------------------------
running='' pid=''
stopped() {
    trap '' INT TERM HUP
    case $running in
        '') ;;
        mutants)
            # Its `timeout` alone, which ends the group of the tool. Then
            # `mutants.sh` runs on and puts `engine/` back, and no signal may
            # reach the `git checkout` that does it. The signal is sent again,
            # because `mutants.sh` can be on its way to the start of the tool.
            #
            # The loop is this shell and no job of it. A job inherits the
            # ignored signals of the line above, so the `kill` that was to end
            # one did nothing, and 187 of them ran on one host. `sleep` is a
            # foreground child, and to wait for it the shell also collects the
            # step when that has ended, so `kill -0` then fails.
            while kill -0 "$pid"; do pkill -TERM -P "$pid" -x timeout; sleep 1; done 2>/dev/null
            [ -z "$(git status --porcelain -- engine)" ] ||
                echo 'gate: engine/ is changed after the stopped mutants run. Read `git diff -- engine` before you commit.' >&2
            ;;
        *)
            # The children are read first, because they lose their parent with it.
            children=$(pgrep -P "$pid")
            kill -TERM "$pid" $children 2>/dev/null
            wait "$pid"
            ;;
    esac
    echo "gate: stopped by a signal${running:+ during $running}, with no result file ($logs)." >&2
    exit 130
}
trap stopped INT TERM HUP

# step NAME SCRIPT [ARG...]: run one step, and leave its exit in `$status`, its
# streams in `$o` and `$e` and its first line in `$first`. It is started with `&`
# and waited for, because a shell runs no trap while a foreground child runs.
step() {
    running=$1 o=$logs/$1.out e=$logs/$1.err
    shift
    sh "$@" > "$o" 2> "$e" &
    pid=$!
    wait "$pid"
    status=$?
    first=$(sed -n 1p "$o")
    typed="sh $*"
    running=''
}
# no_answer STEP WHY: a step that could not answer is exit 2, with its logs.
no_answer() {
    printf 'gate: %s: %s (%s, %s)\n' "$1" "$2" "$logs/$1.out" "$logs/$1.err" >&2
    exit 2
}

# --- uncommitted work ----------------------------------------------------------------
changed > "$logs/start"
if [ -s "$logs/start" ]; then
    why='not run, the tree has uncommitted work'
    row pre-pr - "$why" "sh $pre_pr $issue${cases:+ --only $only}"
    row clippy - "$why" "sh $clippy"
    row mutants - "$why" "sh $mutants $issue"
    said pre-pr "$why"
    said clippy "$why"
    said mutants "$why"
    {
        echo 'The tree has uncommitted work, so no step ran. A change under engine/ can be a mutant that a killed run left: read `git diff` before you commit.'
        cat "$logs/start"
    } > "$logs/lines"
    show pre-pr - "$logs/lines" "$logs/start"
    finish
fi

# --- pre-pr ----------------------------------------------------------------------------
set -- "$pre_pr" "$issue"
[ -z "$cases" ] || set -- "$@" --only "$only"
step pre-pr "$@"
pre_logs=$(sed -n 's/^LOGS: //p' "$o" | tail -n 1)
case $cases:$status:$first in
    :0:'PRE-PR: ok'* | yes:0:'PRE-PR: partial ok'* | *:1:'PRE-PR: failed at '* | *:1:'PRE-PR: partial, failed at '*) ;;
    *) no_answer pre-pr "exit $status, and a first line that is no answer: \`$first\`" ;;
esac
row pre-pr "$status" "$o" "$typed"
said pre-pr "$first"

failed_at=''
if [ "$status" -ne 0 ]; then
    failed_at=${first#*failed at }
    failed_at=${failed_at%% *}
    show_log pre-pr block "$o"
    # Each log that a line of the block names in parentheses. A skipped site
    # review names one too, and it is no failure.
    grep -v '^SITE: skipped' "$o" | sed -n 's/.*(\(\/.*\.log\)).*/\1/p' > "$logs/named"
    # A merge that failed with no conflicting path has its reason in the log
    # alone (HW-OBL-0249).
    if grep -q '^MERGED: conflict on ' "$o"; then printf '%s\n' "$pre_logs/merge.log" >> "$logs/named"; fi
    for suite in $(sed -n 's/^FIXTURES: failed: *//p' "$o"); do
        printf '%s/%s.log\n' "$pre_logs" "$(printf '%s' "$suite" | tr / -)" >> "$logs/named"
    done
    while IFS= read -r log; do
        case ${log##*/} in
            check.log | check-change.log) kind=check ;;
            generate.log | generate-check.log | merge.log) kind=report ;;
            build.log | suite.log) kind=cargo ;;
            *.sh.log) kind=suite ;;
            *) kind=whole ;;
        esac
        show_log pre-pr "$kind" "$log"
    done < "$logs/named"
else
    changed > "$logs/changed"
    # Why a file is not committed here, one line for each, or nothing.
    : > "$logs/kept"
    while IFS= read -r entry; do
        path=${entry#???}
        if [ -n "$cases" ]; then
            why='a run of --cases commits nothing'
        else
            why=''
            case $path in
                docs/taxonomies/* | docs/evaluations/n8n-worked-example.md) why='a figure of a run: read its diff and commit it' ;;
                *)
                    case $entry in '??'*)
                        # The path of a projection follows its kind, on a line of its own.
                        awk -v p="$path" '/^[^ ]/ { list = /^projections/ } list && /^  [^ ]/ { sub(/^  [^ ]+ /, ""); if ($0 == p) found = 1 } END { exit !found }' \
                            "$pre_logs/generate.log" 2>/dev/null || why='untracked, and no step declared it'
                    esac ;;
            esac
        fi
        [ -z "$why" ] || printf '%s (%s)\n' "$entry" "$why" >> "$logs/kept"
    done < "$logs/changed"
    if [ -s "$logs/kept" ]; then
        {
            echo 'The step passed and moved files, and none is committed:'
            cat "$logs/kept"
            echo 'All that moved:'
            cat "$logs/changed"
        } > "$logs/lines"
        show pre-pr "$o" "$logs/lines" "$logs/changed"
    elif [ -s "$logs/changed" ]; then
        # `$logs/status.z` still has the names as git wrote them.
        cut -c4- "$logs/changed" | tr '\n' '\0' > "$logs/add.z"
        if git --literal-pathspecs add --pathspec-from-file="$logs/add.z" --pathspec-file-nul > "$logs/commit.log" 2>&1 &&
            git commit -m 'Commit what the regenerate of the gate moved' >> "$logs/commit.log" 2>&1; then
            cut -c4- "$logs/changed" | sed 's/^/MOVED: /' > "$logs/moved"
            changed > "$logs/lines"
            [ ! -s "$logs/lines" ] || show pre-pr "$logs/commit.log" "$logs/lines"
        else
            { echo 'The commit of what the regenerate moved was refused, and the files are staged:'; reading report "$logs/commit.log"; } > "$logs/lines"
            show pre-pr "$logs/commit.log" "$logs/lines"
        fi
    fi
fi
settled=$(state) || exit 2

# --- clippy ----------------------------------------------------------------------------
step clippy "$clippy"
no_docker=$(grep -m 1 -F 'clippy.sh: no docker here' "$e")
if [ "$status" -eq 2 ] && [ -n "$no_docker" ]; then
    row clippy - 'not run, this host has no docker' "$typed"
    said clippy "$no_docker"
else
    row clippy "$status" "$o" "$typed"
    [ "$status" -eq 0 ] || show_log clippy cargo "$e"
fi

# --- mutants ---------------------------------------------------------------------------
skip=''
case $failed_at in fetch | merge | build) skip="not run, pre-pr failed at $failed_at" ;; esac
[ -z "$cases" ] || skip='not run, --cases reads no mutants'
if [ -n "$skip" ]; then
    row mutants - "$skip" "sh $mutants $issue"
    said mutants "$skip"
else
    step mutants "$mutants" "$issue"
    [ "$status" -eq 0 ] || no_answer mutants "exit $status"
    ! grep -q '^RESTORED: failed' "$o" || no_answer mutants 'the tree still holds a mutant'
    row mutants 0 "$o" "$typed"
    said mutants "$first"
    alive=''
    case $first in
        'MUTANTS: none, '* | 'MUTANTS: none survived of '*) ;;
        'MUTANTS: not run, the tests fail before any mutant is tried'*)
            show_log mutants cargo "$(printf '%s\n' "$first" | sed 's/^[^(]*(\(.*\))$/\1/')"
            show_log mutants cargo "$(sed -n 's/^LOGS: //p' "$o" | tail -n 1)/mutants.out/log/baseline.log"
            ;;
        'MUTANTS: not run, engine/ has an uncommitted change'*)
            # After a pre-pr that failed, what it moved is what is uncommitted.
            case $failed_steps in *pre-pr*) ;; *) no_answer mutants 'engine/ changed under the gate' ;; esac
            ;;
        'MUTANTS: not run, '*) ;;
        'MUTANTS: stopped at the cap of '*' survived of '*) alive=${first#*, } ;;
        'MUTANTS: '[0-9]*' survived of '*) alive=${first#MUTANTS: } ;;
        *) no_answer mutants "a first line that is no answer: \`$first\`" ;;
    esac
    if [ -n "$alive" ]; then
        sed -n 's/^  //p' "$o" > "$logs/survivors"
        [ "${alive%% *}" = "$(wc -l < "$logs/survivors" | tr -d ' ')" ] || no_answer mutants "it counts ${alive%% *} survivors and does not name that many"
        answers=$scratch/survivors.tsv
        [ -f "$answers" ] || answers=/dev/null
        # Each answer is used up by one survivor. The first file is the answers.
        awk -v list="$logs/unanswered" -v notes="$logs/notes" '
            BEGIN { FS = "\t"; printf "" > list; printf "" > notes }
            FILENAME != ARGV[2] { if ($2 ~ /[^ \t\r]/) left[$1]++; next }
            {
                key = $0
                if (match(key, /:[0-9]+:[0-9]+: /)) key = substr(key, 1, RSTART - 1) ": " substr(key, RSTART + RLENGTH)
                seen[key]++
                if (left[key] > 0) { left[key]--; used[key]++; next }
                print > list
                open[key] = 1
            }
            END {
                for (key in open) if (used[key]) printf "%d survivors have this text and %d is answered, and each needs a line of its own: %s\n", seen[key], used[key], key > notes
            }
        ' "$answers" "$logs/survivors"
        if [ -s "$logs/unanswered" ]; then
            show mutants "$o" "$logs/unanswered" "$logs/unanswered"
            {
                LC_ALL=C sort "$logs/notes" | sed 's/^/  /'
                printf '  Hold each one with a case, or answer it with a line in %s: the survivor without its :line:column, a TAB, and the reason no case can hold it.\n' "$scratch/survivors.tsv"
            } >> "$logs/failed"
        fi
    fi
fi

# --- the tree is what the steps read ------------------------------------------------------
now=$(state) || exit 2
[ "$now" = "$settled" ] || refuse "the tree changed after pre-pr ended, so no step answers for it: it was \`$settled\` and is \`$now\` ($logs)."
finish
