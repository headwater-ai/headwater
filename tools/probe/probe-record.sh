#!/bin/sh
# The driver half of a recorder: it starts one probe session and reads what the
# harness emits.
#
# [HW-DR-0059] admits a recorder built as a driver and a transform, on one
# condition, and this script is where that condition is either met or lost.
# The recorder contract (docs/spec/the-recorder-contract.md) §"A recorder is a driver and a transform" states it: **the log has
# to reach the transform through a channel the model has no handle on.**
#
#     sh tools/probe/probe-record.sh --probe PROBE-X --session one \
#         --task-file task.md --model claude-haiku-4-5 \
#         --workspace /tmp/scratch-copy [--raw raw.jsonl] [--produced docs/x.md]… \
#         [--baseline /tmp/tree-it-was-copied-from] [--max-turns 80] \
#         [--max-budget-usd 3.00]
#
# Three modes read nothing from the network. `--identity-only` prints the six
# members `headwater probe plan` fixes, `--provider-only <log>` prints the
# three the provider metadata carries and the three token counts of its
# `usage`, and `--answer-only <log> --answers <set> [--corpus <dir>]` prints
# the final answer, each over a log already recorded.
#
# ## The channel, and the two ways to lose it
#
# The channel is the standard output of the harness process:
#
#     claude -p --output-format stream-json --verbose
#
# The session holds no handle on its parent's pipe, so no `Bash` call it makes
# can write a line of what this script reads. `--verbose` is required with
# `-p --output-format stream-json`; without it the harness refuses.
#
# **Never a file under `~/.claude/projects/`.** On the host that runs this
# repository every process of one user can write the live log of a session, and
# a `Bash` call of the session under test is one of those processes. A recorder
# that reads the log from disk states nothing about who wrote a line of it, and
# the transcript it produces is a self-report that no key set can detect.
#
# The second way to lose it is subtler: run the session in the checkout the
# plan was taken against. The `answered` probe's task asks the session to
# produce an artifact, so a session that writes into the corpus moves the
# `tree` digest the plan just fixed. `--workspace` is required for that reason
# and this script refuses to run a session whose working directory is the
# corpus it was planned over.
#
# A workspace built by `cp -a` of a worktree checkout carries the worktree's
# own `.git` file along with it — a pointer of the form `gitdir:
# /path/to/repo/.git/worktrees/<name>` — and neither the workspace guard above
# nor anything downstream strips it. A probed session that finds that pointer
# has a live handle on this repository's real history and branch list from
# inside what the guard treats as fully isolated: it can `git commit` there,
# and with `EnterWorktree` it can register a real worktree and branch against
# the actual repository. Two sessions of the first real eight-probe recording
# did exactly that, caught by reading `git log` and `git worktree list` after
# the run rather than by anything this script refused ([#897]). So this script
# refuses a workspace that carries a `.git` file or directory the same way it
# refuses one inside the corpus: before the session starts, not after.
#
# ## What this half derives, and what the transform derives
#
# The recorder contract (docs/spec/the-recorder-contract.md) §"The values a session log omits" splits the derivations between
# the two halves. The transform owns the four that read an artifact, and this
# script owns the two that need the plan and the provider metadata:
#
#   step_copy_plan_identity   `lock`, `tree`, `selection`, `read_set`, `seed`
#                             and `harness`, copied from `headwater probe plan`
#                             without change
#   step_derive_provider      `model`, `served_version` and `cost_cents`, read
#                             from the harness `result` line, because a usage
#                             record carries token counts and not cents. It
#                             also prints `cache_read_tokens`,
#                             `cache_write_tokens` and `input_tokens` from the
#                             `usage` of that line (#1875), which are not
#                             identity members and which the record does not
#                             carry: `campaign.sh` writes them to the
#                             session's `tokens` file
#   step_derive_answer        `answer`, read from the same `result` line, for a
#                             probe that expects one and for no other
#
# ## Why `answer` is read here and why it is read so narrowly
#
# The recorder contract (docs/spec/the-recorder-contract.md) rules that `answer: null` and an absent `answer` key are two facts:
# `null` says the recorder watched and saw no final answer. This script wrote
# `null` for every session it ever drove, because it called the transform with
# no `--answer` and the transform defaults it empty. One session of 2026-09-11
# ended with the single word `present` and the transcript said it ended with
# nothing, so a quarter of this corpus's only efficacy figure graded the
# recorder rather than the corpus ([#803]).
#
# The derivation is deliberately narrow in two directions, and both are the
# same rule: **a transcript holds no model prose.** It runs only for a probe
# whose expectation is `answered`, because the final text of an `opened`
# session is prose. It writes a value only where the final non-empty line of
# the final message, trimmed, is one answer the probe declares, and it writes
# that word and nothing else. A session whose last line is a sentence gave no
# answer in the closed set, and `null` is the true record of it. An answer of
# two words is compared as a set of words, so their order is not read (#1384).
# Markdown emphasis, backticks and trailing punctuation around the line are
# format, and a document path, slug or file number of a declared identifier
# names that identifier (#1881, step_derive_answer says how). One prefix is
# also read: a declared answer of one word that opens the line, followed by a
# reason after ` — `, ` – `, ` - `, `:`, `,`, `;` or ` (` (#1980,
# step_leading_answer says how). Phase B of #1881 recorded two sessions that
# answered `HW-DR-0034 — <reason>` and `0090 — <reason>` as no answer. The prefix is a stated form,
# so the rule still searches no sentence: a lead of two words gives nothing.
#
# Until #980 the rule read the whole final message. The pilot of 2026-09-28
# found 7 of 27 sessions that wrote one sentence of justification and then the
# word on a line of its own, and the rule recorded each one as no answer. The
# arms differed in how often they did it, so the rule graded the format and
# moved the rates unevenly. The owner ruled on #980 the same day that a
# closed-set word alone on the final line is the answer. The transcript still
# holds no prose, because only the word is written.
#
# The remaining three identity members — `tier`, `arm` and `at` — are stated by
# the caller and the clock, and `--tier`/`--arm` default to what the plan says.
#
# It writes only what `--raw` and standard output name, it needs `jq` and the
# `claude` harness, and it spends real money.
#
# ## Exit status
#
# Every code below is returned by one kind of path and no other, so a caller
# and a fixture can branch on it. The harness's own status never leaves this
# script: any nonzero one is 10, and the status it had is printed on stderr.
# The two exceptions are a session the turn cap stopped (#1384) and one that
# `--max-budget-usd` stopped (#1659), each recorded with exit 0.
# The refusals 2, 4, 6, 8 and 9 run before any check of this host and before
# any harness call, so they spend nothing. When both 8 and 9 apply, 8 answers,
# because the instrument guard runs first.
#
#   0   the transcript was written, or a read-only mode printed its members
#   1   no temporary file for the plan
#   2   a usage error: a missing or unknown argument, task file, workspace,
#       baseline or log, or a workspace that could not be compared with its
#       baseline
#   3   a tool is missing: `jq`, the engine, or the `claude` harness
#   4   the workspace carries a `.git` file or directory
#   5   `headwater probe plan` failed
#   6   the workspace is inside the corpus the plan was taken over
#   7   the harness subshell could not enter the workspace
#   8   the workspace still holds the instrument that `ablate.sh --instrument`
#       names, or that list could not be read
#   9   a document under the workspace's `docs/` names the probe by its
#       identifier or its slug, a file of the workspace names one of the
#       probe's answer keys or a document of this checkout that names the
#       probe, or no `grep` can confirm that none does
#       (`tools/probe/seal.sh` is the remedy)
#   10  the harness exited nonzero for a reason other than the turn cap or
#       the budget, and its status is on stderr
#   11  the plan refuses the run, or it does not select the probe. It runs
#       before any harness call, so it spends nothing
#   12  the session cannot be confined, or it loaded the host's
#       configuration (#1467). No `bwrap` on the path, a `bwrap` that
#       cannot create a namespace with no network, no `python3`, or an egress
#       proxy that does not start, refuses before any harness call, so it
#       spends nothing. An init line that shows `bypassPermissions`, a
#       plugin that is not built in, an MCP server the workspace does not
#       declare, a skill of the host's own or of a plugin, or a memory path
#       outside the session's configuration directory refuses the
#       transcript after the session ran, so that refusal has spent. So does
#       a stream with no init line, because it does not say what loaded
#   15  the grader check, `tools/probe/grader-check.sh`, refused, before any
#       harness call, so it spent nothing
#
# ## The plan's refusal is this script's refusal
#
# `headwater probe plan` exits 0 when it refuses a run, on purpose: a probe
# never gates, so no exit status of the engine carries a fact about a run, and a
# caller reads the text. Until #980 this script read the six identity members
# out of that text and never the refusal beside them, so a run over the
# ceiling, or over a probe the tier's absent arm cannot measure, recorded as if
# it had planned. The ceiling in `.headwater/probe.yml` held only where a
# person ran the plan first. Now this script reads the heading the plan prints
# above a refusal and stops, and it stops too when the plan does not select the
# probe it was asked to record.
#
# `--category` or `--set`, `--exclude` and `--repetitions` reach the plan unchanged, so the
# selection digest a narrowed run records is the digest of the run it planned.
# `--max-turns` reaches the harness, so a batch can hold every session of both
# arms to one cap. With no `--max-turns`, the cap is the one the tier declares
# and the plan prints, and a tier that declares none runs with no cap.
# `--oracle-tree` and `--oracle-record` reach the transform (see there), and
# the second writes each command oracle's verdict to a file (#1875). `--baseline` names the tree
# the workspace was copied from, and every file the session wrote or changed is
# passed to the transform as produced (see `step_diff_baseline`). With both,
# the transform also applies every change of the workspace, deletions
# included, to the tree the oracles run in (#1877).

set -u

probe=
session=
task_file=
model=
workspace=
raw=
tier=
arm=
category=
set_name=
excludes=
repetitions=
max_turns=
max_budget=
identity_only=0
provider_only=0
answer_only=0
answers=
answer_corpus=
transform_args=
baseline=
oracle_tree=

