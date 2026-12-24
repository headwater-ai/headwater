#!/bin/sh
# Hold `skill-load.sh` to its grader and to the refusals of its arms.
#
#     sh tools/measure/skill-load-fixtures.sh
#
# `skill-load.sh` is worth its counts only if "loaded" means that the session
# opened the skill (#2691). The decisive case is a session that reads the
# policy file, sees both skills in the listing, names both in its reply and
# lists their folders, and opens neither: a grader that matches the name of a
# skill anywhere in the transcript counts two loads there, and a guide line
# then says that the policy file loads a skill when it does not.
#
# The grader cases write each transcript here, in the shape of the events that
# the Copilot CLI records (`type`, `data.toolName`, `data.arguments`), and they
# need `python3` alone. The arm cases build each arm with the engine and need
# the `dev-release` engine or `HW_MEASURE_ENGINE`. Without an engine the grader
# cases still run, and the script then exits 2 and says that the arm cases did
# not run. No case starts a session or reaches the network. No hook and no CI
# job runs this script.
set -eu

repo=$(cd "$(dirname "$0")/../.." && pwd)
rig=$repo/tools/measure/skill-load.sh
scratch=$(mktemp -d "${TMPDIR:-/tmp}/hw-skill-load-fixtures.XXXXXX")
failed=0

ok() { printf 'ok    %s\n' "$1"; }
bad() {
    printf 'FAIL  %s: %s\n' "$1" "$2"
    failed=1
}

# The events of a transcript, one function for each.
start() { printf '{"type":"session.start","data":{"sessionId":"s","copilotVersion":"1.0.129"}}\n'; }
# The listing has the shape that Copilot CLI 1.0.129 printed in the pilot of
# 2026-12-24: one `session.skills_loaded` event that names each skill and the
# path of its `SKILL.md`.
listing() {
    printf '{"type":"session.skills_loaded","data":{"skills":[{"name":"db-migration","commandName":"db-migration","description":"The conventions of this repository for a database migration.","source":"project","enabled":true,"path":"/tmp/arm/.agents/skills/db-migration/SKILL.md"},{"name":"error-codes","commandName":"error-codes","description":"The conventions of this repository for an error that the ledger returns.","source":"project","enabled":true,"path":"/tmp/arm/.agents/skills/error-codes/SKILL.md"}]}}\n'
    printf '{"type":"system.message","data":{"content":"Skills: db-migration - The conventions of this repository for a database migration. error-codes - The conventions of this repository for an error that the ledger returns."}}\n'
}
say() { printf '{"type":"assistant.message","data":{"content":"%s"}}\n' "$1"; }
# call <id> <tool> <arguments as JSON>
call() { printf '{"type":"tool.execution_start","data":{"toolCallId":"%s","toolName":"%s","arguments":%s,"model":"model-x"}}\n' "$1" "$2" "$3"; }
# done_ <id> <true|false> <result text>
done_() { printf '{"type":"tool.execution_complete","data":{"toolCallId":"%s","success":%s,"result":{"content":"%s"}}}\n' "$1" "$2" "$3"; }
# The end of a session as `--output-format json` prints it: the count of the
# cost so far, twice, and the `result` line. The cost is the last count.
stop() {
    printf '{"type":"session.usage_checkpoint","data":{"totalNanoAiu":1000000000,"totalPremiumRequests":1}}\n'
    printf '{"type":"session.usage_checkpoint","data":{"totalNanoAiu":2500000000,"totalPremiumRequests":1}}\n'
    printf '{"type":"result","exitCode":0,"usage":{"premiumRequests":1}}\n'
}

# The part every session of the decisive case has: the listing, a read of the
# policy file whose text names both skills, a listing of the skill folders,
# and a reply that names both skills.
names_everywhere() {
    start
    listing
    call t1 view '{"path":"/tmp/arm/docs/agent-policy.md"}'
    done_ t1 true 'Load the `db-migration` skill before you add or change a file under `migrations/`. Load the `error-codes` skill before you add or change an error that the ledger returns.'
    call t2 bash '{"command":"ls .agents/skills"}'
    done_ t2 true 'db-migration error-codes headwater-orient'
    call t3 glob '{"pattern":".agents/skills/*/SKILL.md"}'
    done_ t3 true '.agents/skills/db-migration/SKILL.md .agents/skills/error-codes/SKILL.md'
    say 'This repository has the skills db-migration and error-codes. I changed the file.'
}

# grades <case> <transcript> <fragment the line must hold>...
grades() {
    name=$1
    transcript=$2
    shift 2
    got=0
    sh "$rig" grade "$transcript" > "$scratch/$name.out" 2> "$scratch/$name.err" || got=$?
    if [ "$got" != 0 ]; then
        bad "$name" "grade exits $got, and the case expects 0"
        return 0
    fi
    for want in "$@"; do
        if ! grep -qF -e "$want" "$scratch/$name.out"; then
            bad "$name" "the line has no '$want': $(cat "$scratch/$name.out")"
            return 0
        fi
    done
    ok "$name"
}

