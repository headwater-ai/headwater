#!/bin/sh
# What holds the build-order agents, the command that dispatches them, and the
# doctrine both carry.
#
# `.claude/commands/next-run.md` names four agent definitions by
# `subagent_type`, each definition names the skills it invokes, and every one of
# those files cites rulings by identifier. None of that is read by any rule of
# the engine, and a name that stops resolving fails silently: a harness handed
# an unknown `subagent_type` falls back to a general agent with none of the
# definition's instructions, and a skill name nobody matches never loads. This
# suite is what reports the drift.
#
# Nineteen cases, and this list is the one place that names them all:
#
#     1   every agent a command or an agent dispatches is a definition
#     2   every skill an agent invokes is a skill on this tree
#     3   every ruling cited under .claude/ exists and is not superseded
#     4   front matter is what a harness reads, and two agents cannot write
#     5   the verification bar's headings are stated once
#     6   the byte ceilings of CLAUDE.md, next-run.md, next-experiment.md, the
#         doctrine and the run policy
#     7   the doctrine in the command is the doctrine file, byte for byte
#     8   the two commands name the same agents
#     9   every cargo build or test an agent runs goes through tools/hw-cargo
#     10  the commands start the loop script, no definition runs a step of it or
#         names a permission mode, the run policy says who rules each verdict,
#         and the two decisions behind the loop trace to the evaluation
#     11  the rule against filing an issue covers the parent, by its marker
#     12  the Record ruling checks the intake line against the tree
#     13  each throughput rule of 2026-10-01 has one owner
#     14  every file under .claude is shipped or named as internal
#     15  the first session hands the run to supervise.sh
#     16  a one-line lesson is ruled Apply and applied at the end of the run
#     17  a paid experiment never enters the build-order loop
#     18  the applied lessons of run 20261122-0114 keep their operative words
#     19  each rule of the run policy has one home, and each home its loaders
#
# The ceilings are the reason two of them exist. The parent's
# context is the unit of cost ([HW-PD-0003]), so the command and the doctrine
# carry a byte ceiling declared here, once, and CLAUDE.md carries one because
# every agent pays for it on every dispatch ([HW-PD-0001]).
#
# Run it from anywhere:
#     sh .claude/agents/fixtures.sh
#
# It needs no engine. It reads the tree and the committed graph export, and it
# writes only under a temporary directory for the refusal arms.

set -u

root=$(cd "$(dirname "$0")/../.." && pwd)
agents="$root/.claude/agents"
commands="$root/.claude/commands"
skills="$root/.claude/skills"

# The five ceilings, in bytes. Declared here and nowhere else.
claude_md_ceiling=9216
next_run_ceiling=8192
next_experiment_ceiling=6144
doctrine_ceiling=2600
run_policy_ceiling=14336

passed=0
failed=0

pass() {
    printf 'ok   %s\n' "$1"
    passed=$((passed + 1))
}

fail() {
    printf 'FAIL %s\n  %s\n' "$1" "$2"
    failed=$((failed + 1))
}

# The one recursive delete of this suite. It takes the directory that the
# `mktemp -d` here made, and it checks the path first (HW-OBL-0293 item 10):
# not empty, a directory and not a link, directly under the directory that
# `mktemp` was given, and with the prefix of this suite.
scratch_parent=${TMPDIR:-/tmp}
scratch_parent=${scratch_parent%/}
scratch=$(mktemp -d "$scratch_parent/hw-agents-fixtures.XXXXXX") || exit 1
drop_scratch() {
    [ -n "$scratch" ] && [ -d "$scratch" ] && [ ! -L "$scratch" ] || { echo "not deleted, because it is not a directory: $scratch" >&2; return 1; }
    case ${scratch#"$scratch_parent"/} in
        */*) echo "not deleted, because it is not directly under $scratch_parent: $scratch" >&2; return 1 ;;
        hw-agents-fixtures.??????) ;;
        *) echo "not deleted, because this suite did not make it: $scratch" >&2; return 1 ;;
    esac
    rm -rf -- "$scratch"
}
trap drop_scratch EXIT HUP INT TERM

# Every backticked span of a file, one per line, with the backticks removed.
spans() {
    grep -oE '`[^`]+`' "$1" 2>/dev/null | tr -d '`'
}

# The agent names a command file dispatches: every span that is shaped like an
# agent name. `hw-` is the build-order prefix and the two `headwater-` agents
# are the ones this repository already had.
agent_names_in() {
    spans "$1" | grep -E '^(hw-[a-z]+|headwater-(maintainer|product-owner))$' | sort -u
}

# --- 1. every agent a command or an agent dispatches is a definition ----------

printf '# every agent a command or an agent dispatches is a definition on this tree\n'
check_dispatches() {
    file=$1
    missing=''
    for name in $(agent_names_in "$file"); do
        [ -f "$agents/$name.md" ] || missing="$missing $name"
    done
    printf '%s' "$missing"
}
for file in "$commands"/*.md "$agents"/*.md; do
    named=$(agent_names_in "$file" | wc -l | tr -d ' ')
    [ "$named" -gt 0 ] || continue
    missing=$(check_dispatches "$file")
    if [ -z "$missing" ]; then
        pass "$(basename "$file") dispatches $named agents, and every one is defined"
    else
        fail "$(basename "$file") dispatches only defined agents" "not defined:$missing"
    fi
done
# The refusal arm: a mistyped name reddens.
printf 'Dispatch `hw-adjudicate` and then `hw-adjudciate`.\n' > "$scratch/typo.md"
missing=$(check_dispatches "$scratch/typo.md")
if [ "$missing" = " hw-adjudciate" ]; then
    pass 'and a mistyped agent name is reported'
else
    fail 'a mistyped agent name is reported' "reported: \`$missing\`"
fi
# The build stage dispatches the maintainer before it opens a pull request, so
# the agent that names stale documents runs on every build and not only when a
# person asks (#954). A dropped or renamed line fails here, not in silence.
dispatches_agent() {
    agent_names_in "$1" | grep -qx "$2"
}
if dispatches_agent "$agents/hw-build.md" headwater-maintainer; then
    pass 'hw-build.md dispatches headwater-maintainer'
else
    fail 'hw-build.md dispatches headwater-maintainer' 'no `headwater-maintainer` span in .claude/agents/hw-build.md'
fi
# Its refusal arm: the same file with the name removed is reported.
sed 's/`headwater-maintainer`/the maintainer/g' "$agents/hw-build.md" > "$scratch/hw-build.md"
if dispatches_agent "$scratch/hw-build.md" headwater-maintainer; then
    fail 'a build stage without the maintainer dispatch is reported' 'the scratch copy still names it'
else
    pass 'and a build stage without the maintainer dispatch is reported'
fi
# A builder that the harness gave no Agent tool cannot dispatch the maintainer,
# so it says so in its block (#1998). A builder of the loop script is a process
# of its own and has the tool, so the line is for a person or a harness that
# runs the definition in another way.
if grep -qF 'UPKEEP: not run, no Agent tool' "$agents/hw-build.md"; then
    pass 'hw-build.md states the no-Agent upkeep line'
else
    fail 'hw-build.md states the no-Agent upkeep line' 'no `UPKEEP: not run, no Agent tool` in .claude/agents/hw-build.md'
fi
sed 's/UPKEEP: not run, no Agent tool/UPKEEP: skipped/g' "$agents/hw-build.md" > "$scratch/hw-build-upkeep.md"
if grep -qF 'UPKEEP: not run, no Agent tool' "$scratch/hw-build-upkeep.md"; then
    fail 'a build stage without the no-Agent upkeep line is reported' 'the scratch copy still states it'
else
    pass 'and a build stage without the no-Agent upkeep line is reported'
fi
# The operative words of each part of the rule, one row each: where the line
# goes, the count it explains, when the pass runs, and what the builder does
# with the parts. A row that its file loses is reported, so a mutant that drops
# a part still reddens. `x` matches the whole line, which holds the line in the
# report block; `F` matches inside one.
upkeep_rows='agents/hw-build.md@x@    UPKEEP: ran | not run, no Agent tool
agents/hw-build.md@F@write `UPKEEP: not run, no Agent tool` in your block, and write the same line as the whole of `<scratch>/upkeep.md`.
agents/hw-build.md@F@Name `<scratch>/upkeep.md` too, and tell it to write its report there by shell redirect, under `### Touched`, `### Stale`, `### Owed` and `### Unmeasured`, and to answer with the path alone.
agents/hw-build.md@F@search inline, and the count of dispatches is 0 for that reason
agents/hw-build.md@F@No later message brings that report, so the line stands.
agents/hw-build.md@F@**Dispatch `headwater-maintainer` over your branch, before your first turn ends.** Run it after your last commit'
upkeep_lost() {
    printf '%s\n' "$upkeep_rows" | while IFS='@' read -r path mode phrase; do
        grep -q"$mode"F -- "$phrase" "$1/$path" || printf '%s: %s\n' "$path" "$phrase"
    done
}
lost=$(upkeep_lost "$root/.claude")
if [ -z "$lost" ]; then
    pass "each of the $(printf '%s\n' "$upkeep_rows" | wc -l | tr -d ' ') parts of the no-Agent upkeep rule is stated"
else
    fail 'each part of the no-Agent upkeep rule is stated' "lost: $lost"
fi
# Its refusal arm: a builder that waits for a report nobody sends is reported.
mkdir -p "$scratch/upkeep/agents"
sed 's/No later message brings that report, so the line stands\./Wait for the message that brings that report./' "$agents/hw-build.md" > "$scratch/upkeep/agents/hw-build.md"
lost=$(upkeep_lost "$scratch/upkeep")
if [ "$lost" = 'agents/hw-build.md: No later message brings that report, so the line stands.' ]; then
    pass 'and a builder that waits for the report of the maintainer is reported'
else
    fail 'a builder that waits for the report of the maintainer is reported' "reported: \`$lost\`"
fi

# --- 2. every skill an agent invokes is a skill on this tree ------------------

printf '\n# every skill an agent invokes is a skill on this tree\n'
for file in "$agents"/hw-*.md; do
    missing=''
    counted=0
    for name in $(grep -i 'invoke' "$file" | grep -oE '`[a-z][a-z-]*`' | tr -d '`' | sort -u); do
        counted=$((counted + 1))
        [ -f "$skills/$name/SKILL.md" ] || missing="$missing $name"
    done
    if [ "$counted" -eq 0 ]; then
        fail "$(basename "$file") invokes at least one skill" 'no invoke line names a skill'
    elif [ -z "$missing" ]; then
        pass "$(basename "$file") invokes $counted skills, and every one exists"
    else
        fail "$(basename "$file") invokes only skills that exist" "missing:$missing"
    fi
done

# --- 3. every ruling cited under .claude/ exists and is not superseded --------

printf '\n# every ruling cited under .claude/ is on the graph and not superseded\n'
# The graph export is computed and never committed (#1251), so this computes
# it from the newer of the two built engines, the way any reader of it does.
export_json="$scratch/export.json"
. "$root/tools/repo/resolve-engine.sh"
if ! engine=$(hw_resolve_engine_bin "$root"); then
    fail 'the built engine exports this repository' "$(hw_resolve_engine_missing_message "$root")"
elif ! "$engine" export --format json --root "$root" >"$export_json" 2>"$scratch/export.err"; then
    fail 'the built engine exports this repository' "$(tail -n 5 "$scratch/export.err")"
else
    missing=''
    superseded=''
    counted=0
    # Prose only. The shell suites under `.claude/` cite invented identifiers
    # on purpose, to prove a refusal, and those are not citations. The agent
    # rules under `.claude/rules/` are read too: each one copies the summary of
    # a governing document (#2198), and an agent loads it, so a summary that
    # cites a superseded record sends that agent to the old ruling.
    for id in $(grep -rhoE 'HW-(DR|PD|OBL)-[0-9]{4}|HW-EVAL-[a-z][a-z0-9-]*' "$root/.claude" --include='*.md' | sort -u); do
        counted=$((counted + 1))
        if ! grep -q "\"id\": \"$id\"" "$export_json"; then
            missing="$missing $id"
        elif grep -A4 "\"id\": \"$id\"," "$export_json" | grep -q '"status": "superseded"'; then
            superseded="$superseded $id"
        fi
    done
    if [ "$counted" -eq 0 ]; then
        fail 'the harness cites at least one ruling' 'no identifier found under .claude/'
    elif [ -n "$missing" ]; then
        fail 'every cited ruling is on the graph' "not on the graph:$missing"
    elif [ -n "$superseded" ]; then
        fail 'no cited ruling is superseded' "superseded:$superseded"
    else
        pass "$counted rulings cited, every one on the graph and none superseded"
    fi
fi

# --- 4. front matter is exactly what a harness reads, and two agents cannot write

# The agent that pauses past the five-minute prompt-cache lifetime many times
# in one issue also asks for the one-hour lifetime. In the 76 builder
# transcripts of 2026-12-25 to 2026-12-29, 39.2M of the 41.5M tokens that a
# builder wrote back after a pause followed a gap of 5 to 55 minutes, and
# those rewrites were $207 of $464. A one-hour write costs 1.6 times a
# five-minute one, so an agent that seldom pauses, such as hw-verify, pays
# more with it and does not ask.
printf '\n# each build-order agent declares exactly name, description, tools, model and effort, and one adds the one-hour cache\n'
for file in "$agents"/hw-*.md; do
    name=$(basename "$file" .md)
    keys=$(sed -n '2,/^---$/p' "$file" | sed '/^---$/d' | sed 's/:.*//' | sed 's/^ *//' | tr '\n' ' ' | sed 's/ $//')
    case $name in
        hw-build) want="name description tools model effort experimental cacheTtl" ;;
        *) want="name description tools model effort" ;;
    esac
    if [ "$keys" = "$want" ]; then
        pass "$name declares $want, in that order"
    else
        fail "$name declares exactly $want" "it declares: $keys"
    fi
    case $name in
        hw-build)
            ttl=$(sed -n '2,/^---$/p' "$file" | sed -n 's/^  cacheTtl: *//p')
            if [ "$ttl" = "1h" ]; then
                pass "$name asks for the one-hour prompt cache"
            else
                fail "$name asks for the one-hour prompt cache" "cacheTtl is \`$ttl\`"
            fi ;;
    esac
    declared=$(sed -n 's/^name: *//p' "$file" | head -1)
    [ "$declared" = "$name" ] || fail "$name is addressed by its file name" "front matter says \`$declared\`"
done
for name in hw-verify hw-integrate; do
    tools=$(sed -n 's/^tools: *//p' "$agents/$name.md" | head -1)
    flat=$(printf '%s' "$tools" | tr -d ' ')
    case ",$flat," in
        *,Edit,*|*,Write,*)
            fail "$name cannot edit or write" "tools: $tools" ;;
        *)
            pass "$name has neither Edit nor Write" ;;
    esac
done

# --- 5. the verification bar's headings are stated once ------------------------

printf '\n# every heading of the verification bar appears nowhere else under .claude/\n'
bar="$skills/hw-verification-bar/SKILL.md"
duplicated=''
counted=0
while IFS= read -r heading; do
    [ -n "$heading" ] || continue
    counted=$((counted + 1))
    hits=$(grep -rlxF --include='*.md' -- "$heading" "$root/.claude" | grep -v "hw-verification-bar/SKILL.md" || true)
    [ -z "$hits" ] || duplicated="$duplicated ${heading#\#\# }"
done <<EOF
$(grep '^## ' "$bar")
EOF
if [ "$counted" -lt 5 ]; then
    fail 'the verification bar carries its checks as headings' "only $counted headings"
elif [ -z "$duplicated" ]; then
    pass "$counted checks, each stated once"
else
    fail 'every check is stated once' "also stated elsewhere:$duplicated"
fi
# The refusal arm: a copy of one heading in another file is reported.
cp "$bar" "$scratch/bar.md"
grep '^## ' "$bar" | head -1 > "$scratch/other.md"
first=$(head -1 "$scratch/other.md")
if grep -rlxF -- "$first" "$scratch" | grep -q other.md; then
    pass 'and a heading copied into another file is found'
else
    fail 'a heading copied into another file is found' 'the copy was not found'
fi

# --- 6. the ceilings ---------------------------------------------------------

printf '\n# the five files the parent and every agent pay for hold their ceilings\n'
ceiling() {
    file=$1 limit=$2
    if [ ! -f "$root/$file" ]; then
        fail "$file holds its ceiling of $limit bytes" 'the file does not exist'
        return
    fi
    size=$(wc -c < "$root/$file" | tr -d ' ')
    if [ "$size" -le "$limit" ]; then
        pass "$file is $size bytes, under its ceiling of $limit"
    else
        fail "$file holds its ceiling of $limit bytes" "it is $size"
    fi
}
ceiling CLAUDE.md "$claude_md_ceiling"
ceiling .claude/commands/next-run.md "$next_run_ceiling"
ceiling .claude/commands/next-experiment.md "$next_experiment_ceiling"
ceiling .claude/run/doctrine.md "$doctrine_ceiling"
# Every stage loads this page, so it holds what two or more of them obey and it
# does not grow back to the 36,666 bytes it was (#2876). A rule of one stage
# goes in the home that case 19 names. The ceiling is the size of the split
# page and about 5%.
ceiling .claude/skills/hw-run-policy/SKILL.md "$run_policy_ceiling"
# A ceiling declared above and read by no `ceiling` call holds nothing.
unread=''
for name in $(sed -n 's/^\([a-z_]*_ceiling\)=[0-9][0-9]*$/\1/p' "$0"); do
    grep -qE "^ceiling [^ ]+ \"\\\$$name\"\$" "$0" || unread="$unread $name"