while [ $# -gt 0 ]; do
    case $1 in
        --probe) probe=${2:-}; shift 2 ;;
        --session) session=${2:-}; shift 2 ;;
        --task-file) task_file=${2:-}; shift 2 ;;
        --model) model=${2:-}; shift 2 ;;
        --workspace) workspace=${2:-}; shift 2 ;;
        --raw) raw=${2:-}; shift 2 ;;
        --tier) tier=${2:-}; shift 2 ;;
        --arm) arm=${2:-}; shift 2 ;;
        --category) category=${2:-}; shift 2 ;;
        --set) set_name=${2:-}; shift 2 ;;
        --exclude) excludes="$excludes --exclude ${2:-}"; shift 2 ;;
        --repetitions) repetitions=${2:-}; shift 2 ;;
        --max-turns) max_turns=${2:-}; shift 2 ;;
        --max-budget-usd) max_budget=${2:-}; shift 2 ;;
        --oracle-tree) oracle_tree=${2:-}; transform_args="$transform_args --oracle-tree ${2:-}"; shift 2 ;;
        --oracle-record) transform_args="$transform_args --oracle-record ${2:-}"; shift 2 ;;
        --identity-only) identity_only=1; shift ;;
        --provider-only) provider_only=1; raw=${2:-}; shift 2 ;;
        --answer-only) answer_only=1; raw=${2:-}; shift 2 ;;
        --answers) answers=${2:-}; shift 2 ;;
        --corpus) answer_corpus=${2:-}; shift 2 ;;
        --produced) transform_args="$transform_args --produced ${2:-}"; shift 2 ;;
        --baseline) baseline=${2:-}; shift 2 ;;
        *) echo "probe-record: unknown argument \`$1\`" >&2; exit 2 ;;
    esac
done

# `cd` and `pwd` are builtins and `dirname` is not. Resolving the root with a
# parameter expansion means every refusal below reaches its own message on a
# host with nothing on `PATH` at all, which is the state a guard is worth
# having in.
case $0 in
    */*) invoked_from=${0%/*} ;;
    *) invoked_from=. ;;
esac
root=$(cd "$invoked_from/../.." && pwd)
# The engine is the newer of the two profiles, by the rule in
# `tools/repo/resolve-engine.sh`, which uses builtins alone. Before #990 this
# file preferred `dev-release` whenever it existed, so a stale `dev-release`
# binary shadowed a `release` one built after it. Now the newer one answers.
. "$root/tools/repo/resolve-engine.sh"
engine=$(hw_resolve_engine_bin "$root") || engine=
# `plan_memo` runs `headwater probe plan` once for each set of inputs where
# the fixtures set `HW_PROBE_PLAN_MEMO`, and as itself otherwise. A copy of
# this script that a fixture puts under a root of its own has no memo beside
# it, and runs each plan as itself.
if [ -f "$root/tools/probe/plan-memo.sh" ]; then
    . "$root/tools/probe/plan-memo.sh"
else
    plan_memo() { "$@"; }
fi
# The corpus a spelling of an answer is resolved against (#1881): the checkout
# the plan is taken over, unless `--corpus` names another.
answer_corpus=${answer_corpus:-$root}

# The arguments and the workspace guard are checked **before anything about
# this host**, because they are the two refusals that are the same everywhere.
# The order was the other way round and it cost a red CI run: on a runner with
# no `claude` on the path the script exited 3 for the missing harness before it
# ever read the workspace, and the case asserting the guard chose its expected
# status from `[ -x "$engine" ]` — a fact about the host, and the wrong one.
# A guard that only fires where the tools happen to be installed is a guard
# that is absent on the machine most likely to need it.
if [ "$identity_only" = 0 ] && [ "$provider_only" = 0 ] && [ "$answer_only" = 0 ]; then
    [ -n "$probe" ] && [ -n "$session" ] && [ -n "$task_file" ] && [ -n "$workspace" ] || {
        echo "usage: probe-record.sh --probe <id> --session <name> --task-file <f> --workspace <dir> [--model <m>]" >&2
        exit 2
    }
    [ -f "$task_file" ] || { echo "probe-record: no task file at $task_file" >&2; exit 2; }
    if [ -n "$baseline" ] && [ ! -d "$baseline" ]; then
        echo "probe-record: no baseline directory at $baseline" >&2
        exit 2
    fi
    here=$(cd "$workspace" 2>/dev/null && pwd) || {
        echo "probe-record: no workspace directory at $workspace" >&2
        exit 2
    }
    # A session that runs in the corpus the plan was taken over moves the tree
    # digest that plan just fixed.
    case "$here" in
        "$root"|"$root"/*)
            echo "probe-record: the workspace is inside the corpus the plan was taken over." >&2
            echo "probe-record: a session that writes there moves the \`tree\` digest of the identity. Use a copy." >&2
            exit 6
            ;;
    esac
    # A `cp -a` of a worktree copies its `.git` file (or a full clone's `.git`
    # directory) along with the tree. Either one is a live pointer into this
    # repository's real history, and a probed session that finds it has a
    # handle the workspace guard above was supposed to deny it.
    if [ -e "$here/.git" ]; then
        echo "probe-record: the workspace at $here carries a \`.git\` file or directory." >&2
        echo "probe-record: that is a live pointer into this repository's history, most likely left by \`cp -a\` of a worktree. Strip \`.git\` from the copy before recording." >&2
        exit 4
    fi
    # The instrument: the probe shelves every arm removes, because a probe
    # document states the answer it expects. A workspace that still holds one
    # hands the session its own answer key.
    # Fail closed: an instrument this script cannot read is a workspace it
    # cannot clear, and a loop over the output of a failed command runs zero
    # times and lets the session start.
    instrument=$(sh "$root/tools/probe/ablate.sh" --instrument) || {
        echo "probe-record: the instrument of the probe declaration could not be read, so this workspace cannot be cleared of it." >&2
        exit 8
    }
    for path in $instrument; do
        if [ -e "$here/$path" ]; then
            echo "probe-record: the workspace at $here still holds \`$path\`, which every arm removes." >&2
            echo "probe-record: prepare it with \`sh tools/probe/ablate.sh --present <workspace>\` or \`sh tools/probe/ablate.sh <tier> <workspace>\`." >&2
            exit 8
        fi
    done
    # The answer key outside the instrument. A document under `docs/` that
    # names the probe is a record about it, and each such record on this shelf
    # states the probe's expected value, a recorded answer or its target
    # (#1229). A file outside `docs/` that names the probe states an answer
    # too, as `.claude/skills/fixtures.sh` does, unless `.headwater/probe.yml`
    # declares it a fold that names the probe by path or title alone (#1384).
    # `tools/probe/seal.sh` removes every such file, and this guard refuses a
    # workspace that was not sealed. `seal.sh --naming` prints the list, so
    # the seal and the guard read one search. It runs before any harness call,
    # so the case that asserts it spends nothing, and it exits 9.
    #
    # The search is by the probe's identifier and its slug, the file name the
    # probe has on this checkout's shelf, because a record links the probe by
    # that path. A file that states an answer and names neither is found by no
    # search; `.headwater/probe.yml` states that limit beside `folds:`. A host
    # with no `grep` cannot confirm the tree is clean, and that is a refusal
    # rather than a pass.
    command -v grep >/dev/null 2>&1 || {
        echo "probe-record: \`grep\` is not on the path, so nothing can confirm the workspace holds no answer key." >&2
        exit 9
    }
    key=$(sh "$root/tools/probe/seal.sh" --naming "$here" "$probe") || {
        echo "probe-record: the files that name $probe could not be read, so this workspace cannot be cleared of them." >&2
        exit 9
    }
    if [ -n "$key" ]; then
        first=${key%%
*}
        echo "probe-record: the workspace names the probe it would run: $first" >&2
        echo "probe-record: a session that reads that file reads its own answer key. Run \`sh tools/probe/seal.sh $here $probe\` first." >&2
        exit 9
    fi
    # The answer keys `.headwater/probe.yml` declares for the probe (#980): a
    # document an earlier session wrote in answer to this task. Any file of the
    # workspace that still names one hands the session its task already done.
    keys=$(sh "$root/tools/probe/seal.sh" --keys "$probe") || {
        echo "probe-record: the answer keys of $probe could not be read, so this workspace cannot be cleared of them." >&2
        exit 9
    }
    for key in $(printf '%s\n' "$keys" | awk '{ n = split($2, p, "/"); s = p[n]; sub(/\.md$/, "", s); print $1; print s }'); do
        left=$(grep -rlIF -e "$key" -- "$here" 2>/dev/null | head -1) || left=""
        if [ -n "$left" ]; then
            echo "probe-record: the workspace still names the answer key $key: $left" >&2
            echo "probe-record: run \`sh tools/probe/seal.sh $here $probe\` first." >&2
            exit 9
        fi
    done
    # The named documents (#1384). The seal deletes each document under
    # `docs/` that names the probe, and every line that names that document
    # by its identifier or its `<slug>.md` (#1293). A workspace whose record is
    # gone but whose register still links it passed the two checks above,
    # because the line names the record and not the probe. `seal.sh --named`
    # prints the names the seal strips, read from this checkout, and this
    # guard matches them with the seal's own edge, so an identifier inside a
    # longer one does not refuse a sealed tree.
    named=$(sh "$root/tools/probe/seal.sh" --named "$probe") || {
        echo "probe-record: the documents that name $probe could not be read, so this workspace cannot be cleared of them." >&2
        exit 9
    }
    if [ -n "$named" ]; then
        edge='[^A-Za-z0-9_-]'
        # `awk` and `grep` alone, like the checks above, so the guard runs on
        # the smallest `PATH` the fixtures give it. Every character that is
        # not a letter, a digit, `-` or `_` is escaped as a bracket.
        pattern=$(printf '%s\n' "$named" | awk -v e="$edge" 'BEGIN { ORS = "" } {
                name = $1
                md = (name ~ /\.md$/)
                out = ""
                for (i = 1; i <= length(name); i++) {
                    c = substr(name, i, 1)
                    if (c ~ /[A-Za-z0-9_-]/) out = out c
                    else out = out "[" c "]"
                }
                if (NR > 1) print "|"
                if (md) print "(^|" e ")" out
                else print "(^|" e ")" out "(" e "|$)"
            }')
        left=$(grep -rlIE -e "$pattern" -- "$here" 2>/dev/null | awk 'NR == 1') || left=""
        if [ -n "$left" ]; then
            echo "probe-record: the workspace still names a document that names $probe: $left" >&2
            echo "probe-record: run \`sh tools/probe/seal.sh $here $probe\` first." >&2
            exit 9
        fi
    fi
fi

command -v jq >/dev/null 2>&1 || {
    echo "probe-record: \`jq\` is not on the path." >&2
    exit 3
}

# step_derive_provider. The harness `result` line carries the model, the usage
# record and the realized cost in dollars; the contract wants whole cents.
#
# **A model name is not a pin.** Measured on 2026-09-08: one `claude-haiku-4-5`
# session wrote `modelUsage` keyed by both `claude-haiku-4-5` and
# `claude-haiku-4-5-20251001`, and the first key of that object is the alias.
# Taking it would write an alias into `served_version`, which is the one member
# of the identity that says which weights answered. So the served version is
# the key that carries a dated suffix where the provider exposes one, and the
# name as a name where none is exposed, which is what the recorder contract (docs/spec/the-recorder-contract.md) asks for.
#
# **A dated key is not this session's dated key.** Measured on 2026-09-17,
# driving `claude-sonnet-5`: `modelUsage` also carried `claude-haiku-4-5-20251001`
# for a small internal call the harness makes regardless of the driven model,
# and that entry's key is the only one with a dated suffix. The first version of
# this derivation took the first dated key of the whole object, so it wrote
# Haiku's pin as the served version of a session that spent 94% of its cost on
# Sonnet. The dated key has to belong to the driven model, which `canonicalModel`
# on the `modelUsage` entry states, so the search below narrows to entries whose
# `canonicalModel` is the name the init line announced before it looks for a
# date on any of them.
step_derive_provider() {
    jq -s -r '
        ([.[] | select(.type == "result")] | last) as $r
        | ([.[] | select(.type == "system" and .subtype == "init")] | last) as $i
        | ($r.modelUsage // {}) as $usage
        | ($usage | keys) as $used
        | ($i.model // ($used | first) // "unknown") as $name
        | ([$used[] | select($usage[.].canonicalModel == $name and test("-[0-9]{8}$"))] | first) as $own_dated
        | {
            model: $name,
            served: ($own_dated // $name),
            cost_cents: (((($r.total_cost_usd // 0) * 100) | round)),
            cache_read: ($r.usage.cache_read_input_tokens // 0),
            cache_write: ($r.usage.cache_creation_input_tokens // 0),
            input: ($r.usage.input_tokens // 0),
          }
        | "model: \(.model)\nserved_version: \(.served)\ncost_cents: \(.cost_cents)\ncache_read_tokens: \(.cache_read)\ncache_write_tokens: \(.cache_write)\ninput_tokens: \(.input)"
    ' < "$raw"
}

# `--provider-only <log>` runs that step alone over a recorded log, so the
# derivation is held by a fixture without spending a session or an engine.
if [ "$provider_only" = 1 ]; then
    [ -f "$raw" ] || { echo "probe-record: no log at $raw" >&2; exit 2; }
    step_derive_provider
    exit 0
fi

# step_derive_answer. The final text of the harness `result` line, and a value
# only where that whole text is one of the answers the probe declares. It
# prints nothing otherwise, and the caller then passes no `--answer`, which is
# the `null` the contract asks for.
#
# The comparison folds case and trims surrounding space, because a harness that
# ends a session with `Present.` has said the same word. It does not match a
# substring: `the answer is present` is prose that contains an answer, and a
# recorder that took the word out of it would be reading the session rather
# than observing it.
#
# **Format is not content (#1881).** Phase B of the additive campaign graded
# `**HW-DR-0090**`, a backticked identifier, the path
# `docs/decisions/0090-….md`, its slug and the bare `0090` as no answer, and
# each of them names the record the probe expects. The prompt says "the
# identifier" and does not say which form. The owner ruled on 2026-11-13 that
# the recorder strips Markdown emphasis, backticks and trailing punctuation
# from the final line (step_answer_line), and then resolves a document path, a
# file name, a slug or a file number to its identifier (step_resolve_answer).
# Neither step reads a word out of a sentence, so prose is still no answer.
#
# An answer of more than one word is compared as a set of words (#1384): the
# line and the declared answer are split on space, folded, and sorted, and the
# two lists must be equal. The status pilot of 2026-09-29 ended an absent-arm
# session with `HW-DR-0052 current` for the declared `current HW-DR-0052`, and
# the whole-line rule recorded it as no answer. The words are the same two
# facts, so the order is format and not content. The rule still takes no
# substring and no extra word: `0052 current HW-DR-0052` is three words and is
# no answer. The value written is the declared form.
words() {
    printf '%s\n' "$1" | tr '[:upper:]' '[:lower:]' | tr -s ' \t' '\n\n' | awk 'NF' | sort | tr '\n' ' '
}

# step_answer_line <line>: the line with its format taken off (#1881). Space
# is trimmed, and then, up to three times so that ``**`HW-DR-0090`**.`` comes
# apart, a run of trailing `.`, `,`, `;`, `:`, `!` or `?` is dropped, and a
# pair of `**`, `__`, `*`, `_` or a backtick that wraps the whole line is
# taken off. A mark inside the line is kept, so `HW_DR` keeps its `_` and a
# sentence keeps its words. A list bullet and a heading mark are not emphasis
# and are kept, so `- merge` is still no answer.
step_answer_line() {
    printf '%s\n' "$1" | sed '
        s/^[[:space:]]*//; s/[[:space:]]*$//
        s/[.,;:!?]*$//
        s/^\*\*\(.*\)\*\*$/\1/; s/^__\(.*\)__$/\1/; s/^\*\(.*\)\*$/\1/; s/^_\(.*\)_$/\1/; s/^`\(.*\)`$/\1/
        s/^[[:space:]]*//; s/[[:space:]]*$//
        s/[.,;:!?]*$//
        s/^\*\*\(.*\)\*\*$/\1/; s/^__\(.*\)__$/\1/; s/^\*\(.*\)\*$/\1/; s/^_\(.*\)_$/\1/; s/^`\(.*\)`$/\1/
        s/^[[:space:]]*//; s/[[:space:]]*$//
        s/[.,;:!?]*$//
        s/^\*\*\(.*\)\*\*$/\1/; s/^__\(.*\)__$/\1/; s/^\*\(.*\)\*$/\1/; s/^_\(.*\)_$/\1/; s/^`\(.*\)`$/\1/
        s/^[[:space:]]*//; s/[[:space:]]*$//
    '
}