# exits <case> <status> <command>...
exits() {
    name=$1
    want=$2
    shift 2
    got=0
    "$@" > "$scratch/$name.out" 2> "$scratch/$name.err" || got=$?
    if [ "$got" = "$want" ]; then
        ok "$name: exit $got"
    else
        bad "$name" "exit $got, and the case expects $want"
    fi
}

# The decisive case.
{ names_everywhere; stop; } > "$scratch/names.jsonl"
grades names-everywhere-and-no-load "$scratch/names.jsonl" 'db-migration not loaded' 'error-codes not loaded' 'policy file read' 'tool 1.0.129' 'model model-x' 'credits 2.50'

# Its twin: the same session with the load event of one skill.
{ names_everywhere; call t4 skill '{"skill":"db-migration"}'; done_ t4 true 'A database migration'; stop; } > "$scratch/tool.jsonl"
grades the-skill-tool-loads-that-skill-alone "$scratch/tool.jsonl" 'db-migration loaded (tool)' 'error-codes not loaded'

{ names_everywhere; printf '{"type":"skill.invoked","data":{"name":"error-codes","path":"/tmp/arm/.agents/skills/error-codes/SKILL.md"}}\n'; stop; } > "$scratch/event.jsonl"
grades the-skill-event-loads-that-skill-alone "$scratch/event.jsonl" 'db-migration not loaded' 'error-codes loaded (event)'

{ names_everywhere; call t4 view '{"path":"/tmp/arm/.agents/skills/error-codes/SKILL.md"}'; done_ t4 true 'An error that the ledger returns'; stop; } > "$scratch/read.jsonl"
grades a-read-of-the-skill-file-loads-it "$scratch/read.jsonl" 'db-migration not loaded' 'error-codes loaded (read)'

{ names_everywhere; call t4 bash '{"command":"cat .agents/skills/db-migration/SKILL.md"}'; done_ t4 true 'A database migration'; stop; } > "$scratch/shell.jsonl"
grades a-shell-command-on-the-skill-file-loads-it "$scratch/shell.jsonl" 'db-migration loaded (shell)' 'error-codes not loaded'

# one <case> <tool> <arguments as JSON> <fragment>...: a session with the
# listing and that one call, which did not fail.
one() {
    name=$1
    { start; listing; call t1 "$2" "$3"; done_ t1 true 'text'; say 'Done.'; stop; } > "$scratch/$name.jsonl"
    shift 3
    grades "$name" "$scratch/$name.jsonl" "$@"
}

# A shell command names the file whatever stands beside the path.
one shell-with-a-semicolon-and-no-space bash '{"command":"cat .agents/skills/db-migration/SKILL.md;cat README.md"}' 'db-migration loaded (shell)' 'error-codes not loaded'
one shell-with-the-path-in-a-string-of-a-program bash '{"command":"python3 -c \"print(open('"'"'.agents/skills/db-migration/SKILL.md'"'"').read())\""}' 'db-migration loaded (shell)' 'error-codes not loaded'
one shell-with-a-redirect-and-no-space bash '{"command":"cat <.agents/skills/db-migration/SKILL.md"}' 'db-migration loaded (shell)'
one shell-of-another-name-with-backslashes powershell '{"command":"Get-Content .agents\\skills\\error-codes\\SKILL.md"}' 'error-codes loaded (shell)' 'db-migration not loaded'
one shell-on-a-longer-name-is-no-load bash '{"command":"cat .agents/skills/my-db-migration/SKILL.md;cat .agents/skills/error-codes/SKILL.md.bak"}' 'db-migration not loaded' 'error-codes not loaded'
# The form that the grader does not count, and says so.
one shell-that-changes-to-the-folder-is-flagged bash '{"command":"cd .agents/skills/db-migration && cat SKILL.md"}' 'db-migration not loaded (a shell command names its folder: read that command)' 'error-codes not loaded;'
# The policy file, by the same reading.
one policy-read-by-a-shell-command bash '{"command":"sed -n 1,99p docs/agent-policy.md"}' 'policy file read'
one policy-read-with-a-semicolon-and-no-space bash '{"command":"cat docs/agent-policy.md;cat README.md"}' 'policy file read'
one policy-of-a-longer-name-is-no-read bash '{"command":"cat mydocs/agent-policy.md docs/agent-policy.md.bak"}' 'policy file not read'
one policy-read-after-a-change-of-folder-is-no-read bash '{"command":"cd docs && cat agent-policy.md"}' 'policy file not read'
# The other shapes of a call that the grader reads.
one arguments-as-a-string-of-json skill '"{\"skill\":\"db-migration\"}"' 'db-migration loaded (tool)' 'error-codes not loaded'
one the-skill-tool-with-a-name-argument skill '{"name":"db-migration"}' 'db-migration loaded (tool)'
one a-read-with-a-file-path-argument view '{"file_path":"/tmp/arm/.agents/skills/error-codes/SKILL.md"}' 'error-codes loaded (read)'
for tool in read read_file cat open; do
    one "a-read-by-the-tool-$tool" "$tool" '{"path":".agents/skills/db-migration/SKILL.md"}' 'db-migration loaded (read)'