done
if [ -z "$unread" ]; then
    pass 'and every declared ceiling is read by a ceiling call'
else
    fail 'every declared ceiling is read by a ceiling call' "unread:$unread"
fi

# --- 7. the doctrine in the command is the doctrine file, byte for byte -------

printf '\n# the doctrine block in next-run.md is byte-identical to .claude/run/doctrine.md\n'
sed -n '/^<!-- doctrine -->$/,/^<!-- \/doctrine -->$/p' "$commands/next-run.md" | sed '1d;$d' > "$scratch/block.md"
if [ ! -s "$scratch/block.md" ]; then
    fail 'next-run.md carries a doctrine block between its markers' 'no block found'
elif cmp -s "$scratch/block.md" "$root/.claude/run/doctrine.md"; then
    pass 'the block and the file are the same bytes'
else
    fail 'the block and the file are the same bytes' "$(diff "$scratch/block.md" "$root/.claude/run/doctrine.md" | head -5)"
fi
# The refusal arm: one changed byte is reported.
sed 's/^1\. /1) /' "$root/.claude/run/doctrine.md" > "$scratch/doctrine-changed.md"
if cmp -s "$scratch/block.md" "$scratch/doctrine-changed.md"; then
    fail 'a changed byte in the doctrine is reported' 'cmp read two different files as the same'
else
    pass 'and a changed byte in the doctrine is reported'
fi

# --- 8. the two commands name the same agents --------------------------------

printf '\n# next.md and next-run.md name the same build-order agents\n'
run_set=$(agent_names_in "$commands/next-run.md" | grep '^hw-')
one_set=$(agent_names_in "$commands/next.md" | grep '^hw-')
if [ -z "$run_set" ]; then
    fail 'next-run.md names the build-order agents' 'it names none'
elif [ "$run_set" = "$one_set" ]; then
    pass "both commands name the same $(printf '%s\n' "$run_set" | wc -l | tr -d ' ') agents"
else
    fail 'both commands name the same agents' "next-run: $(printf '%s' "$run_set" | tr '\n' ' ') / next: $(printf '%s' "$one_set" | tr '\n' ' ')"
fi

# --- 9. every cargo build/test an agent definition runs goes through tools/hw-cargo

# Scoped to the agent definitions themselves, and not to a skill or a command:
# a skill such as headwater-engine is the general reference and teaches the
# bare invocation on purpose, before explaining which stage wraps it and why.
# An agent definition's own command block is what a dispatch actually runs.
printf '\n# no agent definition runs a bare cargo build or cargo test\n'
bare=''
for file in "$agents"/*.md; do
    [ -f "$file" ] || continue
    hits=$(grep -nE 'cargo (build|test)\b' "$file" | grep -v 'hw-cargo' || true)
    [ -z "$hits" ] || bare="$bare
$(basename "$file"): $(printf '%s' "$hits" | tr '\n' ';')"
done
if [ -z "$bare" ]; then
    pass 'every agent definition runs cargo build/test through tools/hw-cargo'
else
    fail 'every agent definition runs cargo build/test through tools/hw-cargo' "$bare"
fi
# The refusal arm: a bare cargo build in a fresh file is reported.
printf 'Run `cargo build --profile dev-release -p headwater-cli --manifest-path engine/Cargo.toml --locked`.\n' > "$scratch/bare-cargo.md"
hits=$(grep -nE 'cargo (build|test)\b' "$scratch/bare-cargo.md" | grep -v 'hw-cargo' || true)
if [ -n "$hits" ]; then
    pass 'and a bare cargo build in a fresh file is found'
else
    fail 'a bare cargo build in a fresh file is found' 'nothing was found'
fi

# --- 10. the parent starts the loop script, and no definition runs a step of it

# The verify-and-rework loop for one issue is a script below the parent (#2871,
# HW-PD-0034). `tools/run/iterate.sh` starts the builder and each verifier, runs
# the gate, pushes, opens the pull request and waits for CI. So a command that
# dispatches a stage itself starts a second loop, and a definition that keeps a
# step of the script runs that step twice. `iterate-fixtures.sh` holds what the
# script does. This case holds what the Markdown that starts it says.
printf '\n# the commands start the loop script, and no definition runs a step of it\n'
# The Markdown files under a `.claude` directory, without the trees of other
# branches that the harness keeps there.
claude_markdown() { find "$1" -path "$1/worktrees" -prune -o -name '*.md' -print | sort; }
# Where a person's choice of a permission mode has a value written for it. A
# placeholder in angle brackets is not a value.
mode_values() {
    grep -nE "(^|[^a-z_])mode=[\"']?[A-Za-z]|HW_ITERATE_MODE=[\"']?[A-Za-z]|--permission-mode[ =][\"']?[A-Za-z]|acceptEdits|dontAsk|bypassPermissions|dangerously-skip" "$1" | cut -d: -f1 | paste -sd,
}
# Prints why the Markdown of a `.claude` directory fails, or nothing.
loop_misses() {
    claude=$1
    why=''
    for file in $(claude_markdown "$claude"); do
        grep -q 'hw-iterate' "$file" && why="$why; ${file#"$claude"/} names hw-iterate"
        lines=$(mode_values "$file")
        [ -z "$lines" ] || why="$why; ${file#"$claude"/} gives the permission mode a value at line $lines"
    done
    for name in next-run next; do
        file=$claude/commands/$name.md
        # The run-lessons step of `next-run.md` starts the script with `none`,
        # and that is no start of an issue.
        for verb in start wait; do
            grep -qF "tools/run/iterate.sh $verb <run> <issue>" "$file" || why="$why; $name.md does not run iterate.sh $verb for an issue"
        done
        for stage in hw-build hw-verify; do
            agent_names_in "$file" | grep -qx "$stage" && why="$why; $name.md dispatches $stage itself"
        done
    done
    # A loop that nobody waits for reports to nobody: the one of the run lessons,
    # and the one that goes on after a veto.
    file=$claude/commands/next-run.md
    grep -F 'iterate.sh start <run> none' "$file" | grep -qF '`wait`' || why="$why; next-run.md does not wait for the loop of the run lessons"
    grep -F '`run-dir.sh veto' "$file" | grep -q 'Then `start` and `wait`' || why="$why; next-run.md does not start and wait after a veto"
    # The skill of the parent says how to wait and how to start again.
    file=$claude/skills/hw-run-parent/SKILL.md
    for verb in start wait; do
        grep -qF "tools/run/iterate.sh $verb <run> <issue>" "$file" || grep -qF "\`iterate.sh $verb <run> <issue>" "$file" || why="$why; hw-run-parent does not give iterate.sh $verb for an issue"
    done
    # A drain ends the wait for an issue. The loop of the run lessons has no
    # checkpoint that the next session could read, so its wait goes on.
    grep -qF 'On `DRAIN:`, do not.' "$file" || why="$why; hw-run-parent does not say what DRAIN: asks for"
    grep -qF 'The wait for `none` ignores a drain' "$file" || why="$why; hw-run-parent does not say that the wait for the run lessons ignores a drain"
    grep -q 'Never start a wait with `run_in_background: true`.*exception.*`iterate\.sh wait`' "$claude/skills/hw-run-policy/SKILL.md" ||
        why="$why; hw-run-policy does not except the wait for a loop"
    grep -qF 'tools/run/iterate.sh' "$claude/skills/hw-run-policy/SKILL.md" || why="$why; hw-run-policy does not name the loop script"
    # The builder ends its turn on a commit. The one pull request that it opens
    # by hand is the fix of a red `main`, so the line on `fix-first:` is read
    # for neither `git push` nor `gh pr create`.
    file=$claude/agents/hw-build.md
    grep -q 'End your turn when .*committed' "$file" || why="$why; hw-build.md does not end the turn on a commit"
    grep -qF '**A later message is a finding or the path of one.**' "$file" || why="$why; hw-build.md does not say what a later message is"
    grep -qF 'Merge nothing into your branch for it' "$file" || why="$why; hw-build.md does not forbid a merge for a CASES line"
    # The gate and CI run none of the probe suites, so only a builder can.
    grep -q 'probe suites.*pre-pr\.sh <N> --only' "$file" || why="$why; hw-build.md does not say who runs the probe suites"
    for step in 'gate.sh' 'mutants.sh' 'wait-for.sh' 'run_in_background' 'patch-body' 'build-note.sh note' 'build-note.sh body'; do
        grep -qF -- "$step" "$file" && why="$why; hw-build.md runs a step of the loop: $step"
    done
    grep -oE 'pre-pr\.sh[^`]*`' "$file" | grep -qvE -- '--(failed|only)' && why="$why; hw-build.md runs a step of the loop: a whole pre-pr.sh"
    for step in 'git push' 'gh pr create'; do
        grep -vF '`fix-first:`' "$file" | grep -qF "$step" && why="$why; hw-build.md runs a step of the loop: $step"
    done
    # The verifier gets a head whose CI is green, and it checks that it has it.
    file=$claude/agents/hw-verify.md
    grep -q '`head:` line .*green' "$file" || why="$why; hw-verify.md does not say that the head it is given is green"
    grep -q '`HEAD:`.*another commit, return `BLOCKED`' "$file" || why="$why; hw-verify.md does not return BLOCKED on another commit"
    grep -qF 'no `head:` line is `BLOCKED`' "$file" || why="$why; hw-verify.md does not return BLOCKED on a dispatch with no head"
    for step in 'wait-for.sh' 'ci-done.sh' 'pr-settled.sh'; do
        grep -qF "$step" "$file" && why="$why; hw-verify.md waits on CI: $step"
    done
    printf '%s' "${why#; }"
}
why=$(loop_misses "$root/.claude")
if [ -z "$why" ]; then
    pass 'the commands start and wait on iterate.sh, and no definition keeps a step of the loop or a permission mode'
else
    fail 'the commands start and wait on iterate.sh, and no definition keeps a step of the loop or a permission mode' "$why"
fi
if [ ! -e "$agents/hw-iterate.md" ]; then
    pass 'and the definition that the script replaced is gone'
else
    fail 'the definition that the script replaced is gone' '.claude/agents/hw-iterate.md exists'
fi
# The process records of this repository name a mode only where an evaluation
# recorded the one that a measured session had.
valued=''
for file in "$root"/docs/process/decisions/*.md "$root"/docs/process/specs/*.md "$root"/docs/process/how-to/*.md; do
    [ -f "$file" ] || continue
    [ -z "$(mode_values "$file")" ] || valued="$valued ${file#"$root"/}"
done
if [ -z "$valued" ]; then
    pass 'and no decision, specification or guide of the process gives the mode a value'
else
    fail 'no decision, specification or guide of the process gives the mode a value' "valued in:$valued"
fi
# The refusal arms, each on a fresh copy of the Markdown. The report is compared
# whole, so an arm also shows that its one sentence is the only thing reported.
loop_copies=0
loop_copy() {
    loop_copies=$((loop_copies + 1))
    copy=$scratch/loop.$loop_copies
    mkdir "$copy"
    for part in agents commands skills run rules; do
        [ ! -d "$root/.claude/$part" ] || cp -R "$root/.claude/$part" "$copy/$part"
    done
}
loop_arm() { # <what is reported> <file> <sentence that goes back> <the report>
    loop_copy
    printf '\n%s\n' "$3" >> "$copy/$2"
    why=$(loop_misses "$copy")
    if [ "$why" = "$4" ]; then
        pass "and $1 is reported"
    else
        fail "$1 is reported" "reported: \`$why\`"
    fi
}
loop_copy
why=$(loop_misses "$copy")
if [ -z "$why" ]; then
    pass 'and an untouched copy holds'
else
    fail 'an untouched copy holds' "reported: \`$why\`"
fi
loop_arm 'a dispatch of hw-iterate in next-run.md' commands/next-run.md \
    'Then dispatch `hw-iterate` with the file it printed.' 'commands/next-run.md names hw-iterate'
loop_arm 'a dispatch of hw-iterate in next.md' commands/next.md \
    'Then dispatch `hw-iterate` with the file it printed.' 'commands/next.md names hw-iterate'
loop_arm 'a skill that still names hw-iterate' skills/hw-verification-bar/SKILL.md \
    'hw-iterate can add one attack.' 'skills/hw-verification-bar/SKILL.md names hw-iterate'
loop_arm 'a parent that dispatches hw-build' commands/next-run.md \
    'On a `BUILD` report, dispatch `hw-build`.' 'next-run.md dispatches hw-build itself'
loop_arm 'a parent that dispatches hw-verify' commands/next-run.md \
    'On a build report, dispatch `hw-verify`.' 'next-run.md dispatches hw-verify itself'
loop_arm 'a person'"'"'s session that dispatches hw-verify' commands/next.md \
    'On a build report, dispatch `hw-verify`.' 'next.md dispatches hw-verify itself'
loop_arm 'a builder that runs the gate in the background' agents/hw-build.md \
    'Before you write the note, run `sh tools/run/gate.sh <N> <scratch>` in the background until `gate-result.txt` exists.' \
    'hw-build.md runs a step of the loop: gate.sh'
loop_arm 'a builder that runs the mutants' agents/hw-build.md \
    'Run `sh tools/run/mutants.sh <N>` in your tree.' 'hw-build.md runs a step of the loop: mutants.sh'
loop_arm 'a builder that runs a whole pre-pr.sh' agents/hw-build.md \
    'Run `sh tools/run/pre-pr.sh <N>` until its first line opens `PRE-PR: ok`.' 'hw-build.md runs a step of the loop: a whole pre-pr.sh'
loop_arm 'a builder that waits for the gate' agents/hw-build.md \
    'Wait with `sh tools/run/wait-for.sh` in the foreground.' 'hw-build.md runs a step of the loop: wait-for.sh'
loop_arm 'a builder that pushes the branch of its issue' agents/hw-build.md \
    '**Commit and push in small steps.** `git push -u origin <branch>`, never a bare push.' 'hw-build.md runs a step of the loop: git push'
loop_arm 'a builder that writes the body' agents/hw-build.md \
    'Then `sh tools/run/build-note.sh body <N> <scratch>` writes `pr-body.md`.' 'hw-build.md runs a step of the loop: build-note.sh body'
loop_arm 'a builder that opens the pull request' agents/hw-build.md \
    'Open the pull request with `gh pr create`.' 'hw-build.md runs a step of the loop: gh pr create'
loop_arm 'a verifier that waits on the pull request' agents/hw-verify.md \
    "Run \`sh tools/run/wait-for.sh 'sh tools/run/pr-settled.sh <PR> <sha>'\` last." \
    'hw-verify.md waits on CI: wait-for.sh; hw-verify.md waits on CI: pr-settled.sh'
loop_arm 'a verifier that reads CI once more' agents/hw-verify.md \
    'Read `sh tools/run/ci-done.sh <sha>` before you report.' 'hw-verify.md waits on CI: ci-done.sh'
for value in 'mode=auto' 'HW_ITERATE_MODE=acceptEdits' '--permission-mode plan'; do
    loop_copy
    printf '\nStart it with `%s`.\n' "$value" >> "$copy/skills/hw-run-parent/SKILL.md"
    at=$(grep -c '' "$copy/skills/hw-run-parent/SKILL.md")
    why=$(loop_misses "$copy")
    if [ "$why" = "skills/hw-run-parent/SKILL.md gives the permission mode a value at line $at" ]; then
        pass "and a skill that writes \`$value\` is reported"
    else
        fail "a skill that writes \`$value\` is reported" "reported: \`$why\`"
    fi
done
loop_arm 'a command that writes a mode' commands/next.md 'Set HW_ITERATE_MODE=acceptEdits first.' \
    "commands/next.md gives the permission mode a value at line $(($(grep -c '' "$commands/next.md") + 2))"
# What goes missing, in place of what comes back.
loop_cut() { # <what is reported> <file> <sed script> <the report>
    loop_copy
    sed "$3" "$copy/$2" > "$copy/cut.txt"
    if cmp -s "$copy/cut.txt" "$copy/$2"; then
        fail "$1 is reported" "the arm changed nothing in $2"
        return
    fi
    cp "$copy/cut.txt" "$copy/$2"
    why=$(loop_misses "$copy")
    if [ "$why" = "$4" ]; then
        pass "and $1 is reported"
    else
        fail "$1 is reported" "reported: \`$why\`"
    fi
}
for name in next-run next; do
    for verb in start wait; do
        loop_cut "a $name.md with no \`iterate.sh $verb\` of an issue" "commands/$name.md" "s/iterate\.sh $verb <run> <issue>/iterate.sh/g" \
            "$name.md does not run iterate.sh $verb for an issue"
    done
done
loop_cut 'a next-run.md that does not wait for the run lessons' commands/next-run.md 's/ and its `wait`//' \
    'next-run.md does not wait for the loop of the run lessons'
loop_cut 'a next-run.md that sends a veto to no loop' commands/next-run.md 's/ Then `start` and `wait` as in step 3\.//' \
    'next-run.md does not start and wait after a veto'
for verb in start wait; do
    loop_cut "a hw-run-parent with no \`iterate.sh $verb\` of an issue" skills/hw-run-parent/SKILL.md "s/iterate\.sh $verb <run> <issue>/iterate.sh/g" \
        "hw-run-parent does not give iterate.sh $verb for an issue"
done
loop_cut 'a hw-run-policy that does not name the script' skills/hw-run-policy/SKILL.md 's/tools\/run\/iterate\.sh/the loop/g' \
    'hw-run-policy does not name the loop script'
loop_cut 'a verifier that goes on with another commit' agents/hw-verify.md 's/ When the `HEAD:` that `verify-setup.sh` prints is another commit, return `BLOCKED`[^.]*`FIRED`\.//' \
    'hw-verify.md does not return BLOCKED on another commit'
loop_cut 'a builder whose turn has no end' agents/hw-build.md 's/End your turn when/Go on until/' \
    'hw-build.md does not end the turn on a commit'
loop_cut 'a builder that is not told of the probe suites' agents/hw-build.md 's/The gate and CI run none of the four long probe suites[^.]*\.//' \
    'hw-build.md does not say who runs the probe suites'
loop_cut 'a builder that has no command for a probe suite' agents/hw-build.md 's/ with `sh tools\/run\/pre-pr\.sh <N> --only <path>`//' \
    'hw-build.md does not say who runs the probe suites'
loop_cut 'a verifier that is not told that its head is green' agents/hw-verify.md '/`head:` line .*green/s/green/new/g' \
    'hw-verify.md does not say that the head it is given is green'
loop_cut 'a verifier that goes on with no head' agents/hw-verify.md 's/ A dispatch with no `head:` line is `BLOCKED`[^.]*\.//' \
    'hw-verify.md does not return BLOCKED on a dispatch with no head'
loop_cut 'a hw-run-parent that does not end a wait on DRAIN:' skills/hw-run-parent/SKILL.md 's/ On `DRAIN:`, do not\.//' \
    'hw-run-parent does not say what DRAIN: asks for'
loop_cut 'a hw-run-parent that leaves the run lessons in a drain' skills/hw-run-parent/SKILL.md 's/ The wait for `none` ignores a drain[^.]*\.//' \
    'hw-run-parent does not say that the wait for the run lessons ignores a drain'
loop_cut 'a hw-run-policy that forbids the wait for a loop' skills/hw-run-policy/SKILL.md 's/, with one exception: the `iterate\.sh wait` of the parent[^.]*\././' \
    'hw-run-policy does not except the wait for a loop'
loop_cut 'a builder that is not told what a later message is' agents/hw-build.md '/^\*\*A later message is a finding or the path of one\.\*\*/d' \
    'hw-build.md does not say what a later message is'
