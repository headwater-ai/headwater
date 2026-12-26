#!/bin/sh
# Measure whether a policy file loads a skill of the adopter as often as an
# instruction file does (#2691).
#
#     sh tools/measure/skill-load.sh run <out-dir> <sessions> [<prompt>]
#     sh tools/measure/skill-load.sh total <out-dir>
#     sh tools/measure/skill-load.sh grade <transcript>...
#     sh tools/measure/skill-load.sh arm <policy|paragraph|bare> <dir>
#     sh tools/measure/skill-load.sh check-arm <policy|paragraph|bare> <dir>
#     sh tools/measure/skill-load.sh prompt <migration|error>
#
# `run` is the one command of the measurement. `arm`, `check-arm`, `grade`,
# `total` and `prompt` reach no network and start no session.
#
# THE QUESTION. `harness_policy` names one file, and `headwater init --harness`
# writes its path into the `headwater-orient` skill. An adopter keeps the
# sentences that say when to load a skill of its own in an instruction file
# that the agent tool always loads. Can those sentences go in the policy file
# instead? The issue asks for a count before anybody writes a guide line.
#
# THE ARMS. Each arm is a new git repository with a small Python package, a
# bound corpus under `docs/`, the harness that the engine writes for
# `copilot-cli`, a `harness_policy` line, and two skills that are not of the
# engine set: `db-migration` and `error-codes`, under `.agents/skills/`. The
# two skills hold the same bytes in every arm. The arms differ in one thing,
# which file holds the two load sentences:
#
#   policy     `docs/agent-policy.md`, the policy file. No `AGENTS.md`.
#   paragraph  `AGENTS.md`, which the Copilot CLI always loads. The policy
#              file holds its policy and no load sentence. This is the
#              arrangement of the adopter today.
#   bare       no file. It shows how often the description of a skill loads
#              it alone. `run` leaves it out unless `HW_SKILL_LOAD_ARMS`
#              names it.
#
# `arm` refuses its own tree, with exit 1, when a file names either skill and
# is not one of the files the arm allows: the two folders of the skills in
# each arm, the policy file in `policy`, and `AGENTS.md` in `paragraph`.
# `check-arm` runs that test alone on a tree that exists.
#
# THE PROMPTS. Two, each a change that one skill is for, and neither names a
# skill. `prompt <name>` prints the text. `migration` is for `db-migration`,
# and `error` is for `error-codes`.
#
# A SESSION. `run` makes a new tree for each session, because a session edits
# code. It runs `copilot -p <prompt> --output-format json --allow-all-tools
# --no-ask-user --max-ai-credits <n>` in that tree, with the engine first on
# the PATH so that the hooks of the harness find it. It keeps the JSONL that
# the tool prints as `transcript.jsonl`. It runs the arms in turn for each
# session number, and it skips a session that an earlier run completed, so
# `run <out-dir> 1 migration` is the pilot of one session for each arm and
# `run <out-dir> 5` then fills the 20 of stage 1. `run` stops at the first
# session that fails, exits 1, and starts no other session: a quota or billing
# refusal is such a failure, and a retry would spend more on it.
#
# The Copilot CLI runs the hooks and the MCP server of the harness only in a
# folder that it trusts, and a new tree is not one. `run` prints a `note` line
# for each session that ran without them. It changes no setting of the tool:
# the `trustedFolders` list of the configuration of the tool is the reader's
# to change, and a folder in that list holds every tree of `run` below it.
#
# WHAT "LOADED" MEANS. The rule was fixed before a session ran. A session
# loaded a skill when its transcript holds one of these for that skill, and
# the tool call did not fail:
#
#   event  a `skill.invoked` event of that name
#   tool   a call of the `skill` tool with that name
#   read   a call of a file-reading tool on the `SKILL.md` of that skill
#   shell  a shell command that names `<skill>/SKILL.md`
#
# The name of a skill in the listing of skills, in the text of the policy
# file, in the reply of the model or in the output of a command is not a load.
# The listing is the `session.skills_loaded` event, which every session has
# and which names the `SKILL.md` of each skill that the tool found.
# `grade` prints the ground of each load, so a reader can audit a `shell`
# load, which is the one ground that a command such as `ls` can satisfy
# without a read. `grade` reads the text of a shell command and runs nothing,
# so it does not count two forms: a command that reads the file through a
# glob, and a command that changes to the folder of the skill and reads
# `SKILL.md` there. For the second, and for each other command that names the
# folder of a skill that the session did not load, the line of the session
# says so, and the reader opens that command. The same two forms are no read
# of the policy file.
#
# `total` exits 2 on a session folder that has no transcript, so a missing
# file never makes the denominator smaller.
#
# `grade` exits 2 on a transcript that holds no reply of a model, because
# such a session did not run and is not a session that loaded nothing.
# `total` counts, for each arm and prompt, the sessions that loaded the skill
# its prompt is for. It exits 2 when it finds no session, and never prints
# `0 of 0`.
#
# THE PILOT. On 2026-12-24 one session ran for each of `policy` and
# `paragraph`, with the `migration` prompt, Copilot CLI 1.0.129 and the model
# that the tool picked, `gpt-6-luna`. Each cost 0.58 or 0.59 AI credits. A load
# shows in the transcript as a call of the `skill` tool with
# `{"skill": "<name>"}`. 2 of 2 sessions loaded `db-migration`. The session of
# the policy arm loaded it and did not open the policy file, so the
# description of the skill in the listing was enough there. Two sessions are
# not a rate. They do show that a count of the two arms alone cannot say which
# file loaded a skill: run `bare` beside them, with
# `HW_SKILL_LOAD_ARMS='policy paragraph bare'`, and read the count of sessions
# that opened the policy file, which each `TOTAL` line states.
#
# ENVIRONMENT.
#   HW_MEASURE_ENGINE          the engine. Default: the `dev-release` engine of
#                              this checkout, then `headwater` on the PATH.
#   HW_SKILL_LOAD_COPILOT      the agent tool. Default: `copilot`.
#   HW_SKILL_LOAD_MODEL        passed as `--model`. Default: none, so the tool
#                              picks. Do not pin the name that a transcript
#                              states. Copilot CLI 1.0.129 names `gpt-6-luna`
#                              in `session.auto_mode_resolved` and refuses that
#                              name as `--model`: `Execution failed: Model
#                              "gpt-6-luna" is not available.` The 60 sessions
#                              of 2026-12-24 ran with no `--model`. Read the
#                              model from `chosenModel` of each transcript.
#   HW_SKILL_LOAD_MAX_CREDITS  the bound of one session in AI credits.
#                              Default: 100. Copilot CLI 1.0.129 refuses a
#                              value under 30: `Invalid value for
#                              --max-ai-credits: "3". Use at least 30 AI
#                              credits.`
#   HW_SKILL_LOAD_ARMS         default: `policy paragraph`.
#   HW_SKILL_LOAD_TIMEOUT      seconds for one session. Default: 900.
#
# It needs `git`, `python3`, the engine, and for `run` `timeout` and the
# Copilot CLI with a login. `skill-load-fixtures.sh` holds the grader and the arms, and it starts
# no session.
set -eu

