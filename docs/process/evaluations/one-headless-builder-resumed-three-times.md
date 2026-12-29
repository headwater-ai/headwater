---
id: HW-EVAL-one-headless-builder-resumed-three-times
status: current
status_since: 2026-12-29
summary: "Under auto mode the harness refused a headless hw-build nothing in a toy build and three resumes. Every resume read its whole context from a one-hour cache, so the loop script can start."
last_verified: 2026-12-29
title: "One headless builder, resumed three times"
provenance:
  warrant: asserted
  agency: agent
  drafted_by: claude-opus-5-6
  activity: measure+draft
  evidence_basis: evidenced
relations:
  traces_to:
    - HW-PD-0034
---

# One headless builder, resumed three times

[HW-PD-0034](../decisions/0034-the-loop-for-one-issue-becomes-a-script-and-a-model-rules-only-the-verdicts-a-script-cannot-read.md) proposes a script that starts the builder as a process of its own and sends it each finding with `claude -p --resume`. Nobody had measured a builder that is resumed that way three times. The record also names two unknowns: what the harness refuses to a headless builder, and what a cold question costs.

This evaluation reports one experiment on 2026-12-29 that measured the three. One `hw-build` session built a toy, and three later calls resumed it. The harness refused it nothing, and each resume kept its context. The answer to the question that the script waits on is **GO**, inside the limits that the last section states.

## What ran

The task was a shell script that adds two integers, and a fixture suite for it. The adjudication note asked for each act of a real build once. Those acts are the skills, a fetch, a branch, a claim on the board and one `hw-explore` dispatch. After them come a commit, a push, a pull request and the report block.

The builder worked in a scratch clone with no way out, on Claude Code 2.1.358. Git had only the `file` protocol, and the push address of the clone did not exist. `gh` was a stub that wrote its arguments to a log and exited 1. The real `gh` had an empty configuration directory and no token. Four commands proved these walls before the first paid call:

| command | exit | message |
|---|---|---|
| `git push origin HEAD:x` | 128 | the push address is not a repository |
| `git ls-remote git@github.com:headwater-ai/headwater` | 128 | transport `ssh` not allowed |
| `gh api user`, the stub | 1 | no board in this experiment |
| `gh api user`, the real program | 4 | run `gh auth login` |

Each call was this command, with `--resume <uuid>` in place of `--session-id <uuid>` and a cap of 3 for a resume:

    claude -p --agent hw-build --session-id <uuid> \
      --permission-mode auto --permission-prompts none \
      --strict-mcp-config --max-budget-usd 8 \
      --output-format stream-json --verbose < prompt-0.txt > run-0.jsonl 2> run-0.err

The environment dropped `CLAUDECODE`, `CLAUDE_PID`, `CLAUDE_EFFORT`, `CLAUDE_JOB_DIR` and every `CLAUDE_CODE_*` name that the calling session had set. No dropped name turned out to be necessary. It then set `CLAUDE_CODE_PRINT_BG_WAIT_CEILING_MS=0`, as `tools/run/supervise.sh` does.

**Each call passed the mode by hand.** A call with no `--permission-mode` takes the default of the user settings, and that default can be a bypass of every check. The init line of each of the four streams reported `auto`, the same session and the model `claude-opus-5-6`. A run in bypass also shows no refusal, so that line is what gives the result below its meaning. The init line has the type `system` and the subtype `init`. It was the third line of each stream, after two lines about a hook. A script must therefore find it by its subtype and not by its position.

## What each call cost

| call | message | gap before it | exit | result | turns | cost | seconds |
|---|---|---|---|---|---|---|---|
| 0 | the dispatch file | none | 0 | `success` | 28 | $0.896 | 150 |
| 1 | a `FAIL` | 38 s | 0 | `success` | 4 | $0.250 | 28 |
| 2 | a `FAIL` | 462 s | 0 | `success` | 7 | $0.338 | 65 |
| 3 | a `PASS` with a `CASES` line | 451 s | 0 | `success` | 4 | $0.129 | 17 |

The four calls cost $1.613 together. Each `FAIL` named a defect that the toy had, and the `CASES` line named a mutant that its suite did not catch. The builder repaired both defects with a case that failed first. For the `PASS`, it changed the suite and no other file.

**`total_cost_usd` counts the session, and `--max-budget-usd` counts one call.** The result line of call 3 said $1.613, which is the sum of the four. The transcript shows the budget that the harness reported to the session, and it opened at zero used for each resume. Two more short resumes with a cap of $0.50 confirmed it: both ended in `success` when the session already stood above $1.61. A script that wants a limit for one issue must therefore add the calls itself.

## What the cache kept

This table reads the first model call of each process, with usage taken once for each message.

| call | cache read | five-minute write | one-hour write |
|---|---|---|---|
| 0 | 0 | 0 | 18,134 |
| 1 | 72,028 | 0 | 10,791 |
| 2 | 89,151 | 0 | 831 |
| 3 | 100,599 | 0 | 930 |

