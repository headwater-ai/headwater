#!/bin/sh
# What holds every shell script that `tools/run/pre-pr.sh` or a CI workflow
# runs: each directory or file it makes with `mktemp` goes when the script
# exits, fails or is interrupted.
#
# Run it from anywhere:
#     sh tools/repo/scratch-cleanup-fixtures.sh
#
# # THE DEFECT THIS SUITE EXISTS FOR
#
# A suite that makes scratch with `mktemp` and removes it on its last line
# leaves the scratch behind when a case fails under `set -e`, when the suite
# exits early, and when it is interrupted. Before #2164,
# `tools/probe/oracle-fixtures.sh` left 2.77 GB in the temporary directory
# after one `kill -TERM`, and two `pre-pr.sh` runs at once then filled the
# per-user tmpfs quota of the host and failed 58 of 198 oracle cases. After
# slice A of #2164 added the traps, the verifier removed the EXIT trap again
# and every suite stayed green, because nothing read the trap. This suite
# reads it.
#
# # WHAT IT HOLDS
#
# THE POPULATION is not a list. It is every `*.sh` path named on a line that
# is not a comment in `.github/workflows/*.yml`, together with every path in
# the default fixture list of `tools/run/pre-pr.sh`, each suite that script
# runs by name alone, and `tools/probe/grader-check.sh`, which runs those before
# a paid session. It is read fresh on every run.
# A suite that CI starts to run enters it with no edit to this file. A path
# that is not a file in the tree (a generated script under `$RUNNER_TEMP`) is
# not read.
#
# THE CASE, for each file of the population that calls `mktemp` on a line
# that is not a comment:
#
# 1. Each `mktemp` result is held by a variable: `name=$(mktemp ...)`. A
#    `mktemp` whose result no variable holds cannot be removed by name.
# 2. That variable is named, as `$name` or `${name}`, in the body of a `trap`
#    on `EXIT` (or `0`), or in the body of the function such a trap calls.
#    Or the template of the `mktemp` is under a variable that rule 2 covers
#    (`$(mktemp -d "$fix/case.XXXXXX")` under a trapped `$fix`), because the
#    trap removes the parent with everything in it.
# 3. The file traps `INT` and `TERM`. Under `dash`, which is `/bin/sh` on the
#    runners and on the build host, an `EXIT` trap alone does not run when a
#    signal ends the script. `trap 'exit 130' INT` and `trap 'exit 143' TERM`
#    beside the `EXIT` trap, or one trap that names all three, make the
#    signal an exit that runs the `EXIT` trap.
# 4. A later `EXIT` trap, or `trap - EXIT`, replaces the one before it. A
#    name the earlier trap removes and the later one does not is left
#    behind, unless a line between the two removes it (`rm`, `scratch_rm`,
#    `rmdir`, `git worktree remove`, or a call to a function that runs `rm` on it).
#    `.githooks/fixtures.sh` left its `$hold` directory this way until #2164.
#
# THE DELETE, for each file of the default fixture list of
# `tools/run/pre-pr.sh`, and for no other file of the population. A suite may
# delete its own scratch where it checks the path first (HW-OBL-0293 item 10),
# so a builder can run the default list on the owner's host:
#
# 5. Each recursive delete is a call of `scratch_rm`, of
#    `tools/repo/scratch.sh`. Those are `rm` with `-r`, `-R` or
#    `--recursive`, `find` with `-delete` or with an `-exec` of `rm`, `git rm
#    -r` with no `--cached`, and `rmtree`. The one other form that passes is
#    an `rm` in a function of the file that has checked the same variable: it
#    tests the variable for a link with `-L`, and it holds the variable
#    against a `case` whose `*)` arm returns or exits.
# 6. A file that calls `scratch_rm` sources `tools/repo/scratch.sh`, and it
#    registers each `mktemp -d` of its own with `scratch_root`, apart from one
#    below a directory that a variable names. Without either, the delete is refused when the suite runs and the scratch stays.
#
# Text is not a delete: a comment, and an argument of `printf` or `echo`. A
# command substitution inside such an argument is one. A here-document is
# read as code, because the suites plant scripts that way and run them.
#
# `.claude/agents/fixtures.sh` gets its check from #2874, #2876 or #2877.
# Until one of them merges, its one `trap` line is let through by its text,
# once, and any other finding in that file is a failure.
#
# The other files of the population are not judged by rules 5 and 6. On
# 2026-12-30 they were 83, and rule 5 or 6 would name a line in 61 of them.
# Each run counts both again and prints them. A few of those check the path in
# a form that rule 5 does not read.
#
# WHAT IT DOES NOT SEE. Rules 5 and 6 read text, so they do not see an option
# that a variable holds (`rm $flags`), a delete after a `#` or an `echo` on a
# line inside a string that spans lines, or a `git worktree remove`, which
# deletes only a tree that git lists. Of a check in the file itself they see
# its shape and not whether its `case` is right. Rules 1 to 4 have limits of
# their own: the suite reads the `trap` lines in the order of
# the file, not in the order the script runs them, so a trap set inside a
# function counts at the line of the function. It reads one line at a time, so
# a `trap` whose body spans lines is read as its first line.
#
# It also holds `tools/repo/scratch.sh` itself, over directories that it makes
# in its own scratch. The root of the file system and the home directory go to
# `scratch_ok` alone, which answers and deletes nothing.
#
# # WHAT IT NEEDS, AND WHAT IT WRITES
#
# `grep`, `awk` and `sed`. It builds no engine and runs none, and its one
# scratch directory goes on every exit by the rules above.

set -u

root=$(cd "$(dirname "$0")/../.." && pwd)

. "$root/tools/repo/scratch.sh"
scratch=$(mktemp -d "${TMPDIR:-/tmp}/scratch-cleanup-fixtures.XXXXXX") || exit 1
scratch_root "$scratch" || exit 1
trap 'scratch_rm "$scratch"' EXIT
trap 'exit 130' INT
trap 'exit 143' TERM

passed=0
failed=0

pass() {
    passed=$((passed + 1))
    echo "  ok    $1"
}

fail() {
    failed=$((failed + 1))
    echo "  FAIL  $1"
    [ -n "${2:-}" ] && printf '%s\n' "$2" | sed 's/^/          /'
}

# same NAME EXPECTED ACTUAL
same() {
    if [ "$2" = "$3" ]; then
        pass "$1"
    else
        fail "$1" "expected [$2], read [$3]"
    fi
}

# more_than NAME FLOOR ACTUAL: a population that came back empty is a judge
# that measured nothing. This is a floor and never an expected value.
more_than() {
    if [ "$3" -gt "$2" ] 2>/dev/null; then
        pass "$1 ($3)"
    else
        fail "$1" "expected more than $2, got \`$3\`"
    fi
}

