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
#    behind, unless a line between the two removes it (`rm`, `rmdir`,
#    `git worktree remove`, or a call to a function that runs `rm` on it).
#    `.githooks/fixtures.sh` left its `$hold` directory this way until #2164.
#
# WHAT IT DOES NOT SEE. It reads the `trap` lines in the order of the file,
# not in the order the script runs them, so a trap set inside a function
# counts at the line of the function. It reads one line at a time, so a
# `trap` whose body spans lines is read as its first line.
#
# # WHAT IT NEEDS, AND WHAT IT WRITES
#
# `grep`, `awk` and `sed`. It builds no engine and runs none, and its one
# scratch directory goes on every exit by the rules above.

set -u

root=$(cd "$(dirname "$0")/../.." && pwd)

scratch=$(mktemp -d "${TMPDIR:-/tmp}/scratch-cleanup-fixtures.XXXXXX") || exit 1
trap 'rm -rf "$scratch"' EXIT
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
        # `rmdir` or `git worktree remove`, or by calling a function that
        # does?
        function removes(a, b, v,   j, s, f) {
            for (j = a + 1; j < b; j++) {
                s = line[j]
                if (is_comment(s)) continue
                if ((s ~ /(^|[^A-Za-z0-9_-])(rm|rmdir)[ \t]/ || s ~ /worktree[ \t]+remove/) && names(s, v)) return 1
                f = s
                sub(/^[ \t]*/, "", f)
                sub(/[^A-Za-z0-9_].*$/, "", f)
                if (f != "" && (f in body) && body[f] ~ /(^|[^A-Za-z0-9_-])rm[ \t]/ && names(body[f], v)) return 1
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

printf '\n# the tree: every script pre-pr.sh or a workflow runs\n'

population >"$scratch/population"
more_than "the population reads the scripts CI and pre-pr.sh run" 40 "$(wc -l <"$scratch/population" | tr -d ' ')"
missing=
for path in $(sed -n 's/^fixtures=\${HW_PRE_PR_FIXTURES:-"\(.*\)"}$/\1/p' "$root/tools/run/pre-pr.sh"); do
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

echo
echo "$passed passed, $failed failed"
[ "$failed" -eq 0 ]
