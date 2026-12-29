#!/bin/sh
# What holds the declarations the build of this engine makes about itself:
# the `--locked` flag on the cargo runs that must not rewrite the lock, the
# Apache-2.0 license every crate manifest inherits, and the one test target of
# a crate that declares one.
#
# None is behavior. Each is a declaration that is green the day it lands
# and green forever, so nothing about a passing CI run tells you that one is
# still there. That is what this suite is for, and it is the reason it exists
# separately from any check rule: no rule of this engine reads a `Cargo.toml`
# or a workflow file, and none should.
#
# Run it from anywhere:
#     sh tools/engine/build-declaration-fixtures.sh
#
# # WHAT EACH HALF WOULD LOSE, AND WHICH HALF NEEDS THIS SUITE
#
# The license half is self-guarding in one direction and not in the other.
# Delete `license` from `[workspace.package]` in `engine/Cargo.toml` and every
# cargo command fails before it compiles anything:
#
#     error inheriting `license` from workspace root manifest's
#     `workspace.package.license`
#
# So the removal direction is unrepresentable and needs no fixture. The
# direction that stays silent is a crate whose manifest forgets
# `license.workspace = true`: it reports `license: null` to `cargo metadata`,
# every other crate still reports Apache-2.0, and nothing anywhere says so.
# Case group 1 enumerates the crate directories rather than listing them, so a
# crate added later has to answer for itself.
#
# The `--locked` half has no self-guard at all in either direction. A flag
# dropped from one CI step, or a further copy of the install command landing
# without it, changes no exit status on a lock that is in sync — which is every
# day until the day it matters. Case groups 2 and 3 enumerate the invocation
# sites rather than listing them, for the same reason.
#
# A third declaration came with #2637: a crate that says `autotests = false`
# links one test executable, whose root `tests/main.rs` names each test file
# with a `mod` line. Cargo compiles only what that root names, so a new
# `tests/<name>.rs` that nobody adds to it is never compiled and no run says
# so. Case 7b enumerates the files, and case 12 provokes its judge. Case 7c
# reads every tracked command that names a test target, because
# `--test <file>` names no target of such a crate, and case 12b provokes that
# judge. Such a crate can declare a second target behind a feature, which is
# how a hidden test of a probe oracle stays out of `main`. Nothing compiles
# that target unless a command passes the feature, so case 7d reads the
# manifest, the oracle command and the CI step that lints it, and case 12c
# provokes that judge. An oracle command can reach cargo through a script,
# as the eight oracles of `headwater-cli` do through
# `tools/probe/oracles/test-passes.sh`. Case 7d then takes the crate and the
# target from the arguments of that command, or from the file that `--args`
# names, and reads the cargo line of the script for the feature.
#
# # HOW EACH POPULATION IS READ, WHICH IS WHERE THE EASY MISTAKE IS
#
# `.github/workflows/ci.yml` is read by parsing it, not by matching a line
# shape. Every `run:` value is scanned as shell, single-line and block scalar
# alike, so `cd engine && cargo tree`, `RUSTFLAGS=… cargo build` and
# `bash -c "cargo test"` are all found. The first cut of this suite anchored a
# regular expression at the start of the line and silently saw none of those
# three: it could not tell "no other cargo step exists" from "a cargo step
# exists in a shape I do not parse", and the wrong reading returned green.
# Case 8b plants those shapes, and a block scalar, so the parse is held
# rather than asserted.
#
# The install command is read per OCCURRENCE and not per line. Filtering lines
# — `grep -n <cmd> | grep -v <cmd> --locked` — drops a whole line when any
# occurrence on it carries the flag, and this repository forbids hard-wrapped
# Markdown, so its paragraphs are single long lines and a paragraph contrasting
# the flagged form with the unflagged one would hide the unflagged one at exit
# 0. Each occurrence is judged on the text that follows it, up to the next
# shell operator, quote or backtick, so `-j2` or any other flag between the
# manifest path and `--locked` is read correctly rather than reported as a
# defect. A copy split over a `\` line continuation is reported as unflagged,
# which is loud and wrong in the safe direction.
#
# # THE BOUNDARY, WHICH IS DELIBERATE AND IS NOT COVERAGE MISSING
#
# `--locked` is required where a lock rewrite would be both silent and
# unwanted: the cargo steps of `.github/workflows/ci.yml`, the two container
# commands of `engine/README.md` that reproduce CI's floor, and every copy of
# the release build of the CLI that a stranger or an agent is handed. It is NOT
# required on a maintainer's own loop — the `cargo run` and `cargo test`
# commands at the top and the end of `engine/README.md`, and the
# `cargo test --workspace` line two skills carry — because there a rewritten
# lock is the intended result of adding a dependency, and `--locked` would
# refuse the very thing the maintainer meant. That is why case 7's population
# is `cargo build` naming `-p headwater-cli` and not every cargo command that
# names the engine.
#
# Three cargo shapes in this tree are out of scope, each for its own reason,
# written here rather than left to be inferred from their absence:
#
#   The Q1 language spike is a second cargo workspace with its own committed
#   `Cargo.lock` and its own `build.sh`. No workflow runs that script and
#   nothing builds that workspace, so its lock is a second ungated committed
#   lock and this suite leaves it that way rather than pretending otherwise.
#   It is named here by what it is rather than by where it lives, because it
#   moved once already: #591 took it from `spike/` to `tools/engine/language-spike/`
#   while this branch was open. It names no `-p headwater-cli`, so the move
#   changes no population read below — measured on `origin/main`, not assumed.
#
#   `engine/.cargo/config.toml` declares four aliases, two of which expand to a
#   release build of the CLI. An alias is invoked as `cargo release-cli`, is a
#   maintainer convenience, and answers to the maintainer's-loop half of the
#   boundary above.
#
# `cargo fmt` and `cargo --version` are exempt everywhere, for two different
# reasons that are worth keeping apart. `cargo fmt --locked` REJECTS the flag —
# `error: unexpected argument '--locked' found` — because fmt reads no manifest
# and resolves nothing. `cargo --version --locked` ACCEPTS it and exits 0,
# ignoring it, for the same underlying reason. So neither can rewrite a lock,
# and only one of them would fail if the flag were added. The judge reads the
# subcommand and exempts those two shapes, rather than carrying a list of
# blessed lines that would go stale.
#
# # WHAT IT NEEDS, AND WHAT IT WRITES
#
# `git`, `awk` and `cargo`. Case group 1's last case runs
# `cargo metadata --no-deps --locked --format-version 1`, which resolves
# nothing beyond the workspace and compiles nothing; it carries `--locked`
# itself, so this suite cannot rewrite the lock it is checking. Every scratch
# file is made under `mktemp -d`, the directory goes on an interrupt, and
# nothing inside this checkout is written.

set -u

root=$(cd "$(dirname "$0")/../.." && pwd)

if ! command -v git >/dev/null 2>&1; then
    echo "no \`git\` on the path, and every site below is enumerated from the" >&2
    echo "  tracked tree. This suite stops rather than reporting a row of" >&2
    echo "  passes over a set it could not read." >&2
    exit 1
fi
if ! command -v cargo >/dev/null 2>&1; then
    echo "no \`cargo\` on the path. The license cases below read what cargo" >&2
    echo "  reports, which is the whole point of declaring the field, so this" >&2
    echo "  suite stops rather than skipping them." >&2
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

# The install command, assembled from three pieces so that no line of this file
# holds `cargo build`, and no line holds the whole command either. That is not
# fastidiousness. This file is a tracked file and the judges below read the
# tracked tree, so a copy written here whole would be a copy of the install
# command with no `--locked` on it, and case 7 would report its own source as
# the offender. The first CI run of this suite did exactly that.
#
# It did not fail locally, and the reason is worth knowing: `git grep` reads
# tracked files only, and this file was still untracked when the suite was
# first run over it. A new file that a suite reads through git is invisible to
# that suite until it is committed, so a local green over an uncommitted
# addition is not a reading of the population the suite will see.
install_verb='cargo'
install_head='build --release -p headwater-cli'
install_key='-p headwater-cli'
install_tail='--manifest-path engine/Cargo.toml'
install_cmd="$install_verb $install_head $install_tail"