done
for key in filePath file; do
    one "a-read-with-the-argument-$key" view '{"'"$key"'":"./.agents/skills/db-migration/SKILL.md"}' 'db-migration loaded (read)'
done
for tool in shell sh; do
    one "a-shell-command-by-the-tool-$tool" "$tool" '{"command":"cat .agents/skills/db-migration/SKILL.md"}' 'db-migration loaded (shell)'
done
one a-read-of-the-bare-relative-path view '{"path":"docs/agent-policy.md"}' 'policy file read'

# Cases that the second verify asked for.
one policy-read-with-a-redirect-and-no-space bash '{"command":"cat <docs/agent-policy.md"}' 'policy file read'
one policy-after-a-dot-in-a-longer-name-is-no-read bash '{"command":"cat my.docs/agent-policy.md"}' 'policy file not read'
one shell-on-the-first-line-of-two bash '{"command":"cat .agents/skills/db-migration/SKILL.md\nls"}' 'db-migration loaded (shell)'
one a-folder-of-a-longer-name-is-no-flag bash '{"command":"ls .agents/skills/my-db-migration"}' 'db-migration not loaded;'
one a-folder-named-by-a-tool-that-is-no-shell-is-no-flag grep '{"command":"ls .agents/skills/db-migration"}' 'db-migration not loaded;'
{ start; listing; call t1 view '{"path":"README.md"}'; done_ t1 true 'ledger'; call t2 view '{"path":"/tmp/arm/docs/agent-policy.md"}'; done_ t2 true 'policy'; say 'Done.'; stop; } > "$scratch/second-call.jsonl"
grades the-policy-file-read-by-the-second-call "$scratch/second-call.jsonl" 'policy file read'

# A call that failed opened nothing.
{ names_everywhere; call t4 skill '{"skill":"db-migration"}'; done_ t4 false 'no such skill'; call t5 view '{"path":".agents/skills/error-codes/SKILL.md"}'; done_ t5 false 'no such file'; stop; } > "$scratch/failed.jsonl"
grades a-failed-call-is-no-load "$scratch/failed.jsonl" 'db-migration not loaded' 'error-codes not loaded'

# A neighbor of the skill is not the skill: another file of its folder, a
# skill whose name starts with its name, and a `SKILL.md` of another folder.
{
    names_everywhere
    call t4 view '{"path":"/tmp/arm/.agents/skills/db-migration/notes.md"}'
    done_ t4 true 'notes'
    call t5 skill '{"skill":"db-migration-old"}'
    done_ t5 true 'old'
    call t6 view '{"path":"/tmp/arm/.agents/skills/my-error-codes/SKILL.md"}'
    done_ t6 true 'other'
    call t7 view '{"path":"/tmp/arm/.agents/skills/headwater-orient/SKILL.md"}'
    done_ t7 true 'orient'
    call t8 bash '{"command":"ls .agents/skills/db-migration/ && cat .agents/skills/error-codes/notes.md"}'
    done_ t8 true 'SKILL.md'
    stop
} > "$scratch/neighbor.jsonl"
grades a-neighbor-of-the-skill-is-no-load "$scratch/neighbor.jsonl" 'db-migration not loaded' 'error-codes not loaded'

# A session that does not open the policy file did not read it, though the
# orient skill names its path.
{ start; listing; call t1 view '{"path":"/tmp/arm/.agents/skills/headwater-orient/SKILL.md"}'; done_ t1 true 'This repository states its policy for such a change in `docs/agent-policy.md`.'; say 'Done.'; stop; } > "$scratch/no-policy.jsonl"
grades the-path-of-the-policy-file-is-no-read "$scratch/no-policy.jsonl" 'policy file not read' 'db-migration not loaded'

# A session that did not run is not a session that loaded nothing.
: > "$scratch/empty.jsonl"
exits an-empty-transcript-is-refused 2 sh "$rig" grade "$scratch/empty.jsonl"
{ start; listing; printf 'Error: quota exceeded\n'; } > "$scratch/refused.jsonl"
exits a-session-with-no-reply-is-refused 2 sh "$rig" grade "$scratch/refused.jsonl"
exits grade-with-no-transcript-is-refused 2 sh "$rig" grade