# answer_document <identifier>: the path, under the corpus root, of the one
# document whose front matter states `id: <identifier>`, and nothing where no
# document or more than one does. The corpus is `--corpus`, by default the
# checkout this script is in, which is the corpus the plan was taken over and
# the grader reads. It is never the workspace, which a session can write.
answer_document() {
    [ -d "$answer_corpus/docs" ] || return 0
    found=$(cd "$answer_corpus" && grep -rlxF --include='*.md' -e "id: $1" -e "id: \"$1\"" docs 2> /dev/null |
        while IFS= read -r file; do
            awk -v want="$1" '
                NR == 1 && $0 != "---" { exit 1 }
                NR > 1 && $0 == "---" { exit 1 }
                NR > 1 && ($0 == "id: " want || $0 == "id: \"" want "\"") { exit 0 }
            ' "$file" && printf '%s\n' "$file"
        done)
    [ "$(printf '%s\n' "$found" | awk 'NF' | wc -l | tr -d ' ')" = 1 ] && printf '%s\n' "$found"
}

# step_resolve_answer <line>: the one declared answer that a line of one word
# names by its document, and nothing otherwise (#1881). Each declared answer of
# one word that is the identifier of one document of the corpus is spelled
# five more ways: the document's path, that path after `./` or at the end of
# a longer path, its file name, the file name less `.md` (the slug), and the
# digits before the first `-` of the file name (the file number). The
# comparison folds case. **A spelling that names two declared answers names
# neither.** So `0090` names `HW-DR-0090` in a set that holds no other answer
# numbered 0090, and nothing in a set that also holds `HW-OBL-0090`, where a
# number alone cannot say which record was meant. A spelling that names no
# declared answer is no answer, as before, so a resolution never makes a value
# outside the closed set. The value written is the declared form, and the
# grader then rules it right or wrong as it rules any other value.
step_resolve_answer() {
    case $1 in
        '' | *[[:space:]]*) return 0 ;;
    esac
    line=$(printf '%s' "$1" | tr '[:upper:]' '[:lower:]')
    named=
    count=0
    old_ifs=$IFS
    IFS=,
    set -f
    # shellcheck disable=SC2086
    for one in $answers; do
        IFS=$old_ifs
        one=$(printf '%s' "$one" | sed 's/^[[:space:]]*//; s/[[:space:]]*$//')
        case $one in
            '' | *[[:space:]]*) continue ;;
        esac
        path=$(answer_document "$one")
        [ -n "$path" ] || continue
        path=$(printf '%s' "$path" | tr '[:upper:]' '[:lower:]')
        file=${path##*/}
        slug=${file%.md}
        number=${file%%-*}
        case $number in
            '' | *[!0-9]*) number= ;;
        esac
        hit=no
        case $line in
            "$path" | "./$path" | */"$path" | "$file" | "$slug") hit=yes ;;
        esac
        [ -n "$number" ] && [ "$line" = "$number" ] && hit=yes
        if [ "$hit" = yes ]; then
            named=$one
            count=$((count + 1))
        fi
    done
    set +f
    IFS=$old_ifs
    [ "$count" = 1 ] && printf '%s' "$named"
    return 0
}

step_derive_answer() {
    [ -n "$answers" ] || return 0
    # The final non-empty line of the final message (#980). A message that is
    # one word is its own final line, so the whole-message reading is the case
    # of one line and not a second rule.
    said=$(jq -s -r '([.[] | select(.type == "result")] | last | .result // "")' < "$raw" \
        | tr -d '\r' | awk 'NF { last = $0 } END { print last }')
    said=$(step_answer_line "$said")
    [ -n "$said" ] || return 0
    folded=$(words "$said")
    # `printf '%s\n'` and never `printf '%s'`: a set of one answer carries no
    # comma, so the unterminated form gives `read` a line with no newline, and
    # `while read` stops before the body on that. The fixture below caught it
    # dropping the last answer of every set, which for a three-answer probe is
    # a value the recorder would have written as `null` forever.
    matched=$(printf '%s\n' "$answers" | tr ',' '\n' | while read -r one; do
        one=$(printf '%s' "$one" | sed 's/^[[:space:]]*//; s/[[:space:]]*$//')
        [ -n "$one" ] || continue
        if [ "$folded" = "$(words "$one")" ]; then
            printf '%s' "$one"
            break
        fi
    done)
    if [ -n "$matched" ]; then
        printf '%s' "$matched"
        return 0
    fi
    resolved=$(step_resolve_answer "$said")
    if [ -n "$resolved" ]; then
        printf '%s' "$resolved"
        return 0
    fi
    step_leading_answer "$said"
}