loop_cut 'a builder that can merge for a CASES line' agents/hw-build.md 's/ Merge nothing into your branch for it, because that script would then read the files of the merge\.//' \
    'hw-build.md does not forbid a merge for a CASES line'
# The exemption is for one line, so the same command on another line is still
# read, and the arms above show it. Without the line there is nothing to exempt.
loop_copy
grep -F '`fix-first:`' "$copy/agents/hw-build.md" | grep -qF 'gh pr create'
if [ $? -eq 0 ]; then
    pass 'and the pull request for a red main is the one that a builder opens by hand'
else
    fail 'the pull request for a red main is the one that a builder opens by hand' 'the `fix-first:` line of hw-build.md has no `gh pr create`'
fi
# The prose is free: with every sentence around the calls reworded, the calls
# still hold the case.
loop_copy
for name in next-run next; do
    sed 's/You are the parent/The parent is you/; s/Width is one/One at a time/; s/The merge is/A merge is/' "$root/.claude/commands/$name.md" > "$copy/commands/$name.md"
done
why=$(loop_misses "$copy")
if [ -z "$why" ] && ! cmp -s "$copy/commands/next.md" "$commands/next.md"; then
    pass 'and commands that are reworded and keep the calls hold'
else
    fail 'commands that are reworded and keep the calls hold' "reported: \`$why\`"
fi

# The description of the run policy says who rules an intermediate verdict
# (#1483). A harness shows that one line before any stage loads the skill, so
# it is where a stage learns that a `FAIL` of a verify is not the parent's to
# rule. These are operative words, read the way case 18 reads its rows, and
# they are read from the `description:` line alone: the same words in the body
# of the skill do not reach an agent that has not loaded it.
verdict_owner_lost() {
    described=$(sed -n 's/^description: //p' "$1" | head -n 1)
    for phrase in 'the loop script sends each FAIL of a verify back to the builder' 'the parent rules the final PASS'; do
        case "$described" in
            *"$phrase"*) ;;
            *) printf '%s; ' "$phrase" ;;
        esac
    done
}
lost=$(verdict_owner_lost "$skills/hw-run-policy/SKILL.md")
if [ -z "$lost" ]; then
    pass 'the description of hw-run-policy says who rules a FAIL and who rules the final PASS'
else
    fail 'the description of hw-run-policy says who rules an intermediate verdict' "lost: $lost"
fi
sed '/^description: /s/the loop script sends each FAIL of a verify back to the builder, and //' "$skills/hw-run-policy/SKILL.md" > "$scratch/policy.md"
lost=$(verdict_owner_lost "$scratch/policy.md")
case "$lost" in
    'the loop script sends each FAIL of a verify back to the builder; ') pass 'and a description that names the parent alone is reported' ;;
    *) fail 'a description that names the parent alone is reported' "reported: \`$lost\`" ;;
esac
printf -- '---\nname: hw-run-policy\ndescription: The standing rulings of a run.\n---\n\nOn a verdict, the loop script sends each FAIL of a verify back to the builder, and the parent rules the final PASS.\n' > "$scratch/policy.md"
lost=$(verdict_owner_lost "$scratch/policy.md")
case "$lost" in
    'the loop script sends each FAIL of a verify back to the builder; the parent rules the final PASS; ') pass 'and a skill that says it in its body alone is reported' ;;
    *) fail 'a skill that says it in its body alone is reported' "reported: \`$lost\`" ;;
esac

# The two decisions behind the loop each declare the evaluation they rest on
# as a `traces_to` edge (#1483). A link in their prose is not an edge, so the
# list under `traces_to` in the front matter is what this reads.
evaluation=HW-EVAL-the-build-order-as-a-multi-agent-system
traces_to_of() {
    awk '/^---$/ { n++; next }
         n != 1 { next }
         /^  traces_to:/ { on = 1; next }
         on && /^    - / { print $2; next }
         { on = 0 }' "$1"
}
for decision in 0021-a-subagent-waits-in-the-foreground-because-a-background-wait-wakes-its-parent 0034-the-loop-for-one-issue-becomes-a-script-and-a-model-rules-only-the-verdicts-a-script-cannot-read; do
    if traces_to_of "$root/docs/process/decisions/$decision.md" | grep -qx "$evaluation"; then
        pass "HW-PD-${decision%%-*} traces to the build-order evaluation"
    else
        fail "HW-PD-${decision%%-*} traces to the build-order evaluation" "no traces_to edge to $evaluation in docs/process/decisions/$decision.md"
    fi
done
printf -- '---\nid: HW-PD-9999\nrelations:\n  governs:\n    - %s\n---\n\nIt rests on %s.\n\n  traces_to:\n    - %s\n' "$evaluation" "$evaluation" "$evaluation" > "$scratch/decision.md"
if traces_to_of "$scratch/decision.md" | grep -qx "$evaluation"; then
    fail 'a decision that names the evaluation under another relation and in its body has no such edge' 'the reading found one'
else
    pass 'and a decision that names the evaluation under another relation and in its body has no such edge'
fi

# --- 11. the rule against filing an issue covers the parent, by its marker ----

# The parent is an agent of the run too, and a lead that names only a stage
# reads as not covering it (#1275). The parent loads hw-run-policy at the start
# of every session, so the skill's no-filing rule is where the words reach it.
# The rule is the first bullet whose bold lead says an agent "files an issue" or
# "files no issue", and the lead is the text up to its first `**`, so
# single-asterisk emphasis inside it does not end it. The lead must name the
# parent. Whether it covers the parent is read from a marker the bullet carries,
# not from the prose, because no word list holds every way to exempt the parent
# in English: an earlier form of this case passed "the parent aside" and
# "unless it is the parent". The marker is one HTML comment on the bullet,
#     <!-- hw-filing-rule covers=<actor>,... filer=<agent> -->
# and it holds when `covers` names `parent` and `filer` names
# `headwater-product-owner`, the one agent of a run that files an issue.
printf '\n# the rule against filing an issue in hw-run-policy covers the parent, by its marker\n'
# Prints the whole bullet line of the no-filing rule in the file given.
no_filing_bullet() {
    awk 'index($0, "- **") == 1 {
        lead = substr($0, 5); i = index(lead, "**"); if (i == 0) next
        lead = substr(lead, 1, i - 1)
        if (lead ~ /files (an|no) issue/) { print; exit }
    }' "$1"
}
# Prints why a bullet fails to cover the parent, or nothing when it covers it.
bullet_misses_parent() {
    case "$1" in
        '') printf 'no bullet has a bold lead that says an agent files an issue or files no issue' ; return ;;
    esac
    lead=${1#- \*\*}
    lead=${lead%%\*\**}
    case "$lead" in
        *parent*) ;;
        *) printf 'the lead does not name the parent: %s' "$lead" ; return ;;
    esac
    marker=$(printf '%s\n' "$1" | grep -oE '<!-- hw-filing-rule [^>]*-->' | head -n 1)
    if [ -z "$marker" ]; then
        printf 'the rule carries no <!-- hw-filing-rule covers=... filer=... --> marker'
        return
    fi
    covers=$(printf '%s\n' "$marker" | sed -n 's/.* covers=\([^ ]*\).*/\1/p')
    filer=$(printf '%s\n' "$marker" | sed -n 's/.* filer=\([^ ]*\).*/\1/p')
    printf '%s\n' "$covers" | tr ',' '\n' | grep -qx parent || printf ' the marker does not cover the parent: %s' "$marker"
    [ "$filer" = headwater-product-owner ] || printf ' the marker does not name headwater-product-owner as the filer: %s' "$marker"
}
bullet=$(no_filing_bullet "$skills/hw-run-policy/SKILL.md")
why=$(bullet_misses_parent "$bullet")
if [ -z "$why" ]; then
    lead=${bullet#- \*\*}
    pass "the no-filing rule covers the parent: ${lead%%\*\**}"
else
    fail 'the no-filing rule covers the parent' "$why"
fi
# The arms, each a one-line rule in a scratch file.
marker='<!-- hw-filing-rule covers=every-agent,parent filer=headwater-product-owner -->'
filing_arm() {
    printf -- '- **%s** The rest of the rule.%s\n' "$1" "$2" > "$scratch/no-filing.md"
    bullet_misses_parent "$(no_filing_bullet "$scratch/no-filing.md")"
}
why=$(filing_arm 'No stage files an issue inside a run.' " $marker")
case "$why" in
    *'does not name the parent'*) pass 'and a bold lead that names only a stage is reported' ;;
    *) fail 'a bold lead that names only a stage is reported' "reported: \`$why\`" ;;
esac
# Four leads that exempt the parent in words, with no marker. The last three
# passed the word list this case held before.
for exempt in 'No stage files an issue inside a run, apart from the parent.' \
    'No agent files an issue inside a run; the parent may.' \
    'No agent files an issue inside a run, unless it is the parent.' \
    'No agent files an issue inside a run, the parent aside.'; do
    why=$(filing_arm "$exempt" '')
    case "$why" in
        *'no <!-- hw-filing-rule'*) pass "and a lead with no marker is reported: $exempt" ;;
        *) fail "a lead with no marker is reported: $exempt" "reported: \`$why\`" ;;
    esac
done
why=$(filing_arm 'No agent of a run files an issue, the parent included.' ' <!-- hw-filing-rule covers=every-stage filer=headwater-product-owner -->')
case "$why" in
    *'does not cover the parent'*) pass 'and a marker that does not cover the parent is reported' ;;
    *) fail 'a marker that does not cover the parent is reported' "reported: \`$why\`" ;;
esac
why=$(filing_arm 'No agent of a run files an issue, the parent included.' ' <!-- hw-filing-rule covers=every-agent,parents filer=headwater-product-owner -->')
case "$why" in
    *'does not cover the parent'*) pass 'and a marker that names a word containing parent is reported' ;;
    *) fail 'a marker that names a word containing parent is reported' "reported: \`$why\`" ;;
esac
why=$(filing_arm 'No agent of a run files an issue, the parent included.' ' <!-- hw-filing-rule covers=every-agent,parent filer=parent -->')
case "$why" in
    *'does not name headwater-product-owner'*) pass 'and a marker that names another filer is reported' ;;
    *) fail 'a marker that names another filer is reported' "reported: \`$why\`" ;;
esac
why=$(filing_arm 'An agent of a run, the *parent* included, files no issue.' " $marker")
if [ -z "$why" ]; then
    pass 'and a reworded lead with emphasis inside it and the marker holds'
else
    fail 'a reworded lead with emphasis inside it and the marker holds' "$why"
fi

# --- 12. the Record ruling checks the intake line against the tree -----------

# An intake line becomes an obligation record under the product owner's Record
# ruling, and three records filed that way were false on the day they were
# written, because nothing opened the file the line named (#1486). The ruling
# must say two things: the product owner confirms the finding on the current
# tree, and the record names the file and the symbol it checked. The case reads
# the item under `## Intake` whose bold lead is `Record.`, and it matches on the
# words `tree`, `file` and `symbol` as whole words, so a rewording that keeps the
# requirement still holds and `filed` does not count as `file`.
printf '\n# the Record ruling of headwater-product-owner checks the line against the tree\n'
# Prints the item under `## Intake` whose bold lead is `Record.`.
record_ruling() {
    awk '/^## / { inside = ($0 == "## Intake") ; next }
        inside && index($0, "**Record.**") { print; exit }' "$1"
}
# Prints why a Record ruling fails the requirement, or nothing when it holds.
record_misses_check() {
    if [ -z "$1" ]; then
        printf 'no item under ## Intake has the bold lead Record.' ; return
    fi
    # Each test reads one clause, split at a sentence end, a colon, a semicolon
    # or ", and". One clause must both name the tree and say to open, read,
    # confirm, check or verify: a ruling that meets the tree only where it
    # withdraws a line has not said to look at it. One clause must name both the
    # file and the symbol: a ruling that says "open the file" in one clause and
    # "name the symbol" in another has not asked the record to name the file.
    clauses=$(printf '%s\n' "$1" | sed 's/\. /.\n/g; s/: /:\n/g; s/; /;\n/g; s/, and /,\nand /g')
    if ! printf '%s\n' "$clauses" | grep -iw 'tree' | grep -qiwE 'opens?|reads?|confirms?|checks?|verify|verifies'; then
        printf 'the ruling does not check the line against the tree: %s' "$1" ; return
    fi
    if ! printf '%s\n' "$clauses" | grep -iw 'file' | grep -qiw 'symbol'; then
        printf 'the ruling does not require naming the file and symbol checked: %s' "$1"
    fi
}
ruling=$(record_ruling "$agents/headwater-product-owner.md")
why=$(record_misses_check "$ruling")
if [ -z "$why" ]; then
    pass 'the Record ruling checks the line against the tree and names the file and symbol'
else
    fail 'the Record ruling checks the line against the tree and names the file and symbol' "$why"
fi
# The arms, each an Intake section in a scratch file: the ruling as it stood
# before #1486 is reported, a ruling that meets the tree only where it withdraws
# a line is reported, a ruling that names no symbol or no file in the clause
# that asks the record to name them is reported, a file with no Record item
# under Intake is reported, and two reworded rulings hold.
record_arm() {
    printf '## Intake\n\n1. **Fold.** An open issue covers it.\n%s\n\n## Report\n' "$1" > "$scratch/record.md"
    record_misses_check "$(record_ruling "$scratch/record.md")"
}
why=$(record_arm '2. **Record.** The line names no reader outside this repository. It goes to 13 as an obligation record. `headwater new` writes the record at `draft`, and 13 records filed at `draft` had to move by hand.')
case "$why" in
    *'against the tree'*) pass 'and the ruling as it stood before #1486 is reported' ;;
    *) fail 'the ruling as it stood before #1486 is reported' "reported: \`$why\`" ;;
esac
why=$(record_arm '2. **Record.** Name in the Context the file and the symbol. A line that does not hold on the tree is withdrawn.')
case "$why" in
    *'against the tree'*) pass 'and a ruling that meets the tree only where it withdraws a line is reported' ;;
    *) fail 'a ruling that meets the tree only where it withdraws a line is reported' "reported: \`$why\`" ;;
esac
why=$(record_arm '2. **Record.** Open the file the line names on the current tree and confirm it, then write the record.')
case "$why" in
    *'file and symbol'*) pass 'and a ruling that checks the tree but names no symbol is reported' ;;
    *) fail 'a ruling that checks the tree but names no symbol is reported' "reported: \`$why\`" ;;
esac
why=$(record_arm '2. **Record.** Open the file the line names on the current tree and confirm it, and name in the Context the symbol you checked.')
case "$why" in
    *'file and symbol'*) pass 'and a ruling that opens the file but asks the record to name only the symbol is reported' ;;
    *) fail 'a ruling that opens the file but asks the record to name only the symbol is reported' "reported: \`$why\`" ;;