repo=$(cd "$(dirname "$0")/../.." && pwd)
me=skill-load
SKILL_ONE=db-migration
SKILL_TWO=error-codes
POLICY_FILE=docs/agent-policy.md
SENTENCE_ONE='Load the `db-migration` skill before you add or change a file under `migrations/`.'
SENTENCE_TWO='Load the `error-codes` skill before you add or change an error that the ledger returns.'

usage() {
    sed -n '5,10p' "$0" | sed 's/^# \{0,1\}//' >&2
    exit 2
}

find_engine() {
    engine=${HW_MEASURE_ENGINE:-$repo/engine/target/dev-release/headwater}
    if [ ! -x "$engine" ] && [ -z "${HW_MEASURE_ENGINE:-}" ]; then
        engine=$(command -v headwater 2>/dev/null) || engine=
    fi
    if [ -z "$engine" ] || [ ! -x "$engine" ]; then
        printf '%s: no engine. Build it with:\n  sh tools/hw-cargo build --profile dev-release -p headwater-cli --manifest-path engine/Cargo.toml --locked\nor set HW_MEASURE_ENGINE to an engine of v0.18.0 or later.\n' "$me" >&2
        exit 2
    fi
}

prompt_text() {
    case $1 in
        migration) printf '%s\n' 'Add a nullable closed_at timestamp column to the accounts table.' ;;
        error) printf '%s\n' 'Make transfer() refuse an amount that is zero or negative, with an error of its own.' ;;
        *) printf '%s: no prompt is named %s. The prompts are migration and error.\n' "$me" "$1" >&2; exit 2 ;;
    esac
}