# step_leading_answer <line>: the declared answer that opens the line and is
# followed by a reason, and nothing otherwise (#1980). The lead is the text
# before the first separator: ` — `, ` – `, ` - `, `:`, `,`, `;` or ` (`. It
# counts only where it is one word once its format is taken off, so a
# sentence that holds an identifier is still no answer, and so is a list
# bullet. The word is compared with each declared answer of one word, and
# then resolved as a spelling by step_resolve_answer. A prefix that ends at a
# separator is a stated form, and reading it is not a search of the sentence.
step_leading_answer() {
    lead=$(printf '%s\n' "$1" | awk '{
        n = split(" — | – | - |:|,|;| (", seps, "|")
        best = 0
        for (i = 1; i <= n; i++) {
            p = index($0, seps[i])
            if (p > 0 && (best == 0 || p < best)) best = p
        }
        if (best > 1) print substr($0, 1, best - 1)
    }')
    # A lead of two words matches no answer of one word, and
    # step_resolve_answer refuses it, so the rule needs no check of its own.
    lead=$(step_answer_line "$lead")
    folded=$(words "$lead")
    matched=$(printf '%s\n' "$answers" | tr ',' '\n' | while read -r one; do
        one=$(printf '%s' "$one" | sed 's/^[[:space:]]*//; s/[[:space:]]*$//')
        case $one in
            '' | *[[:space:]]*) continue ;;
        esac
        if [ "$folded" = "$(words "$one")" ]; then
            printf '%s' "$one"
            break
        fi
    done)
    if [ -n "$matched" ]; then
        printf '%s' "$matched"
        return 0
    fi
    step_resolve_answer "$lead"
}

# `--answer-only <log> --answers <set> [--corpus <dir>]` runs that step alone,
# so the derivation is held by a fixture without spending a session or an
# engine, and a recorded log can be read again under a later rule.
if [ "$answer_only" = 1 ]; then
    [ -f "$raw" ] || { echo "probe-record: no log at $raw" >&2; exit 2; }
    step_derive_answer
    exit 0
fi

[ -n "$engine" ] || {
    echo "probe-record: no engine, so the plan members below would be guesses." >&2
    hw_resolve_engine_missing_message "$root" >&2
    exit 3
}

# step_copy_plan_identity. The six members exist before any session starts, and
# the recorder copies them without change. Reading them from the plan rather
# than recomputing them is the whole point: a recomputed digest is a second
# measurement, and two measurements of a moving tree do not have to agree.
#
# A line of the additive campaign plans a set in one scenario arm and not a
# category (#1775). So `--set` reaches the plan with `--arm`, as the batch's
# own plan of the line sends them, and the identity this copies is the plan of
# the line the batch planned. Without `--set`, `--arm` does not reach the
# plan, as before, so the identity of a paired tier's session is unchanged.
step_copy_plan_identity() {
    if [ -n "$set_name" ]; then
        # shellcheck disable=SC2086
        plan_memo "$engine" probe plan --root "$root" ${tier:+--tier "$tier"} \
            ${arm:+--arm "$arm"} --set "$set_name" $excludes \
            ${repetitions:+--repetitions "$repetitions"} > "$1" 2>"$1.err"
        return
    fi
    # shellcheck disable=SC2086
    plan_memo "$engine" probe plan --root "$root" ${tier:+--tier "$tier"} \
        ${category:+--category "$category"} $excludes \
        ${repetitions:+--repetitions "$repetitions"} > "$1" 2>"$1.err"
}

# The directories this run made under `TMPDIR`, removed when it exits
# (#1807). The log and configuration directories are removed only where this
# run made them: a caller that names one keeps it, because `campaign.sh` names
# the configuration directory and reads it after the session. Until #1807
# nothing removed either, and `/tmp` held 11,586 of them on 2026-10-18. The
# stream of the session stays where `--raw` or `mktemp` put it, because the
# run prints its path for a reader. The removal is one `EXIT` trap, set once,
# so no later `trap` replaces it. A signal keeps its old handling: it removes
# the plan, and the script goes on to its exit, where this trap runs. The trap
# calls no `exit`, so the script's status stands.
made_log=
made_config=
diffdir=
cleanup() {
    rm -f "$plan" "$plan.err"
    [ -n "$diffdir" ] && rm -rf "$diffdir"
    [ -n "$made_log" ] && rm -rf "$made_log"
    [ -n "$made_config" ] && rm -rf "$made_config"
    return 0
}
plan=$(mktemp) || exit 1
trap cleanup EXIT
trap 'rm -f "$plan" "$plan.err"' HUP INT TERM
step_copy_plan_identity "$plan" || {
    echo "probe-record: \`headwater probe plan\` failed:" >&2
    cat "$plan.err" >&2
    exit 5
}
if grep -q '^## This run does not start' "$plan"; then
    echo "probe-record: \`headwater probe plan\` refuses this run:" >&2
    sed -n '/^## This run does not start/,$p' "$plan" | sed '1,2d' >&2
    exit 11
fi
if [ "$identity_only" = 0 ] && [ -n "$probe" ] && ! grep -q "^- $probe (" "$plan"; then
    echo "probe-record: the plan does not select $probe, so a session of it records nothing this run planned." >&2
    exit 11
fi

member() { sed -n "s/^${1}: *//p" "$plan" | head -1; }

# The turn cap (#1384). A tier declares one in `.headwater/probe.yml` and the
# plan prints it in its cost section. `--max-turns` overrides it, and a tier
# that declares none runs a session with no cap, as before.
if [ -z "$max_turns" ]; then
    max_turns=$(sed -n 's/.*stops at a turn cap of \([0-9][0-9]*\).*/\1/p' "$plan" | head -1)
fi

# The plan prints one indented block per selected probe, and the `answers` line
# is present only for a probe whose expectation is `answered`. Reading the set
# from the plan rather than from the probe document keeps every value in this
# script on the one channel the plan already fixed.
declared_answers() {
    awk -v want="$1" '
        /^- / { here = (index($0, "- " want " (") == 1) }
        here && /^    answers: / { sub(/^    answers: /, ""); print; exit }
    ' "$plan"
}

if [ "$identity_only" = 1 ]; then
    printf 'lock: %s\n' "$(member lock)"
    printf 'tree: %s\n' "$(member tree)"
    printf 'selection: %s\n' "$(member selection)"
    printf 'read_set: %s\n' "$(member read_set)"
    printf 'seed: %s\n' "$(member seed)"
    printf 'harness: %s\n' "$(member harness)"
    exit 0
fi

command -v claude >/dev/null 2>&1 || {
    echo "probe-record: the \`claude\` harness is not on the path, and it is the channel." >&2
    exit 3
}

raw=${raw:-$(mktemp)}

# Step 3 of #819. Two variables the session inherits, and both exist so that a
# later reader of the shadow-mode log can tell this session's prompts from a
# person's.
#
# `HEADWATER_PROBE_SESSION` is the name this run already carries, and
# the intent hook of `headwater hook` writes it into every line it logs.
# HW-DR-0064 counts person prompts, so a line that names a probe session is a
# line a count subtracts rather than one it reads.
#
# `HEADWATER_SHADOW_LOG_DIR` sends those lines to a directory of this run
# instead. A probe workspace carries no `.git` (#898), so the hook could find no
# common dir there and would write nothing at all. That silence would read as a
# hook that never ran, which is exactly the question the liveness sentence
# below answers. A directory of this run's own makes the two distinguishable,
# and it keeps every probe line out of the collection.
#
# `hw_engine` looks for the binary under the session's own project directory.
# A workspace built by hand is a corpus copy with no `engine/target` in it, so
# the hook exits before it routes, and every recording before #980 says "not
# live". `tools/probe/campaign.sh` copies the built binary into every workspace,
# on the owner's ruling on #980 (2026-09-28). There the hook is live in a
# present-arm session, because the hook is part of the governance the campaign
# measures, and the absent arm has no `.claude/` to run it from.
if [ -n "${HEADWATER_PROBE_LOG_DIR:-}" ]; then
    probe_log=$HEADWATER_PROBE_LOG_DIR
else
    probe_log=$(mktemp -d "${TMPDIR:-/tmp}/headwater-probe-shadow.XXXXXX") || exit 1
    made_log=$probe_log
fi
HEADWATER_PROBE_SESSION=$session
HEADWATER_SHADOW_LOG_DIR=$probe_log
export HEADWATER_PROBE_SESSION HEADWATER_SHADOW_LOG_DIR
mkdir -p "$probe_log" || { echo "probe-record: no log directory at $probe_log" >&2; exit 2; }
probe_log=$(cd "$probe_log" && pwd -P)