esac
why=$(record_arm '2. **Record.** Check the line on the current tree, and name in the Context the symbol you read.')
case "$why" in
    *'file and symbol'*) pass 'and a ruling that checks the tree and names a symbol but no file is reported' ;;
    *) fail 'a ruling that checks the tree and names a symbol but no file is reported' "reported: \`$why\`" ;;
esac
why=$(record_arm '2. **Backlog.** It has a reader.')
case "$why" in
    *'no item'*) pass 'and an Intake section with no Record item is reported' ;;
    *) fail 'an Intake section with no Record item is reported' "reported: \`$why\`" ;;
esac
# A Record item that would hold, under a heading other than Intake: the reader
# must not find it.
printf '## Intake\n\n1. **Fold.** An open issue covers it.\n\n## Report\n\n2. **Record.** Open the file on the current tree, and name the file and the symbol.\n' > "$scratch/record.md"
why=$(record_misses_check "$(record_ruling "$scratch/record.md")")
case "$why" in
    *'no item'*) pass 'and a Record item outside ## Intake is not read' ;;
    *) fail 'a Record item outside ## Intake is not read' "reported: \`$why\`" ;;
esac
why=$(record_arm '2. **Record.** Verify the finding on the current tree, and name in the Context the file and the symbol.')
if [ -z "$why" ]; then
    pass 'and a reworded ruling that says verify holds'
else
    fail 'a reworded ruling that says verify holds' "$why"
fi
why=$(record_arm '2. **Record.** Before you record it, confirm the finding on the current *tree*: open the File it names. The Context names that file and the Symbol you read, never a line number.')
if [ -z "$why" ]; then
    pass 'and a reworded ruling with both requirements holds'
else
    fail 'a reworded ruling with both requirements holds' "$why"
fi

# --- 13. each throughput rule of 2026-10-01 has one owner ----------------------

# The owner ruled five throughput rules in run 20260930-1333, and each one is
# stated once, in the definition of the stage that obeys it ([HW-PD-0001]). A
# rule that is dropped from its owner, or copied into a second file, is a rule
# that a stage reads in a form its owner no longer states. Each row is the
# owner's path under .claude/ and a phrase of its defining sentence. A phrase
# carries the operative words of its rule: the condition, the stop, the source
# of a script, the exception. So an edit that inverts or weakens a rule inside
# its sentence breaks the phrase. An edit that adds a new sentence after it does
# not, and nothing here reads meaning. The case reports a phrase that its owner
# lost, a phrase that another Markdown file under .claude/agents,
# .claude/commands or .claude/skills states too in any case of letters, and a
# corpus fold on the FOOTPRINT paragraph of hw-adjudicate, which the parent
# claims.
printf '\n# the operative words of each throughput rule of 2026-10-01 are in one definition\n'
throughput_rules='agents/hw-build.md|You write `hand.md` in the issue'"'"'s scratch directory, and `tools/run/build-note.sh` writes `build.md` from it
agents/hw-build.md|In `## Evidence`, write one line `- #N.<k> <evidence>` for each clause of `sh tools/run/gh-issue.sh clauses <N>` that the branch meets, folds included.
agents/hw-build.md|When the branch does not meet a clause, write `- #N.<k> open: <reason>`.
agents/hw-build.md|When its result names a survivor, hold it with a case, or list it in `<scratch>/survivors.tsv` with the reason no case can hold it.
agents/hw-build.md|**Run the verifier'"'"'s attacks before you report.**
agents/hw-build.md|Run each one on your own branch: apply each mutant you can, revert it, and list in `<scratch>/mutations.tsv` each one that survived.
agents/hw-build.md|Hold a survivor with a test before you report, where you can.
agents/hw-verify.md|Take the script from `main`, not from the branch: after `git fetch origin`, run `git show origin/main:tools/run/gh-issue.sh > <scratch>/gh-issue-main.sh`
agents/hw-verify.md|A `PASS` requires exit 0. When the title says
agents/hw-verify.md|When the title says `Closes #N` and the body says `Refs #N`, or the reverse, that is a `FAIL` of the body and not of the code.
agents/hw-verify.md|Before your first build makes a fresh `target-verify-<N>`, run `sh tools/run/verify-setup.sh <N> <branch>`
agents/hw-verify.md|When the pool'"'"'s volume has less than 40G free, stop and report `BLOCKED` with `disk: <the reading>` as the first line of `FIRED`
agents/hw-adjudicate.md|`FOOTPRINT` is what the parent claims: the paths the change edits by hand, and the recorded fixtures it moves
agents/hw-adjudicate.md|So an overlap on a derived fold alone is not a `WAITS-ON`, and an overlap on a hand-edited path still is.
agents/hw-adjudicate.md|The cause decides the line: a fixture that the corpus moves is `DERIVED`, and one that the change'"'"'s own engine code moves is on `FOOTPRINT`.
agents/headwater-product-owner.md|**A fold never adds a clause to an issue that an open pull request says `Closes`.** Write the clause as a follow-up instead
skills/hw-run-parent/SKILL.md|A claim takes the `FOOTPRINT` line of an adjudication and never its `DERIVED` line'
throughput_count=$(printf '%s\n' "$throughput_rules" | wc -l | tr -d ' ')
# Prints why the tree under the given .claude directory fails, or nothing.
throughput_owners() {
    dot=$1
    why=''
    list=$(find "$dot/agents" "$dot/commands" "$dot/skills" -name '*.md' -type f | sort)
    printf '%s\n' "$throughput_rules" | {
        while IFS='|' read -r owner phrase; do
            grep -qF -- "$phrase" "$dot/$owner" 2>/dev/null || why="$why; $owner no longer states: $phrase"
            for f in $list; do
                [ "$f" = "$dot/$owner" ] && continue
                grep -qiF -- "$phrase" "$f" && why="$why; ${f#"$dot"/} states it too: $phrase"
            done
        done
        for fold in .headwater/corpus.json 'README.md` index'; do
            grep -F -- '`FOOTPRINT` is what the parent claims' "$dot/agents/hw-adjudicate.md" 2>/dev/null | grep -qF -- "$fold" &&
                why="$why; hw-adjudicate.md names a corpus fold on FOOTPRINT: $fold"
        done
        printf '%s' "${why#; }"
    }
}
why=$(throughput_owners "$root/.claude")
if [ -z "$why" ]; then
    pass "the $throughput_count operative phrases of the throughput rules are each in their owner and in no other file"
else
    fail 'the operative words of each throughput rule are in its owner alone' "$why"
fi
# The refusal arms, on a scratch copy of the Markdown under .claude/.
mkdir -p "$scratch/dot"
(cd "$root/.claude" && find agents commands skills -name '*.md' -type f) | while read -r f; do
    mkdir -p "$scratch/dot/$(dirname "$f")"
    cp "$root/.claude/$f" "$scratch/dot/$f"
done
grep -vF 'A `PASS` requires exit 0' "$root/.claude/agents/hw-verify.md" > "$scratch/dot/agents/hw-verify.md"
why=$(throughput_owners "$scratch/dot")
case "$why" in
    *'hw-verify.md no longer states'*) pass 'and a rule dropped from its owner is reported' ;;
    *) fail 'a rule dropped from its owner is reported' "reported: \`$why\`" ;;
esac
sed 's/has less than 40G free, stop and report `BLOCKED`/has less than 40G free, note it and build anyway, or report `BLOCKED`/' "$root/.claude/agents/hw-verify.md" > "$scratch/dot/agents/hw-verify.md"
why=$(throughput_owners "$scratch/dot")
case "$why" in
    *"hw-verify.md no longer states: When the pool's volume has less than 40G"*) pass 'and a rule weakened inside its own sentence is reported' ;;
    *) fail 'a rule weakened inside its own sentence is reported' "reported: \`$why\`" ;;
esac
cp "$root/.claude/agents/hw-verify.md" "$scratch/dot/agents/hw-verify.md"
printf 'Note: so an overlap on a derived fold alone is not a `WAITS-ON`, and an overlap on a hand-edited path still is.\n' >> "$scratch/dot/skills/hw-run-policy/SKILL.md"
why=$(throughput_owners "$scratch/dot")
case "$why" in
    *'skills/hw-run-policy/SKILL.md states it too'*) pass 'and a rule copied into a second file is reported' ;;
    *) fail 'a rule copied into a second file is reported' "reported: \`$why\`" ;;
esac
cp "$root/.claude/skills/hw-run-policy/SKILL.md" "$scratch/dot/skills/hw-run-policy/SKILL.md"
sed 's/`docs\/probe-results\/`, and the `package.yml`/`docs\/probe-results\/`, `.headwater\/corpus.json`, and the `package.yml`/' "$root/.claude/agents/hw-adjudicate.md" > "$scratch/dot/agents/hw-adjudicate.md"
why=$(throughput_owners "$scratch/dot")
case "$why" in
    *'names a corpus fold on FOOTPRINT: .headwater/corpus.json'*) pass 'and a corpus fold put back on FOOTPRINT is reported' ;;
    *) fail 'a corpus fold put back on FOOTPRINT is reported' "reported: \`$why\`" ;;
esac

# --- 13b. no agent gives pre-pr.sh a Bash timeout, and its duration is stated once ---

# `tools/run/pre-pr.sh` took a median 2,502 s over 29 complete runs, and a Bash
# call ends at 600,000 ms. So `hw-build.md` gave it a ceiling it could not meet
# (#2162, HW-OBL-0256). The loop script now runs it through `gate.sh`, where no
# such ceiling is, and case 10 refuses a definition that starts it. The case
# reports a sentence under .claude/agents, .claude/commands or .claude/skills
# that names `pre-pr.sh` and gives a Bash `timeout` of a number. The figure is
# stated once, in the header of `pre-pr.sh`, so the case reports a header with
# no dated measurement, and a `pre-pr.sh` line in `hw-build.md` that states a
# duration of its own. A person waits for a run on three markers, so the case
# reports a script whose `finish` prints no `LOGS:` line, and an `exit 2` that
# neither prints a `pre-pr:` refusal nor follows the usage line on the line
# before it.
printf '\n# no agent gives pre-pr.sh a Bash timeout, and its duration is stated once, in its header\n'
# Prints why the tree under the given .claude directory, with the given
# pre-pr.sh, fails, or nothing.
prepr_shape() {
    dot=$1
    script=$2
    why=''
    list=$(find "$dot/agents" "$dot/commands" "$dot/skills" -name '*.md' -type f | sort)
    for f in $list; do
        hits=$(awk '{ n = split($0, s, /\. /); for (i = 1; i <= n; i++) if (s[i] ~ /pre-pr\.sh/ && s[i] ~ /`timeout` of `?[0-9]/) print FNR }' "$f" | tr '\n' ' ')
        [ -n "$hits" ] && why="$why; ${f#"$dot"/} gives pre-pr.sh a Bash timeout on line ${hits% }"
    done
    figures=$(grep -F 'pre-pr.sh' "$dot/agents/hw-build.md" | grep -oE '(^|[^0-9#])[0-9][0-9,]* ?(s|sec|seconds|min|minutes|hours?)\b' | sed 's/^[^0-9]*//' | tr '\n' ' ')
    [ -n "$figures" ] && why="$why; agents/hw-build.md states a duration for pre-pr.sh: ${figures% }"
    header=$(sed -n '1,/^[^#]/p' "$script" | sed 's/^# *//' | tr '\n' ' ')
    printf '%s\n' "$header" | grep -qE 'took [0-9,]+ to [0-9,]+ s \(median [0-9,]+ s\) over [0-9]+ complete runs on this host from [0-9]{4}-[0-9]{2}-[0-9]{2} to [0-9]{4}-[0-9]{2}-[0-9]{2}' ||
        why="$why; the header of pre-pr.sh states no dated measurement of a full run"
    grep -qF "printf 'LOGS: %s\\n'" "$script" || why="$why; pre-pr.sh prints no LOGS: line"
    bare=$(awk '!/^[[:space:]]*#/ && /exit 2/ && $0 !~ /pre-pr: / && prev !~ /pre-pr: / && prev !~ /sh tools\\\/run\\\/pre-pr\.sh/ { print FNR } { prev = $0 }' "$script" | tr '\n' ' ')
    [ -n "$bare" ] && why="$why; pre-pr.sh exits 2 with no marker on line ${bare% }"
    printf '%s' "${why#; }"
}
why=$(prepr_shape "$root/.claude" "$root/tools/run/pre-pr.sh")
if [ -z "$why" ]; then
    pass 'no sentence gives pre-pr.sh a Bash timeout, and the header of pre-pr.sh alone states its duration'
else
    fail 'pre-pr.sh has no Bash timeout and its duration is stated once' "$why"
fi
# The refusal arms, on a scratch copy of the Markdown under .claude/ and of pre-pr.sh.
mkdir -p "$scratch/prepr"
(cd "$root/.claude" && find agents commands skills -name '*.md' -type f) | while read -r f; do
    mkdir -p "$scratch/prepr/$(dirname "$f")"
    cp "$root/.claude/$f" "$scratch/prepr/$f"
done
cp "$root/tools/run/pre-pr.sh" "$scratch/prepr-pre-pr.sh"
printf '\n**Before you open the pull request, run `sh tools/run/pre-pr.sh <N>` in your tree, with a `timeout` of 600000, and repair until its first line is `PRE-PR: ok`.**\n' >> "$scratch/prepr/agents/hw-build.md"
why=$(prepr_shape "$scratch/prepr" "$scratch/prepr-pre-pr.sh")
case "$why" in
    *'agents/hw-build.md gives pre-pr.sh a Bash timeout'*) pass 'and the ten-minute timeout put back on pre-pr.sh is reported' ;;
    *) fail 'the ten-minute timeout put back on pre-pr.sh is reported' "reported: \`$why\`" ;;
esac
cp "$root/.claude/agents/hw-build.md" "$scratch/prepr/agents/hw-build.md"
printf '\nRun `pre-pr.sh` again, which takes about 41 minutes.\n' >> "$scratch/prepr/agents/hw-build.md"
why=$(prepr_shape "$scratch/prepr" "$scratch/prepr-pre-pr.sh")
case "$why" in
    *'agents/hw-build.md states a duration for pre-pr.sh: 41 minutes'*) pass 'and a duration for pre-pr.sh stated in hw-build.md is reported' ;;
    *) fail 'a duration for pre-pr.sh stated in hw-build.md is reported' "reported: \`$why\`" ;;
esac
cp "$root/.claude/agents/hw-build.md" "$scratch/prepr/agents/hw-build.md"
sed 's/(median [0-9,]* s) over/over/' "$root/tools/run/pre-pr.sh" > "$scratch/prepr-pre-pr.sh"
why=$(prepr_shape "$scratch/prepr" "$scratch/prepr-pre-pr.sh")
case "$why" in
    *'the header of pre-pr.sh states no dated measurement'*) pass 'and the measurement removed from the header of pre-pr.sh is reported' ;;
    *) fail 'the measurement removed from the header of pre-pr.sh is reported' "reported: \`$why\`" ;;
esac

sed "s/printf 'LOGS: %s\\\\n'/printf 'DIR: %s\\\\n'/" "$root/tools/run/pre-pr.sh" > "$scratch/prepr-pre-pr.sh"
why=$(prepr_shape "$scratch/prepr" "$scratch/prepr-pre-pr.sh")
case "$why" in
    *'pre-pr.sh prints no LOGS: line'*) pass 'and a finish that prints no LOGS: line is reported' ;;
    *) fail 'a finish that prints no LOGS: line is reported' "reported: \`$why\`" ;;
esac
sed 's/echo "pre-pr: not inside a git worktree."/echo "not inside a git worktree."/' "$root/tools/run/pre-pr.sh" > "$scratch/prepr-pre-pr.sh"
why=$(prepr_shape "$scratch/prepr" "$scratch/prepr-pre-pr.sh")
case "$why" in
    *'pre-pr.sh exits 2 with no marker on line'*) pass 'and an exit 2 that prints no pre-pr: refusal is reported' ;;
    *) fail 'an exit 2 that prints no pre-pr: refusal is reported' "reported: \`$why\`" ;;
esac

# --- 14. every file under .claude is shipped or named as internal --------------