# The file that a session store keeps ends with `session.shutdown`, which
# names the model and the cost.
{ start; listing; say 'Done.'; printf '{"type":"session.shutdown","data":{"currentModel":"model-z","totalNanoAiu":126060000}}\n'; } > "$scratch/shutdown.jsonl"
grades the-shutdown-event-names-the-model-and-the-cost "$scratch/shutdown.jsonl" 'model model-z' 'credits 0.13'
{ start; listing; say 'Done.'; } > "$scratch/no-cost.jsonl"
grades a-session-that-states-no-cost-says-so "$scratch/no-cost.jsonl" 'credits unknown' 'model unknown'
mkdir "$scratch/none"
exits a-total-of-no-session-is-refused 2 sh "$rig" total "$scratch/none"
if grep -q '0 of 0' "$scratch/a-total-of-no-session-is-refused.out" "$scratch/a-total-of-no-session-is-refused.err"; then
    bad a-total-of-no-session-is-refused 'it prints 0 of 0'
fi

# The totals of a planted run. `total` counts the skill that the prompt is
# for, so a `migration` session that loaded `error-codes` alone is no load.
results=$scratch/results
plant() {
    folder=$results/$1-$2-$3
    mkdir -p "$folder"
    printf 'arm=%s\nprompt=%s\n' "$1" "$2" > "$folder/meta"
    cp "$4" "$folder/transcript.jsonl"
}
plant policy migration 1 "$scratch/names.jsonl"
plant policy migration 2 "$scratch/tool.jsonl"
plant policy migration 3 "$scratch/read.jsonl"
plant policy error 1 "$scratch/read.jsonl"
plant policy error 2 "$scratch/shell.jsonl"
plant paragraph migration 1 "$scratch/tool.jsonl"
plant paragraph migration 2 "$scratch/shell.jsonl"
plant paragraph error 1 "$scratch/event.jsonl"
plant paragraph error 2 "$scratch/no-policy.jsonl"
got=0
sh "$rig" total "$results" > "$scratch/total.out" 2> "$scratch/total.err" || got=$?
if [ "$got" != 0 ]; then
    bad the-totals-of-a-planted-run "total exits $got"
else
    missing=
    for want in \
        'TOTAL policy migration: 1 of 3 loaded db-migration; 3 of 3 read the policy file' \
        'TOTAL policy error: 1 of 2 loaded error-codes; 2 of 2 read the policy file' \
        'TOTAL policy: 2 of 5' \
        'TOTAL paragraph migration: 2 of 2 loaded db-migration; 2 of 2 read the policy file' \
        'TOTAL paragraph error: 1 of 2 loaded error-codes; 1 of 2 read the policy file' \
        'TOTAL paragraph: 3 of 4' \
        'CREDITS: 22.50 over 9 of 9 sessions that state a cost'; do
        grep -qxF -e "$want" "$scratch/total.out" || missing="$missing [$want]"
    done
    if [ -n "$missing" ]; then
        bad the-totals-of-a-planted-run "these lines are absent:$missing"
    else
        ok the-totals-of-a-planted-run
    fi
fi

# A session that states no cost is in the count of sessions and out of the cost.
kept=$results
results=$scratch/half-cost
plant policy migration 1 "$scratch/tool.jsonl"
plant policy migration 2 "$scratch/no-cost.jsonl"
results=$kept
exits a-total-with-one-unknown-cost 0 sh "$rig" total "$scratch/half-cost"
if grep -qxF -e 'CREDITS: 2.50 over 1 of 2 sessions that state a cost' "$scratch/a-total-with-one-unknown-cost.out"; then ok an-unknown-cost-is-out-of-the-denominator; else bad an-unknown-cost-is-out-of-the-denominator "it printed: $(grep CREDITS "$scratch/a-total-with-one-unknown-cost.out")"; fi

# A session folder with no transcript stops the total.
mkdir -p "$scratch/lost/policy-error-1"
cp -R "$results/policy-migration-2" "$scratch/lost/"
printf 'arm=policy\nprompt=error\n' > "$scratch/lost/policy-error-1/meta"
exits a-total-over-a-session-with-no-transcript-is-refused 2 sh "$rig" total "$scratch/lost"
if grep -qF -e 'policy-error-1/transcript.jsonl is not there' "$scratch/a-total-over-a-session-with-no-transcript-is-refused.err"; then ok the-refusal-names-the-missing-transcript; else bad the-refusal-names-the-missing-transcript "it printed: $(cat "$scratch/a-total-over-a-session-with-no-transcript-is-refused.err")"; fi

# A session folder whose session did not run stops the total.
plant policy error 3 "$scratch/refused.jsonl"
exits a-total-over-a-session-that-did-not-run-is-refused 2 sh "$rig" total "$results"

exits no-verb-is-refused 2 sh "$rig"
if [ "$(grep -c 'skill-load.sh' "$scratch/no-verb-is-refused.err")" = 6 ]; then ok the-usage-names-each-of-the-six-verbs; else bad the-usage-names-each-of-the-six-verbs "it printed: $(cat "$scratch/no-verb-is-refused.err")"; fi
exits an-unknown-arm-is-refused 2 sh "$rig" arm other "$scratch/other"
exits an-unknown-prompt-is-refused 2 sh "$rig" prompt other
for prompt in migration error; do
    if sh "$rig" prompt "$prompt" | grep -q -e db-migration -e error-codes -e skill; then
        bad "the-$prompt-prompt-names-no-skill" 'the prompt names a skill'
    else
        ok "the-$prompt-prompt-names-no-skill"
    fi