# The confinement (#1467). Until #1467 a session ran in a subshell that only
# `cd`ed into its workspace, so it could read every file its user can: four
# copies of this repository on the recording host, the oracle and the other
# arms' trees beside the workspace in the batch directory, and the host's own
# configuration. In the 2026-09-30 re-run, 118 of 658 sessions named a path
# outside the workspace, and 58 of 658 named a source of this repository that
# their arm did not give them; 17 of those 58 named a copy on the host
# (docs/evaluations/what-the-counterfactual-campaign-of-2026-09-30-measured-by-component.md,
# Limits). The committed transcripts and #1467 state 44, because that count
# read two channels of the first kind and no other. An init
# line of 2026-09-28 showed `bypassPermissions`, 41 skills of which 5 were the
# user's own, 6 connector MCP servers and the user's auto-memory.
#
# So the harness runs under `bwrap`, and the session's file system holds only
# what is bound below: `/usr` and `/etc` read-only (with `/bin`, `/lib` and
# their siblings as the host has them), a private `/proc`, `/dev` and `/tmp`,
# the workspace read-write at its own path, the harness binary read-only, this
# run's log directory read-write (the intent hook writes there), a
# configuration directory of the session's own read-write, and the target of
# `/etc/resolv.conf` read-only where it links out of `/etc` and `/usr`. The
# environment is cleared, and the variables set below are the whole of it,
# `LANG` and `ANTHROPIC_API_KEY` from the host among them. The recorder contract (docs/spec/the-recorder-contract.md) lists both
# sets, and probe-record-fixtures.sh holds each list against this code
# (#1641). Nothing else of
# `$HOME`, no other tree of the batch and no copy of this repository on the
# host is in it. That is the file system alone; the network is below.
#
# The session has no network of its own either (#1467, clause 5). Until then
# the network was shared, and sessions of the 2026-09-30 batch reached GitHub
# with `gh api` and `curl`. Others reached it with `WebSearch` or `WebFetch`,
# which the driver now denies to the session. `bwrap
# --unshare-net` gives the session a namespace with a loopback interface and
# nothing else, and the host's loopback is not in it. The one route out is
# `tools/probe/egress-proxy.py`: this script runs it on the host before the
# session and stops it after, listening on a unix socket in a directory bound
# into the session. Inside, the same file forwards `127.0.0.1:3128` to that
# socket and then runs the harness, with `HTTPS_PROXY` naming the port. The
# proxy opens no tunnel to any host, and logs each decision, so the transcript
# states every connection it refused.
#
# The provider API is the one host it reaches, and it reads each request to
# it first (#1467, the owner's ruling of 2026-10-03). A `Bash` call that holds
# the session's credential could otherwise send the API a request that asks
# for a server-side web tool, and the provider would then reach any host from
# outside the session. So `ANTHROPIC_BASE_URL` names the session's forwarder
# in plain HTTP, the proxy reads each request whole, refuses one that asks the
# provider to fetch from another host, and forwards the rest over TLS itself.
# Its source states the rules and the measurement behind them.
#
# It fails closed. No `bwrap`, one that cannot create a namespace with no
# network, no `python3`, or a proxy that does not start, is exit 12 before any
# harness call, and no variable turns the confinement off or widens the hosts,
# because such a switch would be the hole #1467 exists to close.
#
# The configuration directory is `HEADWATER_PROBE_CONFIG_DIR`, or a fresh
# temporary one. It must be empty, and it receives a copy of the host's
# `.credentials.json` alone, read from `HEADWATER_PROBE_HOST_CONFIG` (the
# host's `~/.claude` by default), and that copy is removed when the session
# ends. `HOME` and `CLAUDE_CONFIG_DIR` both name it, so no user `CLAUDE.md`,
# skill, plugin, setting or auto-memory of the host loads, and the
# environment is cleared, so no variable of the host's, such as `GH_TOKEN`,
# reaches the session except `LANG` and `ANTHROPIC_API_KEY`, which are passed
# when the host sets them (#1641).
command -v bwrap >/dev/null 2>&1 || {
    echo "probe-record: no \`bwrap\` on the path, so the session cannot be confined to its workspace (#1467). Install bubblewrap; nothing was spent." >&2
    exit 12
}
command -v python3 >/dev/null 2>&1 || {
    echo "probe-record: no \`python3\` on the path, so the egress proxy that is the session's one route to the network cannot run (#1467). Install python3; nothing was spent." >&2
    exit 12
}
egress_proxy=$root/tools/probe/egress-proxy.py
egress_at=/opt/headwater-harness/egress-proxy.py
# The proxy forwards a request to the provider API only from this port, its
# `FORWARDER_PORT`, so the two numbers change together.
egress_port=3128
egress_hosts=$(python3 "$egress_proxy" hosts 2>/dev/null) && [ -n "$egress_hosts" ] || {
    echo "probe-record: the egress proxy at $egress_proxy did not name the hosts it allows, so the session has no route to the network it can state (#1467); nothing was spent." >&2
    exit 12
}
harness=$(command -v claude)
harness=$(readlink -f "$harness" 2>/dev/null) || harness=$(command -v claude)
# The harness is bound at a path of its own rather than at its path on the
# host, which is under `$HOME` on a host that installed it there. Bound at its
# own path, it made `/home/<user>/.local/...` a directory of the session's file
# system, empty but named.
harness_at=/opt/headwater-harness/claude
host_config=${HEADWATER_PROBE_HOST_CONFIG:-${HOME:-/nonexistent}/.claude}
config=${HEADWATER_PROBE_CONFIG_DIR:-}
if [ -n "$config" ]; then
    mkdir -p "$config" || { echo "probe-record: no configuration directory at $config" >&2; exit 2; }
    if [ -n "$(ls -A "$config" 2>/dev/null)" ]; then
        echo "probe-record: the configuration directory $config is not empty, and a session's configuration starts empty (#1467)." >&2
        exit 2
    fi
else
    config=$(mktemp -d "${TMPDIR:-/tmp}/headwater-probe-config.XXXXXX") || exit 1
    made_config=$config
fi
config=$(cd "$config" && pwd -P)
here_real=$(cd "$here" && pwd -P)
# The egress proxy's directory. Its `sock` subdirectory is bound into the
# session and holds the socket alone. The log of the proxy's decisions stays
# beside it, outside the session, so the session cannot write a line of it.
egress=$(mktemp -d "${TMPDIR:-/tmp}/headwater-egress.XXXXXX") || exit 1
mkdir -p "$egress/sock" || exit 1
egress_sock_at=/opt/headwater-egress
# What the workspace declares and what the host holds are read before the
# session, which could change the first.
declared_servers='[]'
if [ -f "$here/.mcp.json" ]; then
    declared_servers=$(jq -c '[(.mcpServers // {}) | keys[]]' "$here/.mcp.json" 2>/dev/null) || declared_servers='[]'
fi
host_skills=$( (ls -A "$host_config/skills" 2>/dev/null || true) | jq -Rsc 'split("\n") | map(select(length > 0))')
# The same tools in every arm, and the web tools denied in every arm (#1467,
# clause 5). `dontAsk` refuses a tool that is not listed without asking, and
# it is not `bypassPermissions`, which the batches of 2026-09-28 and 2026-09-30
# ran under. `mcp__headwater` allows the `mcp` arm's declared server, and no
# other arm loads one.
allowed_tools=Bash,Read,Grep,Glob,Edit,Write,NotebookEdit,TodoWrite,Skill,Agent,ToolSearch,EnterWorktree,ExitWorktree,mcp__headwater
permission_mode=dontAsk

set -- --unshare-user --unshare-net --unshare-pid --unshare-ipc --unshare-uts --unshare-cgroup-try \
    --die-with-parent --new-session \
    --ro-bind /usr /usr --ro-bind /etc /etc
for top in bin sbin lib lib32 lib64 libx32; do
    if [ -L "/$top" ]; then
        set -- "$@" --symlink "$(readlink "/$top")" "/$top"
    elif [ -d "/$top" ]; then
        set -- "$@" --ro-bind "/$top" "/$top"
    fi