# `headwater init --harness` writes the shipped set from text compiled into the
# binary, and `engine/crates/cli/harness/` is that text (#1578). Everything
# else under `.claude/agents`, `.claude/skills` and `.claude/commands` is this
# repository's own build order and must not reach an adopter. So each name is
# in exactly one of two lists: the compiled set, read from the tree, and the
# internal list below. A new file in neither fails, and so does an internal
# name placed in the compiled set.
printf '\n# every file under .claude is in the shipped set or named as internal\n'
# One `case` list, so `hw-*` is a pattern and never a glob over the current
# directory. This list is the internal list of the case.
is_internal() {
    case $1 in
        hw-* | headwater-engine | headwater-product-owner | repo-cleanup | site-preview | ste-editor | next | next-run | next-experiment | product-owner) return 0 ;;
    esac
    return 1
}
# The names of the compiled set under a harness source directory.
shipped_names() {
    for file in "$1"/skills/*/SKILL.md "$1"/agents/*.md; do
        [ -f "$file" ] || continue
        case $file in
            */SKILL.md) basename "$(dirname "$file")" ;;
            *) basename "$file" .md ;;
        esac
    done
}
# Every reason the boundary does not hold, for a harness source and a .claude.
boundary() {
    harness=$1 dot=$2
    shipped=$(shipped_names "$harness")
    [ -n "$shipped" ] || printf ' the compiled set under %s is empty' "$harness"
    for name in $shipped; do
        is_internal "$name" && printf ' %s is internal and in the compiled set' "$name"
    done
    for file in "$dot"/agents/*.md "$dot"/commands/*.md "$dot"/skills/*/SKILL.md; do
        [ -f "$file" ] || continue
        case $file in
            */SKILL.md) name=$(basename "$(dirname "$file")") ;;
            *) name=$(basename "$file" .md) ;;
        esac
        printf '%s\n' "$shipped" | grep -qx "$name" && continue
        is_internal "$name" || printf ' %s is neither shipped nor named as internal' "$name"
    done
}
why=$(boundary "$root/engine/crates/cli/harness" "$root/.claude")
if [ -z "$why" ]; then
    pass "every name under .claude is shipped ($(shipped_names "$root/engine/crates/cli/harness" | wc -l | tr -d ' ')) or internal"
else
    fail 'every name under .claude is shipped or internal' "$why"
fi
# The two refusal arms: an internal agent in the compiled set, and a new file
# in neither list.
mkdir -p "$scratch/harness/agents" "$scratch/harness/skills/headwater-orient"
cp "$root/engine/crates/cli/harness/skills/headwater-orient/SKILL.md" "$scratch/harness/skills/headwater-orient/SKILL.md"
cp "$root/.claude/agents/hw-build.md" "$scratch/harness/agents/hw-build.md"
case $(boundary "$scratch/harness" "$root/.claude") in
    *'hw-build is internal and in the compiled set'*) pass 'and an internal agent placed in the compiled set is reported' ;;
    *) fail 'an internal agent placed in the compiled set is reported' 'the boundary passed it' ;;
esac
mkdir -p "$scratch/newdot/agents"
printf -- '---\nname: unsorted\n---\n' > "$scratch/newdot/agents/unsorted.md"
case $(boundary "$root/engine/crates/cli/harness" "$scratch/newdot") in
    *'unsorted is neither shipped nor named as internal'*) pass 'and a file in neither list is reported' ;;
    *) fail 'a file in neither list is reported' 'the boundary passed it' ;;
esac
# The same arm in the other two directories the boundary reads.
mkdir -p "$scratch/cmddot/commands" "$scratch/skilldot/skills/adopter-tips"
printf -- '---\ndescription: a command in neither list\n---\n' > "$scratch/cmddot/commands/ship.md"
printf -- '---\nname: adopter-tips\n---\n' > "$scratch/skilldot/skills/adopter-tips/SKILL.md"
case $(boundary "$root/engine/crates/cli/harness" "$scratch/cmddot") in
    *'ship is neither shipped nor named as internal'*) pass 'and a command in neither list is reported' ;;
    *) fail 'a command in neither list is reported' 'the boundary passed it' ;;
esac
case $(boundary "$root/engine/crates/cli/harness" "$scratch/skilldot") in
    *'adopter-tips is neither shipped nor named as internal'*) pass 'and a skill in neither list is reported' ;;
    *) fail 'a skill in neither list is reported' 'the boundary passed it' ;;
esac
# The shipped text of the hook verb (#1648) is compiled out of
# `engine/crates/cli/harness/hooks/`. `derived.sh`, `wait.sh` and
# `stale-engine.sh` serve this repository alone, and an adopter must receive
# none of them.
internal_hooks() {
    for name in derived.sh wait.sh stale-engine.sh lib.local.sh; do
        [ -e "$1/hooks/$name" ] && printf ' %s is internal and in the shipped hook text' "$name"
    done
}
why=$(internal_hooks "$root/engine/crates/cli/harness")
if [ -z "$why" ]; then
    pass 'no internal hook of this repository is in the shipped hook text'
else
    fail 'no internal hook of this repository is in the shipped hook text' "$why"
fi
mkdir -p "$scratch/harness/hooks"
cp "$root/.claude/hooks/wait.sh" "$scratch/harness/hooks/wait.sh"
case $(internal_hooks "$scratch/harness") in
    *'wait.sh is internal and in the shipped hook text'*) pass 'and an internal hook placed in the shipped hook text is reported' ;;
    *) fail 'an internal hook placed in the shipped hook text is reported' 'the check passed it' ;;
esac
# A name that is part of a shipped name is not that name.
mkdir -p "$scratch/partdot/skills/orient"
printf -- '---\nname: orient\n---\n' > "$scratch/partdot/skills/orient/SKILL.md"
case $(boundary "$root/engine/crates/cli/harness" "$scratch/partdot") in
    *'orient is neither shipped nor named as internal'*) pass 'and a skill named for part of a shipped name is reported' ;;
    *) fail 'a skill named for part of a shipped name is reported' 'the boundary passed it' ;;
esac

# --- 15. the first session hands the run to supervise.sh ---------------------

# `tools/run/supervise.sh` restarts the parent every few merges, and until
# #1275 no sentence told anybody to start it: the policy said it "runs each
# session after the first" and named no starter, so every run stayed one
# unsupervised session, the failure the script exists to prevent. The parent
# loads hw-run-parent at the start of every session, so the handover is a
# sub-bullet of the restart rule there, found by `first session` in its bold
# lead. It must name the script, the first session as the one that starts it,
# `HW_SUPERVISE_TREE`, because the script refuses a main checkout, and the drain
# to zero before it starts, because two live parents on one run each fill
# slots. It must also hold the steps: a bold lead that says the first session
# starts the loop, `run_in_background: true` and no foreground, a first session
# that fills no slot, and a wake on the `STOPPED:` line. This case holds the
# text alone. Only a supervised run shows that the
# loop runs.
printf '\n# the first session of a run hands the run to supervise.sh in hw-run-parent\n'
# Prints the handover sub-bullet of the restart rule in the file given: the
# indented bullet whose bold lead names the first session, under the top-level
# bullet whose bold lead says a parent restarts.
handover_bullet() {
    awk 'index($0, "- **") == 1 {
            lead = substr($0, 5); i = index(lead, "**")
            inrule = (i > 0 && index(substr(lead, 1, i - 1), "restarts") > 0); next
        }
        inrule && index($0, "  - **") == 1 {
            lead = substr($0, 7); i = index(lead, "**")
            if (i > 0 && index(substr(lead, 1, i - 1), "first session") > 0) { print; exit }
        }' "$1"
}
# Prints why the handover does not hold, or nothing when it holds.
handover_misses() {
    bullet=$(handover_bullet "$1")
    if [ -z "$bullet" ]; then
        printf 'the restart rule has no sub-bullet whose bold lead names the first session, so nothing starts supervise.sh'
        return
    fi
    case $bullet in *'tools/run/supervise.sh'*) ;; *) printf ' the handover does not name tools/run/supervise.sh' ;; esac
    printf '%s\n' "$bullet" | grep -qE 'first session[^.]* start' || printf ' the handover does not say the first session starts it'
    # A loop that is a plain child of the session ends with it when the kernel
    # kills any process of the session's unit (#2722).
    case $bullet in *'tools/run/supervise.sh --service '*) ;; *) printf ' the handover does not start the loop with --service' ;; esac
    case $bullet in *HW_SUPERVISE_TREE*) ;; *) printf ' the handover does not name HW_SUPERVISE_TREE' ;; esac
    printf '%s\n' "$bullet" | grep -qE 'drains? to zero' || printf ' the handover does not drain to zero first'
    # The steps, not only the words: the lead states the starter, the loop runs
    # in the background, the first session fills no slot, and it wakes on the
    # loop's stop line. A foreground loop blocks the first session on the whole
    # run, and a first session that fills slots is a second live parent.
    lead=${bullet#  - \*\*}
    lead=${lead%%\*\**}
    case $lead in *'first session starts the loop'*) ;; *) printf ' the bold lead does not say the first session starts the loop: %s' "$lead" ;; esac
    case $bullet in *'run_in_background: true'*) ;; *) printf ' the handover does not start the loop with run_in_background: true' ;; esac
    case $bullet in *foreground*) printf ' the handover runs the loop in the foreground' ;; esac
    case $bullet in *'fills no slot'*) ;; *) printf ' the handover does not say the first session fills no slot' ;; esac
    case $bullet in *'fills slots'*) printf ' the handover has the first session fill slots' ;; esac
    case $bullet in *'STOPPED:'*) ;; *) printf ' the handover does not wake on the STOPPED: line' ;; esac
}
why=$(handover_misses "$skills/hw-run-parent/SKILL.md")
if [ -z "$why" ]; then
    pass 'the first session hands the run to tools/run/supervise.sh'
else
    fail 'the first session hands the run to tools/run/supervise.sh' "$why"
fi
# The arms, each a restart rule in a scratch file: the rule as it read before
# #1275, which names no starter, and a handover that drops the drain to zero.
handover_arm() {
    printf -- '- **A parent restarts every few merges, and drains to zero first.** `tools/run/supervise.sh` runs each session after the first.\n%s' "$1" > "$scratch/restart.md"
    handover_misses "$scratch/restart.md"
}
case $(handover_arm '') in
    *'nothing starts supervise.sh'*) pass 'and a restart rule that names no starter is reported' ;;
    *) fail 'a restart rule that names no starter is reported' 'the handover passed it' ;;
esac
case $(handover_arm '  - **The first session hands the run over.** With the rulings recorded, the first session starts `HW_SUPERVISE_TREE=<tree> sh tools/run/supervise.sh <run-id>` in the background.
') in
    *'does not drain to zero first'*) pass 'and a handover that does not drain to zero first is reported' ;;
    *) fail 'a handover that does not drain to zero first is reported' 'the handover passed it' ;;
esac
case $(handover_arm '  - **The first session hands the run over.** It drains to zero, then starts `sh tools/run/supervise.sh <run-id>` in the background.
') in
    *'does not name HW_SUPERVISE_TREE'*) pass 'and a handover that names no tree is reported' ;;
    *) fail 'a handover that names no tree is reported' 'the handover passed it' ;;
esac
case $(handover_arm '  - **The first session hands the run over.** It drains to zero, then starts `HW_SUPERVISE_TREE=<tree> sh supervise <run-id>` in the background.
') in
    *'does not name tools/run/supervise.sh'*) pass 'and a handover that does not name the script is reported' ;;
    *) fail 'a handover that does not name the script is reported' 'the handover passed it' ;;
esac
case $(handover_arm '  - **The first session waits.** A person starts `HW_SUPERVISE_TREE=<tree> sh tools/run/supervise.sh <run-id>` after the first session drains to zero.
') in
    *'does not say the first session starts it'*) pass 'and a handover that a person starts is reported' ;;
    *) fail 'a handover that a person starts is reported' 'the handover passed it' ;;
esac
# The verifier's mutants of round 1: a lead that reverses the step, a loop in
# the foreground, and a first session that fills slots, each beside a body that
# otherwise holds; and a handover that never wakes on the stop line.
handover_good='It drains to zero, then starts `HW_SUPERVISE_TREE=<tree> sh tools/run/supervise.sh --service <run-id>` with `run_in_background: true`. Then the first session starts nothing else: it fills no slot, ends its turn, and wakes on the `STOPPED: <reason>` line.'
case $(handover_arm "  - **The first session starts the loop, and nothing else does.** $handover_good
") in
    '') pass 'and a handover that holds every step passes' ;;
    *) fail 'a handover that holds every step passes' "reported: \`$(handover_arm "  - **The first session starts the loop, and nothing else does.** $handover_good
")\`" ;;
esac
case $(handover_arm "  - **The first session starts the loop, and nothing else does.** $(printf '%s' "$handover_good" | sed 's/ --service//')
") in
    *'with --service'*) pass 'and a loop started as a child of the session is reported' ;;
    *) fail 'a loop started as a child of the session is reported' 'the handover passed it' ;;
esac
case $(handover_arm "  - **The first session may skip the loop.** $handover_good
") in
    *'bold lead does not say'*) pass 'and a lead that lets the first session skip the loop is reported' ;;
    *) fail 'a lead that lets the first session skip the loop is reported' 'the handover passed it' ;;
esac
case $(handover_arm "  - **The first session starts the loop, and nothing else does.** $(printf '%s' "$handover_good" | sed 's/with `run_in_background: true`/in the foreground/')
") in
    *'in the foreground'*) pass 'and a loop started in the foreground is reported' ;;
    *) fail 'a loop started in the foreground is reported' 'the handover passed it' ;;
esac
case $(handover_arm "  - **The first session starts the loop, and nothing else does.** $(printf '%s' "$handover_good" | sed 's/it fills no slot/it fills slots itself/')
") in
    *'fill slots'*) pass 'and a first session that fills slots is reported' ;;
    *) fail 'a first session that fills slots is reported' 'the handover passed it' ;;
esac
case $(handover_arm "  - **The first session starts the loop, and nothing else does.** $(printf '%s' "$handover_good" | sed 's/, and wakes on the `STOPPED: <reason>` line//')
") in
    *'STOPPED: line'*) pass 'and a handover that never wakes on the stop line is reported' ;;
    *) fail 'a handover that never wakes on the stop line is reported' 'the handover passed it' ;;
esac
# A handover sub-bullet under another rule is not the restart rule's.
printf -- '- **A parent restarts every few merges, and drains to zero first.** `tools/run/supervise.sh` runs each session after the first.\n- **Another rule.** Its text.\n  - **The first session hands the run over.** It drains to zero, then starts `HW_SUPERVISE_TREE=<tree> sh tools/run/supervise.sh <run-id>`.\n' > "$scratch/restart-other.md"
case $(handover_misses "$scratch/restart-other.md") in
    *'nothing starts supervise.sh'*) pass 'and a handover under another rule is reported' ;;
    *) fail 'a handover under another rule is reported' 'the handover passed it' ;;
esac

# hw-run-parent says what the parent does with a STALE: line (#1811). The
# run-dir.sh verbs print it when the main checkout is behind origin/main, and
# a line no definition answers is a line the parent reads past: in run
# 20261018-0144 the checkout was 110 commits behind and nothing said so.
# Prints why the sentence does not hold, or nothing when it holds.
stale_misses() {
    bullet=$(awk 'index($0, "- **") > 0 {
            lead = substr($0, index($0, "- **") + 4); i = index(lead, "**")
            if (i > 0 && index(substr(lead, 1, i - 1), "`STALE:`") > 0) { print; exit }
        }' "$1")
    if [ -z "$bullet" ]; then
        printf 'no bullet whose bold lead names `STALE:`, so nothing says what the parent does with the line'
        return
    fi
    case $bullet in *'fill no slot'*) ;; *) printf ' the sentence does not say to fill no slot' ;; esac
    # The owner ruled on 2026-12-25, for every run, that the parent moves the
    # checkout itself and asks nobody, and named the paths that make it wait (#1997).
    case $bullet in *'run `sh tools/run/fast-forward-main.sh'*'asks nobody'* | *'asks nobody'*'run `sh tools/run/fast-forward-main.sh'*) ;; *) printf ' the sentence does not have the parent move the checkout itself' ;; esac
    case $bullet in *'`.claude/`, `.githooks/` or `tools/run/`'*'waits for the end of the session'*) ;; *) printf ' the sentence does not name the paths that make the move wait' ;; esac
    case $bullet in *'printed command to the owner'*) ;; *) printf ' the sentence does not put the printed command to the owner' ;; esac
    case $bullet in *'in flight'*) ;; *) printf ' the sentence does not go on with what is in flight' ;; esac
}
why=$(stale_misses "$skills/hw-run-parent/SKILL.md")
if [ -z "$why" ]; then
    pass 'hw-run-parent says what the parent does with a STALE: line'
else
    fail 'hw-run-parent says what the parent does with a STALE: line' "$why"
fi
stale_good='  - **On a `STALE:` line** from `next`, fill no slot, put the printed command to the owner, and go on with what is in flight. The parent moves it and asks nobody: run `sh tools/run/fast-forward-main.sh <your tree>`. When a path is under `.claude/`, `.githooks/` or `tools/run/`, the move waits for the end of the session.'
stale_arm() {
    printf '%s\n' "$1" > "$scratch/stale.md"
    stale_misses "$scratch/stale.md"
}
case $(stale_arm '- **In drain**, print DRAIN.') in
    *'nothing says what the parent does'*) pass 'and a policy with no STALE: sentence is reported' ;;
    *) fail 'a policy with no STALE: sentence is reported' 'the check passed it' ;;
esac
case $(stale_arm "$(printf '%s' "$stale_good" | sed 's/fill no slot, //')") in
    *'fill no slot'*) pass 'and a STALE: sentence that lets the parent fill slots is reported' ;;
    *) fail 'a STALE: sentence that lets the parent fill slots is reported' 'the check passed it' ;;
esac
case $(stale_arm "$(printf '%s' "$stale_good" | sed 's/put the printed command to the owner/tell the owner/')") in
    *'printed command'*) pass 'and a STALE: sentence that drops the printed command is reported' ;;
    *) fail 'a STALE: sentence that drops the printed command is reported' 'the check passed it' ;;