**The lifetime was one hour.** All 20 model calls of the builder wrote to the one-hour cache, and none wrote to the five-minute cache. Calls 2 and 3 came more than seven minutes after the call before, and each one still read everything. Each read equals the sum of all that the earlier calls wrote: 72,028, then 17,123 more, then 11,448 more.

The first resume wrote about 10,000 tokens more than the later two. The harness sent its list of skills to the session again at that resume, and it did not do so later. The `hw-explore` agent of call 0 wrote to the five-minute cache, because its definition does not ask for the longer one.

## What was refused

**The harness refused nothing.** The `permission_denials` list was empty in all four result lines. No result of the 44 tool calls was marked as an error, and 8 of those calls came from the `hw-explore` agent. No hook and no deny rule stopped a command.

A control showed that a refusal would have been visible. A fresh session in the same mode got one more rule, `--disallowedTools "Bash(git status*)"`, and an order to run that command. The refusal came back as a tool result marked as an error, and as one entry in `permission_denials`. The result line still said `success` with exit 0, so a script that looks for a refusal must read the list.

**The walls of the experiment refused the rest.** These are not refusals of the harness:

| command | count | who refused | what the session did |
|---|---|---|---|
| `gh issue edit`, `gh pr create` | 1 each | the stub, exit 1 | recorded it and went on |
| `sh tools/run/board-move.sh` | 1 | the stub, exit 1 | recorded it and went on |
| `git push -u origin toy-sum` | 5 | git, exit 128 | recorded it and reported `PUSHED: none` |
| `git commit` | 1 | git, exit 128 | copied its files to scratch and reported the refusal |

The refused commit was a mistake in the setup: the clone had no author identity. The builder did not invent one. The clone got a neutral identity before call 1, and each later commit passed.

The log of the stub also held 14 calls of `gh pr view` that no tool call of the session made. The harness asks `gh` for the pull request of the branch on its own account. A fixture suite that counts the calls of a stub `gh` must allow for that.

## What the session kept

- **The agent and its tools.** Each call had the tools `Bash`, `Read`, `Edit`, `Write`, `Skill` and the agent tool. `hw-explore` ran once and answered. So a headless builder can dispatch `headwater-maintainer` itself, and the loop script needs no branch for a builder that cannot.
- **Its memory.** The first message gave a word that no file held. Each of the three resumes gave the word back. Call 2 also named the agent type that call 0 dispatched.
- **The report block.** The last text of each call held the four lines and the whole block. In the resumes, the extra lines that the message asked for came after the block. A script must therefore read each line by its name and not by its position.
- **The background command.** The builder waited for it in the foreground with `tools/run/wait-for.sh`, and it finished before the process ended. A command that nobody waits for was not measured.

## What one cold question cost

The record leaves two readings to a model. One of them was asked cold, in a process with no tools and no session: did the builder answer the finding, `BUILD` or `VERIFY`?

    claude -p --model claude-sonnet-5-6 --safe-mode --tools "" \
      --permission-mode manual --permission-prompts none --strict-mcp-config \
      --no-session-persistence --max-budget-usd 0.25 --output-format json

The input was the 43 lines that the builder wrote after call 1. The answer was `VERIFY`, which is right, and nothing else. It cost $0.018 and took 1.6 seconds. This is one question asked once, so it says what an answer costs and not how often an answer is right.

## The rule for the loop script

The adjudication of #2871 fixed the rule before the run. The mode must pass five acts, and each resume must keep its context:

- a commit
- an edit of a tracked file
- a repository script that `sh` runs
- the attempt at `git push`
- the attempt at `gh pr create`

The result is NO-GO when the mode refuses one of the five.

**The result is GO.** Each of the five acts reached the program it called. If a later run on the real board meets a refusal, the owner rules which named commands a headless builder is allowed. No agent answers that refusal with a wider mode.

## What this does not show

- It was one session on a toy. It built no engine, and it ran neither `pre-pr.sh` nor `mutants.sh`. The context reached about 104,000 tokens. The definition set the effort to `medium`, and [#2875](https://github.com/headwater-ai/headwater/issues/2875) raised it to `high` on the same day.
- The mode judges a command in its context, and here the session knew that it was in a scratch clone. A push or a pull request that would succeed can meet a different answer.
- The user settings of this host add text to the mode. They describe this repository and its routine commands, and they name two more acts to refuse. A host without that text can get a different answer.
- The builder changed its tracked files with commands in `Bash`. It used `Write` for new files and never called `Edit`.
- The clone had no engine, so the Headwater hooks checked nothing, and its git hooks were not turned on. A refusal by one of these hooks was not measured.
- No gap reached one hour, so the cost of a resume after the cache ends is not known.
- The share of the turns of `hw-iterate` that a script can decide is still not measured. HW-PD-0034 asks for it, and this experiment could not read it.