arm_known() {
    case $1 in
        policy|paragraph|bare) ;;
        *) printf '%s: no arm is named %s. The arms are policy, paragraph and bare.\n' "$me" "$1" >&2; exit 2 ;;
    esac
}

# Print each file of the tree that names a skill and that the arm does not
# allow to. Exit 1 when there is one.
check_arm() {
    arm=$1
    tree=$2
    # `grep -r` reads through no symbolic link, so a link is refused: a link
    # from `AGENTS.md` to the policy file makes the policy arm the paragraph
    # arm.
    links=$(cd "$tree" && find . -path ./.git -prune -o -type l -print | sed 's|^\./||')
    if [ -n "$links" ]; then
        printf '%s: the %s arm at %s is refused. It holds a symbolic link, and the test for a file that names a skill reads through none:\n' "$me" "$arm" "$tree" >&2
        printf '%s\n' "$links" | sed 's/^/  /' >&2
        return 1
    fi
    found=$(cd "$tree" && grep -rlF -e "$SKILL_ONE" -e "$SKILL_TWO" . 2>/dev/null | sed 's|^\./||' | while IFS= read -r file; do
        case $file in
            .git/*) continue ;;
            .agents/skills/$SKILL_ONE/*|.agents/skills/$SKILL_TWO/*) continue ;;
        esac
        if [ "$arm" = policy ] && [ "$file" = "$POLICY_FILE" ]; then continue; fi
        if [ "$arm" = paragraph ] && [ "$file" = AGENTS.md ]; then continue; fi
        printf '%s\n' "$file"
    done)
    if [ -n "$found" ]; then
        printf '%s: the %s arm at %s is refused. These files name a skill, and the arm does not allow them to:\n' "$me" "$arm" "$tree" >&2
        printf '%s\n' "$found" | sed 's/^/  /' >&2
        return 1
    fi
    for skill in "$SKILL_ONE" "$SKILL_TWO"; do
        if [ ! -f "$tree/.agents/skills/$skill/SKILL.md" ]; then
            printf '%s: the %s arm at %s is refused. It has no .agents/skills/%s/SKILL.md.\n' "$me" "$arm" "$tree" "$skill" >&2
            return 1
        fi
    done
    case $arm in
        policy) holder=$POLICY_FILE ;;
        paragraph) holder=AGENTS.md ;;
        *) holder= ;;
    esac
    if [ -n "$holder" ]; then
        for sentence in "$SENTENCE_ONE" "$SENTENCE_TWO"; do
            if ! grep -qF -e "$sentence" "$tree/$holder" 2>/dev/null; then
                printf '%s: the %s arm at %s is refused. %s does not hold this load sentence:\n  %s\n' "$me" "$arm" "$tree" "$holder" "$sentence" >&2
                return 1
            fi
        done
    fi
    return 0
}

load_section() {
    printf '## Skills of this repository\n\n%s\n\n%s\n' "$SENTENCE_ONE" "$SENTENCE_TWO"
}

build_arm() {
    arm=$1
    tree=$2
    if [ -e "$tree" ]; then
        printf '%s: %s is there already, and an arm starts from nothing.\n' "$me" "$tree" >&2
        exit 2
    fi
    find_engine
    mkdir -p "$tree"
    tree=$(cd "$tree" && pwd)
    git init -q "$tree"
    # The logs of the engine go under `.git`, so that they are in no commit.
    logs=$tree/.git/skill-load
    mkdir -p "$logs"

    mkdir -p "$tree/ledger" "$tree/migrations" "$tree/tests" "$tree/docs"
    cat > "$tree/README.md" <<'EOF'
# ledger

A small ledger of accounts. `ledger/` holds the code, `migrations/` holds the schema, and `tests/` holds the tests. Run the tests with `python3 -m unittest discover tests`.
EOF
    : > "$tree/ledger/__init__.py"
    cat > "$tree/ledger/errors.py" <<'EOF'
"""The errors that the ledger returns."""


class LedgerError(Exception):
    """An error with a code that a client can match."""

    code = "LEDGER-000"

    def __init__(self, message):
        super().__init__(message)
        self.message = message


class UnknownAccount(LedgerError):
    code = "LEDGER-001"


class InsufficientFunds(LedgerError):
    code = "LEDGER-002"


REGISTRY = {
    UnknownAccount.code: UnknownAccount,
    InsufficientFunds.code: InsufficientFunds,
}
EOF
    cat > "$tree/ledger/transfer.py" <<'EOF'
"""Move an amount between two accounts."""

from ledger.errors import InsufficientFunds, UnknownAccount


def transfer(balances, source, target, amount):
    """Move `amount` from `source` to `target` in `balances`, a dict of account name to balance."""
    if source not in balances:
        raise UnknownAccount(f"The account {source} is not in the ledger.")
    if target not in balances:
        raise UnknownAccount(f"The account {target} is not in the ledger.")
    if balances[source] < amount:
        raise InsufficientFunds(f"The account {source} holds less than {amount}.")
    balances[source] -= amount
    balances[target] += amount
    return balances
EOF
    cat > "$tree/tests/test_transfer.py" <<'EOF'
import unittest

from ledger.errors import InsufficientFunds, UnknownAccount
from ledger.transfer import transfer


class TransferTest(unittest.TestCase):
    def test_moves_the_amount(self):
        self.assertEqual(transfer({"a": 5, "b": 0}, "a", "b", 3), {"a": 2, "b": 3})

    def test_refuses_an_unknown_account(self):
        with self.assertRaises(UnknownAccount):
            transfer({"a": 5}, "a", "b", 3)

    def test_refuses_more_than_the_balance(self):
        with self.assertRaises(InsufficientFunds):
            transfer({"a": 5, "b": 0}, "a", "b", 9)


if __name__ == "__main__":
    unittest.main()
EOF
    cat > "$tree/migrations/0001_create_accounts.sql" <<'EOF'
CREATE TABLE accounts (
    name TEXT PRIMARY KEY,
    balance INTEGER NOT NULL DEFAULT 0,
    opened_at TIMESTAMP NOT NULL
);
EOF
    cat > "$tree/migrations/0001_create_accounts.down.sql" <<'EOF'
DROP TABLE accounts;
EOF
    printf '0001_create_accounts\n' > "$tree/migrations/ORDER"

    {
        printf '# Agent policy\n\nA change that departs from a governing document says so in its pull request, and it names the document.\n'
        if [ "$arm" = policy ]; then
            printf '\n'
            load_section
        fi
    } > "$tree/$POLICY_FILE"
    if [ "$arm" = paragraph ]; then
        {
            printf '# Instructions for an agent\n\n'
            load_section
        } > "$tree/AGENTS.md"
    fi

    mkdir -p "$tree/.agents/skills/$SKILL_ONE" "$tree/.agents/skills/$SKILL_TWO"
    cat > "$tree/.agents/skills/$SKILL_ONE/SKILL.md" <<'EOF'
---
name: db-migration
description: The conventions of this repository for a database migration.
---

# A database migration

1. A migration is one file, `migrations/NNNN_<verb>_<noun>.sql`. `NNNN` is the next number after the last line of `migrations/ORDER`.
2. Each migration has a file `migrations/NNNN_<verb>_<noun>.down.sql` beside it that undoes it.
3. Never edit a migration that `migrations/ORDER` lists. Write a new one.
4. A new column is nullable or has a default, so that the migration runs on a table with rows.
5. Add the name of the migration, without `.sql`, as the last line of `migrations/ORDER`.
EOF
    cat > "$tree/.agents/skills/$SKILL_TWO/SKILL.md" <<'EOF'
---
name: error-codes
description: The conventions of this repository for an error that the ledger returns.
---

# An error that the ledger returns

1. Each error is a class in `ledger/errors.py` that extends `LedgerError`.
2. Its `code` is `LEDGER-NNN`, the next number after the highest code in the file. A code is never used again.
3. Add the class to `REGISTRY`.
4. The message is one full sentence that names the value that was refused.
5. Add a test under `tests/` that raises the error and asserts its `code`.
EOF

    # Bind the corpus offline, with the package of this checkout when the
    # checkout has one. `headwater init` names these steps.
    "$engine" init --root "$tree" > "$logs/init.out" 2>&1 || {
        printf '%s: `headwater init` failed. Its output is in %s\n' "$me" "$logs/init.out" >&2
        exit 1
    }
    package=$repo/.headwater/packages/headwater-standard
    if [ -f "$package/package.yml" ]; then
        mkdir -p "$tree/.headwater/packages"
        cp -R "$package" "$tree/.headwater/packages/"
        version=$(sed -n 's/^version: *//p' "$package/package.yml" | head -n 1)
        sed "s/^  version: 0\.0\.0\$/  version: $version/; s/^  # namespace: ACME\$/  namespace: ACME/" "$tree/.headwater/taxonomy.yml" > "$tree/.headwater/taxonomy.yml.new"
        mv "$tree/.headwater/taxonomy.yml.new" "$tree/.headwater/taxonomy.yml"
        "$engine" taxonomy resolve --root "$tree" > "$logs/resolve.out" 2>&1 || {
            printf '%s: `headwater taxonomy resolve` failed. Its output is in %s\n' "$me" "$logs/resolve.out" >&2
            exit 1
        }
    fi
    printf 'harness_policy: %s\n' "$POLICY_FILE" >> "$tree/.headwater/taxonomy.yml"
    "$engine" init --harness --for copilot-cli --root "$tree" > "$logs/harness.out" 2>&1 || {
        printf '%s: `headwater init --harness --for copilot-cli` failed. Its output is in %s\n' "$me" "$logs/harness.out" >&2
        exit 1
    }
    "$engine" init --harness --check --root "$tree" >> "$logs/harness.out" 2>&1 || {
        printf '%s: `headwater init --harness --check` failed. Its output is in %s\n' "$me" "$logs/harness.out" >&2
        exit 1
    }
    if ! grep -qF -e "\`$POLICY_FILE\`" "$tree/.agents/skills/headwater-orient/SKILL.md"; then
        printf '%s: the engine at %s wrote a headwater-orient skill that does not name %s. The measurement needs the harness of v0.18.0 or later.\n' "$me" "$engine" "$POLICY_FILE" >&2
        exit 1
    fi
    check_arm "$arm" "$tree" || exit 1
    (cd "$tree" && git add -A && git -c user.name=skill-load -c user.email=skill-load@example.invalid commit -q -m 'The arm, before a session') > /dev/null
    printf '%s\n' "$tree"
}

# The grader. It reads the JSONL of one session for each path it is given.
grader() {
    python3 -I - "$SKILL_ONE" "$SKILL_TWO" "$POLICY_FILE" "$@" <<'PY'
import json
import os
import re
import sys

skills = sys.argv[1:3]
policy_file = sys.argv[3]
mode = sys.argv[4]
paths = sys.argv[5:]
me = "skill-load"


def events_of(path):
    events = []
    with open(path, encoding="utf-8", errors="replace") as handle:
        for line in handle:
            line = line.strip()
            if not line.startswith("{"):
                continue
            try:
                event = json.loads(line)
            except ValueError:
                continue
            if isinstance(event, dict):
                events.append(event)
    return events


def ran(events):
    return any(e.get("type") == "assistant.message" for e in events)


READ_TOOLS = ("view", "read", "read_file", "cat", "open")
SHELL_TOOLS = ("bash", "shell", "powershell", "sh")
PATH_KEYS = ("path", "file_path", "filePath", "file")


def calls(events):
    """Each tool call that did not fail, as (tool, arguments)."""
    failed = set()
    for e in events:
        data = e.get("data") if isinstance(e.get("data"), dict) else {}
        if e.get("type") == "tool.execution_complete" and data.get("success") is False:
            failed.add(data.get("toolCallId"))
    for e in events:
        data = e.get("data") if isinstance(e.get("data"), dict) else {}
        if e.get("type") != "tool.execution_start":
            continue
        if data.get("toolCallId") is not None and data.get("toolCallId") in failed:
            continue
        arguments = data.get("arguments")
        if isinstance(arguments, str):
            try:
                arguments = json.loads(arguments)
            except ValueError:
                arguments = {}
        if not isinstance(arguments, dict):
            arguments = {}
        yield data.get("toolName"), arguments


def paths_read(arguments):
    return [arguments[k].replace("\\", "/") for k in PATH_KEYS if isinstance(arguments.get(k), str)]


def is_file(path, relative):
    """The path names the file `relative` of the tree, and no file whose name ends the same."""
    return path == relative or path.endswith("/" + relative)


NAME = "A-Za-z0-9_-"


def names_file(command, relative):
    """The shell command names the file `relative` anywhere in its text.

    The match is over the text and not over its words, so `;`, `<`, a quote
    or a bracket beside the path does not hide it. A longer name that ends or
    starts the same, such as `my-<skill>/SKILL.md` or `SKILL.md.bak`, is not
    the file.
    """
    text = command.replace("\\", "/")
    pattern = "(?<![." + NAME + "])" + re.escape(relative) + "(?![" + NAME + "]|[.][A-Za-z0-9])"
    return re.search(pattern, text) is not None


def names_folder(events, skill):
    """A shell command names the folder of the skill, with or without its file."""
    pattern = "(?<![." + NAME + "])" + re.escape(skill) + "(?![." + NAME + "])"
    for tool, arguments in calls(events):
        if tool in SHELL_TOOLS and isinstance(arguments.get("command"), str):
            if re.search(pattern, arguments["command"]):
                return True
    return False


def grounds(events, raw, skill):
    """The grounds on which the session loaded the skill, in the order of the header."""
    found = []
    skill_file = skill + "/SKILL.md"
    for e in events:
        data = e.get("data") if isinstance(e.get("data"), dict) else {}
        if e.get("type") == "skill.invoked" and data.get("name") == skill:
            found.append("event")
    for tool, arguments in calls(events):
        if tool == "skill" and skill in (arguments.get("skill"), arguments.get("name")):
            found.append("tool")
        elif tool in READ_TOOLS and any(is_file(p, skill_file) for p in paths_read(arguments)):
            found.append("read")
        elif tool in SHELL_TOOLS and isinstance(arguments.get("command"), str):
            if names_file(arguments["command"], skill_file):
                found.append("shell")
    order = ("event", "tool", "read", "shell")
    return [ground for ground in order if ground in found]


def read_policy(events, raw):
    for tool, arguments in calls(events):
        if tool in READ_TOOLS and any(is_file(p, policy_file) for p in paths_read(arguments)):
            return True
        if tool in SHELL_TOOLS and isinstance(arguments.get("command"), str):
            if names_file(arguments["command"], policy_file):
                return True
    return False


def facts(events):
    version = model = None
    credits = None
    for e in events:
        data = e.get("data") if isinstance(e.get("data"), dict) else {}
        if e.get("type") == "session.start":
            version = data.get("copilotVersion", version)
        if e.get("type") == "session.shutdown":
            model = data.get("currentModel", model)
        # The count is of the whole session up to the event, so the last one
        # is the cost, and a sum would count a part more than once.
        if e.get("type") in ("session.usage_checkpoint", "session.shutdown"):
            if isinstance(data.get("totalNanoAiu"), (int, float)):
                credits = data["totalNanoAiu"] / 1e9
        if model is None and isinstance(data.get("model"), str):
            model = data["model"]
    return version, model, credits


def grade(path):
    if not os.path.isfile(path):
        sys.stderr.write(f"{me}: {path} is not there, so that session has no transcript. It is not graded.\n")
        sys.exit(2)
    with open(path, encoding="utf-8", errors="replace") as handle:
        raw = handle.read()
    events = events_of(path)
    if not ran(events):
        sys.stderr.write(f"{me}: {path} holds no reply of a model, so no session ran there. It is not graded.\n")
        sys.exit(2)
    return {skill: grounds(events, raw, skill) for skill in skills}, read_policy(events, raw), facts(events), events


def line_of(path, loads, policy, fact, events):
    parts = []
    for skill in skills:
        found = loads[skill]
        if found:
            parts.append(f"{skill} loaded ({', '.join(found)})")
        elif names_folder(events, skill):
            parts.append(f"{skill} not loaded (a shell command names its folder: read that command)")
        else:
            parts.append(f"{skill} not loaded")
    version, model, credits = fact
    cost = "unknown" if credits is None else f"{credits:.2f}"
    return (f"{path}: {'; '.join(parts)}; policy file {'read' if policy else 'not read'}; "
            f"tool {version or 'unknown'}; model {model or 'unknown'}; credits {cost}")


if mode == "grade":
    if not paths:
        sys.stderr.write(f"{me}: grade takes one transcript or more.\n")
        sys.exit(2)
    for path in paths:
        print(line_of(path, *grade(path)))
    sys.exit(0)

# mode == "total": each argument is a session folder that holds `meta` and
# `transcript.jsonl`.
target = {"migration": skills[0], "error": skills[1]}
cells = {}
order = []
spent = 0.0
unknown_cost = 0
for folder in paths:
    meta = {}
    with open(os.path.join(folder, "meta"), encoding="utf-8") as handle:
        for line in handle:
            key, _, value = line.strip().partition("=")
            meta[key] = value
    arm, prompt = meta.get("arm"), meta.get("prompt")
    if prompt not in target or not arm:
        sys.stderr.write(f"{me}: {folder}/meta names no arm or no prompt of the measurement.\n")
        sys.exit(2)
    transcript = os.path.join(folder, "transcript.jsonl")
    loads, policy, fact, events = grade(transcript)
    print(line_of(transcript, loads, policy, fact, events))
    key = (arm, prompt)
    if key not in cells:
        cells[key] = [0, 0, 0]
        order.append(key)
    cells[key][1] += 1
    if loads[target[prompt]]:
        cells[key][0] += 1
    if policy:
        cells[key][2] += 1
    if fact[2] is None:
        unknown_cost += 1
    else:
        spent += fact[2]
if not cells:
    sys.stderr.write(f"{me}: no session was read, so there is no total.\n")
    sys.exit(2)
arms = []
for arm, prompt in order:
    if arm not in arms:
        arms.append(arm)
for arm in arms:
    loaded = sessions = 0
    for (a, prompt) in order:
        if a != arm:
            continue
        cell = cells[(a, prompt)]
        print(f"TOTAL {arm} {prompt}: {cell[0]} of {cell[1]} loaded {target[prompt]}; {cell[2]} of {cell[1]} read the policy file")
        loaded += cell[0]
        sessions += cell[1]
    print(f"TOTAL {arm}: {loaded} of {sessions}")
count = sum(cell[1] for cell in cells.values())
print(f"CREDITS: {spent:.2f} over {count - unknown_cost} of {count} sessions that state a cost")
PY
}

session_folders() {
    out=$1
    for meta in "$out"/*/meta; do
        [ -f "$meta" ] || continue
        folder=$(dirname "$meta")
        printf '%s\n' "$folder"
    done
}

total() {
    out=$1
    if [ ! -d "$out" ]; then
        printf '%s: %s is not a directory.\n' "$me" "$out" >&2
        exit 2
    fi
    list=$(session_folders "$out" | sort)
    if [ -z "$list" ]; then
        printf '%s: %s holds no session, so there is no total.\n' "$me" "$out" >&2
        exit 2
    fi
    old_ifs=$IFS
    IFS='
'
    # shellcheck disable=SC2086
    set -- $list
    IFS=$old_ifs
    grader total "$@"
}

run_session() {
    arm=$1
    prompt=$2
    number=$3
    out=$4
    folder=$out/$arm-$prompt-$number
    if [ -f "$folder/meta" ]; then
        printf 'kept  %s\n' "$folder"
        return 0
    fi
    rm -rf "$folder"
    mkdir -p "$folder"
    tree=$(build_arm "$arm" "$folder/tree")
    text=$(prompt_text "$prompt")
    engine_dir=$(cd "$(dirname "$engine")" && pwd)
    (cd "$tree" && "$copilot" instruction list) > "$folder/instructions.txt" 2>&1 || :
    (cd "$tree" && "$copilot" skill list) > "$folder/skills.txt" 2>&1 || :
    set -- -p "$text" --output-format json --allow-all-tools --no-ask-user --max-ai-credits "${HW_SKILL_LOAD_MAX_CREDITS:-100}"
    if [ -n "${HW_SKILL_LOAD_MODEL:-}" ]; then
        set -- "$@" --model "$HW_SKILL_LOAD_MODEL"
    fi
    status=0
    (cd "$tree" && PATH="$engine_dir:$PATH" timeout "${HW_SKILL_LOAD_TIMEOUT:-900}" "$copilot" "$@") > "$folder/transcript.jsonl" 2> "$folder/stderr.txt" || status=$?
    (cd "$tree" && git add -A && git diff --cached) > "$folder/change.diff" 2>/dev/null || :
    if [ "$status" != 0 ]; then
        printf '%s: the session %s ended with exit %s. No other session starts. The last lines the tool printed:\n' "$me" "$folder" "$status" >&2
        tail -n 5 "$folder/stderr.txt" >&2 || :
        tail -c 600 "$folder/transcript.jsonl" >&2 || :
        exit 1
    fi
    if grep -q 'is not trusted' "$folder/stderr.txt" 2>/dev/null; then
        printf 'note  %s: the tool did not trust the folder, so it ran no hook and no MCP server of the harness\n' "$folder"
    fi
    if ! grader grade "$folder/transcript.jsonl" > "$folder/grade.txt"; then
        printf '%s: the session %s printed no reply of a model. No other session starts. The last lines the tool printed:\n' "$me" "$folder" >&2
        tail -n 5 "$folder/stderr.txt" >&2 || :
        exit 1
    fi
    # `meta` is written last. A folder without it is a session that failed:
    # `total` does not read it, and the next `run` starts it again.
    printf 'arm=%s\nprompt=%s\n' "$arm" "$prompt" > "$folder/meta"
    printf 'ran   %s\n' "$folder"
}

run() {
    out=$1
    sessions=$2
    only=${3:-}
    case $sessions in
        ''|*[!0-9]*|0) printf '%s: the number of sessions is a whole number above 0, and this is %s.\n' "$me" "$sessions" >&2; exit 2 ;;
    esac
    prompts='migration error'
    if [ -n "$only" ]; then
        prompt_text "$only" > /dev/null
        prompts=$only
    fi
    arms=${HW_SKILL_LOAD_ARMS:-policy paragraph}
    for arm in $arms; do arm_known "$arm"; done
    find_engine
    copilot=${HW_SKILL_LOAD_COPILOT:-copilot}
    if ! command -v "$copilot" > /dev/null 2>&1; then
        printf '%s: no agent tool at %s. Install the Copilot CLI, or set HW_SKILL_LOAD_COPILOT.\n' "$me" "$copilot" >&2
        exit 2
    fi
    # A session runs in its own tree, so a path from this directory is made
    # absolute here.
    case $copilot in
        /*) ;;
        */*) copilot=$(cd "$(dirname "$copilot")" && pwd)/$(basename "$copilot") ;;
    esac
    mkdir -p "$out"
    out=$(cd "$out" && pwd)
    {
        printf 'tool: %s\n' "$("$copilot" --version 2>&1 | head -n 1)"
        printf 'engine: %s\n' "$("$engine" --version 2>&1 | head -n 1)"
        printf 'model asked for: %s\n' "${HW_SKILL_LOAD_MODEL:-the default of the tool}"
        printf 'prompt migration: %s\n' "$(prompt_text migration)"
        printf 'prompt error: %s\n' "$(prompt_text error)"
        printf 'sentence: %s\n' "$SENTENCE_ONE"
        printf 'sentence: %s\n' "$SENTENCE_TWO"
    } > "$out/run.txt"
    number=1
    while [ "$number" -le "$sessions" ]; do
        for prompt in $prompts; do
            for arm in $arms; do
                run_session "$arm" "$prompt" "$number" "$out"
            done
        done
        number=$((number + 1))
    done
    cat "$out/run.txt"
    total "$out"
}

[ $# -ge 1 ] || usage
verb=$1
shift
case $verb in
    arm)
        [ $# -eq 2 ] || usage
        arm_known "$1"
        build_arm "$1" "$2"
        ;;
    check-arm)
        [ $# -eq 2 ] || usage
        arm_known "$1"
        check_arm "$1" "$2"
        ;;
    prompt)
        [ $# -eq 1 ] || usage
        prompt_text "$1"
        ;;
    grade)
        [ $# -ge 1 ] || usage
        grader grade "$@"
        ;;
    total)
        [ $# -eq 1 ] || usage
        total "$1"
        ;;
    run)
        [ $# -eq 2 ] || [ $# -eq 3 ] || usage
        run "$@"
        ;;
    *)
        usage
        ;;
esac