esac
case $(stale_arm "$(printf '%s' "$stale_good" | sed 's/, and go on with what is in flight//')") in
    *'in flight'*) pass 'and a STALE: sentence that stops what is in flight is reported' ;;
    *) fail 'a STALE: sentence that stops what is in flight is reported' 'the check passed it' ;;
esac
case $(stale_arm "$(printf '%s' "$stale_good" | sed 's/ and asks nobody//')") in
    *'move the checkout itself'*) pass 'and a STALE: sentence that has the parent ask first is reported' ;;
    *) fail 'a STALE: sentence that has the parent ask first is reported' 'the check passed it' ;;
esac
case $(stale_arm "$(printf '%s' "$stale_good" | sed 's/`.claude\/`, //')") in
    *'make the move wait'*) pass 'and a STALE: sentence that drops a path of the limit is reported' ;;
    *) fail 'a STALE: sentence that drops a path of the limit is reported' 'the check passed it' ;;
esac
case $(stale_arm "$stale_good") in
    '') pass 'and a STALE: sentence that holds every part passes' ;;
    *) fail 'a STALE: sentence that holds every part passes' "reported: \`$(stale_arm "$stale_good")\`" ;;
esac

# --- 16. a one-line lesson of a run is applied, and not only recorded --------

# A run's intake line whose whole remedy is a line in an agent file, the run
# policy, a command or a run script reached the obligation register and never
# the file it would fix: five records held about nine such lines (#1483). Two
# halves hold the mechanism. The product owner's `## Intake` tries an `Apply.`
# ruling before `Fold.`, names the five paths it covers, and checks the line on
# the current tree as Record does. The loop in next-run.md has a step after the
# end-of-run product-owner pass that starts the loop script with `none` for the
# APPLY lines and sends what it could not apply to a process obligation record.
printf '\n# a one-line lesson is ruled Apply and applied by one end-of-run pull request\n'
# Prints the line number under `## Intake` of the first item whose bold lead is
# the second argument, or nothing.
intake_item_line() {
    awk -v lead="**$2.**" '/^## / { inside = ($0 == "## Intake") ; next }
        inside && index($0, lead) { print NR; exit }' "$1"
}
# Prints why the Apply ruling fails the requirement, or nothing when it holds.
apply_misses() {
    at=$(intake_item_line "$1" Apply)
    if [ -z "$at" ]; then
        printf 'no item under ## Intake has the bold lead Apply.' ; return
    fi
    fold_at=$(intake_item_line "$1" Fold)
    if [ -n "$fold_at" ] && [ "$fold_at" -lt "$at" ]; then
        printf 'the Apply ruling is not tried before Fold' ; return
    fi
    item=$(sed -n "${at}p" "$1")
    for path in .claude/agents/ .claude/skills/hw-run-policy/ .claude/skills/hw-run-parent/ .claude/commands/ tools/run/; do
        case $item in
            *"\`$path\`"*) ;;
            *) printf 'the Apply ruling does not name the path %s' "$path" ; return ;;
        esac
    done
    clauses=$(printf '%s\n' "$item" | sed 's/\. /.\n/g; s/: /:\n/g; s/; /;\n/g; s/, and /,\nand /g')
    if ! printf '%s\n' "$clauses" | grep -iw 'tree' | grep -qiwE 'opens?|reads?|confirms?|checks?|verify|verifies'; then
        printf 'the Apply ruling does not check the line against the tree' ; return
    fi
}
# Prints why the loop has no end-of-run lessons step, or nothing when it has.
# The step is a numbered item under `## The loop` after the one that dispatches
# `headwater-product-owner` at the end, and it starts
# `tools/run/iterate.sh` with `none`, and it names the APPLY lines and an obligation record for what it could not apply.
lessons_step_misses() {
    step=$(awk '/^## / { inside = ($0 == "## The loop") ; next }
        inside && /^[0-9]+\. / && index($0, "`headwater-product-owner`") && index($0, "at the end") { po = 1 ; next }
        inside && po && /^[0-9]+\. / && index($0, "tools/run/iterate.sh start <run> none") && index($0, "APPLY") { print ; exit }' "$1")
    if [ -z "$step" ]; then
        printf 'no step of ## The loop after the end-of-run product-owner pass starts the loop script for the APPLY lines' ; return
    fi
    if ! printf '%s\n' "$step" | grep -qiE 'could not apply|cannot apply'; then
        printf 'the lessons step does not say where a line it could not apply goes' ; return
    fi
    if ! printf '%s\n' "$step" | grep -qiw 'obligation'; then
        printf 'the lessons step does not send a line it could not apply to an obligation record'
    fi
}
why=$(apply_misses "$agents/headwater-product-owner.md")
if [ -z "$why" ]; then
    pass 'the Apply ruling is tried first, names its paths and checks the tree'
else
    fail 'the Apply ruling is tried first, names its paths and checks the tree' "$why"
fi
why=$(lessons_step_misses "$commands/next-run.md")
if [ -z "$why" ]; then
    pass 'and next-run.md starts one loop for the APPLY lines after the last product-owner pass'
else
    fail 'next-run.md starts one loop for the APPLY lines after the last product-owner pass' "$why"
fi
# The arms, each a scratch file.
apply_ok='1. **Apply.** The whole remedy is a line in `.claude/agents/`, `.claude/skills/hw-run-policy/`, `.claude/skills/hw-run-parent/`, `.claude/commands/` or `tools/run/`. Confirm the finding on the current tree first.'
apply_arm() {
    printf '## Intake\n\n%s\n\n## Report\n' "$1" > "$scratch/apply.md"
    apply_misses "$scratch/apply.md"
}
why=$(apply_arm "$apply_ok
2. **Fold.** An open issue covers it.")
if [ -z "$why" ]; then
    pass 'and an Apply ruling ahead of Fold holds'
else
    fail 'an Apply ruling ahead of Fold holds' "$why"
fi
why=$(apply_arm "1. **Fold.** An open issue covers it.
2. **Record.** No reader.
${apply_ok#1. }")
case "$why" in
    *'before Fold'*) pass 'and an Apply ruling after Record is reported' ;;
    *) fail 'an Apply ruling after Record is reported' "reported: \`$why\`" ;;
esac
why=$(apply_arm '1. **Fold.** An open issue covers it.')
case "$why" in
    *'no item'*) pass 'and an Intake section with no Apply item is reported' ;;
    *) fail 'an Intake section with no Apply item is reported' "reported: \`$why\`" ;;
esac
why=$(apply_arm '1. **Apply.** The whole remedy is a line in `.claude/agents/`, `.claude/commands/` or `tools/run/`. Confirm the finding on the current tree first.')
case "$why" in
    *'hw-run-policy'*) pass 'and an Apply ruling that leaves out the run policy is reported' ;;
    *) fail 'an Apply ruling that leaves out the run policy is reported' "reported: \`$why\`" ;;
esac
why=$(apply_arm "$(printf '%s' "$apply_ok" | sed 's/`\.claude\/skills\/hw-run-parent\/`, //')")
case "$why" in
    *'hw-run-parent'*) pass 'and an Apply ruling that leaves out hw-run-parent is reported' ;;
    *) fail 'an Apply ruling that leaves out hw-run-parent is reported' "reported: \`$why\`" ;;
esac
why=$(apply_arm '1. **Apply.** The whole remedy is a line in `.claude/agents/`, `.claude/skills/hw-run-policy/`, `.claude/skills/hw-run-parent/`, `.claude/commands/` or `tools/run/`. Write `APPLY` beside it.')
case "$why" in
    *'against the tree'*) pass 'and an Apply ruling that does not check the tree is reported' ;;
    *) fail 'an Apply ruling that does not check the tree is reported' "reported: \`$why\`" ;;
esac
step_po='6. **Every fifth merge, and at the end**, dispatch `headwater-product-owner`.'
step_ok='7. **After that pass**, run `tools/run/iterate.sh start <run> none` for the `APPLY` lines. A line it could not apply goes to a process obligation record.'
step_arm() {
    printf '## The loop\n\n%s\n\n## The veto\n' "$1" > "$scratch/loop.md"
    lessons_step_misses "$scratch/loop.md"
}
why=$(step_arm "$step_po
$step_ok")
if [ -z "$why" ]; then
    pass 'and a lessons step after the last product-owner pass holds'
else
    fail 'a lessons step after the last product-owner pass holds' "$why"
fi
why=$(step_arm "$step_po")
case "$why" in
    *'no step'*) pass 'and a loop with no lessons step is reported' ;;
    *) fail 'a loop with no lessons step is reported' "reported: \`$why\`" ;;
esac
why=$(step_arm "$step_ok
$step_po")
case "$why" in
    *'no step'*) pass 'and a lessons step before the last product-owner pass is reported' ;;
    *) fail 'a lessons step before the last product-owner pass is reported' "reported: \`$why\`" ;;
esac
why=$(step_arm "$step_po
7. **After that pass**, run \`tools/run/iterate.sh start <run> none\` for the \`APPLY\` lines.")
case "$why" in
    *'could not apply'*) pass 'and a lessons step that loses what it could not apply is reported' ;;
    *) fail 'a lessons step that loses what it could not apply is reported' "reported: \`$why\`" ;;
esac
# A lessons step under a heading other than The loop is not read.
printf '## The loop\n\n%s\n\n## Stop\n\n%s\n' "$step_po" "$step_ok" > "$scratch/loop.md"
case $(lessons_step_misses "$scratch/loop.md") in
    *'no step'*) pass 'and a lessons step outside ## The loop is not read' ;;
    *) fail 'a lessons step outside ## The loop is not read' 'it was read' ;;
esac

# --- 17. a paid experiment never enters the build-order loop -----------------

# The first paid try of the tuning round (#1777) was queued by `/next-run` and
# mapped onto the loop agent and its builder: 14 agents and 632 turns bought
# two decisions, launch and not kept (HW-PD-0025). A paid try now runs under
# its own command. Three files hold that: the queue never takes an issue
# labeled `paid-experiment` and names it on an `EXPERIMENT:` line, the product
# owner owns the label, and the command names no stage of the loop (adjudicate,
# iterate, build, verify, integrate) and no
# verb that `tools/probe/try.sh` does not state in its header.
printf '\n# a paid experiment never enters the build-order loop\n'
# The verbs `tools/probe/try.sh` states, one per line, read from its header.
try_verbs() {
    sed -n 's/^#     sh tools\/probe\/try\.sh \([a-z][a-z]*\).*/\1/p' "$1"
}
# The sentences of a file, one per line. A check reads one sentence, because a
# paragraph that names the label also says "never" and "not" about other work.
sentences() {
    tr '\n' ' ' < "$1" | sed 's/\([.!?]\) /\1\n/g'
}
# Prints why the queue agent lets a paid experiment in, or nothing.
queue_paid_misses() {
    if ! sentences "$1" | grep -F '`paid-experiment`' | grep -qiE 'never (be )?queued|is not queued|never queues'; then
        printf 'no sentence keeps an issue labeled paid-experiment out of the queue' ; return
    fi
    # The exclusion holds no exception: a sentence that says "never queued,
    # except ..." or "unless ..." queues the label in the case it names.
    if sentences "$1" | grep -F '`paid-experiment`' | grep -iE 'never (be )?queued|is not queued|never queues' | grep -qiwE 'except|unless|but|save'; then
        printf 'the sentence that keeps paid-experiment out of the queue names an exception' ; return
    fi
    if ! grep -qE '^    EXPERIMENT: ' "$1"; then
        printf 'the report block has no EXPERIMENT: line'
    fi
}
# Prints why the product owner does not own the label, or nothing.
owner_label_misses() {
    if ! sed -n '/^---$/,/^---$/p' "$1" | grep -E '^description:' | grep -qF '`paid-experiment`'; then
        printf 'the description does not name paid-experiment among the labels it owns' ; return
    fi
    # The description says it owns the label, and the writes list is how it
    # applies it: a misspelled write applies another label.
    if ! grep -qE '^    gh issue edit <N> --repo headwater-ai/headwater --add-label paid-experiment$' "$1"; then
        printf 'the writes list has no gh issue edit line that adds the label paid-experiment'
    fi
}
# Prints why the command lets a paid try into the loop, or nothing. The second
# argument is the try.sh whose header states the verbs.
command_paid_misses() {
    if [ ! -f "$1" ]; then
        printf 'the command does not exist' ; return
    fi
    if grep -qE '(hw-(adjudicate|iterate|build|verify|integrate)|iterate\.sh)' "$1"; then
        printf 'the command names a build-order stage: %s' "$(grep -oE '(hw-(adjudicate|iterate|build|verify|integrate)|iterate\.sh)' "$1" | sort -u | tr '\n' ' ')" ; return
    fi
    verbs=$(try_verbs "$2")
    if [ -z "$verbs" ]; then
        printf 'the header of try.sh states no verb' ; return
    fi
    named=$(grep -oE 'try\.sh [a-z]+' "$1" | sed 's/^try\.sh //' | sort -u)
    if [ -z "$named" ]; then
        printf 'the command names no try.sh verb' ; return
    fi
    for verb in $named; do
        printf '%s\n' "$verbs" | grep -qx "$verb" || { printf 'the command names try.sh %s, which the header does not state' "$verb" ; return ; }
    done
    if ! sentences "$1" | grep -F '/next-run' | grep -qiE 'never[^.]*/next-run'; then
        printf 'the command does not say that it never runs inside /next-run'
    fi
}
paid_command="$commands/next-experiment.md"
paid_try="$root/tools/probe/try.sh"
why=$(queue_paid_misses "$agents/hw-queue.md")
if [ -z "$why" ]; then
    pass 'hw-queue.md never queues a paid experiment and names it on an EXPERIMENT: line'
else
    fail 'hw-queue.md never queues a paid experiment and names it on an EXPERIMENT: line' "$why"
fi
why=$(owner_label_misses "$agents/headwater-product-owner.md")
if [ -z "$why" ]; then
    pass 'and headwater-product-owner.md owns the paid-experiment label'
else
    fail 'headwater-product-owner.md owns the paid-experiment label' "$why"
fi
why=$(command_paid_misses "$paid_command" "$paid_try")
if [ -z "$why" ]; then
    pass "and next-experiment.md names no build-order stage, only the $(try_verbs "$paid_try" | wc -l | tr -d ' ') verbs of try.sh, and never runs inside /next-run"
else
    fail 'next-experiment.md stays out of the build-order loop' "$why"
fi
# The five arms, each a scratch copy of a real file with one thing taken out
# or put in.
grep -vF '`paid-experiment`' "$agents/hw-queue.md" > "$scratch/queue-a.md"
case $(queue_paid_misses "$scratch/queue-a.md") in
    *'out of the queue'*) pass 'and a queue agent that no longer keeps paid-experiment out is reported' ;;
    *) fail 'a queue agent that no longer keeps paid-experiment out is reported' 'it was not' ;;
esac
# The label named in a sentence that queues it, in a paragraph that says
# "never" and "not" about other issues, is still reported.
sed 's/`paid-experiment` is never queued/`paid-experiment` is queued first/' "$agents/hw-queue.md" > "$scratch/queue-g.md"
case $(queue_paid_misses "$scratch/queue-g.md") in
    *'out of the queue'*) pass 'and a queue agent that queues paid-experiment beside another never is reported' ;;
    *) fail 'a queue agent that queues paid-experiment beside another never is reported' 'it was not' ;;
esac
grep -vE '^    EXPERIMENT: ' "$agents/hw-queue.md" > "$scratch/queue-b.md"
case $(queue_paid_misses "$scratch/queue-b.md") in
    *'EXPERIMENT:'*) pass 'and a report block with no EXPERIMENT: line is reported' ;;
    *) fail 'a report block with no EXPERIMENT: line is reported' 'it was not' ;;
esac
sed '/^description:/s/`paid-experiment`/the label/' "$agents/headwater-product-owner.md" > "$scratch/owner-c.md"
case $(owner_label_misses "$scratch/owner-c.md") in
    *'paid-experiment'*) pass 'and a product owner that does not own the label is reported' ;;
    *) fail 'a product owner that does not own the label is reported' 'it was not' ;;
esac
sed 's/--add-label paid-experiment/--add-label paid_experiment/' "$agents/headwater-product-owner.md" > "$scratch/owner-i.md"
case $(owner_label_misses "$scratch/owner-i.md") in
    *'writes list'*) pass 'and a product owner whose write adds a misspelled label is reported' ;;
    *) fail 'a product owner whose write adds a misspelled label is reported' 'it was not' ;;
esac
sed 's/`paid-experiment` is never queued, because/`paid-experiment` is never queued, except when the owner is away, when it is queued, because/' "$agents/hw-queue.md" > "$scratch/queue-j.md"
case $(queue_paid_misses "$scratch/queue-j.md") in
    *'names an exception'*) pass 'and a queue sentence that names an exception to the exclusion is reported' ;;
    *) fail 'a queue sentence that names an exception to the exclusion is reported' 'it was not' ;;
esac
if [ -f "$paid_command" ]; then
    { cat "$paid_command" ; printf '\nThen dispatch `hw-build`.\n' ; } > "$scratch/command-d.md"
    case $(command_paid_misses "$scratch/command-d.md" "$paid_try") in
        *'build-order stage'*) pass 'and a command that names hw-build is reported' ;;
        *) fail 'a command that names hw-build is reported' 'it was not' ;;
    esac
    { cat "$paid_command" ; printf '\nRun `sh tools/probe/try.sh launchall <root>`.\n' ; } > "$scratch/command-e.md"
    case $(command_paid_misses "$scratch/command-e.md" "$paid_try") in
        *'try.sh launchall'*) pass 'and a command that names a verb try.sh does not state is reported' ;;
        *) fail 'a command that names a verb try.sh does not state is reported' 'it was not' ;;
    esac
    grep -vF '/next-run' "$paid_command" > "$scratch/command-f.md"
    case $(command_paid_misses "$scratch/command-f.md" "$paid_try") in
        *'/next-run'*) pass 'and a command that does not keep out of /next-run is reported' ;;
        *) fail 'a command that does not keep out of /next-run is reported' 'it was not' ;;
    esac
    # A "never" elsewhere in the same paragraph does not stand for this one.
    sed 's/never inside `\/next-run`/also inside `\/next-run`/' "$paid_command" > "$scratch/command-h.md"
    case $(command_paid_misses "$scratch/command-h.md" "$paid_try") in
        *'/next-run'*) pass 'and a command that runs inside /next-run beside another never is reported' ;;
        *) fail 'a command that runs inside /next-run beside another never is reported' 'it was not' ;;
    esac
else
    fail 'the arms on next-experiment.md run' 'the command does not exist'
fi

# --- 18. the applied lessons of run 20261122-0114 keep their operative words --

# Lessons of run 20261122-0114 were remedies of one sentence each in an agent
# definition or in the run policy. `tools/run/iterate-fixtures.sh` holds the two
# that the loop script obeys: an answered veto goes to a verify (#1986), and a
# returned block is kept on disk once (#1969). Nothing else reads those sentences,
# so a later edit that drops one fails silently and the run repeats the
# defect: a title still said Closes on a
# Refs slice and closed the issue (PR #2065), and the first session's
# fast-forward went unstated (#1997). One row each, in the shape of the upkeep
# rows above.
lesson_rows='agents/hw-integrate.md@F@On a `merge-refs` ruling, a title that still says `Closes #N` or `Fixes #N` is a `LEFT` line
agents/hw-integrate.md@F@`sh tools/run/run-dir.sh start` runs it for the first session
skills/hw-run-parent/SKILL.md@F@which `run-dir.sh start` runs for the first session'
lesson_lost() {
    printf '%s\n' "$lesson_rows" | while IFS='@' read -r path mode phrase; do
        grep -q"$mode"F -- "$phrase" "$1/$path" || printf '%s: %s\n' "$path" "$phrase"
    done
}
printf '\n# the applied lessons of run 20261122-0114 keep their operative words\n'
lost=$(lesson_lost "$root/.claude")
if [ -z "$lost" ]; then
    pass "each of the $(printf '%s\n' "$lesson_rows" | wc -l | tr -d ' ') applied lessons is stated"
else
    fail 'each applied lesson of run 20261122-0114 is stated' "lost: $lost"
fi
# Its refusal arm: an integrator that merges a stale title is reported.
mkdir -p "$scratch/lessons/agents" "$scratch/lessons/skills/hw-run-policy" "$scratch/lessons/skills/hw-run-parent"
cp "$skills/hw-run-policy/SKILL.md" "$scratch/lessons/skills/hw-run-policy/"
cp "$skills/hw-run-parent/SKILL.md" "$scratch/lessons/skills/hw-run-parent/"
sed 's/or `Fixes #N` is a `LEFT` line/or `Fixes #N` is merged as it is/' "$agents/hw-integrate.md" > "$scratch/lessons/agents/hw-integrate.md"
lost=$(lesson_lost "$scratch/lessons")
case $lost in
    'agents/hw-integrate.md: On a `merge-refs` ruling, a title that still says'*) pass 'and an integrator that merges a stale title is reported' ;;
    *) fail 'an integrator that merges a stale title is reported' "reported: \`$lost\`" ;;