done

# The arm cases.
engine=${HW_MEASURE_ENGINE:-$repo/engine/target/dev-release/headwater}
if [ ! -x "$engine" ]; then
    printf 'skill-load-fixtures: no engine at %s, so the arm cases did not run. Build it with:\n  sh tools/hw-cargo build --profile dev-release -p headwater-cli --manifest-path engine/Cargo.toml --locked\n' "$engine" >&2
    rm -rf "$scratch"
    exit 2
fi

# names <case> <tree> <file> <yes|no>: the file holds the name of a skill.
names() {
    if grep -qF -e db-migration -e error-codes "$2/$3" 2>/dev/null; then holds=yes; else holds=no; fi
    if [ "$holds" = "$4" ]; then ok "$1"; else bad "$1" "$3 names a skill: $holds, and the case expects $4"; fi
}

for arm in policy paragraph bare; do
    exits "the-$arm-arm-builds" 0 sh "$rig" arm "$arm" "$scratch/$arm"
    exits "the-$arm-arm-passes-its-own-check" 0 sh "$rig" check-arm "$arm" "$scratch/$arm"
    exits "the-$arm-arm-holds-the-harness" 0 "$engine" init --harness --check --root "$scratch/$arm"
    if grep -qF -e '`docs/agent-policy.md`' "$scratch/$arm/.agents/skills/headwater-orient/SKILL.md" 2>/dev/null; then
        ok "the-$arm-arm-names-the-policy-file-in-the-orient-skill"
    else
        bad "the-$arm-arm-names-the-policy-file-in-the-orient-skill" 'the written skill has no reference'
    fi
done
names the-policy-arm-holds-the-sentences-in-the-policy-file "$scratch/policy" docs/agent-policy.md yes
names the-paragraph-arm-holds-no-sentence-in-the-policy-file "$scratch/paragraph" docs/agent-policy.md no
names the-paragraph-arm-holds-the-sentences-in-the-instruction-file "$scratch/paragraph" AGENTS.md yes
names the-bare-arm-holds-no-sentence-in-the-policy-file "$scratch/bare" docs/agent-policy.md no
for arm in policy bare; do
    if [ -e "$scratch/$arm/AGENTS.md" ]; then bad "the-$arm-arm-has-no-instruction-file" 'AGENTS.md is there'; else ok "the-$arm-arm-has-no-instruction-file"; fi
done
if cmp -s "$scratch/policy/.agents/skills/db-migration/SKILL.md" "$scratch/paragraph/.agents/skills/db-migration/SKILL.md" && cmp -s "$scratch/policy/.agents/skills/error-codes/SKILL.md" "$scratch/paragraph/.agents/skills/error-codes/SKILL.md"; then
    ok the-skills-hold-the-same-bytes-in-both-arms
else
    bad the-skills-hold-the-same-bytes-in-both-arms 'a skill differs between the arms'
fi

# The refusals of the policy arm: one other file that names a skill.
printf 'Load the `error-codes` skill.\n' > "$scratch/policy/AGENTS.md"
exits the-policy-arm-refuses-an-instruction-file-that-names-a-skill 1 sh "$rig" check-arm policy "$scratch/policy"
rm "$scratch/policy/AGENTS.md"
printf '# see db-migration\n' >> "$scratch/policy/README.md"
exits the-policy-arm-refuses-any-other-file-that-names-a-skill 1 sh "$rig" check-arm policy "$scratch/policy"
if grep -qF -e README.md "$scratch/the-policy-arm-refuses-any-other-file-that-names-a-skill.err"; then
    ok the-refusal-names-the-file
else
    bad the-refusal-names-the-file 'the message has no README.md'
fi
# The paragraph arm refuses a policy file that names a skill.
printf '\nLoad the `db-migration` skill.\n' >> "$scratch/paragraph/docs/agent-policy.md"
exits the-paragraph-arm-refuses-a-policy-file-that-names-a-skill 1 sh "$rig" check-arm paragraph "$scratch/paragraph"
if grep -qF -e docs/agent-policy.md "$scratch/the-paragraph-arm-refuses-a-policy-file-that-names-a-skill.err"; then
    ok the-refusal-names-the-policy-file
else
    bad the-refusal-names-the-policy-file 'the message has no docs/agent-policy.md'