# population: one path per line, relative to the root, of every shell script
# a CI workflow, `pre-pr.sh` or the check before a paid run runs.
population() {
    {
        for workflow in "$root"/.github/workflows/*.yml; do
            grep -v '^[[:space:]]*#' "$workflow" | grep -oE '[A-Za-z0-9_./-]+\.sh'
        done
        sed -n 's/^fixtures=\${HW_PRE_PR_FIXTURES:-"\(.*\)"}$/\1/p' "$root/tools/run/pre-pr.sh" |
            tr ' ' '\n'
        sed -n "s/^by_name='\\(.*\\)'\$/\\1/p" "$root/tools/run/pre-pr.sh" | tr ' ' '\n'
        echo tools/probe/grader-check.sh
    } | sed 's#^\./##' | grep -v '^$' | LC_ALL=C sort -u | while read -r path; do
        [ -f "$root/$path" ] && printf '%s\n' "$path"
    done
}

# uncovered FILE [LABEL]: one `LABEL:LINE: reason` line for each rule above
# that FILE breaks. Nothing when FILE calls no `mktemp` or keeps every rule.
uncovered() {
    awk -v label="${2:-$1}" '
        function is_comment(s,   t) {
            t = s
            sub(/^[ \t]*/, "", t)
            return substr(t, 1, 1) == "#"
        }
        # names(s, v): is the variable v named in s, as $v or ${v...}?
        function names(s, v) {
            return s ~ ("\\$" v "([^A-Za-z0-9_]|$)") || s ~ ("\\$\\{" v "[}:#%/-]")
        }
        {
            line[NR] = $0
            if (is_comment($0)) next
            # A function body, recorded so that `trap cleanup EXIT` reads
            # what `cleanup` removes.
            if (fn == "" && match($0, /^[ \t]*[A-Za-z_][A-Za-z0-9_]*[ \t]*\(\)/)) {
                fn = substr($0, RSTART, RLENGTH)
                gsub(/[ \t()]/, "", fn)
                body[fn] = ""
            }
            if (fn != "") {
                body[fn] = body[fn] "\n" $0
                if ($0 ~ /^[ \t]*}[ \t]*$/ || $0 ~ /^[ \t]*[A-Za-z_][A-Za-z0-9_]*[ \t]*\(\)[ \t]*\{.*}[ \t]*$/) fn = ""
            }
            if ($0 ~ /(^[ \t]*|[;&|][ \t]*|(then|do|else)[ \t]+)trap[ \t]/) {
                t = $0
                sub(/^.*(^[ \t]*|[;&|][ \t]*|(then|do|else)[ \t]+)trap[ \t]+/, "", t)
                if (t ~ /^-([ \t]|$)/) {
                    # A reset of EXIT is a trap that removes nothing.
                    if (t ~ /[ \t](EXIT|0)([ \t]|$)/) {
                        exits[++nexit] = ""
                        exitline[nexit] = NR
                    }
                } else {
                    ntraps++
                    # The signals are the trailing words; the body is what
                    # is left in front of them.
                    n = split(t, w, /[ \t]+/)
                    sig = ""
                    while (n > 1 && w[n] ~ /^(EXIT|0|HUP|INT|QUIT|TERM|[0-9]+|SIG[A-Z]+)$/) {
                        sig = sig " " w[n]
                        n--
                    }
                    tbody = ""
                    for (i = 1; i <= n; i++) tbody = tbody (i > 1 ? " " : "") w[i]
                    if (sig ~ / (EXIT|0)( |$)/) {
                        exits[++nexit] = tbody
                        exitline[nexit] = NR
                    }
                    if (sig ~ / (INT|2|SIGINT)( |$)/) sawint = 1
                    if (sig ~ / (TERM|15|SIGTERM)( |$)/) sawterm = 1
                }
            }
            # Each mktemp on the line, so `a=$(mktemp) b=$(mktemp)` is two.
            s = $0
            while (match(s, /(^|[^A-Za-z0-9_.\/-])mktemp([ \t)"]|$)/)) {
                start = RSTART + (substr(s, RSTART, 6) == "mktemp" ? 0 : 1)
                prefix = substr(s, 1, start - 1)
                s = substr(s, start + 6)
                nmk++
                mkline[nmk] = NR
                mkname[nmk] = ""
                mkparent[nmk] = ""
                if (match(prefix, /[A-Za-z_][A-Za-z0-9_]*="?\$\([ \t]*$/)) {
                    a = substr(prefix, RSTART)
                    sub(/=.*/, "", a)
                    mkname[nmk] = a
                    if (match(s, /^[^)]*\$\{?[A-Za-z_][A-Za-z0-9_]*\}?\//)) {
                        p = substr(s, 1, RLENGTH)
                        sub(/^.*\$\{?/, "", p)
                        sub(/\}?\/$/, "", p)
                        mkparent[nmk] = p
                    }
                }
            }
        }
        # trapnames(k, v): does EXIT trap k name v, directly or in the body of
        # the one function it calls?
        function trapnames(k, v,   b, f) {
            b = exits[k]
            if (names(b, v)) return 1
            f = b
            gsub(/["\047]/, "", f)
            return f ~ /^[A-Za-z_][A-Za-z0-9_]*$/ && (f in body) && names(body[f], v)
        }
        # covered(v): does an EXIT trap remove v?
        function covered(v,   i) {
            for (i = 1; i <= nexit; i++)
                if (trapnames(i, v)) return 1
            return 0
        }
        # removes(a, b, v): does a line between a and b remove v, with `rm`,
        # `scratch_rm`, `rmdir` or `git worktree remove`, or by calling a function that
        # does?
        function removes(a, b, v,   j, s, f) {
            for (j = a + 1; j < b; j++) {
                s = line[j]
                if (is_comment(s)) continue
                if ((s ~ /(^|[^A-Za-z0-9_-])(rm|scratch_rm|rmdir)[ \t]/ || s ~ /worktree[ \t]+remove/) && names(s, v)) return 1
                f = s
                sub(/^[ \t]*/, "", f)
                sub(/[^A-Za-z0-9_].*$/, "", f)
                if (f != "" && (f in body) && body[f] ~ /(^|[^A-Za-z0-9_-])(scratch_)?rm[ \t]/ && names(body[f], v)) return 1
            }
            return 0
        }
        function held(v, depth,   i) {
            if (depth > 8) return 0
            if (covered(v)) return 1
            for (i = 1; i <= nmk; i++)
                if (mkname[i] == v && mkparent[i] != "" && held(mkparent[i], depth + 1)) return 1
            return 0
        }
        END {
            if (nmk == 0) exit
            for (i = 1; i <= nmk; i++) {
                if (mkname[i] == "") {
                    printf "%s:%d: a mktemp whose result no variable holds\n", label, mkline[i]
                } else if (!held(mkname[i], 0)) {
                    printf "%s:%d: $%s is named by no EXIT trap, and is under no directory such a trap removes\n", label, mkline[i], mkname[i]
                }
            }
            # A later EXIT trap replaces an earlier one. A name the earlier
            # trap removed and the later one does not is left behind, unless
            # a line between them removes it first.
            for (i = 1; i <= nmk; i++) {
                if (mkname[i] != "") check[mkname[i]] = mkline[i]
                if (mkparent[i] != "" && !(mkparent[i] in check)) check[mkparent[i]] = mkline[i]
            }
            for (v in check)
                for (k = 1; k < nexit; k++)
                    if (trapnames(k, v) && !trapnames(k + 1, v) && !removes(exitline[k], exitline[k + 1], v))
                        printf "%s:%d: $%s is removed by the EXIT trap on line %d, which line %d replaces with one that leaves it, and nothing between removes it\n", label, exitline[k + 1], v, exitline[k], exitline[k + 1]
            if (!sawint || !sawterm)
                printf "%s:%d: no trap on INT and TERM, so under dash an interrupt skips the EXIT trap\n", label, mkline[1]
        }
    ' "$1"
}

# default_list: one path per line, the fixture list of `pre-pr.sh`.
default_list() {
    sed -n 's/^fixtures=\${HW_PRE_PR_FIXTURES:-"\(.*\)"}$/\1/p' "$root/tools/run/pre-pr.sh" | tr ' ' '\n'
}

# unchecked FILE [LABEL]: one `LABEL:LINE: reason: the line` for each delete
# of FILE that breaks rule 5 or 6 above.
unchecked() {
    awk -v label="${2:-$1}" '
        # code_of(s): the line s with its comment and each argument of
        # `printf` and `echo` taken out. A stack holds where the reader is: a
        # command, or a string in double quotes, and a `$(` inside either
        # opens a command of its own. The state starts new on each line, so a
        # line inside a string that spans lines can be read wrongly: a `#` or
        # an `echo` there hides what follows it on that line. `noted` says that
        # s has a comment.
        function word_ends() {
            if (w[d] != "" && cmd[d] == "" && w[d] !~ /^[A-Za-z_][A-Za-z0-9_]*=/ &&
                w[d] !~ /^(then|do|else|elif|if|while|until|time|!|\{|\})$/) {
                cmd[d] = w[d]
                if (w[d] == "printf" || w[d] == "echo") hidden[d] = 1
                if (w[d] == "case") cases[d]++
                if (w[d] == "esac" && cases[d] > 0) cases[d]--
            }
            w[d] = ""
        }
        function command_ends() { word_ends(); cmd[d] = ""; hidden[d] = 0 }
        function opens(k) {
            d++
            kind[d] = k; w[d] = ""; cmd[d] = ""; cases[d] = 0; parens[d] = 0
            hidden[d] = (k == "string" ? hidden[d - 1] : 0)
        }
        function code_of(s,   i, n, c, two, out, j, prev) {
            d = 0
            noted = 0
            opens("command")
            n = length(s)
            for (i = 1; i <= n; i++) {
                c = substr(s, i, 1)
                two = substr(s, i, 2)
                if (c == "\\") {
                    if (!hidden[d]) out = out two
                    w[d] = w[d] "x"
                    i++
                } else if (two == "$(") {
                    w[d] = w[d] "x"
                    out = out " $( "
                    opens("command")
                    i++
                } else if (c == "`") {
                    if (kind[d] == "tick") { d--; out = out " " }
                    else { w[d] = w[d] "x"; out = out " ` "; opens("tick") }
                } else if (kind[d] == "string") {
                    if (!hidden[d]) out = out c
                    if (c == "\"") d--
                } else if (c == "\"") {
                    if (!hidden[d]) out = out c
                    w[d] = w[d] "x"
                    opens("string")
                } else if (c == "\047") {
                    j = index(substr(s, i + 1), "\047")
                    if (j == 0) j = n - i + 1
                    if (!hidden[d]) out = out substr(s, i, j + 1)
                    w[d] = w[d] "x"
                    i += j
                } else if (c == "#" && w[d] == "") {
                    noted = 1
                    break
                } else if (c == ")" && parens[d] == 0 && cases[d] == 0 && d > 1 && kind[d] == "command") {
                    d--
                    out = out " ) "
                } else if (c ~ /[;|()]/ || (c == "&" && prev !~ /[<>]/)) {
                    command_ends()
                    if (c == "(") parens[d]++
                    if (c == ")" && parens[d] > 0) parens[d]--
                    out = out c
                } else if (c ~ /[ \t]/) {
                    word_ends()
                    out = out c
                } else {
                    w[d] = w[d] c
                    if (!hidden[d]) out = out c
                }
                prev = c
            }
            return out
        }
        function names(s, v) {
            return s ~ ("\\$" v "([^A-Za-z0-9_]|$)") || s ~ ("\\$\\{" v "[}:#%/-]")
        }
        # checked(before, args): does the text before the delete, in the same
        # function, check the one variable that the delete takes?
        function checked(before, args,   n, t, i, v, count) {
            n = split(args, t, /[ \t]+/)
            for (i = 1; i <= n; i++) {
                if (t[i] == "" || t[i] ~ /^-/) continue
                count++
                v = t[i]
            }
            if (count != 1 || v !~ /^"?\$\{?[A-Za-z_][A-Za-z0-9_]*\}?"?$/) return 0
            gsub(/["${}]/, "", v)
            return before ~ ("-L \"?\\$\\{?" v "[}\"]") &&
                before ~ ("case[ \t]+\"?\\$\\{?" v "[^A-Za-z0-9_]") &&
                before ~ /(^|[\n \t])\*\)[^\n]*(return|exit) [1-9]/
        }
        function finding(reason,   s) {
            s = whole
            sub(/^[ \t]+/, "", s)
            printf "%s:%d: %s: %s\n", label, first, reason, s
        }
        function read_line(code,   s, at, args, pre, sofar, bad) {
            if (fn == "" && match(code, /^[ \t]*[A-Za-z_][A-Za-z0-9_]*[ \t]*\(\)/)) {
                fn = 1
                body = ""
            }
            s = code
            sofar = ""
            while (match(s, /(^|[^A-Za-z0-9_.-])rm["\047]?([ \t]|$)/)) {
                pre = substr(s, 1, RSTART)
                at = RSTART + RLENGTH
                args = substr(s, at)
                sub(/[;|&].*$/, "", args)
                sofar = sofar pre
                if (args ~ /(^|[ \t])["\047\\]?(-[A-Za-z]*[rR]|--r)/ &&
                    !(sofar ~ /(^|[^A-Za-z0-9_-])git[ \t]([^;|&]*[ \t])?$/ && args ~ /--cached/) &&
                    !(fn != "" && checked(body "\n" sofar, args))) bad = 1
                sofar = sofar "rm "
                s = substr(s, at)
            }
            if (code ~ /(^|[^A-Za-z0-9_-])find[ \t].*[ \t]-(delete|exec(dir)?[ \t]+[^ \t]*rm[ \t])/) bad = 1
            if (code ~ /rmtree[ \t]*\(/) bad = 1
            if (bad) finding("a recursive delete that does not check its path")
            if (fn != "") {
                body = body "\n" code
                if (code ~ /^[ \t]*}[ \t]*$/ || code ~ /^[ \t]*[A-Za-z_][A-Za-z0-9_]*[ \t]*\(\)[ \t]*\{.*}[ \t]*$/) fn = ""
            }
            if (code ~ /(^|[^A-Za-z0-9_-])scratch_rm[ \t]/ && !uses) {
                uses = first
                if (!sourced) finding("scratch_rm is called and tools/repo/scratch.sh is not sourced before it")
            }
            if (code ~ /^[ \t]*\.[ \t]+"\$\{?root\}?\/tools\/repo\/scratch\.sh"/) sourced = 1
            # `x=$(mktemp -d ...)`, except one below a directory that another
            # variable names: that one is registered, or its parent is.
            if (match(code, /(^|[ \t;])[A-Za-z_][A-Za-z0-9_]*="? *\$\([ \t]*mktemp[ \t]+-d/) &&
                (substr(code, RSTART + RLENGTH) !~ /^[ \t]+"?\$/ ||
                 substr(code, RSTART + RLENGTH) ~ /^[ \t]+"?\$\{?TMPDIR/)) {
                s = substr(code, RSTART, RLENGTH)
                sub(/^[ \t;]/, "", s)
                sub(/=.*/, "", s)
                made[++nmade] = s
                madeat[nmade] = first
                madeline[nmade] = whole
            }
            registered = registered "\n" (code ~ /(^|[^A-Za-z0-9_-])scratch_root[ \t]/ ? code : "")
        }
        # A line that ends in a backslash goes on in the next one, but not
        # where the backslash is in a comment.
        {
            if (joining) whole = whole " " $0
            else { whole = $0; first = NR }
            joining = 0
            if (whole ~ /^[ \t]*#/) next
            text = code_of(whole)
            if (whole ~ /(^|[^\\])\\$/ && !noted) { sub(/\\$/, "", whole); joining = 1; next }
            read_line(text)
        }
        END {
            if (joining) read_line(code_of(whole))
            for (i = 1; uses && i <= nmade; i++)
                if (!names(registered, made[i])) {
                    first = madeat[i]
                    whole = madeline[i]
                    finding("scratch_rm deletes it and scratch_root does not register it")
                }
        }
    ' "$1"
}

printf '\n# the tree: every script pre-pr.sh or a workflow runs\n'

population >"$scratch/population"
more_than "the population reads the scripts CI and pre-pr.sh run" 40 "$(wc -l <"$scratch/population" | tr -d ' ')"
missing=
for path in $(default_list); do
    grep -qxF "$path" "$scratch/population" || missing="$missing $path"
done
same "every suite in the fixture list of pre-pr.sh is read" "" "$missing"
same "and so are the four that run before a paid run" 4 \
    "$(grep -cE '^tools/probe/(oracle|probe-oracle|probe-record|campaign)-fixtures\.sh$' "$scratch/population")"
# Two that only one workflow names: the beside suite of ci.yml and the issue
# script of install-routes.yml, so a reader of ci.yml alone fails here.
same "a suite CI runs in the background, and a script another workflow runs, are read" \
    "tools/probe/try-fixtures.sh|tools/repo/install-route-issue.sh|" \
    "$(grep -xE 'tools/probe/try-fixtures\.sh|tools/repo/install-route-issue\.sh' "$scratch/population" | tr '\n' '|')"
: >"$scratch/findings"
while read -r path; do
    if [ "$path" = tools/repo/scratch-cleanup-fixtures.sh ]; then
        # This file quotes the word in its scanner and its planted scripts,
        # so only the part before the scanner, which makes its one real
        # scratch directory and sets its traps, is read.
        sed '/^uncovered() {/,$d' "$root/$path" >"$scratch/self.sh"
        uncovered "$scratch/self.sh" "$path" >>"$scratch/findings"
    else
        uncovered "$root/$path" "$path" >>"$scratch/findings"
    fi
done <"$scratch/population"
same "every mktemp in those scripts goes on exit, failure and interrupt" "" "$(cat "$scratch/findings")"

printf '\n# the default list of pre-pr.sh: each recursive delete checks its path\n'

default_list >"$scratch/default"
more_than "the default list is read" 20 "$(wc -l <"$scratch/default" | tr -d ' ')"
: >"$scratch/deletes"
while read -r path; do
    if [ "$path" = tools/repo/scratch-cleanup-fixtures.sh ]; then
        # This file quotes deletes in its scanner and its planted scripts, so
        # those lines are blank in the copy that is read, and the lines before
        # and after them are not.
        sed '/^uncovered() {/,/^printf .*# scratch\.sh, over directories/s/.*//' "$root/$path" >"$scratch/self-deletes.sh"
        unchecked "$scratch/self-deletes.sh" "$path" >>"$scratch/deletes"
    else
        unchecked "$root/$path" "$path" >>"$scratch/deletes"
    fi
done <"$scratch/default"
# beyond_waiting FILE: the findings of FILE without the one that waits for
# #2874, #2876 or #2877, which is known by its text and is let through once.
waits=".claude/agents/fixtures.sh: a recursive delete that does not check its path: trap 'rm -rf \"\$scratch\"' EXIT HUP INT TERM"
beyond_waiting() {
    let_through=no
    while IFS= read -r line; do
        if [ "$let_through" = no ] && [ "$(printf '%s\n' "$line" | sed 's/^\([^:]*\):[0-9]*:/\1:/')" = "$waits" ]; then
            let_through=yes
        else
            printf '%s\n' "$line"
        fi
    done <"$1"
}
same "no suite of the list deletes without the check of scratch.sh, but for the one line that waits" "" \
    "$(beyond_waiting "$scratch/deletes")"
printf '%s\n' "x$waits" "$waits" "$waits" "$waits and more" | sed 's/fixtures\.sh:/fixtures.sh:75:/' >"$scratch/planted-deletes"
same "  and that line is let through once, and no line like it" "$(sed 2d "$scratch/planted-deletes")" \
    "$(beyond_waiting "$scratch/planted-deletes")"

grep -vxF -f "$scratch/default" "$scratch/population" >"$scratch/outside"
while read -r path; do
    [ -z "$(unchecked "$root/$path" "$path")" ] || echo "$path"
done <"$scratch/outside" >"$scratch/outside-unchecked"
printf '  note  %s other files of the population are not judged by this rule, and it would name %s of them\n' \
    "$(wc -l <"$scratch/outside" | tr -d ' ')" "$(wc -l <"$scratch/outside-unchecked" | tr -d ' ')"

printf '\n# the rules, on planted scripts\n'

mkdir "$scratch/arms"

# The verifier of slice A of #2164 removed the EXIT trap of
# `oracle-fixtures.sh` and every suite stayed green. The same edit on a copy
# of the real file must redden, and the unedited copy must not.
cp "$root/tools/probe/oracle-fixtures.sh" "$scratch/arms/oracle.sh"
same "the oracle suite as committed keeps every rule" "" "$(uncovered "$scratch/arms/oracle.sh" oracle.sh)"
grep -v '^trap .* EXIT$' "$root/tools/probe/oracle-fixtures.sh" >"$scratch/arms/oracle-no-exit.sh"
case $(uncovered "$scratch/arms/oracle-no-exit.sh" oracle.sh) in
    *'$work is named by no EXIT trap'*) pass "the oracle suite with its EXIT trap removed reddens" ;;
    *) fail "the oracle suite with its EXIT trap removed reddens" "read: $(uncovered "$scratch/arms/oracle-no-exit.sh" oracle.sh)" ;;
esac

printf '#!/bin/sh\nwork=$(mktemp -d)\ntrap '"'"'rm -rf "$work"'"'"' EXIT\ntrap '"'"'exit 130'"'"' INT\ntrap '"'"'exit 143'"'"' TERM\ncase=$(mktemp -d "$work/case.XXXXXX")\n' \
    >"$scratch/arms/nested.sh"
same "a directory under a trapped directory is held by that trap" "" "$(uncovered "$scratch/arms/nested.sh" t)"

printf '#!/bin/sh\nwork=$(mktemp -d)\ntrap '"'"'rm -rf "${work}"'"'"' EXIT HUP INT TERM\n' >"$scratch/arms/one-trap.sh"
same "one trap on EXIT, INT and TERM that names \${work} keeps every rule" "" "$(uncovered "$scratch/arms/one-trap.sh" t)"

printf '#!/bin/sh\nif true; then\n    out=$(mktemp) err=$(mktemp)\n    trap '"'"'rm -f "$out"'"'"' EXIT INT TERM\nfi\n' >"$scratch/arms/two-on-a-line.sh"
same "an indented trap is read, and the second mktemp of a line is read too" \
    't:3: $err is named by no EXIT trap, and is under no directory such a trap removes' \
    "$(uncovered "$scratch/arms/two-on-a-line.sh" t)"

printf '#!/bin/sh\nwork=$(mktemp -d)\ncleanup() {\n    rm -rf "$work"\n}\ntrap cleanup EXIT\ntrap '"'"'exit 130'"'"' INT\ntrap '"'"'exit 143'"'"' TERM\n' \
    >"$scratch/arms/function.sh"
same "a trap that calls a function holds what the function removes" "" "$(uncovered "$scratch/arms/function.sh" t)"

printf '#!/bin/sh\nwork=$(mktemp -d)\n# trap '"'"'rm -rf "$work"'"'"' EXIT\n: run every case\nrm -rf "$work"\n' >"$scratch/arms/last-line.sh"
same "removal on the last line alone, and a trap in a comment, redden" \
    't:2: $work is named by no EXIT trap, and is under no directory such a trap removes|t:2: no trap on INT and TERM, so under dash an interrupt skips the EXIT trap|' \
    "$(uncovered "$scratch/arms/last-line.sh" t | tr '\n' '|')"

printf '#!/bin/sh\nwork=$(mktemp -d)\ntrap '"'"'rm -rf "$work"'"'"' EXIT\n' >"$scratch/arms/exit-only.sh"
same "an EXIT trap with nothing on INT and TERM reddens" \
    't:2: no trap on INT and TERM, so under dash an interrupt skips the EXIT trap' \
    "$(uncovered "$scratch/arms/exit-only.sh" t)"

printf '#!/bin/sh\nwork=$(mktemp -d)\nother=$(mktemp -d)\nworkspace=$(mktemp -d "$other/x.XXXXXX")\ntrap '"'"'rm -rf "$workspace"'"'"' EXIT INT TERM\n' >"$scratch/arms/other-name.sh"
same "a trap that names another variable, or a longer name, holds neither \$work nor \$other" \
    't:2: $work is named by no EXIT trap, and is under no directory such a trap removes|t:3: $other is named by no EXIT trap, and is under no directory such a trap removes|' \
    "$(uncovered "$scratch/arms/other-name.sh" t | tr '\n' '|')"

printf '#!/bin/sh\ncd "$(mktemp -d)"\ntrap '"'"'rm -rf "$PWD"'"'"' EXIT INT TERM\n' >"$scratch/arms/unnamed.sh"
same "a mktemp whose result no variable holds reddens" \
    't:2: a mktemp whose result no variable holds' \
    "$(uncovered "$scratch/arms/unnamed.sh" t)"

printf '#!/bin/sh\nwork=$(mktemp -d)\ntrap '"'"'rm -rf "$work"'"'"' INT TERM\n' >"$scratch/arms/no-exit.sh"
same "a trap on INT and TERM with none on EXIT reddens" \
    't:2: $work is named by no EXIT trap, and is under no directory such a trap removes' \
    "$(uncovered "$scratch/arms/no-exit.sh" t)"

# The shape that left `$hold` behind in `.githooks/fixtures.sh` until #2164: a
# second EXIT trap replaces the first and no longer names a directory the
# first one removed.
printf '#!/bin/sh\nwork=$(mktemp -d)\ntrap '"'"'rm -rf "$work"'"'"' EXIT\ntrap '"'"'exit 130'"'"' INT\ntrap '"'"'exit 143'"'"' TERM\nother=$(mktemp -d)\ntrap '"'"'rm -rf "$other"'"'"' EXIT\n' \
    >"$scratch/arms/replaced.sh"
same "a later EXIT trap that drops a name the earlier one removed reddens" \
    't:7: $work is removed by the EXIT trap on line 3, which line 7 replaces with one that leaves it, and nothing between removes it' \
    "$(uncovered "$scratch/arms/replaced.sh" t)"

printf '#!/bin/sh\nwork=$(mktemp -d)\ntrap '"'"'rm -rf "$work"'"'"' EXIT\ntrap '"'"'exit 130'"'"' INT\ntrap '"'"'exit 143'"'"' TERM\nrm -rf "$work"\nother=$(mktemp -d)\ntrap '"'"'rm -rf "$other"'"'"' EXIT\n' \
    >"$scratch/arms/replaced-after-rm.sh"
same "a later EXIT trap after the directory was removed keeps every rule" "" \
    "$(uncovered "$scratch/arms/replaced-after-rm.sh" t)"

printf '#!/bin/sh\nwork=$(mktemp -d)\ntrap '"'"'rm -rf "$work"'"'"' EXIT INT TERM\n: a case\ntrap - EXIT INT TERM\n' >"$scratch/arms/reset.sh"
same "a reset of the EXIT trap before the directory is removed reddens" \
    't:5: $work is removed by the EXIT trap on line 3, which line 5 replaces with one that leaves it, and nothing between removes it' \
    "$(uncovered "$scratch/arms/reset.sh" t)"

printf '#!/bin/sh\n# mktemp is not called here\necho "no scratch"\n' >"$scratch/arms/none.sh"
same "a script that calls no mktemp has nothing to keep" "" "$(uncovered "$scratch/arms/none.sh" t)"

printf '\n# the delete, on planted scripts\n'

# plant NAME LINE...: a script of those lines, and `judged` has what the rule
# says of it.
plant() {
    arm=$scratch/arms/$1.sh
    shift
    printf '%s\n' "$@" >"$arm"
    judged=$(unchecked "$arm" t | tr '\n' '|')
}
no_check='a recursive delete that does not check its path'
source_line='. "$root/tools/repo/scratch.sh"'

plant converted "$source_line" 'work=$(mktemp -d) || exit 1' 'scratch_root "$work" || exit 1' \
    "trap 'scratch_rm \"\$work\"' EXIT" 'scratch_rm "$work/a" "$work/b"'
same "a suite that registers its scratch and deletes with scratch_rm keeps the rule" "" "$judged"

plant bare-trap 'work=$(mktemp -d)' "trap 'rm -rf \"\$work\"' EXIT"
same "a trap that deletes with rm is named by file and line" \
    "t:2: $no_check: trap 'rm -rf \"\$work\"' EXIT|" "$judged"

# One line each, and each is a delete.
while IFS= read -r line; do
    plant one-delete ': first' "$line"
    same "a delete: $line" "t:2: $no_check: $line|" "$judged"
done <<'DELETES'
rm -rf "$work"
rm -fr "$work"
rm -r "$work"
rm -R -- "$work"
rm -f -r "$work"
rm "$work" -rf
rm --recursive "$work"
/bin/rm -rf "$work"
\rm -rf "$work"
rm -rf /tmp/a-literal-path
[ -d "$work" ] && rm -rf "$work"
if true; then rm -rf "$work"; fi
case $1 in a) rm -rf "$work" ;; esac
drop() { rm -rf "$1"; }
trap 'mv "$a" "$b"; rm -rf "$work"' EXIT
sh -c 'rm -rf "$1"' sh "$work"
find "$work" -mindepth 1 -delete
find "$work" -type d -exec rm -rf {} +
find "$work" -type f -exec rm {} +
git -C "$work" rm -r docs
python3 -c 'import shutil, sys; shutil.rmtree(sys.argv[1])' "$work"
printf 'a line\n' >"$work/a"; rm -rf "$work"
printf '%s\n' "$(rm -rf "$work")"
printf '%s\n' "$(case $1 in a) rm -rf "$work" ;; esac)"
echo "`rm -rf "$work"`"
echo done >&2; rm -rf "$work"
rm -f "$work/a"; rm -rf "$work"
echo ${#x} $#; rm -rf "$work"
ls "$work" | xargs rm -rf
DELETES

# One line each, and none is a delete that this rule reads.
while IFS= read -r line; do
    plant no-delete ': first' "$line"
    same "not a delete: $line" "" "$judged"
done <<'TEXT'
# rm -rf "$work"
true # rm -rf "$work"
printf 'rm -rf "$work"\n' >"$work/planted.sh"
printf '%s\n' 'trap '"'"'rm -rf "$work"'"'"' EXIT' >"$work/planted.sh"
echo "run rm -rf on it by hand" >&2
echo rm -rf "$work"
rm -f "$work/one-file"
rmdir "$work"
docker run --rm -r image
git rm --quiet -r --cached .
confirm -r "$work"
grep -r pattern "$work"
rm -f "$work/a"; grep -r pattern "$work"
TEXT

plant continued 'rm \' '    -rf \' '    "$work"' 'true'
same "a delete that goes on over three lines is one finding, on its first line" \
    't:1' "$(printf '%s' "$judged" | cut -d: -f1-2 | tr '\n' '|' | sed 's/|$//')"

plant after-a-note ': # a note \' 'rm -rf "$work"'
same "a comment that ends in a backslash does not take the next line with it" \
    "t:2: $no_check: rm -rf \"\$work\"|" "$judged"

plant continued-text "printf '%s\\n' \\" "    'rm -rf \"\$work\"' >x" 'true'
same "text that goes on over two lines is no delete" "" "$judged"

# The other form that passes: a function that has checked the same variable.
# Each arm after the first takes one part of the check away.
in_function() {
    plant "$1" 'drop() {' "    $2" "    $3" "        \"\$scratch\") ;;" "        $4" '    esac' "    $5" '}'
}
link='[ ! -L "$made" ] || return 1'
in_function own-check "$link" 'case $made in' '*) echo no >&2; return 1 ;;' 'rm -rf -- "$made"'
same "a function that checks the variable for a link and against a case keeps the rule" "" "$judged"
own="t:7: $no_check: rm -rf -- \"\$made\"|"
in_function own-no-link ':' 'case $made in' '*) echo no >&2; return 1 ;;' 'rm -rf -- "$made"'
same "  and without the link test it is named" "$own" "$judged"
in_function own-comment ': # [ ! -L "$made" ]' 'case $made in' '*) echo no >&2; return 1 ;;' 'rm -rf -- "$made"'
same "  and with the link test in a comment" "$own" "$judged"
in_function own-other-case "$link" 'case $other in' '*) echo no >&2; return 1 ;;' 'rm -rf -- "$made"'
same "  and with the case on another variable" "$own" "$judged"
in_function own-no-refusal "$link" 'case $made in' '*) echo no >&2 ;;' 'rm -rf -- "$made"'
same "  and with a case that refuses nothing" "$own" "$judged"
in_function own-accepts "$link" 'case $made in' '*) return 0 ;;' 'rm -rf -- "$made"'
same "  and with a case that accepts what is left" "$own" "$judged"
in_function own-other-delete "$link" 'case $made in' '*) echo no >&2; return 1 ;;' 'rm -rf -- "$other"'
same "  and with a delete of another variable" "t:7: $no_check: rm -rf -- \"\$other\"|" "$judged"
in_function own-two "$link" 'case $made in' '*) echo no >&2; return 1 ;;' 'rm -rf -- "$made" "$other"'
same "  and with a second variable beside it" "t:7: $no_check: rm -rf -- \"\$made\" \"\$other\"|" "$judged"
in_function own-two-turned "$link" 'case $made in' '*) echo no >&2; return 1 ;;' 'rm -rf -- "$other" "$made"'
same "  and with that second variable in front of it" "t:7: $no_check: rm -rf -- \"\$other\" \"\$made\"|" "$judged"
in_function own-star "$link" 'case $made in' '*) echo no >&2; return 1 ;;' 'rm -rf -- "$made"*'
same "  and with a star after it" "t:7: $no_check: rm -rf -- \"\$made\"*|" "$judged"
in_function own-below "$link" 'case $made in' '*) echo no >&2; return 1 ;;' 'rm -rf -- "$made/$other"'
same "  and with a path below it, which the check did not read" \
    "t:7: $no_check: rm -rf -- \"\$made/\$other\"|" "$judged"
plant own-late 'drop() {' '    rm -rf -- "$made"' "    $link" '    case $made in *) return 1 ;; esac' '}'
same "  and with the check after the delete" "t:2: $no_check: rm -rf -- \"\$made\"|" "$judged"
plant own-outside 'check() {' "    $link" '    case $made in' '        *) return 1 ;;' '    esac' '}' 'rm -rf -- "$made"'
same "  and with the check in another function" "t:7: $no_check: rm -rf -- \"\$made\"|" "$judged"

plant not-sourced 'work=$(mktemp -d)' 'scratch_root "$work"' "trap 'scratch_rm \"\$work\"' EXIT"
same "a call of scratch_rm in a file that does not source scratch.sh is named" \
    "t:3: scratch_rm is called and tools/repo/scratch.sh is not sourced before it: trap 'scratch_rm \"\$work\"' EXIT|" "$judged"
plant not-registered "$source_line" 'work=$(mktemp -d)' 'other=$(mktemp -d "${TMPDIR:-/tmp}/x.XXXXXX")' \
    'scratch_root "$other"' "trap 'scratch_rm \"\$work\" \"\$other\"' EXIT"
same "a scratch directory that no scratch_root registers is named" \
    't:2: scratch_rm deletes it and scratch_root does not register it: work=$(mktemp -d)|' "$judged"
plant not-registered-below-tmp "$source_line" 'work=$(mktemp -d "${TMPDIR:-/tmp}/x.XXXXXX")' \
    "trap 'scratch_rm \"\$work\"' EXIT"
same "  and so is one with a template in the temporary directory" \
    't:2: scratch_rm deletes it and scratch_root does not register it: work=$(mktemp -d "${TMPDIR:-/tmp}/x.XXXXXX")|' "$judged"
plant nested "$source_line" 'work=$(mktemp -d)' 'scratch_root "$work"' 'case=$(mktemp -d "$work/case.XXXXXX")' \
    "trap 'scratch_rm \"\$work\"' EXIT"
same "a directory made below a registered one needs no register of its own" "" "$judged"

# The same edit on a copy of a real suite of the list: its trap goes back to
# the form of before.
sed 's/^trap .scratch_rm "$scratch". /trap '"'"'rm -rf "$scratch"'"'"' /' \
    "$root/tools/repo/collation-fixtures.sh" >"$scratch/arms/collation.sh"
same "a real suite with its trap put back to rm reddens" 1 \
    "$(unchecked "$scratch/arms/collation.sh" t | grep -c "$no_check: trap 'rm -rf")"

printf '#!/bin/sh\nwork=$(mktemp -d)\ntrap '"'"'scratch_rm "$work"'"'"' EXIT\ntrap '"'"'exit 130'"'"' INT\ntrap '"'"'exit 143'"'"' TERM\nscratch_rm "$work"\nother=$(mktemp -d)\ntrap '"'"'scratch_rm "$other"'"'"' EXIT\n' \
    >"$scratch/arms/replaced-after-scratch-rm.sh"
same "a scratch_rm between two EXIT traps removes the directory as rm does" "" \
    "$(uncovered "$scratch/arms/replaced-after-scratch-rm.sh" t)"
printf '#!/bin/sh\nwork=$(mktemp -d)\nclear() {\n    scratch_rm "$work"\n}\ntrap clear EXIT\ntrap '"'"'exit 130'"'"' INT\ntrap '"'"'exit 143'"'"' TERM\nclear\nother=$(mktemp -d)\ntrap '"'"'scratch_rm "$other"'"'"' EXIT\n' \
    >"$scratch/arms/replaced-after-function.sh"
same "  and so does a function that calls it" "" "$(uncovered "$scratch/arms/replaced-after-function.sh" t)"

printf '\n# scratch.sh, over directories of this suite alone\n'

# Every directory that a case below names is under `$ground`, so a helper that
# is broken deletes scratch of this suite and nothing else. `/` and the home
# directory go to `scratch_ok` alone.
ground=$scratch/ground
mkdir "$ground"

# try SCRIPT [ARG...]: the ground is laid, and then SCRIPT runs in a new shell
# that has sourced the helper, with `$ground/tmp` as its temporary directory.
# `said` has `<status>|<the reason of each refusal>`.
try() {
    laid
    try_here "$@"
}
# try_here: the same over the ground as the lines before it left it.
try_here() {
    script=$1
    shift
    said=$(TMPDIR="$ground/tmp" GROUND="$ground" sh -uc '. "$0"; '"$script" "$root/tools/repo/scratch.sh" "$@" 2>"$ground/err")
    said="$?|$(sed -n 's/^scratch\.sh: refused, because \(.*\): \[.*\]$/\1/p' "$ground/err" | tr '\n' '|')"
    [ "$(grep -vc '^scratch\.sh: refused, because ' "$ground/err")" = 0 ] || said="$said and more: $(cat "$ground/err")"
}
# laid: the ground as each case finds it: `tmp/made` is empty, and the sibling
# and the directory outside each hold a file.
laid() {
    : >"$ground/st"
    scratch_rm "$ground/tmp" "$ground/outside"
    mkdir -p "$ground/tmp/made" "$ground/tmp/made-2" "$ground/outside/in"
    echo kept >"$ground/tmp/made-2/file"
    echo kept >"$ground/outside/file"
    echo kept >"$ground/outside/in/file"
}
# kept: what is left of the files that no case may delete.
kept() { cat "$ground/tmp/made-2/file" "$ground/outside/file" "$ground/outside/in/file" 2>/dev/null | tr '\n' ' '; }
all='kept kept kept '
made='made=$TMPDIR/made; scratch_root "$made" || exit 9; mkdir -p "$made/a/b"; echo x >"$made/a/b/c"; '
outside='it is under no directory that this process registered'

try "$made"'scratch_rm "$made"'
same "a registered directory is deleted with what it holds" "0||gone" \
    "$said|$([ -e "$ground/tmp/made" ] && echo there || echo gone)"
same "  and its sibling, whose name begins with the same text, is there" "$all" "$(kept)"

try "$made"'scratch_rm "$TMPDIR/made-2"'
same "a sibling that nobody registered is refused" "1|$outside|" "$said"
same "  and it still holds its file" "$all" "$(kept)"
try "$made"'scratch_rm "$GROUND/outside" "$TMPDIR" "$GROUND"'
same "a directory elsewhere, and each directory above the registered one, are refused" \
    "1|$outside|$outside|$outside|" "$said"
same "  and nothing of them is gone" "$all" "$(kept)"

try "$made"'scratch_rm "$made/a/b"; echo $? >"$GROUND/st"; [ -d "$made/a" ] && [ ! -e "$made/a/b" ]'
same "a path below a registered directory is deleted, and its parent stays" "0||0" "$said|$(cat "$ground/st")"

try "$made"'scratch_rm ""'
same "the empty path is refused" "1|the path is empty|" "$said"
try "$made"'scratch_rm'
same "no path at all is refused" "1|no path was given|" "$said"
try "$made"'cd "$made" && scratch_rm a ./a'
same "a relative path is refused, also where it names a path of the scratch" \
    "1|the path is relative|the path is relative|" "$said"
same "  and it is still there" yes "$([ -f "$ground/tmp/made/a/b/c" ] && echo yes || echo no)"

try "$made"'scratch_rm "$made/../made-2" "$made/a/.." "$made/a/../../made-2" "$made/./a" "$made/nothing/.."'
dots='the path has a `.` or a `..` part'
same "a path with a .. or a . part is refused, also where nothing is there" "1|$dots|$dots|$dots|$dots|$dots|" "$said"
same "  and the sibling is there" "$all" "$(kept)"
try "$made"'mkdir "$made/a..b" "$made/..c" && scratch_rm "$made/a..b" "$made/..c" && [ ! -e "$made/a..b" ] && [ ! -e "$made/..c" ]'
same "two dots inside a name are a name" "0|" "$said"

try "$made"'ln -s "$GROUND/outside" "$made/link"; scratch_rm "$made/link" "$made/link/"'
same "a link to a directory outside is refused, with and without a last slash" \
    "1|the path is a link|the path is a link|" "$said"
same "  and what it names is there" "$all" "$(kept)"
try "$made"'ln -s "$made/a" "$made/link"; scratch_rm "$made/link//"'
same "a link with two slashes after it is refused, also where it names a path of the scratch" \
    "1|the path is a link|yes" "$said$([ -f "$ground/tmp/made/a/b/c" ] && echo yes || echo no)"
try "$made"'ln -s "$GROUND/outside" "$made/link"; scratch_rm "$made/link/in" "$made/link/file"'
same "a path that a link in its middle leads out is refused" "1|$outside|$outside|" "$said"
same "  and what it names is there" "$all" "$(kept)"
try "$made"'ln -s "$GROUND/outside" "$made/link"; scratch_rm "$made"'
same "a registered directory that holds a link goes, and the link with it" "0||gone" \
    "$said|$([ -e "$ground/tmp/made" ] && echo there || echo gone)"
same "  and not what the link names" "$all" "$(kept)"
try "$made"'scratch_rm "$made"; ln -s "$GROUND/outside" "$made"; scratch_rm "$made"'
same "a registered path that has become a link is refused" "1|the path is a link|" "$said"
same "  and what it names is there" "$all" "$(kept)"

try "$made"'scratch_rm "$made" && scratch_rm "$made" && scratch_rm "$made/a" "$made/"'
same "a second call, and a path that does not exist, are a quiet success" "0|" "$said"
try "$made"'scratch_rm "$made///"; [ ! -e "$made" ]'
same "slashes at the end of a path are not part of it" "0|" "$said"
try "$made"'mkdir "$made/x *" "$made/x y" "$made/-rf"; scratch_rm "$made/x *" "$made/-rf"; [ -d "$made/x y" ] && [ ! -e "$made/x *" ] && [ ! -e "$made/-rf" ]'
same "a name with a space, a star or a dash is one name" "0|" "$said"
try "$made"'scratch_rm "$TMPDIR/made-2" "$made/a"; st=$?; [ ! -e "$made/a" ] || exit 8; exit "$st"'
same "a refusal does not hold back the next path, and the status keeps it" "1|$outside|" "$said"
try "$made"'rm() { return 1; }; scratch_rm "$made/a"'
same "a delete that fails is in the status" "1|" "$said"
try "$made"'scratch_rm "$made/a
b" || exit 7; mkdir "$made/a
b"; scratch_rm "$made/a
b"'
same "a name with a line break is refused where something has it" "1 and more" "${said%%|*} $(grep -q 'the path holds a line break' "$ground/err" && echo and more)"
try "$made"'mkdir "$made/one" "$made/two"; scratch_root "$made/one"; two=$(mktemp -d); scratch_root "$two"; scratch_rm "$made" && scratch_rm "$two" && [ ! -e "$made" ] && [ ! -e "$two" ]'
same "each of two registered directories can be deleted" "0|" "$said"
try "$made"'deep=$made$GROUND/outside; mkdir -p "$deep"; scratch_root "$deep"; scratch_rm "$GROUND/outside"'
same "a path that a registered one only ends with is refused" "1|$outside|" "$said"
same "  and it is there" "$all" "$(kept)"
try "$made"'trap "scratch_rm \"\$made\"" EXIT; exit 3'
same "in an EXIT trap it deletes the directory and the status of the suite stays" "3||gone" \
    "$said|$([ -e "$ground/tmp/made" ] && echo there || echo gone)"

for place in / // "$HOME" "$HOME/"; do
    try "$made"'scratch_ok "$1"' "$place"
    case $said in
        1\|?*) pass "scratch_ok says no to $(case $place in "$HOME"*) echo "the home directory${place#"$HOME"}" ;; *) echo "$place" ;; esac)" ;;
        *) fail "scratch_ok says no to $place" "read: $said" ;;
    esac
done
try "$made"'scratch_ok "$made" && scratch_ok "$made/a" && [ -f "$made/a/b/c" ]'
same "scratch_ok says yes to a registered path and deletes nothing" "0|" "$said"

direct="it is not directly under $ground/tmp"
full='`mktemp -d` did not just make it, and it is not empty'
mkdir "$ground/empty"
try 'scratch_root "$GROUND/empty"'
same "scratch_root refuses an empty directory outside the temporary directory" "1|$direct|" "$said"
try 'mkdir "$TMPDIR/made/deep" && scratch_root "$TMPDIR/made/deep"'
same "  and one two levels below it" "1|$direct|" "$said"
try 'scratch_root "$TMPDIR/made-2"'
same "  and one that holds a file" "1|$full|" "$said"
try 'scratch_root "$TMPDIR/made-2/file"; scratch_root "$TMPDIR/nothing"; scratch_root "" || scratch_root'
same "  and a file, a path that is not there, and no path" \
    "1|it is not a directory|it is not a directory|the path is empty|the path is empty|" "$said"
try 'ln -s "$GROUND/empty" "$TMPDIR/link"; scratch_root "$TMPDIR/link"; scratch_rm "$GROUND/empty"'
same "  and a link, and what it names stays refused" "1|the path is a link|$outside|" "$said"
try 'scratch_root "$TMPDIR/made" && deep=$(mktemp -d "$TMPDIR/made/x.XXXXXX") && scratch_root "$deep" && scratch_rm "$deep"'
same "it takes a directory below one that is registered" "0|" "$said"
try 'TMPDIR=$TMPDIR/ && scratch_root "$TMPDIR/made" && scratch_rm "$TMPDIR/made" && [ ! -e "$TMPDIR/made" ]'
same "it takes a temporary directory that ends in a slash" "0|" "$said"
ln -s "$ground/tmp" "$ground/tmp-link"
try 'TMPDIR=$GROUND/tmp-link && one=$(mktemp -d) && scratch_root "$one" && scratch_rm "$one" && [ ! -e "$one" ]'
same "it takes a temporary directory that is reached through a link" "0|" "$said"

try "$made"'export _scratch_roots; sh -uc ". \"\$0\"; scratch_rm \"\$1\"" "$0" "$made"'
same "a child process that sources the helper has nothing registered" "1|$outside|" "$said"

echo
echo "$passed passed, $failed failed"
[ "$failed" -eq 0 ]