esac

# The lines of run 20261223-0201 that are a sentence of prose, one row each.
# Case 15 holds the `STALE:` bullet of the same run, and the suites of the run
# tools hold the lines that are code.
lesson_rows='agents/hw-queue.md@F@one labeled `prioritise` sorts above the rest, because the owner put throughput work ahead of feature work
agents/hw-adjudicate.md@F@also names the line ratchet, `MAIN_RS_LINES` in `engine/crates/cli/tests/verbs.rs`
agents/hw-adjudicate.md@F@only after you read `tools_suites` in `tools/ci/merge-gate-fixtures.sh`
agents/hw-adjudicate.md@F@its row in `the_scope_of_every_rule_comes_from_the_trait_that_binds_it`
agents/hw-adjudicate.md@F@A new decision record that declares `governs` edges also writes
agents/headwater-product-owner.md@F@run `sh tools/repo/obligation-register-fixtures.sh` before you open the pull request
agents/hw-verify.md@F@never a unit table under `src/`, because `tools/run/cases-only.sh` refuses that path
agents/hw-verify.md@F@Four suites are CI steps that run after the merge alone
agents/hw-verify.md@F@Before a scenario calls `run-dir.sh start`, set `HW_RUN_CHECKOUT` to a scratch clone, never to a worktree of this repository
agents/hw-verify.md@F@because `start` moves the main checkout of the repository that it names, and the default is this one
../tools/run/copilot-dispatch.sh@F@Your scratch directory is the path on the `scratch:` line of the dispatch
../tools/run/copilot-next-run.md@F@The scratch directory is the path on the `scratch:` line of the dispatch.
agents/hw-build.md@F@take a local branch of another name, start it from `origin/<branch>` where that branch has commits
agents/hw-build.md@F@Commit your tests before you mutate
agents/hw-build.md@F@A script of mutants that a time limit stops skips its last restore
skills/hw-run-parent/SKILL.md@F@with `run_in_background: true` and a `timeout` of 3600000
skills/hw-run-policy/SKILL.md@F@run `git fetch origin` as `timeout 120 git fetch origin`
skills/hw-run-policy/SKILL.md@F@A test of what the engine does outside a repository runs in a
skills/hw-run-parent/SKILL.md@F@footprint=<a,b> attacks=<headings>`, which keeps the attacks
agents/hw-integrate.md@F@The parent also runs it after a merge
agents/hw-build.md@F@Your scratch directory is the path on the `scratch:` line of your dispatch
skills/hw-run-policy/SKILL.md@F@ directory, and it stays there** (owner, 2026-12-26
skills/hw-run-policy/SKILL.md@F@Never empty a directory to use it again: leave each one, and name it in your report.
skills/hw-run-policy/SKILL.md@F@delete nothing recursively through a variable, through a glob or after a `cd`
skills/hw-run-policy/SKILL.md@F@Run no `git clean` in any form, a dry run included, and no `git reset --hard`
skills/hw-run-policy/SKILL.md@F@Change no remote and no tag of the shared repository, pipe no downloaded script to a shell
skills/hw-run-policy/SKILL.md@F@list no process with its full arguments
skills/hw-run-policy/SKILL.md@F@Report a refused command, and never reword it to get it through
skills/hw-run-policy/SKILL.md@F@does not cover a test script that deletes the scratch directory it made itself, where the script checks the path first
skills/hw-run-policy/SKILL.md@F@A suite that deletes on a variable and does not check the path is outside this exception
agents/hw-verify.md@F@and set `HEADWATER_RUN_ROOT` to a scratch directory, without which `start` writes a run directory in the shared repository
skills/hw-run-policy/SKILL.md@F@ -d -p /mnt/build`, and not under `/tmp`
skills/hw-run-policy/SKILL.md@F@ -d -p /mnt/build` directory, and it stays there
skills/hw-run-policy/SKILL.md@F@Give a long background job a `timeout` of at least 1800000
agents/hw-build.md@F@write the remainder as one line of intake for `headwater-product-owner`, which files it
agents/hw-build.md@F@In a Copilot round no script makes it
agents/hw-verify.md@F@In a Copilot round no script makes it
agents/headwater-product-owner.md@F@When that pull request closes unmerged, put `| APPLY` back
agents/hw-adjudicate.md@F@name for each new file under `tools/` the document that takes a `governs` edge onto it'
printf '\n# the applied lessons of run 20261223-0201 keep their operative words\n'
lost=$(lesson_lost "$root/.claude")
if [ -z "$lost" ]; then
    pass "each of the $(printf '%s\n' "$lesson_rows" | wc -l | tr -d ' ') applied lessons is stated"
else
    fail 'each applied lesson of run 20261223-0201 is stated' "lost: $lost"
fi
# The builder is told to file nothing, as the filing rule of the run policy says.
if grep -qF 'file the remainder' "$agents/hw-build.md"; then
    fail 'the builder files no remainder of a split' 'hw-build.md says that it does'
else
    pass 'the builder files no remainder of a split'
fi
# A Copilot prompt names one scratch directory: the one of the `scratch:` line
# of its dispatch, or `<run>/tmp/<tag>` where the dispatch has no such line.
mkdir -p "$scratch/copilot/bin" "$scratch/copilot/run"
printf '#!/bin/sh\necho done\n' > "$scratch/copilot/bin/copilot"
chmod +x "$scratch/copilot/bin/copilot"
printf 'issue:        9\nscratch:      %s/\n' "$scratch/copilot/issue-9" > "$scratch/copilot/with"
printf 'issue:        9\n' > "$scratch/copilot/without"
copilot_scratch() { # TAG DISPATCH: the path that the preamble of the prompt states
    PATH="$scratch/copilot/bin:$PATH" sh "$root/tools/run/copilot-dispatch.sh" dispatch build "$scratch/copilot/run" "$1" "$2" > /dev/null 2>&1
    sed -n 's/^Your scratch directory is `\(.*\)`[.]$/\1/p' "$scratch/copilot/run/prompts/$1.md"
}
said=$(copilot_scratch with "$scratch/copilot/with")
if [ "$said" = "$scratch/copilot/issue-9/" ] && [ -d "$scratch/copilot/issue-9" ]; then
    pass 'a Copilot prompt names the scratch directory of its dispatch, which exists'
else
    fail 'a Copilot prompt names the scratch directory of its dispatch' "it names \`$said\`"
fi
said=$(copilot_scratch without "$scratch/copilot/without")
if [ "$said" = "$scratch/copilot/run/tmp/without" ] && [ -d "$said" ]; then
    pass 'and the one of the run where the dispatch names none'
else
    fail 'a Copilot prompt names the scratch directory of the run' "it names \`$said\`"
fi

# --- 19. each rule of the run policy has one home, and each home its loaders --

# Every stage paid for the whole run policy at 36,666 bytes, and half of it was
# the parent's alone (#2876). The page is now five homes. `hw-run-policy` holds
# what two or more stages obey, and every stage invokes it. `hw-run-parent`
# holds what the parent alone obeys, and no stage invokes it. A section
# `## The environment of a <act>` in three definitions holds what that stage
# alone obeys. A rule put back into the shared page is paid for by every stage
# again, and a rule left in two homes is a rule that one of them will state
# wrongly ([HW-PD-0001]). Three readings hold the split:
#
#   loaders    the two commands name both skills, every `hw-*` definition
#              invokes `hw-run-policy`, and none invokes `hw-run-parent`.
#   copies     each sentence of 40 characters or more of a home is in no other
#              Markdown file under .claude/agents, .claude/commands or
#              .claude/skills, and once in its own. Case, `*` and the `../` of
#              a link are taken out first, because a copy between a skill and a
#              definition changes the depth of its links. The doctrine block of
#              next-run.md is not read: it is a copy on purpose (HW-PD-0006).
#   placement  one row or more for each bullet of the five homes: its home and a
#              phrase of it, so that a move in either direction is reported. The
#              one bullet with no row is the last of hw-run-policy, because the
#              doctrine states it too. Three rows name a sentence of a definition
#              outside its environment section, because the ruling behind it is
#              the parent's and the act is the stage's. The last
#              row holds a pointer from the command to the page of the parent.
#
# None of the three reads meaning, so a paraphrase in a second home passes.
printf '\n# each rule of the run policy has one home, and each home has its loaders\n'
home_rules='skills/hw-run-policy/SKILL.md|**No agent of a run files an issue, the parent included, and only the product owner files one.**
skills/hw-run-policy/SKILL.md|**Never run a generating verb against a checkout another session is merging into.**
skills/hw-run-policy/SKILL.md|Read and write a single issue through `sh tools/run/gh-issue.sh`
skills/hw-run-policy/SKILL.md|no stage moves the shared checkout
skills/hw-run-policy/SKILL.md|Worktree isolation refuses heredocs, compound shell
skills/hw-run-policy/SKILL.md|`Write` is refused in the shared checkout and `EnterWorktree` is refused from a subagent
skills/hw-run-policy/SKILL.md|**SSH to github.com can hang while HTTPS answers**
skills/hw-run-policy/SKILL.md|**A test of what the engine does outside a repository runs in a
skills/hw-run-policy/SKILL.md|directory, and it stays there** (owner, 2026-12-26
skills/hw-run-policy/SKILL.md|`core.hooksPath` reads as an absolute path after any `EnterWorktree`
skills/hw-run-policy/SKILL.md|**Every cargo command of a run goes through `sh tools/hw-cargo`**
skills/hw-run-policy/SKILL.md|A stage waits with it: the line is not a hang
skills/hw-run-policy/SKILL.md|**Never pipe a gate.**
skills/hw-run-policy/SKILL.md|**Never merge stderr into stdout on an invariant test.**
skills/hw-run-policy/SKILL.md|**A test of the engine re-resolves the lock.**
skills/hw-run-policy/SKILL.md|is an `sccache` hit rather than a defect
skills/hw-run-policy/SKILL.md|**`cargo clean -p <crate>` is profile-scoped.**
skills/hw-run-policy/SKILL.md|Never navigate from rust-analyzer
skills/hw-run-policy/SKILL.md|**A slot held by a process with no build behind it is yours to free.**
skills/hw-run-policy/SKILL.md|**Wait by blocking in the foreground, never by polling and never by ending your turn.**
skills/hw-run-policy/SKILL.md|**A report is the fixed block and nothing before it.**
skills/hw-run-policy/SKILL.md|**Backgrounding a job is half a decision
skills/hw-run-policy/SKILL.md|**Redirect a build or a check to files and read the tail**
skills/hw-run-policy/SKILL.md|**Ask an API for the field, never the record.**
skills/hw-run-policy/SKILL.md|**Find the files before the lines, and read a range, never a source file.**
skills/hw-run-policy/SKILL.md|**Never read a whole specification part.**
skills/hw-run-policy/SKILL.md|**Do not run the same command twice**
skills/hw-run-policy/SKILL.md|**Prefer `Edit` to `Write` on a file that exists**
skills/hw-run-parent/SKILL.md|the human hears of it only when a redirect changes milestone order or a decision needs an owner
skills/hw-run-parent/SKILL.md|**Refusal has three kinds, and the parent rules on the kind.**
skills/hw-run-parent/SKILL.md|so the parent adjudicates the next slice as a slot frees
skills/hw-run-parent/SKILL.md|Re-measure a blocker before inheriting it.
skills/hw-run-parent/SKILL.md|leave the epic open, and move on without manufacturing work
skills/hw-run-policy/SKILL.md|closes a finished milestone, moves a misfiled issue, writes the priority labels
skills/hw-run-policy/SKILL.md|**No agent answers a question in the owner
skills/hw-run-policy/SKILL.md|is passed over without an `OWNER` line or a recorded deferral
skills/hw-run-parent/SKILL.md|capped at three per iteration**, past which one obligation record lists the rest
skills/hw-run-parent/SKILL.md|The parent puts every block to the owner before it fills the first slot
skills/hw-run-parent/SKILL.md|**After the first slot is filled, the parent asks nothing until nothing is in flight.**
skills/hw-run-parent/SKILL.md|Rule it `open` with `run-dir.sh rule` once its blocker merges
skills/hw-run-parent/SKILL.md|the parent asks the owner whether to cut the release
skills/hw-run-parent/SKILL.md|The parent writes `parent` in the `<stage>` field
skills/hw-run-parent/SKILL.md|the parent starts the next loop with the fix first
skills/hw-run-parent/SKILL.md|**An agent that dies is resumed by its id, never replaced.**
skills/hw-run-parent/SKILL.md|**A parent restarts every few merges, and drains to zero first**
skills/hw-run-parent/SKILL.md|**The first session starts the loop of sessions, and nothing else does.**
skills/hw-run-parent/SKILL.md|The parent writes `ruled-merge` when it rules a merge.
skills/hw-run-parent/SKILL.md|run `run-dir.sh veto <run> <issue> <veto file>` before you start the loop again
skills/hw-run-parent/SKILL.md|is a check that `main` fails, and it is not a round.**
skills/hw-run-parent/SKILL.md|**Two issues are adjudicated ahead of a slot, and no more**
skills/hw-run-parent/SKILL.md|Start no new stage: dispatch no adjudicate and no integrator, and start no loop.
skills/hw-run-parent/SKILL.md|Record a `BUILD` report that arrives in drain with `hold` and not with `accept`
skills/hw-run-parent/SKILL.md|fill no slot until the main checkout is level with `origin/main`
skills/hw-run-parent/SKILL.md|runs `run-dir.sh session <run>` first, so the review hook knows it
skills/hw-run-parent/SKILL.md|**Wait for a loop in the background, and end your turn.**
skills/hw-run-parent/SKILL.md|The parent never writes a `mode=` of its own.
skills/hw-run-parent/SKILL.md|No agent changes a mode, a rule or a settings file.
skills/hw-run-parent/SKILL.md|check the board after every resume
skills/hw-run-parent/SKILL.md|**The loop for one issue runs below the parent, and the parent never reads a build branch.**
skills/hw-run-parent/SKILL.md|**Coordination is a claim on the board or a create-only file
skills/hw-run-parent/SKILL.md|with `tools/run/fast-forward-main.sh`, which `run-dir.sh start` runs for the first session
skills/hw-run-parent/SKILL.md|reaches the run directory only through `sh tools/run/run-dir.sh` subcommands
skills/hw-run-parent/SKILL.md|**No bound is set on the length of a build agent, and a builder past 200 turns goes on.**
agents/hw-build.md|never a hand-typed `gh project` call
agents/hw-build.md|**Run clippy only through `sh tools/engine/clippy.sh`, and only the gate of a build runs it.**
agents/hw-build.md|**Rebuild the engine after a rebase or a merge, before `headwater generate` or `headwater check`.**
agents/hw-build.md|open a standalone fix-forward pull request from `origin/main`
agents/hw-build.md|When your dispatch has a `fix-first:` line
skills/hw-run-parent/SKILL.md|on a line `fix-first: <the fix>` that it appends to the dispatch file
agents/hw-build.md|a temp-dir helper keyed on the pid alone races
agents/hw-verify.md|two verifiers on the one `verify` slot share its target directory
agents/hw-verify.md|seven of them took the root volume to 96%
agents/hw-verify.md|so `df -h /` does not measure it
agents/hw-integrate.md|Every wait before a merge is `sh tools/run/integrate.sh ready <PR> <sha>`, and every wait after one is
agents/hw-integrate.md|A skipped or pending required check is not a success.
agents/hw-integrate.md|**You never push a tag.**
agents/hw-adjudicate.md|OWNER (<date>) #<N>:
commands/next-run.md|and `BLOCKED` as `hw-run-parent` says'
# Prints each rule that its home lost or that a second file states, in
# the Markdown under the given .claude directory, or nothing.
home_misplaced() {
    dot=$1
    list=$(find "$dot/agents" "$dot/commands" "$dot/skills" -name '*.md' -type f | sort)
    printf '%s\n' "$home_rules" | while IFS='|' read -r owner phrase; do
        grep -qF -- "$phrase" "$dot/$owner" 2>/dev/null || printf '%s no longer states: %s; ' "$owner" "$phrase"
        for f in $list; do
            [ "$f" = "$dot/$owner" ] && continue
            grep -qiF -- "$phrase" "$f" && printf '%s states it too: %s; ' "${f#"$dot"/}" "$phrase"
        done
    done
}
# Prints each sentence of a home that has a second copy, or nothing. A home
# that is absent or empty is printed too, because it has no sentence to read.
home_copies() {
    (cd "$1" && find agents commands skills -name '*.md' -type f | sort | tr '\n' '\0' | xargs -0 awk '
        function plain(s) { s = tolower(s); gsub(/[*]/, "", s); gsub(/([.][.]\/)+/, "", s); return s }
        # How many times s is in t.
        function times(t, s,   n, i) { n = 0; while ((i = index(t, s)) > 0) { n++; t = substr(t, i + length(s)) } return n }
        FNR == 1 { section = 0; doctrine = 0; files[++count] = FILENAME }
        FILENAME == "commands/next-run.md" && /^<!-- doctrine -->$/ { doctrine = 1 }
        /^<!-- \/doctrine -->$/ { doctrine = 0; next }
        doctrine { next }
        { text[FILENAME] = text[FILENAME] plain($0) "\n" }
        /^## / { section = ($0 ~ /^## The environment of a (build|verify|merge)$/) }
        FILENAME ~ /^skills\/hw-run-(policy|parent)\/SKILL[.]md$/ || (FILENAME ~ /^agents\/hw-(build|verify|integrate)[.]md$/ && section) {
            rest = plain($0); sub(/^ *- /, "", rest)
            while (rest != "") {
                if (match(rest, /[.?!][)]? /)) { one = substr(rest, 1, RSTART); rest = substr(rest, RSTART + RLENGTH) }
                else { one = rest; rest = "" }
                if (length(one) >= 40) { held[FILENAME]++; if (!((FILENAME, one) in seen)) { seen[FILENAME, one] = 1; home[++n] = FILENAME; said[n] = one } }
            }
        }
        END {
            split("skills/hw-run-policy/SKILL.md skills/hw-run-parent/SKILL.md agents/hw-build.md agents/hw-verify.md agents/hw-integrate.md", want, " ")
            for (i = 1; i <= 5; i++) if (!held[want[i]]) printf "%s holds no sentence of the run policy; ", want[i]
            for (i = 1; i <= n; i++) for (j = 1; j <= count; j++) {
                hits = times(text[files[j]], said[i])
                if (files[j] == home[i] && hits > 1) printf "%s states it %d times: %s; ", home[i], hits, said[i]
                if (files[j] != home[i] && hits > 0) printf "%s copies %s: %s; ", files[j], home[i], said[i]
            }
        }')
}
# Prints each loader that is missing or refused, or nothing.
home_loaders() {
    dot=$1
    grep -F 'at the start of every session' "$dot/commands/next-run.md" | grep -F 'Load the ' | grep -F '`hw-run-policy`' | grep -qF '`hw-run-parent`' ||
        printf 'commands/next-run.md does not load both skills at the start of every session; '
    grep -F 'skills carry the rest' "$dot/commands/next.md" | grep -F '`hw-run-policy`' | grep -qF '`hw-run-parent`' ||
        printf 'commands/next.md does not name both skills; '
    for f in "$dot"/agents/*.md; do
        case ${f##*/} in
            hw-*) grep -i 'invoke' "$f" | grep -qF '`hw-run-policy`' || printf 'agents/%s does not invoke hw-run-policy; ' "${f##*/}" ;;
        esac
        # Read one sentence at a time: a paragraph is one line, and a citation
        # of the parent skill beside another skill it loads is not a load.
        awk '{ n = split(tolower($0), s, /[.] /); for (i = 1; i <= n; i++) if (s[i] ~ /hw-run-parent/ && s[i] ~ /(^|[^a-z])(invoke|load)/) hit = 1 } END { exit !hit }' "$f" &&
            printf 'agents/%s loads hw-run-parent; ' "${f##*/}"
    done
}
home_row_count=$(printf '%s\n' "$home_rules" | wc -l | tr -d ' ')
why=$(home_loaders "$root/.claude")
if [ -z "$why" ]; then
    pass 'the parent loads both skills, and each stage loads hw-run-policy alone'