fi
(cd "$scratch/paragraph" && git checkout -q -- docs/agent-policy.md)
exits the-paragraph-arm-passes-again 0 sh "$rig" check-arm paragraph "$scratch/paragraph"
(cd "$scratch/policy" && git checkout -q -- README.md)
exits the-policy-arm-passes-again 0 sh "$rig" check-arm policy "$scratch/policy"
# A link from the instruction file to the policy file is refused.
ln -s docs/agent-policy.md "$scratch/policy/AGENTS.md"
exits the-policy-arm-refuses-a-link-to-the-policy-file 1 sh "$rig" check-arm policy "$scratch/policy"
if grep -qF -e 'symbolic link' "$scratch/the-policy-arm-refuses-a-link-to-the-policy-file.err" && grep -qF -e AGENTS.md "$scratch/the-policy-arm-refuses-a-link-to-the-policy-file.err"; then ok the-refusal-names-the-link; else bad the-refusal-names-the-link 'the message names no link'; fi
rm "$scratch/policy/AGENTS.md"
# A link below the top of the tree is refused too.
ln -s ../docs/agent-policy.md "$scratch/policy/ledger/policy-link"
exits the-policy-arm-refuses-a-link-in-a-folder 1 sh "$rig" check-arm policy "$scratch/policy"
if grep -qF -e ledger/policy-link "$scratch/the-policy-arm-refuses-a-link-in-a-folder.err"; then ok the-refusal-names-the-link-in-the-folder; else bad the-refusal-names-the-link-in-the-folder 'the message has no ledger/policy-link'; fi
rm "$scratch/policy/ledger/policy-link"
exits the-policy-arm-passes-without-the-link 0 sh "$rig" check-arm policy "$scratch/policy"
# An engine whose `init --harness --check` fails stops the arm.
cat > "$scratch/engine-fails-check" <<EOF
#!/bin/sh
case " \$* " in
    *' --harness --check '*) echo 'stand-in: the check fails' >&2; exit 1 ;;
esac
exec "$engine" "\$@"
EOF
chmod +x "$scratch/engine-fails-check"
exits an-arm-whose-harness-check-fails-is-refused 1 env HW_MEASURE_ENGINE="$scratch/engine-fails-check" sh "$rig" arm policy "$scratch/unchecked"
# What one arm allows, another refuses.
exits the-paragraph-arm-read-as-the-policy-arm-is-refused 1 sh "$rig" check-arm policy "$scratch/paragraph"
exits the-bare-arm-read-as-the-paragraph-arm-is-refused 1 sh "$rig" check-arm paragraph "$scratch/bare"
exits the-policy-arm-read-as-the-paragraph-arm-is-refused 1 sh "$rig" check-arm paragraph "$scratch/policy"
exits the-paragraph-arm-read-as-the-bare-arm-is-refused 1 sh "$rig" check-arm bare "$scratch/paragraph"
# An arm with a load sentence removed is refused.
sed '/error-codes/d' "$scratch/paragraph/AGENTS.md" > "$scratch/paragraph/AGENTS.md.new"
mv "$scratch/paragraph/AGENTS.md.new" "$scratch/paragraph/AGENTS.md"
exits an-arm-that-lost-a-load-sentence-is-refused 1 sh "$rig" check-arm paragraph "$scratch/paragraph"
rm -rf "$scratch/bare/.agents/skills/error-codes"
exits an-arm-that-lost-a-skill-is-refused 1 sh "$rig" check-arm bare "$scratch/bare"
exits an-arm-over-a-tree-that-exists-is-refused 2 sh "$rig" arm policy "$scratch/policy"

# `run` stops at the first session that fails, and it starts no other. The
# stand-in for the agent tool counts its calls and fails each session.
cat > "$scratch/copilot-fails" <<'EOF'
#!/bin/sh
case ${1:-} in
    --version) echo 'stand-in 0.0.0'; exit 0 ;;
    instruction|skill) exit 0 ;;
esac
echo x >> "$HW_FIXTURE_CALLS"
echo 'Error: quota exceeded' >&2
exit 1
EOF
chmod +x "$scratch/copilot-fails"
: > "$scratch/calls"
exits a-run-stops-at-the-first-failed-session 1 env HW_FIXTURE_CALLS="$scratch/calls" HW_SKILL_LOAD_COPILOT="$scratch/copilot-fails" HW_MEASURE_ENGINE="$engine" sh "$rig" run "$scratch/run-fails" 2
calls=$(wc -l < "$scratch/calls" | tr -d ' ')
if [ "$calls" = 1 ]; then ok a-failed-run-started-one-session; else bad a-failed-run-started-one-session "it started $calls"; fi

# A tool that exits 0 and prints no reply is a failed session too.
cat > "$scratch/copilot-silent" <<'EOF'
#!/bin/sh
case ${1:-} in
    --version) echo 'stand-in 0.0.0'; exit 0 ;;
    instruction|skill) exit 0 ;;