# cargo_offenders FILE MODE SELECTOR
#
# Print one line per cargo invocation that must carry `--locked` and does not,
# then `TOTAL EXEMPT FLAGGED` on the last line, always — so a parse that
# stopped finding anything reads as zero flagged rather than as zero missing.
#
# MODE `workflow` parses the file as a GitHub workflow and scans the value of
# every `run:` key, both the single-line form and the block scalar. A YAML
# comment, a `name:` line and a shell comment inside a run block are not
# commands and are never scanned. MODE `lines` scans every line matching
# SELECTOR, which is what a Markdown file needs.
#
# An invocation runs from `cargo ` to the next shell operator or closing quote,
# so a line joining two of them with `&&` is read as two.
cargo_offenders() {
    awk -v mode="$2" -v sel="$3" '
        function classify(inv,   cmd, w) {
            split(inv, w, /[ \t]+/)
            cmd = w[1]
            # `fmt` rejects the flag; `--version` accepts and ignores it.
            # Neither reads a manifest, so neither can rewrite a lock.
            if (cmd == "fmt" || substr(cmd, 1, 1) == "-") { exempt++; return }
            if (inv ~ /(^|[ \t])--locked([^A-Za-z0-9_-]|$)/) { flagged++; return }
            print "cargo " inv
        }
        function scan(text,   rest, inv) {
            rest = text
            while (match(rest, /cargo [^ \t]/)) {
                rest = substr(rest, RSTART + 6)
                inv = rest
                if (match(inv, /(&&|\|\||;|")/)) inv = substr(inv, 1, RSTART - 1)
                sub(/[ \t]+$/, "", inv)
                total++
                classify(inv)
            }
        }
        mode == "lines" { if ($0 ~ sel) scan($0); next }
        /^[ \t]*#/ { next }
        {
            if (inblock) {
                if ($0 ~ /^[ \t]*$/) next
                if (match($0, /[^ \t]/) - 1 >= blockind) { scan($0); next }
                inblock = 0
            }
            p = index($0, "run:")
            if (p > 0 && substr($0, 1, p - 1) ~ /^[ \t-]*$/) {
                rest = substr($0, p + 4)
                sub(/^[ \t]+/, "", rest)
                if (rest ~ /^[|>][-+0-9]*$/) { inblock = 1; blockind = p; next }
                scan(rest)
            }
        }
        END { print total + 0, exempt + 0, flagged + 0 }
    ' "$1"
}

counts() { cargo_offenders "$1" "$2" "$3" | tail -1; }
offenders() { cargo_offenders "$1" "$2" "$3" | sed '$d'; }

# install_judge DIR
#
# Every `cargo build` in DIR's tracked files that names `-p headwater-cli`,
# judged one occurrence at a time. Prints `path:line: cargo build …` for each
# occurrence missing `--locked`, then `TOTAL FLAGGED` on the last line.
install_judge() {
    # `docs/probe-runs` is out: a transcript holds the commands a recorded
    # session typed, verbatim, and no reader is handed one of them as an
    # install line (#1659).
    ( cd "$1" && git grep -n -F -e "$install_key" -- . ':(exclude)docs/probe-runs' 2>/dev/null ) |
        awk -v verb="$install_verb build" -v key="$install_key" '
            {
                pfx = (match($0, /^[^:]*:[0-9]+:/)) ? substr($0, 1, RLENGTH) : ""
                rest = $0
                while ((p = index(rest, verb)) > 0) {
                    rest = substr(rest, p + length(verb))
                    inv = rest
                    if (match(inv, /(&&|\|\||;|"|`)/)) inv = substr(inv, 1, RSTART - 1)
                    if (index(inv, key) == 0) continue
                    total++
                    if (inv ~ /(^|[ \t])--locked([^A-Za-z0-9_-]|$)/) flagged++
                    else print pfx " " verb inv
                }
            }
            END { print total + 0, flagged + 0 }
        '
}

# The crates that still link one test executable for each file of `tests/`,
# each with the reason. A crate leaves this list in the change that gives it
# one target, and case 7b fails a line that outlived its reason (#2637).
#
# No crate is on it. `cli` was the last, and it left in the change that made
# each of its eight hidden tests of the probe oracles a `[[test]]` of its own
# behind the `probe-oracle` feature (#2637, slice 4). A line is
# `crate|reason`, and a crate that goes on the list again says here why.
spread_allowed() {
    :
}

# test_target_judge CRATES_DIR ALLOWED_FILE
#
# Print one line per defect in how the crates under CRATES_DIR declare their
# integration tests, then `CRATES ONE_TARGET FILES` on the last line, always.
# ALLOWED_FILE holds `crate|reason` lines.
#
# A crate that says `autotests = false` compiles only what a `[[test]]` names.
# So each `tests/*.rs` there must be the `path` of a `[[test]]`, or a
# `mod <stem>;` line of a file that is one. A `[[test]]` that says
# `test = false` is no target, and a `mod` line under a `#[cfg(...)]` is no
# `mod` line, because cargo runs nothing of the first and compiles the second
# on no host, as under `#[cfg(any())]`, or on some hosts and not on others,
# as under `#[cfg(windows)]`. The judge does not evaluate a condition, so it
# reads every one as a file that some host never compiles. The condition
# can stand anywhere among the attributes of the `mod` line, with a comment
# or an empty line between them, so `#[cfg(windows)]`, `#[rustfmt::skip]`,
# `mod a;` is a `mod` line under a condition. A file that is neither is never
# compiled, its cases never run, and the suite stays green: that is the defect
# cargo reports nowhere. Only `.rs` files directly in `tests/` are read. A
# recording beside them and a module in a subdirectory are not targets.
#
# A file that is the `path` of a `[[test]]` and that another root names with
# `mod` is compiled as two targets, and it is a line: `no_fetch.rs` of `cli`
# is a target of its own so that the one command that runs it compiles
# nothing else, and a `mod no_fetch;` in `main.rs` builds without a word.
# The order of the `[[test]]` tables does not matter. A root names a file
# with `mod <stem>;`, with `pub mod <stem>;` or `pub(crate) mod <stem>;`, or
# with `#[path = "<file>"]` above a module of any name, as the gated-target
# judge reads them. A `#[path]` is an attribute of the `mod` item below it,
# so the judge decides at that item and not at the attribute: a `#[cfg]`
# between the two makes it a file that some host never compiles, and the
# `#[path]` reaches no item after that one.
#
# A crate with more than one such file and no `autotests = false` links one
# executable for each, and it fails unless ALLOWED_FILE names it. A crate that
# ALLOWED_FILE names and that needs no allowance fails too.
test_target_judge() {
    tj_crates=0
    tj_one=0
    tj_files=0
    for tj_dir in "$1"/*/; do
        [ -f "$tj_dir/Cargo.toml" ] || continue
        tj_crates=$((tj_crates + 1))
        tj_name=$(basename "$tj_dir")
        tj_count=0
        for tj_file in "$tj_dir"tests/*.rs; do
            [ -f "$tj_file" ] && tj_count=$((tj_count + 1))
        done
        tj_allowed=no
        grep -q "^$tj_name|" "$2" && tj_allowed=yes
        if grep -q '^autotests *= *false' "$tj_dir/Cargo.toml"; then
            tj_one=$((tj_one + 1))
            [ "$tj_allowed" = yes ] &&
                echo "$tj_name: has one declared target and is still on the list of crates that have none"
            tj_roots=$(awk 'function flush() { if (t && p != "" && !off) print p; p = ""; off = 0 }
                            /^\[\[test\]\]/ {flush(); t = 1; next}
                            /^\[/ {flush(); t = 0}
                            t && /^path *=/ {p = $3; gsub(/"/, "", p)}
                            t && /^test *= *false/ {off = 1}
                            END {flush()}' "$tj_dir/Cargo.toml")
            for tj_file in "$tj_dir"tests/*.rs; do
                [ -f "$tj_file" ] || continue
                tj_files=$((tj_files + 1))
                tj_base=$(basename "$tj_file")
                tj_stem=${tj_base%.rs}
                tj_held=no
                tj_own=no
                tj_modded=
                for tj_root in $tj_roots; do
                    if [ "$tj_root" = "tests/$tj_base" ]; then tj_held=yes; tj_own=yes; continue; fi
                    if [ -f "$tj_dir$tj_root" ] &&
                        awk -v m="mod $tj_stem;" -v at="#[path = \"$tj_base\"]" '
                            {line = $0; sub(/^pub(\([a-z]+\))? /, "", line)}
                            /^#\[cfg\(/ {cfg = 1}
                            index($0, at) == 1 {pathed = 1}
                            (index(line, m) == 1 || (pathed && line ~ /^mod [A-Za-z0-9_]+;/)) && !cfg {found = 1}
                            !/^#\[/ && !/^\/\// && !/^[ \t]*$/ {cfg = 0; pathed = 0}
                            END {exit !found}' "$tj_dir$tj_root"; then
                        tj_held=yes; tj_modded=$tj_root
                    fi
                done
                [ "$tj_own" = yes ] && [ -n "$tj_modded" ] &&
                    echo "$tj_name/tests/$tj_base: a [[test]] has it as its path and $tj_modded names it with \`mod $tj_stem;\`, so it is compiled as two targets"
                [ "$tj_held" = yes ] ||
                    echo "$tj_name/tests/$tj_base: no [[test]] names it and no declared target has \`mod $tj_stem;\`, so it is never compiled"
            done
        elif [ "$tj_count" -gt 1 ]; then
            [ "$tj_allowed" = yes ] ||
                echo "$tj_name: $tj_count files in tests/ and no \`autotests = false\`, so cargo links $tj_count test executables"
        elif [ "$tj_allowed" = yes ]; then
            echo "$tj_name: is on the list of crates that link one executable for each file, and has $tj_count"
        fi
    done
    echo "$tj_crates $tj_one $tj_files"
}

# test_tables MANIFEST
#
# Prints `name|path|feature` for each `[[test]]` table of MANIFEST. The third
# field is the first name of `required-features`, and it is empty for a table
# that has none.
test_tables() {
    awk 'function flush() { if (t) print n "|" p "|" f; n = ""; p = ""; f = "" }
         function quoted(s) { sub(/^[^"]*"/, "", s); sub(/".*/, "", s); return s }
         /^\[\[test\]\]/ {flush(); t = 1; next}
         /^\[/ {flush(); t = 0}
         t && /^name *=/ {n = quoted($0)}
         t && /^path *=/ {p = quoted($0)}
         t && /^required-features *=/ {f = quoted($0)}
         END {flush()}' "$1"
}

# named_target_judge CRATES_DIR FILE...
#
# Prints one line for each command in the files that names a test target that
# no `[[test]]` declares, of a crate whose manifest says `autotests = false`,
# and one for a command that names a crate with no directory. Such a crate
# declares `main`, and it can declare a second target behind a feature, so
# the names are read from the manifest and the line states them. A command
# may write `--test=<name>` and may put other flags between the crate and
# `--test`, and a manifest may write `autotests=false`. The last line is the
# number of commands read and the number that name `main`.
named_target_judge() {
    nt_crates=$1; shift
    grep -HnoE -e '-p headwater-[a-z0-9-]+( --?[a-z][a-z-]*([ =][A-Za-z0-9_./][A-Za-z0-9_./-]*)?)* --test[ =][a-z0-9_]+' "$@" >"$scratch/nt-hits"
    while IFS= read -r nt_hit; do
        nt_at=${nt_hit%%:-p headwater-*}
        nt_crate=${nt_hit##*-p headwater-}; nt_crate=${nt_crate%% *}
        nt_target=${nt_hit##*--test}; nt_target=${nt_target#[ =]}
        if [ ! -f "$nt_crates/$nt_crate/Cargo.toml" ]; then
            printf '%s: names the crate %s, which has no directory\n' "$nt_at" "$nt_crate"
        elif grep -q '^autotests *= *false' "$nt_crates/$nt_crate/Cargo.toml"; then
            nt_declared=$(test_tables "$nt_crates/$nt_crate/Cargo.toml" | cut -d'|' -f1 | tr '\n' ' ')
            case " $nt_declared" in
                *" $nt_target "*) ;;
                *) printf '%s: names --test %s of %s, which declares the targets: %s\n' \
                    "$nt_at" "$nt_target" "$nt_crate" "${nt_declared% }" ;;
            esac
        fi
    done <"$scratch/nt-hits"
    echo "$(grep -c . "$scratch/nt-hits") $(grep -c -e '--test[ =]main$' "$scratch/nt-hits")"
}

# names_target LINE TARGET
#
# Succeeds when LINE passes `--test <pattern>` or `--test=<pattern>` with a
# pattern that matches TARGET. Cargo takes a glob there, so the pattern is
# matched as one, with its quotes removed.
names_target() {
    nm_prev=
    set -f
    for nm_word in $1; do
        nm_pat=
        case "$nm_word" in --test=*) nm_pat=${nm_word#--test=} ;; esac
        [ "$nm_prev" = --test ] && nm_pat=$nm_word
        nm_prev=$nm_word
        nm_pat=$(printf '%s' "$nm_pat" | tr -d "\"'")
        [ -n "$nm_pat" ] || continue
        # shellcheck disable=SC2254
        case "$2" in $nm_pat) set +f; return 0 ;; esac
    done
    set +f
    return 1
}

# passes_feature LINE FEATURE
passes_feature() {
    case "$1 " in *"--features $2 "* | *"--features=$2 "*) return 0 ;; esac
    return 1
}

# gated_target_judge CRATES_DIR PROBE_DECLARATION WORKFLOW TREE
#
# Reads each crate under CRATES_DIR that says `autotests = false`, and prints
# one line for each defect in a test target that sits behind a feature. The
# last line is the number of such targets, the number of held test files and
# the number of oracle commands that reach a gated target through a script,
# always.
#
# A probe oracle holds a hidden test, and `tools/probe/seal.sh` removes that
# file from every probe workspace. So the file cannot be a module of
# `tests/main.rs`: a `mod` line for a removed file does not compile, and every
# sealed workspace would fail to build its tests. It is a `[[test]]` of its
# own with `required-features`, which cargo skips when the feature is off.
# Three things then fail with no run going red, and each is a line here:
#
#   (a) a `tests/*.rs` file that a `holds` line of PROBE_DECLARATION names is
#       not the `path` of a `[[test]]` with `required-features`, or a declared
#       root names it with `mod`;
#   (b) no step of WORKFLOW names a gated target with `--features <f>` for
#       its crate, so nothing compiles or lints it: `--all-targets` and
#       `cargo test --workspace` both skip a target whose feature is off;
#   (c) an oracle command of PROBE_DECLARATION names a gated target with
#       `--test` and passes no `--features <f>`, so cargo refuses it. An
#       oracle command that runs a script names no `--test` itself. Its
#       crate and its target are the first two arguments after the script
#       that open with no `--`, read from the command or from the file that
#       `--args` names under TREE. Where that pair is a gated
#       target, each line of the script that says ` test ` and `--test` must
#       pass `--features <f>`, and the line names the oracle, the target and
#       the script. A script with no such line and a file of arguments that
#       is not there are a line each.
#
# A root names a file with `mod <stem>;`, with `pub mod <stem>;` or
# `pub(crate) mod <stem>;`, or with `#[path = "<file>"]` above a module of
# any name, and each is a line of (a).
#
# A comment line of WORKFLOW is no step, a step that says `if: false` runs
# nothing, and a line is a cargo command only when `cargo` is its first word,
# so `echo cargo clippy ...` is none. That reads a command behind `cd` or an
# assignment as no step, which is wrong in the loud direction. A crate with
# no `autotests = false` is not read: cargo finds each of its files itself,
# held or not.
gated_target_judge() {
    gt_gated=0
    gt_held=0
    gt_scripted=0
    grep -E '^ *holds: *\[' "$2" | sed -e 's/^[^[]*\[//' -e 's/\].*//' | tr ',' '\n' |
        sed -e 's/^ *//' -e 's/ *$//' >"$scratch/gt-holds"
    grep -E '^ *command: ' "$2" >"$scratch/gt-commands"
    awk 'function flush(  i) { if (!off) for (i = 0; i < n; i++) print buf[i]; n = 0; off = 0 }
         /^ *#/ {next}
         /^ *- / {flush()}
         /^ *(- )?if: *(false|[$][{][{] *false *[}][}]) *$/ {off = 1}
         {buf[n++] = $0}
         END {flush()}' "$3" |
        sed -e 's/^ *//' -e 's/^- //' -e 's/^run: *//' | grep '^cargo ' >"$scratch/gt-steps"
    # `oracle|script|crate|target` for each oracle command that runs a script.
    awk '/^  [A-Za-z0-9_-]+: *$/ {name = $1; sub(/:$/, "", name)}
         /^ *command: / {line = $0; sub(/^ *command: */, "", line); print name "|" line}' "$2" >"$scratch/gt-named-commands"
    : >"$scratch/gt-scripted"
    while IFS='|' read -r gt_oracle gt_line; do
        gt_script=
        gt_args=
        gt_lost=
        : >"$scratch/gt-argv"
        set -f
        for gt_word in $gt_line; do
            if [ -z "$gt_script" ]; then
                case "$gt_word" in *.sh) gt_script=$gt_word ;; esac
            elif [ "$gt_args" = next ]; then
                gt_args=
                if [ -f "$4/$gt_word" ]; then
                    grep -v '^#' "$4/$gt_word" >>"$scratch/gt-argv"
                else
                    gt_lost=$gt_word
                fi
            elif [ "$gt_word" = --args ]; then
                gt_args=next
            else
                printf '%s\n' "$gt_word" >>"$scratch/gt-argv"
            fi
        done
        set +f
        [ -n "$gt_script" ] || continue
        if [ -n "$gt_lost" ]; then
            echo "$gt_oracle: its command names the file of arguments $gt_lost, which is not there, so its target is not read"
            continue
        fi
        awk -v o="$gt_oracle" -v s="$gt_script" '
            /^--/ || /^[ \t]*$/ {next}
            {word[++n] = $0}
            END {if (n >= 2) print o "|" s "|" word[1] "|" word[2]}' "$scratch/gt-argv" >>"$scratch/gt-scripted"
    done <"$scratch/gt-named-commands"
    for gt_dir in "$1"/*/; do
        [ -f "$gt_dir/Cargo.toml" ] || continue
        grep -q '^autotests *= *false' "$gt_dir/Cargo.toml" || continue
        gt_name=$(basename "$gt_dir")
        test_tables "$gt_dir/Cargo.toml" >"$scratch/gt-tables"
        for gt_file in "$gt_dir"tests/*.rs; do
            [ -f "$gt_file" ] || continue
            gt_base=$(basename "$gt_file")
            gt_stem=${gt_base%.rs}
            grep -qxF "engine/crates/$gt_name/tests/$gt_base" "$scratch/gt-holds" || continue
            gt_held=$((gt_held + 1))
            awk -F'|' -v p="tests/$gt_base" '$2 == p && $3 != "" {found = 1} END {exit !found}' "$scratch/gt-tables" ||
                echo "$gt_name/tests/$gt_base: an oracle holds it and no [[test]] with required-features has it as its path, so a workspace without it does not build its tests"
            while IFS='|' read -r gt_t gt_p gt_f; do
                [ "$gt_p" != "tests/$gt_base" ] && [ -f "$gt_dir$gt_p" ] || continue
                awk -v m="mod $gt_stem;" -v at="#[path = \"$gt_base\"]" '
                    {line = $0; sub(/^pub(\([a-z]+\))? /, "", line)}
                    index(line, m) == 1 && prev !~ /^#\[cfg\(any\(\)\)\]/ {found = 1}
                    index($0, at) > 0 {found = 1}
                    {prev = $0}
                    END {exit !found}' "$gt_dir$gt_p" &&
                    echo "$gt_name/tests/$gt_base: an oracle holds it and $gt_p names it with a \`mod\` line, so a workspace without it does not build its tests"
            done <"$scratch/gt-tables"
        done
        while IFS='|' read -r gt_t gt_p gt_f; do
            [ -n "$gt_f" ] || continue
            gt_gated=$((gt_gated + 1))
            gt_step=no
            while IFS= read -r gt_line; do
                case "$gt_line " in *"-p headwater-$gt_name "*) ;; *) continue ;; esac
                passes_feature "$gt_line" "$gt_f" || continue
                if names_target "$gt_line" "$gt_t"; then gt_step=yes; break; fi
            done <"$scratch/gt-steps"
            [ "$gt_step" = yes ] ||
                echo "$gt_name: no step of the workflow names --test $gt_t with --features $gt_f, so nothing compiles or lints that target"
            while IFS= read -r gt_line; do
                case "$gt_line " in *"-p headwater-$gt_name "*) ;; *) continue ;; esac
                names_target "$gt_line" "$gt_t" || continue
                passes_feature "$gt_line" "$gt_f" ||
                    echo "$gt_name: an oracle command names --test $gt_t with no --features $gt_f, so cargo refuses it"
            done <"$scratch/gt-commands"
            while IFS='|' read -r gt_oracle gt_script gt_named gt_target; do
                [ "$gt_named" = "headwater-$gt_name" ] && [ "$gt_target" = "$gt_t" ] || continue
                gt_scripted=$((gt_scripted + 1))
                : >"$scratch/gt-cargo-lines"
                [ -f "$4/$gt_script" ] &&
                    grep -v '^ *#' "$4/$gt_script" | grep -E -e ' test .*--test[ =]' >"$scratch/gt-cargo-lines"
                if [ ! -s "$scratch/gt-cargo-lines" ]; then
                    echo "$gt_oracle: runs --test $gt_t of $gt_name through $gt_script, which has no cargo line that names a test target, so nothing says whether it passes --features $gt_f"
                    continue
                fi
                while IFS= read -r gt_cargo; do
                    passes_feature "$gt_cargo" "$gt_f" ||
                        echo "$gt_oracle: runs --test $gt_t of $gt_name through $gt_script, whose cargo line passes no --features $gt_f, so cargo refuses it"
                done <"$scratch/gt-cargo-lines"
            done <"$scratch/gt-scripted"
        done <"$scratch/gt-tables"
    done
    echo "$gt_gated $gt_held $gt_scripted"
}

echo "the license every crate inherits"

# 1. The inheritance source. Without this line the workspace does not load at
#    all, so this case is about the value rather than about the presence.
declared=$(awk '/^\[workspace\.package\]/ {in_block = 1; next}
                /^\[/ {in_block = 0}
                in_block && /^license *=/ {print $3}' "$root/engine/Cargo.toml")
same "\`[workspace.package]\` declares the license" '"Apache-2.0"' "$declared"

# 2. Every crate opts in. Enumerated from the directories, not listed, so a
#    crate added later is in this population the moment it exists.
crates=0
missing=""
for dir in "$root"/engine/crates/*/; do
    crates=$((crates + 1))
    if ! grep -q '^license\.workspace = true$' "$dir/Cargo.toml"; then
        missing="$missing $(basename "$dir")"
    fi
done
same "every crate manifest inherits it" "" "$missing"
if [ "$crates" -gt 0 ]; then
    pass "  over every crate directory there is ($crates read)"
else
    fail "  over every crate directory there is" \
        "no crate directory was read, so the case above measured nothing"
fi

# 3. And the workspace membership is that same set, so case 2's population is
#    the set cargo actually builds rather than a directory listing beside it.
members=$(awk '/^members = \[/ {in_list = 1; next}
               /^\]/ {in_list = 0}
               in_list {gsub(/[",]/, ""); gsub(/^ +| +$/, ""); sub(/^crates\//, "")
                        if ($0 != "") print}' "$root/engine/Cargo.toml" | sort | tr '\n' ' ')
dirs=$(for d in "$root"/engine/crates/*/; do basename "$d"; done | sort | tr '\n' ' ')
same "  and the workspace members are exactly those directories" "$dirs" "$members"

# 4. What cargo reports, which is the reading the declaration exists for. A
#    manifest key nothing reads back is the shape this whole suite refuses.
cargo metadata --no-deps --locked --format-version 1 \
    --manifest-path "$root/engine/Cargo.toml" >"$scratch/metadata.json" 2>"$scratch/metadata.err"
status=$?
if [ "$status" -ne 0 ]; then
    fail "cargo reports the license for every workspace member" \
        "\`cargo metadata --no-deps --locked\` exited $status: $(head -1 "$scratch/metadata.err")"
else
    apache=$(grep -o '"license":"Apache-2.0"' "$scratch/metadata.json" | wc -l | tr -d ' ')
    null=$(grep -o '"license":null' "$scratch/metadata.json" | wc -l | tr -d ' ')
    same "cargo reports the license for every workspace member" "$crates" "$apache"
    same "  and reports it for no member as null" 0 "$null"
fi

# 4b. The sentence the manifest comment makes about the sources, held rather
#     than asserted. `engine/Cargo.toml` says the license restates the SPDX
#     header every source file under `crates/` carries, and a comment claiming
#     a property of 219 files is the shape that goes false in silence. A file
#     under a `fixtures/` directory is exempt, because a fixture whose purpose
#     is to not be a document correctly carries no header — that is the one
#     file the issue names, and the exemption is stated as a rule rather than
#     as that path, so the next such fixture needs no edit here.
sources=0
exempt_rs=0
no_header=""
for file in $(cd "$root" && git ls-files 'engine/crates/**/*.rs'); do
    case "$file" in
        */fixtures/*) exempt_rs=$((exempt_rs + 1)); continue ;;
    esac
    sources=$((sources + 1))
    head -1 "$root/$file" | grep -q '^// SPDX-License-Identifier: Apache-2.0$' ||
        no_header="$no_header $file"
done
same "every source file under \`crates/\` opens with the SPDX header" "" "$no_header"
if [ "$sources" -gt 0 ]; then
    pass "  over every tracked \`.rs\` that is not a fixture ($sources read, $exempt_rs exempt)"
else
    fail "  over every tracked \`.rs\` that is not a fixture" \
        "no source file was read, so the case above measured nothing"
fi

echo "the flag on every cargo run that must not rewrite the lock"

# 5. The workflow, parsed rather than pattern-matched. Every `run:` value is
#    read as shell, so a step added below the ones this change edited has to
#    carry the flag whatever shape it is written in.
set -- $(counts "$root/.github/workflows/ci.yml" workflow '')
ci_total=$1; ci_exempt=$2; ci_flagged=$3
bad=$(offenders "$root/.github/workflows/ci.yml" workflow '')
same "every cargo step in the workflow that resolves a manifest carries \`--locked\`" "" "$bad"
if [ "$ci_flagged" -ge 3 ] && [ "$ci_total" -gt "$ci_exempt" ]; then
    pass "  over every \`run:\` value in the file ($ci_total invocations, $ci_exempt exempt, $ci_flagged flagged)"
else
    fail "  over every \`run:\` value in the file" \
        "$ci_total invocations, $ci_exempt exempt, $ci_flagged flagged — too few to have parsed the file"
fi

# 6. The two container commands, which exist to reproduce CI's floor and so
#    answer to CI's rule. Asked of the image line rather than of the file,
#    because the maintainer's loop in that README is deliberately exempt. The
#    flagged count is asserted, not just the offender count, so an image tag
#    change that stopped the selector matching fails here instead of reading as
#    nothing to report.
set -- $(counts "$root/engine/README.md" lines 'rust:1[.][0-9]+')
rd_total=$1; rd_exempt=$2; rd_flagged=$3
bad=$(offenders "$root/engine/README.md" lines 'rust:1[.][0-9]+')
same "both container commands carry it" "" "$bad"
same "  and there are two of them, beside the one \`fmt\` that cannot" 2 "$rd_flagged"
same "  which is every cargo run on an image line" 3 "$rd_total"
same "  and the exempt one is \`fmt\`" 1 "$rd_exempt"

# 7. The release build of the CLI, wherever a stranger or an agent is handed a
#    copy of it. These live in files that no single reader owns, and the
#    failure this refuses is a further copy landing unflagged: a README that
#    says `--locked` beside a dozen copies that do not is worse than none of
#    them saying it, because it reads as a guarantee.
#
#    The offenders are named rather than counted. A case that reports
#    `expected 15, got 14` is a case whose reader has to go and find out which
#    one, and the first CI run of this suite made somebody do that.
set -- $(install_judge "$root" | tail -1)
inst_total=$1; inst_flagged=$2
bad=$(install_judge "$root" | sed '$d')
if [ -z "$bad" ] && [ "$inst_total" = "$inst_flagged" ]; then
    pass "every copy of the release build of the CLI carries it"
else
    fail "every copy of the release build of the CLI carries it" \
        "$inst_total occurrences, $inst_flagged flagged. Unflagged:
$(printf '%s\n' "$bad" | sed 's/^/            /')"
fi
if [ "$inst_total" -gt 0 ]; then
    pass "  over every occurrence in the tracked tree ($inst_total read)"
else
    fail "  over every occurrence in the tracked tree" \
        "no occurrence was found, so the case above compared zero with zero"
fi

echo "one integration-test target for each crate"

# 7b. Every test file of a crate with one declared target is compiled, and no
#     crate went back to one executable for each file. Enumerated from the
#     crate directories, so a test file or a crate added later answers here.
#     The counts are asserted, so a judge that read no manifest fails.
spread_allowed >"$scratch/spread-allowed"
set -- $(test_target_judge "$root/engine/crates" "$scratch/spread-allowed" | tail -1)
tt_crates=$1; tt_one=$2; tt_files=$3
bad=$(test_target_judge "$root/engine/crates" "$scratch/spread-allowed" | sed '$d')
same "every test file is compiled, and each crate with several has one target" "" "$bad"
if [ "$tt_crates" = "$crates" ] && [ "$tt_one" -ge 12 ] && [ "$tt_files" -gt "$tt_one" ]; then
    pass "  over every crate directory ($tt_crates read, $tt_one with one declared target, $tt_files files in them)"
else
    fail "  over every crate directory" \
        "$tt_crates crates read of $crates, $tt_one with one declared target, $tt_files files in them: too few to have read the manifests"
fi

# 7c. A hand-written command that names a test target of a crate with one
#     declared target names a target its manifest declares. Cargo refuses any
#     other name there, and a reader meets the refusal only when they paste
#     the line. Enumerated from the tracked tree, not listed: every file that
#     holds a `-p headwater-<crate> ... --test` command is read, so a workflow
#     step, an oracle command and a governed document answer here beside the
#     two pages a contributor copies from and the test files, whose headers
#     carry the bless commands. Five paths are out, each for its reason. The
#     count is asserted against the crates of 7b, because each root names its
#     own command, so a search that matched nothing fails.
#
#     `docs/reviews`, `docs/probe-runs` and `docs/probe-results` are
#     point-in-time records: a review, a transcript and a recorded result
#     state the command that somebody typed on that day, and no reader is
#     handed one of them to paste. This file plants wrong commands on purpose,
#     in case 12b. `tools/engine/language-spike` is a spike with a workspace
#     of its own, and its crates are not under `engine/crates`.
named_key='-p headwater-[a-z0-9-]+ .*--test[ =]'
(cd "$root" && git grep -lE -e "$named_key" -- . \
    ':(exclude)docs/reviews' ':(exclude)docs/probe-runs' ':(exclude)docs/probe-results' \
    ':(exclude)tools/engine/build-declaration-fixtures.sh' \
    ':(exclude)tools/engine/language-spike') >"$scratch/named-files"
(cd "$root" && set -- $(tr '\n' ' ' <"$scratch/named-files") && named_target_judge engine/crates "$@" /dev/null) >"$scratch/named"
bad=$(sed '$d' "$scratch/named")
same "a command that names a test target of a one-target crate names one it declares" "" "$bad"
set -- $(tail -1 "$scratch/named")
if [ "$2" -ge "$tt_one" ]; then
    pass "  over the commands read ($1 read, $2 name main, in $(grep -c . "$scratch/named-files") files)"
else
    fail "  over the commands read" "$1 read and $2 name --test main, and $tt_one crates have one target: too few to have read the pages"
fi
for named_must in .github/workflows/ci.yml .headwater/probe.yml DEVELOPING.md engine/README.md \
    engine/crates/cli/fixtures/printed/manifest; do
    grep -qxF "$named_must" "$scratch/named-files" ||
        fail "  and the files read hold $named_must" "the enumeration did not find it, so its commands went unread"
done

# 7d. A test target behind a feature is compiled by a CI step and run by an
#     oracle command that both pass the feature, and a held test file is such
#     a target and no module of `main`. The counts are asserted, so a judge
#     that read no manifest fails: nine gated targets and nine held test
#     files, which are `probe_oracle_future_date` of `check` and the eight
#     `probe_oracle_r2_*` and `probe_oracle_r3_*` of `cli`. The third count is
#     the oracle commands that reach one of them through a script: each of
#     the eight of `cli` runs `tools/probe/oracles/test-passes.sh`, and the
#     judge reads the cargo line of that script for the feature.
gated_target_judge "$root/engine/crates" "$root/.headwater/probe.yml" "$root/.github/workflows/ci.yml" "$root" >"$scratch/gated"
bad=$(sed '$d' "$scratch/gated")
same "a test target behind a feature is linted by a CI step and run by its oracle with the feature" "" "$bad"
same "  over the gated targets, the held test files and the commands that run a script, of the one-target crates" "9 9 8" "$(tail -1 "$scratch/gated")"

echo "the judges, provoked on purpose"

# 8a. The check layer (docs/spec/check-layer.md) refuses a check that ships with no failing fixture, and the reason
#     carries to a suite: a judge nobody has seen refuse anything is a judge
#     nobody has seen work. Every judge above returns the empty string on this
#     tree, and the empty string is also what a broken judge returns.
mkdir -p "$scratch/wf"
sed 's/^\( *run: cargo test\) --locked \(--workspace --exclude headwater-resolve\)$/\1 \2/' \
    "$root/.github/workflows/ci.yml" >"$scratch/wf/ci.yml"
if cmp -s "$root/.github/workflows/ci.yml" "$scratch/wf/ci.yml"; then
    fail "the workflow judge names a step whose flag was removed" \
        "the planted edit changed nothing, so the case below measured nothing"
else
    bad=$(offenders "$scratch/wf/ci.yml" workflow '')
    same "the workflow judge names a step whose flag was removed" \
        "cargo test --workspace --exclude headwater-resolve" "$bad"
fi

# 8b. The three shapes the first cut of this suite could not see. Each hides
#     `cargo` behind something on the same `run:` line — a directory change, an
#     environment assignment, a nested shell — and each was reported as nothing
#     at all rather than as an offender. A regular expression anchored at the
#     start of the line cannot tell those apart from their absence, which is
#     why the workflow half parses `run:` values instead.
{
    cat "$root/.github/workflows/ci.yml"
    printf '      - name: A step that changes directory first\n'
    printf '        run: cd engine && cargo tree --workspace\n'
    printf '      - name: A step with an environment assignment first\n'
    printf '        run: RUSTFLAGS=-Awarnings cargo doc --no-deps\n'
    printf '      - name: A step inside a nested shell\n'
    printf '        run: bash -c "cargo test"\n'
    printf '      - name: A step whose command is a block scalar\n'
    printf '        run: |\n'
    printf '          cd engine\n'
    printf '          cargo clippy --all-targets\n'
} >"$scratch/wf/shapes.yml"
bad=$(offenders "$scratch/wf/shapes.yml" workflow '' | sort | tr '\n' '|')
same "the workflow judge sees a cargo run behind a \`cd\`, an assignment, a nested shell and a block scalar" \
    "cargo clippy --all-targets|cargo doc --no-deps|cargo test|cargo tree --workspace|" \
    "$bad"

# 9. And the same for the container line, where two invocations share one line
#    and only the second one is the subject.
mkdir -p "$scratch/rd"
sed -E 's/^(.*rust:1\.[0-9]*(-slim)? cargo test) --locked$/\1/' \
    "$root/engine/README.md" >"$scratch/rd/README.md"
bad=$(offenders "$scratch/rd/README.md" lines 'rust:1[.][0-9]+')
same "the container judge names the test command whose flag was removed" \
    "cargo test" "$bad"

# 10. The license judge, over a crate that forgot the member line. This is the
#     one direction the compiler does not cover, so it is the one case here
#     with nothing else behind it.
mkdir -p "$scratch/crates/remembered" "$scratch/crates/forgot"
printf '[package]\nname = "a"\nlicense.workspace = true\n' \
    >"$scratch/crates/remembered/Cargo.toml"
printf '[package]\nname = "b"\n' >"$scratch/crates/forgot/Cargo.toml"
named=""
for dir in "$scratch"/crates/*/; do
    grep -q '^license\.workspace = true$' "$dir/Cargo.toml" || named="$named $(basename "$dir")"
done
same "the license judge names a crate that forgot to inherit" " forgot" "$named"

# 10b. And the SPDX judge, over one file that carries the header and one that
#      does not, because `head -1 | grep -q` is exactly the shape that passes
#      everything when the pattern is wrong.
mkdir -p "$scratch/src"
printf '// SPDX-License-Identifier: Apache-2.0\nfn a() {}\n' >"$scratch/src/has.rs"
printf 'fn b() {}\n' >"$scratch/src/lacks.rs"
named=""
for file in "$scratch"/src/*.rs; do
    head -1 "$file" | grep -q '^// SPDX-License-Identifier: Apache-2.0$' ||
        named="$named $(basename "$file")"
done
same "the SPDX judge names a source file with no header" " lacks.rs" "$named"

# 11. The install judge, over a scratch repository holding one flagged copy, one
#     unflagged one, a line carrying BOTH, and a flagged copy with `-j2` in the
#     middle. The line carrying both is the case a line filter gets wrong at
#     exit 0, and this repository's own no-hard-wrapping rule makes that line
#     shape ordinary rather than contrived. The `-j2` copy is the false
#     positive an adjacency test produces, and this run's own build guidance
#     puts `-j2` on every cargo invocation.
#
#     It reads through git, so the planted copies have to be committed to be
#     seen at all — the same reason the defect this suite first caught was
#     invisible to the local run that preceded it.
repo="$scratch/copies"
mkdir -p "$repo"
git -C "$repo" init -q
git -C "$repo" symbolic-ref HEAD refs/heads/main
printf 'build it: %s --locked\n' "$install_cmd" >"$repo/good.md"
printf 'build it: %s\n' "$install_cmd" >"$repo/bad.md"
printf 'Write `%s --locked`, never `%s`, because the flag is the point.\n' \
    "$install_cmd" "$install_cmd" >"$repo/both.md"
printf 'build it: %s -j2 --locked\n' "$install_cmd" >"$repo/jobs.md"
git -C "$repo" add -A >/dev/null 2>&1
git -C "$repo" -c user.name=fixture -c user.email=fixture@example.invalid \
    -c commit.gpgsign=false commit -q -m "one of each" >/dev/null 2>&1
bad=$(install_judge "$repo" | sed '$d' | sed 's/  */ /g' | sort | tr '\n' '|')
same "the install judge names the unflagged copy and not the flagged one" \
    "bad.md:1: $install_cmd|both.md:1: $install_cmd|" \
    "$bad"
set -- $(install_judge "$repo" | tail -1)
same "  and counts occurrences, so two on one line are two" 5 "$1"
same "  and reads \`-j2\` between the manifest and the flag as flagged" 3 "$2"

# 12. The test-target judge, over a scratch tree with one crate for each answer.
#     `forgot` is the defect that no cargo run reports: a file that `main.rs`
#     does not name, beside a comment that does. `rootless` says
#     `autotests = false` and declares no target, so nothing in it is compiled.
#     `whole` holds a recording and a module directory, which are not targets.
#     `own` gives one file a `[[test]]` of its own. `stale` and `idle` are on
#     the list and need no allowance. `unrun` declares its one target with
#     `test = false`, so cargo runs none of it. `gated` puts `#[cfg(any())]`
#     above one `mod` line, so that file is never compiled. `tight` writes
#     `autotests=false` with no spaces, and is sound. `hosted` puts
#     `#[cfg(windows)]` above its one `mod` line, so this host never compiles
#     that file. `stacked` puts `#[rustfmt::skip]` between `#[cfg(windows)]`
#     and `mod a;`, and a comment and an empty line between it and `mod b;`,
#     so neither file is compiled here. Its `mod c;` has `#[rustfmt::skip]`
#     alone and its `mod d;` follows `mod c;`, so both are sound: an attribute
#     is no condition, and a condition ends at the item it is on. `twice`
#     gives `solo.rs` a `[[test]]` of its own, as `own` does, and its root
#     also says `mod solo;`, so the file is compiled as two targets. `first`
#     is `twice` with the `solo` table before `main`, `pubbed` says
#     `pub(crate) mod solo;`, and `pathed` says `#[path = "solo.rs"]` above
#     `mod hidden;`: each is the same defect in another spelling. `pathcfg`
#     puts `#[cfg(windows)]` between `#[path = "b.rs"]` and `mod b;`, so this
#     host never compiles `b.rs`, and its `mod c;` on the next line is no
#     module of that `#[path]`.
tt="$scratch/tt"
tt_manifest() {
    mkdir -p "$tt/$1/tests"
    {
        printf '[package]\nname = "%s"\n' "$1"
        [ "$2" = one ] && printf 'autotests = false\n'
        shift 2
        for tt_path in "$@"; do
            printf '\n[[test]]\nname = "%s"\npath = "tests/%s.rs"\n' "$tt_path" "$tt_path"
        done
        printf '\n[dependencies]\npath = "tests/decoy.rs"\n'
    } >"$tt/$1/Cargo.toml"
}
tt_manifest whole one main
printf 'mod a;\nmod b;\n' >"$tt/whole/tests/main.rs"
: >"$tt/whole/tests/a.rs"; : >"$tt/whole/tests/b.rs"; : >"$tt/whole/tests/fixture.json"
mkdir -p "$tt/whole/tests/chain"; : >"$tt/whole/tests/chain/mod.rs"
tt_manifest forgot one main
printf 'mod a;\n// mod extra;\n' >"$tt/forgot/tests/main.rs"
: >"$tt/forgot/tests/a.rs"; : >"$tt/forgot/tests/extra.rs"; : >"$tt/forgot/tests/decoy.rs"
tt_manifest own one main solo
printf 'mod a;\n' >"$tt/own/tests/main.rs"
: >"$tt/own/tests/a.rs"; : >"$tt/own/tests/solo.rs"
tt_manifest rootless one
printf 'mod a;\n' >"$tt/rootless/tests/main.rs"
: >"$tt/rootless/tests/a.rs"
tt_manifest spread each
: >"$tt/spread/tests/a.rs"; : >"$tt/spread/tests/b.rs"
tt_manifest single each
: >"$tt/single/tests/a.rs"
tt_manifest excused each
: >"$tt/excused/tests/a.rs"; : >"$tt/excused/tests/b.rs"
tt_manifest stale one main
printf 'mod a;\n' >"$tt/stale/tests/main.rs"
: >"$tt/stale/tests/a.rs"
tt_manifest idle each
: >"$tt/idle/tests/a.rs"
tt_manifest unrun one main
awk '{print} /^path = "tests\/main.rs"$/ {print "test = false"}' "$tt/unrun/Cargo.toml" >"$tt/unrun/Cargo.toml.table"
mv "$tt/unrun/Cargo.toml.table" "$tt/unrun/Cargo.toml"
printf 'mod a;\n' >"$tt/unrun/tests/main.rs"
: >"$tt/unrun/tests/a.rs"
tt_manifest gated one main
printf 'mod a;\n#[cfg(any())]\nmod b;\n' >"$tt/gated/tests/main.rs"
: >"$tt/gated/tests/a.rs"; : >"$tt/gated/tests/b.rs"
tt_manifest tight one main
sed 's/^autotests = false$/autotests=false/' "$tt/tight/Cargo.toml" >"$tt/tight/Cargo.toml.tight"
mv "$tt/tight/Cargo.toml.tight" "$tt/tight/Cargo.toml"
printf 'mod a;\n' >"$tt/tight/tests/main.rs"
: >"$tt/tight/tests/a.rs"
tt_manifest hosted one main
printf '#[cfg(windows)]\nmod a;\n' >"$tt/hosted/tests/main.rs"
: >"$tt/hosted/tests/a.rs"
tt_manifest stacked one main
printf '#[cfg(windows)]\n#[rustfmt::skip]\nmod a;\n#[cfg(windows)]\n// why\n\nmod b;\n#[rustfmt::skip]\nmod c;\nmod d;\n' >"$tt/stacked/tests/main.rs"
: >"$tt/stacked/tests/a.rs"; : >"$tt/stacked/tests/b.rs"; : >"$tt/stacked/tests/c.rs"; : >"$tt/stacked/tests/d.rs"
tt_manifest twice one main solo
printf 'mod a;\nmod solo;\n' >"$tt/twice/tests/main.rs"
: >"$tt/twice/tests/a.rs"; : >"$tt/twice/tests/solo.rs"
tt_manifest first one solo main
printf 'mod a;\nmod solo;\n' >"$tt/first/tests/main.rs"
: >"$tt/first/tests/a.rs"; : >"$tt/first/tests/solo.rs"
tt_manifest pubbed one main solo
printf 'mod a;\npub(crate) mod solo;\n' >"$tt/pubbed/tests/main.rs"
: >"$tt/pubbed/tests/a.rs"; : >"$tt/pubbed/tests/solo.rs"
tt_manifest pathed one main solo
printf 'mod a;\n#[path = "solo.rs"]\nmod hidden;\n' >"$tt/pathed/tests/main.rs"
: >"$tt/pathed/tests/a.rs"; : >"$tt/pathed/tests/solo.rs"
tt_manifest pathcfg one main
printf 'mod a;\n#[path = "b.rs"]\n#[cfg(windows)]\nmod b;\nmod c;\n' >"$tt/pathcfg/tests/main.rs"
: >"$tt/pathcfg/tests/a.rs"; : >"$tt/pathcfg/tests/b.rs"; : >"$tt/pathcfg/tests/c.rs"
printf 'excused|a reason\nstale|a reason\nidle|a reason\n' >"$scratch/tt-allowed"
bad=$(test_target_judge "$tt" "$scratch/tt-allowed" | sed '$d' | sed 's/: .*//' | sort | tr '\n' '|')
same "the test-target judge names the file no target compiles, the spread crate and the stale allowance" \
    "first/tests/solo.rs|forgot/tests/decoy.rs|forgot/tests/extra.rs|gated/tests/b.rs|hosted/tests/a.rs|idle|pathcfg/tests/b.rs|pathed/tests/solo.rs|pubbed/tests/solo.rs|rootless/tests/a.rs|rootless/tests/main.rs|spread|stacked/tests/a.rs|stacked/tests/b.rs|stale|twice/tests/solo.rs|unrun/tests/a.rs|unrun/tests/main.rs|" \
    "$bad"
set -- $(test_target_judge "$tt" "$scratch/tt-allowed" | tail -1)
same "  and counts the crates it read, those with one target, and their files" "19 15 44" "$1 $2 $3"

# 12b. The command judge, over the same scratch tree. `whole` has one target
#      and `spread` has one for each file, so `--test a` is wrong of the first
#      and right of the second, and `absent` is no crate. `tight` has one
#      target and says so with no spaces. `own` declares `main` and `solo`,
#      so `--test solo` is right of it and `--test a` is wrong, and `solo` is
#      wrong of `whole`, which does not declare it. A command is read with
#      `--test=a`, with flags between the crate and `--test`, and with a flag
#      whose value holds a hyphen.
{
    printf '    cargo test -p headwater-whole --test main a::\n'
    printf '    cargo test -p headwater-whole --test a\n'
    printf '    cargo test -p headwater-spread --test a\n'
    printf '    cargo test -p headwater-absent --test main\n'
    printf '    cargo test -p headwater-whole\n'
    printf '    cargo test -p headwater-tight --test a\n'
    printf '    cargo test -p headwater-whole --test=a\n'
    printf '    cargo test -p headwater-whole --locked --test a\n'
    printf '    cargo test -p headwater-whole --manifest-path engine/Cargo.toml --locked --test main\n'
    printf '    cargo test -p headwater-own --test solo\n'
    printf '    cargo test -p headwater-own --test a\n'
    printf '    cargo test -p headwater-whole --test solo\n'
    printf '    cargo test -p headwater-own --features probe-oracle --test a\n'
    printf '    cargo test -p headwater-own --features probe-oracle --test solo\n'
} >"$scratch/commands.md"
named_target_judge "$tt" "$scratch/commands.md" /dev/null >"$scratch/named-tt"
bad=$(sed '$d' "$scratch/named-tt" | sed -e 's/^[^:]*://' -e 's/: names \(the crate \)\{0,1\}/ /' -e 's/[ ,].*//' | tr '\n' '|')
same "the command judge names the target that a one-target crate does not declare and the crate with no directory" \
    "2|4|6|7|8|11|12|13|" "$bad"
same "  and counts the commands it read and those that name main" "13 3" "$(tail -1 "$scratch/named-tt")"
same "  and its line states the targets the crate declares" \
    "$scratch/commands.md:11: names --test a of own, which declares the targets: main solo" \
    "$(grep ':11: ' "$scratch/named-tt")"

# 12c. The gated-target judge, over a scratch tree of its own with one crate
#      for each answer. `sound` gates its held file and a step and a command
#      pass the feature. `globbed` is sound too: its step names the target
#      with a glob, as cargo allows. `modded` gates its held file and its
#      root still says `mod oracle;`, which no sealed workspace compiles.
#      `ungated` gives its held file a `[[test]]` with no feature, so a
#      sealed workspace has a target with no file. `unlinted` has a step that
#      names the target with no feature, a step that passes the feature
#      and names `main`, and a comment that names it with the feature, so
#      nothing compiles it. A command that names `main` of `sound` needs no
#      feature, and the judge says nothing of it. `bare` has an oracle command with no
#      feature. `other` passes a different feature in both places. `free`
#      says no `autotests = false`, so cargo finds its held file itself and
#      the judge does not read it. `pubmod` names its held file with
#      `pub mod oracle;` and `pathed` with `#[path = "oracle.rs"]` above
#      `mod hidden;`, and both are a root that names the file. `echoed` has
#      a step that prints the right command and runs nothing. `skipped` has
#      the right command in a step that says `if: false`, and `exprskipped`
#      in one that says `if: ${{ false }}`. `aftersound` is sound and its step
#      follows the skipped one, so a step that runs nothing ends at the next
#      step. `pubcrate` names its held file with `pub(crate) mod oracle;`.
#
#      Four oracle commands reach cargo through a script. `scripted-run`
#      names its crate and its target in a file of arguments, after a comment
#      and an option, and `tools/passes.sh` passes the feature on its cargo
#      line and not in the comment above it, so it is sound.
#      `scriptbare-run` runs `tools/bare.sh`, whose cargo line passes none.
#      `inline-run` names the gated target of `scripted` in the command
#      itself and runs `tools/bare.sh`. `sound-main` names `main` of `sound`
#      through the same script, and `main` needs no feature. `lost-run` names
#      a file of arguments that is not there.
gt="$scratch/gt"
gt_crate() {
    mkdir -p "$gt/crates/$1/tests"
    {
        printf '[package]\nname = "headwater-%s"\n' "$1"
        [ "$2" = free ] || printf 'autotests = false\n'
        printf '\n[features]\nprobe-oracle = []\n'
        [ "$2" = free ] || printf '\n[[test]]\nname = "main"\npath = "tests/main.rs"\n'
        case "$2" in
            gated) printf '\n[[test]]\nname = "oracle"\npath = "tests/oracle.rs"\nrequired-features = ["probe-oracle"]\n' ;;
            plain) printf '\n[[test]]\nname = "oracle"\npath = "tests/oracle.rs"\n' ;;
        esac
        printf '\n[dependencies]\n'
    } >"$gt/crates/$1/Cargo.toml"
    printf 'mod a;\n%s' "$3" >"$gt/crates/$1/tests/main.rs"
    : >"$gt/crates/$1/tests/a.rs"; : >"$gt/crates/$1/tests/oracle.rs"
    printf '  %s:\n    command: cargo test -p headwater-%s %s -- --ignored\n    holds: [tools/held.sh, engine/crates/%s/tests/oracle.rs]\n' \
        "$1" "$1" "$4" "$1" >>"$gt/probe.yml"
    printf '      - name: %s\n        run: cargo clippy --locked -p headwater-%s %s -- -D warnings\n' \
        "$1" "$1" "$5" >>"$gt/ci.yml"
}
mkdir -p "$gt"
printf 'oracles:\n' >"$gt/probe.yml"
printf 'jobs:\n  lint:\n    steps:\n' >"$gt/ci.yml"
gt_crate sound gated '' '--features probe-oracle --test oracle' '--features probe-oracle --test oracle'
gt_crate globbed gated '' '--test oracle --features probe-oracle' "--features probe-oracle --test 'orac*'"
gt_crate modded gated 'mod oracle;\n' '--features probe-oracle --test oracle' '--features probe-oracle --test oracle'
gt_crate ungated plain '' '--test oracle' '--test oracle'
gt_crate unlinted gated '' '--features probe-oracle --test oracle' '--test oracle'
printf '        # run: cargo clippy --locked -p headwater-unlinted --features probe-oracle --test oracle\n' >>"$gt/ci.yml"
gt_crate bare gated '' '--test oracle' '--features probe-oracle --test oracle'
gt_crate other gated '' '--features phase-times --test oracle' '--features phase-times --test oracle'
gt_crate free free '' '--test oracle' '--test oracle'
printf '      - name: another target\n        run: cargo clippy --locked -p headwater-unlinted --features probe-oracle --test main -- -D warnings\n' >>"$gt/ci.yml"
printf '  another:\n    command: cargo test -p headwater-sound --test main\n' >>"$gt/probe.yml"
gt_crate pubmod gated 'pub mod oracle;\n' '--features probe-oracle --test oracle' '--features probe-oracle --test oracle'
gt_crate pathed gated '#[path = "oracle.rs"]\nmod hidden;\n' '--features probe-oracle --test oracle' '--features probe-oracle --test oracle'
gt_crate echoed gated '' '--features probe-oracle --test oracle' '--test oracle'
printf '      - name: echoed, printed\n        run: echo cargo clippy --locked -p headwater-echoed --features probe-oracle --test oracle\n' >>"$gt/ci.yml"
gt_crate skipped gated '' '--features probe-oracle --test oracle' '--test oracle'
printf '      - name: skipped, never run\n        if: false\n        run: cargo clippy --locked -p headwater-skipped --features probe-oracle --test oracle\n' >>"$gt/ci.yml"
gt_crate aftersound gated '' '--features probe-oracle --test oracle' '--features probe-oracle --test oracle'
gt_crate exprskipped gated '' '--features probe-oracle --test oracle' '--test oracle'
printf '      - name: skipped by an expression\n        if: ${{ false }}\n        run: cargo clippy --locked -p headwater-exprskipped --features probe-oracle --test oracle\n' >>"$gt/ci.yml"
gt_crate pubcrate gated 'pub(crate) mod oracle;\n' '--features probe-oracle --test oracle' '--features probe-oracle --test oracle'
gt_crate scripted gated '' '--test main' '--features probe-oracle --test oracle'
gt_crate scriptbare gated '' '--test main' '--features probe-oracle --test oracle'
mkdir -p "$gt/tools/args"
printf '# $cargo test -p "$crate" --test "$target"\n$cargo test --profile dev-release -p "$crate" --features probe-oracle --test "$target" -- $filter\n' >"$gt/tools/passes.sh"
printf '$cargo test --profile dev-release -p "$crate" --test "$target" -- $filter\n' >"$gt/tools/bare.sh"
printf '# The arguments, one to a line.\n--ignored\nheadwater-scripted\noracle\n--\ndocs/a.md\n' >"$gt/tools/args/scripted"
printf -- '--ignored\nheadwater-scriptbare\noracle\n' >"$gt/tools/args/scriptbare"
{
    printf '  scripted-run:\n    command: sh tools/passes.sh --check-clean --args tools/args/scripted\n'
    printf '  scriptbare-run:\n    command: sh tools/bare.sh --args tools/args/scriptbare\n'
    printf '  inline-run:\n    command: sh tools/bare.sh --ignored headwater-scripted oracle\n'
    printf '  sound-main:\n    command: sh tools/bare.sh headwater-sound main\n'
    printf '  lost-run:\n    command: sh tools/passes.sh --args tools/args/lost\n'
} >>"$gt/probe.yml"
bad=$(gated_target_judge "$gt/crates" "$gt/probe.yml" "$gt/ci.yml" "$gt" | sed '$d' |
    sed -e 's/: an oracle holds it and no \[\[test\]\].*/ ungated/' -e 's/: an oracle holds it and .* names it with a `mod` line.*/ modded/' \
        -e 's/: no step .*/ no-step/' -e 's/: an oracle command .*/ no-feature/' \
        -e 's/: runs --test oracle of \([a-z]*\) through \([a-z/.]*\), whose cargo line passes no --features probe-oracle.*/ \1 \2 no-feature-in-script/' \
        -e 's/: its command names the file of arguments .*/ no-arguments/' | sort | tr '\n' '|')
same "the gated-target judge names the held file in a root, the one with no feature, the target no step runs a lint of and the bare command" \
    "bare no-feature|echoed no-step|exprskipped no-step|inline-run scripted tools/bare.sh no-feature-in-script|lost-run no-arguments|modded/tests/oracle.rs modded|other no-feature|other no-step|pathed/tests/oracle.rs modded|pubcrate/tests/oracle.rs modded|pubmod/tests/oracle.rs modded|scriptbare-run scriptbare tools/bare.sh no-feature-in-script|skipped no-step|ungated/tests/oracle.rs ungated|unlinted no-step|" \
    "$bad"
same "  and counts the gated targets, the held test files and the commands that run a script" "15 16 3" \
    "$(gated_target_judge "$gt/crates" "$gt/probe.yml" "$gt/ci.yml" "$gt" | tail -1)"
rm "$gt/tools/bare.sh"
same "  and a script that is not there is a line, as one with no cargo line is" \
    "inline-run|scriptbare-run|" \
    "$(gated_target_judge "$gt/crates" "$gt/probe.yml" "$gt/ci.yml" "$gt" | grep 'which has no cargo line that names a test target' | sed 's/: .*//' | sort | tr '\n' '|')"

echo
echo "$passed passed, $failed failed"
[ "$failed" -eq 0 ]