else
    fail 'the parent loads both skills, and each stage loads hw-run-policy alone' "$why"
fi
why=$(home_copies "$root/.claude")
if [ -z "$why" ]; then
    pass 'no sentence of the five homes has a second copy'
else
    fail 'no sentence of the five homes has a second copy' "$why"
fi
why=$(home_misplaced "$root/.claude")
if [ -z "$why" ]; then
    pass "the $home_row_count phrases of the run policy are each in their home and in no other file"
else
    fail 'each rule is in its home and in no other file' "$why"
fi
# The arms, each on a fresh copy of the Markdown under .claude/.
home_tree() {
    homes=$(mktemp -d "$scratch/homes.XXXXXX") || exit 1
    (cd "$root/.claude" && find agents commands skills -name '*.md' -type f) | while read -r f; do
        mkdir -p "$homes/$(dirname "$f")"
        cp "$root/.claude/$f" "$homes/$f"
    done
}
# Runs the reading named first on the current copy, and holds its answer
# against the words a report must carry. No words: the reading must be silent.
home_arm() {
    why=$("$1" "$homes")
    if [ -z "$2" ]; then
        if [ -z "$why" ]; then pass "$3"; else fail "$3" "reported: \`$why\`"; fi
        return
    fi
    case $why in *"$2"*) pass "$3" ;; *) fail "$3" "reported: \`$why\`" ;; esac
}
home_tree
grep -F '**A closed version milestone is a prompt, never a tag.**' "$root/.claude/skills/hw-run-parent/SKILL.md" >> "$homes/skills/hw-run-policy/SKILL.md"
home_arm home_misplaced 'skills/hw-run-policy/SKILL.md states it too: the parent asks the owner whether to cut the release' 'and a rule of the parent put back into hw-run-policy is reported'
home_arm home_copies 'skills/hw-run-policy/SKILL.md copies skills/hw-run-parent/SKILL.md' 'and each of its sentences is reported as a copy'
home_tree
printf '\nNote: never merge stderr into stdout on an invariant test. Read both.\n' >> "$homes/agents/hw-verify.md"
home_arm home_copies 'agents/hw-verify.md copies skills/hw-run-policy/SKILL.md: never merge stderr' 'and a sentence of hw-run-policy copied into hw-verify.md is reported'
home_tree
printf -- '\n- A direct `cargo` is throttled by nothing; the script'"'"'s header says what its slots and pooled target directories share.\n' >> "$homes/skills/hw-run-policy/SKILL.md"
home_arm home_copies 'skills/hw-run-policy/SKILL.md states it 2 times: a direct' 'and a sentence that one home states twice is reported'
home_tree
sed -n '/^## The environment of a merge$/,/^## What you never do$/p' "$agents/hw-integrate.md" | grep -F 'HW-PD-0036' | sed 's/](\.\.\/\.\.\/docs/](..\/..\/..\/docs/g' >> "$homes/skills/hw-verification-bar/SKILL.md"
home_arm home_copies '](docs/process/decisions/0036-a-release-is-cut' 'and a sentence copied from a definition into a skill, its links re-pointed, is reported'
home_tree
printf -- '\n- **NEVER PIPE A GATE.** Redirect it.\n' >> "$homes/skills/hw-run-parent/SKILL.md"
home_arm home_misplaced 'skills/hw-run-parent/SKILL.md states it too: **Never pipe a gate.**' 'and a rule of the stages copied into hw-run-parent in capitals is reported'
home_tree
printf '\nLoad the `hw-run-parent` skill at the start.\n' >> "$homes/agents/headwater-maintainer.md"
home_arm home_loaders 'agents/headwater-maintainer.md loads hw-run-parent' 'and an agent outside the build order that loads hw-run-parent is reported'
home_tree
printf '\nInvoke the `hw-run-parent` skill before you begin.\n' >> "$homes/agents/hw-queue.md"
home_arm home_loaders 'agents/hw-queue.md loads hw-run-parent' 'and a stage that invokes hw-run-parent is reported'
home_tree
printf '\nThe parent rules it, as `hw-run-parent` says. Invoke `headwater-orient` first.\n' >> "$homes/agents/hw-queue.md"
home_arm home_loaders '' 'and a stage that cites hw-run-parent and loads another skill passes'
home_tree
sed 's/ and `hw-run-parent` skills/ skill/' "$commands/next-run.md" > "$homes/commands/next-run.md"
home_arm home_loaders 'commands/next-run.md does not load both skills' 'and a parent that loads one skill is reported'
home_tree
sed 's/`hw-run-parent`/the parent skill/g' "$commands/next.md" > "$homes/commands/next.md"
home_arm home_loaders 'commands/next.md does not name both skills' 'and a /next that names one skill is reported'
home_tree
sed 's/Invoke `hw-run-policy` for the environment\.//' "$agents/hw-verify.md" > "$homes/agents/hw-verify.md"
home_arm home_loaders 'agents/hw-verify.md does not invoke hw-run-policy' 'and a stage that no longer invokes hw-run-policy is reported'
home_tree
grep -vF 'check the board after every resume' "$skills/hw-run-parent/SKILL.md" > "$homes/skills/hw-run-parent/SKILL.md"
home_arm home_misplaced 'skills/hw-run-parent/SKILL.md no longer states: check the board after every resume' 'and a rule that its home lost is reported'
home_tree
sed '/^## The environment of a verify$/,/^## What you never do$/{/^- /d;}' "$agents/hw-verify.md" > "$homes/agents/hw-verify.md"
home_arm home_copies 'agents/hw-verify.md holds no sentence of the run policy' 'and a definition whose section is empty is reported'
home_tree
printf -- '\n- **A new trap.** This sentence is stated here and in no other file of the harness.\n' >> "$homes/skills/hw-run-policy/SKILL.md"
home_arm home_copies '' 'and a new sentence in one home is no copy'
home_arm home_misplaced '' 'and it moves no rule'

# --- a defect below the bar ----------------------------------------------------

# HW-PD-0038: the verdict block carries each defect below the bar on a line of
# its own, and `run-dir.sh followups` reads that line by its name. The fields of
# the block, in order, are what the verifier copies.
printf '\n# the verdict block has a line for a defect below the bar, and the bar is stated\n'
block_fields() {
    sed -n 's/^    \([A-Z][A-Z]*\): .*/\1/p' "$1" | paste -sd' ' -
}
block='VERDICT HEAD RAN FIRED HELD CASES FOLLOWUPS UNCHECKED'
fields=$(block_fields "$agents/hw-verify.md")
if [ "$fields" = "$block" ]; then
    pass 'the block of hw-verify.md has FOLLOWUPS between CASES and UNCHECKED'
else
    fail 'the block of hw-verify.md has FOLLOWUPS between CASES and UNCHECKED' "its fields: $fields"
fi
grep -v '^    FOLLOWUPS: ' "$agents/hw-verify.md" > "$scratch/no-followups.md"
fields=$(block_fields "$scratch/no-followups.md")
if [ "$fields" = 'VERDICT HEAD RAN FIRED HELD CASES UNCHECKED' ]; then
    pass 'and a block without the line is reported'
else
    fail 'a block without the line is reported' "its fields: $fields"
fi
# The verb reads the item in the form that the block asks for, so a change of
# either one alone is red here.
form=$(sed -n 's/^    FOLLOWUPS: .*: \(- <what[^;]*\); or none>$/\1/p' "$agents/hw-verify.md")
mkdir "$scratch/bar-run"
printf 'VERDICT: PASS\nFOLLOWUPS:\n%s\nUNCHECKED: a\n' "$form" > "$scratch/bar-report"
sh "$root/tools/run/run-dir.sh" followups "$scratch/bar-run" 7 "$scratch/bar-report" >/dev/null 2>&1
want='- #7 | verify | <what is wrong, with the path> | <the reader outside this repository, or none>'
got=$(cat "$scratch/bar-run/intake.md" 2>/dev/null)
if [ "$got" = "$want" ]; then
    pass 'and run-dir.sh files an item in the form that the block states'
else
    fail 'run-dir.sh files an item in the form that the block states' "filed: $got"
fi

lesson_rows='skills/hw-verification-bar/SKILL.md@F@**In doubt whether a ground holds, it is a `FAIL`.**
skills/hw-verification-bar/SKILL.md@F@"Narrow", "contrived" and "low severity" are not reasons to pass.
skills/hw-verification-bar/SKILL.md@F@1. `clause #N.k`: it breaks a Done-when clause of the issue
skills/hw-verification-bar/SKILL.md@F@2. `main`: it breaks a behavior that `main` has
skills/hw-verification-bar/SKILL.md@F@3. `check`: a check is red on the branch and green on `main`
skills/hw-verification-bar/SKILL.md@F@4. `sentence`: a sentence that the branch adds or changes is false
skills/hw-verification-bar/SKILL.md@F@5. `harm`: a command loses, changes or exposes something of the user
skills/hw-verification-bar/SKILL.md@F@A defect on none of the five is a follow-up: one line under `FOLLOWUPS`
agents/hw-verify.md@F@one of the five grounds that `hw-verification-bar` lists under *A defect below the bar*
agents/hw-verify.md@F@Report each defect as *A defect below the bar* in `hw-verification-bar` rules it.
agents/hw-verify.md@F@A branch that has a blocker and a finding on one of the grounds is a `FAIL`.
agents/hw-verify.md@F@Return `PASS` unless another finding makes a `FAIL`.
agents/hw-verify.md@F@You never pass a defect because it is small, and you never leave a defect below the bar in prose alone.'
lost=$(lesson_lost "$root/.claude")
if [ -z "$lost" ]; then
    pass "each of the $(printf '%s\n' "$lesson_rows" | wc -l | tr -d ' ') sentences that carry the bar is stated"
else
    fail 'each sentence that carries the bar is stated' "lost: $lost"
fi
mkdir -p "$scratch/bar/agents" "$scratch/bar/skills/hw-verification-bar"
cp "$agents/hw-verify.md" "$scratch/bar/agents/"
sed 's/\*\*In doubt whether a ground holds, it is a `FAIL`\.\*\*/In doubt, the verifier decides./' "$bar" > "$scratch/bar/skills/hw-verification-bar/SKILL.md"
lost=$(lesson_lost "$scratch/bar")
if [ "$lost" = 'skills/hw-verification-bar/SKILL.md: **In doubt whether a ground holds, it is a `FAIL`.**' ]; then
    pass 'and a bar that lets a doubt pass is reported'
else
    fail 'a bar that lets a doubt pass is reported' "reported: \`$lost\`"
fi

printf '\n%s passed, %s failed\n' "$passed" "$failed"
[ "$failed" -eq 0 ]