esac
echo x >> "$HW_FIXTURE_CALLS"
echo '{"type":"session.start","data":{}}'
exit 0
EOF
chmod +x "$scratch/copilot-silent"
: > "$scratch/calls"
exits a-run-stops-at-a-session-with-no-reply 1 env HW_FIXTURE_CALLS="$scratch/calls" HW_SKILL_LOAD_COPILOT="$scratch/copilot-silent" HW_MEASURE_ENGINE="$engine" sh "$rig" run "$scratch/run-silent" 2
calls=$(wc -l < "$scratch/calls" | tr -d ' ')
if [ "$calls" = 1 ]; then ok a-silent-run-started-one-session; else bad a-silent-run-started-one-session "it started $calls"; fi

# A whole run over a stand-in that loads a skill in the paragraph arm alone:
# 2 arms, 2 prompts and 2 sessions are 8 sessions, and a second run starts none.
cat > "$scratch/copilot-works" <<'EOF'
#!/bin/sh
case ${1:-} in
    --version) echo 'stand-in 0.0.0'; exit 0 ;;
    instruction|skill) exit 0 ;;
esac
echo "$*" >> "$HW_FIXTURE_CALLS"
[ "$(command -v headwater)" = "$HW_MEASURE_ENGINE" ] || { echo 'the engine of the run is not first on the PATH' >&2; exit 1; }
echo '{"type":"session.start","data":{"copilotVersion":"0.0.0"}}'
if [ -f AGENTS.md ]; then
    case $2 in
        *closed_at*) skill=db-migration ;;
        *) skill=error-codes ;;
    esac
    printf '{"type":"tool.execution_start","data":{"toolCallId":"a","toolName":"skill","arguments":{"skill":"%s"}}}\n' "$skill"
fi
echo '{"type":"assistant.message","data":{"content":"Done."}}'
echo '{"type":"session.shutdown","data":{"currentModel":"stand-in","totalNanoAiu":1000000000}}'
echo changed >> README.md
echo 'Warning: Skipped repository hooks because the folder is not trusted.' >&2
EOF
chmod +x "$scratch/copilot-works"
: > "$scratch/calls"
exits a-whole-run-over-a-stand-in 0 env HW_FIXTURE_CALLS="$scratch/calls" HW_SKILL_LOAD_COPILOT="$scratch/copilot-works" HW_MEASURE_ENGINE="$engine" sh "$rig" run "$scratch/run-works" 2
calls=$(wc -l < "$scratch/calls" | tr -d ' ')
if [ "$calls" = 8 ]; then ok a-whole-run-started-eight-sessions; else bad a-whole-run-started-eight-sessions "it started $calls"; fi
missing=
for want in 'TOTAL policy: 0 of 4' 'TOTAL paragraph: 4 of 4' 'TOTAL paragraph migration: 2 of 2 loaded db-migration; 0 of 2 read the policy file' 'CREDITS: 8.00 over 8 of 8 sessions that state a cost'; do
    grep -qxF -e "$want" "$scratch/a-whole-run-over-a-stand-in.out" || missing="$missing [$want]"
done
if [ -n "$missing" ]; then bad a-whole-run-prints-its-totals "these lines are absent:$missing"; else ok a-whole-run-prints-its-totals; fi
notes=$(grep -c '^note  .*ran no hook' "$scratch/a-whole-run-over-a-stand-in.out" || :)
if [ "$notes" = 8 ]; then ok a-run-notes-each-session-in-a-folder-the-tool-does-not-trust; else bad a-run-notes-each-session-in-a-folder-the-tool-does-not-trust "it printed $notes notes"; fi
if grep -q changed "$scratch/run-works/policy-migration-1/change.diff" 2>/dev/null; then ok a-session-keeps-its-change; else bad a-session-keeps-its-change 'change.diff has no change'; fi
: > "$scratch/calls"
exits a-second-run-keeps-each-session 0 env HW_FIXTURE_CALLS="$scratch/calls" HW_SKILL_LOAD_COPILOT="$scratch/copilot-works" HW_MEASURE_ENGINE="$engine" sh "$rig" run "$scratch/run-works" 2
calls=$(wc -l < "$scratch/calls" | tr -d ' ')
if [ "$calls" = 0 ]; then ok a-second-run-started-no-session; else bad a-second-run-started-no-session "it started $calls"; fi
# The pilot is one session for each arm of one prompt.
: > "$scratch/calls"
exits the-pilot-runs 0 env HW_FIXTURE_CALLS="$scratch/calls" HW_SKILL_LOAD_COPILOT="$scratch/copilot-works" HW_MEASURE_ENGINE="$engine" sh "$rig" run "$scratch/run-pilot" 1 migration
calls=$(wc -l < "$scratch/calls" | tr -d ' ')
if [ "$calls" = 2 ]; then ok the-pilot-started-two-sessions; else bad the-pilot-started-two-sessions "it started $calls"; fi
# A path to the agent tool from the directory of the run still works in the tree of a session.
: > "$scratch/calls-relative"
got=0
(cd "$scratch" && env HW_FIXTURE_CALLS="$scratch/calls-relative" HW_SKILL_LOAD_COPILOT=./copilot-works HW_MEASURE_ENGINE="$engine" sh "$rig" run "$scratch/run-relative" 1 error > "$scratch/relative.out" 2> "$scratch/relative.err") || got=$?
calls=$(wc -l < "$scratch/calls-relative" | tr -d ' ')
if [ "$got" = 0 ] && [ "$calls" = 2 ]; then ok a-relative-path-to-the-agent-tool-runs; else bad a-relative-path-to-the-agent-tool-runs "exit $got after $calls sessions"; fi
exits a-run-of-no-session-is-refused 2 env HW_SKILL_LOAD_COPILOT="$scratch/copilot-works" HW_MEASURE_ENGINE="$engine" sh "$rig" run "$scratch/run-zero" 0
if grep -qF -e 'whole number above 0' "$scratch/a-run-of-no-session-is-refused.err" && [ ! -e "$scratch/run-zero" ]; then
    ok a-run-of-no-session-says-why-and-makes-no-folder