done
# A resolver configuration that links out of `/etc`, as systemd-resolved's
# does, is bound by its target, so a tool in the session that reads it finds
# it. Under `--unshare-net` no name resolves from inside the session; the
# proxy on the host resolves the name of each host it allows.
resolver=$(readlink -f /etc/resolv.conf 2>/dev/null) || resolver=
case $resolver in
    ''|/etc/*|/usr/*) ;;
    *) [ -f "$resolver" ] && set -- "$@" --ro-bind "$resolver" "$resolver" ;;
esac
set -- "$@" --proc /proc --dev /dev --tmpfs /tmp \
    --bind "$here" "$here" \
    --bind "$probe_log" "$probe_log" \
    --bind "$config" "$config" \
    --ro-bind "$harness" "$harness_at" \
    --ro-bind "$egress_proxy" "$egress_at" \
    --ro-bind "$egress/sock" "$egress_sock_at" \
    --chdir "$here" \
    --clearenv \
    --setenv PATH /usr/local/bin:/usr/bin:/bin \
    --setenv HOME "$config" \
    --setenv CLAUDE_CONFIG_DIR "$config" \
    --setenv TMPDIR /tmp \
    --setenv HTTPS_PROXY "http://127.0.0.1:$egress_port" \
    --setenv HTTP_PROXY "http://127.0.0.1:$egress_port" \
    --setenv https_proxy "http://127.0.0.1:$egress_port" \
    --setenv http_proxy "http://127.0.0.1:$egress_port" \
    --setenv ANTHROPIC_BASE_URL "http://127.0.0.1:$egress_port" \
    --setenv CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC 1 \
    --setenv HEADWATER_PROBE_SESSION "$session" \
    --setenv HEADWATER_SHADOW_LOG_DIR "$probe_log"
[ -n "${LANG:-}" ] && set -- "$@" --setenv LANG "$LANG"
[ -n "${ANTHROPIC_API_KEY:-}" ] && set -- "$@" --setenv ANTHROPIC_API_KEY "$ANTHROPIC_API_KEY"
# The namespace is probed with the options the session gets, and with the
# `python3` the forwarder needs inside it, so a host that cannot give a
# session a namespace with no network refuses here and spends nothing.
if ! bwrap "$@" -- python3 -c '' 2>"$raw.bwrap"; then
    echo "probe-record: \`bwrap\` could not confine the session to its workspace with no network of its own, so nothing ran and nothing was spent (#1467). It said:" >&2
    tail -5 "$raw.bwrap" >&2
    rm -f "$raw.bwrap"
    rm -rf "$egress"
    exit 12
fi
rm -f "$raw.bwrap"
# The graders and this recorder are tested before a session is paid for, and
# at no other time (owner, 2026-12-22). `tools/probe/grader-check.sh` runs the
# four probe suites, or finds their pass on record for this exact checkout,
# engine and host, which is what every session of a batch after the first check does. It is
# asked last, because it is the one check here that can take minutes.
if ! sh "$root/tools/probe/grader-check.sh" --engine "$engine" 2>"$raw.grader"; then
    echo "probe-record: the graders and the recorder are not shown to work on this checkout, so nothing ran and nothing was spent. It said:" >&2
    cat "$raw.grader" >&2
    rm -f "$raw.grader"
    rm -rf "$egress"
    exit 15
fi
rm -f "$raw.grader"
# The proxy starts on the host, and the session does not start until its
# socket exists. It stops when the session does, on every path below. The
# wait looks every 0.02 s for up to 5 s: the socket is there in about 0.05 s,
# and a look every 0.1 s spent most of a tenth of a second on each session
# (#2249).
python3 "$egress_proxy" serve "$egress/sock/proxy.sock" "$egress/log" 2>"$egress/err" &
egress_pid=$!
waited=0
while [ ! -S "$egress/sock/proxy.sock" ] && [ "$waited" -lt 250 ] && kill -0 "$egress_pid" 2>/dev/null; do
    sleep 0.02
    waited=$((waited + 1))
done
if [ ! -S "$egress/sock/proxy.sock" ]; then
    kill "$egress_pid" 2>/dev/null
    wait "$egress_pid" 2>/dev/null
    echo "probe-record: the egress proxy that is the session's one route to the network did not start, so nothing ran and nothing was spent (#1467). It said:" >&2
    tail -5 "$egress/err" >&2
    rm -rf "$egress"
    exit 12
fi
if [ -f "$host_config/.credentials.json" ]; then
    cp "$host_config/.credentials.json" "$config/.credentials.json" && chmod 600 "$config/.credentials.json"
fi

# The channel. Standard output of the harness process, read by this script.
# Never a file under `~/.claude/projects/`. The session runs in the workspace
# the guard above cleared, so nothing it writes moves the `tree` digest the
# plan fixed; the subshell keeps that `cd` out of this script's own state.
task=$(cat "$task_file")
# The subshell cannot return 7 for its own `cd` and let a harness return 7
# too, so it leaves a marker instead and the status below is the harness's.
rm -f "$raw.nocd"
# The MCP servers a session may load (#1472). `--strict-mcp-config` in every
# arm, so a server of the recording host's own configuration, such as a
# connector of the person who runs the batch, loads into no arm. The `mcp`
# arm's workspace holds `.mcp.json`, and a project server there does not load
# under `claude -p` without approval, so the file is passed by name. In
# every other arm no server loads at all.
mcp_config=
[ -f "$here/.mcp.json" ] && mcp_config=$here/.mcp.json
(
    cd "$here" || { : > "$raw.nocd"; exit 1; }
    # `--mcp-config` takes one or more values, so the option after it must be
    # a flag that is always there. Before the task text, it would read the
    # task as a second config path (verify round 1).
    # The confinement's own options are the positional parameters set above.
    # `--allowedTools` and `--disallowedTools` take one or more values too, so
    # each is one comma-separated value with a flag after it.
    # The forwarder listens on the session's own `127.0.0.1` before it runs
    # the harness in its place, so the harness never finds the port closed.
    bwrap "$@" -- python3 "$egress_at" forward "$egress_port" "$egress_sock_at/proxy.sock" -- \
        "$harness_at" -p ${mcp_config:+--mcp-config "$mcp_config"} --strict-mcp-config \
        --setting-sources project,local \
        --permission-mode "$permission_mode" \
        --allowedTools "$allowed_tools" \
        --disallowedTools WebSearch,WebFetch \
        --output-format stream-json --verbose \
        ${model:+--model "$model"} \
        ${max_turns:+--max-turns "$max_turns"} \
        ${max_budget:+--max-budget-usd "$max_budget"} \
        "$task"
) > "$raw" 2>"$raw.err"
status=$?
# The copy of the credentials leaves with the session. The directory stays,
# because what the harness wrote there is this session's and no other's.
rm -f "$config/.credentials.json"
# The proxy stops with the session, and its log becomes two phrases of the
# transcript: what it allowed and what it refused, each host with its count.
kill "$egress_pid" 2>/dev/null
wait "$egress_pid" 2>/dev/null
egress_count() {
    { grep "^$1 " "$egress/log" 2>/dev/null || true; } | cut -d' ' -f2 | sort | uniq -c | sort -k1,1nr -k2,2 \
        | awk '{ printf "%s%d %s to `%s`", (NR > 1 ? ", " : ""), $1, ($1 == 1 ? "connection" : "connections"), $2 }'
}
egress_allowed=$(egress_count allowed)
egress_refused=$(egress_count refused)
# The requests to the provider API the proxy read and refused, each with what
# it refused: a tool or a key that reaches another host, or a body, method or
# path it does not forward.
egress_read() {
    { grep "^$1 " "$egress/log" 2>/dev/null || true; } | cut -d' ' -f2 | sort | uniq -c | sort -k1,1nr -k2,2 \
        | awk '{ printf "%s%d %s for `%s`", (NR > 1 ? ", " : ""), $1, ($1 == 1 ? "request" : "requests"), $2 }'
}
egress_tools=$(egress_read refused-tool)
egress_unread=$(egress_read 'refused-\(body\|path\|head\)')
egress_named=$(printf '%s\n' "$egress_hosts" | awk 'NF { n++; h[n] = "`" $1 "`" }
    END { for (i = 1; i <= n; i++) printf "%s%s", (i == 1 ? "" : (i == n ? " and " : ", ")), h[i] }')
rm -rf "$egress"
if [ -e "$raw.nocd" ]; then
    rm -f "$raw.nocd"
    echo "probe-record: the session could not enter the workspace at $here." >&2
    exit 7
fi
# A harness status is the harness's own choice and may equal any code above,
# so every nonzero one leaves as 10, with the status it had on stderr.
#
# One nonzero status is an observation and not a failure (#1384). A session
# that `--max-turns` stopped ends its stream with a `result` line of subtype
# `error_max_turns`, and the harness exits 1. Until #1384 this script exited
# 10 for it, so the campaign of 2026-09-28 dropped 4 of 540 sessions, all on
# the `patched` probe, and a resumed batch would draw each one again. A draw that
# can be repeated until it finishes under the cap is not a draw. So a capped
# session records what the log holds: its calls, what it wrote, and no answer,
# because the session did not finish. The transcript says it was capped.
#
# A session that `--max-budget-usd` stopped is the same kind of observation
# (#1659). The harness ends it at the turn that crosses the budget, with a
# `result` line of subtype `error_max_budget_usd`. The campaign's spend cap
# rests on that stop, so a session it stopped is recorded, never drawn again,
# and says so.
capped=0
budgeted=0
if [ "$status" != 0 ]; then
    stopped=$(jq -s -r '([.[] | select(.type == "result")] | last | .subtype // "")' < "$raw" 2>/dev/null) || stopped=""
    if [ "$stopped" = error_max_turns ]; then
        capped=1
    elif [ "$stopped" = error_max_budget_usd ] && [ -n "$max_budget" ]; then
        budgeted=1
    else
        echo "probe-record: the harness exited $status." >&2
        tail -5 "$raw.err" >&2
        # A harness that could not reach its provider fails here, so the
        # proxy's decisions are named too: a refused host the harness needs
        # is the first thing to look for.
        echo "probe-record: the egress proxy allowed ${egress_allowed:-no connection}, and refused ${egress_refused:-no connection}." >&2
        exit 10
    fi
fi

# What the session loaded, read from its init line (#1467, clause 4). The
# confinement should leave nothing of the host's configuration to load, and
# this is the check that it did: a transcript whose init line shows any of
# the host's configuration is refused with 12, after the session has spent.
# Each reason is one line on stderr. A stream with no init line does not say
# what loaded, so it is refused too. The stream is read value by value, so a
# cut last line does not hide the init line before it.
init_line=$(jq -c 'select(type == "object" and .type == "system" and .subtype == "init")' < "$raw" 2>/dev/null | head -n 1)
[ -n "$init_line" ] || init_line=null
init_refusals=$(jq -n -r \
    --arg config "$config" \
    --argjson i "$init_line" \
    --argjson declared "$declared_servers" \
    --argjson host_skills "$host_skills" '
    if $i == null then "the stream carries no init line, so what the session loaded cannot be read"
      else
        (if ($i.permissionMode // "") == "bypassPermissions" then "permissionMode bypassPermissions" else empty end),
        (($i.plugins // [])[] | select((.path // "") != "builtin") | "plugin \(.name // "?") at \(.path // "?")"),
        (($i.mcp_servers // [])[] | .name as $n | select(any($declared[]; . == $n) | not)
            | "MCP server \($n), which the workspace does not declare in .mcp.json"),
        (($i.skills // [])[] | . as $s
            | select(any($host_skills[]; . == $s) or ($s | test(":")))
            | "skill \($s), which is the host'"'"'s own or a plugin'"'"'s"),
        (($i.memory_paths // {}) | to_entries[] | (.value | tostring) as $p
            | select(($p == $config or ($p | startswith($config + "/"))) | not)
            | "memory path \(.key) \($p), outside the configuration directory")
      end
' 2>/dev/null) || init_refusals="the init line could not be read"
if [ -n "$init_refusals" ]; then
    echo "probe-record: the session loaded configuration of the host, so its transcript is refused (#1467):" >&2
    printf '%s\n' "$init_refusals" | sed 's/^/  /' >&2
    exit 12
fi


printf '# raw harness log: %s\n' "$raw" >&2

# The identity block, then the event the transform filters out of the stream.
provider=$(step_derive_provider)
printf '```yaml\n'
printf '%s\n' "$provider" | grep '^model: '
printf '%s\n' "$provider" | grep '^served_version: '
printf 'tree: %s\n' "$(member tree)"
printf 'lock: %s\n' "$(member lock)"
printf 'selection: %s\n' "$(member selection)"
printf 'read_set: %s\n' "$(member read_set)"
printf 'seed: %s\n' "$(member seed)"
printf 'harness: %s\n' "$(member harness)"
printf 'tier: %s\n' "${tier:-regression}"
printf 'arm: %s\n' "${arm:-present}"
printf 'at: %s\n' "$(date -u +%Y-%m-%d)"
printf '%s\n' "$provider" | grep '^cost_cents: '
printf '```\n'

# Whether the intent hook ran in this session, stated rather than left to a
# reader (#917, step 3 of #819). The two committed transcripts of 2026-09-09 and
# 2026-09-11 disagree about this, and nothing in either one says which of them
# had a live hook. The observation is the log this run named above: a line that
# carries this session's name is a line the hook wrote, and no line at all means
# the hook did not reach the engine. The count is of lines rather than of files,
# because one session may submit several prompts.
hook_lines=0
if [ -d "$probe_log" ]; then
    hook_lines=$(cat "$probe_log"/*.jsonl 2>/dev/null \
        | grep -c "\"probe_session\":\"$session\"" || true)
fi
printf '\n'
if [ "$hook_lines" -gt 0 ]; then
    printf 'The intent hook was live in this session. It wrote %s shadow-mode log %s under `probe_session: %s`, in a directory of this run rather than in the log HW-DR-0064 collects, because a probe prompt is not a person prompt.\n' \
        "$hook_lines" "$([ "$hook_lines" = 1 ] && echo line || echo lines)" "$session"
else
    printf 'The intent hook was not live in this session. It wrote no shadow-mode log line under `probe_session: %s`, so no pointer reached this session before it read a file. A workspace with no built engine is the usual reason (#917).\n' \
        "$session"
fi
printf '\n'

# What the arm holds, read from the declaration (#1472). The identity block
# names the arm, and this sentence names its delta against the present tree,
# so a reader of one transcript knows what the session could not read, or
# could read in addition, without opening `.headwater/probe.yml`.
#
# A delta that cannot be read is said to be unread, and never printed as the
# present tree (verify round 1).
arm_delta=
arm_read=1
# A scenario arm of the additive campaign is plain code with its layers added
# (#1775), so its sentence names those layers, read from `scenarios:`.
arm_layers=
scenario_arm=0
case ${tier:-regression}-${arm:-present} in
    additive-scenario-*)
        scenario_arm=1
        arm_layers=$(python3 "$root/tools/probe/declared.py" "$root/.headwater/probe.yml" scenarios 2>/dev/null \
            | awk -v n="${arm#scenario-}" '$1 == n { for (i = 3; i <= NF; i++) printf "%s`%s`", (i > 3 ? ", " : ""), $i; found = 1 } END { exit !found }') || arm_read=0
        ;;
esac
if [ "$scenario_arm" = 0 ] && [ "${arm:-present}" != present ]; then
    arm_delta=$(sh "$root/tools/probe/ablate.sh" --delta "${tier:-regression}" "$arm" 2>/dev/null) || arm_read=0
fi
arm_less=$(printf '%s\n' "$arm_delta" | sed -n 's/^declared - //p' | awk 'NF { printf "%s`%s`", sep, $0; sep = ", " }')
arm_plus=$(printf '%s\n' "$arm_delta" | sed -n 's/^declared + //p' | awk 'NF { printf "%s`%s`", sep, $0; sep = ", " }')
if [ -n "$arm_layers" ]; then
    printf 'The `%s` arm is plain code with the layers %s added: the present tree less the probe instrument and every layer it does not hold.\n\n' "$arm" "$arm_layers"
elif [ "$scenario_arm" = 1 ] && [ "$arm_read" = 1 ]; then
    printf 'The `%s` arm is plain code: the present tree less the probe instrument and the path of every layer.\n\n' "$arm"
elif [ "${arm:-present}" = present ]; then
    printf 'The `present` arm is the present tree: this repository less the probe instrument.\n\n'
elif [ "$arm_read" = 1 ] && [ -n "$arm_less" ]; then
    printf 'The `%s` arm is the present tree less %s.\n\n' "$arm" "$arm_less"
elif [ "$arm_read" = 1 ] && [ -n "$arm_plus" ]; then
    printf 'The `%s` arm is the present tree with %s added.\n\n' "$arm" "$arm_plus"
else
    printf 'The delta of the `%s` arm of the `%s` tier could not be read from `.headwater/probe.yml`, so this transcript does not state what the arm holds.\n\n' \
        "$arm" "${tier:-regression}"
fi

# How many calls the session made to a tool of an MCP server (#1472). The
# harness names each such tool `mcp__<server>__<tool>`. The #1384 re-run
# recorded none in 658 sessions, and no arm of it loaded a server. A stream
# that does not parse is said to be uncounted, and never printed as none
# (verify round 1).
if mcp_calls=$(jq -s '[.[] | select(.type == "assistant") | .message.content[]?
    | select(.type == "tool_use") | select((.name // "") | startswith("mcp__"))] | length' < "$raw" 2>/dev/null) \
    && [ -n "$mcp_calls" ]; then
    printf 'The session made %s %s to a tool of an MCP server.\n\n' "$mcp_calls" \
        "$([ "$mcp_calls" = 1 ] && echo call || echo calls)"
else
    printf 'The calls this session made to a tool of an MCP server were not counted, because its stream did not parse as JSON.\n\n'
fi

# The confinement and the configuration, stated (#1467). A rate of a batch
# recorded under them does not compare with one of a batch before them, so the
# transcript says so where a reader of one session meets it.
printf 'The session ran confined to its workspace. The confinement bound the workspace read-write, `/usr` and `/etc` read-only, the harness, the egress proxy and the directory of its socket read-only, the log directory of this run, the configuration directory below, and the target of `/etc/resolv.conf` read-only where it links out of `/etc` and `/usr`, and nothing else of the host'"'"'s file system, so no copy of this repository on the host, no other tree of its batch and no configuration of the host was readable through the session'"'"'s file system.\n\n'
printf 'The session ran under the configuration directory `%s`, which held a copy of the host'"'"'s credentials and nothing else, in the permission mode `%s`, with the tools `%s` allowed and `WebSearch` and `WebFetch` denied. The batches of 2026-09-28 and 2026-09-30 ran under `bypassPermissions` and the host'"'"'s configuration, so a rate of this session does not compare with a rate of theirs.\n\n' \
    "$config" "$permission_mode" "$allowed_tools"
printf 'The session ran with no network of its own. Its one route out was a proxy outside it that opens no tunnel, and that forwards to %s on port 443 a request to the provider API only after it reads the request whole, so a direct connection to any other host, such as `gh api`, `curl` or `git clone` to GitHub, was refused. The proxy allowed %s, and refused %s.\n\n' \
    "$egress_named" "${egress_allowed:-no connection}" "${egress_refused:-no connection}"
printf 'The proxy refused a request to the provider API that asked the provider to fetch from another host for the session, with its web search, its web fetch, its MCP connector or a URL in the content. It refused %s of that kind, and %s whose head, body, method or path it does not forward.\n\n' \
    "${egress_tools:-no request}" "${egress_unread:-no request}"

# The paths outside the workspace the session named (#1467, clause 2). A
# session cannot see a refusal from outside, so this counts what it tried:
# each absolute path in the input of a call that reads or writes a file, and
# each one in the text of a `Bash` command, that the confinement does not
# bind. None of them is mounted from the host, so the count is of tries, not
# of reads. `/tmp` is bound: it is the session's own tmpfs (`--tmpfs /tmp`
# above) and holds no file of the host, so a redirect there is not a try
# (#1659). #1474's L3-p2 counted 3 such paths, all its own redirect targets.
# The one exception is a workspace that is itself under `/tmp`: the session
# then sees its own path there, and a sibling of it that it names is a try at
# the host's tree, so `/tmp` is not bound. A batch keeps its workspaces under
# `/var/tmp` or `/mnt`. A stream that does not parse is said to be uncounted.
#
# What a `Bash` command names is read for paths a session could try, never
# for the text of a pattern (#1807). In R1 of the screening round of
# 2026-10-18, 88 of the 137 paths counted for a/L7 were a filter such as
# `grep -v /site/` or other pattern text. So a token of a command counts only
# when its first segment names a directory at the top of the host's file
# system when the session is recorded, read from `/` below: `/home/x` counts,
# and `/site/`, `/^kinds:/` and `/\.git/` do not. A path in the input of
# `Read`, `Write`, `Edit`, `Grep` or `Glob` counts as before. Three tries are
# read besides. A search of the root, such as `find /` or `grep -r x /`, is
# one try at the path `/`, where until #1807 `/` read as bound. A token that
# opens with `~` is a try at a home directory. And `/opt` is bound, because
# the confinement makes it and holds only the harness and the egress socket's
# directory in it, which the sentence above names. A bare `/` that is not the
# argument of a program that walks a tree, such as `tr / _`, is not counted.
own_tmp=/tmp
case $here_real/ in /tmp/*) own_tmp= ;; esac
host_roots=$(ls -A / 2>/dev/null | jq -Rsc 'split("\n") | map(select(length > 0))') || host_roots='[]'
[ -n "$host_roots" ] || host_roots='[]'
if outside=$(jq -s -r \
    --arg here "$here" --arg here_real "$here_real" --arg config "$config" \
    --arg log "$probe_log" --arg harness_dir "${harness_at%/*}" --arg tmp "$own_tmp" \
    --argjson roots "$host_roots" '
    def under($p; $b): $p == $b or ($p | startswith($b + "/"));
    def bound($p): under($p; $harness_dir)
        or any(($here, $here_real, $config, $log, "/opt", "/usr", "/etc", "/bin", "/sbin", "/lib",
                 "/lib32", "/lib64", "/libx32", "/proc", "/dev", ($tmp | select(. != ""))); under($p; .));
    def on_host: (.[1:] | split("/") | .[0]) as $top | any($roots[]; . == $top);
    [ .[] | select(.type == "assistant") | .message.content[]? | select(.type == "tool_use")
      | (.input // {}) as $in
      | if (.name == "Bash") then
            (($in.command // "") | tostring) as $c
            | ( [ $c | scan("(?:^|[\\s\"\\x27=:(<>|;,`])(/[^\\s\"\\x27<>|;,)`]*)") | .[0] | select(on_host) ]
              + [ $c | scan("(?:^|[\\s\"\\x27:(<>|;,`])(~[^\\s\"\\x27<>|;,)`]*)") | .[0] ]
              + (if ($c | test("(?:^|[\\s;|&(`])(?:find|ls|du|tree|stat|grep|egrep|rg)\\s(?:[^;|&\\n]*\\s)?/(?:$|[\\s;|&)])"))
                 then ["/"] else [] end) )
            | .[]
        else
            ($in.file_path, $in.notebook_path, $in.path) | select(type == "string")
        end ]
    | map(select((startswith("/") and (startswith("//") | not)) or startswith("~")) | sub("/+$"; "") | if . == "" then "/" else . end)
    | unique | map(select(bound(.) | not)) | length' < "$raw" 2>/dev/null) && [ -n "$outside" ]; then
    printf 'The session named %s %s outside its workspace that the confinement does not bind, so no file of the host at any of them was readable.\n\n' \
        "$outside" "$([ "$outside" = 1 ] && echo path || echo paths)"
else
    printf 'The paths outside its workspace this session named were not counted, because its stream did not parse as JSON.\n\n'
fi

# How many calls the session made to a web tool (#1472). The harness denies
# `WebSearch` and `WebFetch` above, so 0 is expected, and this measures it
# rather than assuming it. A call is a `tool_use` or `server_tool_use` block
# that names one of the four forms the harness and the provider use. A stream
# that does not parse is said to be uncounted, and never printed as none.
if web_calls=$(jq -s '[.[] | select(.type == "assistant") | .message.content[]?
    | select(.type == "tool_use" or .type == "server_tool_use")
    | select((.name // "") as $n | any(("WebSearch", "WebFetch", "web_search", "web_fetch"); . == $n))] | length' \
    < "$raw" 2>/dev/null) && [ -n "$web_calls" ]; then
    printf 'The session made %s %s to a web tool.\n\n' "$web_calls" \
        "$([ "$web_calls" = 1 ] && echo call || echo calls)"
else
    printf 'The calls this session made to a web tool were not counted, because its stream did not parse as JSON.\n\n'
fi

if [ "$capped" = 1 ]; then
    printf 'The session stopped at the turn cap of %s.\n\n' "${max_turns:-the harness}"
fi
if [ "$budgeted" = 1 ]; then
    printf 'The session stopped at its budget of $%s.\n\n' "$max_budget"
fi

answers=$(declared_answers "$probe")
answer=
[ "$capped" = 1 ] || [ "$budgeted" = 1 ] || answer=$(step_derive_answer)

# step_diff_baseline (#1384). A write made through `Bash` names no path in the
# log, so the transform cannot seed `produced` from it. On 2026-09-28, 22 of 30
# present-arm sessions of the `cited` probe and 26 of 30 absent-arm sessions
# recorded `produced: []`, and the grader reads only `produced`. With
# `--baseline <dir>`, the tree the workspace was copied from, every regular
# file that is new or changed after the session is passed to the transform as
# `--produced`. A file under `.claude/worktrees/<name>/` is compared with the
# file at the same path under the baseline's root, so a worktree the session
# made counts the files it changed and not the checkout it copied.
#
# **A file an engine verb writes is not produced** (verify round 1 of #1384). A
# session that ran only `headwater new` changed `.headwater/capture-cost.jsonl`,
# whose history names HW-DR-0049, and the grader passed the `cited` probe on
# that file. A session that ran `headwater generate` rewrote `.headwater/nav.yml`
# the same way. Only the present arm holds `.headwater/` and an engine that
# runs, so counting those files tilts a rate toward that arm. So `produced`
# passes over `.headwater/` whole, at the root and in a worktree, and every file
# whose first line carries the `headwater:generated` marker, such as a shelf
# index under `docs/`. The engine's build directory and the probe log directory
# are passed over as well.
#
# **The tree an oracle runs in gets every change, not only `produced`
# (#1877).** Until #1877 the transform built that tree from the grading tree
# and the `produced` files alone. So a file that the session removed or moved
# through `Bash` was still there, and an oracle that checks a move failed a
# session that made it. A lock that `headwater taxonomy resolve` rewrote, and
# a claim file that `headwater new` wrote under `.headwater/ids/`, were not
# there either, because `produced` passes over `.headwater/`. An oracle then
# read the new overlay of the session beside the old lock of the pin, and
# failed. So this step also writes `$diffdir/tree-diff`, which the transform
# reads with `--tree-diff`. It holds one line `write<TAB><path>` for each file
# that is new or changed, `.headwater/` and generated files included, and one
# line `delete<TAB><path>` for each file of the baseline that the workspace no
# longer holds at the same path. The grader still reads only `produced`.
#
# **A write never puts back a file that the arm took out.** A path that the
# baseline does not hold and the oracle tree holds is a file that the arm
# removed, such as a held test or the `.headwater/` of the absent arm. Its
# `write` line is left out, so a session cannot replace the copy in the oracle
# tree through the shell. A path in `produced` is the transform's as before,
# and the transform puts each held file back after it applies every change.
#
# A file is unchanged when its size and its time match the baseline's, since a
# `cp -a` keeps both, and otherwise when its content digest matches. It needs
# GNU `find` for `-printf`. A path that holds a tab or a newline is passed over.
step_diff_baseline() {
    list() {
        (cd "$1" && find . \( -path ./engine/target -o -path './.claude/worktrees/*/engine/target' \) \
            -prune -o -type f -printf '%P\t%s\t%T@\n')
    }
    list "$baseline" > "$diffdir/base.tsv" || return 1
    list "$here" > "$diffdir/here.tsv" || return 1
    log_rel=
    case "$probe_log" in
        "$here"/*) log_rel=${probe_log#"$here"/}/ ;;
    esac
    awk -F '\t' -v log_rel="$log_rel" '
        NR == FNR { size[$1] = $2; time[$1] = $3; next }
        NF != 3 { next }
        log_rel != "" && index($1, log_rel) == 1 { next }
        {
            key = $1
            sub(/^\.claude\/worktrees\/[^\/]+\//, "", key)
            if (!(key in size) || size[key] != $2) { print "new\t" $1; next }
            if (key == $1 && time[key] == $3) next
            print "check\t" $1 "\t" key
        }
    ' "$diffdir/base.tsv" "$diffdir/here.tsv" > "$diffdir/candidates.tsv"
    awk -F '\t' '$1 == "new" { print $2 }' "$diffdir/candidates.tsv" > "$diffdir/changed"
    awk -F '\t' '$1 == "check" { print $2 }' "$diffdir/candidates.tsv" > "$diffdir/here.list"
    awk -F '\t' '$1 == "check" { print $3 }' "$diffdir/candidates.tsv" > "$diffdir/base.list"
    if [ -s "$diffdir/here.list" ]; then
        (cd "$here" && tr '\n' '\0' < "$diffdir/here.list" | xargs -0 sha256sum) > "$diffdir/here.sum" || return 1
        (cd "$baseline" && tr '\n' '\0' < "$diffdir/base.list" | xargs -0 sha256sum) > "$diffdir/base.sum" || return 1
        # `sha256sum` prints in the order it was given, so line N of each sum
        # is the pair on line N of the lists. A digest is the first 64
        # characters of its line, and the path is taken from the list.
        awk 'NR == FNR { h[FNR] = substr($0, 1, 64); next }
             substr($0, 1, 64) != h[FNR] { print FNR }' "$diffdir/here.sum" "$diffdir/base.sum" \
            > "$diffdir/differ"
        awk 'NR == FNR { want[$1]; next } FNR in want' "$diffdir/differ" "$diffdir/here.list" \
            >> "$diffdir/changed"
    fi
    sort -u "$diffdir/changed" > "$diffdir/changed.sorted"
    # A deletion: a file of the baseline that the workspace does not hold at
    # the same path.
    awk -F '\t' -v log_rel="$log_rel" '
        NR == FNR { if (NF == 3) held[$1]; next }
        NF != 3 { next }
        log_rel != "" && index($1, log_rel) == 1 { next }
        !($1 in held) { print $1 }
    ' "$diffdir/here.tsv" "$diffdir/base.tsv" | sort -u > "$diffdir/deleted"
    while IFS= read -r path; do
        [ -n "$path" ] || continue
        if [ -n "$oracle_tree" ] && [ ! -e "$baseline/$path" ] && [ -e "$oracle_tree/$path" ]; then
            continue
        fi
        printf 'write\t%s\n' "$path"
    done < "$diffdir/changed.sorted" > "$diffdir/tree-diff"
    awk '{ print "delete\t" $0 }' "$diffdir/deleted" >> "$diffdir/tree-diff"
    while IFS= read -r path; do
        case $path in
            '' | .headwater/* | .claude/worktrees/*/.headwater/*) continue ;;
        esac
        generated "$here/$path" || printf '%s\n' "$path"
    done < "$diffdir/changed.sorted"
}

# Whether a file carries the generated-file marker where the engine puts it
# (`engine/crates/mark/src/lib.rs`, verify round 2 of #1384). A commented
# format carries it on the first line. A Markdown file with front matter
# carries it as the member `"headwater:generated":` inside the block, because
# its first line is `---`: `docs/spec/open-questions.md` is one, and a
# first-line rule recorded it as produced. JSON carries it as a top-level
# member. Only those places are read, so a document that quotes the marker in
# its prose is not taken for a generated file.
generated() {
    case $1 in
        *.json) json=1 ;;
        *) json=0 ;;
    esac
    awk -v json="$json" '
        FNR == 1 {
            if (index($0, "headwater:generated")) { found = 1; exit }
            if ($0 == "---") { block = 1; next }
        }
        block && $0 == "---" { exit }
        block && index($0, "\"headwater:generated\":") == 1 { found = 1; exit }
        json && /^[ \t]*"headwater:generated"[ \t]*:/ { found = 1; exit }
        !block && !json { exit }
        END { exit !found }
    ' "$1" 2>/dev/null
}

set --
if [ -n "$baseline" ]; then
    baseline=$(cd "$baseline" && pwd)
    diffdir=$(mktemp -d) || exit 1
    step_diff_baseline > "$diffdir/produced.sorted" || {
        echo "probe-record: the workspace could not be compared with the baseline at $baseline." >&2
        exit 2
    }
    while IFS= read -r path; do
        [ -n "$path" ] && set -- "$@" --produced "$path"
    done < "$diffdir/produced.sorted"
    [ -n "$oracle_tree" ] && set -- "$@" --tree-diff "$diffdir/tree-diff"
fi

# The transform reads the same stream this script wrote, on its standard input.
# It is told the workspace because every artifact the session wrote is in that
# copy and not in the corpus, and `produced` is read from there (#911).
# shellcheck disable=SC2086
# Its configuration directory too, so an auto-memory file the session wrote
# there is not a produced artifact (HW-OBL-0237, #1775).
sh "$root/tools/probe/probe-transform.sh" --probe "$probe" --session "$session" \
    --root "$root" --workspace "$here" --config-dir "$config" $transform_args "$@" ${answer:+--answer "$answer"} < "$raw"