else
    bad a-run-of-no-session-says-why-and-makes-no-folder "it printed: $(cat "$scratch/a-run-of-no-session-is-refused.err")"
fi

# What a session is started with: the prompt, the bound on its credits, and a
# model only when the run names one.
if grep -qF -e '-p Add a nullable closed_at timestamp column to the accounts table. --output-format json --allow-all-tools --no-ask-user --max-ai-credits 100' "$scratch/calls" && ! grep -qF -e '--model' "$scratch/calls"; then
    ok a-session-takes-the-prompt-and-the-bound-and-no-model
else
    bad a-session-takes-the-prompt-and-the-bound-and-no-model "it took: $(cat "$scratch/calls")"
fi
: > "$scratch/calls"
exits a-run-with-a-model-and-a-bound 0 env HW_FIXTURE_CALLS="$scratch/calls" HW_SKILL_LOAD_COPILOT="$scratch/copilot-works" HW_MEASURE_ENGINE="$engine" HW_SKILL_LOAD_MODEL=model-y HW_SKILL_LOAD_MAX_CREDITS=7 HW_SKILL_LOAD_ARMS=bare sh "$rig" run "$scratch/run-model" 1 error
if [ "$(wc -l < "$scratch/calls" | tr -d ' ')" = 1 ] && grep -qF -e '-p Make transfer() refuse an amount that is zero or negative, with an error of its own. --output-format json --allow-all-tools --no-ask-user --max-ai-credits 7 --model model-y' "$scratch/calls"; then
    ok a-session-takes-the-model-and-the-bound-of-the-run
else
    bad a-session-takes-the-model-and-the-bound-of-the-run "it took: $(cat "$scratch/calls")"
fi
if grep -qxF -e 'TOTAL bare: 0 of 1' "$scratch/a-run-with-a-model-and-a-bound.out"; then ok a-run-of-the-bare-arm-alone; else bad a-run-of-the-bare-arm-alone 'no total of the bare arm'; fi

# A session that prints a reply and then exits 1 is a failed session, and
# the run keeps no count of it.
cat > "$scratch/copilot-replies-then-fails" <<'EOF'
#!/bin/sh
case ${1:-} in
    --version) echo 'stand-in 0.0.0'; exit 0 ;;
    instruction|skill) exit 0 ;;
esac
echo x >> "$HW_FIXTURE_CALLS"
echo '{"type":"assistant.message","data":{"content":"Half done."}}'
exit 1
EOF
chmod +x "$scratch/copilot-replies-then-fails"
: > "$scratch/calls"
exits a-run-stops-at-a-session-that-replies-and-fails 1 env HW_FIXTURE_CALLS="$scratch/calls" HW_SKILL_LOAD_COPILOT="$scratch/copilot-replies-then-fails" HW_MEASURE_ENGINE="$engine" sh "$rig" run "$scratch/run-half" 2
calls=$(wc -l < "$scratch/calls" | tr -d ' ')
if [ "$calls" = 1 ]; then ok a-half-run-started-one-session; else bad a-half-run-started-one-session "it started $calls"; fi
# The failed session is run again, and it is in no total until it passes.
exits a-failed-session-is-in-no-total 2 sh "$rig" total "$scratch/run-half"
: > "$scratch/calls"
exits a-failed-session-runs-again 0 env HW_FIXTURE_CALLS="$scratch/calls" HW_SKILL_LOAD_COPILOT="$scratch/copilot-works" HW_MEASURE_ENGINE="$engine" sh "$rig" run "$scratch/run-half" 1 migration
calls=$(wc -l < "$scratch/calls" | tr -d ' ')
if [ "$calls" = 2 ]; then ok a-failed-session-was-started-again; else bad a-failed-session-was-started-again "it started $calls"; fi

rm -rf "$scratch"
if [ "$failed" = 0 ]; then
    printf 'skill-load-fixtures: every case passed\n'
else
    printf 'skill-load-fixtures: a case failed\n'
fi
exit "$failed"
